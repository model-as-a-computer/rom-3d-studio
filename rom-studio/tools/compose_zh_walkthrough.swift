import AppKit
import AVFoundation
import CoreGraphics
import CoreMedia
import CoreText
import CoreVideo
import Foundation
import ImageIO

// ============================================================================
// ROM-3D Studio V4.5 — Native macOS HD Video + Mandarin Audio Compositor
// Renders 1440x960 @ 15fps H.264 High Profile + 44.1kHz AAC MP4 with:
//   • Crisp PingFang SC Chinese title cards, subtitles & chapter progress bar
//   • Pixel-exact glowing callout boxes + floating labels over real captures
//   • Smooth multi-frame live video clips + subtle mouse pointer indicator
//   • Exact zero-drift sample-aligned audio muxing (44100 / 15 = 2940 smp/frame)
// ============================================================================

struct HighlightSpec: Decodable {
    let rect: [Double]       // [x, y, w, h] in 1440x880 desktop coordinates
    let label: String
    let color: String?       // hex like "#0EA5E9", "#F97316", "#10B981", "#EF4444"
}

struct ClipFrame: Decodable {
    let path: String
    let mouse: [Double]?     // optional [x, y] pointer overlay
    let click: Bool?         // optional click ripple ring
}

struct SegmentSpec: Decodable {
    let id: String
    let kind: String         // "title_card" | "screenshot" | "video_clip" | "summary_card"
    let chapter: String
    let badge: String
    let step_label: String
    let subtitle: String
    let audio_wav: String?
    let duration_sec: Double
    let title: String?
    let subtitle_card: String?
    let bullets: [String]?
    let frames: [ClipFrame]?
    let highlights: [HighlightSpec]?
    let hold_end_sec: Double?
}

struct Storyboard: Decodable {
    let width: Int           // 1440
    let height: Int          // 960 (880 desktop + 80 bottom cinema dock)
    let fps: Int             // 15 (divides 44100 evenly -> 2940 samples/frame!)
    let bitrate: Int?
    let output_mp4: String
    let segments: [SegmentSpec]
}

// ----------------------------------------------------------------------------
// Color & Geometry Helpers
// ----------------------------------------------------------------------------
func parseHex(_ hex: String?, alpha: CGFloat = 1.0) -> CGColor {
    let s = (hex ?? "#0EA5E9").trimmingCharacters(in: CharacterSet(charactersIn: "#"))
    var v: UInt64 = 0
    Scanner(string: s).scanHexInt64(&v)
    let r = CGFloat((v >> 16) & 0xFF) / 255.0
    let g = CGFloat((v >> 8) & 0xFF) / 255.0
    let b = CGFloat(v & 0xFF) / 255.0
    return CGColor(srgbRed: r, green: g, blue: b, alpha: alpha)
}

func roundedRectPath(_ rect: CGRect, radius: CGFloat) -> CGPath {
    return CGPath(roundedRect: rect, cornerWidth: radius, cornerHeight: radius, transform: nil)
}

// Convert top-left UI rect (y=0 at top) into CoreGraphics bottom-left coords (y=0 at bottom)
func uiToCG(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat, canvasH: CGFloat) -> CGRect {
    return CGRect(x: x, y: canvasH - y - h, width: w, height: h)
}

func makeFont(_ name: String, size: CGFloat, fallbackWeight: NSFont.Weight = .regular) -> CTFont {
    if let f = NSFont(name: name, size: size) {
        return f as CTFont
    }
    return NSFont.systemFont(ofSize: size, weight: fallbackWeight) as CTFont
}

func drawTextTopLeft(
    _ ctx: CGContext,
    text: String,
    x: CGFloat,
    yTop: CGFloat,
    maxWidth: CGFloat,
    maxHeight: CGFloat,
    font: CTFont,
    color: CGColor,
    alignment: NSTextAlignment = .left,
    lineSpacing: CGFloat = 4.0,
    canvasH: CGFloat
) {
    let para = NSMutableParagraphStyle()
    para.alignment = alignment
    para.lineSpacing = lineSpacing
    let attrs: [NSAttributedString.Key: Any] = [
        .font: font,
        .foregroundColor: color,
        .paragraphStyle: para,
    ]
    let attrStr = NSAttributedString(string: text, attributes: attrs)
    let framesetter = CTFramesetterCreateWithAttributedString(attrStr as CFAttributedString)
    let rect = uiToCG(x, yTop, maxWidth, maxHeight, canvasH: canvasH)
    let path = CGPath(rect: rect, transform: nil)
    let frame = CTFramesetterCreateFrame(framesetter, CFRange(location: 0, length: attrStr.length), path, nil)
    ctx.saveGState()
    ctx.textMatrix = .identity
    CTFrameDraw(frame, ctx)
    ctx.restoreGState()
}

func measureSingleLineWidth(_ text: String, font: CTFont) -> CGFloat {
    let attrs: [NSAttributedString.Key: Any] = [.font: font]
    let attrStr = NSAttributedString(string: text, attributes: attrs)
    let line = CTLineCreateWithAttributedString(attrStr as CFAttributedString)
    return CGFloat(CTLineGetTypographicBounds(line, nil, nil, nil))
}

func formatMMSS(_ sec: Double) -> String {
    let total = max(0, Int(sec.rounded(.down)))
    return String(format: "%02d:%02d", total / 60, total % 60)
}

// ----------------------------------------------------------------------------
// Image Cache (keeps recent frames fast without blowing RAM)
// ----------------------------------------------------------------------------
final class ImageCache {
    private var lastPath: String?
    private var lastImg: CGImage?

    func load(_ path: String) -> CGImage? {
        if lastPath == path, let img = lastImg {
            return img
        }
        let url = URL(fileURLWithPath: path)
        guard let src = CGImageSourceCreateWithURL(url as CFURL, nil),
              let img = CGImageSourceCreateImageAtIndex(src, 0, nil) else {
            return nil
        }
        lastPath = path
        lastImg = img
        return img
    }
}

// ----------------------------------------------------------------------------
// WAV Loader (44100 Hz 16-bit mono PCM -> [Int16])
// ----------------------------------------------------------------------------
func loadWavInt16Mono(_ path: String) -> [Int16] {
    guard let data = try? Data(contentsOf: URL(fileURLWithPath: path)), data.count > 44 else {
        return []
    }
    // Find "data" chunk cleanly (standard RIFF WAVE)
    var idx = 12
    while idx + 8 <= data.count {
        let chunkId = String(bytes: data[idx..<(idx + 4)], encoding: .ascii) ?? ""
        let chunkSize = Int(UInt32(littleEndian: data.subdata(in: (idx + 4)..<(idx + 8)).withUnsafeBytes { $0.load(as: UInt32.self) }))
        let payloadStart = idx + 8
        if chunkId == "data" {
            let payloadEnd = min(data.count, payloadStart + chunkSize)
            let nSamples = (payloadEnd - payloadStart) / 2
            var out = [Int16](repeating: 0, count: nSamples)
            data.subdata(in: payloadStart..<payloadEnd).withUnsafeBytes { raw in
                let ptr = raw.bindMemory(to: Int16.self)
                for i in 0..<nSamples {
                    out[i] = Int16(littleEndian: ptr[i])
                }
            }
            return out
        }
        idx = payloadStart + chunkSize + (chunkSize & 1)
    }
    return []
}

// ----------------------------------------------------------------------------
// Frame Rendering Functions
// ----------------------------------------------------------------------------
let fTitleBig = makeFont("PingFangSC-Semibold", size: 40, fallbackWeight: .bold)
let fTitleSub = makeFont("PingFangSC-Regular", size: 22, fallbackWeight: .regular)
let fBullet   = makeFont("PingFangSC-Regular", size: 20, fallbackWeight: .regular)
let fChip     = makeFont("PingFangSC-Semibold", size: 15, fallbackWeight: .semibold)
let fSub      = makeFont("PingFangSC-Semibold", size: 16.5, fallbackWeight: .semibold)
let fCallout  = makeFont("PingFangSC-Semibold", size: 13.5, fallbackWeight: .semibold)
let fMono     = makeFont("Menlo-Bold", size: 13.5, fallbackWeight: .bold)

func drawTitleCard(
    _ ctx: CGContext,
    W: CGFloat,
    H: CGFloat,
    seg: SegmentSpec,
    globalT: Double,
    totalT: Double,
    localProgress: Double
) {
    // Deep Obsidian-Blue Engineering Gradient Background
    let bgRect = CGRect(x: 0, y: 0, width: W, height: H)
    let cs = CGColorSpaceCreateDeviceRGB()
    let colors = [parseHex("#071120"), parseHex("#0D1E38"), parseHex("#0A1526")] as CFArray
    if let grad = CGGradient(colorsSpace: cs, colors: colors, locations: [0.0, 0.55, 1.0]) {
        ctx.drawLinearGradient(grad, start: CGPoint(x: 0, y: H), end: CGPoint(x: W, y: 0), options: [])
    } else {
        ctx.setFillColor(parseHex("#0A1526"))
        ctx.fill(bgRect)
    }

    // Subtle CAD blueprint grid lines
    ctx.setStrokeColor(parseHex("#38BDF8", alpha: 0.06))
    ctx.setLineWidth(1.0)
    var gx: CGFloat = 0
    while gx <= W {
        ctx.move(to: CGPoint(x: gx, y: 0))
        ctx.addLine(to: CGPoint(x: gx, y: H))
        gx += 48
    }
    var gy: CGFloat = 0
    while gy <= H {
        ctx.move(to: CGPoint(x: 0, y: gy))
        ctx.addLine(to: CGPoint(x: W, y: gy))
        gy += 48
    }
    ctx.strokePath()

    // Glowing accent bar on left of card
    let cardRect = uiToCG(110, 120, W - 220, H - 290, canvasH: H)
    ctx.setFillColor(parseHex("#0F1D33", alpha: 0.90))
    ctx.addPath(roundedRectPath(cardRect, radius: 16))
    ctx.fillPath()
    ctx.setStrokeColor(parseHex("#38BDF8", alpha: 0.45))
    ctx.setLineWidth(1.5)
    ctx.addPath(roundedRectPath(cardRect, radius: 16))
    ctx.strokePath()

    let barRect = uiToCG(110, 120, 8, H - 290, canvasH: H)
    ctx.setFillColor(parseHex("#0EA5E9"))
    ctx.addPath(roundedRectPath(barRect, radius: 4))
    ctx.fillPath()

    // Brand Pill + Chapter Badge
    let pillW = measureSingleLineWidth(seg.chapter, font: fChip) + 32
    let pillR = uiToCG(156, 158, pillW, 32, canvasH: H)
    ctx.setFillColor(parseHex("#0EA5E9", alpha: 0.20))
    ctx.addPath(roundedRectPath(pillR, radius: 16))
    ctx.fillPath()
    ctx.setStrokeColor(parseHex("#38BDF8", alpha: 0.80))
    ctx.setLineWidth(1.2)
    ctx.addPath(roundedRectPath(pillR, radius: 16))
    ctx.strokePath()
    drawTextTopLeft(ctx, text: seg.chapter, x: 172, yTop: 163, maxWidth: pillW, maxHeight: 28, font: fChip, color: parseHex("#7DD3FC"), canvasH: H)

    let rightBrand = "ROM-3D Studio V4.5 · 中文全流程实战教程"
    drawTextTopLeft(ctx, text: rightBrand, x: W - 540, yTop: 164, maxWidth: 400, maxHeight: 28, font: fChip, color: parseHex("#94A3B8"), alignment: .right, canvasH: H)

    // Main Chapter Title
    let mainTitle = seg.title ?? seg.chapter
    drawTextTopLeft(ctx, text: mainTitle, x: 156, yTop: 218, maxWidth: W - 310, maxHeight: 110, font: fTitleBig, color: parseHex("#F8FAFC"), lineSpacing: 6.0, canvasH: H)

    if let subCard = seg.subtitle_card, !subCard.isEmpty {
        drawTextTopLeft(ctx, text: subCard, x: 156, yTop: 318, maxWidth: W - 310, maxHeight: 68, font: fTitleSub, color: parseHex("#93C5FD"), lineSpacing: 5.0, canvasH: H)
    }

    // Bullet Points with fast crisp progressive reveal (all 4 bright within first 35%!)
    if let bullets = seg.bullets {
        var by: CGFloat = 408
        for (idx, b) in bullets.enumerated() {
            let revealAt = Double(idx) * 0.06
            let alpha = CGFloat(min(1.0, max(0.35, (localProgress - revealAt) / 0.10 + 0.55)))
            let dotR = uiToCG(160, by + 9, 10, 10, canvasH: H)
            ctx.setFillColor(parseHex("#38BDF8", alpha: alpha))
            ctx.fillEllipse(in: dotR)
            drawTextTopLeft(ctx, text: b, x: 184, yTop: by, maxWidth: W - 340, maxHeight: 44, font: fBullet, color: parseHex("#E2E8F0", alpha: alpha), lineSpacing: 4.0, canvasH: H)
            by += 48
        }
    }

    // Bottom Subtitle Dock on Title Card too
    drawBottomDock(ctx, W: W, H: H, seg: seg, globalT: globalT, totalT: totalT)
}

func drawBottomDock(
    _ ctx: CGContext,
    W: CGFloat,
    H: CGFloat,
    seg: SegmentSpec,
    globalT: Double,
    totalT: Double
) {
    let dockH: CGFloat = 80
    let dockRect = uiToCG(0, H - dockH, W, dockH, canvasH: H)
    ctx.setFillColor(parseHex("#090F1A", alpha: 0.98))
    ctx.fill(dockRect)

    // 3px Global Progress Track + Glowing Progress Bar
    let progTrack = uiToCG(0, H - dockH, W, 3, canvasH: H)
    ctx.setFillColor(parseHex("#1E293B"))
    ctx.fill(progTrack)
    let frac = CGFloat(min(1.0, max(0.0, totalT > 0 ? globalT / totalT : 0)))
    let progFill = uiToCG(0, H - dockH, W * frac, 3, canvasH: H)
    ctx.setFillColor(parseHex("#0EA5E9"))
    ctx.fill(progFill)

    // Row 1 inside Dock: Chapter Pill + Live/Screenshot Badge + Step/Timestamp
    let row1Y = H - dockH + 8
    let isClip = seg.kind == "video_clip"
    let badgeCol = isClip ? "#10B981" : (seg.kind == "title_card" || seg.kind == "summary_card" ? "#8B5CF6" : "#0EA5E9")
    let badgeText = isClip ? "● " + seg.badge : "◉ " + seg.badge
    let bw = measureSingleLineWidth(badgeText, font: fCallout) + 20
    let bRect = uiToCG(16, row1Y, bw, 22, canvasH: H)
    ctx.setFillColor(parseHex(badgeCol, alpha: 0.22))
    ctx.addPath(roundedRectPath(bRect, radius: 11))
    ctx.fillPath()
    ctx.setStrokeColor(parseHex(badgeCol, alpha: 0.85))
    ctx.setLineWidth(1.0)
    ctx.addPath(roundedRectPath(bRect, radius: 11))
    ctx.strokePath()
    drawTextTopLeft(ctx, text: badgeText, x: 26, yTop: row1Y + 2, maxWidth: bw, maxHeight: 20, font: fCallout, color: parseHex("#F8FAFC"), canvasH: H)

    drawTextTopLeft(ctx, text: seg.chapter, x: 28 + bw, yTop: row1Y + 2, maxWidth: 820, maxHeight: 22, font: fCallout, color: parseHex("#93C5FD"), canvasH: H)

    let timeStr = "\(seg.step_label)   ·   \(formatMMSS(globalT)) / \(formatMMSS(totalT))"
    drawTextTopLeft(ctx, text: timeStr, x: W - 360, yTop: row1Y + 2, maxWidth: 342, maxHeight: 22, font: fMono, color: parseHex("#94A3B8"), alignment: .right, canvasH: H)

    // Row 2 inside Dock: Crisp Chinese Subtitle
    drawTextTopLeft(ctx, text: seg.subtitle, x: 18, yTop: H - dockH + 34, maxWidth: W - 36, maxHeight: 44, font: fSub, color: parseHex("#FFFFFF"), alignment: .left, lineSpacing: 3.0, canvasH: H)
}

func drawDesktopFrame(
    _ ctx: CGContext,
    W: CGFloat,
    H: CGFloat,
    seg: SegmentSpec,
    frame: ClipFrame,
    img: CGImage,
    globalT: Double,
    totalT: Double,
    localFrameIdx: Int
) {
    let deskH = H - 80
    // Draw crisp 1440x880 real desktop screenshot/clip frame
    ctx.interpolationQuality = .high
    ctx.draw(img, in: uiToCG(0, 0, W, deskH, canvasH: H))

    // Draw Pixel-Exact Callout Highlights (with smooth 6-frame fade-in & ZERO pill collisions!)
    if let highlights = seg.highlights {
        let fade = CGFloat(min(1.0, Double(localFrameIdx + 1) / 6.0))
        var placedPills: [CGRect] = []
        // Pass 1: draw all highlight boxes first so pills always render crisp on top
        for hl in highlights {
            guard hl.rect.count == 4 else { continue }
            let rx = CGFloat(hl.rect[0])
            let ry = CGFloat(hl.rect[1])
            let rw = CGFloat(hl.rect[2])
            let rh = CGFloat(hl.rect[3])
            guard rw > 2, rh > 2 else { continue }
            let colHex = hl.color ?? "#F97316"

            let glowR = uiToCG(rx - 4, ry - 4, rw + 8, rh + 8, canvasH: H)
            ctx.setStrokeColor(parseHex(colHex, alpha: 0.28 * fade))
            ctx.setLineWidth(5.5)
            ctx.addPath(roundedRectPath(glowR, radius: 7))
            ctx.strokePath()

            let boxR = uiToCG(rx - 2, ry - 2, rw + 4, rh + 4, canvasH: H)
            ctx.setFillColor(parseHex(colHex, alpha: 0.07 * fade))
            ctx.addPath(roundedRectPath(boxR, radius: 5))
            ctx.fillPath()
            ctx.setStrokeColor(parseHex(colHex, alpha: 0.96 * fade))
            ctx.setLineWidth(2.4)
            ctx.addPath(roundedRectPath(boxR, radius: 5))
            ctx.strokePath()
        }

        // Pass 2: collision-free floating callout pills!
        for hl in highlights {
            guard hl.rect.count == 4, !hl.label.isEmpty else { continue }
            let rx = CGFloat(hl.rect[0])
            let ry = CGFloat(hl.rect[1])
            let rw = CGFloat(hl.rect[2])
            let rh = CGFloat(hl.rect[3])
            guard rw > 2, rh > 2 else { continue }
            let colHex = hl.color ?? "#F97316"

            let lw = min(W - 24, measureSingleLineWidth(hl.label, font: fCallout) + 20)
            let lh: CGFloat = 24
            let baseLx = min(W - lw - 8, max(8, rx))
            let leftLx = max(8, rx - lw - 10)

            // Candidate positions: above box, below box, left of box, shifted up/down
            let candidates: [(CGFloat, CGFloat)] = [
                (baseLx, ry - lh - 6),
                (baseLx, ry + rh + 6),
                (leftLx, ry),
                (baseLx, ry - 2 * lh - 10),
                (baseLx, ry + rh + lh + 10),
                (leftLx, ry - lh - 6),
                (leftLx, ry + rh - lh),
                (baseLx, ry + 6),
            ]

            var chosen = CGRect(x: baseLx, y: max(8, min(deskH - lh - 8, ry - lh - 6)), width: lw, height: lh)
            for (cxp, cyp) in candidates {
                if cyp < 6 || cyp + lh > deskH - 6 || cxp < 6 || cxp + lw > W - 6 {
                    continue
                }
                let cand = CGRect(x: cxp, y: cyp, width: lw, height: lh)
                let hits = placedPills.contains { $0.insetBy(dx: -4, dy: -3).intersects(cand) }
                if !hits {
                    chosen = cand
                    break
                }
            }
            // Final nudge if still colliding
            while placedPills.contains(where: { $0.insetBy(dx: -4, dy: -3).intersects(chosen) }) && chosen.origin.y > 36 {
                chosen.origin.y -= (lh + 4)
            }
            placedPills.append(chosen)

            let pillR = uiToCG(chosen.origin.x, chosen.origin.y, chosen.width, chosen.height, canvasH: H)
            ctx.setFillColor(parseHex("#0B1220", alpha: 0.94 * fade))
            ctx.addPath(roundedRectPath(pillR, radius: 5))
            ctx.fillPath()
            ctx.setStrokeColor(parseHex(colHex, alpha: 0.95 * fade))
            ctx.setLineWidth(1.4)
            ctx.addPath(roundedRectPath(pillR, radius: 5))
            ctx.strokePath()
            drawTextTopLeft(ctx, text: hl.label, x: chosen.origin.x + 10, yTop: chosen.origin.y + 3, maxWidth: chosen.width - 16, maxHeight: 20, font: fCallout, color: parseHex("#FFFFFF", alpha: fade), canvasH: H)
        }
    }

    // Optional live mouse pointer + click ripple indicator
    if let m = frame.mouse, m.count == 2 {
        let mx = CGFloat(m[0])
        let my = CGFloat(m[1])
        if frame.click == true {
            let ring = uiToCG(mx - 16, my - 16, 32, 32, canvasH: H)
            ctx.setStrokeColor(parseHex("#F97316", alpha: 0.90))
            ctx.setLineWidth(3.0)
            ctx.strokeEllipse(in: ring)
        }
        let halo = uiToCG(mx - 9, my - 9, 18, 18, canvasH: H)
        ctx.setFillColor(parseHex("#0EA5E9", alpha: 0.32))
        ctx.fillEllipse(in: halo)
        let dot = uiToCG(mx - 4.5, my - 4.5, 9, 9, canvasH: H)
        ctx.setFillColor(parseHex("#FFFFFF", alpha: 0.98))
        ctx.fillEllipse(in: dot)
        ctx.setStrokeColor(parseHex("#0284C7", alpha: 1.0))
        ctx.setLineWidth(2.0)
        ctx.strokeEllipse(in: dot)
    }

    // Top-right subtle LIVE watermark on real video clips
    if seg.kind == "video_clip" {
        let tag = "● 实时录屏 CLIP"
        let tw = measureSingleLineWidth(tag, font: fCallout) + 18
        let tr = uiToCG(W - tw - 12, 42, tw, 22, canvasH: H)
        ctx.setFillColor(parseHex("#064E3B", alpha: 0.88))
        ctx.addPath(roundedRectPath(tr, radius: 11))
        ctx.fillPath()
        ctx.setStrokeColor(parseHex("#34D399", alpha: 0.92))
        ctx.setLineWidth(1.1)
        ctx.addPath(roundedRectPath(tr, radius: 11))
        ctx.strokePath()
        drawTextTopLeft(ctx, text: tag, x: W - tw - 3, yTop: 44, maxWidth: tw, maxHeight: 20, font: fCallout, color: parseHex("#ECFDF5"), canvasH: H)
    }

    drawBottomDock(ctx, W: W, H: H, seg: seg, globalT: globalT, totalT: totalT)
}

// ----------------------------------------------------------------------------
// RIFF WAVE Writer (44100 Hz 16-bit mono PCM -> .wav)
// ----------------------------------------------------------------------------
func writeWavInt16Mono(samples: [Int16], sampleRate: Int, to url: URL) throws {
    let dataSize = UInt32(samples.count * 2)
    let fileSize = 36 + dataSize
    var hdr = Data(capacity: 44)
    hdr.append(contentsOf: "RIFF".utf8)
    var fsLE = fileSize.littleEndian
    hdr.append(Data(bytes: &fsLE, count: 4))
    hdr.append(contentsOf: "WAVE".utf8)
    hdr.append(contentsOf: "fmt ".utf8)
    var fmtSz = UInt32(16).littleEndian
    var audioFmt = UInt16(1).littleEndian
    var ch = UInt16(1).littleEndian
    var sr = UInt32(sampleRate).littleEndian
    var byteRate = UInt32(sampleRate * 2).littleEndian
    var blockAlign = UInt16(2).littleEndian
    var bits = UInt16(16).littleEndian
    hdr.append(Data(bytes: &fmtSz, count: 4))
    hdr.append(Data(bytes: &audioFmt, count: 2))
    hdr.append(Data(bytes: &ch, count: 2))
    hdr.append(Data(bytes: &sr, count: 4))
    hdr.append(Data(bytes: &byteRate, count: 4))
    hdr.append(Data(bytes: &blockAlign, count: 2))
    hdr.append(Data(bytes: &bits, count: 2))
    hdr.append(contentsOf: "data".utf8)
    var dsLE = dataSize.littleEndian
    hdr.append(Data(bytes: &dsLE, count: 4))

    var out = Data(capacity: 44 + Int(dataSize))
    out.append(hdr)
    samples.withUnsafeBytes { raw in
        if let base = raw.baseAddress {
            out.append(base.assumingMemoryBound(to: UInt8.self), count: Int(dataSize))
        }
    }
    try out.write(to: url)
}

// ============================================================================
// Main Pipeline (Deadlock-Free 3-Stage: H.264 Video + CoreAudio AAC + Passthrough Mux)
// ============================================================================
guard CommandLine.arguments.count == 2 else {
    fputs("Usage: compose_zh_walkthrough <storyboard.json>\n", stderr)
    exit(2)
}

let sbURL = URL(fileURLWithPath: CommandLine.arguments[1])
let sb = try JSONDecoder().decode(Storyboard.self, from: Data(contentsOf: sbURL))
let W = sb.width
let H = sb.height
let fps = sb.fps
let sampleRate = 44100
precondition(sampleRate % fps == 0, "44100 must be evenly divisible by fps")
let samplesPerFrame = sampleRate / fps

// Pre-compute exact frame counts & build exact sample-aligned audio track
var segFrames: [(SegmentSpec, Int, Int)] = []
var totalFrames = 0
for seg in sb.segments {
    let fc = max(fps, Int((seg.duration_sec * Double(fps)).rounded(.up)))
    segFrames.append((seg, totalFrames, fc))
    totalFrames += fc
}
let totalDurationSec = Double(totalFrames) / Double(fps)
print(String(format: "Storyboard: %d segments -> %d frames (%.2fs / %.2f min @ %dfps)", sb.segments.count, totalFrames, totalDurationSec, totalDurationSec / 60.0, fps))
fflush(stdout)

var pcmTrack = [Int16](repeating: 0, count: totalFrames * samplesPerFrame)
for (seg, startF, fc) in segFrames {
    if let wav = seg.audio_wav, !wav.isEmpty {
        let wavSamples = loadWavInt16Mono(wav)
        let startIdx = startF * samplesPerFrame + Int(0.15 * Double(sampleRate))
        let maxLen = min(wavSamples.count, (startF + fc) * samplesPerFrame - startIdx)
        if maxLen > 0 && startIdx >= 0 {
            for i in 0..<maxLen {
                pcmTrack[startIdx + i] = wavSamples[i]
            }
        }
    }
}

let outURL = URL(fileURLWithPath: sb.output_mp4)
let tmpDir = outURL.deletingLastPathComponent()
let tmpVidURL = tmpDir.appendingPathComponent("._tmp_vid_\(ProcessInfo.processInfo.processIdentifier).mp4")
let tmpWavURL = tmpDir.appendingPathComponent("._tmp_aud_\(ProcessInfo.processInfo.processIdentifier).wav")
let tmpM4aURL = tmpDir.appendingPathComponent("._tmp_aud_\(ProcessInfo.processInfo.processIdentifier).m4a")
defer {
    try? FileManager.default.removeItem(at: tmpVidURL)
    try? FileManager.default.removeItem(at: tmpWavURL)
    try? FileManager.default.removeItem(at: tmpM4aURL)
}
try? FileManager.default.removeItem(at: tmpVidURL)
try? FileManager.default.removeItem(at: tmpWavURL)
try? FileManager.default.removeItem(at: tmpM4aURL)
try? FileManager.default.removeItem(at: outURL)

// Stage 1: Write sample-aligned WAV & encode AAC M4A via macOS native afconvert
try writeWavInt16Mono(samples: pcmTrack, sampleRate: sampleRate, to: tmpWavURL)
pcmTrack.removeAll(keepingCapacity: false)
let afProc = Process()
afProc.executableURL = URL(fileURLWithPath: "/usr/bin/afconvert")
afProc.arguments = ["-f", "m4af", "-d", "aac", "-b", "128000", tmpWavURL.path, tmpM4aURL.path]
try afProc.run()
afProc.waitUntilExit()
guard afProc.terminationStatus == 0 else {
    fputs("afconvert AAC encoding failed with status \(afProc.terminationStatus)\n", stderr)
    exit(1)
}
print("  Stage 1/3: Encoded exact sample-aligned 44.1kHz AAC audio track")
fflush(stdout)

// Stage 2: Encode crisp H.264 High Profile video-only MP4 (single input = 0 deadlock!)
let writer = try AVAssetWriter(outputURL: tmpVidURL, fileType: .mp4)
let videoSettings: [String: Any] = [
    AVVideoCodecKey: AVVideoCodecType.h264,
    AVVideoWidthKey: W,
    AVVideoHeightKey: H,
    AVVideoCompressionPropertiesKey: [
        AVVideoAverageBitRateKey: sb.bitrate ?? 1_800_000,
        AVVideoProfileLevelKey: AVVideoProfileLevelH264HighAutoLevel,
        AVVideoMaxKeyFrameIntervalKey: fps * 3,
    ],
]
let videoInput = AVAssetWriterInput(mediaType: .video, outputSettings: videoSettings)
videoInput.expectsMediaDataInRealTime = false

let sourceAttrs: [String: Any] = [
    kCVPixelBufferPixelFormatTypeKey as String: Int(kCVPixelFormatType_32BGRA),
    kCVPixelBufferWidthKey as String: W,
    kCVPixelBufferHeightKey as String: H,
]
let adaptor = AVAssetWriterInputPixelBufferAdaptor(assetWriterInput: videoInput, sourcePixelBufferAttributes: sourceAttrs)
writer.add(videoInput)
guard writer.startWriting() else {
    fputs("startWriting failed: \(String(describing: writer.error))\n", stderr)
    exit(1)
}
writer.startSession(atSourceTime: .zero)
guard let pool = adaptor.pixelBufferPool else {
    fputs("PixelBufferPool unavailable\n", stderr)
    exit(1)
}

let imgCache = ImageCache()
let colorSpace = CGColorSpaceCreateDeviceRGB()
let bitmapInfo = CGBitmapInfo.byteOrder32Little.rawValue | CGImageAlphaInfo.premultipliedFirst.rawValue

var globalFrame = 0
for (segIdx, (seg, _, fc)) in segFrames.enumerated() {
    let holdEndFrames = Int(((seg.hold_end_sec ?? 0.8) * Double(fps)).rounded())
    let activeMotionFrames = max(1, fc - holdEndFrames)

    for lf in 0..<fc {
        var pbOpt: CVPixelBuffer?
        let st = CVPixelBufferPoolCreatePixelBuffer(kCFAllocatorDefault, pool, &pbOpt)
        guard st == kCVReturnSuccess, let pb = pbOpt else {
            fputs("CVPixelBufferPoolCreatePixelBuffer failed\n", stderr)
            exit(1)
        }
        CVPixelBufferLockBaseAddress(pb, [])
        guard let base = CVPixelBufferGetBaseAddress(pb) else { exit(1) }
        let bpr = CVPixelBufferGetBytesPerRow(pb)
        guard let ctx = CGContext(
            data: base, width: W, height: H,
            bitsPerComponent: 8, bytesPerRow: bpr,
            space: colorSpace, bitmapInfo: bitmapInfo
        ) else { exit(1) }

        let globalT = Double(globalFrame) / Double(fps)
        let localProg = Double(lf) / Double(max(1, fc - 1))

        if seg.kind == "title_card" || seg.kind == "summary_card" {
            drawTitleCard(ctx, W: CGFloat(W), H: CGFloat(H), seg: seg, globalT: globalT, totalT: totalDurationSec, localProgress: localProg)
        } else if let flist = seg.frames, !flist.isEmpty {
            let fIdx: Int
            if flist.count == 1 {
                fIdx = 0
            } else if lf >= activeMotionFrames {
                fIdx = flist.count - 1
            } else {
                let u = Double(lf) / Double(max(1, activeMotionFrames - 1))
                fIdx = min(flist.count - 1, max(0, Int((u * Double(flist.count - 1)).rounded())))
            }
            let cf = flist[fIdx]
            if let img = imgCache.load(cf.path) {
                drawDesktopFrame(ctx, W: CGFloat(W), H: CGFloat(H), seg: seg, frame: cf, img: img, globalT: globalT, totalT: totalDurationSec, localFrameIdx: lf)
            } else {
                fputs("Missing frame image: \(cf.path)\n", stderr)
                exit(1)
            }
        }
        CVPixelBufferUnlockBaseAddress(pb, [])

        while !videoInput.isReadyForMoreMediaData {
            Thread.sleep(forTimeInterval: 0.002)
        }
        let pts = CMTime(value: Int64(globalFrame), timescale: Int32(fps))
        if !adaptor.append(pb, withPresentationTime: pts) {
            fputs("Video append failed at frame \(globalFrame): \(String(describing: writer.error))\n", stderr)
            exit(1)
        }
        globalFrame += 1
    }
    if (segIdx + 1) % 5 == 0 || segIdx + 1 == segFrames.count {
        print(String(format: "  Stage 2/3: Rendered segment %d/%d (%@ · %.1fs / %.1fs)", segIdx + 1, segFrames.count, seg.id as NSString, Double(globalFrame) / Double(fps), totalDurationSec))
        fflush(stdout)
    }
}

videoInput.markAsFinished()
let vSem = DispatchSemaphore(value: 0)
writer.finishWriting { vSem.signal() }
vSem.wait()
guard writer.status == .completed else {
    fputs("Video AVAssetWriter finish failed: \(String(describing: writer.error))\n", stderr)
    exit(1)
}

// Stage 3: Bit-exact Passthrough Mux (H.264 Video + AAC Audio -> FastStart MP4)
let comp = AVMutableComposition()
let vAsset = AVURLAsset(url: tmpVidURL)
let aAsset = AVURLAsset(url: tmpM4aURL)
guard let vTrack = vAsset.tracks(withMediaType: .video).first,
      let aTrack = aAsset.tracks(withMediaType: .audio).first,
      let compV = comp.addMutableTrack(withMediaType: .video, preferredTrackID: kCMPersistentTrackID_Invalid),
      let compA = comp.addMutableTrack(withMediaType: .audio, preferredTrackID: kCMPersistentTrackID_Invalid) else {
    fputs("Failed to load tracks for passthrough mux\n", stderr)
    exit(1)
}
let durV = vAsset.duration
let durA = min(durV, aAsset.duration)
try compV.insertTimeRange(CMTimeRange(start: .zero, duration: durV), of: vTrack, at: .zero)
try compA.insertTimeRange(CMTimeRange(start: .zero, duration: durA), of: aTrack, at: .zero)

guard let exporter = AVAssetExportSession(asset: comp, presetName: AVAssetExportPresetPassthrough) else {
    fputs("AVAssetExportSession unavailable\n", stderr)
    exit(1)
}
exporter.outputURL = outURL
exporter.outputFileType = .mp4
exporter.shouldOptimizeForNetworkUse = true
let eSem = DispatchSemaphore(value: 0)
exporter.exportAsynchronously { eSem.signal() }
eSem.wait()
guard exporter.status == .completed else {
    fputs("Passthrough mux failed: \(String(describing: exporter.error))\n", stderr)
    exit(1)
}

let fsize = (try? FileManager.default.attributesOfItem(atPath: sb.output_mp4)[.size] as? Int) ?? 0
print(String(format: "DONE! Encoded %d frames (%.2fs / %.2f min) + 44.1kHz AAC audio -> %@ (%.2f MB)",
             totalFrames, totalDurationSec, totalDurationSec / 60.0, sb.output_mp4, Double(fsize) / 1_048_576.0))

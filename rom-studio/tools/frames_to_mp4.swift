import AVFoundation
import CoreGraphics
import CoreVideo
import Foundation
import ImageIO

struct FrameItem: Decodable {
    let path: String
    let repeat_count: Int
}

struct Manifest: Decodable {
    let width: Int
    let height: Int
    let fps: Int32
    let output: String
    let frames: [FrameItem]
}

func makePixelBuffer(from image: CGImage, width: Int, height: Int, pool: CVPixelBufferPool) -> CVPixelBuffer? {
    var pixelBufferOpt: CVPixelBuffer?
    let status = CVPixelBufferPoolCreatePixelBuffer(kCFAllocatorDefault, pool, &pixelBufferOpt)
    guard status == kCVReturnSuccess, let pb = pixelBufferOpt else { return nil }
    CVPixelBufferLockBaseAddress(pb, [])
    defer { CVPixelBufferUnlockBaseAddress(pb, []) }
    guard let data = CVPixelBufferGetBaseAddress(pb) else { return nil }
    let bytesPerRow = CVPixelBufferGetBytesPerRow(pb)
    let colorSpace = CGColorSpaceCreateDeviceRGB()
    let bitmapInfo = CGBitmapInfo.byteOrder32Little.rawValue | CGImageAlphaInfo.premultipliedFirst.rawValue
    guard let ctx = CGContext(
        data: data,
        width: width,
        height: height,
        bitsPerComponent: 8,
        bytesPerRow: bytesPerRow,
        space: colorSpace,
        bitmapInfo: bitmapInfo
    ) else { return nil }
    ctx.interpolationQuality = .high
    ctx.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
    return pb
}

guard CommandLine.arguments.count == 2 else {
    fputs("Usage: frames_to_mp4 <manifest.json>\n", stderr)
    exit(2)
}

let manifestURL = URL(fileURLWithPath: CommandLine.arguments[1])
let manifestData = try Data(contentsOf: manifestURL)
let manifest = try JSONDecoder().decode(Manifest.self, from: manifestData)

let outURL = URL(fileURLWithPath: manifest.output)
try? FileManager.default.removeItem(at: outURL)

let writer = try AVAssetWriter(outputURL: outURL, fileType: .mp4)
let videoSettings: [String: Any] = [
    AVVideoCodecKey: AVVideoCodecType.h264,
    AVVideoWidthKey: manifest.width,
    AVVideoHeightKey: manifest.height,
    AVVideoCompressionPropertiesKey: [
        AVVideoAverageBitRateKey: 480_000,
        AVVideoProfileLevelKey: AVVideoProfileLevelH264HighAutoLevel,
        AVVideoMaxKeyFrameIntervalKey: Int(manifest.fps * 3),
    ],
]

let input = AVAssetWriterInput(mediaType: .video, outputSettings: videoSettings)
input.expectsMediaDataInRealTime = false

let sourceAttrs: [String: Any] = [
    kCVPixelBufferPixelFormatTypeKey as String: Int(kCVPixelFormatType_32BGRA),
    kCVPixelBufferWidthKey as String: manifest.width,
    kCVPixelBufferHeightKey as String: manifest.height,
]
let adaptor = AVAssetWriterInputPixelBufferAdaptor(assetWriterInput: input, sourcePixelBufferAttributes: sourceAttrs)

guard writer.canAdd(input) else {
    fputs("Cannot add video input to AVAssetWriter\n", stderr)
    exit(1)
}
writer.add(input)
writer.startWriting()
writer.startSession(atSourceTime: .zero)

guard let pool = adaptor.pixelBufferPool else {
    fputs("PixelBufferPool unavailable\n", stderr)
    exit(1)
}

var frameIdx: Int64 = 0
for item in manifest.frames {
    let url = URL(fileURLWithPath: item.path)
    guard let src = CGImageSourceCreateWithURL(url as CFURL, nil),
          let cgImg = CGImageSourceCreateImageAtIndex(src, 0, nil) else {
        fputs("Failed to decode image: \(item.path)\n", stderr)
        exit(1)
    }
    guard let pb = makePixelBuffer(from: cgImg, width: manifest.width, height: manifest.height, pool: pool) else {
        fputs("Failed to build pixel buffer for: \(item.path)\n", stderr)
        exit(1)
    }
    for _ in 0..<max(1, item.repeat_count) {
        while !input.isReadyForMoreMediaData {
            Thread.sleep(forTimeInterval: 0.002)
        }
        let pts = CMTime(value: frameIdx, timescale: manifest.fps)
        if !adaptor.append(pb, withPresentationTime: pts) {
            fputs("AVAssetWriter append failed at frame \(frameIdx): \(String(describing: writer.error))\n", stderr)
            exit(1)
        }
        frameIdx += 1
    }
}

input.markAsFinished()
let sem = DispatchSemaphore(value: 0)
writer.finishWriting {
    sem.signal()
}
sem.wait()

if writer.status != .completed {
    fputs("Writer failed: \(String(describing: writer.error))\n", stderr)
    exit(1)
}

let secs = Double(frameIdx) / Double(manifest.fps)
print(String(format: "Encoded %lld frames (%.2fs @ %dfps) -> %@", frameIdx, secs, manifest.fps, manifest.output))

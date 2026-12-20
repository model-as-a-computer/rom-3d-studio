#!/usr/bin/env python3
"""Drive the live compiled native Makepad ROM-3D Studio binary via `--remote` +
`MAKEPAD_HAL_BACKEND=offscreen`, capture crisp chapter-annotated walkthrough frames,
and encode a smooth 24fps H.264 MP4 video + keyframe PNG pack.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path("/Users/ychen/home/model-as-a-computer/rom-studio")
STUDIO_BIN = ROOT / "target/debug/rom-studio"
REMOTE_BIN = Path("/Users/ychen/home/dorobot/aisle-studio/target/debug/makepad-remote")
SWIFT_SRC = ROOT / "tools/frames_to_mp4.swift"
ENCODER_BIN = ROOT / "tools/frames_to_mp4"
MEDIA_DIR = ROOT / "media"
KEYFRAMES_DIR = MEDIA_DIR / "keyframes"
FONT_BOLD = ROOT / "resources/fonts/Roboto-Bold.ttf"
FONT_REG = ROOT / "resources/fonts/Roboto-Regular.ttf"
FONT_MONO = ROOT / "resources/fonts/RobotoMono-Regular.ttf"

FPS = 15
BAR_H = 50


class RemoteApp:
    def __init__(self, report_path: Path, log_path: Path):
        self.report_path = report_path
        self.log_path = log_path
        self.proc: subprocess.Popen | None = None

    def launch(self) -> None:
        self.report_path.unlink(missing_ok=True)
        env = os.environ | {
            "MAKEPAD_HAL_BACKEND": "offscreen",
            "ROM_STUDIO_UX_REPORT": str(self.report_path),
        }
        self._logf = self.log_path.open("w")
        self.proc = subprocess.Popen(
            [str(STUDIO_BIN), "--remote"],
            cwd=ROOT,
            env=env,
            stdout=self._logf,
            stderr=subprocess.STDOUT,
        )
        self.wait(lambda s: "tab_1" in s.get("controls", {}) and s["controls"]["tab_1"]["rect"][2] > 0, "startup", timeout=35)

    def close(self) -> None:
        if self.proc is not None and self.proc.poll() is None:
            self.proc.terminate()
            try:
                self.proc.wait(timeout=8)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()
        if hasattr(self, "_logf"):
            self._logf.close()

    def read_state(self) -> dict:
        return json.loads(self.report_path.read_text(encoding="utf-8"))

    def wait(self, pred, label: str, timeout: float = 15.0) -> dict:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if self.proc is not None and self.proc.poll() is not None:
                raise RuntimeError(f"rom-studio exited early ({self.proc.returncode}). Log:\n{self.log_path.read_text()}")
            if self.report_path.exists():
                try:
                    st = self.read_state()
                    if pred(st):
                        return st
                except Exception:
                    pass
            time.sleep(0.06)
        raise RuntimeError(f"Timed out waiting for {label}")

    def act(self, *args: str) -> str:
        assert self.proc is not None
        res = subprocess.run(
            [str(REMOTE_BIN), "app", str(self.proc.pid), *args],
            text=True,
            capture_output=True,
            check=True,
        )
        for line in res.stdout.splitlines():
            if line.strip().startswith("{"):
                reply = json.loads(line)
                if "err" in reply:
                    raise RuntimeError(f"makepad-remote err: {reply}")
        return res.stdout

    def click_control(self, key: str, settle: float = 0.16) -> dict:
        st = self.wait(
            lambda s: s.get("controls", {}).get(key, {}).get("visible")
            and s["controls"][key]["rect"][2] > 0,
            f"control {key}",
        )
        x, y, w, h = st["controls"][key]["rect"]
        cx = x + w * 0.5
        cy = y + h * 0.5
        self.act("click", "w=0", f"x={cx:.1f}", f"y={cy:.1f}", "wait=1")
        time.sleep(settle)
        return self.read_state()

    def click_xy(self, x: float, y: float, settle: float = 0.14) -> dict:
        self.act("click", "w=0", f"x={x:.1f}", f"y={y:.1f}", "wait=1")
        time.sleep(settle)
        return self.read_state()

    def grab(self, out_path: Path) -> None:
        self.act("grab", "w=0", "scale=1", f"out={out_path}")


class Recorder:
    def __init__(self, app: RemoteApp, workdir: Path):
        self.app = app
        self.workdir = workdir
        self.frames: list[dict] = []
        self.idx = 0

    def snap(
        self,
        step_badge: str,
        title: str,
        subtitle: str,
        duration_s: float,
        keyframe_name: str | None = None,
    ) -> None:
        raw = self.workdir / f"raw_{self.idx:04d}.png"
        self.app.grab(raw)
        self.frames.append(
            dict(
                raw=raw,
                step=step_badge,
                title=title,
                subtitle=subtitle,
                duration_s=duration_s,
                keyframe_name=keyframe_name,
            )
        )
        self.idx += 1

    def encode(self, output_mp4: Path) -> dict:
        assert self.frames, "no frames recorded"
        first = Image.open(self.frames[0]["raw"]).convert("RGB")
        win_w, win_h = first.size
        out_w = win_w + (win_w % 2)
        out_h = (win_h + BAR_H) + ((win_h + BAR_H) % 2)

        font_badge = ImageFont.truetype(str(FONT_BOLD), 15)
        font_title = ImageFont.truetype(str(FONT_BOLD), 16)
        font_sub = ImageFont.truetype(str(FONT_REG), 14)
        font_tag = ImageFont.truetype(str(FONT_MONO), 12)

        total_s = sum(f["duration_s"] for f in self.frames)
        t_cur = 0.0
        manifest_frames = []
        KEYFRAMES_DIR.mkdir(parents=True, exist_ok=True)

        for i, fr in enumerate(self.frames):
            img = Image.open(fr["raw"]).convert("RGB")
            canvas = Image.new("RGB", (out_w, out_h), (14, 18, 26))
            canvas.paste(img, (0, 0))
            draw = ImageDraw.Draw(canvas)

            # Top hairline & progress bar on bottom caption strip
            y0 = win_h
            draw.rectangle([(0, y0), (out_w, out_h)], fill=(16, 20, 29))
            draw.line([(0, y0), (out_w, y0)], fill=(38, 46, 64), width=1)
            prog = (t_cur + fr["duration_s"] * 0.5) / max(total_s, 1e-6)
            draw.rectangle([(0, y0), (int(out_w * prog), y0 + 3)], fill=(10, 132, 255))

            # Step pill badge
            bx, by, bw, bh = 16, y0 + 11, 108, 28
            draw.rounded_rectangle([(bx, by), (bx + bw, by + bh)], radius=6, fill=(10, 132, 255))
            draw.text((bx + 12, by + 5), fr["step"], fill=(255, 255, 255), font=font_badge)

            # Title & subtitle
            draw.text((138, y0 + 14), fr["title"], fill=(241, 245, 249), font=font_title)
            tw = draw.textlength(fr["title"], font=font_title)
            draw.text((138 + tw + 14, y0 + 16), f"—  {fr['subtitle']}", fill=(156, 168, 188), font=font_sub)

            # Right tag: LIVE MAKEPAD UI
            rx = out_w - 166
            draw.rounded_rectangle([(rx, by), (out_w - 16, by + bh)], radius=5, fill=(24, 30, 43), outline=(48, 59, 80))
            draw.text((rx + 12, by + 7), "LIVE MAKEPAD GPU", fill=(130, 194, 255), font=font_tag)

            comp_path = self.workdir / f"comp_{i:04d}.png"
            canvas.save(comp_path, "PNG")
            if fr["keyframe_name"]:
                canvas.save(KEYFRAMES_DIR / fr["keyframe_name"], "PNG")

            rep = max(1, round(fr["duration_s"] * FPS))
            manifest_frames.append({"path": str(comp_path), "repeat_count": rep})
            t_cur += fr["duration_s"]

        # Compile Swift AVAssetWriter encoder if needed
        if not ENCODER_BIN.exists() or SWIFT_SRC.stat().st_mtime > ENCODER_BIN.stat().st_mtime:
            subprocess.run(["swiftc", "-O", str(SWIFT_SRC), "-o", str(ENCODER_BIN)], check=True)

        manifest_path = self.workdir / "manifest.json"
        manifest_path.write_text(
            json.dumps(
                {
                    "width": out_w,
                    "height": out_h,
                    "fps": FPS,
                    "output": str(output_mp4),
                    "frames": manifest_frames,
                },
                indent=2,
            ),
            encoding="utf-8",
        )
        res = subprocess.run([str(ENCODER_BIN), str(manifest_path)], text=True, capture_output=True, check=True)
        print(res.stdout.strip())

        # Save poster frame
        Image.open(self.workdir / "comp_0000.png").save(output_mp4.with_suffix(".jpg"), "JPEG", quality=92)
        return {
            "width": out_w,
            "height": out_h,
            "fps": FPS,
            "grabs": len(self.frames),
            "duration_s": round(total_s, 2),
            "output": str(output_mp4),
        }


def main() -> None:
    MEDIA_DIR.mkdir(parents=True, exist_ok=True)
    output_mp4 = MEDIA_DIR / "rom_studio_walkthrough.mp4"

    with tempfile.TemporaryDirectory() as tmp:
        tdir = Path(tmp)
        app = RemoteApp(tdir / "ux.json", tdir / "app.log")
        app.launch()
        rec = Recorder(app, tdir)
        try:
            # ── CHAPTER 1: Stage 1 Alert State (V1 6H W8A16 · 6 Red Gates + Codex Diagnosis) ──
            time.sleep(0.25)
            rec.snap(
                "STEP 1 / 9",
                "Stage 1: Model & Quant (SMIC BEOL-B2 Alert)",
                "V1 6H W8A16 fails 6/8 req.splash gates; Codex Agent diagnoses root causes",
                4.2,
                keyframe_name="kf_01_stage1_alert.png",
            )

            # ── CHAPTER 2: Stage Branch A -> Physical 2D Floorplan + Live Zoom In/Out & Tile Pick ──
            app.click_control("agent.chip1")  # Stage Branch A (4x4H) -> jumps to Stage 2 2D Floorplan!
            app.wait(lambda s: s["stage"] == 2 and s["is_preview"], "stage2 preview")
            rec.snap(
                "STEP 2 / 9",
                "Stage 2: Physical 2D Floorplan (Branch A Preview)",
                "450 mm2 base die, 760 um margin, 16 Cu TSV islands, 10x 10 um pad inset",
                3.4,
                keyframe_name="kf_02_2d_fit.png",
            )

            # Smooth interactive Zoom In (100% -> 125% -> 156% -> 195% -> 240% Pad Zoom)
            for _ in range(3):
                app.click_control("btn_zoom_in", settle=0.14)
                rec.snap(
                    "STEP 2 / 9",
                    "Interactive 2D Nanometer Zoom-In",
                    "Smooth GPU zoom revealing 10 um hybrid bond pads & Via-4/5 masks live inside banks",
                    0.7,
                )
            app.click_control("btn_zoom_pad", settle=0.18)
            rec.snap(
                "STEP 2 / 9",
                "240% Micro-View: Bond Pads & Via-4/5 Masks",
                "Live dynamic scale bar (500 um) + opaque ruler gutters + Tile 1 / Bank 7 detail",
                2.8,
                keyframe_name="kf_03_2d_zoom240.png",
            )
            # Smooth Zoom Out back to Fit
            app.click_control("btn_zoom_out", settle=0.14)
            rec.snap("STEP 2 / 9", "Interactive 2D Zoom-Out", "Smooth return to full 450 mm2 die overview", 0.65)
            app.click_control("btn_zoom_fit", settle=0.16)
            rec.snap("STEP 2 / 9", "2D Floorplan Fit (100%)", "Full 21,213 um reticle view restored with 10x inset", 1.5)

            # ── CHAPTER 3: Smooth Switch to 2.5D Exploded Isometric Stack + Z-Spread + Orbit ──
            app.click_control("btn_mode_2p5d", settle=0.20)
            app.wait(lambda s: s["view_mode"] == "2.5D Exploded", "2.5D view")
            rec.snap(
                "STEP 3 / 9",
                "2.5D Exploded Isometric 4x4H Stack",
                "16 ROM dies over 450 mm2 base, 38.4K Cu I/O TSV bundles, Via-4/5 top masks, right-handed XYZ",
                2.8,
                keyframe_name="kf_04_2p5d_exploded.png",
            )
            # Animate Z-Spread + Orbit interactively!
            app.click_control("btn_z_more", settle=0.14)
            rec.snap("STEP 3 / 9", "2.5D Interactive Z-Spread Expansion", "Expanding vertical tier separation to inspect Cu TSV channels", 0.9)
            app.click_control("btn_orbit", settle=0.14)
            rec.snap("STEP 3 / 9", "2.5D Interactive Isometric Orbit", "Live GPU camera yaw rotation with right-handed XYZ triad sync", 1.1)
            app.click_control("btn_z_less", settle=0.14)
            rec.snap("STEP 3 / 9", "2.5D Exploded Stack (Z-Spread 72%)", "Ready to commit Branch A through host security boundary", 1.0)

            # ── CHAPTER 4: Host Operator Approval Modal (Default-Deny Safety Boundary) ──
            app.click_control("agent.apply_a", settle=0.22)
            app.wait(lambda s: s["approval_open"], "approval modal")
            rec.snap(
                "STEP 4 / 9",
                "Host Operator Approval Modal (Aisle Studio Gate)",
                "Default-deny boundary gating base reticle resize (400->450 mm2) & 4H stack with JSON payload",
                4.0,
                keyframe_name="kf_05_approval_modal.png",
            )

            # ── CHAPTER 5: Approve -> All-Green 3D Cutaway Thermal FEM Digital Twin + Overlays + Orbit ──
            app.click_control("approval.approve", settle=0.24)
            app.wait(lambda s: not s["approval_open"] and s["passing_gates"] == 8 and not s["is_preview"], "approved 8/8")
            rec.snap(
                "STEP 5 / 9",
                "3D Thermal FEM Cutaway Twin (8/8 SIGNOFF PASS)",
                "MAC core peak 61.2 C (dT +6.2 C) vs cool UEP Scale/Router zone 57.1 C (dT +2.1 C)",
                3.6,
                keyframe_name="kf_06_3d_thermal_pass.png",
            )
            # Orbit & toggle overlays & cutaway live!
            app.click_control("btn_orbit", settle=0.16)
            rec.snap("STEP 5 / 9", "3D Digital Twin: Live Orbit Rotation", "Inspecting internal Cu TSV thermal pillars across 90-degree cutaway", 1.2)
            app.click_control("btn_ov_ber", settle=0.18)
            rec.snap("STEP 5 / 9", "3D Digital Twin: BER / UEP Overlay", "Verifying outer cool perimeter UEP protection mapping", 1.5)
            app.click_control("btn_cutaway", settle=0.18)
            rec.snap("STEP 5 / 9", "3D Digital Twin: Full Assembled Package", "90-degree cutaway toggled OFF showing complete 4x4H package", 1.2)
            app.click_control("btn_cutaway", settle=0.16)
            app.click_control("btn_ov_therm", settle=0.18)
            rec.snap("STEP 5 / 9", "3D Thermal FEM Cutaway Restored", "1-click Undo remains available in Studio Agent ledger", 1.3)

            # ── CHAPTER 6: Stage 3 ECC & Compiler ──
            app.click_control("tab_3", settle=0.20)
            rec.snap(
                "STEP 6 / 9",
                "Stage 3: ECC & Compiler (BCH-512 & Via-Only)",
                "Exact BCH-512 vs SECDED BER yield cliff (100% @1e-5, 23.7% @1e-4) & Via-4/5 mask sharing",
                3.0,
                keyframe_name="kf_07_stage3_ecc.png",
            )

            # ── CHAPTER 7: Stage 4 Synchronized TimeCursor Scrubbing ──
            app.click_control("tab_4", settle=0.22)
            st4 = app.wait(lambda s: s["stage"] == 4, "stage4")
            rec.snap(
                "STEP 7 / 9",
                "Stage 4: Sim & Skydive Synchronized TimeCursor",
                "40-layer token timeline (1.37 ms/tok, 10 QSA + 30 GDN) synced to single-die 3D mini-twin",
                3.2,
                keyframe_name="kf_08_stage4_timecursor.png",
            )
            # Scrub TimeCursor live across multiple layers and watch 3D mini-twin isolate different active dies!
            tc_x, tc_y, tc_w, tc_h = st4["controls"]["timecursor_track"]["rect"]
            for frac, lbl in [
                (0.02, "Scrubbing to L0 Engram (15 us Handoff · Tile 0 / Die 0)"),
                (0.24, "Scrubbing to QSA Layer 8 (19.4% Overlap · Tile 0 / Die 2)"),
                (0.58, "Scrubbing to QSA Layer 24 (Active Tile 2 / Die 1 / Bank 4)"),
                (0.86, "Scrubbing to QSA Layer 36 (Tile 3 / Die 0 · 2.4 TB/s ROM BW)"),
            ]:
                app.click_xy(tc_x + tc_w * frac, tc_y + tc_h * 0.25, settle=0.16)
                rec.snap("STEP 7 / 9", "Live TimeCursor Cross-Probing", lbl, 1.3)

            # ── CHAPTER 8: Dedicated Local Agent Onboarding (Codex -> Octos) ──
            app.click_control("agent.setup", settle=0.22)
            app.wait(lambda s: s["onboarding_open"], "onboarding open")
            rec.snap(
                "STEP 8 / 9",
                "Local Agent Onboarding (Aisle Studio Architecture)",
                "Zero-credential local CLI setup: Codex (app-server --stdio) & Octos (serve --stdio OUP)",
                2.8,
                keyframe_name="kf_09_onboarding_codex.png",
            )
            app.click_control("onboarding.octos", settle=0.18)
            rec.snap(
                "STEP 8 / 9",
                "Switching Local Runtime to Octos (coding-full)",
                "Selecting Octos local profile (OUP octos-ui/v1alpha1) with rom-mcp-bridge diagnostics",
                2.0,
            )
            app.click_control("onboarding.save", settle=0.22)
            app.wait(lambda s: not s["onboarding_open"] and "Octos" in s["runtime"], "saved octos")

            # ── CHAPTER 9: Stage 5 Signoff, TCO Pareto, 6 Deliverables + Push-Layout Bottom Dock Demo ──
            app.click_control("tab_5", settle=0.22)
            app.wait(lambda s: s["stage"] == 5, "stage5")
            rec.snap(
                "STEP 9 / 9",
                "Stage 5: Signoff, TCO Pareto & 6 Deliverables",
                "Read-only pill updated to Octos · coding-full; ¥5,859 @10K beats 3D-DRAM & Thor",
                3.4,
                keyframe_name="kf_10_stage5_signoff_octos.png",
            )
            # Demonstrate Aisle Studio Right -> Bottom push-layout Agent dock toggle live!
            app.click_control("agent.dock", settle=0.22)
            app.wait(lambda s: s["dock_mode"] == "bottom", "bottom dock")
            rec.snap(
                "STEP 9 / 9",
                "Push-Layout Bottom-Docked Studio Agent",
                "Toggling Right <-> Bottom push layout gives full-width Signoff view without occluding canvas",
                2.6,
                keyframe_name="kf_11_bottom_dock.png",
            )
            app.click_control("agent.dock", settle=0.20)
            app.click_control("btn_next_cta", settle=0.22)
            app.wait(lambda s: s["tapeout_exported"], "tapeout exported")
            rec.snap(
                "STEP 9 / 9",
                "Signed Tape-Out Bundle Exported (8/8 PASS)",
                "All 6 ROM Compiler deliverables SHA256-verified · Via-Only upgrade NRE ~$0.75M",
                3.2,
                keyframe_name="kf_12_exported_complete.png",
            )
        finally:
            app.close()

        meta = rec.encode(output_mp4)
        (MEDIA_DIR / "walkthrough_receipt.json").write_text(json.dumps(meta, indent=2), encoding="utf-8")
        print("Walkthrough receipt:", json.dumps(meta, indent=2))


if __name__ == "__main__":
    main()

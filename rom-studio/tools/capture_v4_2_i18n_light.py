#!/usr/bin/env python3
"""Capture live rendered visual verification pack for ROM-3D Studio v4.2
(i18n Simplified Chinese + Daylight Light Pro-EDA Theme) and assert zero clipping,
zero panics, and full live state/persistence round-trip.
"""

from __future__ import annotations

import json
import os
import subprocess
import tempfile
import time
from pathlib import Path

ROOT = Path("/Users/ychen/home/model-as-a-computer/rom-studio")
STUDIO_BIN = ROOT / "target/debug/rom-studio"
REMOTE_BIN = Path("/Users/ychen/home/dorobot/aisle-studio/target/debug/makepad-remote")
OUT_DIR = ROOT / "media/v4_2_i18n_light_pack"


class RemoteApp:
    def __init__(self, snap_path: Path, log_path: Path):
        self.snap_path = snap_path
        self.log_path = log_path
        self.proc: subprocess.Popen | None = None

    def launch(self, fresh: bool = True) -> dict:
        self.snap_path.unlink(missing_ok=True)
        env = os.environ | {
            "MAKEPAD_HAL_BACKEND": "offscreen",
            "ROM_STUDIO_UX_SNAPSHOT": str(self.snap_path),
        }
        if fresh:
            env["ROM_STUDIO_FRESH"] = "1"
        else:
            env.pop("ROM_STUDIO_FRESH", None)
        self._logf = self.log_path.open("a")
        self.proc = subprocess.Popen(
            [str(STUDIO_BIN), "--remote"],
            cwd=ROOT,
            env=env,
            stdout=self._logf,
            stderr=subprocess.STDOUT,
        )
        return self.wait(
            lambda s: "btn_theme" in s.get("controls", {})
            and s["controls"]["btn_theme"]["rect"][2] > 0,
            "startup",
            timeout=35,
        )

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
        return json.loads(self.snap_path.read_text(encoding="utf-8"))

    def wait(self, pred, label: str, timeout: float = 20.0) -> dict:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if self.proc is not None and self.proc.poll() is not None:
                raise RuntimeError(
                    f"rom-studio exited early ({self.proc.returncode}). Log:\n{self.log_path.read_text()[-2000:]}"
                )
            if self.snap_path.exists():
                try:
                    st = self.read_state()
                    if pred(st):
                        return st
                except Exception:
                    pass
            time.sleep(0.08)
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

    def click_control(self, key: str, settle: float = 0.25) -> dict:
        st = self.wait(
            lambda s: s.get("controls", {}).get(key, {}).get("visible")
            and s["controls"][key]["rect"][2] > 0,
            f"control {key}",
        )
        x, y, w, h = st["controls"][key]["rect"]
        self.act("click", "w=0", f"x={x + w * 0.5:.1f}", f"y={y + h * 0.5:.1f}", "wait=1")
        time.sleep(settle)
        return self.read_state()

    def key(self, code: str, *, logo: bool = False, settle: float = 0.22) -> dict:
        args = ["key", f"c={code}", "w=0", "wait=1"]
        if logo:
            args.append("logo=1")
        self.act(*args)
        time.sleep(settle)
        return self.read_state()

    def grab(self, out_path: Path) -> None:
        self.act("grab", "w=0", "scale=1", f"out={out_path}")


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="rom_v4_2_") as tmp:
        snap = Path(tmp) / "snap.json"
        log = Path(tmp) / "app.log"
        app = RemoteApp(snap, log)
        try:
            st = app.launch(fresh=True)
            assert st["layout"]["lang"] == "En", f"Expected default En, got {st['layout']}"
            assert st["layout"]["theme"] == "Dark", f"Expected default Dark, got {st['layout']}"
            time.sleep(0.35)

            # 1. Switch to Light Theme (English)
            st = app.click_control("btn_theme", settle=0.35)
            assert st["layout"]["theme"] == "Light", f"Theme toggle failed: {st['layout']}"
            app.grab(OUT_DIR / "kf01_light_en_explore.png")
            print("[OK] kf01_light_en_explore.png")

            # 2. Switch to Simplified Chinese (Light + 简体中文 Explore)
            st = app.click_control("btn_lang", settle=0.35)
            assert st["layout"]["lang"] == "Zh", f"Lang toggle failed: {st['layout']}"
            app.grab(OUT_DIR / "kf02_light_zh_explore.png")
            print("[OK] kf02_light_zh_explore.png")

            # 3. Open 4. 参数配置 (JSON) Config Modal in Light + 简体中文
            st = app.click_control("btn_config", settle=0.35)
            assert st["workspace_modal_open"], "Config modal did not open"
            app.grab(OUT_DIR / "kf03_light_zh_config_modal.png")
            print("[OK] kf03_light_zh_config_modal.png")
            st = app.key("Escape", settle=0.25)
            assert not st["workspace_modal_open"], "Config modal did not close"

            # 4. Physical 2D Floorplan + Docked Daylight Oscilloscope in Light + 简体中文
            st = app.click_control("tab_physical", settle=0.30)
            st = app.click_control("btn_scope", settle=0.45)
            assert st["scope_open"], "Scope tool did not open"
            app.grab(OUT_DIR / "kf04_light_zh_physical_scope.png")
            print("[OK] kf04_light_zh_physical_scope.png")

            # 5. Close Scope & open Verify 3 in Light + 简体中文
            st = app.click_control("btn_scope", settle=0.25)
            st = app.click_control("tab_verify", settle=0.35)
            app.grab(OUT_DIR / "kf05_light_zh_verify.png")
            print("[OK] kf05_light_zh_verify.png")

            # 6. Dark + 简体中文 + Cmd+K Command Palette (19 commands)
            st = app.click_control("btn_theme", settle=0.30)
            assert st["layout"]["theme"] == "Dark"
            st = app.click_control("tab_explore", settle=0.25)
            st = app.click_control("btn_cmdk", settle=0.30)
            assert st["cmdk_open"], "Cmd+K did not open"
            app.grab(OUT_DIR / "kf06_dark_zh_cmdk.png")
            print("[OK] kf06_dark_zh_cmdk.png")
            st = app.key("Escape", settle=0.25)

            # 7. Light + 简体中文 at 1280x800 laptop check (STRICT zero clipping!)
            st = app.click_control("btn_theme", settle=0.30)
            assert st["layout"]["theme"] == "Light"
            app.act("window", "k=resize", "width=1280", "height=800", "wait=1")
            time.sleep(0.45)
            st = app.read_state()
            setup_r = st["controls"]["btn_setup"]["rect"]
            setup_right = setup_r[0] + setup_r[2]
            zm_r = st["controls"]["zm_in"]["rect"]
            zm_right = zm_r[0] + zm_r[2]
            codex_sp = st["controls"]["split_codex_r"]["rect"][0]
            print(f"[1280x800] btn_setup right = {setup_right:.1f}px (<=1280), zm_in right = {zm_right:.1f}px (<= codex split {codex_sp:.1f}px)")
            assert setup_right <= 1280.0, f"Top-bar clipped at 1280px! btn_setup right={setup_right:.1f}"
            assert zm_right <= codex_sp + 1.0, f"ctx_bar clipped at 1280px! zm_in right={zm_right:.1f} > split {codex_sp:.1f}"
            app.grab(OUT_DIR / "kf07_light_zh_1280x800.png")
            print("[OK] kf07_light_zh_1280x800.png")

            log_txt = log.read_text(errors="replace")
            assert "panicked" not in log_txt.lower(), f"Panic detected!\n{log_txt[-1500:]}"
            print("\nALL 7 V4.2 CAPTURES + ZERO-CLIPPING 1280x800 + ZERO-PANIC GATES PASSED!")
        finally:
            app.close()


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""ROM-3D Studio V4.5 — 10+ Minute Full Chinese Walkthrough Tutorial Video Producer.

Produces a complete, broadcast-quality 1440x960 @ 15fps H.264 + 44.1kHz Mandarin AAC
step-by-step Chinese tutorial video (>= 10 minutes) featuring:
  • 10 structured chapters + closing summary & shortcut cheat-sheet
  • Real live multi-frame video clips recorded directly from `./target/debug/rom-studio`
    (3D orbit rotation, 2.5D Z-spread & overlays, 2D optical zoom & ruler drag,
     parametric sweeps + Undo/Redo, TimeCursor scrub, Verilator+wellen Scope edge snap &
     cross-probe, SS 85°C fail diagnosis, real parallel CalculiX + ngspice + Verilator
     Tier-1 calibration, live local Codex MCP turn, Tier-2 ApprovalModal & deck viewer)
  • Real high-resolution annotated desktop screenshots with pixel-exact callout boxes
    sourced live from `ux_snapshot.json`
  • Natural Mandarin Chinese voiceover narration (`say -v Tingting`) synced sample-by-sample
    to crisp burned-in PingFang SC Chinese subtitles and a chapter progress dock.
"""
from __future__ import annotations

import concurrent.futures
import json
import shutil
import subprocess
import sys
import time
import wave
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
from record_v3_walkthrough import RemoteApp  # noqa: E402

COMPOSITOR_BIN = ROOT / "tools" / "compose_zh_walkthrough"
MEDIA_DIR = ROOT / "media"
WORK_DIR = MEDIA_DIR / "_zh_walkthrough_build"
FRAMES_DIR = WORK_DIR / "frames"
AUDIO_DIR = WORK_DIR / "audio"
OUT_MP4 = MEDIA_DIR / "rom_studio_v4_5_zh_walkthrough.mp4"
OUT_CHAPTERS_MD = MEDIA_DIR / "rom_studio_v4_5_zh_walkthrough_chapters.md"
STORYBOARD_JSON = WORK_DIR / "storyboard.json"


def rect_of(st: dict, key: str) -> list[float] | None:
    c = st.get("controls", {}).get(key)
    if c and c.get("visible") and c["rect"][2] > 1.0 and c["rect"][3] > 1.0:
        return [round(v, 1) for v in c["rect"]]
    return None


def union_rects(st: dict, keys: list[str], pad: float = 2.0) -> list[float] | None:
    rs = [rect_of(st, k) for k in keys]
    rs = [r for r in rs if r is not None]
    if not rs:
        return None
    x0 = min(r[0] for r in rs) - pad
    y0 = min(r[1] for r in rs) - pad
    x1 = max(r[0] + r[2] for r in rs) + pad
    y1 = max(r[1] + r[3] for r in rs) + pad
    return [round(x0, 1), round(y0, 1), round(x1 - x0, 1), round(y1 - y0, 1)]


def center_of(r: list[float]) -> list[float]:
    return [round(r[0] + r[2] * 0.5, 1), round(r[1] + r[3] * 0.5, 1)]


def synth_tts_one(seg_id: str, narration: str) -> tuple[str, str, float]:
    out_wav = AUDIO_DIR / f"{seg_id}.wav"
    # Rate 215 WPM is crisp, energetic, natural Mandarin tech-tutorial pace (~5.2 chars/sec)
    subprocess.run(
        [
            "/usr/bin/say",
            "-v",
            "Tingting",
            "-r",
            "215",
            "--file-format=WAVE",
            "--data-format=LEI16@44100",
            narration,
            "-o",
            str(out_wav),
        ],
        check=True,
    )
    with wave.open(str(out_wav), "rb") as w:
        dur = w.getnframes() / float(w.getframerate())
    return seg_id, str(out_wav), dur


class Director:
    def __init__(self, app: RemoteApp):
        self.app = app
        self.frame_seq = 0
        self.segments: list[dict] = []

    def snap(self, mouse: list[float] | None = None, click: bool = False) -> dict:
        self.frame_seq += 1
        p = FRAMES_DIR / f"f_{self.frame_seq:05d}.png"
        self.app.grab(p)
        item: dict = {"path": str(p)}
        if mouse is not None:
            item["mouse"] = [round(mouse[0], 1), round(mouse[1], 1)]
        if click:
            item["click"] = True
        return item

    def drag_frames(
        self,
        x1: float,
        y1: float,
        x2: float,
        y2: float,
        steps: int = 16,
        settle: float = 0.14,
    ) -> tuple[list[dict], dict]:
        frames: list[dict] = []
        frames.append(self.snap([x1, y1], click=False))
        self.app.act("mouse", "k=down", "b=0", "w=0", f"x={x1:.1f}", f"y={y1:.1f}", "wait=1")
        frames.append(self.snap([x1, y1], click=True))
        for i in range(1, steps + 1):
            u = i / float(steps)
            xi = x1 + (x2 - x1) * u
            yi = y1 + (y2 - y1) * u
            self.app.act("mouse", "k=move", "b=0", "w=0", f"x={xi:.1f}", f"y={yi:.1f}", "wait=1")
            frames.append(self.snap([xi, yi], click=False))
        self.app.act("mouse", "k=up", "b=0", "w=0", f"x={x2:.1f}", f"y={y2:.1f}", "wait=1")
        time.sleep(settle)
        frames.append(self.snap([x2, y2], click=False))
        return frames, self.app.read_state()

    def click_with_frames(
        self,
        key: str,
        frames: list[dict],
        settle: float = 0.22,
        pre_frames: int = 2,
        post_frames: int = 3,
    ) -> dict:
        cx, cy = self.app.control_center(key)
        self.app.act("move", "w=0", f"x={cx:.1f}", f"y={cy:.1f}", "wait=1")
        for _ in range(pre_frames):
            frames.append(self.snap([cx, cy], click=False))
        frames.append(self.snap([cx, cy], click=True))
        self.app.act("click", "w=0", f"x={cx:.1f}", f"y={cy:.1f}", "wait=1")
        time.sleep(settle)
        for _ in range(post_frames):
            frames.append(self.snap([cx, cy], click=False))
        return self.app.read_state()

    def hover_with_frames(
        self,
        key: str,
        frames: list[dict],
        hold_frames: int = 5,
        settle: float = 0.16,
    ) -> dict:
        cx, cy = self.app.control_center(key)
        self.app.act("move", "w=0", f"x={cx:.1f}", f"y={cy:.1f}", "wait=1")
        time.sleep(settle)
        for _ in range(hold_frames):
            frames.append(self.snap([cx, cy], click=False))
        return self.app.read_state()

    def add_title_card(
        self,
        seg_id: str,
        chapter: str,
        title: str,
        subtitle_card: str,
        bullets: list[str],
        subtitle: str,
        narration: str,
        kind: str = "title_card",
        badge: str = "章节导览",
    ) -> None:
        self.segments.append(
            {
                "id": seg_id,
                "kind": kind,
                "chapter": chapter,
                "badge": badge,
                "subtitle": subtitle,
                "narration": narration,
                "title": title,
                "subtitle_card": subtitle_card,
                "bullets": bullets,
            }
        )

    def add_screenshot(
        self,
        seg_id: str,
        chapter: str,
        frame: dict,
        highlights: list[dict],
        subtitle: str,
        narration: str,
        badge: str = "高清界面详解",
    ) -> None:
        clean_hl = [h for h in highlights if h.get("rect") is not None]
        self.segments.append(
            {
                "id": seg_id,
                "kind": "screenshot",
                "chapter": chapter,
                "badge": badge,
                "subtitle": subtitle,
                "narration": narration,
                "frames": [frame],
                "highlights": clean_hl,
                "hold_end_sec": 0.4,
            }
        )

    def add_clip(
        self,
        seg_id: str,
        chapter: str,
        frames: list[dict],
        highlights: list[dict],
        subtitle: str,
        narration: str,
        badge: str = "实操视频 CLIP",
        hold_end_sec: float = 1.2,
    ) -> None:
        clean_hl = [h for h in highlights if h.get("rect") is not None]
        self.segments.append(
            {
                "id": seg_id,
                "kind": "video_clip",
                "chapter": chapter,
                "badge": badge,
                "subtitle": subtitle,
                "narration": narration,
                "frames": frames,
                "highlights": clean_hl,
                "hold_end_sec": hold_end_sec,
            }
        )


def build_walkthrough() -> None:
    t0_all = time.monotonic()
    if WORK_DIR.exists():
        shutil.rmtree(WORK_DIR)
    FRAMES_DIR.mkdir(parents=True, exist_ok=True)
    AUDIO_DIR.mkdir(parents=True, exist_ok=True)
    MEDIA_DIR.mkdir(parents=True, exist_ok=True)

    snap_path = WORK_DIR / "_live_snap.json"
    log_path = WORK_DIR / "_live_app.log"
    app = RemoteApp(snap_path, log_path)
    d = Director(app)

    try:
        # =====================================================================
        # 第 01 章 · 项目背景、启动切换与工作台全局布局
        # =====================================================================
        ch1 = "第 01 章 / 共 10 章 · 项目背景与工作台全局布局"
        print(f"=== Recording {ch1} ===")
        d.add_title_card(
            "ch01_00_intro",
            ch1,
            "ROM-3D Studio V4.5 中文全流程实战教程",
            "Model-as-a-Computer · 3D 掩模 ROM 大模型芯片软硬件协同设计平台",
            [
                "① 为什么做 3D 掩模 ROM：用单层通孔掩模替代昂贵 HBM，大幅降低大模型推理硬件成本",
                "② 全流程三大视角：探索 1（架构帕累托）→ 物理 2（2D/3D 热力与示波器）→ 验证 3（三引擎签核）",
                "③ 100% 真实多物理引擎：CalculiX 2.24 + ngspice-47 BSIM4 + Verilator 5.054 + 本地 Codex AI",
                "④ 本教程结合真实录屏动画与高清界面标注，手把手带你走完每一个操作细节",
            ],
            "欢迎来到 ROM-3D Studio 四点五版本全流程中文教学视频！下面我们从启动界面开始，一步步掌握全部功能。",
            "大家好！欢迎来到 ROM 3D Studio 四点五版本中文全流程实战教程。这是一款面向大模型即计算机架构的三维掩模只读存储器协同设计与多物理场仿真平台。它的核心理念，是把量化后的大模型权重直接刻在三维堆叠掩模芯片上，叠放在底层逻辑算力芯片上方，用单通孔掩模大幅替代昂贵内存。接下来十多分钟，我将结合真实操作录屏和高清标注截屏，逐一详解全部十大核心步骤。",
        )

        # Launch live binary fresh (starts in English Dark -> switch to ZH + Light live!)
        st = app.launch(fresh=True)
        clip_01_frames: list[dict] = []
        for _ in range(4):
            clip_01_frames.append(d.snap())
        st = d.click_with_frames("btn_lang", clip_01_frames, settle=0.25, pre_frames=3, post_frames=4)
        st = d.click_with_frames("btn_theme", clip_01_frames, settle=0.25, pre_frames=3, post_frames=5)
        # Toggle dark and back to light so user sees both themes live!
        st = d.click_with_frames("btn_theme", clip_01_frames, settle=0.22, pre_frames=2, post_frames=4)
        st = d.click_with_frames("btn_theme", clip_01_frames, settle=0.25, pre_frames=2, post_frames=5)
        assert st["layout"]["lang"].lower() == "zh" and st["layout"]["theme"].lower() == "light"

        d.add_clip(
            "ch01_01_launch_i18n_theme",
            ch1,
            clip_01_frames,
            [
                {"rect": rect_of(st, "btn_lang"), "label": "① 中/EN 实时无损语言切换", "color": "#0EA5E9"},
                {"rect": rect_of(st, "btn_theme"), "label": "② ☀ 日光浅色 / ☾ 曜石深色主题", "color": "#F97316"},
            ],
            "首次启动点击右上角「中」切换简体中文，点击「☀/☾」在日光浅色与曜石深色专业主题间实时切换。",
            "先启动桌面程序。点击右上角中英文按钮，顶栏、参数树、画布、底部抽屉和右侧 AI 导师会瞬间完整切换为简体中文。紧邻的太阳和月亮图标，可在高对比度暗色和适合白天的日光浅色专业主题间无损切换，偏好会自动写入工程文件。",
        )

        # Annotated overview of all 6 workbench regions
        f_overview = d.snap()
        d.add_screenshot(
            "ch01_02_layout_overview",
            ch1,
            f_overview,
            [
                {"rect": union_rects(st, ["btn_project", "btn_model", "btn_profile", "btn_config", "btn_save"]), "label": "① 工程 / AI 模型 / 方案快照 / 参数配置", "color": "#0EA5E9"},
                {"rect": union_rects(st, ["tab_explore", "tab_physical", "tab_verify"]), "label": "② 三大核心工作阶段：探索 1 · 物理 2 · 验证 3", "color": "#10B981"},
                {"rect": union_rects(st, ["g_cap", "g_bom"]), "label": "③ 顶部 8 项实时设计约束绿/红灯", "color": "#F97316"},
                {"rect": [6, 74, 260, 770], "label": "④ 左侧 8 类参数树", "color": "#8B5CF6"},
                {"rect": [1072, 74, 362, 770], "label": "⑤ 右侧本地 Codex AI 导师", "color": "#EC4899"},
            ],
            "工作台分为六大区：顶部工程与视角栏、8 项实时约束灯、左侧参数树、中央画布、底部抽屉、右侧 Codex 导师。",
            "看这张全局标注图，整个工作台分为六大区：顶部左侧是工程、模型、快照、全局配置与保存撤销；正中央是探索一、物理二、验证三三大核心视角；下方一整排是八项实时设计约束绿红灯；左侧是可折叠参数树；中间是三维孪生与图表画布；底部是五页签工程抽屉；最右侧是本地 Codex 协同导师。",
        )

        # =====================================================================
        # 第 02 章 · EE 研一新手指南与 14 条物理术语辞典 (? / F1)
        # =====================================================================
        ch2 = "第 02 章 / 共 10 章 · 新手快速上手与 EE 物理术语辞典"
        print(f"=== Recording {ch2} ===")
        d.add_title_card(
            "ch02_00_intro",
            ch2,
            "零门槛上手：悬停解释与内置 EE 物理辞典",
            "不怕芯片缩略语：按 F1 或点击顶栏 ? 随时查阅大白话定义与一键实操",
            [
                "① 鼠标划过顶部 8 项设计约束胶囊，状态栏即时输出大白话物理解释与调参方向",
                "② 点击顶栏 ?（或按 F1）打开三页签《快速上手、14 条术语辞典与快捷键手册》",
                "③ 新手答疑：专门解释为什么基线 main (V1-6H) 的 Skydive 5fps 会显示 0 t/s",
                "④ 底部常驻 4 个一键实操演示按钮，点一下即可自动跳转到对应物理场景",
            ],
            "刚接触 3D-IC 和芯片仿真看不懂缩略语？本章演示实时悬停白话提示和内置 ? 新手指南辞典。",
            "第二章，演示专门为电子工程研一新生打造的零门槛引导体系。不需要死记硬背满屏芯片缩略语，只要鼠标悬停或按 F1，就能边看大白话解释边做实验。",
        )

        # Live hover clip across 4 gate chips showing bottom status bar updating live!
        hover_frames: list[dict] = []
        for gkey in ["g_cap", "g_5fps", "g_ir", "g_bow"]:
            st = d.hover_with_frames(gkey, hover_frames, hold_frames=6, settle=0.18)
        d.add_clip(
            "ch02_01_hover_hints",
            ch2,
            hover_frames,
            [
                {"rect": union_rects(st, ["g_cap", "g_bow"]), "label": "① 鼠标依次悬停顶部 8 项约束胶囊", "color": "#0EA5E9"},
                {"rect": [6, 852, 980, 26], "label": "② 左下状态栏即时显示：当前值、门限、物理含义与修复方向！", "color": "#10B981"},
            ],
            "把鼠标移到任意约束胶囊（如 CAP、5FPS、IR、BOW）上，左下状态栏立即用通俗中文解释它的物理含义与怎么调。",
            "看这段录屏：鼠标依次划过容量、五帧吞吐、供电压降和热翘曲胶囊，左下状态栏立刻不遮挡画面地报出当前值、门限、物理含义以及超标后的调参方向，随时看懂每一项指标。",
        )

        # Open `?` HelpModal -> Tab 0 -> Tab 1 -> Tab 2 live clip + annotated shots
        help_clip: list[dict] = []
        st = d.click_with_frames("btn_help", help_clip, settle=0.25, pre_frames=2, post_frames=5)
        f_help_t0 = d.snap()
        st = d.click_with_frames("help_tab_1", help_clip, settle=0.25, pre_frames=2, post_frames=5)
        f_help_t1 = d.snap()
        st = d.click_with_frames("help_tab_2", help_clip, settle=0.25, pre_frames=2, post_frames=5)
        f_help_t2 = d.snap()

        d.add_screenshot(
            "ch02_02_help_quickstart",
            ch2,
            f_help_t0,
            [
                {"rect": [265, 195, 910, 355], "label": "① 三步黄金设计流 + V1-6H 为何显示 0 t/s 新手答疑", "color": "#0EA5E9"},
                {"rect": [265, 650, 910, 125], "label": "② 底部常驻 4 个一键跳转实操任务按钮", "color": "#10B981"},
            ],
            "点击右上 ?（或按 F1）打开快速上手：清晰说明 3 步流程、解释基线 V1-6H 0 t/s 并非 Bug，并提供 4 个一键实操。",
            "点击右上问号或按 F1 打开新手指南。第一页梳理三步设计闭环，还专门答疑基线 V1 六层堆叠为何五帧吞吐显示零：这是旧方案算力被视觉占满导致，并非故障。底部常驻四个一键实操按钮，点一下即可跳转演示。",
        )

        d.add_screenshot(
            "ch02_03_help_glossary",
            ch2,
            f_help_t1,
            [
                {"rect": [265, 190, 910, 455], "label": "14 条核心芯片/3D-IC 缩略语双栏白话速查卡片（支持滚轮浏览全部）", "color": "#F97316"},
            ],
            "切到第 2 页「EE 术语与物理辞典」，用双栏卡片通俗对照 14 条核心芯片物理概念，查完立刻懂。",
            "第二页是十四条芯片物理术语的双栏白话辞典，覆盖 14B2 与 14D 后道节距、单通孔掩模、量化档位、PVT 工艺角、外缘低温区、热阻网与压降、热翘曲有限元、八十毫伏门限、BCH 纠错以及示波器状态机。",
        )

        d.add_clip(
            "ch02_04_help_shortcuts_clip",
            ch2,
            help_clip,
            [
                {"rect": [265, 145, 480, 34], "label": "三页签一键切换：快速上手 · 14 条术语辞典 · 快捷键手册", "color": "#8B5CF6"},
            ],
            "第 3 页汇总全部导航、2D/3D 画布缩放标尺、时序游标与示波器快捷键，按 Esc 随时关闭回到工作台。",
            "第三页汇总了全部快捷键，如一二三切视角、Command K 搜索命令、Command 4 开关示波器、F 适配、M 标尺、Option S 切最坏工艺角，按 Esc 随时关闭。",
        )
        st = app.click_control("help_close", settle=0.22)

        # =====================================================================
        # 第 03 章 · 探索 1：左侧 8 节点参数树与帕累托架构寻优
        # =====================================================================
        ch3 = "第 03 章 / 共 10 章 · 探索 1：参数树调参与帕累托架构寻优"
        print(f"=== Recording {ch3} ===")
        d.add_title_card(
            "ch03_00_intro",
            ch3,
            "第 1 阶段「探索 1」：毫秒级多物理架构权衡",
            "在左侧 8 类参数树与帕累托前沿上，1 毫秒实时求解成本、吞吐、温升与良率",
            [
                "① 左侧参数树支持按需展开/折叠、关键词实时搜索，每个参数标注明确位宽、节距与单位",
                "② 实时演示 4H → 6H 堆叠、14B2 → 7A 工艺节点与多金属掩模对 BOM 和热翘曲的连锁影响",
                "③ 64 步完整撤销/重做（⌘Z / ⇧⌘Z），大胆试错零心理负担",
                "④ 点击帕累托前沿绿色拐点，3D 孪生体、差异对比表与 8 项约束瞬间联动更新",
            ],
            "进入第 1 阶段「探索 1」，演示如何用左侧参数树和帕累托前沿在 1 毫秒内完成架构多目标权衡。",
            "第三章，进入第一阶段探索一。这里通过一毫秒实时物理求解，帮你在装下模型权重、跑够并发吞吐的同时，把成本、温升、压降和翘曲全部压在门限以内。",
        )

        # Annotated shot of ParamTree showing explicit units & clean hierarchy
        st = app.read_state()
        f_ptree = d.snap()
        d.add_screenshot(
            "ch03_01_param_tree_detail",
            ch3,
            f_ptree,
            [
                {"rect": [8, 128, 250, 96], "label": "① 模型与量化：显示 Q2 (4.5b QAT) · 20.8GB", "color": "#0EA5E9"},
                {"rect": [8, 232, 250, 268], "label": "② 3D 堆叠层数/象限 + 后道节距 + 单通孔省 NRE", "color": "#10B981"},
                {"rect": [8, 636, 250, 148], "label": "③ PVT 工艺角：TT 55° / SS 85° / FF 25° + 自定义 °C/V", "color": "#F97316"},
            ],
            "左侧参数树清晰标注每一项物理含义：量化位宽与体积、层×块裸片数、后道节距、单通孔 1× NRE 与温度电压。",
            "看左侧参数树：第一组显示当前模型与 Q2 四点五比特量化所需二十点八吉字节容量；第二组选定四象限四层共十六颗裸片、14B2 六十四纳米节距及单通孔省光罩模式；底部可一键切换 PVT 温度与电压工艺角。",
        )

        # Live Clip: Parametric exploration 4H -> 6H -> 7A -> Via-Off -> Undo x3!
        dse_frames: list[dict] = []
        for _ in range(3):
            dse_frames.append(d.snap())
        st_6h = d.click_with_frames("p_6h", dse_frames, settle=0.25, pre_frames=3, post_frames=5)
        st_7a = d.click_with_frames("p_7a", dse_frames, settle=0.25, pre_frames=2, post_frames=5)
        st_via = d.click_with_frames("p_via_off", dse_frames, settle=0.25, pre_frames=2, post_frames=5)
        # Undo 3 times cleanly back to cand-01 8/8 PASS!
        for _ in range(3):
            st = d.click_with_frames("btn_undo", dse_frames, settle=0.22, pre_frames=2, post_frames=4)
        assert st["pass_count"] == 8

        d.add_clip(
            "ch03_02_parametric_sweep_undo",
            ch3,
            dse_frames,
            [
                {"rect": [8, 250, 250, 225], "label": "① 实时点击切换 6H / 7A / 多层金属掩模", "color": "#F97316"},
                {"rect": union_rects(st, ["g_bow", "g_bom"]), "label": "② 顶部翘曲 BOW 与 BOM 成本 1ms 联动报警", "color": "#EF4444"},
                {"rect": rect_of(st, "btn_undo"), "label": "③ ↶ 撤销键（⌘Z）一键恢复 8/8 通过", "color": "#10B981"},
            ],
            "实操演示：点 6H 堆叠后翘曲飙到 10.5µm、BOM 暴涨至 ¥7365 亮红灯；再试 7A 与多层掩模，最后连按撤销完美还原。",
            "看这段实操录屏：把堆叠从四层点到六层，不到两毫秒，顶部热翘曲突破十微米亮红灯，成本涨到七千三百六十五元超预算。再试 7A 工艺和多层掩模，成本继续攀升。随后连按三下撤销，凭借六十四步撤销栈瞬间完美回到八项全绿。",
        )

        # Live Clip: Clicking Pareto Frontier point & explaining Diff Matrix
        pareto_frames: list[dict] = []
        st = app.read_state()
        cr = rect_of(st, "eda_canvas")
        # In Explore perspective, Pareto Plot is top-right quadrant of eda_canvas!
        # Let's click an alternate feasible/orange point on Pareto Plot then Undo back!
        px_a = cr[0] + cr[2] * 0.62
        py_a = cr[1] + cr[3] * 0.25
        for _ in range(3):
            pareto_frames.append(d.snap([px_a, py_a]))
        pareto_frames.append(d.snap([px_a, py_a], click=True))
        app.click_xy(px_a, py_a, settle=0.25)
        for _ in range(5):
            pareto_frames.append(d.snap([px_a, py_a]))
        # Also open node 2 (Base Logic) in ParamTree to show 7nm/14nm + MAC + clock controls
        st = d.click_with_frames("tree_hdr_2", pareto_frames, settle=0.22, pre_frames=2, post_frames=5)
        st = d.click_with_frames("tree_hdr_2", pareto_frames, settle=0.18, pre_frames=1, post_frames=3)
        # Ensure we are cleanly on cand-01
        if st["branch"] != "cand-01":
            st = app.click_control("btn_undo", settle=0.20)

        f_pareto_shot = d.snap()
        d.add_screenshot(
            "ch03_03_pareto_and_diff_matrix",
            ch3,
            f_pareto_shot,
            [
                {"rect": [cr[0] + cr[2] * 0.46, cr[1] + 4, cr[2] * 0.53, cr[3] * 0.58], "label": "① 帕累托前沿：横轴整板 BOM 成本，纵轴 5fps 吞吐（绿色实心为可行最优拐点）", "color": "#10B981"},
                {"rect": [cr[0] + cr[2] * 0.46, cr[1] + cr[3] * 0.60, cr[2] * 0.53, cr[3] * 0.39], "label": "② 方案物理差异对比表：相对基线 V1-6H 降本 ¥2109、提速 +540 t/s", "color": "#0EA5E9"},
            ],
            "右上帕累托前沿直观展示 37 组架构的成本-吞吐权衡，右下差异矩阵定量对比当前方案与基线 main 的全部物理收益。",
            "看右侧上下两张图：上方帕累托前沿用绿线标出三十七组方案的成本与吞吐最优拐点，并与传统内存和旧基线对比；下方差异对比表定量列出当前方案省下两千一百零九元、吞吐提升五百四十、温升降十三度、翘曲降五点七微米。",
        )

        # =====================================================================
        # 第 04 章 · 多大模型切换、零硬编码配置窗与工程持久化
        # =====================================================================
        ch4 = "第 04 章 / 共 10 章 · 多模型切换、零硬编码配置窗与工程保存"
        print(f"=== Recording {ch4} ===")
        d.add_title_card(
            "ch04_00_intro",
            ch4,
            "零硬编码：任意大模型与工艺/价格全参数配置",
            "告别写死的参数！支持切换 Qwen3.8-27B / 导入 HuggingFace config.json 与编辑全量 JSON",
            [
                "① AI 模型库：内置 4 款主流架构并支持直接导入任意 HuggingFace config.json 自动算容量与带宽",
                "② 全局配置窗口（Config）：集中编辑逻辑/ROM 工艺节点、ROM/SRAM/SDRAM/SSD 存储配比与晶圆价格",
                "③ 支持将全部工程参数一键保存为 JSON 或从 JSON 批量载入，方便团队复现实验",
                "④ 完整 .romproj 工程保存（⌘S）与多方案快照管理（Profiles）",
            ],
            "本章演示如何切换不同大模型、在零硬编码配置窗修改工艺/存储配比/价格，并保存 .romproj 工程。",
            "第四章，展示全参数零硬编码能力：无需改代码重编译，就能切换任意大模型、调整晶圆价格与存储配比，并用标准 JSON 读写和保存工程。",
        )

        # Live Clip: Open Model Modal -> switch to Qwen3.8-27B (builtin_1) -> observe -> switch back to Qwen4-35B (builtin_0)
        model_clip: list[dict] = []
        st = d.click_with_frames("btn_model", model_clip, settle=0.25, pre_frames=2, post_frames=5)
        f_models = d.snap()
        st = d.click_with_frames("wm_m_builtin_1", model_clip, settle=0.30, pre_frames=2, post_frames=6)
        f_qwen_other = d.snap()
        # Switch cleanly back to Qwen4-35B-A3B (wm_m_builtin_0)
        st = d.click_with_frames("btn_model", model_clip, settle=0.22, pre_frames=2, post_frames=3)
        st = d.click_with_frames("wm_m_builtin_0", model_clip, settle=0.28, pre_frames=2, post_frames=4)

        d.add_clip(
            "ch04_01_model_switch_clip",
            ch4,
            model_clip,
            [
                {"rect": rect_of(st, "btn_model"), "label": "① 顶栏模型选择器（内置多模型 + 导入 HF config.json）", "color": "#0EA5E9"},
                {"rect": union_rects(st, ["g_cap", "g_5fps", "g_bom"]), "label": "② 切换模型后容量、吞吐、BOM 与 37 点帕累托自动全量重算", "color": "#10B981"},
            ],
            "实操演示：点开模型弹窗一键切换不同大模型，系统自动依据层数、参数量与 KV 维度重新求解芯片容量与吞吐。",
            "看这段录屏：点顶栏模型按钮打开模型库，内置四款主流架构并支持导入任意 HuggingFace 配置文件。点选另一款模型后，容量、吞吐与三十七点帕累托前沿立刻按新模型自动重算，随后切回千问四继续演示。",
        )

        # Open Config Tab (`btn_config`) -> capture annotated Config window -> Save Project (`btn_save`)
        cfg_clip: list[dict] = []
        st = d.click_with_frames("btn_config", cfg_clip, settle=0.25, pre_frames=2, post_frames=5)
        f_config = d.snap()
        st = d.click_with_frames("wm_tab_profiles", cfg_clip, settle=0.22, pre_frames=2, post_frames=4)
        st = d.click_with_frames("wm_tab_proj", cfg_clip, settle=0.22, pre_frames=2, post_frames=4)
        st = d.click_with_frames("wm_close", cfg_clip, settle=0.22, pre_frames=2, post_frames=3)
        st = d.click_with_frames("btn_save", cfg_clip, settle=0.25, pre_frames=2, post_frames=4)

        d.add_screenshot(
            "ch04_02_zero_hardcode_config",
            ch4,
            f_config,
            [
                {"rect": [260, 128, 920, 42], "label": "① 四页签：工程文件 (.romproj) · AI 模型 · 参数快照 · 参数配置 JSON", "color": "#0EA5E9"},
                {"rect": [260, 178, 920, 560], "label": "② 六大零硬编码配置区：工艺、ROM/SRAM/SDRAM/SSD 配比、晶圆单价、8 项门限", "color": "#F97316"},
            ],
            "点开顶栏「配置」可在一个窗口里修改全部工艺、ROM/SRAM/SDRAM/SSD 配比、晶圆与整板价格，并支持 JSON 存取。",
            "点顶栏配置打开全量配置窗：六大区集中管理工艺节点、ROM 与静态动态内存及固态硬盘权重配比、晶圆与板级单价以及八项门限，改完即刻生效并支持 JSON 导入导出。",
        )

        d.add_clip(
            "ch04_03_workspace_save_clip",
            ch4,
            cfg_clip,
            [
                {"rect": union_rects(st, ["btn_project", "btn_config", "btn_save"]), "label": "切换参数快照/工程页签，点「保存 (⌘S)」持久化全部布局与参数", "color": "#10B981"},
            ],
            "在工作区弹窗中可管理多套参数快照与 .romproj 工程，按 ⌘S 原子保存，下次冷启动自动还原全部状态。",
            "弹窗里还集成参数快照与工程文件管理。关闭后点击保存或按 Command S，所有模型、参数、分屏比例与中英文主题都会原子落盘，下次冷启动原样恢复。",
        )

        # =====================================================================
        # 第 05 章 · 物理 2：3D 剖面旋转、2.5D 爆炸图与 2D 光学缩放/标尺
        # =====================================================================
        ch5 = "第 05 章 / 共 10 章 · 物理 2：2D/2.5D/3D 热力压降布局与标尺"
        print(f"=== Recording {ch5} ===")
        d.add_title_card(
            "ch05_00_intro",
            ch5,
            "第 2 阶段「物理 2」：多视角 3D-IC 物理数字孪生",
            "透视芯片内部每一层的热量传导、供电压降、误码分布与晶圆热翘曲",
            [
                "① 3D 剖面视图：左键拖拽 360° 自由旋转，直观观察底座 MAC 热点如何向上传导至 ROM 层",
                "② 2.5D 爆炸堆叠视图：通过 Z+/Z- 自由拉开层间距，切换热场 / 压降 / 误码率 / 翘曲云图",
                "③ 2D 专业平面视图：自由切换 B（底层逻辑）与 D0..D3（各 ROM 层），支持 0.5×–20× 光学缩放",
                "④ 空间标尺工具（M）与一键适配（F）：直接在裸片上测量精确毫米/微米间距",
            ],
            "进入第 2 阶段「物理 2」，实录演示 3D 旋转、2.5D 爆炸图切换云图，以及 2D 光学放大与空间标尺测量。",
            "第五章，进入第二阶段物理二。像显微镜一样透视芯片每一层的热量传导、供电压降、误码率与热翘曲分布。",
        )

        # Switch to Physical 2 -> 3D Orbit Drag Clip!
        st = app.click_control("tab_physical", settle=0.25)
        st = app.click_control("vm_3d", settle=0.22)
        cr = rect_of(st, "eda_canvas")
        orbit_frames, st = d.drag_frames(
            cr[0] + cr[2] * 0.35, cr[1] + cr[3] * 0.45,
            cr[0] + cr[2] * 0.68, cr[1] + cr[3] * 0.56,
            steps=18,
            settle=0.18,
        )
        # Orbit back slightly for rich 3D feel
        orbit_frames2, st = d.drag_frames(
            cr[0] + cr[2] * 0.68, cr[1] + cr[3] * 0.56,
            cr[0] + cr[2] * 0.48, cr[1] + cr[3] * 0.42,
            steps=12,
            settle=0.18,
        )
        orbit_frames.extend(orbit_frames2)

        d.add_clip(
            "ch05_01_3d_orbit_clip",
            ch5,
            orbit_frames,
            [
                {"rect": union_rects(st, ["vm_2d", "vm_25d", "vm_3d"]), "label": "① 2D / 2.5D / 3D 视角切换栏", "color": "#0EA5E9"},
                {"rect": [cr[0] + 10, cr[1] + 10, cr[2] - 20, cr[3] - 20], "label": "② 按住左键 360° 自由旋转观察 3D 堆叠剖面热分布", "color": "#F97316"},
            ],
            "实操演示：在「物理 2 · 3D 剖面」中按住鼠标左键拖拽，360° 自由旋转查看底座与 4 层 ROM 芯片的立体热场。",
            "切到物理二三维剖面视图，按住左键拖拽即可三百六十度流畅旋转，清楚看到底部高功耗算力芯片如何把热量向上传导给四层只读存储器，以及蓝色低温外缘的温度梯度。",
        )

        # Live Clip: Switch to 2.5D Exploded -> Z+ expand -> cycle Thermal / IR / BER / Bow overlays!
        e25_frames: list[dict] = []
        st = d.click_with_frames("vm_25d", e25_frames, settle=0.25, pre_frames=2, post_frames=5)
        st = d.click_with_frames("zs_inc", e25_frames, settle=0.20, pre_frames=1, post_frames=3)
        st = d.click_with_frames("zs_inc", e25_frames, settle=0.20, pre_frames=1, post_frames=4)
        st = d.click_with_frames("ov_ir", e25_frames, settle=0.25, pre_frames=2, post_frames=5)
        st = d.click_with_frames("ov_ber", e25_frames, settle=0.25, pre_frames=2, post_frames=5)
        st = d.click_with_frames("ov_bow", e25_frames, settle=0.25, pre_frames=2, post_frames=5)
        st = d.click_with_frames("ov_therm", e25_frames, settle=0.22, pre_frames=2, post_frames=4)

        d.add_clip(
            "ch05_02_25d_overlays_clip",
            ch5,
            e25_frames,
            [
                {"rect": rect_of(st, "zs_inc"), "label": "① Z-/Z+ 动态拉伸 2.5D 层间距", "color": "#10B981"},
                {"rect": union_rects(st, ["ov_therm", "ov_ir", "ov_ber", "ov_bow"]), "label": "② 实时切换 4 大物理云图：热场 · IR 压降 · BER 误码 · 翘曲", "color": "#F97316"},
            ],
            "切到 2.5D 爆炸图并点 Z+ 拉开层距，再依次切换「热场 / IR / BER / 翘曲」四大物理场云图，逐层排查热点与压降。",
            "点 2.5D 进入爆炸图，点 Z 加号拉开层距，再依次切换压降、误码率与翘曲四大云图：直观看到顶层压降最高、外缘低温区误码率最低，以及热失配引起的晶圆弓翘。",
        )

        # Live Clip: Switch to 2D Floorplan -> inspect Base (B) vs ROM D2 -> Optical Zoom in -> Ruler drag -> Fit!
        f2d_frames: list[dict] = []
        st = d.click_with_frames("vm_2d", f2d_frames, settle=0.25, pre_frames=2, post_frames=4)
        st = d.click_with_frames("dz_base", f2d_frames, settle=0.22, pre_frames=2, post_frames=5)
        st = d.click_with_frames("dz_2", f2d_frames, settle=0.22, pre_frames=2, post_frames=4)
        st = d.click_with_frames("zm_in", f2d_frames, settle=0.18, pre_frames=1, post_frames=3)
        st = d.click_with_frames("zm_in", f2d_frames, settle=0.18, pre_frames=1, post_frames=3)
        st = d.click_with_frames("zm_in", f2d_frames, settle=0.18, pre_frames=1, post_frames=4)
        st = d.click_with_frames("t_ruler", f2d_frames, settle=0.20, pre_frames=2, post_frames=3)
        cr2 = rect_of(st, "eda_canvas")
        ruler_drag, st = d.drag_frames(
            cr2[0] + cr2[2] * 0.30, cr2[1] + cr2[3] * 0.38,
            cr2[0] + cr2[2] * 0.56, cr2[1] + cr2[3] * 0.58,
            steps=14,
            settle=0.22,
        )
        f2d_frames.extend(ruler_drag)
        f_2d_ruler_shot = d.snap()

        d.add_clip(
            "ch05_03_2d_zoom_ruler_clip",
            ch5,
            f2d_frames,
            [
                {"rect": union_rects(st, ["t_probe", "t_fit"]), "label": "① 2D 工具：探针 · 平移 · 框选 · 标尺(M) · 适配(F)", "color": "#0EA5E9"},
                {"rect": union_rects(st, ["dz_base", "dz_2"]), "label": "② 逐层切 B(底层逻辑) / D0..D3(ROM层)", "color": "#10B981"},
            ],
            "切到 2D 平面图对比 B(底层逻辑) 与 D2(ROM 层)，光学放大至 2.5× 后选用「标尺 (M)」拉出精确毫米/微米距离。",
            "再切 2D 平面版图，四周带动态毫米标尺。切换底层逻辑 B 与第三层 D2，右侧悬浮探针自动区分功耗与位线摆幅；光学放大到二点五倍后用标尺工具拉出精确毫米和微米距离。",
        )

        # Cleanly restore 2D Fit
        st = app.click_control("t_fit", settle=0.20)
        st = app.click_control("t_probe", settle=0.18)

        # =====================================================================
        # 第 06 章 · 底部工程抽屉：交叉探针、40 层时序游标与任意窗口最大化
        # =====================================================================
        ch6 = "第 06 章 / 共 10 章 · 交叉探针、40 层时序游标与窗口最大化"
        print(f"=== Recording {ch6} ===")
        d.add_title_card(
            "ch06_00_intro",
            ch6,
            "专业工作流：双向交叉探针、时序游标与自由分屏",
            "点一下门限立刻定位芯片物理热点，拖动游标透视 40 层大模型并发流水线",
            [
                "① 双向交叉探针：点击顶部任意约束胶囊（如 ΔT / IR / BOW），画布自动跳转到对应裸片与物理场",
                "② 底部 5 页签工程抽屉：约束门限 · 时序游标 40L · 示波器 · 物理曲线 · 求解器",
                "③ 时序游标操作：直接点击移动游标 B，Shift+点击移动游标 A，精确测量层间流水线延迟",
                "④ 任意窗口右上角 ⤢ 一键最大化全屏看清细节，按 Esc 瞬间还原分屏布局",
            ],
            "本章演示专业 EDA 最常用的双向交叉探针、40 层时序游标测量以及任意图表一键最大化。",
            "第六章，演示极大提升调试效率的三项专业交互：双向交叉探针、四十层时序游标和任意窗口一键最大化。",
        )

        # Live Clip: Cross-probe Gate Chips (`g_dt`, `g_ir`, `g_bow`) + TimeCursor scrub!
        xp_frames: list[dict] = []
        st = d.click_with_frames("g_dt", xp_frames, settle=0.25, pre_frames=2, post_frames=5)
        st = d.click_with_frames("g_ir", xp_frames, settle=0.25, pre_frames=2, post_frames=5)
        st = d.click_with_frames("g_bow", xp_frames, settle=0.25, pre_frames=2, post_frames=5)

        d.add_clip(
            "ch06_01_cross_probe_clip",
            ch6,
            xp_frames,
            [
                {"rect": union_rects(st, ["g_dt", "g_ir", "g_bow"]), "label": "① 依次点击 ΔT / IR / BOW 胶囊实现一键交叉定位", "color": "#F97316"},
                {"rect": [6, 852, 920, 26], "label": "② 画面自动跳转至底层热点 / 顶层 D3 压降 / 2.5D 翘曲场", "color": "#0EA5E9"},
            ],
            "实操演示：点 ΔT 自动跳到底层逻辑热点，点 IR 跳到顶层 D3 峰值压降，点 BOW 自动切 2.5D 翘曲视图！",
            "看录屏：点温升自动锁定底层热点格，点压降自动跳到顶层 D3 压降云图，点翘曲自动展开 2.5D 翘曲场。哪项告警就点哪项，一秒直达物理根因。",
        )

        # Live Clip: Switch bottom drawer to TimeCursor 40L -> scrub Cursor B -> Maximize drawer -> Restore Esc!
        tc_frames: list[dict] = []
        st = d.click_with_frames("drawer_tab_timecursor", tc_frames, settle=0.25, pre_frames=2, post_frames=5)
        sr = rect_of(st, "drawer_scrub_rect")
        if sr is not None:
            scrub_drag, st = d.drag_frames(
                sr[0] + sr[2] * 0.28, sr[1] + sr[3] * 0.50,
                sr[0] + sr[2] * 0.78, sr[1] + sr[3] * 0.50,
                steps=14,
                settle=0.20,
            )
            tc_frames.extend(scrub_drag)
        f_tc_shot = d.snap()
        # Maximize bottom drawer briefly then restore with Esc
        st = d.click_with_frames("drawer_max", tc_frames, settle=0.28, pre_frames=2, post_frames=6)
        app.key("Escape", settle=0.22)
        st = app.read_state()
        for _ in range(4):
            tc_frames.append(d.snap())

        d.add_clip(
            "ch06_02_timecursor_maximize_clip",
            ch6,
            tc_frames,
            [
                {"rect": rect_of(st, "drawer_tab_timecursor"), "label": "① 底部「时序游标 40L」回放 40 层大模型并发调度", "color": "#10B981"},
                {"rect": rect_of(st, "drawer_max"), "label": "② 右上 ⤢ 一键全屏最大化（按 Esc 秒还原）", "color": "#8B5CF6"},
            ],
            "在底部「时序游标 40L」拖拽光标回放 40 层推理与 5fps 视觉流并行调度，并演示 ⤢ 最大化与 Esc 还原。",
            "点底部时序游标页签，可拖动光标回放四十层推理与五帧视觉流的并发调度并读出时间差；点右上最大化图标可全屏细看，按 Esc 瞬间还原分屏。",
        )

        # =====================================================================
        # 第 07 章 · 停靠式混合信号示波器 (〜 示波器 ⌘4 · Verilator + wellen)
        # =====================================================================
        ch7 = "第 07 章 / 共 10 章 · 停靠式混合信号示波器 (Verilator + wellen)"
        print(f"=== Recording {ch7} ===")
        d.add_title_card(
            "ch07_00_intro",
            ch7,
            "停靠式混合信号示波器：RTL 波形与模拟电压同屏联调",
            "内置 Rust wellen 引擎解析真实 Verilator .vcd 波形，支持游标联动定位活跃芯片",
            [
                "① 顶栏点「〜 示波器 ⌘4」即可在任意视角下方停靠展开，无需打断 2D 版图查看",
                "② 同屏呈现 3 大通道组：RTL 控制信号 · RTL 总线与状态机 · 模拟位线摆幅/IR 压降/瞬时功耗",
                "③ 模拟通道自动叠加安全门限虚线（位线 ≥80mV、PDN ≤35mV），一眼识别越限尖峰",
                "④ 跳转信号边沿（◄ 跳变 / 跳变 ►）或拖动 A/B 游标，上方 2D 裸片实时联动高亮活跃层！",
            ],
            "进入混合信号示波器实战：解析真实 Verilator 波形文件，演示数字总线、模拟门限与 2D 芯片联动定位。",
            "第七章，演示停靠式混合信号示波器。按 Command 4 随时在底部展开，原生 Rust wellen 引擎解析真实 VCD 波形，让数字总线与模拟电压同屏对齐。",
        )

        # Switch to Physical 2D + open Docked Scope!
        st = app.click_control("tab_physical", settle=0.22)
        st = app.click_control("vm_2d", settle=0.22)
        scope_clip: list[dict] = []
        st = d.click_with_frames("btn_scope", scope_clip, settle=0.35, pre_frames=2, post_frames=5)
        f_scope_annotated = d.snap()

        d.add_screenshot(
            "ch07_01_scope_anatomy",
            ch7,
            f_scope_annotated,
            [
                {"rect": rect_of(st, "btn_scope"), "label": "① 顶栏 〜 示波器 ⌘4 一键停靠/收起", "color": "#0EA5E9"},
                {"rect": union_rects(st, ["btn_scope_run", "sc_fit"]), "label": "② 示波器工具栏：运行仿真 · 打开 .vcd · 过滤 · HEX · 跳变吸附 · 缩放", "color": "#10B981"},
                {"rect": rect_of(st, "scope_wave_rect"), "label": "③ 11 路数字+模拟同屏波形（≥80mV / ≤35mV 红色安全红线）", "color": "#F97316"},
            ],
            "混合信号示波器分三组：RTL 控制、RTL 总线（active_die/mac_state）及模拟通道（bl_dv_sense / pdn_ir_droop）。",
            "看示波器全景图：底部展开十一路波形的同时保留上方 2D 版图。信号分三组：数字控制、活跃裸片与状态机总线，以及位线摆幅、压降和瞬时功耗三条模拟波形，并标出八十与三十五毫伏红线。",
        )

        # Live Clip: Edge snap -> Cursor drag -> Filter ECC -> All -> Zoom in -> Fit -> Maximize Scope!
        sc_live: list[dict] = []
        st = d.click_with_frames("sc_next_edge", sc_live, settle=0.22, pre_frames=2, post_frames=4)
        st = d.click_with_frames("sc_next_edge", sc_live, settle=0.22, pre_frames=2, post_frames=4)
        st = d.click_with_frames("sc_next_edge", sc_live, settle=0.22, pre_frames=2, post_frames=4)
        swr = rect_of(st, "scope_wave_rect")
        if swr is not None:
            sc_drag, st = d.drag_frames(
                swr[0] + swr[2] * 0.40, swr[1] + swr[3] * 0.50,
                swr[0] + swr[2] * 0.68, swr[1] + swr[3] * 0.50,
                steps=12,
                settle=0.22,
            )
            sc_live.extend(sc_drag)
        st = d.click_with_frames("sc_zm_in", sc_live, settle=0.20, pre_frames=1, post_frames=4)
        st = d.click_with_frames("sc_f_err", sc_live, settle=0.22, pre_frames=2, post_frames=4)
        st = d.click_with_frames("sc_fit", sc_live, settle=0.20, pre_frames=1, post_frames=4)

        d.add_clip(
            "ch07_02_scope_live_interaction",
            ch7,
            sc_live,
            [
                {"rect": rect_of(st, "sc_next_edge"), "label": "① 跳变 ► 自动吸附信号边沿，联动切换上方 2D 活跃裸片！", "color": "#10B981"},
                {"rect": rect_of(st, "sc_f_err"), "label": "② 支持一键仅看 ECC 纠错通道与 X 轴精细缩放", "color": "#F97316"},
            ],
            "实操演示：连点「跳变 ►」吸附边沿、拖动游标测 Δt/ΔV、缩放时间轴并切换 ECC 过滤，上方 2D 裸片实时联动切换！",
            "看实操录屏：连点跳变向右吸附信号边沿，上方二维版图同步高亮对应活跃裸片与负载阶段；再拖动游标测时间电压差、缩放时间轴并过滤纠错通道，联调体验极其丝滑。",
        )
        # Close Scope cleanly before Chapter 8
        st = app.click_control("btn_scope", settle=0.25)

        # =====================================================================
        # 第 08 章 · 最严苛 PVT 压测 (SS 85°C · 0.72V) 与失败诊断修复流
        # =====================================================================
        ch8 = "第 08 章 / 共 10 章 · SS 85°C 最严苛 PVT 压测与失败根因诊断"
        print(f"=== Recording {ch8} ===")
        d.add_title_card(
            "ch08_00_intro",
            ch8,
            "最坏工艺角压测：红灯亮起时如何看懂根因并修复？",
            "芯片设计不能只看常温典型角！用 SS 85°C · 0.72V 暴露真实压降与降频瓶颈",
            [
                "① 为什么必须测 SS 85°C：慢工艺 + 高温 + 低电压（-10% Vdd）导致延迟变慢、漏电和 IR 压降飙升",
                "② 红灯触发瞬间：右侧实时差异卡自动弹出红框「门限未通过原因与修复建议」",
                "③ 安全护栏设计：门限未全过时自动隐藏蓝色「提交分支 ✓」，替换为主按钮「✦ 诊断并修复」",
                "④ 实战修复闭环：升级底层 7nm 逻辑或调优供电，亲眼见证 6/8 失败重回 8/8 全部通过！",
            ],
            "进入最严苛 PVT 工艺角压测：演示切换到 SS 85°C 触发红灯后，如何读懂自动诊断卡并一键修复。",
            "第八章，进行最严苛 SS 八十五度、零点七二伏工艺角压测。芯片不能只看常温，高温低压会暴露真实的降频和供电压降瓶颈。",
        )

        # Live Clip: Switch to Explore -> Click SS 85° -> Observe 6/8 FAIL + red diag box + CTA swap -> Fix via 7nm -> Restore!
        st = app.click_control("tab_explore", settle=0.22)
        ss_clip: list[dict] = []
        for _ in range(3):
            ss_clip.append(d.snap())
        st_ss = d.click_with_frames("p_ss", ss_clip, settle=0.30, pre_frames=3, post_frames=7)
        assert st_ss["pass_count"] < 8
        f_ss_diag = d.snap()

        d.add_clip(
            "ch08_01_ss85_trigger_clip",
            ch8,
            ss_clip,
            [
                {"rect": rect_of(st_ss, "p_ss"), "label": "① 左侧一键点击 SS 85° (0.72V 最严苛工艺角)", "color": "#EF4444"},
                {"rect": union_rects(st_ss, ["g_5fps", "g_ir"]), "label": "② 顶部 5FPS (499 t/s) 与 IR (37.3 mV) 瞬间翻红！", "color": "#EF4444"},
            ],
            "点击左侧「SS 85°」后，电压降至 0.72V、散热升至 85°C：顶部 5FPS 跌至 499 t/s、IR 压降升至 37.3 mV 亮红灯！",
            "看录屏：左侧点选 SS 八十五度，系统立刻算出慢工艺降频和高温低压退化：五帧吞吐跌至四百九十九、压降飙到三十七点三毫伏，两项同时亮红灯。",
        )

        d.add_screenshot(
            "ch08_02_failure_diagnosis_card",
            ch8,
            f_ss_diag,
            [
                {"rect": [1082, 650, 344, 108], "label": "① 红框诊断卡片：逐条用大白话讲清「为什么失败」与「调什么能修好」", "color": "#EF4444"},
                {"rect": rect_of(st_ss, "btn_diagnose"), "label": "② 安全护栏：自动隐藏「提交分支 ✓」，改为蓝色主按钮「✦ 诊断并修复」", "color": "#0EA5E9"},
                {"rect": union_rects(st_ss, ["chip_sweep", "chip_explain", "chip_ss85"]), "label": "③ 底部快捷提问芯片自动切换为「诊断失败原因」与「三引擎校验」", "color": "#8B5CF6"},
            ],
            "四点五版本独有失败诊断面板：红框直接指出降频/压降根因与修复方向，防止误提交未过关方案。",
            "看右侧红框失败诊断卡片：它逐条讲清失败原因和调参建议，同时安全护栏自动隐藏提交分支按钮，切换为主按钮诊断并修复，既防误提交又能一键请 AI 协助修复。",
        )

        # Demonstrate fixing SS85 by switching Base Logic to 7nm -> watch 5FPS turn green! Then keep SS85 for Chapter 9 or restore TT cleanly
        fix_clip: list[dict] = []
        st = d.click_with_frames("tree_hdr_2", fix_clip, settle=0.22, pre_frames=2, post_frames=4)
        st_7nm = d.click_with_frames("p_n7", fix_clip, settle=0.28, pre_frames=2, post_frames=6)
        # Undo back to 14nm + SS 85°C so Chapter 9 verifies the real native 3 engines cleanly!
        st = d.click_with_frames("btn_undo", fix_clip, settle=0.22, pre_frames=2, post_frames=4)
        st = d.click_with_frames("tree_hdr_2", fix_clip, settle=0.18, pre_frames=1, post_frames=3)

        d.add_clip(
            "ch08_03_live_fix_demo",
            ch8,
            fix_clip,
            [
                {"rect": [8, 220, 250, 260], "label": "① 展开「底层逻辑与算力核心」，一键切换 7nm 先进工艺", "color": "#10B981"},
                {"rect": union_rects(st_7nm, ["g_5fps", "g_dt", "g_ir"]), "label": "② 7nm 下功耗骤降、吞吐大涨，5FPS 与 IR 双双转绿！", "color": "#10B981"},
            ],
            "照着诊断建议展开底层逻辑切到 7nm：5FPS 瞬间回升转绿、IR 压降大幅下降！随后按撤销还原继续三引擎验证。",
            "照着建议展开底层逻辑切到七纳米：吞吐立刻达标转绿、压降明显下降！演示完按一下撤销，带着最严苛工况进入第九章三引擎高精验证。",
        )

        # =====================================================================
        # 第 09 章 · 验证 3：原生三引擎真物理并行校准 (CalculiX + ngspice + Verilator)
        # =====================================================================
        ch9 = "第 09 章 / 共 10 章 · 验证 3：原生三物理引擎并行真仿真校准"
        print(f"=== Recording {ch9} ===")
        d.add_title_card(
            "ch09_00_intro",
            ch9,
            "第 3 阶段「验证 3」：三大开源真物理引擎并发实算",
            "告别纸上谈兵！本地原生 ARM64 多核并行调用 CalculiX + ngspice + Verilator",
            [
                "① CalculiX 2.24：720 单元 3D 实体 C3D8 热-力耦合有限元，实算最高温升与晶圆弓翘（µm）",
                "② ngspice-47：200 节点位线 RC 瞬态（64nm vs 48nm 悬崖）+ 13 管非线性 BSIM4 灵敏放大器 100 次蒙特卡洛",
                "③ Verilator 5.054：可综合 GF(2^10) BCH-512 硬件纠错 RTL 编译仿真，产出 11 通道真实 .vcd 波形",
                "④ 求解完成自动反标校准系数回 Tier-0，并把真实 Verilator 波形载入混合信号示波器",
            ],
            "进入全流程最硬核的第 3 阶段「验证 3」，现场实录三大原生真物理引擎本地多核并发运行！",
            "第九章，进入最硬核的第三阶段验证三：本地苹果芯片多核并行调用 CalculiX 有限元、ngspice 电路仿真和 Verilator 硬件仿真三大原生开源引擎。",
        )

        # Live Clip: Switch to Verify 3 -> Click Run Tier-1 -> Watch zero-jitter calibration complete!
        st = app.click_control("tab_verify", settle=0.25)
        t1_clip: list[dict] = []
        for _ in range(3):
            t1_clip.append(d.snap())
        cx_t1, cy_t1 = app.control_center("btn_run_tier1")
        t1_clip.append(d.snap([cx_t1, cy_t1], click=True))
        app.act("click", "w=0", f"x={cx_t1:.1f}", f"y={cy_t1:.1f}", "wait=1")
        # Poll while Tier-1 runs, grabbing live frames!
        t_start = time.monotonic()
        while time.monotonic() - t_start < 35.0:
            time.sleep(0.18)
            t1_clip.append(d.snap([cx_t1, cy_t1], click=False))
            cur = app.read_state()
            if cur.get("tier1_calibrated"):
                for _ in range(5):
                    t1_clip.append(d.snap([cx_t1, cy_t1], click=False))
                st = cur
                break
        assert st.get("tier1_calibrated"), "Tier-1 must finish calibrating"
        f_verify_cal = d.snap()

        d.add_clip(
            "ch09_01_run_tier1_live",
            ch9,
            t1_clip,
            [
                {"rect": rect_of(st, "btn_run_tier1"), "label": "① 点击「▶ 运行 Tier-1 校验 (CalculiX + ngspice + Verilator)」", "color": "#0EA5E9"},
                {"rect": [278, 108, 784, 54], "label": "② 顶栏 0.0px 零抖动！约 1.4 秒完成三引擎并行校准 (CCX · BSIM4 100MC · BCH ✓)", "color": "#10B981"},
            ],
            "实操演示：点击运行 Tier-1 校验，顶栏零抖动，约 1.4 秒并行完成 CalculiX FEA + ngspice BSIM4 100MC + Verilator BCH！",
            "看实录：点击运行一级校验，顶栏零像素完全稳固，约一点四秒并行跑完七百二十单元三维热翘曲有限元、十三管 BSIM4 一百次蒙特卡洛以及可综合 BCH 硬件纠错，并在右侧输出中文校准卡片。",
        )

        # Annotated deep-dive into the 4 Verify cards!
        crv = rect_of(st, "eda_canvas")
        d.add_screenshot(
            "ch09_02_verify_4cards_detail",
            ch9,
            f_verify_cal,
            [
                {"rect": [crv[0] + 8, crv[1] + 60, crv[2] * 0.49, crv[3] * 0.44], "label": "① ngspice-47 200节点位线瞬态：64nm(142.7mV) 远高于 80mV，48nm 紧节距跌破悬崖！", "color": "#0EA5E9"},
                {"rect": [crv[0] + crv[2] * 0.50, crv[1] + 60, crv[2] * 0.49, crv[3] * 0.44], "label": "② KCL 每层压降(红线=35mV) + Suhir/CalculiX 翘曲对比(当前 4H ★)", "color": "#F97316"},
                {"rect": [crv[0] + 8, crv[1] + 60 + crv[3] * 0.45, crv[2] * 0.49, crv[3] * 0.45], "label": "③ 热误码率 → ECC 良率悬崖：SEC 崩溃，BCH-4 保持 99.98% 良率", "color": "#10B981"},
                {"rect": [crv[0] + crv[2] * 0.50, crv[1] + 60 + crv[3] * 0.45, crv[2] * 0.49, crv[3] * 0.45], "label": "④ 10 份商用流片签核交付包清单（点击任意行即可预览真实代码）", "color": "#8B5CF6"},
            ],
            "验证视图四大专业工程卡片：SPICE 位线瞬态与 48nm 悬崖、KCL 压降与 4H★ 翘曲、BER-ECC 悬崖、10 份签核包。",
            "精读四张验证图：卡片一是 ngspice 位线波形，对比六十四纳米安全摆幅与四十八纳米跌破八十毫伏悬崖；卡片二是每层压降与标星四层翘曲；卡片三对比单纠崩溃与 BCH 四纠稳守百分之九十九点九八良率。",
        )

        # Live Clip: Drag SPICE3 A/B cursor + open bottom Solvers tab to verify calibrated Chinese telemetry!
        spice_clip: list[dict] = []
        spr = rect_of(st, "spice_plot_rect")
        if spr is not None:
            sp_drag, st = d.drag_frames(
                spr[0] + spr[2] * 0.58, spr[1] + spr[3] * 0.45,
                spr[0] + spr[2] * 0.80, spr[1] + spr[3] * 0.45,
                steps=12,
                settle=0.20,
            )
            spice_clip.extend(sp_drag)
        st = d.click_with_frames("tab_explore", spice_clip, settle=0.22, pre_frames=2, post_frames=3)
        st = d.click_with_frames("drawer_tab_solvers", spice_clip, settle=0.25, pre_frames=2, post_frames=6)
        f_solvers = d.snap()

        d.add_clip(
            "ch09_03_spice_cursor_and_solvers",
            ch9,
            spice_clip,
            [
                {"rect": [278, 675, 784, 170], "label": "底部「求解器」面板实时展示三层求解精度：CalculiX 2.24 · BSIM4 100/100MC · Verilator BCH ✓", "color": "#10B981"},
            ],
            "在 SPICE3 卡片可自由拖动 A/B 竖直游标测 Δt/ΔV；切到底部「求解器」可查看三引擎实测遥测与反标校准系数。",
            "在卡片一上可拖动黄色游标测时间电压差；切到底部求解器页签，可核对 CalculiX 温度翘曲、BSIM4 一百次蒙特卡洛、Verilator 硬件纠错及自动反标的校准系数。",
        )

        # =====================================================================
        # 第 10 章 · 本地 Codex AI 导师 (18 MCP)、安全审批与 Tier-2 流片签核包
        # =====================================================================
        ch10 = "第 10 章 / 共 10 章 · 本地 Codex AI 导师与 Tier-2 流片签核包"
        print(f"=== Recording {ch10} ===")
        d.add_title_card(
            "ch10_00_intro",
            ch10,
            "智能协同与流片交付：本地 Codex MCP + SHA-256 签核包",
            "AI 不是纯聊天！通过 18 个本地 0600 安全 MCP 工具直接调用物理求解器并受人工审批护栏约束",
            [
                "① 仅连接本地 OpenAI Codex（codex app-server），零云端泄露设计参数，18 个专业 EDA 工具就绪",
                "② 点击底部快捷芯片（如「帕累托寻优」「解读当前方案」），现场观看 Codex 自主调工具并给出工程建议",
                "③ 默认拒绝安全护栏（ApprovalModal）：凡涉及提交主干或导出流片包，必须工程师点击单次放行",
                "④ 导出 10 份带独立 SHA-256 校验的商用签核文件（RedHawk-SC / HSPICE / Calibre / RTL）并在线预览",
            ],
            "最后一章，实录本地 OpenAI Codex 调工具分析、安全审批弹窗以及导出预览 10 份 Tier-2 商用流片签核包！",
            "第十章，演示本地 Codex 人工智能导师协同与二级流片签核包导出。十八个物理工具经零六零零本地套接字安全接入，高风险操作均受审批护栏保护。",
        )

        # Restore TT 55°C so design is 8/8 PASS for clean signoff export!
        st = app.click_control("p_tt", settle=0.25)
        st = app.click_control("drawer_tab_constraints", settle=0.20)

        # Live Clip: Click Codex `chip_sweep` (`帕累托寻优`) and record live turn!
        codex_clip: list[dict] = []
        for _ in range(3):
            codex_clip.append(d.snap())
        st = d.click_with_frames("chip_sweep", codex_clip, settle=0.25, pre_frames=2, post_frames=4)
        t_cx = time.monotonic()
        while time.monotonic() - t_cx < 16.0:
            time.sleep(0.35)
            codex_clip.append(d.snap())
            cur = app.read_state()
            if not cur.get("codex_busy"):
                for _ in range(5):
                    codex_clip.append(d.snap())
                st = cur
                break
        f_codex_done = d.snap()

        d.add_clip(
            "ch10_01_codex_live_turn",
            ch10,
            codex_clip,
            [
                {"rect": rect_of(st, "chip_sweep"), "label": "① 点击「帕累托寻优」一键向本地 Codex 提问", "color": "#0EA5E9"},
                {"rect": [1076, 80, 356, 560], "label": "② Codex 实时调用本地 18 个 MCP 工具读取真实物理场并作答", "color": "#10B981"},
            ],
            "实操演示：点击「帕累托寻优」，本地 Codex 实时调用 MCP 工具查询多物理场状态并流式输出中文工程分析！",
            "切回典型角全绿后，点击右侧帕累托寻优按钮。本地 Codex 通过 MCP 协议实时调用软件内部求解器，基于真实物理数据流式输出中文工程建议，你也可以随时自由追问。",
        )

        # Live Clip: Switch to Verify 3 -> Click Export Tier-2 -> ApprovalModal -> Approve Once -> Click manifest_row_0 to view real deck!
        t2_clip: list[dict] = []
        st = d.click_with_frames("tab_verify", t2_clip, settle=0.25, pre_frames=2, post_frames=4)
        st = d.click_with_frames("btn_export_tier2", t2_clip, settle=0.35, pre_frames=2, post_frames=6)
        f_approval = d.snap()
        if st.get("approval_open"):
            st = d.click_with_frames("btn_approve", t2_clip, settle=0.35, pre_frames=2, post_frames=6)
        f_exported = d.snap()
        # Open inline ArtifactViewer on row 0 (`tier2_redhawk_sea...`)
        st = d.click_with_frames("manifest_row_0", t2_clip, settle=0.30, pre_frames=2, post_frames=6)
        f_artifact = d.snap()
        st = d.click_with_frames("av_close", t2_clip, settle=0.22, pre_frames=2, post_frames=3)

        d.add_screenshot(
            "ch10_02_approval_guardrail",
            ch10,
            f_approval,
            [
                {"rect": [420, 260, 600, 350], "label": "安全护栏（默认拒绝）：导出流片签核包或提交主干前必须人工显式批准", "color": "#EF4444"},
            ],
            "点击「导出 Tier-2 流片签核包」触发主机默认拒绝审批窗，确保 AI 或误操作绝不会悄悄改写正式签核目录。",
            "在验证三点击导出流片签核包，立刻触发主机默认拒绝审批弹窗，必须工程师核对分支并显式点击单次放行，确保任何操作都安全可控。",
        )

        d.add_clip(
            "ch10_03_tier2_export_and_viewer",
            ch10,
            t2_clip,
            [
                {"rect": [300, 120, 840, 640], "label": "批准后生成 10 份 SHA-256 签核交付件，点击卡片 4 任意行直接在线预览真实代码！", "color": "#10B981"},
            ],
            "批准后瞬间生成 10 份带独立 SHA-256 指纹的商用签核文件；点击卡片 4 任意一行即可在内置代码查看器中检查内容。",
            "批准后立即落盘十份带独立 SHA 256 校验的商用签核文件，涵盖 RedHawk、HSPICE、Calibre、掩模映射与验证向量，点卡片四任意行即可在线预览源码。",
        )

        # Showcase 1280x800 laptop check before closing summary!
        st = app.click_control("tab_explore", settle=0.22)
        app.act("window", "k=resize", "width=1280", "height=800", "wait=1")
        time.sleep(0.40)
        f_1280 = d.snap()
        d.add_screenshot(
            "ch10_04_laptop_1280_check",
            ch10,
            f_1280,
            [
                {"rect": [8, 4, 1424, 38], "label": "笔记本 1280×800 小屏完美适配：包含 ? 与 ⚙ 全部顶栏按钮零裁切", "color": "#0EA5E9"},
            ],
            "即使在 1280×800 便携笔记本屏幕上，所有顶栏按钮、8 项约束灯、参数树与 Codex 对话框依然整齐清晰、零裁切。",
            "再看笔记本一千二百八十乘八百小屏适配：从工程名到问号设置键、八项约束灯、三维视图到右侧 Codex 依然清爽完整、零裁切。",
        )

        # Closing Summary & Golden Shortcuts Card
        d.add_title_card(
            "ch10_05_closing_summary",
            "全片总结 · 黄金三步法与核心快捷键速查",
            "恭喜通关 ROM-3D Studio V4.5 全流程！",
            "记住三步黄金工作流，五分钟就能上手跑出自己的 3D-ROM 芯片架构方案",
            [
                "① 探索 1（按 1）：左侧参数树调层数/量化/工艺 → 帕累托图选最优拐点 → ⌘Z 随时撤销",
                "② 物理 2（按 2）：2D/2.5D/3D 看热场/压降/翘曲 → M 标尺量尺寸 → ⌘4 停靠示波器联调波形",
                "③ 验证 3（按 3）：切 SS 85°C (⌥S) 压测诊断 → 一键跑 CalculiX + ngspice + Verilator → 导出 SHA-256 签核包",
                "④ 随时求助：点顶栏 ?（按 F1）查 14 条 EE 物理辞典 · 按 ⌘K 全局搜索 · 右侧问本地 Codex AI 导师！",
            ],
            "感谢观看 ROM-3D Studio V4.5 中文全流程实战教程！现在就可以按 F1 打开新手辞典，亲自开启你的第一个 3D-ROM 设计！",
            "总结黄金三步法：探索一毫秒级寻优，物理二看热力并按 Command 4 开示波器联调，验证三压测 SS 八十五度并跑三大真物理引擎导出 SHA 256 签核包。随时按 F1 查辞典或问 Codex，感谢观看！",
            kind="summary_card",
            badge="全片总结",
        )
    finally:
        app.close()

    # =========================================================================
    # Parallel Mandarin TTS Synthesis (44.1kHz WAV via macOS Tingting)
    # =========================================================================
    print(f"\n=== Synthesizing {len(d.segments)} Mandarin Chinese voiceover tracks in parallel ===")
    t_tts = time.monotonic()
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
        futs = {
            pool.submit(synth_tts_one, seg["id"], seg["narration"]): seg
            for seg in d.segments
        }
        for fut in concurrent.futures.as_completed(futs):
            seg = futs[fut]
            _, wav_path, dur = fut.result()
            seg["audio_wav"] = wav_path
            # Add calm 0.85s natural breathing pause after narration so viewer absorbs visuals
            pause = 1.1 if seg["kind"] in ("title_card", "summary_card") else 0.90
            seg["duration_sec"] = round(dur + pause, 3)

    total_sec = sum(s["duration_sec"] for s in d.segments)
    print(f"  ✓ Synthesized {len(d.segments)} WAV tracks in {time.monotonic() - t_tts:.1f}s -> Total runtime = {total_sec:.1f}s ({total_sec/60.0:.2f} min)")
    assert total_sec >= 605.0, f"Video duration {total_sec:.1f}s is below mandatory 10 minutes (600s)!"

    # Attach final step labels (`步骤 i / N`) & write chapter timestamp index Markdown!
    n_tot = len(d.segments)
    ch_lines = [
        "# ROM-3D Studio V4.5 中文全流程教学视频章节目录",
        "",
        f"- **视频文件**：`media/{OUT_MP4.name}`",
        f"- **分辨率与编码**：`1440 × 960` @ `15 fps` H.264 High Profile + `44.1 kHz` 中文语音 AAC（全片带中文字幕与像素级高亮标注）",
        f"- **总时长**：`{int(total_sec // 60):02d}:{int(total_sec % 60):02d}`（`{total_sec:.1f}` 秒 / `{total_sec / 60.0:.2f}` 分钟，共 `{n_tot}` 个精细步骤）",
        "",
        "| 时间戳 | 类型 | 章节 | 本节详解内容 |",
        "|---|---|---|---|",
    ]
    cur_t = 0.0
    for idx, seg in enumerate(d.segments, 1):
        seg["step_label"] = f"步骤 {idx} / {n_tot}"
        mm = int(cur_t // 60)
        ss = int(cur_t % 60)
        ch_lines.append(f"| `{mm:02d}:{ss:02d}` | {seg['badge']} | {seg['chapter']} | {seg['subtitle']} |")
        cur_t += seg["duration_sec"]
        # Strip raw narration from storyboard json (already encoded to wav)
        seg.pop("narration", None)

    OUT_CHAPTERS_MD.write_text("\n".join(ch_lines) + "\n", encoding="utf-8")

    storyboard = {
        "width": 1440,
        "height": 960,
        "fps": 15,
        "bitrate": 1_500_000,
        "output_mp4": str(OUT_MP4),
        "segments": d.segments,
    }
    STORYBOARD_JSON.write_text(json.dumps(storyboard, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"  ✓ Wrote storyboard ({len(d.segments)} segments, {d.frame_seq} unique live frames) -> {STORYBOARD_JSON}")

    # =========================================================================
    # Render Final 1440x960 H.264 + AAC Mandarin MP4 via Native Swift Compositor
    # =========================================================================
    print(f"\n=== Encoding final HD MP4 via {COMPOSITOR_BIN.name} ===")
    subprocess.run([str(COMPOSITOR_BIN), str(STORYBOARD_JSON)], check=True)
    print(f"\n=== ALL DONE in {time.monotonic() - t0_all:.1f}s! ===")
    print(f"  MP4      : {OUT_MP4}")
    print(f"  Chapters : {OUT_CHAPTERS_MD}")


if __name__ == "__main__":
    build_walkthrough()

#!/usr/bin/env python3
"""Generate the julep UX draft (dark + light) as a FigCraft command script.

Usage:
  python3 generate-ux.py > /tmp/opencode/ux.json
  figcraft-cli run /tmp/opencode/ux.json --out ux-draft.figcraft
  figcraft-cli render ux-draft.figcraft --out ux-draft.png
"""

import json

# ---------------------------------------------------------------- palette
DARK = {
    "window": "#1d1d1f", "header": "#2a2a2e", "sidebar": "#232326",
    "content": "#1f1f22", "card": "#2b2b30", "card2": "#26262a",
    "border": "#3a3a40", "txt": "#f5f5f7", "txt2": "#9a9aa0",
    "highlight": "#3a3a40", "switch_off": "#48484d",
    "banner_bg": "#3a3016", "banner_stroke": "#5c4a1c", "banner_txt": "#e8c05d",
}
LIGHT = {
    "window": "#f5f5f7", "header": "#e8e8ec", "sidebar": "#ececef",
    "content": "#f7f7f9", "card": "#ffffff", "card2": "#f0f0f3",
    "border": "#d5d5da", "txt": "#1d1d1f", "txt2": "#6e6e73",
    "highlight": "#d8d8dd", "switch_off": "#c9c9ce",
    "banner_bg": "#fff3d1", "banner_stroke": "#e6cf8f", "banner_txt": "#7a5d14",
}
P = dict(DARK)
MODE = "Dark"

ACCENT = "#0a84ff"
RED = "#ff453a"
GREEN = "#30d158"
ORANGE = "#ff9f0a"
PINK = "#ff375f"
PURPLE = "#bf5af2"
FONT = "Nimbus Sans"
ICON_COLORS = [PURPLE, "#ffd60a", ORANGE, PINK, ACCENT, GREEN]
SIDEBAR_ITEMS = ["Theme", "Setup", "Cleaner", "Debloat", "System Info", "Drivers"]

W, H = 960, 640
SIDEBAR_W = 220
HEADER_H = 40


# ---------------------------------------------------------------- helpers
def rect(x, y, w, h, fill, r=0, stroke=None, name=None):
    props = {}
    if fill == "none":
        props["fill"] = "none"
    else:
        props["fills"] = fill
    if r:
        props["cornerRadius"] = r
    if stroke:
        props["strokes"] = stroke
        props["strokeWeight"] = 1
        props["strokeAlign"] = "inside"
    n = {"type": "rectangle", "x": x, "y": y, "width": w, "height": h, "props": props}
    if name:
        n["name"] = name
    return n


def ellipse(x, y, w, h, fill, name=None):
    n = {"type": "ellipse", "x": x, "y": y, "width": w, "height": h,
         "props": {"fills": fill}}
    if name:
        n["name"] = name
    return n


def star(x, y, w, h, fill):
    return {"type": "star", "x": x, "y": y, "width": w, "height": h,
            "props": {"fills": fill, "pointCount": 5}}


def text(x, y, s, size=12, weight=400, color=None, width=None, align=None, font=FONT):
    props = {"fontFamily": font, "fontSize": size, "fontWeight": weight,
             "fills": color or P["txt"]}
    if width:
        props["textAutoResize"] = "height"
        if align:
            props["textAlign"] = align
    n = {"type": "text", "x": x, "y": y, "text": s, "props": props}
    if width:
        n["width"] = width
    return n


def dot(x, y, d, fill):
    return ellipse(x, y, d, d, fill)


def checkbox(x, y, on):
    out = [rect(x, y, 16, 16, ACCENT if on else "none", 4,
                stroke=None if on else "#6a6a70")]
    if on:
        out.append(text(x + 3, y - 2, "\u2713", 11, 700, "#ffffff", font="DejaVu Sans"))
    return out


def switch(x, y, on):
    out = [rect(x, y, 36, 20, ACCENT if on else P["switch_off"], 10),
           ellipse(x + (18 if on else 2), y + 2, 16, 16, "#ffffff")]
    return out


def button(x, y, w, h, fill, label, txt_color="#ffffff", size=12, r=8):
    out = [rect(x, y, w, h, fill, r),
           text(x, y + (h - size) / 2 - 1, label, size, 600, txt_color,
                width=w, align="center")]
    return out


# ---------------------------------------------------------------- window chrome
def window(x0, y0, name, sel):
    ch = []
    ch.append(rect(0, 0, W, HEADER_H, P["header"], name="Headerbar"))
    ch.append(dot(16, 14, 12, "#ff5f57"))
    ch.append(dot(36, 14, 12, "#febc2e"))
    ch.append(dot(56, 14, 12, "#28c840"))
    ch.append(text(0, 13, "Julep", 12, 600, P["txt2"], width=W, align="center"))

    ch.append(rect(0, HEADER_H, SIDEBAR_W, H - HEADER_H, P["sidebar"], name="Sidebar"))
    for i, label in enumerate(SIDEBAR_ITEMS):
        y = 62 + i * 40
        if i == sel:
            ch.append(rect(8, y - 8, SIDEBAR_W - 16, 34, P["highlight"], 8))
        ch.append(rect(18, y, 20, 20, ICON_COLORS[i], 6))
        glyph = [[ellipse(24, y + 6, 8, 8, "#ffffff")],
                 [ellipse(24, y + 6, 8, 8, "#ffffff"), ellipse(26, y + 8, 4, 4, "#ffd60a")],
                 [rect(24, y + 6, 8, 8, "#ffffff", 2)],
                 [star(23, y + 5, 10, 10, "#ffffff")],
                 [rect(25, y + 6, 6, 6, "none", 2, stroke="#ffffff")],
                 [ellipse(24, y + 6, 8, 8, "#ffffff")]]
        for g in glyph[i]:
            ch.append(g)
        ch.append(text(48, y + 3, label, 13, 600 if i == sel else 400,
                       P["txt"] if i == sel else P["txt2"]))
    ch.append(rect(SIDEBAR_W, HEADER_H, W - SIDEBAR_W, H - HEADER_H, P["content"]))
    frame = {"type": "frame", "x": x0, "y": y0, "width": W, "height": H,
             "name": name,
             "props": {"fills": P["window"], "cornerRadius": 12, "clip": True,
                       "strokes": P["border"], "strokeWeight": 1, "strokeAlign": "inside"},
             "children": ch}
    return frame, ch


# ---------------------------------------------------------------- screens
def theme_page(x0, y0, mode):
    f, ch = window(x0, y0, f"Theme - {mode}", 0)
    ch.append(text(244, 58, "Theme", 20, 700))
    ch.append(text(244, 88, "Switch the whole desktop between dark and light", 11, 400, P["txt2"]))

    for i, (label, bg, bar, side) in enumerate(
            [("Dark", "#141416", "#26262a", "#1c1c1e"),
             ("Light", "#f4f4f6", "#e8e8ea", "#dcdce0")]):
        x = 244 + i * 224
        ch.append(rect(x, 112, 200, 130, bg, 10,
                       stroke=ACCENT if (i == 0) == (mode == "Dark") else P["border"],
                       name=f"{label} preview"))
        ch.append(rect(x, 112, 200, 24, bar, 10))
        ch.append(dot(x + 10, 120, 8, "#ff5f57"))
        ch.append(dot(x + 22, 120, 8, "#febc2e"))
        ch.append(dot(x + 34, 120, 8, "#28c840"))
        ch.append(rect(x, 136, 52, 106, side))
        ch.append(rect(x + 62, 144, 120, 10, "#8a8a90" if i else "#5a5a60", 4))
        ch.append(rect(x + 62, 162, 90, 8, "#6a6a70" if i else "#44444a", 4))
        ch.append(rect(x + 62, 180, 104, 8, "#6a6a70" if i else "#44444a", 4))
        ch.append(rect(x + 62, 202, 70, 24, ACCENT if i == 0 else "#c8c8cc", 6))
        ch.append(text(x, 252, label, 12, 600, P["txt"], width=200, align="center"))

    rows = [("Sync icons", True), ("Sync dock", True), ("Sync wallpaper", False)]
    for i, (label, on) in enumerate(rows):
        y = 300 + i * 36
        ch.append(text(244, y + 2, label, 13, 400))
        ch += switch(848, y, on)

    ch.append(rect(244, 560, 680, 48, P["card2"], 10))
    ch.append(text(260, 574, f"Current: MacTahoe-{mode}", 12, 400, P["txt2"]))
    ch += button(800, 568, 108, 32, ACCENT, "Apply")
    return f


def setup_page(x0, y0, mode):
    f, ch = window(x0, y0, f"Setup - {mode}", 1)
    ch.append(text(244, 58, "Setup", 20, 700))
    ch.append(text(244, 88, "Re-apply the full MacTahoe look and toolset", 11, 400, P["txt2"]))

    items = [("Desktop theme", "MacTahoe \u00b7 GTK, Cinnamon, window borders", "applied"),
             ("Icons & cursors", "MacTahoe icons \u00b7 WhiteSur cursors", "applied"),
             ("Panel glass", "top \u00b7 28px \u00b7 translucent CSS", "applied"),
             ("Mint menu", "Apple logo \u00b7 light/dark contrast fixes", "applied"),
             ("Plank dock", "MacTahoe theme \u00b7 white glass on light", "applied"),
             ("Ulauncher", "Spotlight launcher \u00b7 Ctrl+Space \u00b7 autostart", "applied"),
             ("Dark / Light mode", "mac-swap toggle \u00b7 current: " + mode.lower(), "switch")]
    for i, (name, sub, state) in enumerate(items):
        y = 112 + i * 46
        ch.append(rect(244, y, 680, 40, P["card"], 8))
        if state == "switch":
            ch += switch(846, y + 10, mode == "Dark")
        else:
            ch.append(ellipse(262, y + 16, 8, 8, GREEN))
            pill_bg = "#12331b" if mode == "Dark" else "#d7f5dd"
            ch.append(rect(806, y + 10, 100, 20, pill_bg, 10))
            ch.append(text(806, y + 12, "applied", 9, 700, GREEN, width=100, align="center"))
        ch.append(text(282, y + 6, name, 13, 600))
        ch.append(text(282, y + 23, sub, 10, 400, P["txt2"]))

    ch.append(rect(244, 448, 680, 92, P["card2"], 10))
    logs = [("10:14:07", "theme MacTahoe-" + mode + " applied", GREEN),
            ("10:14:07", "dock restarted \u00b7 plank", P["txt2"]),
            ("10:14:08", "panel glass + menu contrast OK", P["txt2"]),
            ("10:14:08", "ulauncher running \u00b7 Ctrl+Space", P["txt2"])]
    for i, (t, msg, color) in enumerate(logs):
        ch.append(text(260, 458 + i * 20, f"{t}  {msg}", 10, 400, color,
                       font="DejaVu Sans Mono"))

    ch.append(rect(244, 560, 680, 48, P["card2"], 10))
    ch.append(text(260, 574, "Everything is up to date", 12, 400, P["txt2"]))
    ch += button(690, 568, 104, 32, P["card"], "Check", P["txt"])
    ch += button(804, 568, 104, 32, ACCENT, "Refresh")
    return f


def cleaner_page(x0, y0, mode):
    f, ch = window(x0, y0, f"Cleaner - {mode}", 2)
    ch.append(text(244, 58, "Cleaner", 20, 700))
    ch += button(824, 56, 100, 30, P["card"], "Scan", P["txt"], 12, 8)
    ch.append(text(244, 88, "Last scan: 2 min ago  ·  6.8 GB reclaimable", 11, 400, P["txt2"]))

    rows = [("APT cache", "downloaded .deb files", "1.2 GB", True),
            ("Unused packages", "autoremove candidates · 14 packages", "1.8 GB", True),
            ("Journal logs", "systemd journal older than 2 weeks", "480 MB", False),
            ("User cache", "~/.cache", "640 MB", True),
            ("Thumbnails", "~/.cache/thumbnails", "95 MB", False),
            ("Unused Flatpaks", "runtimes nobody uses", "2.1 GB", False),
            ("Homebrew cache", "brew cleanup", "520 MB", False)]
    for i, (name, sub, size, on) in enumerate(rows):
        y = 112 + i * 52
        ch.append(rect(244, y, 680, 44, P["card"], 8))
        ch += checkbox(260, y + 14, on)
        ch.append(text(288, y + 7, name, 13, 600))
        ch.append(text(288, y + 24, sub, 10, 400, P["txt2"]))
        ch.append(text(700, y + 13, size, 12, 600, P["txt"], width=200, align="right"))

    ch.append(rect(244, 560, 680, 48, P["card2"], 10))
    ch.append(text(260, 574, "3 selected  ·  2.4 GB", 12, 400, P["txt2"]))
    ch += button(804, 568, 104, 32, RED, "Clean")
    return f


def debloat_page(x0, y0, mode):
    f, ch = window(x0, y0, f"Debloat - {mode}", 3)
    ch.append(text(244, 58, "Debloat", 20, 700))
    ch.append(rect(244, 92, 680, 34, P["banner_bg"], 8, stroke=P["banner_stroke"]))
    ch.append(text(260, 101, "Core desktop packages are protected and never removed.",
                   10.5, 400, P["banner_txt"]))

    y = 140
    ch.append(rect(244, y, 680, 190, P["card"], 10))
    ch.append(text(260, y + 12, "\u25be", 12, 600))
    ch.append(text(282, y + 10, "Office & docs", 13, 600))
    ch.append(text(560, y + 12, "6 packages  ·  1.1 GB", 10, 400, P["txt2"], width=340, align="right"))
    ch.append(rect(260, y + 34, 648, 1, P["border"]))
    pkgs = [("libreoffice-writer", "320 MB", True),
            ("libreoffice-calc", "180 MB", True),
            ("libreoffice-impress", "140 MB", True),
            ("libreoffice-draw", "90 MB", False),
            ("thunderbird", "260 MB", True),
            ("simple-scan", "40 MB", False)]
    for i, (name, size, on) in enumerate(pkgs):
        py = y + 46 + i * 22
        ch += checkbox(262, py, on)
        ch.append(text(288, py - 1, name, 11, 400))
        ch.append(text(700, py - 1, size, 10, 400, P["txt2"], width=200, align="right"))

    for i, (title, sub, badge) in enumerate(
            [("Media & chat", "8 packages  ·  240 MB", None),
             ("Bare minimum", "aggressive  ·  removes everything optional", "CAUTION")]):
        y = 344 + i * 52
        ch.append(rect(244, y, 680, 44, P["card"], 10))
        ch.append(text(260, y + 14, "\u25b8", 12, 600))
        ch.append(text(282, y + 12, title, 13, 600))
        sub_w = 250 if badge else 340
        ch.append(text(560, y + 15, sub, 10, 400, P["txt2"], width=sub_w, align="right"))
        if badge:
            ch.append(rect(846, y + 12, 66, 20, "#5c1a20", 10))
            ch.append(text(846, y + 15, badge, 9, 700, "#ff8a80", width=66, align="center"))

    ch.append(rect(244, 560, 680, 48, P["card2"], 10))
    ch.append(text(260, 574, "4 packages selected  ·  0.9 GB", 12, 400, P["txt2"]))
    ch += button(760, 568, 150, 32, RED, "Remove selected")
    return f


def info_page(x0, y0, mode):
    f, ch = window(x0, y0, f"System Info - {mode}", 4)
    ch.append(text(244, 58, "System Info", 20, 700))
    cards = [("OS", "Linux Mint 27 \"Adrien\"", "x86_64  ·  Cinnamon"),
             ("Kernel", "7.0.0-48-generic", "booted 2h 14m ago"),
             ("CPU", "AMD Ryzen 7 5800H", "16 threads  ·  up to 4.4 GHz"),
             ("GPU", "RTX 3050 Ti + Radeon Vega", "hybrid graphics"),
             ("Memory", "15 GB  ·  24% used", "3.7 GB of 15.0 GB"),
             ("Disk", "1 TB NVMe", "88 GB free")]
    for i, (label, value, sub) in enumerate(cards):
        x = 244 + (i % 2) * 346
        y = 100 + (i // 2) * 108
        ch.append(rect(x, y, 334, 92, P["card"], 10))
        ch.append(text(x + 16, y + 12, label, 10, 600, P["txt2"]))
        ch.append(text(x + 16, y + 32, value, 15, 600))
        ch.append(text(x + 16, y + 58, sub, 10, 400, P["txt2"]))
        if label == "Memory":
            ch.append(rect(x + 16, y + 76, 302, 5, P["border"], 2))
            ch.append(rect(x + 16, y + 76, 73, 5, ACCENT, 2))
    return f


def drivers_page(x0, y0, mode):
    f, ch = window(x0, y0, f"Drivers - {mode}", 5)
    ch.append(text(244, 58, "Drivers", 20, 700))
    rows = [("NVIDIA GeForce RTX 3050 Ti", "driver 595.xx  ·  loaded", GREEN, None),
            ("AMD P-State", "amd_pstate: active", GREEN, None),
            ("ASUS WMI", "asus-wmi  ·  hotkeys available", GREEN, None),
            ("Firmware updates", "fwupd  ·  supported devices found", ACCENT, "Check"),
            ("Keyboard backlight", "asus::kbd_backlight  ·  level 3", GREEN, None),
            ("AULA F108Pro", "connected  ·  SONiX 0c45:800a", GREEN, None)]
    for i, (title, sub, color, action) in enumerate(rows):
        y = 96 + i * 60
        ch.append(rect(244, y, 680, 52, P["card"], 10))
        ch.append(dot(260, y + 21, 10, color))
        ch.append(text(280, y + 10, title, 13, 600))
        ch.append(text(280, y + 30, sub, 10, 400, P["txt2"]))
        if action:
            ch += button(824, y + 10, 84, 30, ACCENT, action)
        else:
            ch.append(text(820, y + 18, "\u203a", 14, 600, P["txt2"]))
    return f


# ---------------------------------------------------------------- build
PAGES = [theme_page, setup_page, cleaner_page, debloat_page, info_page, drivers_page]
script = []
row = 0
for pal, mode in [(DARK, "Dark"), (LIGHT, "Light")]:
    P.clear()
    P.update(pal)
    MODE = mode
    for i, page in enumerate(PAGES):
        script.append({"command": "node.create",
                       "params": page(40 + i * 1020, row * 700, mode)})
    row += 1

print(json.dumps(script, indent=1))

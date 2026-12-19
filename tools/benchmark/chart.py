#!/usr/bin/env python3
import argparse
import json
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

ACCENT = "#257de0"
AXIS = "#c2c2c2"
BORDER = "rgba(11,11,11,0.10)"
CONTEXT = "#9c9c9c"
FONT = "system-ui, -apple-system, 'Segoe UI', sans-serif"
INK = "#191919"
SECONDARY = "#666666"
SURFACE = "#ffffff"

BAR_HEIGHT = 20
COLUMN_GAP = 40
LABEL_WIDTH = 112
PADDING = 32
PANEL_HEIGHT = 112
ROW_GAP = 10
VALUE_ROOM = 76
WIDTH = 880

METRICS = [
    ("camera_ready_seconds", "Camera ready after launch", "{:.2f} s"),
    ("memory_megabytes", "Memory", "{:.0f} MB"),
    ("idle_cpu_percent", "CPU while idle (% of one core)", "{:.1f} %"),
    ("size_megabytes", "Size on disk", "{:.0f} MB"),
    ("processes", "Running processes", "{:.0f}"),
    ("network_endpoints", "Network connections seen", "{:.0f}"),
]

APPS = [("webcamcraft", "WebcamCraft", ACCENT), ("obsbot_center", "OBSBOT Center", CONTEXT)]


def text(x, y, content, size=12, color=SECONDARY, weight=400, anchor="start"):
    return (
        f'<text x="{x:.1f}" y="{y:.1f}" font-family="{FONT}" font-size="{size}" '
        f'font-weight="{weight}" fill="{color}" text-anchor="{anchor}">{escape(content)}</text>'
    )


def bar(x, y, length, color):
    if length <= 0:
        return ""
    if length < 4:
        return f'<rect x="{x:.1f}" y="{y:.1f}" width="{length:.1f}" height="{BAR_HEIGHT}" fill="{color}"/>'
    straight = length - 4
    return (
        f'<path d="M{x:.1f},{y:.1f} h{straight:.1f} a4,4 0 0 1 4,4 v{BAR_HEIGHT - 8} '
        f'a4,4 0 0 1 -4,4 h{-straight:.1f} z" fill="{color}"/>'
    )


def value_of(app, key):
    if key == "size_megabytes":
        return app["size_megabytes"]
    return app["summary"][key]["median"]


def panel(apps, left, top, width, metric):
    key, title, pattern = metric
    values = [value_of(apps[name], key) for name, _, _ in APPS]
    longest = max(values) or 1
    track = width - LABEL_WIDTH - VALUE_ROOM
    baseline = left + LABEL_WIDTH
    parts = [text(left, top + 14, title, size=13, color=INK, weight=600)]
    first_row = top + 30
    last_row = first_row + (len(APPS) - 1) * (BAR_HEIGHT + ROW_GAP)
    parts.append(
        f'<line x1="{baseline}" y1="{first_row - 4}" x2="{baseline}" '
        f'y2="{last_row + BAR_HEIGHT + 4}" stroke="{AXIS}" stroke-width="1"/>'
    )
    for index, ((_, label, color), value) in enumerate(zip(APPS, values)):
        row = first_row + index * (BAR_HEIGHT + ROW_GAP)
        length = value / longest * track
        parts.append(text(left, row + 14, label))
        parts.append(bar(baseline + 1, row, length, color))
        parts.append(text(baseline + max(length, 0) + 8, row + 14, pattern.format(value), color=INK))
    return "\n".join(parts)


def render(results):
    apps = results["apps"]
    machine = results["machine"]
    column_width = (WIDTH - 2 * PADDING - COLUMN_GAP) / 2
    rows = (len(METRICS) + 1) // 2
    grid_top = 128
    footer_top = grid_top + rows * PANEL_HEIGHT + 8
    height = footer_top + 56
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{height}" '
        f'viewBox="0 0 {WIDTH} {height}" role="img" '
        f'aria-label="WebcamCraft compared with OBSBOT Center on six measures">',
        f'<rect x="0.5" y="0.5" width="{WIDTH - 1}" height="{height - 1}" rx="12" '
        f'fill="{SURFACE}" stroke="{BORDER}"/>',
        text(PADDING, 44, "WebcamCraft vs OBSBOT Center", size=18, color=INK, weight=600),
        text(
            PADDING,
            66,
            f"Median of {results['runs_per_app']} launches each with an OBSBOT Tiny 2 plugged in · "
            f"{machine['chip']}, {machine['memory_gigabytes']} GB · macOS {machine['macos']} · "
            "lower is better",
        ),
    ]
    legend_x = PADDING
    for name, label, color in APPS:
        caption = f"{label} {apps[name]['version']}"
        parts.append(f'<rect x="{legend_x}" y="84" width="10" height="10" rx="2" fill="{color}"/>')
        parts.append(text(legend_x + 16, 93, caption))
        legend_x += 16 + len(caption) * 6.6 + 24
    for index, metric in enumerate(METRICS):
        column, row = index % 2, index // 2
        left = PADDING + column * (column_width + COLUMN_GAP)
        parts.append(panel(apps, left, grid_top + row * PANEL_HEIGHT, column_width, metric))
    parts.append(
        text(
            PADDING,
            footer_top + 14,
            "Memory is the physical footprint Activity Monitor shows, summed over every process of the app; "
            "WebcamCraft counts its menu bar helper too.",
            size=11,
        )
    )
    parts.append(
        text(
            PADDING,
            footer_top + 30,
            "CPU is measured over 20 s of idle time after the camera is ready. Network counts the distinct "
            "remote endpoints lsof saw, once a second.",
            size=11,
        )
    )
    parts.append("</svg>")
    return "\n".join(parts) + "\n"


def main():
    parser = argparse.ArgumentParser(description="Draw the benchmark chart as an SVG.")
    parser.add_argument("--input", default=str(ROOT / "resources/benchmark/results.json"))
    parser.add_argument("--output", default=str(ROOT / "resources/img/benchmark.svg"))
    arguments = parser.parse_args()
    results = json.loads(Path(arguments.input).read_text())
    Path(arguments.output).write_text(render(results))
    print(f"wrote {arguments.output}")


if __name__ == "__main__":
    main()

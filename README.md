<p align="center">
  <img src="resources/img/app-icon.png" alt="WebcamCraft icon" width="128">
</p>

<h1 align="center">WebcamCraft</h1>

A fast, native macOS controller for the **OBSBOT Tiny 2** webcam, written in Rust.
It opens, finds the camera and connects: no account, no device picker, no network, no analytics.
A menu bar icon starts at login, so sleep/wake and AI tracking are always one click away.

> **Unofficial.** WebcamCraft is not affiliated with, endorsed by or supported by OBSBOT or
> Remo Tech. OBSBOT and Tiny 2 are trademarks of Remo Tech Co., Ltd. Use it at your own risk.

## Why

OBSBOT's own app, OBSBOT Center, is a full streaming studio. It also signs in to its cloud and
sends analytics before it even looks for the camera.

![WebcamCraft vs OBSBOT Center benchmark](resources/img/benchmark.svg)

Both apps were launched 5 times each on an Apple M1 Pro (16 GB, macOS 26.5.1) with the camera
plugged in. The table gives the median, with the range in brackets:

| | WebcamCraft 0.1.0 | OBSBOT Center 2.0.18 |
|---|---|---|
| launch → window ready | **0.16 s** (0.16–0.17) | 1.46 s (1.43–1.62) |
| launch → camera ready | **0.15 s** (0.14–0.15) | 5.76 s (5.69–5.89) |
| memory (physical footprint, all processes) | **80 MB** | 628 MB |
| CPU while idle, % of one core | **0.8 %** | 54.8 % |
| size on disk | **10 MB** | 726 MB |
| processes / threads | **2 / 12** | 4 / 92 |
| network connections seen | **0** | 11 |

How it was measured, so you can repeat it: `python3 tools/benchmark/benchmark.py` runs each app's
program directly and starts the clock there. WebcamCraft's times come from its own log lines
("first frame", "connected to"); OBSBOT Center's from its log ("Startup complete", "device
added"). Memory, CPU, processes and threads are read 10 s after the camera is ready, CPU over
20 s. Network counts the distinct remote endpoints `lsof` saw once a second, so very short
connections can be missed. WebcamCraft's numbers include its menu bar helper. OBSBOT Center
shows a live video preview and WebcamCraft shows none; that explains part of OBSBOT Center's CPU
and memory. OBSBOT Center was just as slow with the helper stopped (5.72 s to camera ready).
Raw results: [`resources/benchmark/results.json`](resources/benchmark/results.json).

## Features

- **Connects by itself** at launch, and keeps looking while no camera is plugged in.
- **Menu bar icon**, always running from login, with no window and no Dock icon: camera status,
  Wake / Sleep, AI tracking mode, presets 1–3, Reset view, Open WebcamCraft, Start at login.
  The icon shows the camera's state: a lens when awake, a moon when asleep, dimmed when unplugged.
- **Console:** AI tracking modes (Human with Normal, Upper Body, Close-up, Headless and Lower Body
  framing, Group, Hand, Whiteboard, Desk), tracking speed, zone tracking, field of view
  (Wide, Medium, Narrow), zoom 1.00x–2.00x, gimbal joystick, 3 presets saved on the Mac, and
  sleep/wake.
- **Image** (read only when you open the tab): exposure, gain, white balance, focus, brightness,
  contrast, saturation, sharpness, hue, backlight compensation, power-line frequency, plus the
  camera's own HDR, face exposure and mirror switches.
- **Firmware version** in the footer, with an **Updates** button that opens OBSBOT's Tiny 2
  download page in your browser. The app itself never connects to the internet.

Not included, on purpose: firmware flashing (use OBSBOT Center's *Manual Upgrade*; a wrong write
can brick the camera), virtual camera, recording, streaming, LUTs and background effects (OBS
Studio does all of these), and OBSBOT's Bluetooth/Wi-Fi cameras.

## Build and run

Needs macOS 11 or later and stable Rust (1.88+).

```sh
cargo run --release          # run it
sh tools/make-app.sh         # build dist/WebcamCraft.app (ad-hoc signed), with the menu bar helper
WEBCAMCRAFT_LOG=debug cargo run --release   # with logs on stderr
cargo run --release -- --menu-bar           # run only the menu bar icon
```

The first launch of `WebcamCraft.app` also starts the menu bar icon and adds a login item
(`~/Library/LaunchAgents/local.webcamcraft.menu.plist`). Untick **Start at login** in its menu
to remove it.

The CI gate (also run on GitHub Actions, `macos-latest`):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

With the camera plugged in, a live hardware check runs every control and then puts the camera
back as it found it. It moves the gimbal and sleeps/wakes the camera:

```sh
cargo test hardware -- --ignored --test-threads=1
```

## How it was built

OBSBOT publishes no protocol for the Tiny 2, so it was reverse-engineered:

1. **Read OBSBOT Center's machine code** (the app and its `libdev` device library) to find the
   USB/UVC commands behind each button.
2. **Recorded the real USB traffic** that OBSBOT's own library sends to the camera, with a
   research-only harness in `tools/capture/`. It loads that library from the installed OBSBOT
   Center app. It is never built into, linked into or shipped with WebcamCraft, and this repo
   contains no OBSBOT code or binaries.
3. **Reimplemented the protocol in Rust**, talking to the camera through macOS IOKit
   (UVC extension-unit control requests), with every encoder and decoder unit-tested against
   captured bytes.
4. **Checked it on the camera** with the live hardware check above.

Every protocol fact, and how it was verified, is in
[`resources/research/obsbot-protocol.md`](resources/research/obsbot-protocol.md).

### What OBSBOT Center does that WebcamCraft doesn't

Seen in OBSBOT Center 2.0.17.532 for macOS (its logs and code, December 2026):

- Sends usage analytics through the Sensors Data SDK.
- Reports the Mac's MAC address and its own version at launch, and looks up the region from the IP.
- Checks for new firmware every hour, sending the camera's serial number.
- On every connect, its device library sends the camera the text of a Linux shell command
  (`touch /app/private/resolution.conf`), and the library has a "run shell command" function.

WebcamCraft sends none of this.

### Tech choices

- **eframe/egui** with the **glow** (OpenGL) renderer, which starts faster than wgpu's Metal
  setup. Five direct dependencies: `eframe`, `egui`, `log`, plus `tray-icon` and `winit` for
  the menu bar (winit already ships inside eframe).
- **IOKit through FFI** for USB, with every IOKit/CoreFoundation object released by `Drop`.
- All USB I/O runs on a worker thread; the UI never blocks on the camera.
- The camera logic depends on two small traits (`ControlTransport`, `Connector`), not on IOKit,
  so the session and worker are unit-tested against a fake camera that replays captured bytes.
- The icons are drawn in Rust from shapes (`src/artwork/`); no image editor or SVG tool is needed.

## Status

- Tested on an OBSBOT Tiny 2 (USB `3564:FEF8`) with firmware **6.0.4.11** (all checks pass) and
  **6.0.13.1** (all but one).
- **Known issue on 6.0.13.1:** the camera refuses Desk mode and turns AI tracking off. OBSBOT's
  own library sends the same bytes, so the cause is in the camera, not yet understood.
- Menu bar icon, checked on the camera: its status line and items read correctly, and Wake /
  Sleep works when clicked. Not yet clicked from the menu: AI tracking, presets, Reset view.
- Not yet checked: reconnecting after an unplug while the app is open, which way the joystick's
  left/right turns the camera, and which way Mirror flips the image.

## License

MIT. See [LICENSE](LICENSE).

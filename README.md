# WebcamCraft

A fast, native macOS controller for the **OBSBOT Tiny 2** webcam, written in Rust.
It opens, finds the camera and connects: no account, no device picker, no network, no analytics.

> **Unofficial.** WebcamCraft is not affiliated with, endorsed by or supported by OBSBOT or
> Remo Tech. OBSBOT and Tiny 2 are trademarks of Remo Tech Co., Ltd. Use it at your own risk.

## Why

OBSBOT's own app, OBSBOT Center, is a full streaming studio. It also signs in to its cloud and
sends analytics before it even looks for the camera. Measured on the same Mac (OBSBOT Center
2.0.17.532, from its own logs):

| | WebcamCraft | OBSBOT Center |
|---|---|---|
| launch → camera ready | **~0.17 s** | 2.4–2.9 s warm, 22.9 s cold |
| app size | 4.4 MB | 725 MB |
| processes | 1 | 4 |
| network, sign-in, analytics | none (links no network code) | on every launch |

## Features

- **Connects by itself** at launch, and keeps looking while no camera is plugged in.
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
sh tools/make-app.sh         # build dist/WebcamCraft.app (ad-hoc signed)
WEBCAMCRAFT_LOG=debug cargo run --release   # with logs on stderr
```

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
  setup. Only three direct dependencies: `eframe`, `egui`, `log`.
- **IOKit through FFI** for USB, with every IOKit/CoreFoundation object released by `Drop`.
- All USB I/O runs on a worker thread; the UI never blocks on the camera.

## Status

- Tested on an OBSBOT Tiny 2 (USB `3564:FEF8`) with firmware **6.0.4.11** (all checks pass) and
  **6.0.13.1** (all but one).
- **Known issue on 6.0.13.1:** the camera refuses Desk mode and turns AI tracking off. OBSBOT's
  own library sends the same bytes, so the cause is in the camera, not yet understood.
- Not yet checked: reconnecting after an unplug while the app is open, which way the joystick's
  left/right turns the camera, and which way Mirror flips the image.

## License

MIT. See [LICENSE](LICENSE).

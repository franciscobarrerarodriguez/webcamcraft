# OBSBOT Tiny 2 control protocol

How this app talks to the camera, and how each fact was learned. **Captured** = seen on the
wire from OBSBOT's own SDK with `tools/capture` (an `IOCreatePlugInInterfaceForService`
interposer that logs every control request). **SDK** = read from the disassembly of
`OBSBOT_Center.app/Contents/Frameworks/libdev.dylib` (v2.0.17, sha256 `fd4255f2…5948`) and
not yet seen on the wire. **Hardware** = confirmed by this app's own IOKit code against a real
camera with `cargo test hardware -- --ignored --test-threads=1` (2026-12-18, firmware 6.0.4.11).

## Device

| Field | Value | Source |
|---|---|---|
| Vendor / product | `0x3564` / `0xFEF8` (OBSBOT Tiny 2 StreamCamera) | ioreg |
| Firmware tested | 6.0.4.11 | SDK device info |
| VideoControl interface | interface 0, class `0x0E`, subclass `0x01` | ioreg |
| Camera terminal | unit 1, `bmControls` `0x23e3e` | Captured + Hardware (descriptor) |
| Processing unit | unit 3, `bmControls` `0xf7df` | Hardware (descriptor) |
| Extension unit | unit 2 (Hardware, descriptor), GUID `{9A1E7291-6843-4683-6D92-39BC7906EE49}` (descriptor bytes `91721e9a436883466d9239bc7906ee49`) | Captured + SDK symbol `kUvcExtMsgUuid` |

## Transport

UVC class requests on the default pipe through `IOUSBInterfaceInterface942::ControlRequest`
(vtable slot 24), sent to the VideoControl interface **without opening it**, so video apps
keep working and macOS shows no permission prompt (Captured, the SDK does the same; Hardware:
this app's own path, and `FindNextAssociatedDescriptor` returns the class-specific descriptors
without opening the interface either).

- `SET_CUR`: `bmRequestType=0x21 bRequest=0x01`. GETs: `bmRequestType=0xA1`, `bRequest`
  `0x81` CUR, `0x82` MIN, `0x83` MAX, `0x84` RES, `0x86` INFO, `0x87` DEF.
- `wValue = selector << 8`, `wIndex = unit << 8 | interface`.
- Extension-unit transfers are always 60 bytes, zero padded.
- Vtable slots (from `offsetof` on the macOS SDK headers): `GetInterfaceNumber` 17,
  `ControlRequest` 24, `FindNextAssociatedDescriptor` 56. `src/usb/ffi.rs` asserts these.

## Extension unit selector 6: direct commands and status

`SET_CUR` of `[cmd, len, args…]` padded to 60 bytes.

| Command | Bytes | Source |
|---|---|---|
| AI mode | `16 02 <work> <sub>` | Captured + Hardware (every mode and sub-mode, status confirms) |
| FOV | `04 01 <fov>` | Captured + Hardware (0, 1, 2 all confirmed by status) |
| HDR (SDK `cameraSetWdrR`) | `01 01 <0 off, 1 on>` | Captured + Hardware (2026-12-18): status byte 6 follows within ~1 ms while awake; off works asleep; **on only takes effect while awake** (asleep, the camera acks and stays off) |
| Face exposure (SDK `cameraSetFaceAER`) | `03 01 <0 off, 1 on>` | Captured + Hardware (toggled and read back with Remo `2242`) |
| Audio | `15 02 a b` | SDK, unused |

`GET_CUR` returns the 60-byte status block (identical to the SDK's `CameraStatus`):

| Byte | Meaning | Source |
|---|---|---|
| 2 | toggles over time, meaning unknown | Captured |
| 4 | zoom, 0..=100 (`0x32` after zoom 1.5x; FOV wide 0, medium 5, narrow 15) | Captured + Hardware |
| 6 | HDR: 0 off, 1 on (follows `cameraSetWdrR`) | Captured + Hardware |
| 9 | run state: 1 awake, 3 asleep | Captured + Hardware |
| 17 | FOV: 0 wide, 1 medium, 2 narrow, 3 custom zoom | Captured + Hardware |
| 24 | AI work mode (below); 6 = switching, transient | Captured |
| 28 | AI sub-mode | Captured |

AI work modes: 0 off, 1 group, 2 human, 3 hand, 4 whiteboard, 5 desk (Captured; names from the
SDK enum `AiWorkModeType`, matching OBSBOT Center's buttons). Human sub-modes: 0 normal,
1 upper body, 2 close-up, 3 headless, 4 lower body.

## Extension unit selector 2: Remo frames

`SET_CUR` one 60-byte frame; when a reply is expected, `GET_CUR` on the same selector returns it.

```
 0      AA
 1      0x01 | kind << 2 | 0x20 if a payload follows   (kind 0 query, 1 write, 2 response)
 2..4   sequence, u16 LE, +1 per frame
 4..6   header length, 0x000C
 6..8   CRC of bytes 0..12 with this field zeroed, u16 LE
 8      source   (0x0A = host)
 9      destination (0x04 AI/gimbal, 0x02 camera, 0x0D system)
 10..12 command word, u16 LE
 12..14 payload length, u16 LE                 } only when flag 0x20 is set
 14..16 CRC of bytes 12..16+len with this zeroed }
 16..   payload
```

CRC is CRC-16/USB (poly `0x8005` reflected, init `0xFFFF`, xorout `0xFFFF`), brute-forced and
checked against every captured header and payload. The SDK pads with stale bytes; zeros work.

| Action | Dst | Word | Payload | Source |
|---|---|---|---|---|
| Device info (sent first by the SDK) | `0D` | `1808` | query; reply 24 zero bytes | Captured + Hardware (answers) |
| Firmware version (2nd in the SDK handshake) | `0D` | `0408` | query; reply 8 bytes, first a `u32` LE packed major.minor.patch.build from the top byte: `0b 04 00 06` = 6.0.4.11 | Captured + Hardware |
| Unknown (3rd in the handshake) | `0D` | `1948` | query; reply 34 bytes starting `06 00 07 02 0b 04 00 06` | Captured, unused |
| Serial number (4th in the handshake) | `0D` | `18C8` | query; reply 14 bytes: `0x64` then the ASCII serial | Captured, unused |
| Shell command (5th in the handshake) | `0D` | `1AC8` | write; the SDK sends the ASCII text `touch /app/private/resolution.conf` (34 bytes, valid payload CRC) on every connect. `libdev` also has `ugRunShellCmd` and `cp /app/private/LogFac* /log/ai/ -rf &` | Captured; **never sent by this app**, and not tested with any other text |
| Tracking speed | `04` | `0944` | `u8`: 2 standard, 3 sport (1 slow, 0 lazy); no readback | Captured |
| Zone tracking | `04` | `5084` | `u8` 0/1; no readback | Captured |
| Gimbal state | `04` | `6604` | query; reply 24 bytes, `i16` tenths of a degree, motor (roll, pitch, yaw) at `i16` index 3..6 | Captured + Hardware |
| Gimbal speed | `04` | `6484` | 3 × `f32` (roll, pitch, yaw) °/s. +pitch speed raises the pitch angle; **+yaw speed lowers the yaw angle** | Captured + Hardware |
| Gimbal stop | `04` | `6704` | none | Captured |
| Gimbal angle | `04` | `6444` | 3 × `f32` (roll, pitch, yaw) °; asked (10, 20) reached (9.9, 19.9) | Captured + Hardware |
| Sleep / wake | `02` | `A0C2` | `u32` LE: 0 wake, 1 sleep | Captured + Hardware |
| HDR read | `02` | `02C2` | query; reply `u32`: 0 off, 1 on (the status block byte 6 is the same value) | Captured |
| HDR mode list | `02` | `0342` | query; the Tiny 2 never answers (SDK times out) | Captured |
| Face exposure read | `02` | `2242` | query; reply `u32` 0/1. For a few seconds after a wake or a change (asleep or awake) the camera answers with an error frame instead; it settles later | Captured + Hardware |
| Mirror / flip write | `02` | `1842` | `u32` 0..=3; each value read back the same. The app uses only 0 off and 1 mirror. Which way 1 mirrors is not checked by eye yet (likely 1 mirror, 2 flip, 3 both) | Captured + Hardware (0/1) |
| Mirror / flip read | `02` | `1802` | query; reply `u32`. Awake, a read right after a write answers after 65–890 ms | Captured + Hardware |

Reply frames with byte 1 = `0x89` (bit 7 set, header length 16) are errors; seen for face
exposure reads (Captured). Because the camera can be busy for hundreds of milliseconds after a
change, the app waits up to 150 ms for a reply and re-sends a query up to 3 times.

Observed side effects (Hardware, 2026-12-18): right after waking, the camera ignores an AI mode
change for a few seconds (a re-send after ~4 s works). One full check that cycled mirror through
1, 2, 3 and 0 while awake ended with HDR off, and the next AI mode change was ignored for 6 s;
toggling only 0 and 1 did neither. In another run, a sleep sent right after an AI mode change
left the mode off and HDR off. The app reads HDR and AI mode from the status block every second,
so the UI always shows what the camera really did.

The word is the SDK's abstract `(device, set, id)` translated by its own `devIdToV3`,
`cmdSetToV3` and `cmdIdToV3`; `tools/capture/harness xlate dev set id` calls those
functions offline, and reproduced every captured word above. The payload for sleep/wake was
first guessed from the disassembly as `[1, status]` (the protocol-v0 branch); the camera ignored
it, and a capture showed the Tiny 2 takes the other branch, a `u32`.

## Camera terminal (standard UVC)

`CT_ZOOM_ABSOLUTE` (selector `0x0B`): 2 bytes, MIN 0, MAX 100, RES 1, DEF 0 (Captured). The
SDK's `cameraSetZoomAbsoluteR(r)` sends `(r - 1) * 100`, so 0..=100 is 1.00x..=2.00x.

The Image tab uses only standard UVC camera-terminal and processing-unit controls, found from
the class-specific descriptors (`FindNextAssociatedDescriptor`, type `0x24`).
Hardware ranges: exposure 1..=2500 (100 µs), gain 1..=32, white balance 2000..=10000 K step 100,
focus 0..=100, brightness/contrast/saturation/sharpness/hue 0..=100 (default 50), backlight
0..=18, power line default 3 (auto). Auto-exposure `GET_RES` reports `5` while the current mode
is `2` (auto), so the app writes 2 for auto and 1 for manual. Gamma is not offered.
A manual control (exposure, white balance temperature, focus) is read-only while its auto
switch is on (UVC 1.5 spec), so the app writes auto switches before manual values and re-reads
the manual control after an auto change, since the camera may move or clamp it.
OBSBOT-specific picture settings: HDR, face exposure and mirror are captured above (2026-12-18,
harness ops `wdr`, `wdr-get`, `faceae`, `faceae-get`, `mirror`, `mirror-get`). Face focus is
still not captured. Sleeping the camera once left the status at zoom 2 and FOV 3 (custom), and a
FOV change sent while asleep did not apply (Captured).

## Firmware update (SDK, not attempted)

`libdev` has a full upgrade engine (`DevUpgrade`, `reqDevUpgradeR`, `ugSendFirmwareData`,
`ugCheckFirmware`): the package has module headers and is verified on the camera, and some paths
switch the camera to an MTP or "UVC patch" (bspatch) mode. Firmware files come only from
`remo-api.obsbot.com/dms/v1/devices/firmwares-latest`. On this Mac that hourly check fails with
HTTP 302 (OBSBOT Center log, 2026-12-18) while the camera reports 6.0.4.11. Flashing is not
reproduced here: a wrong write can brick the camera, and it cannot be tested safely.

On 2026-12-18 the camera was updated to **6.0.13.1** with OBSBOT Center's own Manual Upgrade
(`Obsbot_tiny2_OA_E_All_6.0.13.1_release.bin` from OBSBOT's download page; header magic
`98ec20ab`, model `Obsbot_tiny2`, `OA_E`, chip `SSD268G`, version `u32` LE at `0x30`). OBSBOT
Center's log: progress 27 → system written, the camera re-enumerated as MTP and back to UVC,
"upgrade successfully!" in about 2.5 minutes. The update reset the AI mode to off.

Hardware check on 6.0.13.1 (Hardware): 52 of 53 checks pass, with every command in this file
unchanged and the firmware query reading 6.0.13.1. **Desk mode fails**: after `16 02 05 00` the
status goes to AI off instead of 5. OBSBOT's own SDK sends the same bytes (Captured), so the
encoding did not change; why the camera refuses it is not known yet. On 6.0.13.1 the research
harness also hangs inside the SDK after the first set call (`cameraSetDevRunStatusR`,
`cameraSetAiModeU`) until its 60 s alarm, although the command reaches the camera.

## Still to confirm on hardware

1. Which physical way positive yaw turns the head (the joystick's left/right).
2. Hotplug: reconnect after unplugging and replugging while the app runs.
3. Whether the device-info greeting is needed at all.
4. By eye: that mirror value 1 flips the image left-right (and what 2 and 3 do).
5. Which rule makes the camera refuse the face exposure read (it settles after a few seconds).
6. Why firmware 6.0.13.1 refuses Desk mode (does it work from OBSBOT Center, or only with the
   video stream open?).

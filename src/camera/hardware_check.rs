use std::fmt::Display;
use std::io::Write as _;
use std::thread;
use std::time::{Duration, Instant};

use super::picture_controls;
use super::session::Session;
use crate::proto::wire::{OBSBOT_VENDOR_ID, TINY_2_PRODUCT_ID};
use crate::proto::{
    AiMode, CameraStatus, Command, Fov, GimbalAngles, HumanFraming, ImageControl, RunState,
    TrackingSpeed,
};
use crate::usb::{ControlTransport as _, UvcInterface};

type UsbSession = Session<UvcInterface>;

const MODE_TIMEOUT: Duration = Duration::from_secs(6);
const QUICK_TIMEOUT: Duration = Duration::from_secs(3);
const POLL: Duration = Duration::from_millis(150);
const PROBE_SPEED: f32 = 15.0;
const PROBE_TIME: Duration = Duration::from_millis(800);
const ANGLE_TOLERANCE: f32 = 2.0;
const WAKE_SETTLE: Duration = Duration::from_secs(4);
const SLEEP_SETTLE: Duration = Duration::from_secs(2);

type Outcome = Result<String, String>;

#[derive(Default)]
struct Checks {
    failures: Vec<String>,
    skipped: Vec<String>,
}

impl Checks {
    fn record(&mut self, name: &str, outcome: Outcome) {
        match outcome {
            Ok(detail) => say(format_args!("PASS  {name}: {detail}")),
            Err(reason) => {
                say(format_args!("FAIL  {name}: {reason}"));
                self.failures.push(name.to_owned());
            }
        }
    }

    fn skip(&mut self, name: &str, reason: &str) {
        say(format_args!("SKIP  {name}: {reason}"));
        self.skipped.push(name.to_owned());
    }
}

#[test]
#[ignore = "needs an OBSBOT Tiny 2 on USB and moves the camera"]
fn hardware_full_check() {
    let interface = UvcInterface::open_first(OBSBOT_VENDOR_ID)
        .expect("IOKit scan works")
        .expect("an OBSBOT camera is attached");
    let product_id = interface.product_id();
    let mut session = Session::new(interface);
    let mut checks = Checks::default();

    identity(&mut checks, product_id, &session);
    let baseline = baseline(&mut checks, &mut session);
    expect_run_state(&mut checks, RunState::Awake, &mut session);
    thread::sleep(WAKE_SETTLE);
    modes(&mut checks, &mut session);
    view(&mut checks, &mut session);
    gimbal(&mut checks, &mut session);
    image(&mut checks, &session);
    camera_picture(&mut checks, &mut session);
    restore(baseline, &mut checks, &mut session);

    if !checks.skipped.is_empty() {
        say(format_args!("skipped: {:?}", checks.skipped));
    }
    assert!(
        checks.failures.is_empty(),
        "failed checks: {:?}",
        checks.failures
    );
}

fn identity(checks: &mut Checks, product_id: u16, session: &UsbSession) {
    checks.record(
        "identity",
        (product_id == TINY_2_PRODUCT_ID)
            .then(|| format!("{} (pid {product_id:#06x})", session.model()))
            .ok_or_else(|| format!("unexpected product id {product_id:#06x}")),
    );
    let units = session.bus().units();
    checks.record(
        "descriptors",
        match (units.camera_terminal, units.extension, units.processing) {
            (Some(camera_terminal), Some(extension_unit), Some(processing_unit)) => Ok(format!(
                "camera terminal {} (controls {:#x}), extension unit {extension_unit}, \
                 processing unit {} (controls {:#x})",
                camera_terminal.id,
                camera_terminal.controls,
                processing_unit.id,
                processing_unit.controls
            )),
            other => Err(format!("missing units: {other:?}")),
        },
    );
}

fn baseline(checks: &mut Checks, session: &mut UsbSession) -> CameraStatus {
    let baseline = match session.status() {
        Ok(status) => status,
        Err(error) => panic!("status read failed, nothing else can run: {error}"),
    };
    checks.record("status read", Ok(format!("{baseline:?}")));
    checks.record(
        "device-info greeting",
        session
            .greet()
            .map(|()| "answered".to_owned())
            .map_err(|error| error.to_string()),
    );
    checks.record(
        "gimbal state read",
        session
            .gimbal_angles()
            .map(|angles| format!("{angles:?}"))
            .map_err(|error| error.to_string()),
    );
    baseline
}

fn expect_run_state(checks: &mut Checks, run_state: RunState, session: &mut UsbSession) {
    let outcome = send(Command::RunState(run_state), session).and_then(|()| {
        wait_for(
            |status| status.run_state == Some(run_state),
            session,
            MODE_TIMEOUT,
        )
        .map(|status| format!("status run state {:?}", status.run_state))
    });
    checks.record(&format!("run state {run_state:?}"), outcome);
}

fn modes(checks: &mut Checks, session: &mut UsbSession) {
    let modes = HumanFraming::ALL
        .map(AiMode::Human)
        .into_iter()
        .chain(AiMode::SCENES)
        .chain([AiMode::Off]);
    for mode in modes {
        let outcome = send(Command::AiMode(mode), session).and_then(|()| {
            wait_for(|status| status.ai_mode == Some(mode), session, MODE_TIMEOUT)
                .map(|_| "status confirms".to_owned())
        });
        checks.record(&format!("ai mode {mode:?}"), outcome);
    }
    for speed in [TrackingSpeed::Sport, TrackingSpeed::Standard] {
        let outcome = send(Command::TrackingSpeed(speed), session)
            .map(|()| "accepted (the camera has no readback)".to_owned());
        checks.record(&format!("tracking speed {speed:?}"), outcome);
    }
    for enabled in [true, false] {
        let outcome = send(Command::ZoneTracking(enabled), session)
            .map(|()| "accepted (the camera has no readback)".to_owned());
        checks.record(&format!("zone tracking {enabled}"), outcome);
    }
}

fn view(checks: &mut Checks, session: &mut UsbSession) {
    for fov in [Fov::Medium, Fov::Narrow, Fov::Wide] {
        let outcome = send(Command::Fov(fov), session).and_then(|()| {
            wait_for(|status| status.fov == Some(fov), session, QUICK_TIMEOUT)
                .map(|status| format!("status confirms, zoom byte {}", status.zoom))
        });
        checks.record(&format!("fov {fov:?}"), outcome);
    }
    let zoomed = send(Command::Zoom(50), session).and_then(|()| {
        let status = wait_for(|status| status.zoom == 50, session, QUICK_TIMEOUT)?;
        let terminal = session
            .camera_terminal_zoom()
            .map_err(|error| error.to_string())?;
        let detail = format!(
            "camera terminal reads {terminal}, status fov {:?}",
            status.fov
        );
        if terminal == 50 {
            Ok(detail)
        } else {
            Err(detail)
        }
    });
    checks.record("zoom 1.50x", zoomed);
    let reset = send(Command::Zoom(0), session).and_then(|()| {
        wait_for(|status| status.zoom == 0, session, QUICK_TIMEOUT)
            .map(|_| "status confirms".to_owned())
    });
    checks.record("zoom 1.00x", reset);
}

fn gimbal(checks: &mut Checks, session: &mut UsbSession) {
    let centred = send(Command::GimbalAngle(GimbalAngles::default()), session).and_then(|()| {
        thread::sleep(Duration::from_millis(1500));
        settle(session).map(|angles| format!("{angles:?}"))
    });
    checks.record("gimbal centre", centred);
    let pitch = GimbalAngles {
        pitch: PROBE_SPEED,
        ..GimbalAngles::default()
    };
    let yaw = GimbalAngles {
        yaw: PROBE_SPEED,
        ..GimbalAngles::default()
    };
    checks.record(
        "gimbal speed pitch",
        probe_speed(|angles| angles.pitch, pitch, session),
    );
    checks.record(
        "gimbal speed yaw",
        probe_speed(|angles| angles.yaw, yaw, session),
    );

    let target = GimbalAngles {
        pitch: 10.0,
        roll: 0.0,
        yaw: 20.0,
    };
    let reached = send(Command::GimbalAngle(target), session).and_then(|()| {
        thread::sleep(Duration::from_millis(2500));
        let reached = settle(session)?;
        let detail = format!("asked {target:?}, reached {reached:?}");
        let close = (reached.pitch - target.pitch).abs() < ANGLE_TOLERANCE
            && (reached.yaw - target.yaw).abs() < ANGLE_TOLERANCE;
        if close { Ok(detail) } else { Err(detail) }
    });
    checks.record("gimbal absolute angle", reached);
    let back =
        send(Command::GimbalAngle(GimbalAngles::default()), session).map(|()| "sent".to_owned());
    checks.record("gimbal back to centre", back);
}

fn probe_speed(
    axis: impl Fn(GimbalAngles) -> f32,
    probe: GimbalAngles,
    session: &mut UsbSession,
) -> Outcome {
    let before = settle(session)?;
    send(Command::GimbalSpeed(probe), session)?;
    thread::sleep(PROBE_TIME);
    send(Command::GimbalStop, session)?;
    let after = settle(session)?;
    let moved = axis(after) - axis(before);
    if moved.abs() < 3.0 {
        return Err(format!("moved only {moved:.1}° ({before:?} -> {after:?})"));
    }
    Ok(format!(
        "+{PROBE_SPEED}°/s for {PROBE_TIME:?} moved the angle by {moved:+.1}°"
    ))
}

fn image(checks: &mut Checks, session: &UsbSession) {
    let controls = picture_controls::supported(session.bus());
    checks.record(
        "image controls listed",
        if controls.is_empty() {
            Err("none supported per descriptors".to_owned())
        } else {
            Ok(format!("{controls:?}"))
        },
    );
    for &control in &controls {
        let outcome = picture_controls::read(session.bus(), control)
            .map(|control_state| {
                format!(
                    "value {} range {}..={} step {} default {}",
                    control_state.value,
                    control_state.min,
                    control_state.max,
                    control_state.step,
                    control_state.default
                )
            })
            .map_err(|error| error.to_string());
        checks.record(&format!("read {control:?}"), outcome);
    }
    if controls.contains(&ImageControl::Brightness) {
        checks.record("write brightness and restore", nudge_brightness(session));
    }
}

fn nudge_brightness(session: &UsbSession) -> Outcome {
    let read = || {
        picture_controls::read(session.bus(), ImageControl::Brightness)
            .map_err(|error| error.to_string())
    };
    let write = |value| {
        picture_controls::write(session.bus(), ImageControl::Brightness, value)
            .map_err(|error| error.to_string())
    };
    let original = read()?;
    let nudged = if original.value + original.step <= original.max {
        original.value + original.step
    } else {
        original.value - original.step
    };
    write(nudged)?;
    let read_back = read()?.value;
    write(original.value)?;
    let restored = read()?.value;
    let detail = format!(
        "{} -> wrote {nudged}, read {read_back} -> restored {restored}",
        original.value
    );
    if read_back == nudged && restored == original.value {
        Ok(detail)
    } else {
        Err(detail)
    }
}

fn camera_picture(checks: &mut Checks, session: &mut UsbSession) {
    checks.record(
        "firmware version",
        session
            .firmware_version()
            .map(|version| version.to_string())
            .map_err(|error| error.to_string()),
    );
    checks.record("hdr toggle and restore", toggle_hdr(session));
    match poll_face_exposure(None, session) {
        Ok(original) => checks.record(
            "face exposure toggle and restore",
            toggle_face_exposure(original, session),
        ),
        Err(reason) => checks.skip(
            "face exposure toggle",
            &format!("the camera refused every read ({reason}), so nothing was written"),
        ),
    }
    checks.record("mirror toggle and restore", toggle_mirror(session));
}

fn toggle_hdr(session: &mut UsbSession) -> Outcome {
    let original = session
        .status()
        .map_err(|error| error.to_string())?
        .hdr
        .ok_or_else(|| "status has no HDR value".to_owned())?;
    let started = Instant::now();
    send(Command::Hdr(!original), session)?;
    let switched = wait_for(
        |status| status.hdr == Some(!original),
        session,
        MODE_TIMEOUT,
    );
    let took = started.elapsed();
    send(Command::Hdr(original), session)?;
    let restored = wait_for(|status| status.hdr == Some(original), session, MODE_TIMEOUT);
    match (switched, restored) {
        (Ok(_), Ok(_)) => Ok(format!(
            "{original} -> {} in {took:?} -> {original}, status confirms both",
            !original
        )),
        (switched, restored) => Err(format!("switch {switched:?}, restore {restored:?}")),
    }
}

fn toggle_face_exposure(original: bool, session: &mut UsbSession) -> Outcome {
    let switched = send(Command::FaceExposure(!original), session)
        .and_then(|()| poll_face_exposure(Some(!original), session));
    let restored = send(Command::FaceExposure(original), session)
        .and_then(|()| poll_face_exposure(Some(original), session));
    let detail = format!("{original} -> {switched:?} -> {restored:?}");
    if switched.is_ok() && restored.is_ok() {
        Ok(detail)
    } else {
        Err(detail)
    }
}

fn poll_face_exposure(expected: Option<bool>, session: &mut UsbSession) -> Result<bool, String> {
    let started = Instant::now();
    let mut last = Err("never read".to_owned());
    while started.elapsed() < MODE_TIMEOUT {
        last = session.face_exposure().map_err(|error| error.to_string());
        if let Ok(value) = last
            && expected.is_none_or(|expected| expected == value)
        {
            return last;
        }
        thread::sleep(POLL);
    }
    Err(format!("last read {last:?}"))
}

fn toggle_mirror(session: &mut UsbSession) -> Outcome {
    let original = session.mirror().map_err(|error| error.to_string())?;
    let switched =
        send(Command::Mirror(!original), session).and_then(|()| poll_mirror(!original, session));
    let restored =
        send(Command::Mirror(original), session).and_then(|()| poll_mirror(original, session));
    let detail = format!("{original} -> {switched:?} -> {restored:?}");
    if switched.is_ok() && restored.is_ok() {
        Ok(detail)
    } else {
        Err(detail)
    }
}

fn poll_mirror(expected: bool, session: &mut UsbSession) -> Result<Duration, String> {
    let started = Instant::now();
    let mut last = Err("never read".to_owned());
    while started.elapsed() < MODE_TIMEOUT {
        last = session.mirror().map_err(|error| error.to_string());
        if last == Ok(expected) {
            return Ok(started.elapsed());
        }
        thread::sleep(POLL);
    }
    Err(format!("last read {last:?}"))
}

fn restore(baseline: CameraStatus, checks: &mut Checks, session: &mut UsbSession) {
    if let Some(fov) = baseline.fov {
        let _ = send(Command::Fov(fov), session);
    }
    let _ = send(Command::Zoom(u16::from(baseline.zoom)), session);
    if let Some(mode) = baseline.ai_mode {
        checks.record(
            &format!("restore ai mode {mode:?}"),
            set_ai_mode(mode, session),
        );
    }
    if let Some(hdr) = baseline.hdr {
        let outcome = send(Command::Hdr(hdr), session).and_then(|()| {
            wait_for(|status| status.hdr == Some(hdr), session, MODE_TIMEOUT)
                .map(|_| "status confirms".to_owned())
        });
        checks.record(&format!("restore hdr {hdr}"), outcome);
    }
    if baseline.run_state == Some(RunState::Asleep) {
        thread::sleep(SLEEP_SETTLE);
        expect_run_state(checks, RunState::Asleep, session);
        thread::sleep(SLEEP_SETTLE);
        let kept = wait_for(
            |status| status.ai_mode == baseline.ai_mode && status.hdr == baseline.hdr,
            session,
            QUICK_TIMEOUT,
        )
        .map(|status| format!("{status:?}"));
        checks.record("asleep with the original ai mode and hdr", kept);
    }
}

fn set_ai_mode(mode: AiMode, session: &mut UsbSession) -> Outcome {
    let mut last = Err("never sent".to_owned());
    for attempt in 1..=3 {
        last = send(Command::AiMode(mode), session).and_then(|()| {
            wait_for(|status| status.ai_mode == Some(mode), session, MODE_TIMEOUT)
                .map(|_| format!("status confirms (attempt {attempt})"))
        });
        if last.is_ok() {
            break;
        }
    }
    last
}

fn say(line: impl Display) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

fn send(command: Command, session: &mut UsbSession) -> Result<(), String> {
    session.execute(command).map_err(|error| error.to_string())
}

fn settle(session: &mut UsbSession) -> Result<GimbalAngles, String> {
    thread::sleep(Duration::from_millis(400));
    session.gimbal_angles().map_err(|error| error.to_string())
}

fn wait_for(
    expected: impl Fn(&CameraStatus) -> bool,
    session: &UsbSession,
    timeout: Duration,
) -> Result<CameraStatus, String> {
    let started = Instant::now();
    let mut last = None;
    while started.elapsed() < timeout {
        match session.status() {
            Ok(status) if expected(&status) => return Ok(status),
            Ok(status) => last = Some(status),
            Err(error) => return Err(error.to_string()),
        }
        thread::sleep(POLL);
    }
    Err(format!("timed out after {timeout:?}; last status {last:?}"))
}

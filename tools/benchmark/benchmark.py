#!/usr/bin/env python3
import argparse
import json
import os
import platform
import re
import signal
import statistics
import subprocess
import threading
import time
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OBSBOT_APP = Path("/Applications/OBSBOT_Center.app")
OBSBOT_LOGS = Path.home() / "Library/Application Support/OBSBOT_Center/centerLogs"
OBSBOT_LOG_NAME = re.compile(r"^(\d{4}-\d{2}-\d{2}) \d{2}-\d{2}-\d{2}\.txt$")
OBSBOT_LOG_TIME = re.compile(r"^(\d{2}):(\d{2}):(\d{2})\.(\d{3}): ")
WEBCAMCRAFT_APP = ROOT / "dist/WebcamCraft.app"
WEBCAMCRAFT_WINDOW = WEBCAMCRAFT_APP / "Contents/MacOS/webcamcraft"

GAP_SECONDS = 5
IDLE_SECONDS = 20
POLL_SECONDS = 0.005
READY_TIMEOUT = 90
SETTLE_SECONDS = 10


def bundle_processes(bundle):
    listing = subprocess.run(
        ["ps", "-axo", "pid=,command="], capture_output=True, check=True, text=True
    ).stdout
    prefix = f"{bundle}/"
    found = []
    for line in listing.splitlines():
        pid, _, command = line.strip().partition(" ")
        if command.startswith(prefix):
            found.append(int(pid))
    return found


def cpu_seconds(pid):
    output = subprocess.run(
        ["ps", "-o", "time=", "-p", str(pid)], capture_output=True, text=True
    ).stdout.strip()
    if not output:
        return 0.0
    total = 0.0
    for part in output.replace("-", ":").split(":"):
        total = total * 60 + float(part)
    return total


def footprint_bytes(pid):
    output = subprocess.run(
        ["footprint", "-p", str(pid), "-f", "bytes"], capture_output=True, text=True
    ).stdout
    match = re.search(r"Footprint: (\d+) B", output)
    return int(match.group(1)) if match else 0


def thread_count(pid):
    output = subprocess.run(
        ["ps", "-M", "-p", str(pid)], capture_output=True, text=True
    ).stdout
    return max(len(output.splitlines()) - 1, 0)


def remote_endpoints(pids):
    if not pids:
        return set()
    output = subprocess.run(
        ["lsof", "-nP", "-a", "-i", "-p", ",".join(map(str, pids)), "-F", "n"],
        capture_output=True,
        text=True,
    ).stdout
    return {line[1:].split("->", 1)[1] for line in output.splitlines() if "->" in line}


def bundle_size_megabytes(bundle):
    output = subprocess.run(
        ["du", "-sk", str(bundle)], capture_output=True, check=True, text=True
    ).stdout
    return int(output.split()[0]) / 1024


def stop(pids):
    for pid in pids:
        try:
            os.kill(pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline and any(alive(pid) for pid in pids):
        time.sleep(0.1)
    for pid in pids:
        if alive(pid):
            os.kill(pid, signal.SIGKILL)


def alive(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    return True


def measure_running(bundle, endpoints):
    deadline = time.monotonic() + SETTLE_SECONDS
    while time.monotonic() < deadline:
        endpoints |= remote_endpoints(bundle_processes(bundle))
        time.sleep(1)
    pids = bundle_processes(bundle)
    started = time.monotonic()
    first = {pid: cpu_seconds(pid) for pid in pids}
    deadline = started + IDLE_SECONDS
    while time.monotonic() < deadline:
        endpoints |= remote_endpoints(pids)
        time.sleep(1)
    elapsed = time.monotonic() - started
    used = sum(cpu_seconds(pid) - first[pid] for pid in pids if alive(pid))
    return {
        "idle_cpu_percent": round(used / elapsed * 100, 2),
        "memory_megabytes": round(
            sum(footprint_bytes(pid) for pid in pids) / 1024 / 1024, 1
        ),
        "network_endpoints": len(endpoints),
        "processes": len(pids),
        "threads": sum(thread_count(pid) for pid in pids),
    }


def newest_obsbot_log(since):
    candidates = [
        path
        for path in OBSBOT_LOGS.iterdir()
        if OBSBOT_LOG_NAME.match(path.name) and path.stat().st_mtime >= since - 1
    ]
    return max(candidates, key=lambda path: path.stat().st_mtime, default=None)


def obsbot_line_time(day, line):
    match = OBSBOT_LOG_TIME.match(line)
    if not match:
        return None
    hours, minutes, seconds, millis = map(int, match.groups())
    moment = datetime.strptime(day, "%Y-%m-%d").replace(
        hour=hours, minute=minutes, second=seconds, microsecond=millis * 1000
    )
    return moment.timestamp()


def run_obsbot():
    if bundle_processes(OBSBOT_APP):
        raise SystemExit("OBSBOT Center is already running: quit it first")
    launched = time.time()
    subprocess.Popen(
        [str(OBSBOT_APP / "Contents/MacOS/OBSBOT_Main")],
        stderr=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL,
    )
    endpoints = set()
    deadline = time.monotonic() + READY_TIMEOUT
    window = camera = None
    while camera is None and time.monotonic() < deadline:
        endpoints |= remote_endpoints(bundle_processes(OBSBOT_APP))
        log = newest_obsbot_log(launched)
        if log is not None:
            day = OBSBOT_LOG_NAME.match(log.name).group(1)
            for line in log.read_text(errors="replace").splitlines():
                if window is None and "Startup complete" in line:
                    window = obsbot_line_time(day, line)
                if camera is None and "device added:" in line:
                    camera = obsbot_line_time(day, line)
        time.sleep(0.2)
    if camera is None:
        stop(bundle_processes(OBSBOT_APP))
        raise SystemExit("OBSBOT Center never reported the camera")
    result = {
        "camera_ready_seconds": round(camera - launched, 3),
        "window_ready_seconds": round(window - launched, 3) if window else None,
    }
    result |= measure_running(OBSBOT_APP, endpoints)
    stop(bundle_processes(OBSBOT_APP))
    return result


def window_pids():
    listing = subprocess.run(
        ["ps", "-axo", "pid=,command="], capture_output=True, check=True, text=True
    ).stdout
    return [
        int(line.split()[0])
        for line in listing.splitlines()
        if line.strip().partition(" ")[2] == str(WEBCAMCRAFT_WINDOW)
    ]


def run_webcamcraft():
    if window_pids():
        raise SystemExit("the WebcamCraft window is already open: close it first")
    lines = []
    launched = time.monotonic()
    process = subprocess.Popen(
        [str(WEBCAMCRAFT_WINDOW)],
        env=os.environ | {"WEBCAMCRAFT_LOG": "info"},
        stderr=subprocess.PIPE,
        stdout=subprocess.DEVNULL,
        text=True,
    )

    def read_log():
        for line in process.stderr:
            lines.append((time.monotonic() - launched, line))

    threading.Thread(target=read_log, daemon=True).start()
    window = camera = None
    deadline = launched + READY_TIMEOUT
    while (camera is None or window is None) and time.monotonic() < deadline:
        for moment, line in list(lines):
            if window is None and "first frame" in line:
                window = moment
            if camera is None and "connected to" in line:
                camera = moment
        time.sleep(POLL_SECONDS)
    if camera is None:
        stop([process.pid])
        raise SystemExit("WebcamCraft never reported the camera")
    result = {
        "camera_ready_seconds": round(camera, 3),
        "window_ready_seconds": round(window, 3) if window is not None else None,
    }
    result |= measure_running(WEBCAMCRAFT_APP, set())
    stop([process.pid])
    process.wait()
    return result


def machine():
    chip = subprocess.run(
        ["sysctl", "-n", "machdep.cpu.brand_string"], capture_output=True, text=True
    ).stdout.strip()
    memory = int(
        subprocess.run(
            ["sysctl", "-n", "hw.memsize"], capture_output=True, text=True
        ).stdout.strip()
    )
    return {
        "chip": chip,
        "macos": platform.mac_ver()[0],
        "memory_gigabytes": round(memory / 1024**3),
    }


def bundle_version(bundle):
    return subprocess.run(
        [
            "/usr/libexec/PlistBuddy",
            "-c",
            "Print :CFBundleShortVersionString",
            str(bundle / "Contents/Info.plist"),
        ],
        capture_output=True,
        text=True,
    ).stdout.strip()


def summarize(runs):
    keys = [key for key in runs[0] if all(run[key] is not None for run in runs)]
    return {
        key: {
            "maximum": max(run[key] for run in runs),
            "median": statistics.median(run[key] for run in runs),
            "minimum": min(run[key] for run in runs),
        }
        for key in keys
    }


def main():
    parser = argparse.ArgumentParser(
        description="Launch OBSBOT Center and WebcamCraft in turn and measure both."
    )
    parser.add_argument("--output", default=str(ROOT / "resources/benchmark/results.json"))
    parser.add_argument("--runs", type=int, default=5)
    arguments = parser.parse_args()
    apps = {
        "obsbot_center": (OBSBOT_APP, run_obsbot),
        "webcamcraft": (WEBCAMCRAFT_APP, run_webcamcraft),
    }
    results = {"machine": machine(), "runs_per_app": arguments.runs, "apps": {}}
    for name, (bundle, launch) in apps.items():
        runs = []
        for number in range(1, arguments.runs + 1):
            run = launch()
            print(f"{name} run {number}: {json.dumps(run)}", flush=True)
            runs.append(run)
            time.sleep(GAP_SECONDS)
        results["apps"][name] = {
            "runs": runs,
            "size_megabytes": round(bundle_size_megabytes(bundle), 1),
            "summary": summarize(runs),
            "version": bundle_version(bundle),
        }
    output = Path(arguments.output)
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(results, indent=2) + "\n")
    print(f"wrote {output}")


if __name__ == "__main__":
    main()

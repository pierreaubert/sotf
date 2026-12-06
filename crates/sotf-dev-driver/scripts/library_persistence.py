#!/usr/bin/env python3
"""Exercise library import and restart in a disposable GPUI QA directory.

Build sotf-desktop with dev-api and sotf-dev-driver first; ffmpeg is required.
Run from any directory: python3 crates/sotf-dev-driver/scripts/library_persistence.py
Artifacts remain under target/qa-gpui/library-persistence for inspection.
"""

import os
from pathlib import Path
import secrets
import socket
import sqlite3
import subprocess
import tempfile
import time
import urllib.error
import urllib.request

ROOT = Path(__file__).resolve().parents[3]
APP = ROOT / "target/debug/sotf-desktop"
DRIVER = ROOT / "target/debug/sotf-dev-driver"
SCENARIOS = ROOT / "crates/sotf-dev-driver/scenarios"


def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def main():
    artifacts = ROOT / "target/qa-gpui/library-persistence"
    artifacts.mkdir(parents=True, exist_ok=True)
    run = Path(tempfile.mkdtemp(prefix="run-", dir=artifacts))
    print(f"QA artifacts: {run}", flush=True)
    config, library = run / "config", run / "library"
    config.mkdir()
    library.mkdir()
    subprocess.run([
        "ffmpeg", "-v", "error", "-f", "lavfi", "-i", "sine=frequency=440:duration=1",
        "-metadata", "title=QA Needle Track", "-metadata", "artist=QA Needle Artist",
        "-metadata", "album=QA Needle Album", "-metadata", "album_artist=QA Needle Artist",
        "-c:a", "flac", "-n", str(library / "needle.flac"),
    ], check=True)
    app_port, run_id = free_port(), secrets.token_hex(16)

    app_url = f"http://127.0.0.1:{app_port}"
    headers = {"x-sotf-dev-run-id": run_id}
    app = None
    missing = run / "library-unavailable"

    def start(onboarding):
        env = os.environ.copy()
        env.update(SOTF_QA_DIR=str(config), SOTF_DEV_API_PORT=str(app_port),
                   SOTF_DEV_API_RUN_ID=run_id)
        env.pop("SOTF_QA_BACKGROUND", None)
        args = [str(APP), "--qa", str(config), "--size", "1280x900"]
        if onboarding:
            args.append("--qa-onboarding")
        log = (run / ("restart.log" if onboarding else "import.log")).open("ab")
        process = subprocess.Popen(args, cwd=ROOT, env=env, stdout=log, stderr=log)
        log.close()
        deadline = time.monotonic() + 30
        while time.monotonic() < deadline:
            if process.poll() is not None:
                raise RuntimeError(f"QA app exited with {process.returncode}; inspect {run}")
            try:
                request = urllib.request.Request(app_url + "/health", headers=headers)
                with urllib.request.urlopen(request, timeout=1) as response:
                    if response.status == 200:
                        return process
            except (urllib.error.URLError, TimeoutError, OSError):
                time.sleep(0.1)
        process.terminate()
        process.wait(timeout=10)
        raise RuntimeError(f"QA app did not become ready; inspect {run}")

    def stop(process):
        request = urllib.request.Request(app_url + "/quit", data=b"{}", headers=headers, method="POST")
        try:
            urllib.request.urlopen(request, timeout=5).close()
            process.wait(timeout=10)
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=10)

    def assert_database():
        with sqlite3.connect(config / "music.db") as database:
            album = database.execute("SELECT title, artist FROM albums").fetchall()
            tracks = database.execute("SELECT title FROM tracks").fetchall()
        if album != [("QA Needle Album", "QA Needle Artist")] or tracks != [("QA Needle Track",)]:
            raise AssertionError(f"Unexpected persisted metadata: {album!r}, {tracks!r}")

    def scenario(name):
        env = os.environ.copy()
        env["SOTF_DEV_API_RUN_ID"] = run_id
        subprocess.run([str(DRIVER), "--url", app_url, "-v", str(SCENARIOS / name)],
                       cwd=ROOT, env=env, check=True)

    try:
        app = start(False)
        scenario("library_import_persistence_import.scn")
        assert_database()
        stop(app)
        app = start(True)
        scenario("library_import_persistence_restart.scn")
        assert_database()
        stop(app)
        library.rename(missing)
        app = start(True)
        scenario("library_import_persistence_missing.scn")
        assert_database()
        stop(app)
        missing.rename(library)
        app = start(True)
        scenario("library_import_persistence_restart.scn")
        assert_database()
        scenario("library_import_persistence_remove.scn")
        stop(app)
        app = start(True)
        scenario("library_import_persistence_removed_restart.scn")
        stop(app)
        app = None
        print(f"PASS: artifacts at {run}")
    finally:
        if app is not None and app.poll() is None:
            stop(app)
        if missing.exists() and not library.exists():
            missing.rename(library)


if __name__ == "__main__":
    main()

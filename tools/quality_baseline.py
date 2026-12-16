"""Run the release quality gates and save a local, reproducible summary."""

from datetime import datetime, timezone
import json
import platform
from pathlib import Path
import subprocess
import sys
import time


ROOT = Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "out" / "quality-baseline.json"
TIMEOUT_SECONDS = 600
COMMANDS = [
    ["cargo", "fmt", "--check"],
    ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
    ["cargo", "test", "--test", "golden"],
    ["cargo", "test", "--test", "pdf"],
    ["cargo", "test", "--test", "topics"],
    ["cargo", "test", "--test", "input_robustness"],
    ["cargo", "test", "--test", "data_reuse"],
    ["cargo", "test"],
    [sys.executable, "skills/helixlang/maintain/extract.py", "--check"],
    ["node", "skills/helixlang/maintain/verify_golden.mjs"],
    ["node", "skills/helixlang/tools/selftest.mjs"],
]


def output_of(command):
    result = subprocess.run(
        command,
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=TIMEOUT_SECONDS,
    )
    return (result.stdout + result.stderr).strip()


def as_text(value):
    if isinstance(value, bytes):
        return value.decode("utf-8", errors="replace")
    return value or ""


def main():
    metadata = {
        "started_utc": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "platform": platform.platform(),
        "machine": platform.machine(),
        "python": platform.python_version(),
        "rustc": output_of(["rustc", "--version", "--verbose"]),
        "cargo": output_of(["cargo", "--version"]),
        "node": output_of(["node", "--version"]),
        "commit": output_of(["git", "rev-parse", "HEAD"]),
        "timeout_seconds_per_command": TIMEOUT_SECONDS,
        "commands": [],
    }

    for command in COMMANDS:
        label = " ".join(command)
        started = time.perf_counter()
        try:
            output = output_of(command)
        except (subprocess.CalledProcessError, subprocess.TimeoutExpired) as error:
            elapsed = time.perf_counter() - started
            record = {"command": label, "seconds": round(elapsed, 3), "ok": False}
            if isinstance(error, subprocess.CalledProcessError):
                record["exit_code"] = error.returncode
                record["output_tail"] = as_text(error.stdout)[-4000:] + as_text(error.stderr)[-4000:]
            else:
                record["timeout"] = TIMEOUT_SECONDS
                record["output_tail"] = as_text(error.stdout)[-4000:]
            metadata["commands"].append(record)
            print(f"FAIL {label} ({elapsed:.2f}s)", file=sys.stderr)
            OUTPUT.parent.mkdir(parents=True, exist_ok=True)
            OUTPUT.write_text(json.dumps(metadata, indent=2) + "\n", encoding="utf-8")
            return 1

        elapsed = time.perf_counter() - started
        metadata["commands"].append({"command": label, "seconds": round(elapsed, 3), "ok": True})
        last_line = output.splitlines()[-1] if output else "ok"
        print(f"PASS {label} ({elapsed:.2f}s): {last_line}", flush=True)

    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps(metadata, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"Summary: {OUTPUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

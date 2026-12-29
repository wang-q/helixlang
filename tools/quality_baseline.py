"""Run the full local checks once and keep a log for every attempted command."""

from datetime import datetime, timezone
import json
import os
from pathlib import Path
import platform
import re
import shlex
import signal
import subprocess
import sys
import tempfile
import time


ROOT = Path(__file__).resolve().parent.parent
TIMEOUT_SECONDS = 600
PROBES = {
    "commit": ["git", "rev-parse", "HEAD"],
    "dirty": ["git", "status", "--porcelain"],
    "rustc": ["rustc", "--version", "--verbose"],
    "cargo": ["cargo", "--version"],
    "node": ["node", "--version"],
}
COMMANDS = [
    ["cargo", "fmt", "--all", "--check"],
    ["cargo", "clippy", "--locked", "--workspace", "--all-targets", "--", "-D", "warnings"],
    ["cargo", "test", "--locked", "--workspace"],
    ["cargo", "test", "--locked", "--workspace", "--no-default-features"],
    ["cargo", "test", "--locked", "--workspace", "--no-default-features", "--features", "png"],
    ["cargo", "test", "--locked", "-p", "helixlang", "--example", "grouped"],
    [sys.executable, "tools/check_features.py"],
    [sys.executable, "-m", "unittest", "discover", "-s", "tools", "-p", "test_*.py", "-v"],
    [sys.executable, "skills/helixlang/maintain/extract.py", "--check"],
    [sys.executable, "tools/pages.py"],
    [sys.executable, "tools/gallery.py", "--check"],
]
BUILD_OPTIONS = (
    "CARGO_BUILD_JOBS", "CARGO_BUILD_TARGET", "CARGO_TARGET_DIR", "CARGO_INCREMENTAL",
    "CARGO_PROFILE_DEV_DEBUG", "CARGO_PROFILE_TEST_DEBUG", "RUST_TEST_THREADS",
)


def test_counts(output):
    # Each Rust test executable, including the last doctest harness, reports separately.
    results = re.findall(r"^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;",
                         output, re.M)
    if results:
        return {key: sum(map(int, column))
                for key, column in zip(("passed", "failed", "ignored"), zip(*results))}
    ran = re.search(r"^Ran (\d+) tests? in ", output, re.M)
    if ran:
        skipped = re.search(r"skipped=(\d+)", output[ran.end():])
        return {"run": int(ran[1]), "skipped": int(skipped[1]) if skipped else 0}


def run_step(step, path, env):
    start = time.perf_counter()
    step["log"] = str(path.relative_to(ROOT))
    with path.open("wb") as log:
        try:
            with subprocess.Popen(step["argv"], cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT,
                                  start_new_session=os.name == "posix") as process:
                try:
                    step["exit_code"] = process.wait(timeout=TIMEOUT_SECONDS)
                    step["status"] = "failed" if process.returncode else "passed"
                except (subprocess.TimeoutExpired, KeyboardInterrupt) as error:
                    # Cargo and the site builder start their own subprocesses.
                    if os.name == "posix":
                        os.killpg(process.pid, signal.SIGKILL)
                    else:
                        process.kill()
                    step["status"] = "interrupted" if isinstance(error, KeyboardInterrupt) else "timeout"
        except OSError as error:
            step["status"] = "missing" if isinstance(error, FileNotFoundError) else "failed"
            log.write(f"{step['argv'][0]}: {error}\n".encode("utf-8", errors="replace"))
    step["seconds"] = round(time.perf_counter() - start, 3)
    return path.read_text(encoding="utf-8", errors="replace")


def main():
    start = time.perf_counter()
    output = ROOT / "out/quality-baseline.json"
    output.parent.mkdir(parents=True, exist_ok=True)
    logs = Path(tempfile.mkdtemp(prefix="quality-", dir=output.parent))
    env = dict(os.environ, CARGO_TERM_COLOR="never")
    env.pop("HXS_FILL", None)  # Never update the illustration baseline during verification.
    plan = list(PROBES.items()) + [(None, cmd) for cmd in COMMANDS]
    steps = [{"argv": argv, "cwd": str(ROOT), "status": "not_run"} for _, argv in plan]
    report = {
        "started_utc": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "platform": platform.platform(),
        "machine": platform.machine(),
        "python": platform.python_version(),
        "options": {k: env[k] for k in BUILD_OPTIONS if k in env},
        "timeout_seconds_per_command": TIMEOUT_SECONDS,
        "commands": steps,
        "ok": False,
    }
    for number, (probe, argv) in enumerate(plan, 1):
        step = steps[number - 1]
        text = run_step(step, logs / f"{number:02d}.log", env)
        label = f"{shlex.join(argv)} ({step['seconds']:.2f}s)"
        counts = test_counts(text)
        if counts:
            step["tests"] = counts
            label += " " + ", ".join(f"{count} {key}" for key, count in counts.items())
        if step["status"] != "passed":
            step["output_tail"] = text[-4000:]
            print(f"FAIL {label} [{step['status']}] {step['log']}", file=sys.stderr)
            break
        if probe:
            report[probe] = bool(text.strip()) if probe == "dirty" else text.strip()
        print(f"PASS {label}", flush=True)
    else:
        report["ok"] = True
    report["seconds"] = round(time.perf_counter() - start, 3)
    output.write_bytes((json.dumps(report, indent=2, ensure_ascii=False) + "\n").encode("utf-8"))
    print(f"Summary: {output.relative_to(ROOT)} ({report['seconds']:.2f}s)")
    return 0 if report["ok"] else 1


if __name__ == "__main__":
    raise SystemExit(main())

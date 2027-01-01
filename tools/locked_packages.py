"""Find the dependency sources selected by Cargo for a locked build."""
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def metadata(*options):
    return json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", *options], cwd=ROOT,
    ))


def registry_package(graph, name):
    matches = [p for p in graph["packages"] if p["name"] == name]
    if len(matches) != 1 or matches[0]["source"] != "registry+https://github.com/rust-lang/crates.io-index":
        raise SystemExit(f"Expected one crates.io package for {name}, found {[p['id'] for p in matches]}")
    return matches[0]


def registry_source(graph, name):
    return Path(registry_package(graph, name)["manifest_path"]).parent

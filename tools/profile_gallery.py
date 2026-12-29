"""Measure bundled plot.hxs examples with the release CLI, or compare two reports."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
from statistics import median
import subprocess
import sys
from tempfile import TemporaryDirectory

import gallery
from figures import goldens
from handbook import ROOT


LIMIT = 1_000_000
WORK = ("budgets", "charged", "unattributed")
SITE = re.compile(r"^  (.+):\d+:\d+  visits=[1-9]\d* exclusive=(\d+) inclusive=\d+$", re.M)


def work_report(stderr):
    headers = [s for s in stderr.splitlines() if s.startswith("Expression work for ")]
    if len(headers) != 1:
        raise ValueError(f"Expected one expression work report, got {len(headers)}")
    match = re.fullmatch(r"Expression work for main\.hxs: budgets=(\d+) charged=(\d+) unattributed=(\d+)",
                         headers[0])
    if not match:
        raise ValueError(f"Invalid expression work report: {headers[0]}")
    work = dict(zip(WORK, map(int, match.groups())))
    sites = SITE.findall(stderr)
    if not any(name == "std:plot.hxs" for name, _ in sites):
        raise ValueError("Missing std:plot.hxs initialization")
    if sum(int(cost) for _, cost in sites) + work["unattributed"] != work["charged"]:
        raise ValueError("Expression work totals disagree")
    return work


def compile_figure(figure, compiler, expected):
    code = figure["code"].encode("utf-8")
    tables = {}
    with TemporaryDirectory() as tmp:
        folder = Path(tmp)
        (folder / "main.hxs").write_bytes(code)
        command = [*compiler, "main.hxs", "--work-limit", str(LIMIT), "--profile", "-o", "out.svg"]
        for name, text in sorted(figure.get("data", {}).get("tables", {}).items()):
            data = text.encode("utf-8")
            (folder / f"{name}.tsv").write_bytes(data)
            tables[name] = sha256(data).hexdigest()
            command.extend(["--data", f"{name}.tsv"])
        result = subprocess.run(command, cwd=folder, capture_output=True, encoding="utf-8")
        if result.returncode:
            # The CLI prints all visited sites between the totals and the error.
            detail = "\n".join(s for s in result.stderr.splitlines() if not SITE.fullmatch(s))
            raise ValueError(f"hxs exited with {result.returncode}: {detail}")
        digest = sha256((folder / "out.svg").read_bytes()).hexdigest()
        if digest != expected:
            raise ValueError(f"SVG digest {digest} differs from baseline {expected}")
        return {
            "code_sha256": sha256(code).hexdigest(), "tables": tables, "svg_sha256": digest,
            **work_report(result.stderr),
        }


def measure(docs, baseline, compiler):
    pages, total, problems = gallery.build(docs)
    if problems or not total:
        raise ValueError("\n".join(problems) or "No gallery examples found")
    candidates = by_id(f for page in pages for f in page["figs"] if "import" in f["stmts"])
    rows = []
    for identifier, figure in sorted(candidates.items()):
        file = figure["section"].split("#")[0]
        key = file, figure["label"]
        try:
            if key not in baseline:
                raise ValueError("Missing illustration baseline")
            result = compile_figure(figure, compiler, baseline[key][2])
        except (OSError, ValueError) as error:
            raise ValueError(f"{identifier} {file} ({figure['label']}): {error}") from error
        rows.append({"id": identifier, "file": file, "label": figure["label"],
                     "table": figure.get("table"), **result})
    return rows


def summary(rows):
    def stats(prefixes):
        costs = {row["id"]: row["charged"] for row in rows if row["file"].startswith(prefixes)}
        if not costs:
            return {"count": 0}
        maximum = max(costs.values())
        return {"count": len(costs), "median": median(costs.values()), "maximum": maximum,
                "maximum_ids": sorted(key for key, cost in costs.items() if cost == maximum)}

    return {"charts_topics": stats(("charts/", "topics/")), "spec": stats("spec/")}


def by_id(rows):
    indexed = {}
    for row in rows:
        key = row["id"]
        if key in indexed:
            raise ValueError(f"Duplicate gallery id: {key}")
        indexed[key] = row
    if not indexed:
        raise ValueError("No gallery examples with imports")
    return indexed


def compare(before, after):
    if before["work_limit"] != after["work_limit"]:
        raise ValueError("Cannot compare different work limits")
    old, new = by_id(before["figures"]), by_id(after["figures"])
    # Added and removed examples contribute to the separate sample statistics too.
    required = {"file", "label", "table", "code_sha256", "tables", "svg_sha256", *WORK}
    for sample in (old, new):
        for key, row in sample.items():
            missing = required.difference(row)
            if missing:
                raise ValueError(f"{key}: missing {', '.join(sorted(missing))}")
    common = sorted(old.keys() & new.keys())

    def changed(*fields):
        return [key for key in common if any(old[key][f] != new[key][f] for f in fields)]

    code = changed("code_sha256")
    tables = changed("tables")
    same = set(common).difference(code, tables)
    return {
        "before": summary(before["figures"]), "after": summary(after["figures"]),
        "added": sorted(new.keys() - old.keys()), "removed": sorted(old.keys() - new.keys()),
        "moved": changed("file", "label", "table"),
        "code_changed": code, "tables_changed": tables, "svg_changed": changed("svg_sha256"),
        "work_changed": [key for key in changed(*WORK) if key in same],
        "same_inputs": {"count": len(same),
                        "before": sum(old[key]["charged"] for key in same),
                        "after": sum(new[key]["charged"] for key in same)},
    }


def snapshot():
    def output(*command):
        return subprocess.check_output(command, cwd=ROOT, encoding="utf-8").strip()

    exe = ROOT / "target/release" / ("hxs.exe" if os.name == "nt" else "hxs")
    version = output("cargo", "tree", "--locked", "-p", "helixexpr", "--depth", "0", "--prefix", "none")
    report = {
        "commit": output("git", "rev-parse", "HEAD"),
        "dirty": bool(output("git", "status", "--porcelain")),
        "helixexpr": version.split()[1].removeprefix("v"),
        "build": "cargo build --locked --release --bin hxs",
        "work_limit": LIMIT,
    }
    rows = measure(ROOT / "docs", goldens(), [exe])
    return {**report, "summary": summary(rows), "figures": rows}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--compare", type=Path, nargs=2, metavar=("BEFORE", "AFTER"),
                        help="compare saved reports without running hxs")
    args = parser.parse_args()
    try:
        if args.compare:
            result = compare(*(json.loads(path.read_text(encoding="utf-8")) for path in args.compare))
        else:
            result = snapshot()
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError) as error:
        raise SystemExit(f"Gallery profiling failed: {error}") from error
    json.dump(result, sys.stdout, ensure_ascii=False, indent=2)
    print()


if __name__ == "__main__":
    main()

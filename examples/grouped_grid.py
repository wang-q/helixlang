"""Render the three-part numeric grid from a single long TSV on stdin."""

import argparse
import math
import re
import subprocess
import sys
import tempfile
from contextlib import ExitStack
from pathlib import Path


# The documented chart uses each numeric table exactly once.
MAX_ROWS = 1_000_000
NUMBER = re.compile(r"([+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+))(?:[eE][+-]?[0-9]+)?")


def check_coordinate(text, line, column):
    match = NUMBER.fullmatch(text)
    if match:
        value = float(text)
        if math.isfinite(value) and (value or not re.search("[1-9]", match[1])):
            return
    raise ValueError(f"line {line}: invalid {column} coordinate {text!r}")


def split_grid(source, directory):
    names = ("left", "middle", "right")
    if source.readline().rstrip("\r\n").removeprefix("\ufeff") != "part\tx\ty":
        raise ValueError("line 1: expected columns part, x, y")
    paths = [directory / f"{name}.tsv" for name in names]
    seen = set()
    with ExitStack() as stack:
        outputs = {}
        for name, path in zip(names, paths):
            output = stack.enter_context(path.open("x", encoding="utf-8", newline="\n"))
            output.write("x\ty\n")
            outputs[name] = output
        for line, row in enumerate(source, 2):
            if line - 1 > MAX_ROWS:
                raise ValueError(
                    f"line {line}: numeric scatter tables exceed {MAX_ROWS} rows"
                )
            fields = row.rstrip("\r\n").split("\t")
            if len(fields) != 3 or not all(fields):
                raise ValueError(f"line {line}: expected three nonempty fields")
            part, x, y = fields
            if part not in outputs:
                raise ValueError(f"line {line}: unknown part {part!r}")
            check_coordinate(x, line, "x")
            check_coordinate(y, line, "y")
            outputs[part].write(f"{x}\t{y}\n")
            seen.add(part)
    missing = [name for name in names if name not in seen]
    if missing:
        raise ValueError(f"missing parts: {', '.join(missing)}")
    return paths


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("entry")
    parser.add_argument("output")
    args = parser.parse_args()
    sys.stdin.reconfigure(encoding="utf-8", errors="strict")
    with tempfile.TemporaryDirectory() as directory:
        try:
            paths = split_grid(sys.stdin, Path(directory))
        except ValueError as error:
            parser.error(str(error))
        command = ["hxs", args.entry, "-o", args.output]
        for path in paths:
            command.extend(["--columns", path])
        return subprocess.run(command).returncode


if __name__ == "__main__":
    sys.exit(main())

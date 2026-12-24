#!/usr/bin/env python3
"""Build this skill's templates and reference tables from the HelixLang repo.

Maintainer tool: the skill itself never needs the repo at run time. This is
what makes it self-contained — everything the skill reads is copied in here:

- `templates/NN-*.hxs` + `.svg`: one short block per statement out of
  `docs/topics/*.md`, with the golden SVG `tests/topics.rs` locks byte for
  byte (`tools/selftest.mjs` compares against it);
- `templates/full-*.hxs`: the whole `docs/tutorials/*.hxs` figures;
- `templates/ex-*.hxs`: the local example figures (`--examples`), by category;
- `references/keys.md`, `references/palette.md`: generated from
  `docs/HELIXLANG.md` §2.3 and `src/palette.rs`, so they cannot invent a key;
- `references/spec/HELIXLANG.md`: the spec verbatim, so every "§x.y:line"
  citation in the references resolves inside the skill.

    $ python maintain/extract.py                 # rebuild everything
    $ python maintain/extract.py --check         # verify only, exit 1 on drift
    $ python maintain/extract.py --src /path/to/helixlang-main --examples /path/to/examples

`--src` defaults to `$HELIXLANG_SRC`, then the repo the skill sits in
(`<repo>/skills/helixlang`), then `../../helixlang-main`. `--examples`
defaults to `$HELIXLANG_EXAMPLES`, then `<repo>/examples`, then
`../../examples`; with none of them (a directory without `.hxs` counts as
none), the `ex-*` templates already in the skill are kept unchanged.
Only the standard library; no Rust toolchain needed (nothing is compiled).
"""

import argparse
import json
import os
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SKILL = HERE.parent
SPEC = "references/spec/HELIXLANG.md"
SPEC_REDIRECTS = {
    "topics/projection.md#在坐标平面上画路径": "https://github.com/wang-q/helixlang/blob/main/docs/topics/projection.md#在坐标平面上画路径",
    "topics/data.md": "../syntax.md#6-表达式与数组",
    "topics/tree.md": "../syntax.md#6-表达式与数组",
    "topics/nodes.md#用管道复用文字图元": "../../templates/35-draw.hxs",
    "design/27-array-coordinates.md": "../syntax.md#2-坐标",
    "design/27-array-coordinates.md#何时能求出两个数": "../syntax.md#2-坐标",
    "design/24-hxs-migration.md": "../syntax.md#6-表达式与数组",
    "design/25-programs.md": "../syntax.md#6-表达式与数组",
    "design/25-programs.md#输入与宿主": "../syntax.md#6-表达式与数组",
    "design/16-png.md": "https://github.com/wang-q/helixlang/blob/main/docs/design/16-png.md",
    "design/21-terminal.md": "https://github.com/wang-q/helixlang/blob/main/docs/design/21-terminal.md",
    "tutorials/01-a-unit-circle.md": "../syntax.md",
    "tutorials/README.md": "../syntax.md",
}

FENCE = re.compile(r"```hxs\r?\n(.*?)```", re.S)
FIG = re.compile(r"<!-- fig ([\w.-]+) -->\r?\n(.*?)<!-- /fig -->", re.S)
HEADING = re.compile(r"^###\s+(.+?)\s*$")

# What to cover, in teaching order: (label, statement or None, token that must appear).
# A `None` statement means "any block that carries this token" — `arrow=` is a key,
# not a statement, and `(circle, split )` is one of the circle's three shapes.
TARGETS = [
    ("point", "point", None),
    ("line", "line", None),
    ("circle", "circle", None),
    ("grid", "grid", None),
    ("rect", "rect", "corner="),
    ("wedge", "wedge", None),
    ("arc", "arc", None),
    # Both templates compare a point array with its control polygon or interpolant.
    ("curve", "curve", "curve @"),
    ("spline", "spline", "spline @"),
    ("bend", "bend", None),
    ("brace", "brace", None),
    ("parabola", "parabola", None),
    ("text", "text", None),
    ("row", "row", None),
    ("split", "circle", "split "),
    ("group", "group", None),
    ("style", "style", None),
    ("arrow", None, "arrow="),
    ("edges", "edges", None),
    ("paths", "paths", None),
    ("clip", "clip", None),
    ("layer", "layer", None),
    ("meet", "meet", None),
    ("tree", "tree", None),
    ("ellipse", "ellipse", None),
    ("as", None, " as @"),
    ("bbox", "bbox", None),
    ("trim", "trim", None),
    ("each", "each", None),
    ("math", "math", None),
    ("svg", "svg", None),
    ("boolean", "boolean", None),
    ("project", "project", None),
    ("pic", "pic", "usepic"),
    ("chart", "chart", None),
    ("pipe", "text", "| lerp("),
    ("draw", "draw", "bg()"),
]

MIN_LINES, MAX_LINES, RELAXED = 3, 24, 45

# Statements with no short standalone example anywhere in the repo. Rather than
# cut a fragment out of a bigger figure (a fragment that may not compile on its
# own), point at the whole file that does use it, plus the spec section that
# defines it. A pointer cannot be wrong; a fabricated snippet can.
SEE_ALSO = {
    "wedge": ("templates/full-01-a-unit-circle.hxs", "2.2", "| `wedge` |"),
    "math": ("templates/full-01-a-unit-circle.hxs", "2.5", "两种公式形式"),
    "layer": ("templates/full-01-a-unit-circle.hxs", "2.11", "### 2.11"),
    "each": ("templates/ex-stress-02-chart.hxs", "2.10.2", "### 2.10.2"),
    "as": ("templates/full-01-a-unit-circle.hxs", "2.9", "### 2.9"),
    "row": (None, "2.5", "一行里排几段"),
    "tree": ("templates/ex-phylogeny.hxs", "2.6", "### 2.6"),
    "trim": (None, "2.2", "| `trim` |"),
}


def strip_code(code):
    """Body lines only: no trailing blank, no comment-only tail."""
    return code.rstrip("\n").split("\n")


def statements_of(code):
    # A wrapped SVG path can start a line with a command letter.
    code = re.sub(r'(\bsvg\s+)"[^"]*"', r'\1""', code)
    out = []
    for raw in code.splitlines():
        line = raw.split("//")[0].strip()
        if not line:
            continue
        if not line.startswith("each ") and re.search(r"\bas\s+(?:@|\[)", line):
            if "as" not in out:
                out.append("as")
            continue
        m = re.match(r"[A-Za-z_]+", line)
        # A multiline pipeline can start with a host call such as on_path(...).
        if m and line[m.end():].startswith("("):
            continue
        if m and m.group(0) not in out:
            out.append(m.group(0))
    return out


def has_statement(code, name):
    return re.search(r"^\s*%s\b" % re.escape(name), code, re.M) is not None


def collect(src):
    """Every `hxs` block, with its source file, 1-based line and lock status.

    `tests/topics.rs` checks the SVG for each `docs/topics` block.
    `tests/parse.rs` compiles the `docs/HELIXLANG.md` blocks without
    comparing their output, so they are marked `spec`.
    """
    blocks, problems = [], []
    for md in sorted((src / "docs/topics").glob("*.md")):
        if md.name == "README.md":
            continue
        text = md.read_text(encoding="utf-8")
        codes = [(m.start(), m.group(1)) for m in FENCE.finditer(text)]
        figs = list(FIG.finditer(text))
        if len(codes) != len(figs):
            problems.append(
                "%s: %d hxs blocks != %d figures" % (md.name, len(codes), len(figs))
            )
            continue
        for (pos, code), fig in zip(codes, figs):
            line = text.count("\n", 0, pos) + 2  # first body line
            blocks.append(
                {
                    "source": "docs/topics/%s" % md.name,
                    "line": line,
                    "fig": fig.group(1),
                    "lock": "golden",
                    "code": code.rstrip("\n"),
                    "svg": fig.group(2).strip() + "\n",
                }
            )

    spec_md = src / "docs/HELIXLANG.md"
    spec_text = spec_md.read_text(encoding="utf-8")
    for m in FENCE.finditer(spec_text):
        line = spec_text.count("\n", 0, m.start()) + 2
        blocks.append(
            {
                "source": "docs/HELIXLANG.md",
                "line": line,
                "fig": "—",
                "lock": "spec",
                "code": m.group(1).rstrip("\n"),
            }
        )
    return blocks, problems


def heads_section(spec_text, title):
    """The lines of one `### …` section, with absolute line numbers."""
    lines = spec_text.split("\n")
    start = None
    for i, line in enumerate(lines):
        if line.startswith("### ") and title in line:
            start = i
            break
    if start is None:
        raise SystemExit("spec: no section heading containing %r" % title)
    end = len(lines)
    for j in range(start + 1, len(lines)):
        if lines[j].startswith("### ") or lines[j].startswith("## "):
            end = j
            break
    return [(start + 1 + k, lines[start + k]) for k in range(end - start)]


def count_key_names(style_src):
    """`pub const KEY_NAMES: [&str; N]` — N, straight from the compiler."""
    m = re.search(r"pub const KEY_NAMES: \[&str; (\d+)\]", style_src)
    return int(m.group(1)) if m else 0


def keys_md(spec_text, nkeys):
    rows, sec = [], heads_section(spec_text, "键")
    head_line = sec[0][0]
    started = False
    for no, line in sec:
        # Only the section's first table: the arrow-style options are a different
        # table further down (§2.3「箭头样式」, line 810) and would read as keys.
        if started and not line.startswith("|"):
            break
        if not line.startswith("| `"):
            continue
        started = True
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) < 2 or not re.findall(r"`([^`]+)`", cells[0]):
            continue
        rows.append("| %s | %s | %s | %d |" % (
            cells[0],
            cells[1] if len(cells) > 1 else "",
            cells[2] if len(cells) > 2 else "",
            no,
        ))
    out = [
        "# 键表：§2.3 的 %d 行（源码 `KEY_NAMES` 是 %d 个名字），逐字摘自行 %d 起的原文" % (
            len(rows), nkeys, head_line),
        "",
        "生成物，勿手改：`python maintain/extract.py` 重跑。最后一列是该行在规范里的行号，",
        "拿不准就去 `%s` 读那一行，那里有边界与反例。" % SPEC,
        "一个键只在某些语句上有落点：写在别的语句上报「has no stroke」「has no face」或「has nowhere to apply」。",
        "",
        "| 键 | 取值 | 默认 | 规范行 |",
        "| --- | --- | --- | --- |",
    ] + rows + [
        "",
        "尖的写法是另一张表（`open`、`reversed`、`slant=`、`flex=` 那些），见 §2.3「箭头样式」，",
        "行 810 起——那是 `arrow=\"…\"` 引号里的选项，不是语句的键。",
        "",
    ]
    return "\n".join(out) + "\n", len(rows)


def palette_md(palette_src):
    rows = []
    for m in re.finditer(
        r'"([a-z_]+)" => (Rgba::rgb\(([\d., ]+)\)|Rgba::with_alpha\(([\d., ]+)\)|text\(\)|return None)',
        palette_src,
    ):
        name, kind, rgb, rgba = m.group(1), m.group(2), m.group(3), m.group(4)
        if kind == "return None":
            rows.append("| `%s` | — | — | 不上色（等价于 `fill=none`） |" % name)
            continue
        if kind == "text()":
            vals = [0.95, 0.97, 1.0]
            alpha = 1.0
        else:
            nums = [float(x) for x in (rgb or rgba).split(",")]
            vals, alpha = nums[:3], (nums[3] if len(nums) > 3 else 1.0)
        hexa = "#" + "".join("%02x" % round(v * 255) for v in vals)
        if alpha < 1.0:
            hexa += "%02x" % round(alpha * 255)
        rows.append(
            "| `%s` | `%s` | %.2f | sRGB |" % (name, hexa, alpha)
        )
    out = [
        "# 调色板：%d 个名字，取自 `src/palette.rs` 的 `palette::get`" % len(rows),
        "",
        "生成物，勿手改。这些是 HelixLang 自己的默认值：只写 `hxs` 也能画出同样的图，",
        "所以除非用户给了别的调色板，一律用这些名字，别写 `#rrggbb`。",
        "",
        "| 名字 | hex | alpha | 说明 |",
        "| --- | --- | --- | --- |",
    ] + rows
    out += [
        "",
        "## 三条用法",
        "",
        "1. 用 `alpha(\"match\",0.16)`、`alpha(\"miss\",0.09)` 指定颜色的不透明度。",
        "   `text` / `math` / `row` 没有 `opacity=` 这个键，写了报「Text and math labels do not accept `opacity=`」。",
        "2. `bg=bg` 合法：左边是键，右边是颜色名。",
        "3. `#rrggbb` 与 `#rrggbbaa` 也收（`%s` §2.1 提醒：注释是 `//`，不是 `#`）。" % SPEC,
        "",
    ]
    return "\n".join(out), len(rows)


def build_templates(src, blocks, spec_text):
    """Pick one short block per target: golden-locked first, then shortest.

    Returns the picks and the `see-also` rows for statements that only exist
    inside a larger figure.
    """
    picked, seealso, used = [], [], set()

    def rank(b, i, stmt, token):
        # Nested series have drawing-like names, such as `line=`.
        if stmt != "chart" and has_statement(b["code"], "chart"):
            return None
        if i in used:
            return None
        if stmt and not has_statement(b["code"], stmt):
            return None
        if token and token not in b["code"]:
            return None
        n = len(strip_code(b["code"]))
        if n > RELAXED:
            return None
        # A short topic still has a checked SVG. Keep it ahead of a manual
        # fragment even when only the latter fits the preferred length.
        outside = not (MIN_LINES <= n <= MAX_LINES)
        return (b["lock"] != "golden", outside, n, i)

    for label, stmt, token in TARGETS:
        candidates = [r for r in (rank(b, i, stmt, token) for i, b in enumerate(blocks)) if r]
        if not candidates:
            see_also = SEE_ALSO.get(label)
            if see_also:
                body, section, needle = see_also
                location = next(
                    (
                        (line_no, line.strip())
                        for line_no, line in heads_section(spec_text, section)
                        if needle in line
                    ),
                    None,
                )
                if location is None:
                    raise SystemExit(
                        "SEE_ALSO[%r] 找不到 §%s 中的锚文本 %r"
                        % (label, section, needle)
                    )
                line_no, line = location
                if line.lstrip().startswith("|"):
                    quote = line.strip().strip("|").split("|", 1)[0].strip().strip("`")
                elif line.lstrip().startswith("#"):
                    quote = line.lstrip("# ").strip()
                else:
                    quote = line.strip()
                where = "%s §%s，行 %d「%s」" % (SPEC, section, line_no, quote)
                print("  · %s 没有单独的小例子，指向 %s" % (label, body or where))
                seealso.append(
                    {
                        "covers": label,
                        "kind": "see-also",
                        "file": body,
                        "spec": where,
                    }
                )
            else:
                raise SystemExit(
                    "TARGETS[%r] 没有可用示例，也没有 SEE_ALSO 指引" % label
                )
            continue
        best = min(candidates)
        used.add(best[-1])
        picked.append((label, blocks[best[-1]]))
    # Pick the mixed example before math, but preserve the published template numbers.
    order = {"row": 1, "svg": 2, "boolean": 3, "project": 4, "pic": 5,
             "chart": 6, "layer": 7, "tree": 8, "pipe": 9, "draw": 10}
    picked.sort(key=lambda pick: order.get(pick[0], 0))
    return picked, seealso


def write(path, body, check, drift):
    if check:
        old = path.read_text(encoding="utf-8") if path.exists() else None
        if old != body:
            drift.append(path.relative_to(SKILL).as_posix())
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(body, encoding="utf-8", newline="\n")


def repo_version(src):
    m = re.search(r'^version\s*=\s*"([^"]+)"', (src / "Cargo.toml").read_text(encoding="utf-8"), re.M)
    return m.group(1) if m else "?"


def summary_of(text):
    """The first comment line of an example, which names what it draws."""
    for line in text.splitlines():
        line = line.strip()
        if line.startswith("//") and line.strip("/ "):
            return line.lstrip("/ ").strip()
    return ""


def collect_examples(root):
    """`examples/*.hxs` → `ex-<stem>`, `examples/<dir>/*.hxs` → `ex-<dir>-<stem>`."""
    out = []
    for path in sorted(root.rglob("*.hxs")):
        rel = path.relative_to(root)
        stem = "-".join(rel.with_suffix("").parts)
        out.append((path, "ex-%s.hxs" % stem, "examples/" + rel.as_posix()))
    return out


def find_repo(explicit):
    """`--src`, `$HELIXLANG_SRC`, the repo this skill sits in (`<repo>/skills/helixlang`),
    then a `helixlang-main` beside the skill's parent. An explicit path that is
    wrong is an error, not a cue to go looking elsewhere."""
    given = explicit or os.environ.get("HELIXLANG_SRC")
    if given:
        if not (Path(given) / "docs/HELIXLANG.md").exists():
            raise SystemExit("%s 不是 helixlang 仓库（没有 docs/HELIXLANG.md）" % given)
        return Path(given)
    near = SKILL.parent.parent
    for cand in (near, near / "helixlang-main"):
        if (cand / "docs/HELIXLANG.md").exists():
            return cand
    raise SystemExit("找不到 helixlang 仓库（找过 %s 与 %s）；用 --src 或 $HELIXLANG_SRC 指路"
                     % (near, near / "helixlang-main"))


def find_examples(explicit, repo):
    """The local example figures. They are not part of the upstream repo, so
    when there is no such directory, or it contains no `.hxs`, the `ex-*`
    templates already in the skill are kept as they are (returns None)."""
    given = explicit or os.environ.get("HELIXLANG_EXAMPLES")
    if given:
        if not Path(given).is_dir():
            raise SystemExit("示例目录 %s 不存在" % given)
        return Path(given)
    for cand in (repo / "examples", SKILL.parent.parent / "examples"):
        if cand.is_dir() and any(cand.rglob("*.hxs")):
            return cand
    return None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--src")
    ap.add_argument("--examples")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    src = find_repo(args.src)
    examples = find_examples(args.examples, src)
    print("仓库：%s" % src)

    blocks, problems = collect(src)
    if problems:
        for p in problems:
            print("  x", p)
        raise SystemExit("代码块与图对不上，拒绝生成（宁可失败，不要错配）")
    golden = sum(1 for b in blocks if b["lock"] == "golden")
    print("docs/topics: %d 组「代码 + 图」；规范里另有 %d 段例子"
          % (golden, len(blocks) - golden))

    spec = (src / "docs/HELIXLANG.md").read_text(encoding="utf-8")
    nkeys = count_key_names((src / "src/compile/style/names.rs").read_text(encoding="utf-8"))
    keys_text, nrows = keys_md(spec, nkeys)
    palette_text, ncols = palette_md((src / "src/palette.rs").read_text(encoding="utf-8"))
    print("键表 %d 行（KEY_NAMES %d 个），调色板 %d 个名字" % (nrows, nkeys, ncols))

    # A chart can generate both series from local bindings. Its topic may
    # also contain other examples that read a companion table.
    def standalone_example(block):
        path = (src / block["source"]).with_suffix(".tsv")
        code = block["code"]
        if has_statement(code, "chart"):
            return not re.search(r"\bdata\s*=", code) and "@" + path.stem not in code
        return not path.is_file()

    standalone = [b for b in blocks if standalone_example(b)]
    picked, seealso = build_templates(src, standalone, spec)
    index, drift = [], []

    for i, (label, b) in enumerate(picked, 1):
        name = "%02d-%s.hxs" % (i, label)
        if b["lock"] == "golden":
            head = (
                "// 出处：%s:%d（图 %s）\n"
                "// golden 锁定：上游 tests/topics.rs 逐字节核对；同名 .svg 就是那张金样，逐字复制，未改一字。\n"
            ) % (b["source"], b["line"], b["fig"])
            # The header is two comment lines, which the compiler skips; the
            # golden still matches (`tools/selftest.mjs` proves it).
            write(SKILL / "templates" / name.replace(".hxs", ".svg"), b["svg"], args.check, drift)
        else:
            head = (
                "// 出处：%s:%d（规范里的例子）\n"
                "// 没有金样锁定：tools/selftest.mjs 只确认它编得过，不核对出图。\n"
            ) % (b["source"], b["line"])
        body = head + b["code"] + "\n"
        write(SKILL / "templates" / name, body, args.check, drift)
        index.append(
            {
                "file": "templates/" + name,
                "covers": label,
                "source": b["source"],
                "line": b["line"],
                "lock": b["lock"],
                "statements": statements_of(b["code"]),
            }
        )

    tut = sorted((src / "docs/tutorials").glob("*.hxs"))
    for path in tut:
        body = (
            "// 出处：docs/tutorials/%s（整份文件，逐字复制）\n"
            "%s" % (path.name, path.read_text(encoding="utf-8"))
        )
        if not body.endswith("\n"):
            body += "\n"
        write(SKILL / "templates" / ("full-" + path.name), body, args.check, drift)
        index.append(
            {
                "file": "templates/full-" + path.name,
                "covers": "整份版面",
                "source": "docs/tutorials/" + path.name,
                "line": 1,
                "lock": "tutorial",
                "fig": path.stem,
                "statements": statements_of(path.read_text(encoding="utf-8")),
            }
        )

    old_index_path = SKILL / "templates/index.json"
    old_index = (
        json.loads(old_index_path.read_text(encoding="utf-8"))["templates"]
        if old_index_path.exists()
        else []
    )
    exs = collect_examples(examples) if examples else []
    if examples is None:
        kept = [r for r in old_index if r.get("lock") == "example" and (SKILL / r["file"]).exists()]
        for row in kept:
            code = (SKILL / row["file"]).read_text(encoding="utf-8")
            row["statements"] = statements_of(code)
        index.extend(kept)
        print("没有示例目录：保留 skill 里现有的 ex-* %d 份" % len(kept))
    for path, name, origin in exs:
        text = path.read_text(encoding="utf-8")
        body = (
            "// 出处：%s（本地示例：编译通过，没有金样锁定；结构可抄，数值与版面要自己核）\n%s"
            % (origin, text)
        )
        if not body.endswith("\n"):
            body += "\n"
        write(SKILL / "templates" / name, body, args.check, drift)
        index.append(
            {
                "file": "templates/" + name,
                "covers": summary_of(text),
                "source": origin,
                "line": 1,
                "lock": "example",
                "statements": statements_of(text),
            }
        )
    if examples:
        print("示例 %d 份（%s）" % (len(exs), examples))

    write(SKILL / "references/keys.md", keys_text, args.check, drift)
    write(SKILL / "references/palette.md", palette_text, args.check, drift)
    bundled_spec = spec
    for source, target in SPEC_REDIRECTS.items():
        bundled_spec = bundled_spec.replace(
            "(" + source + ")", "(" + target + ")"
        )
    write(SKILL / SPEC, bundled_spec, args.check, drift)
    # Keep the worked example and its measurements together for offline use.
    for name in ("chart.md", "chart.tsv"):
        path = Path("topics") / name
        write((SKILL / SPEC).parent / path,
              (src / "docs" / path).read_text(encoding="utf-8"), args.check, drift)

    index.extend(seealso)
    for row in seealso:
        if row["file"] and not (SKILL / row["file"]).is_file():
            raise SystemExit(
                "SEE_ALSO[%r] 指向不存在的文件：%s"
                % (row["covers"], row["file"])
            )

    index_text = json.dumps(
        {
            "generated_by": "maintain/extract.py",
            "source_repo": "wang-q/helixlang v%s" % repo_version(src),
            "lock": {
                "golden": "上游 tests/topics.rs 逐字节锁定；同名 .svg 是金样",
                "spec": "规范里的例子；编得过，出图没有锁定",
                "example": "本地示例图；编得过，出图没有锁定",
                "tutorial": "docs/tutorials 的整份版面；编得过，出图没有逐字节锁定",
            },
            "templates": index,
        },
        ensure_ascii=False,
        indent=1,
    ) + "\n"
    write(SKILL / "templates/index.json", index_text, args.check, drift)

    if args.check:
        if drift:
            print("漂移：%d 个文件" % len(drift))
            for d in drift:
                print("  -", d)
            return 1
        print("无漂移")
        return 0

    print("模板 %d 份（含教程 %d 份），see-also %d 条"
          % (len(index) - len(seealso), len(tut), len(seealso)))
    for row in index:
        if row.get("kind") == "see-also":
            print("  %-16s -> %s  (%s)" % (row["covers"], row["file"] or "规范", row["spec"]))
        else:
            print("  %-38s %-16s %s:%d" % (row["file"], row["covers"], row["source"], row["line"]))
    return 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Build this skill's templates and reference tables from the HelixLang repo.

Maintainer tool: the skill itself never needs the repo at run time. This is
what makes it self-contained — everything the skill reads is copied in here:

- `templates/NN-*.hxs` + `.svg`: selected short drawings from
  `docs/topics/*.md`, with the golden SVG `tests/topics.rs` locks byte for
  byte (`tools/selftest.mjs` compares against it);
- `templates/full-*.hxs`: the whole `docs/tutorials/*.hxs` figures;
- `templates/ex-*.hxs`: the local example figures (`--examples`), by category;
- `references/keys.md`, `references/palette.md`: generated from
  `docs/HELIXLANG.md` §2.3 and `src/palette.rs`, so they cannot invent a key;
- `references/spec/README.md` and the chapters from `docs/spec/`, plus the
  drawing functions in `FUNCTIONS.md` and their composition examples.
- `references/spec/HELIXLANG.md`: the spec with local links, so every "§x.y:line"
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
    "topics/data.md": "data.md#用覆盖度图核对点数组",
    "topics/nodes.md#用管道复用文字图元": "../../templates/35-draw.hxs",
    "tutorials/01-a-unit-circle.md": "../syntax.md",
    "tutorials/README.md": "../syntax.md",
}

FENCE = re.compile(r"```hxs\r?\n(.*?)```", re.S)
FIG = re.compile(r"<!-- fig ([\w.-]+) -->\r?\n(.*?)<!-- /fig -->", re.S)

# Keep published template numbers stable across line wrapping and new examples.
# Each entry names a topic and figure, or a unique snippet in the spec.
TARGETS = [
    ("point", "coordinates", "named"),
    ("line", "arrows", "tip-fill"),
    ("circle", "nodes", "circle-split"),
    ("grid", "paths", "grid-origin"),
    ("rect", "paths", "rounded"),
    ("arc", "arrows", "on-curve"),
    ("curve", "paths", "controls"),
    ("spline", "paths", "spline"),
    ("bend", "arrows", "tips-only"),
    ("brace", "paths", "brace"),
    ("parabola", "paths", "parabola-bend"),
    ("text", "nodes", "text-outside"),
    ("split", None, "split=math("),
    ("group", "paths", "isolated-curves"),
    ("style", None, "as @place;"),
    ("arrow", "paths", "arc"),
    ("edges", "paths", "edges"),
    ("paths", "paths", "one-face"),
    ("clip", "paths", "page-clip"),
    ("meet", "coordinates", "line-meet"),
    ("ellipse", "paths", "round"),
    ("as", "nodes", "label-jump"),
    ("bbox", "paths", "page"),
    ("each", "nodes", "pic-sloped"),
    ("math", "nodes", "absolute-value"),
    ("row", "nodes", "slope-row"),
    ("svg", "paths", "svg-path"),
    ("boolean", "paths", "boolean-crescent"),
    ("project", "projection", "cube"),
    ("pic", "nodes", "pic-sample"),
    ("chart", "chart", "sampled-sine"),
    ("layer", None, "layer 2;"),
    ("tree", None, 'style=@branch, depth='),
    ("pipe", "coordinates", "pipe-label"),
    ("draw", "nodes", "text-value"),
]

# These directives and constructors are illustrated in a larger example or
# in the reference table, without a separately numbered template.
SEE_ALSO = {
    "wedge": "templates/full-01-a-unit-circle.hxs",
    "page": "templates/23-bbox.hxs",
}


def spec_chapters(src):
    """Match the source chapters with local Markdown links in their index."""
    directory = src / "docs/spec"
    index = directory / "README.md"
    if not index.is_file():
        raise SystemExit(f"Missing specification index {index}")
    chapters = sorted(directory.glob("*.md"))
    names = {page.name for page in chapters}
    links = set(re.findall(
        r"\]\((?:\./)?([^/#()\s]+\.md)(?:#[^)]*)?\)", index.read_text(encoding="utf-8")
    ))
    missing = names - links - {index.name}
    broken = links - names
    if missing or broken:
        issues = [f"Unlisted chapter {name}" for name in sorted(missing)]
        issues += [f"Missing chapter {name}" for name in sorted(broken)]
        raise SystemExit("\n".join(f"{index}: {issue}" for issue in issues))
    return chapters


def bundle_chapter(markdown):
    """Place chapters next to HELIXLANG.md and link unbundled sources upstream."""
    def link(match):
        path = match[1]
        if path.partition("#")[0] in ("HELIXLANG.md", "FUNCTIONS.md", "topics/chart.md", "topics/chart.tsv"):
            return "](" + path + ")"
        repo_path = path[3:] if path.startswith("../") else "docs/" + path
        return "](https://github.com/wang-q/helixlang/blob/main/" + repo_path + ")"

    return re.sub(r"\]\(\.\./([^\s)]+)\)", link, markdown)


def collect(src, chapters):
    """Every `hxs` block, with its source file, 1-based line and lock status.

    `tests/topics.rs` checks the SVG for each `docs/topics` block.
    The language manual and its chapters have executable examples in
    `tests/parse.rs`. These do not all have golden SVGs.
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

    for page in [src / "docs/HELIXLANG.md", *chapters]:
        text = page.read_text(encoding="utf-8")
        for m in FENCE.finditer(text):
            blocks.append(
                {
                    "source": page.relative_to(src).as_posix(),
                    "line": text.count("\n", 0, m.start()) + 2,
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
    # Keep complete table rows. Piped calls contain escaped Markdown bars.
    rows = []
    for no, line in heads_section(spec_text, "2.3 键"):
        if line.startswith("| `"):
            rows.append(f"{line} {no} |")
        elif rows:
            break
    if not rows or not nkeys:
        raise SystemExit("Cannot find the drawing option table or KEY_NAMES.")
    out = [
        f"# 图形选项表（{len(rows)} 行，{nkeys} 个键）",
        "",
        f"表中各行摘自 `{SPEC}` 的 §2.3。最后一列给出规范行号。",
        '选项用命名参数设置，如 `draw circle([0,0],12, fill="warm", width=2);`。',
        '颜色、方位与模式等用文本，标志写成 `close=true`。只有适用的图元才接受该选项。',
        "",
        "| 键 | 取值 | 默认 | 规范行 |",
        "| --- | --- | --- | --- |",
    ] + rows + [
        "",
        '`arrow="-{Stealth[length=8, open]}"` 的引号内使用箭头样式语法，详见 §2.3。',
        "",
    ]
    return "\n".join(out), len(rows)


def palette_md(palette_src):
    rows = []
    for m in re.finditer(
        r'"([a-z_]+)" => (Rgba::rgb\(([\d., ]+)\)|Rgba::with_alpha\(([\d., ]+)\)|text\(\)|return None)',
        palette_src,
    ):
        name, kind, rgb, rgba = m.group(1), m.group(2), m.group(3), m.group(4)
        if kind == "return None":
            rows.append('| `%s` | — | — | 不上色，如 `fill="none"` |' % name)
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
        "# 调色板（%d 个名字）" % len(rows),
        "",
        '颜色名取自 `src/palette.rs`，传入选项时要加引号，如 `fill="neutral"`。',
        "",
        "| 名字 | hex | alpha | 说明 |",
        "| --- | --- | --- | --- |",
    ] + rows
    out += [
        "",
        "## 三条用法",
        "",
        "1. 用 `alpha(\"match\",0.16)`、`alpha(\"miss\",0.09)` 指定颜色的不透明度。",
        '   `text`、`math`、`row` 用 `color=alpha("accent",0.5)` 调整字色的不透明度。',
        '2. `bg=true` 等价于 `bg="bg"`。`bg="warm"` 给文字换一块暖色底。',
        '3. 十六进制色写成带引号的 `"#rrggbb"` 或 `"#rrggbbaa"`。',
        "",
    ]
    return "\n".join(out), len(rows)


def build_templates(blocks, spec_text):
    picked = []
    for label, topic, needle in TARGETS:
        if topic is None:
            matches = [b for b in blocks if b["lock"] == "spec" and needle in b["code"]]
        else:
            matches = [b for b in blocks if b["source"] == f"docs/topics/{topic}.md"
                       and b["fig"] == needle]
        if len(matches) != 1:
            raise SystemExit(f"Expected one template for {label}, found {len(matches)}.")
        picked.append((label, matches[0]))

    seealso = []
    for label, body in SEE_ALSO.items():
        lines = [n for n, line in heads_section(spec_text, "2.2 语句")
                 if line.startswith(f"| `{label}` |")]
        if len(lines) != 1:
            raise SystemExit(f"Missing or ambiguous reference row for {label}.")
        seealso.append({
            "covers": label,
            "kind": "see-also",
            "file": body,
            "spec": f"{SPEC} §2.2，行 {lines[0]}「{label}」",
        })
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

    chapters = spec_chapters(src)
    blocks, problems = collect(src, chapters)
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

    # The gallery and the offline index use the same constructor tags.
    sys.path.insert(0, str(src / "docs/gallery/tools"))
    from gallery import statements_of

    picked, seealso = build_templates(blocks, spec)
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
    # Both indexes sit next to the chapters in the offline bundle.
    functions = (src / "docs/FUNCTIONS.md").read_text(encoding="utf-8")
    destination = (SKILL / SPEC).parent
    manuals = {"HELIXLANG.md": spec, "FUNCTIONS.md": functions}
    if args.check:
        expected = manuals.keys() | {page.name for page in chapters}
        for page in sorted(destination.glob("*.md")):
            if page.name not in expected:
                drift.append(page.relative_to(SKILL).as_posix())
    for name, text in manuals.items():
        bundled = text.replace("](spec/", "](")
        for source, target in SPEC_REDIRECTS.items():
            bundled = bundled.replace("(" + source + ")", "(" + target + ")")
        write(destination / name, bundled, args.check, drift)
    for chapter in chapters:
        write(destination / chapter.name,
              bundle_chapter(chapter.read_text(encoding="utf-8")), args.check, drift)
    # Preserve the spec's relative links in the offline bundle.
    for path in ("topics/chart.md", "topics/chart.tsv"):
        write(destination / path,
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

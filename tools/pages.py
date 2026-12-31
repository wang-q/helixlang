"""Build and check the static handbook, gallery and browser compiler."""

import hashlib
import json
import os
import shutil
import struct
import subprocess
import tempfile
from zipfile import ZIP_DEFLATED, ZipFile

import gallery
import math_notices
import package_wasm
from figures import ILLUSTRATED, example_blocks, example_tables, goldens
from handbook import ROOT, chapters, tutorial_source, validate_links


PAGES = ROOT / "target/pages"


def indexes(docs, pages, golden=ROOT / "tests/golden/topics.tsv"):
    """Use the handbook's reading order and keep large illustrations out of search."""
    files = {}
    for topic, paths in [
        ("教程", chapters(docs / "tutorials")),
        ("图稿集", [docs / "examples/README.md"]),
        ("语言与函数", [docs / "HELIXLANG.md", docs / "FUNCTIONS.md"]),
        ("规范分册", chapters(docs / "spec")),
        ("图形与画法", chapters(docs / "charts")),
        ("数据分析案例", chapters(docs / "topics")),
        ("使用与集成", [docs / "HXS-STYLE.md", docs / "LESSONS.md", docs / "INTEGRATIONS.md",
                       docs / "maintenance/gallery.md", docs / "maintenance/figures.md"]),
        ("语言设计与架构", [docs / "GRAMMAR.md", docs / "DESIGN.md", docs / "ARCHITECTURE.md"]),
    ]:
        for path in paths:
            files[path] = topic
    validate_links(docs, files)

    baselines = goldens(golden)
    catalog = []
    figures = {}
    for page in pages:
        for fig in page["figs"]:
            key = (fig["section"].split("#")[0], fig["label"])
            if key not in baselines:
                raise ValueError(f"Missing illustration baseline: {key}")
            width, height, _ = baselines.pop(key)
            item = dict(id=fig["id"], topic=page["title"], name=fig["name"], label=fig["label"],
                        source=fig["code"], section=fig["section"], slug=page["slug"],
                        width=width, height=height)
            if "table" in fig:
                item["table"] = fig["table"]
            catalog.append(item)
            figures[key] = fig["id"]
    if baselines:
        raise ValueError(f"Unused illustration baselines: {list(baselines)}")

    reference = {}
    for path, topic in files.items():
        file = path.relative_to(docs).as_posix()
        text = path.read_text(encoding="utf-8")
        if path.parent.name in ILLUSTRATED and path.name != "README.md":
            # The reader inserts both the source and the SVG at this location.
            pieces, start = [], 0
            for block in example_blocks(text, require_figures=path.parent.name != "spec"):
                if not block[2]:
                    continue
                figure = figures.pop((file, block[2]))
                before = text[start:block.start()]
                if before.rstrip().split("\n")[-1].startswith("<!-- data "):
                    before = before.rstrip().rpartition("\n")[0] + "\n"
                pieces.extend((before, f"<!-- example {figure} -->"))
                start = block.end()
            text = "".join(pieces) + text[start:]
        chapter = dict(topic=topic, text=text)
        if path.parent.name == "tutorials" and path.name != "README.md":
            # The same-stem PNG precedes every section. Reserve its space on deep links.
            with tutorial_source(path).with_suffix(".png").open("rb") as preview:
                chapter["preview"] = struct.unpack_from(">II", preview.read(24), 16)
        reference[file] = chapter
    if figures:
        raise ValueError(f"Missing handbook figures: {list(figures)}")
    return catalog, reference


def export_drawings(dest, drawings):
    """Build downloads from the exact sources published with the site."""
    build = subprocess.check_output(
        ["cargo", "build", "--locked", "--bin", "hxs", "--message-format=json"], cwd=ROOT,
    )
    binary, = (msg["executable"] for msg in map(json.loads, build.splitlines())
               if msg.get("executable") and msg["target"]["name"] == "hxs")
    for item in drawings:
        folder = dest / "examples" / item["id"]
        base = folder / item["id"]
        source = base.with_suffix(".hxs")
        command = [binary, source]
        for table in example_tables(source):
            command.extend(["--data", table])
        with ZipFile(base.with_suffix(".zip"), "w", compression=ZIP_DEFLATED) as bundle:
            for path in sorted(folder.iterdir()):
                if path.is_file() and path.suffix != ".zip":
                    bundle.write(path, path.relative_to(folder.parent))
            bundle.write(ROOT / "LICENSE", item["id"] + "/LICENSE")
        for ext in (".svg", ".pdf"):
            subprocess.run([*command, "-o", base.with_suffix(ext)], cwd=ROOT, check=True)
        # Preserve published tutorial download URLs without duplicating tracked files.
        if "section" in item:
            for ext in (".hxs", ".png"):
                shutil.copyfile(base.with_suffix(ext), (dest / item["section"]).with_suffix(ext))


def build_site(dest):
    if dest.exists():
        shutil.rmtree(dest)
    for directory in ("docs", "site"):
        for source in package_wasm.tracked(directory):
            target = dest / source.relative_to(ROOT / directory)
            if target.exists():
                raise ValueError(f"Duplicate site file: {target}")
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, target)

    pages, total, problems = gallery.build(dest)
    if problems or not total:
        raise ValueError("\n".join(problems) or "No gallery examples found")
    catalog, reference = indexes(dest, pages)
    drawings = gallery.examples(dest, pages)
    export_drawings(dest, drawings)
    gallery.write_js(pages, total, drawings, dest / "gallery/data.js")
    home = dest / "index.html"
    home.write_bytes(home.read_bytes().replace(b"__FIGURE_COUNT__", str(total + len(drawings)).encode()))
    for filename, data in [("catalog.json", catalog), ("reference.json", reference)]:
        body = json.dumps(data, ensure_ascii=False, separators=(",", ":"))
        (dest / filename).write_bytes(body.encode("utf-8"))
    print(f"Indexed {len(reference)} chapters and {total} handbook figures. Standalone drawings: {len(drawings)}.")


def main():
    build_site(PAGES)
    subprocess.run(["node", "tools/test_manual.mjs", PAGES], cwd=ROOT, check=True)
    with tempfile.TemporaryDirectory() as tmp:
        wasm, skill = package_wasm.package(tmp)
        editor = PAGES / "gallery"
        shutil.copyfile(wasm, editor / wasm.name)
        shutil.copyfile(wasm.parent / math_notices.NAME, editor / math_notices.NAME)
        # Version the shared entry points with the bundled compiler.
        version = hashlib.sha256(wasm.read_bytes()).hexdigest()[:16]
        for path in (PAGES / "index.html", editor / "illustrations.js"):
            path.write_bytes(path.read_bytes().replace(b"__WASM_VERSION__", version.encode()))
        env = os.environ.copy()
        env.pop("HXS_WASM", None)
        subprocess.run(["node", "tools/test_gallery.mjs", editor, skill], cwd=ROOT, env=env, check=True)


if __name__ == "__main__":
    main()

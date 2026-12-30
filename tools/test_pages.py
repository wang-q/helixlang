"""Check the handbook and gallery against the same Markdown sources."""

import shutil
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from gallery import build
from handbook import chapters, validate_links
from pages import indexes


class HandbookTests(unittest.TestCase):
    def test_new_topic_needs_a_chapter_link_data_and_baseline(self):
        with TemporaryDirectory() as tmp:
            docs = Path(tmp) / "docs"
            source = Path(__file__).resolve().parents[1] / "docs"
            shutil.copytree(source, docs, ignore=shutil.ignore_patterns("*.js", "__pycache__"))
            topics = docs / "topics"
            page = topics / "sample.md"
            page.write_text("# Samples\n\n## One row\n\n<!-- data other -->\n"
                            "```hxs\neach @other as @row { draw circle([@row:x,0],1); }\n```\n\n"
                            '<!-- fig first -->\n',
                            encoding="utf-8")
            self.assertRegex(str(build(topics)[2]), "Missing chapter.*sample.md")
            with (topics / "README.md").open("a", encoding="utf-8", newline="\n") as home:
                home.write("\n[Samples](sample.md#one-row)\n")
            self.assertRegex(str(build(topics)[2]), "sample.md.*other.tsv")
            page.with_suffix("").mkdir()
            (topics / "sample/other.tsv").write_text("x\n2\n", encoding="utf-8")
            pages, _, problems = build(topics)
            self.assertEqual(problems, [])
            self.assertEqual(pages[-1]["slug"], "sample")
            self.assertEqual(pages[-1]["figs"][0]["data"]["tables"], {"other": "x\n2\n"})
            golden = Path(tmp) / "topics.tsv"
            original = (source.parent / "tests/golden/topics.tsv").read_bytes()
            golden.write_bytes(original)
            with self.assertRaisesRegex(ValueError, "sample.md.*first"):
                indexes(docs, pages, golden)
            row = "topics/sample.md\tfirst\t2\t2\t" + "a" * 64 + "\n"
            golden.write_bytes(original + row.encode())
            catalog, reference = indexes(docs, pages, golden)
            self.assertEqual((catalog[-1]["width"], catalog[-1]["height"]), (2, 2))
            self.assertEqual(catalog[-1]["section"], "topics/sample.md#one-row")
            self.assertIn("<!-- example sample-01 -->", reference["topics/sample.md"]["text"])
            for invalid in (row + row, row + row.replace("first", "other"), row.replace("\t2\t", "\t0\t")):
                golden.write_bytes(original + invalid.encode())
                with self.subTest(invalid=invalid), self.assertRaisesRegex(ValueError, "sample.md"):
                    indexes(docs, pages, golden)

    def test_chapters_must_be_listed_and_links_must_resolve(self):
        with TemporaryDirectory() as tmp:
            docs = Path(tmp)
            home, page = docs / "README.md", docs / "example.md"
            home.write_text("# Guide\n`[Fake](example.md)`\n", encoding="utf-8")
            page.write_text("# Example\n## 1. A `key`\n", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "example.md"):
                chapters(docs)
            home.write_text("# Guide\n[Section](example.md#1-a-key)\n"
                            "````text\n```hxs\n[0,1](0)\n```\n````\n", encoding="utf-8")
            self.assertEqual(chapters(docs), [home, page])
            validate_links(docs, [home, page])
            for href in ("example.md#missing", "#missing", "other.md", "missing.tsv"):
                with self.subTest(href=href):
                    home.write_text(f"# Guide\n[Broken]({href})\n", encoding="utf-8")
                    with self.assertRaisesRegex(ValueError, "README.md"):
                        validate_links(docs, [home, page])
            home.write_text("# Guide\n## Same!\n## Same\n", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "Duplicate"):
                validate_links(docs, [home, page])

    def test_links_in_notes_outside_the_handbook(self):
        with TemporaryDirectory() as tmp:
            docs = Path(tmp).resolve()
            home = docs / "README.md"
            note = docs / "design/history.md"
            note.parent.mkdir()
            home.write_text("# Guide\n## Setup\n", encoding="utf-8")
            # Historical notes can repeat a heading under different chapters.
            text = "# History\n## Part one\n### Notes\n## Part two\n### Notes\n"
            note.write_text(text + "[Setup](../README.md#setup)\n", encoding="utf-8")
            validate_links(docs, [home])
            for href in ("../README.md#missing", "#missing", "other.md", "figure.png"):
                with self.subTest(href=href):
                    note.write_text(text + f"[Broken]({href})\n", encoding="utf-8")
                    with self.assertRaisesRegex(ValueError, "history.md"):
                        validate_links(docs, [home])

    def test_illustrated_sections_have_exactly_one_entry_per_figure(self):
        docs = Path(__file__).resolve().parents[1] / "docs"
        pages, total, errors = build(docs)
        self.assertEqual(errors, [])
        catalog, reference = indexes(docs, pages)
        self.assertEqual(len(catalog), total)
        self.assertEqual(len({item["id"] for item in catalog}), total)
        for folder in ("spec", "charts", "topics", "tutorials"):
            self.assertEqual([key for key in reference if key.startswith(folder + "/")],
                             [path.relative_to(docs).as_posix() for path in chapters(docs / folder)])
        self.assertIn("HELIXLANG.md", reference)
        self.assertIn("FUNCTIONS.md", reference)
        self.assertIn("ARCHITECTURE.md", reference)
        self.assertNotIn("design/README.md", reference)
        self.assertNotIn("maintenance/README.md", reference)
        self.assertIn("````text", reference["maintenance/figures.md"]["text"])
        self.assertNotIn("<!-- example ", reference["maintenance/figures.md"]["text"])
        for path in (docs / "tutorials").glob("*.png"):
            width, height = reference["tutorials/" + path.stem + ".md"]["preview"]
            self.assertGreater(width, 0)
            self.assertGreater(height, 0)
        for folder, category in [("charts", "图形与画法"), ("topics", "数据分析案例")]:
            chapter = reference[f"{folder}/README.md"]
            self.assertEqual(chapter["topic"], category)
            self.assertNotIn("<!-- example ", chapter["text"])
        by_id = {item["id"]: item for item in catalog}
        for page, tables in {
            "windows": ["windows", "gaps"],
            "groups": ["groups"] * 8 + ["boxes", "histogram", "histogram"],
            "composition": ["composition"] * 3,
            "intervals": ["intervals"] * 3 + ["synt"],
        }.items():
            figs = [f for f in catalog if f["slug"] == page]
            prefix = "topics/" if page == "composition" else f"topics/{page}/"
            self.assertGreaterEqual(len(figs), len(tables))
            for fig, name in zip(figs, tables):
                self.assertTrue(fig["section"].startswith(f"topics/{page}.md#"))
                self.assertEqual(fig["table"], prefix + name + ".tsv")
                self.assertIn("@" + name, fig["source"])
        for key in ("boxes-03", "histogram-03"):
            self.assertNotIn("table", by_id[key])
            self.assertTrue(by_id[key]["section"].startswith("charts/"))
        bar = next(item for item in catalog if item["id"] == "bar-04")
        self.assertEqual(bar["topic"], "柱状图与条形图")
        self.assertEqual(bar["name"], "比较同一个月的两项读数")
        self.assertEqual(bar["label"], "monthly-pairs")
        self.assertEqual(bar["section"], "charts/bar.md#比较同一个月的两项读数")
        self.assertIn("@rain", bar["source"])
        self.assertEqual(bar["table"], "charts/bar/rain.tsv")
        self.assertNotIn("table", next(item for item in catalog if item["id"] == "bar-01"))
        chapter = reference["charts/bar.md"]["text"]
        self.assertIn("<!-- example bar-04 -->", chapter)
        self.assertNotIn("<svg", chapter)
        self.assertNotIn("<!-- data rain -->", chapter)
        self.assertNotIn(bar["source"], chapter)
        for item in catalog:
            text = reference[item["section"].split("#")[0]]["text"]
            self.assertEqual(text.count(f'<!-- example {item["id"]} -->'), 1, item["id"])

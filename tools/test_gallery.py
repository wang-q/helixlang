import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from figures import example_blocks
from gallery import build, examples, statements_of


class GalleryPages(unittest.TestCase):
    def test_standalone_examples_do_not_require_a_tutorial(self):
        with TemporaryDirectory() as tmp:
            docs = Path(tmp)
            folder = docs / "examples/spiral"
            folder.mkdir(parents=True)
            source = folder / "spiral.hxs"
            source.write_text("draw circle([0,0],1);\n", encoding="utf-8")
            meta = source.with_suffix(".toml")
            text = 'title = "Spiral"\ndescription = "A curve"\ntags = ["math", "curve"]\n'
            meta.write_text(text, encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "spiral.png"):
                examples(docs, [])
            source.with_suffix(".png").write_bytes(b"preview")
            (folder / "points.tsv").write_bytes(b"x\ty\n1\t2\n")
            item, = examples(docs, [])
            self.assertEqual(item["id"], "spiral")
            self.assertEqual(item["code"], source.read_text(encoding="utf-8"))
            self.assertEqual(item["data"]["tables"], {"points": "x\ty\n1\t2\n"})
            self.assertNotIn("section", item)
            with self.assertRaisesRegex(ValueError, "spiral"):
                examples(docs, [{"figs": [{"id": "spiral"}]}])
            for bad in ('[]', '"curve"', '["math", "math"]', '["two words"]'):
                meta.write_text(text.replace('["math", "curve"]', bad), encoding="utf-8")
                with self.subTest(bad=bad), self.assertRaisesRegex(ValueError, "tags"):
                    examples(docs, [])

    def test_dna_uses_the_same_source_for_gallery_and_tutorial(self):
        docs = Path(__file__).resolve().parents[1] / "docs"
        item = next(x for x in examples(docs, []) if x["id"] == "dna-double-helix")
        self.assertIn("biology", item["tags"])
        self.assertIn("depth", item["tags"])
        self.assertEqual(item["section"], "tutorials/dna-double-helix.md")
        self.assertIn("as @bases", item["code"])
        self.assertFalse((docs / "tutorials/dna-double-helix.hxs").exists())

    def test_quoted_example_does_not_become_a_gallery_card(self):
        quoted = "````text\n```hxs\nx\n```\n<!-- fig fake -->\n````\n"
        real = "```hxs\n1 + 2\n```\n<!-- fig real -->\n"
        quoted += "```hxs-error\nnot a diagram\n```\n"
        block, = example_blocks(quoted + real, require_figures=True)
        self.assertEqual(block.start(), len(quoted))
        self.assertEqual(block[2], "real")

    def test_markers_are_standalone_and_local_to_one_example(self):
        code = '```hxs\ndraw text([0,0],"<svg/>");\n```\n'
        marker = "<!-- fig one -->\n"
        block, = example_blocks(code + marker + "Explanation.\n", require_figures=True)
        self.assertEqual(block.groups(), ('draw text([0,0],"<svg/>");\n', "one"))
        for bad in (marker, code + "<!-- fig -->\n", code + marker + "<!-- /fig -->\n",
                    code + marker + "<svg/>\n", code + "Text\n" + marker,
                    code + marker.strip() + "oops", "<!-- data a -->\n\n" + code + marker):
            with self.subTest(text=bad), self.assertRaises(ValueError):
                example_blocks(bad, require_figures=False)

    def test_gallery_links_keep_their_figures_across_manuals(self):
        pages, _, problems = build(Path(__file__).resolve().parents[1] / "docs")
        self.assertEqual(problems, [])
        self.assertTrue(all("svg" not in f for p in pages for f in p["figs"]))
        # Published editor links use page and position. New figures can follow these.
        published = {
            "coordinates": (
                "absolute one-step named to-shapes rotate four-shapes anchors angle-on-box "
                "polar polygon third-axis onpath cross offset shift aside centres "
                "spacing-corner spacing partway distance turned-length turn-step "
                "turn-after-arc turn-curve arc-from foot line-meet cubic-meet turned "
                "pipe-label path-normal"
            ),
            "paths": (
                "one-statement join one-face edges close controls curve-chain spline "
                "spline-ring rect rounded corners round arc grid-origin grid grid-one-way "
                "bend bend-loose loop parabola-bend parabola-place sine-steps sine-wave "
                "turn-directions turn-stair brace zigzag ink width widths caps joints miter "
                "phase expand dash dashes doubled core core-centers arrow shade-angle shading "
                "pattern winding fading fading-radial clip page-clip picture-window page "
                "ink-box marks clip-curved-regions repeated-decoration clock-divider "
                "spring-extension svg-path boolean-crescent isolated-curves viewport-symbols "
                "corner-bars circle-cubic nine-crossings"
            ),
            "nodes": (
                "one-box three-shapes polygon-borders border-turn trapezium circle-split "
                "box-paint grown-by-words floor floor-one-side exact-size inset outer-sep "
                "shadow fit-boxes fit-circle through two-lines text-height wrap-width "
                "wrap-cjk justify cuts faces font-size math-in-shape anchor-point anchor-nine "
                "border-coords baseline-chain mid-chain label-sides label-jump "
                "label-corner-ray pin-hairline mark-options snake-pin mark-frame text-outside "
                "four-sides backdrop on-path sloped along sloped-back sloped-block "
                "absolute-value slope-row matrix-frame pic-sample pic-sloped border-marks "
                "text-value"
            ),
            "arrows": ("ten-kinds two-paint two-ends sizes open-line tip-fill stacked turned "
                       "on-curve quick-cut line-end caps implies tips-only"),
            "data": "coverage",
            "chart": (
                "linear-chart log-error-band grouped-bars sampled-sine linked-legend "
                "route-and-towns filtered-means log-means log-interval single-bars "
                "year-bars missing-category capped-bars histogram-area step-positions "
                "area-edges bubble-scale tile-edges axis-overlay panel-keys chart-themes "
                "screen-chart"
            ),
            "panels": "diamond-price diamond-clarity anscombe barley-sites measured-panels",
            "scopes": "group-ports group-node-scale group-columns",
            "painting": "miter-bounds",
            "tree": "tree-division tidy-syntax tree-time",
            "projection": "cube split-depth plane-anchors",
            "windows": "gc-windows",
            "gaps": "gaps",
            "groups": ("grouped-panels paired-signals window-count window-totals "
                       "window-peaks window-shares window-area window-pairs"),
            "composition": "composition-panels base-trends base-rows",
            "intervals": "gene-spans gene-structure gene-lengths",
            "synt": "synteny-blocks",
            "boxes": ("boxes box grouped-box boxplot boxplot-outlier grouped-boxplot-outlier "
                      "boxplot-1d polar-box density violin violin-polar"),
            "histogram": ("histogram histogram-series histogram-widths histogram-binwidth "
                          "histogram-stacked binx binx-color poisson"),
        }
        # Figures can change chapters, but the original ID must still select the same example.
        figures = {f["id"]: f["label"] for page in pages for f in page["figs"]}
        self.assertEqual(len(figures), sum(len(page["figs"]) for page in pages))
        for slug, names in published.items():
            with self.subTest(slug=slug):
                for i, label in enumerate(names.split(), 1):
                    self.assertEqual(figures[f"{slug}-{i:02d}"], label)

    def test_chart_examples_need_figures_and_distinct_page_names(self):
        with TemporaryDirectory() as tmp:
            docs = Path(tmp)
            source = "# Samples\n\n## One point\n\n```hxs\ndraw point([0,0],dot=true);\n```\n"
            pair = source + "<!-- fig pt -->\n"
            for name in ("charts", "topics"):
                folder = docs / name
                folder.mkdir()
                (folder / "README.md").write_text("[One](one.md)\n", encoding="utf-8")
                (folder / "one.md").write_text(pair, encoding="utf-8")
            self.assertRegex(str(build(docs)[2]), "Duplicate.*slug")
            (docs / "charts/one.md").write_text(source, encoding="utf-8")
            self.assertRegex(str(build(docs)[2]), "figure markers")

    def test_one_table_per_figure_and_the_page_default(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp) / "topics"
            root.mkdir()
            (root / "README.md").write_text("# Topics\n[Example](example.md)\n", encoding="utf-8")
            tables = root / "example"
            tables.mkdir()
            (root / "example.tsv").write_text("x\n1\n", encoding="utf-8")
            (tables / "rain.tsv").write_text("x\n2\n", encoding="utf-8")
            (tables / "week.tsv").write_text("x\n3\n", encoding="utf-8")
            page = root / "example.md"
            pair = "```hxs\nx\n```\n<!-- fig {} -->\n"
            heading = "# Example\n\n## Read the values\n\n"
            page.write_text(heading + "<!-- data rain -->\n" + pair.format("a") +
                            "<!-- data week -->\n" + pair.format("b") + pair.format("c"),
                            encoding="utf-8")
            pages, total, problems = build(root)
            self.assertEqual(problems, [])
            self.assertEqual(total, 3)
            self.assertEqual([f["data"]["tables"] for f in pages[0]["figs"]],
                             [{"rain": "x\n2\n"}, {"week": "x\n3\n"}, {"example": "x\n1\n"}])
            (root / "other").mkdir()
            (root / "other" / "week.tsv").write_text("x\n4\n", encoding="utf-8")
            page.write_text(heading + "<!-- data other/week -->\n" + pair.format("a"), encoding="utf-8")
            pages, total, problems = build(root)
            self.assertEqual(problems, [])
            self.assertEqual(pages[0]["figs"][0]["data"]["tables"], {"week": "x\n4\n"})
            self.assertEqual(pages[0]["figs"][0]["table"], "topics/other/week.tsv")
            for name in ["missing", "", "../rain", "rain.tsv", "2rain", "/rain",
                         "line/", "line/2rain", "a/b/c", "a/../b"]:
                with self.subTest(name=name):
                    page.write_text(heading + f"<!-- data {name} -->\n" + pair.format("a"), encoding="utf-8")
                    self.assertEqual(len(build(root)[2]), 1)

    def test_only_paired_spec_examples_enter_the_gallery(self):
        with TemporaryDirectory() as tmp:
            topics, spec = Path(tmp) / "topics", Path(tmp) / "spec"
            topics.mkdir()
            spec.mkdir()
            (topics / "README.md").write_text("# Topics\n", encoding="utf-8")
            (spec / "README.md").write_text("# Spec\n[Example](example.md) [Other](other.md)\n",
                                            encoding="utf-8")
            heading = "# Example\n\n## One section\n\n"
            plain = "```hxs\ndraw circle([0,0],2);\n```\n"
            pair = ("```hxs\ndraw line([0,0],[1,1]);\n```\n\n"
                    "<!-- fig edge -->\n")
            (spec / "example.md").write_text(heading + plain + pair + plain, encoding="utf-8")
            (spec / "other.md").write_text(heading + plain, encoding="utf-8")
            pages, total, problems = build(topics)
            self.assertEqual(problems, [])
            self.assertEqual(total, 1)
            page, = pages
            self.assertEqual(page["figs"][0]["code"], "draw line([0,0],[1,1]);")

            (topics / "README.md").write_text("# Topics\n[Test](incomplete.md)\n", encoding="utf-8")
            (topics / "incomplete.md").write_text(heading + plain, encoding="utf-8")
            (spec / "example.md").write_text(heading + pair + "<!-- /fig -->", encoding="utf-8")
            self.assertEqual(len(build(topics)[2]), 2)

    def test_readme_order_section_and_figure_identity(self):
        with TemporaryDirectory() as tmp:
            topics = Path(tmp) / "topics"
            topics.mkdir()
            home = topics / "README.md"
            home.write_text("# Topics\n`[Code](a.md)`\n\n````text\n[Fake](b.md)\n````\n"
                            "[Z](z.md#一组-values) [A](a.md) [Z again](z.md)\n", encoding="utf-8")
            page = ("# Topic\n\n## 一组 `Values`\n\n```text\n## Wrong\n```\n\n"
                    "```hxs\ndraw circle([0,0],1);\n```\n<!-- fig dot -->\n")
            for name in ("a.md", "z.md"):
                (topics / name).write_text(page, encoding="utf-8")
            pages, total, errors = build(topics)
            self.assertEqual(errors, [])
            self.assertEqual([p["slug"] for p in pages], ["z", "a"])
            self.assertEqual(total, 2)
            self.assertEqual(pages[0]["figs"][0]["section"], "topics/z.md#一组-values")
            self.assertEqual(pages[0]["figs"][0]["name"], "一组 Values")
            # A label can recur across chapters, but not twice in the same chapter.
            (topics / "z.md").write_text(page + page[page.index("```hxs"):], encoding="utf-8")
            self.assertRegex(str(build(topics)[2]), "Duplicate.*dot")
            (topics / "z.md").write_text(page.replace("## 一组 `Values`", ""), encoding="utf-8")
            self.assertRegex(str(build(topics)[2]), "section")


class DrawingTags(unittest.TestCase):
    def test_latex_tags_the_fragment_but_ignores_its_contents(self):
        self.assertEqual(statements_of(r'draw latex([0,0],q(\textbf{Area} $x$));'),
                         ["draw", "latex"])
        self.assertEqual(statements_of('draw row([0,0],[latex("math(x)")]);'),
                         ["draw", "row", "latex"])

    def test_chemistry_is_a_drawing_in_both_forms(self):
        self.assertEqual(statements_of('draw chem([0,0],"H2O");'), ["draw", "chem"])
        self.assertEqual(statements_of('draw row([0,0],[chem("Ag+")]);'),
                         ["draw", "row", "chem"])

    def test_file_imports_get_one_tag_before_the_drawing(self):
        code = """// import("ignore.hxs")
        import("plot.hxs") as @plot;
        import("./style.hxs") as @style;
        draw @plot:geom:dot("accent",3);"""
        self.assertEqual(statements_of(code), ["import", "as", "draw"])
        self.assertEqual(statements_of('draw text([0,0],"import");'), ["draw", "text"])

    def test_panel_grid_is_a_library_call(self):
        code = """import("plot.hxs") as @plot;
        @plot:facet:grid([0,0],[220,80],2,2,[20,0]) as @cells;"""
        self.assertEqual(statements_of(code), ["import", "as"])
        self.assertEqual(statements_of(code + "draw grid([0,0],[220,80],20);"),
                         ["import", "as", "draw", "grid"])

    def test_frame_chart_is_drawn_but_theme_chart_is_a_style(self):
        code = "draw @f:chart | with(style=@t:chart) | line(x=[0,1],y=[1,2]);"
        self.assertEqual(statements_of(code), ["draw", "chart"])
        self.assertEqual(statements_of("draw @f:chart | with(axes_only=true);"),
                         ["draw", "chart"])
        self.assertEqual(statements_of("@t:chart | with(size=12) as @style;"), ["as"])

    def test_constructors_in_bindings_pipelines_and_blocks(self):
        code = """
        [1,2] | circle(3) as @c;
        draw group() {
            draw @c | with(fill='accent'); draw [4,5] | text("line()");
            each [1] as @i { draw point([@i,0],"p"); }
        }
        """
        self.assertEqual(statements_of(code), ["circle", "as", "draw", "group", "text", "each", "point"])

    def test_named_options_and_series_are_not_constructors(self):
        code = """options(grid=true) as @axis;
        draw chart([1,2],[30,40], x_axis=@axis)
            | line(x=[1,2], y=[2,4]) | scatter(x=[3], y=[4]);
        draw project() | point(p=[1,2,3]) | text(p=[2,3,4], text="A");
        draw rect([1,2],[3,4], text="label");"""
        self.assertEqual(statements_of(code), ["as", "draw", "chart", "project", "rect"])

    def test_bound_marks_are_groups_and_pic_can_be_a_parameter(self):
        code = "group([circle([0,0],3)]) as @dot; draw @dot; pic => @pic"
        self.assertEqual(statements_of(code), ["group", "circle", "as", "draw"])

    def test_clipping_is_a_group_option(self):
        code = "group([circle([0,0],5)], clip='w') as @g; draw @g;"
        self.assertEqual(statements_of(code), ["group", "circle", "as", "draw"])

    def test_page_options_and_trim_are_not_directives(self):
        code = """options(bbox=[[0,0],[8,3]]) as @paper;
        page @paper | with(left=1);
        trim(" x ") as @label;
        draw group(spacing=5) { draw text([1,2],@label); }
        page => @page"""
        self.assertEqual(statements_of(code), ["as", "page", "draw", "group", "text"])

    def test_opaque_tokens_are_not_tags(self):
        code = r'''// draw circle([0,0],4);
        q(rect\(\) ; each []) as @v;
        trim("draw sphere"); @line("arc()");
        draw text([0,0],'hello
        rect()');'''
        self.assertEqual(statements_of(code), ["as", "draw", "text"])

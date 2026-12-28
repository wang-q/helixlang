//! Chart guides in `docs/charts/` and studies in `docs/topics/` pair every example
//! with a figure. Chapters in `docs/spec/` can mix such figures with standalone
//! examples checked by `tests/parse.rs`.
//!
//! The picture is **not** pasted. It is written by this file from the code above
//! it, so the two cannot disagree: the code block is the only copy, the SVG is a
//! rendering of that copy, and a change to either one shows up here as a test
//! failure. That is the same contract TikZ's manual gets from `codeexample`
//! (`pgfmanual-en-macros.tex:1696`), which captures a snippet as a string and
//! typesets it twice — once as the listing, once as the figure — inside the very
//! same run that builds the book. We have no such run to hide in, because a page
//! of Markdown is not a program, so the check is this test instead.
//!
//! To rewrite the figures after a deliberate change:
//!
//! ```text
//! HXS_FILL=1 cargo test --test topics
//! ```
//!
//! and read the diff. A figure that moved on its own is either the language
//! growing or the writer drifting; both deserve a review, which is why the
//! pictures live in the page and not in a `.png` nobody diffs.

use std::ops::Range;
use std::path::{Path, PathBuf};

use helixlang::Vars;
use helixlang::{compile, compile_with, svg};

/// The two markers, as HTML comments: invisible in a rendered page, plain in the
/// file, and impossible to mistake for prose.
const OPEN: &str = "<!-- fig ";
const CLOSE: &str = "<!-- /fig -->";

struct Fig {
    /// The name in the marker, used to say *which* figure went stale.
    slug: String,
    /// 1-based line of the code block, for the same reason.
    line: usize,
    code: String,
    /// A page-local table or a sibling page/table, for this example only.
    table: Option<String>,
    /// The bytes between the two marker lines: what the tool rewrites.
    region: Range<usize>,
}

fn dir(section: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs")
        .join(section)
}

/// All illustrated chapters, excluding the indexes.
fn pages() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for section in ["spec", "charts", "topics"] {
        for entry in std::fs::read_dir(dir(section)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "md")
                || path.ends_with("README.md")
            {
                continue;
            }
            if section == "spec" {
                let text = read(&path);
                if !text.contains(OPEN) && !text.contains(CLOSE) {
                    continue;
                }
            }
            out.push(path);
        }
    }
    out.sort();
    out
}

/// Pair a figure only with the code block immediately above it. A missing
/// figure is allowed only for standalone examples in a specification chapter.
fn scan(path: &Path, page: &str) -> Result<Vec<Fig>, String> {
    let spec = path.parent().is_some_and(|p| p.ends_with("spec"));
    // (offset, text without the newline, width including it)
    let mut lines = Vec::new();
    let mut at = 0;
    for line in page.split_inclusive('\n') {
        lines.push((at, line.trim_end_matches(['\r', '\n']), line.len()));
        at += line.len();
    }
    let mut out: Vec<Fig> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].1.trim() != "```hxs" {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        let mut code = String::new();
        while j < lines.len() && lines[j].1.trim() != "```" {
            code.push_str(lines[j].1);
            code.push('\n');
            j += 1;
        }
        if j == lines.len() {
            return Err(format!("第 {} 行的 `hxs` 块没有收尾的 ```", i + 1));
        }
        let mut k = j + 1;
        while k < lines.len() && lines[k].1.trim().is_empty() {
            k += 1;
        }
        let marker = lines.get(k).map_or("", |line| line.1.trim());
        if spec && !marker.starts_with(OPEN) {
            i = k;
            continue;
        }
        if marker.is_empty() {
            return Err(format!(
                "第 {} 行的 `hxs` 块下面没有图，要先写一行 `<!-- fig 名字 -->`",
                i + 1
            ));
        }
        let Some(slug) = marker
            .strip_prefix(OPEN)
            .and_then(|rest| rest.trim_end().strip_suffix("-->"))
        else {
            return Err(format!(
                "第 {} 行的 `hxs` 块下面应该是 `<!-- fig 名字 -->`，实际是 `{}`",
                i + 1,
                marker
            ));
        };
        let slug = slug.trim();
        if slug.is_empty() {
            return Err(format!("第 {} 行的 `<!-- fig -->` 少了名字", k + 1));
        }
        let Some(end) = (k + 1..lines.len()).find(|n| lines[*n].1.trim() == CLOSE)
        else {
            return Err(format!(
                "第 {} 行的 `<!-- fig {slug} -->` 没有收尾的 `<!-- /fig -->`",
                k + 1
            ));
        };
        if let Some(before) = out.iter().find(|f| f.slug == slug) {
            return Err(format!(
                "`{slug}` 这个名字用了两次（第 {} 行与第 {} 行），图名要能单独指一张",
                before.line,
                i + 1
            ));
        }
        let previous = i.checked_sub(1).map_or("", |n| lines[n].1.trim());
        let table = if previous.starts_with("<!-- data") {
            let name = previous
                .strip_prefix("<!-- data ")
                .and_then(|s| s.strip_suffix(" -->"))
                .filter(|s| {
                    s.split('/').count() <= 2
                        && s.split('/').all(|part| {
                            !part.is_empty()
                                && part.bytes().enumerate().all(|(i, c)| {
                                    c == b'_'
                                        || c.is_ascii_alphabetic()
                                        || (i > 0 && c.is_ascii_digit())
                                })
                        })
                })
                .ok_or_else(|| {
                    format!("Invalid table marker on line {i}: {previous}")
                })?;
            Some(name.to_string())
        } else {
            None
        };
        out.push(Fig {
            slug: slug.to_string(),
            line: i + 1,
            code,
            table,
            region: lines[k].0 + lines[k].2..lines[end].0,
        });
        i = end + 1;
    }
    let markers = lines
        .iter()
        .filter(|(_, text, _)| text.trim_start().starts_with(OPEN))
        .count();
    let closers = lines.iter().filter(|line| line.1.trim() == CLOSE).count();
    if markers != out.len() || closers != out.len() {
        return Err(format!(
            "Found {markers} figure starts, {closers} ends and {} paired examples",
            out.len()
        ));
    }
    Ok(out)
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// An explicit table is required. The default same-stem TSV is optional.
fn figure_vars(path: &Path, fig: &Fig) -> Vars {
    let sidecar = match &fig.table {
        Some(name) if name.contains('/') => path.with_file_name(format!("{name}.tsv")),
        Some(name) => path.with_extension("").join(format!("{name}.tsv")),
        None => path.with_extension("tsv"),
    };
    if fig.table.is_none() && !sidecar.is_file() {
        return Vars::new();
    }
    let name = sidecar.file_stem().unwrap().to_string_lossy().into_owned();
    let table = helixlang::table::read(&read(&sidecar))
        .unwrap_or_else(|e| panic!("{}: {e}", sidecar.display()));
    Vars::from([(name, table.rows)])
}

#[test]
fn only_standalone_spec_examples_can_omit_a_figure() {
    let spec = Path::new("docs/spec/example.md");
    let topic = Path::new("docs/topics/example.md");
    let plain = "```hxs\ndraw circle([0,0],2);\n```\n";
    let paired =
        "```hxs\ndraw line([0,0],[1,1]);\n```\n\n<!-- fig edge -->\n<!-- /fig -->\n";
    let page = format!("{plain}{paired}{plain}");
    let figures = scan(spec, &page).unwrap();
    assert_eq!(figures.len(), 1);
    assert_eq!(figures[0].code, "draw line([0,0],[1,1]);\n");
    assert!(scan(topic, &page).is_err());
    assert!(scan(Path::new("docs/charts/example.md"), &page).is_err());
    assert!(scan(spec, &format!("{plain}{OPEN}edge -->\n")).is_err());
    assert!(scan(spec, &format!("{plain}{CLOSE}\n")).is_err());
}

#[test]
fn a_table_marker_only_applies_to_the_next_figure() {
    let path = Path::new("docs/charts/example.md");
    let pair = "```hxs\nx\n```\n<!-- fig first -->\n<!-- /fig -->\n";
    let page = format!(
        "<!-- data rain -->\n{pair}{}",
        pair.replace("first", "second")
    );
    let figs = scan(path, &page).unwrap();
    assert_eq!(figs[0].table.as_deref(), Some("rain"));
    assert_eq!(figs[1].table, None);
    let other = scan(path, &format!("<!-- data line/quotes -->\n{pair}")).unwrap();
    assert_eq!(other[0].table.as_deref(), Some("line/quotes"));
    assert!(figure_vars(path, &other[0]).contains_key("quotes"));
    for bad in [
        "",
        "../rain",
        "rain.tsv",
        "2rain",
        "/rain",
        "line/",
        "line/2rain",
        "a/b/c",
        "a/../b",
    ] {
        assert!(scan(path, &format!("<!-- data {bad} -->\n{pair}")).is_err());
    }
}

/// Each illustrated page needs at least one complete example.
#[test]
fn every_illustrated_page_has_paired_figures() {
    let files = pages();
    for section in ["spec", "charts", "topics"] {
        let folder = dir(section);
        assert!(
            files.iter().any(|p| p.starts_with(&folder)),
            "no figures in docs/{section}"
        );
    }
    for path in files {
        let page = read(&path);
        let figs =
            scan(&path, &page).unwrap_or_else(|e| panic!("{}：{e}", path.display()));
        assert!(
            !figs.is_empty(),
            "{} 一个例子都没有：这一页要么还没写，要么应该删掉",
            path.display()
        );
    }
}

/// The maintenance guide demonstrates the format with a placeholder SVG.
/// Check only its code here. The illustrated pages have byte-for-byte checks below.
#[test]
fn maintenance_example_compiles_without_a_golden() {
    let path = dir("maintenance").join("figures.md");
    let page = read(&path);
    let figs = scan(&path, &page).unwrap_or_else(|e| panic!("{}：{e}", path.display()));
    assert_eq!(
        figs.len(),
        1,
        "expected a single example of the figure format"
    );
    let fig = &figs[0];
    compile(&fig.code).unwrap_or_else(|diags| {
        panic!(
            "{} 第 {} 行（图 `{}`）编不过：\n{}",
            path.display(),
            fig.line,
            fig.slug,
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        )
    });
}

/// The picture is a rendering of the code above it, byte for byte. When this
/// fails, either the code changed (rewrite the figure) or the writer changed
/// (rewrite every figure, and read the diff).
#[test]
fn every_figure_is_the_one_its_code_draws() {
    let fill = std::env::var_os("HXS_FILL").is_some();
    for path in pages() {
        let page = read(&path);
        let figs =
            scan(&path, &page).unwrap_or_else(|e| panic!("{}：{e}", path.display()));
        // Collected, then applied from the end: a rewrite changes the length of
        // the page, and every offset after it would be off by that much.
        let mut rewrites: Vec<(Range<usize>, String)> = Vec::new();
        for fig in &figs {
            let vars = figure_vars(&path, fig);
            let figure = match compile_with(&fig.code, &vars) {
                Ok(figure) => figure,
                Err(diags) => panic!(
                    "{} 第 {} 行（图 `{}`）编不过：\n{}",
                    path.display(),
                    fig.line,
                    fig.slug,
                    diags
                        .iter()
                        .map(|d| d.to_string())
                        .collect::<Vec<_>>()
                        .join("\n")
                ),
            };
            let drawn = svg::to_svg(&figure);
            let there = &page[fig.region.clone()];
            if there == drawn {
                continue;
            }
            if !fill {
                panic!(
                    "{} 第 {} 行：图 `{}` 不是这段代码画出来的。\n{}\n\n\
                     确认是有意的改动之后，用 `HXS_FILL=1 cargo test --test topics` 重出。",
                    path.display(),
                    fig.line,
                    fig.slug,
                    first_difference(there, &drawn)
                );
            }
            rewrites.push((fig.region.clone(), drawn));
        }
        if rewrites.is_empty() {
            continue;
        }
        let mut fresh = page.clone();
        let changed = rewrites.len();
        for (region, drawn) in rewrites.into_iter().rev() {
            fresh.replace_range(region, &drawn);
        }
        std::fs::write(&path, &fresh)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        println!("{}：重出了 {changed} 张图", path.display());
    }
}

#[test]
fn parses_every_topic_figure() {
    for path in pages() {
        let page = read(&path);
        let figs =
            scan(&path, &page).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for fig in figs {
            let vars = figure_vars(&path, &fig);
            helixlang::parse::parse_with(&fig.code, &vars, helixlang::Font::builtin())
                .unwrap_or_else(|errors| {
                    panic!(
                        "{}:{} ({}) failed to parse: {errors:?}",
                        path.display(),
                        fig.line,
                        fig.slug
                    )
                });
        }
    }
}

/// The first line that differs, with a little context: a whole `<svg>` in a
/// panic message is unreadable and hides the one line that moved.
fn first_difference(there: &str, drawn: &str) -> String {
    let a: Vec<&str> = there.lines().collect();
    let b: Vec<&str> = drawn.lines().collect();
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (
            a.get(i).copied().unwrap_or("<没有这一行>"),
            b.get(i).copied().unwrap_or("<没有这一行>"),
        );
        if x != y {
            return format!(
                "第 {} 行\n  页面里：{}\n  刚画的：{}",
                i + 1,
                clip(x),
                clip(y)
            );
        }
    }
    "两边一样长，却比不相等（行尾的空白？）".to_string()
}

fn clip(line: &str) -> String {
    let line = line.trim();
    if line.chars().count() > 120 {
        format!("{}…", line.chars().take(120).collect::<String>())
    } else {
        line.to_string()
    }
}

//! `docs/topics/` holds one page per subject: a handful of small examples, each
//! a few lines of code and the picture those lines draw.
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

#[cfg(feature = "parser-experiment")]
use helixlang::{Vars, compile_with_parser_experiment};
use helixlang::{compile, svg};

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
    /// The bytes between the two marker lines: what the tool rewrites.
    region: Range<usize>,
}

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs")
        .join("topics")
}

/// Every page, in the order the directory lists them. `README.md` is the rule,
/// not a page.
fn pages() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir())
        .expect("读不了 docs/topics/")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension()? != "md" {
                return None;
            }
            if path.file_name()? == "README.md" {
                return None;
            }
            Some(path)
        })
        .collect();
    out.sort();
    out
}

/// Walks a page and pairs each `hxs` block with the figure under it.
///
/// Deliberately strict about the shape: a block with no marker, a marker with no
/// closing line, two figures with one name, or a marker no block claims are all
/// errors. A page whose structure is half-right is a page whose next edit will
/// put a picture in the wrong place.
fn scan(page: &str) -> Result<Vec<Fig>, String> {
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
        let Some((_, marker, _)) = lines.get(k) else {
            return Err(format!(
                "第 {} 行的 `hxs` 块下面没有图，要先写一行 `<!-- fig 名字 -->`",
                i + 1
            ));
        };
        let Some(slug) = marker
            .trim()
            .strip_prefix(OPEN)
            .and_then(|rest| rest.trim_end().strip_suffix("-->"))
        else {
            return Err(format!(
                "第 {} 行的 `hxs` 块下面应该是 `<!-- fig 名字 -->`，实际是 `{}`",
                i + 1,
                marker.trim()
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
        out.push(Fig {
            slug: slug.to_string(),
            line: i + 1,
            code,
            region: lines[k].0 + lines[k].2..lines[end].0,
        });
        i = end + 1;
    }
    let markers = lines
        .iter()
        .filter(|(_, text, _)| text.trim_start().starts_with(OPEN))
        .count();
    if markers > out.len() {
        return Err(format!(
            "有 {} 个 `<!-- fig … -->`，却只有 {} 个 `hxs` 块：多出来的那个上面没有代码",
            markers,
            out.len()
        ));
    }
    Ok(out)
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A page of examples with no examples is a title. Every `hxs` block must be
/// followed by a named figure, and every figure must be the one its code draws.
#[test]
fn every_code_block_has_a_figure_under_it() {
    let mut seen = 0;
    for path in pages() {
        let page = read(&path);
        let figs = scan(&page).unwrap_or_else(|e| panic!("{}：{e}", path.display()));
        assert!(
            !figs.is_empty(),
            "{} 一个例子都没有：这一页要么还没写，要么应该删掉",
            path.display()
        );
        seen += figs.len();
    }
    assert!(seen > 0, "docs/topics/ 里一页都没有");
}

/// The README shows the page format with a placeholder SVG, so only its code
/// is compiled; the actual topic pages have byte-for-byte figure checks above.
#[test]
fn readme_example_compiles_without_a_golden() {
    let path = dir().join("README.md");
    let page = read(&path);
    let figs = scan(&page).unwrap_or_else(|e| panic!("{}：{e}", path.display()));
    assert_eq!(figs.len(), 1, "README 应该只有一段结构示例");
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
        let figs = scan(&page).unwrap_or_else(|e| panic!("{}：{e}", path.display()));
        // Collected, then applied from the end: a rewrite changes the length of
        // the page, and every offset after it would be off by that much.
        let mut rewrites: Vec<(Range<usize>, String)> = Vec::new();
        for fig in &figs {
            let figure = match compile(&fig.code) {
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

#[cfg(feature = "parser-experiment")]
#[test]
fn experimental_parser_matches_every_topic_figure() {
    for path in pages() {
        let page = read(&path);
        let figs = scan(&page).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for fig in figs {
            let (expanded, _) =
                helixlang::vars::substitute_lets(&fig.code, &Vars::new())
                    .unwrap_or_else(|diags| {
                        panic!(
                            "{}:{} ({}) failed during expansion: {diags:?}",
                            path.display(),
                            fig.line,
                            fig.slug
                        )
                    });
            assert_eq!(
                helixlang::parse_next::parse_subset(&expanded),
                helixlang::parse::parse(&expanded),
                "{}:{} ({}) differs at the AST level",
                path.display(),
                fig.line,
                fig.slug
            );
            let current = compile(&fig.code).unwrap_or_else(|diags| {
                panic!(
                    "{}:{} ({}) failed in the current parser: {diags:?}",
                    path.display(),
                    fig.line,
                    fig.slug
                )
            });
            let experimental = compile_with_parser_experiment(&fig.code, &Vars::new())
                .unwrap_or_else(|diags| {
                    panic!(
                        "{}:{} ({}) failed in the experimental parser: {diags:?}",
                        path.display(),
                        fig.line,
                        fig.slug
                    )
                });
            assert_eq!(
                svg::to_svg(&experimental),
                svg::to_svg(&current),
                "{}:{} ({}) differs between parser routes",
                path.display(),
                fig.line,
                fig.slug
            );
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

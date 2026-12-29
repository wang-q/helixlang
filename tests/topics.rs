//! Compile each named illustration in the handbook and compare its canvas and
//! complete SVG digest with the reviewed baseline. Rebuild the manifest with
//! `HXS_FILL=1 cargo test --test topics` after reviewing intentional changes.
//! Standalone specification examples are checked by `tests/parse.rs`.

use std::path::{Path, PathBuf};

use helixlang::Vars;
use helixlang::{compile, compile_with, svg};

const OPEN: &str = "<!-- fig ";
const HEADER: &str = "file\tlabel\twidth\theight\tsha256\n";

struct Fig {
    /// The name in the marker, used to say *which* figure went stale.
    slug: String,
    /// 1-based line of the code block, for the same reason.
    line: usize,
    code: String,
    /// A page-local table or a sibling page/table, for this example only.
    table: Option<String>,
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
                if !text.contains("<!-- fig")
                    && !text.contains("<!-- /fig")
                    && !text.contains("<!-- data")
                {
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
    let lines: Vec<_> = page.lines().collect();
    let mut out: Vec<Fig> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim();
        if line.starts_with("````") {
            let fence = line.trim_end_matches(|ch| ch != '`');
            i += 1;
            while i < lines.len() && lines[i].trim() != fence {
                i += 1;
            }
            i += 1;
            continue;
        }
        if line.starts_with("<!-- data") {
            if lines.get(i + 1).map(|s| s.trim()) != Some("```hxs") {
                return Err(format!("Misplaced table marker on line {}", i + 1));
            }
        } else if line.starts_with("<!-- fig")
            || line.starts_with("<!-- /fig")
            || line.starts_with("<svg")
        {
            return Err(format!("Unexpected figure markup on line {}", i + 1));
        }
        if line != "```hxs" {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        let mut code = String::new();
        while j < lines.len() && lines[j].trim() != "```" {
            code.push_str(lines[j]);
            code.push('\n');
            j += 1;
        }
        if j == lines.len() {
            return Err(format!("Unclosed hxs block on line {}", i + 1));
        }
        let mut k = j + 1;
        while k < lines.len() && lines[k].trim().is_empty() {
            k += 1;
        }
        let previous = i.checked_sub(1).map_or("", |n| lines[n].trim());
        let marker = lines.get(k).map_or("", |line| line.trim());
        if spec && !marker.starts_with("<!-- fig") && !previous.starts_with("<!-- data")
        {
            i = k;
            continue;
        }
        let slug = marker
            .strip_prefix(OPEN)
            .and_then(|rest| rest.strip_suffix(" -->"))
            .filter(|s| {
                !s.is_empty()
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
            })
            .ok_or_else(|| {
                format!(
                    "Expected `<!-- fig name -->` after the hxs block on line {}",
                    i + 1
                )
            })?;
        if let Some(before) = out.iter().find(|f| f.slug == slug) {
            return Err(format!(
                "Duplicate figure `{slug}` on lines {} and {}",
                before.line,
                i + 1
            ));
        }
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
        });
        i = k + 1;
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
    let paired = "```hxs\ndraw line([0,0],[1,1]);\n```\n\n<!-- fig edge -->\n";
    let page = format!("{plain}{paired}{plain}");
    let figures = scan(spec, &page).unwrap();
    assert_eq!(figures.len(), 1);
    assert_eq!(figures[0].code, "draw line([0,0],[1,1]);\n");
    assert!(scan(topic, &page).is_err());
    assert!(scan(Path::new("docs/charts/example.md"), &page).is_err());
    for invalid in [
        format!("{paired}{paired}"),
        format!("<!-- fig orphan -->\n{plain}"),
        format!("{plain}<!-- fig -->\n"),
        format!("{plain}<!-- fig bad name -->\n"),
        format!("{paired}<!-- /fig -->\n"),
        format!("{paired}<svg width=\"1\" height=\"1\"/>\n"),
        format!("{plain}A paragraph.\n<!-- fig misplaced -->\n"),
        format!("<!-- data stray -->\n\n{paired}"),
    ] {
        assert!(scan(spec, &invalid).is_err(), "{invalid}");
    }
    let quoted = format!("````text\n{paired}````\n{paired}");
    assert_eq!(scan(topic, &quoted).unwrap().len(), 1);
}

#[test]
fn a_table_marker_only_applies_to_the_next_figure() {
    let path = Path::new("docs/charts/example.md");
    let pair = "```hxs\nx\n```\n<!-- fig first -->\n";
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

/// Compile the quoted example of the marker format without adding a gallery card.
#[test]
fn maintenance_example_compiles_without_a_golden() {
    let path = dir("maintenance").join("figures.md");
    let page = read(&path);
    let example = page
        .split_once("````text\n")
        .unwrap()
        .1
        .split_once("\n````")
        .unwrap()
        .0;
    let figs =
        scan(&path, example).unwrap_or_else(|e| panic!("{}：{e}", path.display()));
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

/// Keep the spelling used by the SVG writer, including fractional dimensions.
fn dimensions(svg: &str) -> (&str, &str) {
    let root = svg.split_once('>').unwrap().0;
    let attr = |key| root.split_once(key).unwrap().1.split_once('"').unwrap().0;
    (attr(" width=\""), attr(" height=\""))
}

#[test]
fn every_figure_is_the_one_its_code_draws() {
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/topics.tsv");
    let digest = helixexpr::parse("str:sha256(@svg)")
        .unwrap()
        .bind(&["svg"])
        .unwrap();
    let mut rows = Vec::new();
    for path in pages() {
        let page = read(&path);
        let file = path
            .strip_prefix(dir(""))
            .unwrap()
            .to_str()
            .unwrap()
            .replace('\\', "/");
        let figs = scan(&path, &page).unwrap_or_else(|e| panic!("{file}: {e}"));
        assert!(!figs.is_empty(), "No illustrations in {file}");
        for fig in figs {
            let vars = figure_vars(&path, &fig);
            let figure = compile_with(&fig.code, &vars).unwrap_or_else(|diags| {
                panic!("{file}:{} ({}): {diags:?}", fig.line, fig.slug)
            });
            let svg = svg::to_svg(&figure);
            let (width, height) = dimensions(&svg);
            let size = format!("{width}\t{height}");
            let Some(helixexpr::Value::Text(hash)) =
                digest.eval(&[helixexpr::Value::Text(svg.into())]).unwrap()
            else {
                panic!("Expected a SHA-256 digest");
            };
            let row = format!("{file}\t{}\t{size}\t{hash}\n", fig.slug);
            rows.push((row, format!("docs/{file}:{} ({})", fig.line, fig.slug)));
        }
    }
    rows.sort_unstable();
    if std::env::var("HXS_FILL").as_deref() == Ok("1") {
        let mut actual = HEADER.to_string();
        for (row, _) in rows {
            actual.push_str(&row);
        }
        std::fs::write(golden, actual).unwrap();
        return;
    }
    let expected = read(&golden);
    let mut lines = expected.split_inclusive('\n');
    assert_eq!(
        lines.next(),
        Some(HEADER),
        "Invalid header in {}",
        golden.display()
    );
    for (row, location) in rows {
        assert_eq!(
            lines.next(),
            Some(row.as_str()),
            "{location}: illustration manifest differs. Review the drawing before using \
             HXS_FILL=1 cargo test --test topics."
        );
    }
    if let Some(stale) = lines.next() {
        panic!("Unexpected illustration in {}: {stale}", golden.display());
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

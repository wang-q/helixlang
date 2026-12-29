//! Run `.hxs` programs and render their drawings.
//!
//! ```console
//! $ hxs figures/tree.hxs                     # writes figures/tree.svg
//! $ hxs figures/tree.hxs -o out/tree.html -H
//! $ hxs figures/tree.hxs -o out/tree.pdf
//! $ hxs figures/tree.hxs --pdf
//! $ hxs figures/tree.hxs figures/cube.hxs -o out/fig
//! $ hxs figures/coverage.hxs --data figures/coverage.tsv
//! ```
//!
//! See `docs/spec/output.md` for output names, formats and exit status.

#[path = "hxs/bounds.rs"]
mod bounds;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use helixlang::{CompileOptions, Font, Vars, WorkOptions, pdf, svg};

/// Run `.hxs` programs, print final values and render drawings.
#[derive(Parser)]
#[command(name = "hxs", version, about, long_about = None)]
struct Cli {
    /// Programs to run. A final expression without a semicolon returns a value.
    #[arg(value_name = "INPUT", required = true)]
    inputs: Vec<PathBuf>,

    /// Output file (.svg, .html, .pdf, .png, .txt or .ansi) or directory.
    /// Defaults to the input's own directory for programs that draw.
    #[arg(short, long, value_name = "PATH")]
    out: Option<PathBuf>,

    /// Report expression work by source location on stderr.
    #[arg(long)]
    profile: bool,

    /// Set the expression work limit per budget. Zero rejects positive charges.
    #[arg(long, allow_negative_numbers = true, default_value_t = helixlang::DEFAULT_WORK_LIMIT)]
    work_limit: usize,

    /// Write an HTML page instead of bare SVG.
    #[arg(short = 'H', long)]
    html: bool,

    /// Inspect bounds in SVG or HTML and report overlapping chart data labels.
    #[arg(long, conflicts_with_all=["pdf","png","terminal"])]
    show_bounds: bool,

    /// Write a PDF instead of bare SVG.
    #[arg(long, conflicts_with_all = ["html", "stdout"])]
    pdf: bool,

    /// Write transparent PNG files, including for directory output.
    #[arg(long, conflicts_with_all = ["html","pdf","stdout","svg_outline","svg_embed","svg_subset"])]
    png: bool,

    /// Preview on stdout using terminal cells.
    #[arg(long,conflicts_with_all=["out","html","pdf","png","stdout"])]
    terminal: bool,
    /// Use ASCII geometry in terminal output.
    #[arg(long)]
    ascii: bool,
    /// Terminal columns or fraction (preview uses COLUMNS, fallback 80).
    #[arg(long)]
    cols: Option<String>,
    /// Terminal rows or fraction (preview uses LINES, fallback 24).
    #[arg(long)]
    rows: Option<String>,

    /// Pixels per logical unit for PNG output (default 2).
    #[arg(long,value_parser=clap::value_parser!(u32).range(1..))]
    scale: Option<u32>,

    /// Embed numeric scatter series as images in SVG, HTML or PDF.
    /// N is pixels per logical unit. A series' own `raster` value takes priority.
    #[arg(long, value_name = "N", conflicts_with_all = ["terminal","png","scale"])]
    raster_scatter: Option<std::num::NonZeroU32>,

    /// Set the PDF document title.
    #[arg(long)]
    pdf_title: Option<String>,

    /// Set the PDF document author.
    #[arg(long)]
    pdf_author: Option<String>,

    /// Set the PDF document subject.
    #[arg(long)]
    pdf_subject: Option<String>,

    /// Tag the PDF figure with alternative text.
    #[arg(long)]
    pdf_alt: Option<String>,

    /// Give the entire SVG or inline HTML figure alternative text.
    #[arg(long, conflicts_with_all = ["pdf", "png", "terminal"])]
    svg_alt: Option<String>,

    /// Convert SVG or HTML text to paths. Missing glyphs are errors.
    #[arg(long, conflicts_with = "pdf")]
    svg_outline: bool,

    /// Embed complete TTF or OTF files in SVG or HTML. Use redistributable fonts.
    #[arg(long, conflicts_with_all=["pdf","svg_outline"])]
    svg_embed: bool,

    /// Embed only used TrueType glyphs in SVG or HTML.
    #[arg(long, conflicts_with_all=["pdf","svg_outline","svg_embed"])]
    svg_subset: bool,

    /// Write only SVG or HTML to stdout. Only with a single input.
    #[arg(short, long, conflicts_with = "out")]
    stdout: bool,

    /// Measure text in this font file instead of the built-in ASCII face.
    ///
    /// Default SVG names the font for the browser. With --svg-outline the
    /// writer draws its glyphs. Direct PDF embeds a subset for selectable text.
    #[arg(long, value_name = "PATH")]
    font: Option<PathBuf>,

    /// Measure and embed `cut="bold"` runs in this face.
    ///
    /// A family that publishes each weight as its own file — most CJK families
    /// do — names the weight here: the face `cut="bold"` is measured and drawn
    /// in. Without it the crate's built-in bold face answers, which covers
    /// ASCII but not Chinese.
    #[arg(long, value_name = "PATH")]
    bold_font: Option<PathBuf>,

    /// Measure and embed `cut="italic"` runs in this face.
    ///
    /// The same for leaning text: a CJK family usually sets emphasis in another
    /// typeface, so this is that file. `cut="bold-italic"` leans in it too, since
    /// a leaning face cannot be made bolder without a third file.
    #[arg(long, value_name = "PATH")]
    italic_font: Option<PathBuf>,

    /// Read a tab-separated table into `@name`, where `name` is the file's stem.
    ///
    /// Each row is a record. Read `@row:pos` inside `each @name as @row { ... }`.
    /// A column is numeric when every cell is a finite number.
    /// Repeat the flag for more than one table; two tables with one name is an
    /// error.
    #[arg(long, value_name = "PATH")]
    data: Vec<PathBuf>,

    /// Read a numeric TSV for scatter, area, bin_counts or bin_sums. @name is the file stem.
    #[arg(long, value_name = "PATH")]
    columns: Vec<PathBuf>,
}

fn main() -> ExitCode {
    let mut cli = Cli::parse();
    if cli.terminal {
        cli.stdout = true;
    }
    if !cli.pdf
        && !cli.png
        && !cli.stdout
        && cli
            .out
            .as_ref()
            .and_then(|p| p.extension())
            .is_some_and(|e| e.eq_ignore_ascii_case("html"))
    {
        cli.html = true;
    }
    if cli.stdout && cli.inputs.len() > 1 {
        eprintln!(
            "hxs: `--stdout` takes only one input; got {}",
            cli.inputs.len()
        );
        return ExitCode::FAILURE;
    }
    let ext = if cli.png {
        "png"
    } else if cli.html {
        "html"
    } else if cli.pdf {
        "pdf"
    } else {
        "svg"
    };
    if let Err(msg) = batch_destinations(&cli, ext) {
        eprintln!("{msg}");
        return ExitCode::FAILURE;
    }
    let mut failed = false;
    let mut summaries = Vec::new();
    let mut printed_result = false;
    for input in &cli.inputs {
        match one(input, &cli, ext) {
            Ok(report) => {
                if let Some(value) = report.result {
                    println!("{value}");
                    printed_result = true;
                }
                summaries.extend(report.summary);
            }
            Err(msg) => {
                eprintln!("{msg}");
                failed = true;
            }
        }
    }
    // Keep stdout usable as a stream of results even in a mixed batch.
    for summary in summaries {
        if printed_result {
            eprintln!("{summary}");
        } else {
            println!("{summary}");
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[derive(Default)]
struct Report {
    result: Option<String>,
    summary: Option<String>,
}

/// Check the open destination against the sources before truncating it.
fn write_output(
    path: &Path,
    sources: &[PathBuf],
    bytes: impl AsRef<[u8]>,
) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = fs::File::options()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)?;
    let target = file.metadata()?;
    for source in sources {
        #[cfg(unix)]
        let same = {
            use std::os::unix::fs::MetadataExt;
            let meta = source.metadata()?;
            (meta.dev(), meta.ino()) == (target.dev(), target.ino())
        };
        #[cfg(windows)]
        let same = {
            use std::os::windows::fs::OpenOptionsExt;
            // Deny write sharing while the destination is open for writing.
            match fs::File::options().read(true).share_mode(1).open(source) {
                Ok(_) => false,
                Err(e) if e.raw_os_error() == Some(32) => true,
                Err(e) => return Err(e),
            }
        };
        #[cfg(not(any(unix, windows)))]
        let same = source.canonicalize()? == path.canonicalize()?;
        if same {
            return Err(std::io::Error::other(format!(
                "Output conflicts with input {}",
                source.display()
            )));
        }
    }
    if target.is_file() {
        file.set_len(0)?;
    }
    file.write_all(bytes.as_ref())
}

/// Compiles one source. Compiler diagnostics use `file:line:col`; PDF export
/// errors also name the source so a batch says which figure failed.
fn one(input: &Path, cli: &Cli, ext: &str) -> Result<Report, String> {
    let path = destination(input, cli.out.as_deref(), ext);
    let extension = path.extension().and_then(|e| e.to_str());
    if cli.raster_scatter.is_some()
        && !extension.is_some_and(|ext| {
            ["svg", "html", "pdf"]
                .iter()
                .any(|format| ext.eq_ignore_ascii_case(format))
        })
    {
        return Err("`--raster-scatter` requires SVG, HTML or PDF output".into());
    }
    let src =
        fs::read_to_string(input).map_err(|e| format!("{}: {e}", input.display()))?;
    let font = faces(cli)?;
    let mut sources = vec![input.to_owned()];
    sources.extend(cli.data.iter().chain(&cli.columns).cloned());
    sources.extend(
        [&cli.font, &cli.bold_font, &cli.italic_font]
            .into_iter()
            .flatten()
            .cloned(),
    );
    let vars = tables(cli)?;
    let has_imports = src.contains("import") && {
        let header = helixlang::expr::embed::Source::new(&src);
        let mut tokens = header.tokens();
        matches!(
            (tokens.next(), tokens.next()),
            (Some((_, "import")), Some((_, "(")))
        )
    };
    let mut profile = cli.profile.then(helixlang::WorkProfile::default);
    let options = CompileOptions {
        work: WorkOptions {
            limit: cli.work_limit,
            profile: profile.as_mut(),
        },
        raster_scatter: cli.raster_scatter,
    };
    let run = if has_imports {
        let entry = input.canonicalize().map_err(|e| e.to_string())?;
        let root = entry.parent().ok_or("Missing project directory")?;
        let name = entry
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or("Expected a UTF-8 entry name")?;
        options
            .compile_with_loader(
                name,
                &src,
                &vars,
                &font,
                |id| {
                    let path = root
                        .join(id)
                        .canonicalize()
                        .map_err(|e| format!("{id}: {e}"))?;
                    let relative = path
                        .strip_prefix(root)
                        .map_err(|_| format!("Import outside project: {id}"))?;
                    Ok(relative
                        .to_str()
                        .ok_or("Expected a UTF-8 library path")?
                        .replace(std::path::MAIN_SEPARATOR, "/"))
                },
                |id| {
                    let path = root.join(id);
                    let source =
                        fs::read_to_string(&path).map_err(|e| format!("{id}: {e}"))?;
                    sources.push(path);
                    Ok(source)
                },
            )
            .map_err(|errors| {
                errors
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .map(|mapped| mapped.into_execution())
    } else {
        options.execute(&src, &vars, &font).map_err(|diags| {
            diags
                .iter()
                .map(|d| format!("{}:{}", input.display(), d))
                .collect::<Vec<_>>()
                .join("\n")
        })
    };
    if let Some(profile) = profile {
        eprintln!(
            "Expression work for {}: budgets={} charged={} unattributed={}",
            input.display(),
            profile.budgets,
            profile.charged,
            profile.unattributed
        );
        let mut sites: Vec<_> = profile.sites.into_iter().collect();
        sites.sort_by_key(|(_, s)| std::cmp::Reverse(s.exclusive));
        for ((file, line, col), s) in sites {
            let name = if has_imports {
                Path::new(file.as_ref())
            } else {
                input
            };
            eprintln!(
                "  {}:{line}:{col}  visits={} exclusive={} inclusive={}",
                name.display(),
                s.visits,
                s.exclusive,
                s.inclusive
            );
        }
    }
    let run = run?;
    let has_drawing = run.has_drawing();
    let result = if cli.stdout {
        None
    } else {
        run.result_text().map_err(|kind| {
            format!(
                "{}: Cannot display program result ({kind:?})",
                input.display()
            )
        })?
    };
    let pdf_out = extension.is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
    let png_out = extension.is_some_and(|e| e.eq_ignore_ascii_case("png"));
    if cli.svg_alt.is_some()
        && !extension.is_some_and(|e| {
            e.eq_ignore_ascii_case("svg") || e.eq_ignore_ascii_case("html")
        })
    {
        return Err("`--svg-alt` requires SVG or HTML output".into());
    }
    if cli.show_bounds {
        for issue in run.label_overlaps() {
            eprintln!("{}:{}", input.display(), issue);
        }
    }
    let mut figure = run.figure;
    let overlay = if cli.show_bounds {
        if pdf_out
            || png_out
            || extension.is_some_and(|e| {
                e.eq_ignore_ascii_case("txt") || e.eq_ignore_ascii_case("ansi")
            })
        {
            return Err("`--show-bounds` requires SVG or HTML output".into());
        }
        Some(bounds::inspect(&mut figure)?)
    } else {
        None
    };
    let render = || {
        let options = svg::SvgOptions {
            outline_text: cli.svg_outline,
        };
        let mut document = match (cli.svg_embed, cli.html) {
            (_, true) if cli.svg_subset => {
                svg::to_html_with_subsets(&figure, &input.display().to_string())
            }
            (_, false) if cli.svg_subset => svg::to_svg_with_subsets(&figure),
            (true, true) => {
                svg::to_html_with_fonts(&figure, &input.display().to_string())
            }
            (true, false) => svg::to_svg_with_fonts(&figure),
            (false, true) => {
                svg::to_html_with_options(&figure, &input.display().to_string(), options)
            }
            (false, false) => svg::to_svg_with_options(&figure, options),
        }
        .and_then(|doc| match &cli.svg_alt {
            Some(alt) => svg::with_alt(doc, alt),
            None => Ok(doc),
        })
        .map_err(|e| format!("{}: {e}", input.display()))?;
        if let Some(overlay) = &overlay {
            bounds::attach(&mut document, overlay, cli.html);
        }
        Ok::<_, String>(document)
    };
    if (cli.png || cli.scale.is_some()) && !png_out {
        return Err("PNG options require PNG output (--png or -o FILE.png)".into());
    }
    if png_out
        && (cli.stdout
            || cli.html
            || cli.pdf
            || cli.svg_outline
            || cli.svg_embed
            || cli.svg_subset)
    {
        return Err("PNG output conflicts with SVG, HTML, PDF or stdout options".into());
    }
    let metadata = pdf::PdfMetadata {
        title: cli.pdf_title.as_deref(),
        author: cli.pdf_author.as_deref(),
        subject: cli.pdf_subject.as_deref(),
    };
    if (cli.pdf_alt.is_some() || metadata != pdf::PdfMetadata::default())
        && (cli.stdout || !pdf_out)
    {
        return Err("PDF metadata requires PDF output (--pdf or -o FILE.pdf)".into());
    }
    let ansi = extension.is_some_and(|e| e.eq_ignore_ascii_case("ansi"));
    let term =
        cli.terminal || ansi || extension.is_some_and(|e| e.eq_ignore_ascii_case("txt"));
    if !term && (cli.ascii || cli.cols.is_some() || cli.rows.is_some()) {
        return Err("Terminal options require --terminal, .txt or .ansi".into());
    }
    if term
        && (cli.svg_embed || cli.svg_outline || cli.svg_subset || cli.pdf || cli.html)
    {
        return Err("Terminal output conflicts with vector options".into());
    }
    let mut base = (80, 24);
    if cli.terminal {
        use std::io::IsTerminal;
        if std::io::stdout().is_terminal()
            && let Some((w, h)) = terminal_size::terminal_size()
        {
            base = (w.0, h.0);
        }
        let env = |name| {
            std::env::var(name)
                .ok()?
                .parse::<u16>()
                .ok()
                .filter(|v| *v > 0)
        };
        base = (
            env("COLUMNS").unwrap_or(base.0),
            env("LINES").unwrap_or(base.1),
        );
    }
    let dimension = |arg: Option<&str>, size: u16| -> Result<u16, String> {
        let Some(v) = arg else { return Ok(size) };
        if v.contains('.')
            && let Ok(f) = v.parse::<f64>()
            && f > 0.
            && f <= 1.
        {
            return Ok(((f * f64::from(size)).round() as u16).max(1));
        }
        v.parse::<u16>().ok().filter(|v| *v > 0).ok_or_else(|| {
            format!("Expected a positive dimension or fraction up to 1.0, got {v}")
        })
    };
    let cols = dimension(cli.cols.as_deref(), base.0)?;
    let rows = dimension(cli.rows.as_deref(), base.1)?;
    let text = || {
        helixlang::terminal::render(
            &figure,
            &helixlang::terminal::Options {
                cols,
                rows,
                ascii: cli.ascii,
                color: ansi,
            },
        )
    };
    if cli.terminal {
        print!("{}", text()?);
        return Ok(Report::default());
    }
    if cli.stdout {
        let body = render()?;
        print!("{body}");
        return Ok(Report::default());
    }
    let html_out = extension.is_some_and(|e| e.eq_ignore_ascii_case("html"));
    if (cli.svg_outline || cli.svg_embed || cli.svg_subset) && pdf_out {
        let flag = if cli.svg_subset {
            "--svg-subset"
        } else if cli.svg_embed {
            "--svg-embed"
        } else {
            "--svg-outline"
        };
        return Err(format!(
            "`{flag}` cannot write a `.pdf` file: {}",
            path.display()
        ));
    }
    if cli.html && pdf_out {
        return Err(format!(
            "`-H` cannot write a `.pdf` file: {}",
            path.display()
        ));
    }
    if cli.html && !html_out {
        return Err(format!(
            "`-H` requires a `.html` output path: {}",
            path.display()
        ));
    }
    if cli.pdf && !pdf_out {
        return Err(format!(
            "`--pdf` requires a `.pdf` output path, but {} is not one",
            path.display()
        ));
    }
    let explicit = cli.out.is_some()
        || cli.show_bounds
        || cli.html
        || cli.pdf
        || cli.png
        || cli.svg_alt.is_some()
        || cli.svg_embed
        || cli.svg_outline
        || cli.svg_subset;
    if !has_drawing && !explicit {
        return Ok(Report {
            result,
            summary: None,
        });
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)
            .map_err(|e| format!("Cannot create directory {}: {e}", dir.display()))?;
    }
    if term {
        write_output(&path, &sources, text()?)
            .map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
    } else if png_out {
        let bytes = helixlang::png::to_png(&figure, cli.scale.unwrap_or(2))
            .map_err(|e| format!("{}: {e}", input.display()))?;
        write_output(&path, &sources, bytes)
            .map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
    } else if cli.pdf || pdf_out {
        let bytes = match cli.pdf_alt {
            Some(ref alt) => pdf::to_pdf_with_alt(&figure, metadata, alt),
            None => pdf::to_pdf_with_metadata(&figure, metadata),
        }
        .map_err(|e| format!("{}: {e}", input.display()))?;
        write_output(&path, &sources, bytes)
            .map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
    } else {
        let body = render()?;
        write_output(&path, &sources, body)
            .map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
    }
    let (w, h) = figure.size();
    let summary = format!(
        "{}  {w:.0}×{h:.0}  {} items",
        path.display(),
        figure.items.len()
    );
    Ok(Report {
        result,
        summary: Some(summary),
    })
}

/// The faces this run is measured and drawn in.
///
/// The plain file is the figure's own; the bold and leaning files are the ones
/// a family publishes separately, and only the caller knows which weight plays
/// which part.
fn faces(cli: &Cli) -> Result<Font, String> {
    let mut font = match &cli.font {
        Some(path) => read_face(path)?,
        None => Font::builtin().clone(),
    };
    if let Some(path) = &cli.bold_font {
        font = font.with_bold(read_face(path)?);
    }
    if let Some(path) = &cli.italic_font {
        font = font.with_italic(read_face(path)?);
    }
    Ok(font)
}

fn read_face(path: &Path) -> Result<Font, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Font::from_bytes(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Every `--data` table, read into the name its file gives it.
///
/// Read for each input by `one`, before compiling that input. All names are
/// checked for collisions before any table content is read.
///
/// This is the whole of what the command line does with data. The library keeps
/// its one signature — source plus variables — so `compile_with` stays a
/// function of its arguments, and a caller who has the numbers in memory does
/// not go through a file at all.
fn tables(cli: &Cli) -> Result<Vars, String> {
    let mut vars = Vars::new();
    let paths = cli.data.iter().chain(&cli.columns);
    let names = paths
        .clone()
        .map(|path| table_name(path))
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = BTreeSet::new();
    for (path, name) in paths.clone().zip(&names) {
        if !seen.insert(name) {
            return Err(format!(
                "{}: table name `{name}` is already in use (one figure can have only one table per name)",
                path.display()
            ));
        }
    }
    for (i, (path, name)) in paths.zip(names).enumerate() {
        let text =
            fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let table = if i < cli.data.len() {
            helixlang::table::read_value(&text).map(helixlang::Var::from)
        } else {
            helixlang::table::read_columns(&text)
                .map(|cols| helixlang::Var::Columns(name.clone(), cols))
        }
        .map_err(|e| format!("{}:{e}", path.display()))?;
        vars.insert(name, table);
    }
    Ok(vars)
}

/// The name a table file gives its variable: the stem, if the stem can be an
/// identifier.
///
/// A file named `2x.tsv` or `coverage-2024.tsv` has no name the language can
/// spell (`@2x` is not a reference, `@coverage-2024` reads as a subtraction), so
/// the file is refused rather than renamed: the figure and the file should be
/// able to say the same word.
fn table_name(path: &Path) -> Result<String, String> {
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default();
    let ok = matches!(stem.chars().next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if ok {
        Ok(stem.to_string())
    } else {
        Err(format!(
            "{}: file name `{stem}` is not an identifier (a table name must start with an ASCII letter or `_`); use `each @table as @row` in the figure",
            path.display()
        ))
    }
}

/// A recognized extension names a file. Otherwise `-o` gives the directory
/// in which to write each source under its own stem.
fn destination(input: &Path, out: Option<&Path>, ext: &str) -> PathBuf {
    let filename = input.file_name().unwrap_or_default();
    match out {
        None => input.with_extension(ext),
        Some(p) if is_file(p) => p.to_path_buf(),
        Some(dir) => dir.join(filename).with_extension(ext),
    }
}

/// Refuse a batch before writing if its inputs share an output path.
fn batch_destinations(cli: &Cli, ext: &str) -> Result<(), String> {
    if cli.inputs.len() <= 1 {
        return Ok(());
    }
    if cli.out.as_deref().is_some_and(is_file) {
        return Err(
            "With multiple inputs, `-o` must name a directory, not a shared output file"
                .to_string(),
        );
    }
    let mut seen = BTreeSet::new();
    for input in &cli.inputs {
        let path = destination(input, cli.out.as_deref(), ext);
        let absolute = std::path::absolute(&path).map_err(|e| {
            format!("Cannot resolve output path {}: {e}", path.display())
        })?;
        if !seen.insert(output_identity(&absolute, &mut BTreeSet::new())) {
            return Err(format!(
                "Multiple inputs share the same output path: {}",
                path.display()
            ));
        }
    }
    Ok(())
}

/// Resolve existing path components before `..`, including symlinks whose
/// targets have not been created. Unusable paths still reach the per-input
/// writer, which reports their filesystem error without stopping the batch.
fn output_identity(path: &Path, active: &mut BTreeSet<PathBuf>) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => continue,
            std::path::Component::ParentDir => {
                out = normalized(&out.join(".."));
                continue;
            }
            std::path::Component::Normal(_) => out.push(component.as_os_str()),
            other => {
                out.push(other.as_os_str());
                continue;
            }
        }
        if let Ok(real) = fs::canonicalize(&out) {
            out = real;
        } else if let Ok(target) = fs::read_link(&out)
            && active.insert(out.clone())
        {
            let link = out.clone();
            let target = if target.is_absolute() {
                target
            } else {
                out.parent().unwrap_or(Path::new("")).join(target)
            };
            out = output_identity(&target, active);
            active.remove(&link);
        }
    }
    #[cfg(windows)]
    let out = PathBuf::from(out.to_string_lossy().to_lowercase());
    out
}

/// Lexically collapse `.` and `..` so two spellings of one destination collide.
fn normalized(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => match out.components().next_back() {
                Some(std::path::Component::Normal(_)) => {
                    out.pop();
                }
                Some(
                    std::path::Component::RootDir | std::path::Component::Prefix(_),
                ) => {}
                Some(std::path::Component::ParentDir) | None => {
                    out.push(component.as_os_str())
                }
                Some(std::path::Component::CurDir) => unreachable!(),
            },
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn is_file(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        e.eq_ignore_ascii_case("txt")
            || e.eq_ignore_ascii_case("ansi")
            || e.eq_ignore_ascii_case("svg")
            || e.eq_ignore_ascii_case("html")
            || e.eq_ignore_ascii_case("png")
            || e.eq_ignore_ascii_case("pdf")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_out_the_extension_changes_in_place() {
        assert_eq!(
            destination(Path::new("figures/tree.hxs"), None, "svg"),
            PathBuf::from("figures/tree.svg")
        );
    }

    #[test]
    fn an_out_with_an_extension_names_the_file() {
        use clap::CommandFactory;
        let help = Cli::command().render_long_help().to_string();
        for ext in ["svg", "html", "pdf", "png", "txt", "ansi"] {
            let out = PathBuf::from(format!("out/a.{ext}"));
            assert_eq!(destination(Path::new("a.hxs"), Some(&out), ext), out);
            assert!(help.contains(&format!(".{ext}")), "{ext} missing from help");
        }
    }

    #[test]
    fn any_other_out_is_a_directory() {
        assert_eq!(
            destination(Path::new("a.hxs"), Some(Path::new("out/fig")), "svg"),
            PathBuf::from("out/fig/a.svg")
        );
    }

    #[test]
    fn normalized_collapses_current_and_parent_components() {
        assert_eq!(
            normalized(Path::new("out/a/.././fig.svg")),
            PathBuf::from("out/fig.svg")
        );
        assert_eq!(
            normalized(Path::new("/../out/fig.svg")),
            PathBuf::from("/out/fig.svg")
        );
    }
}

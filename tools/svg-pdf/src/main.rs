//! One figure, one page, no browser.
//!
//! `tools/svg2pdf.py` prints the SVG through a browser, which is the page a
//! reader sees. This writes the page where no browser exists: a CI runner, a
//! build box, a container. It reads the SVG with `usvg` — the parser resvg
//! walks, so the geometry is the file's rather than a print dialog's — and
//! draws that tree with `krilla`.
//!
//! The page is the size of the figure. One SVG user unit is a CSS pixel at
//! 96 dpi and a point is a sixtieth of an inch, so a canvas of 640×400 becomes
//! a page of 480×300 pt, the numbers `paper.py` asks CSS for. A print dialog
//! rounds those to its own grid; a canvas of 319.62 units came back from one as
//! 240 pt where 239.72 was meant. Here it stays 239.72.
//!
//!     svgpdf figures/tree.svg out/tree.pdf
//!
//! Fonts come from the machine, as they do for resvg. A family the database
//! does not have is reported and the run fails, because a page whose labels are
//! gone still looks like a page.

use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use krilla::Document;
use krilla::geom::Size;
use krilla::page::PageSettings;
use krilla_svg::{SurfaceExt, SvgSettings};

/// Points per SVG user unit: 72 to the inch, 96 units to the inch.
const PT_PER_UNIT: f64 = 72.0 / 96.0;

/// Exit codes, so a caller can tell "no such file" from "no such face".
const BAD_INPUT: u8 = 1;
const BAD_USAGE: u8 = 2;
const NO_FACE: u8 = 3;

/// The head of the line `usvg` writes when a family is missing altogether.
const NO_MATCH: &str = "No match for";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("用法：svgpdf 图.svg 图.pdf");
        return ExitCode::from(BAD_USAGE);
    }
    match write_page(&args[1], &args[2]) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => ExitCode::from(code),
    }
}

fn write_page(input: &str, output: &str) -> Result<(), u8> {
    let data = std::fs::read(input).map_err(|e| {
        eprintln!("读不了 {input}：{e}");
        BAD_INPUT
    })?;

    // `usvg` lays text out while it parses, so the face it could not find is
    // known before anything is drawn.
    let _ = log::set_logger(&Listen);
    log::set_max_level(log::LevelFilter::Warn);

    let mut db = usvg::fontdb::Database::new();
    db.load_system_fonts();
    let opts = usvg::Options {
        fontdb: Arc::new(db),
        ..Default::default()
    };
    let tree = usvg::Tree::from_data(&data, &opts).map_err(|e| {
        eprintln!("{input} 解析不了：{e}");
        BAD_INPUT
    })?;

    let said = said_so_far();
    for line in &said {
        eprintln!("{line}");
    }
    if said.iter().any(|line| line.starts_with(NO_MATCH)) {
        eprintln!(
            "这些字族这台机器上找不到，画出来会整段没字。这一页不算出成：\
             用 --engine browser，或给这台机器装字体。"
        );
        return Err(NO_FACE);
    }

    let canvas = tree.size();
    let (w, h) = (
        f64::from(canvas.width()) * PT_PER_UNIT,
        f64::from(canvas.height()) * PT_PER_UNIT,
    );
    let size = Size::from_wh(w as f32, h as f32).ok_or_else(|| {
        eprintln!("{input} 的画布是空尺寸");
        BAD_INPUT
    })?;

    let mut document = Document::new();
    let settings = PageSettings::from_wh(w as f32, h as f32).ok_or_else(|| {
        eprintln!("开不了一页 {w}×{h} pt");
        BAD_INPUT
    })?;
    let mut page = document.start_page_with(settings);
    let mut surface = page.surface();
    // Text stays text: `embed_text` is on by default, and the glyphs it writes
    // are the ones usvg placed, so a run pinned by `textLength` keeps its width.
    if surface
        .draw_svg(&tree, size, SvgSettings::default())
        .is_none()
    {
        eprintln!("{input} 画不进这一页");
        return Err(BAD_INPUT);
    }
    surface.finish();
    page.finish();
    let pdf = document.finish().map_err(|e| {
        eprintln!("PDF 收不了尾：{e}");
        BAD_INPUT
    })?;

    std::fs::write(output, &pdf).map_err(|e| {
        eprintln!("写不了 {output}：{e}");
        BAD_INPUT
    })
}

/// Everything `usvg` has said about faces so far, one line each.
///
/// The same stack is asked for once per run of text, so the same line arrives
/// many times; it is worth saying once.
fn said_so_far() -> Vec<String> {
    let mut lines = SAID.lock().map(|said| said.clone()).unwrap_or_default();
    lines.sort();
    lines.dedup();
    lines
}

/// Where the lines go. `log` writes nowhere until a logger is installed, and a
/// page with its labels missing is the failure this tool must not pass on.
static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Listen;

impl log::Log for Listen {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        if record.level() <= log::Level::Warn
            && let Ok(mut said) = SAID.lock()
        {
            said.push(record.args().to_string());
        }
    }

    fn flush(&self) {}
}

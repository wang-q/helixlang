//! Render a single HelixLang source file directly to PNG.
use clap::Parser;
use helixlang::{Font, Vars, compile_with_font, png, table};
use std::{fs, path::PathBuf};

#[derive(Parser)]
struct Args {
    input: PathBuf,
    #[arg(short, long)]
    output: PathBuf,
    #[arg(long, default_value_t = 2)]
    scale: u32,
    #[arg(long)]
    font: Option<PathBuf>,
    #[arg(long)]
    data: Vec<PathBuf>,
}
fn main() -> Result<(), String> {
    let a = Args::parse();
    if a.output
        .extension()
        .is_none_or(|x| !x.eq_ignore_ascii_case("png"))
        || a.output == a.input
    {
        return Err("Expected a separate .png output file".into());
    }
    let font = a
        .font
        .map(|p| Font::from_bytes(&fs::read(p).map_err(|e| e.to_string())?))
        .transpose()?;
    let mut vars = Vars::new();
    for p in a.data {
        let name = p
            .file_stem()
            .and_then(|v| v.to_str())
            .ok_or("Invalid table name")?
            .to_owned();
        let source = fs::read_to_string(p).map_err(|e| e.to_string())?;
        let rows = table::read(&source).map_err(|e| format!("{e:?}"))?.rows;
        if vars.insert(name, rows).is_some() {
            return Err("Duplicate table name".into());
        }
    }
    let source = fs::read_to_string(a.input).map_err(|e| e.to_string())?;
    let f = compile_with_font(&source, &vars, font.as_ref().unwrap_or(Font::builtin()))
        .map_err(|d| format!("{d:?}"))?;
    fs::write(a.output, png::to_png(&f, a.scale)?).map_err(|e| e.to_string())
}

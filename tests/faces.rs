//! Host and CLI font selection through HXS compilation and figure export.

use helixlang_figure::font as fonts;
#[cfg(feature = "cli")]
use std::fs;

use helixlang::{Cut, Face, Font, Vars, compile_with_font};

fn read(font: &Font) -> Font {
    Font::from_bytes(fonts::bytes(font)).unwrap()
}

fn width(font: &Font, cut: Cut, text: &str) -> f32 {
    Face::Ui.width(font, cut, text, 10.0)
}

#[test]
fn a_figure_lays_a_bold_run_out_in_that_file() {
    let family = read(Font::builtin()).with_bold(read(Font::builtin_italic()));
    let figure = match compile_with_font(
        "draw text([0, 0],\"[abc]{cut=bold}\", size=10);",
        &Vars::new(),
        &family,
    ) {
        Ok(figure) => figure,
        Err(diags) => panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    };
    let (laid_out, _) = figure.size();
    assert!(
        (laid_out - width(&family, Cut::Bold, "abc")).abs() < 0.01,
        "图宽 {laid_out} 应当是粗体文件量出来的"
    );
}

#[test]
#[cfg(feature = "cli")]
fn the_cli_takes_a_face_per_cut() {
    use std::process::Command;

    let dir = std::env::temp_dir().join(format!("hxs-faces-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("建不了临时目录");
    fs::write(
        dir.join("f.hxs"),
        "draw text([0, 0],\"[abc]{cut=bold}\", size=10);",
    )
    .expect("写不了测试文件");
    fs::write(dir.join("plain.ttf"), fonts::bytes(Font::builtin())).unwrap();
    fs::write(dir.join("bold.ttf"), fonts::bytes(Font::builtin_italic())).unwrap();
    let view_box = |extra: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_hxs"))
            .current_dir(&dir)
            .args(extra)
            .args(["f.hxs", "-o", "out.svg"])
            .output()
            .expect("hxs 起不来");
        assert!(out.status.success(), "{out:?}");
        let svg = fs::read_to_string(dir.join("out.svg")).expect("读不了 SVG");
        let start = svg.find("viewBox=\"").expect("SVG 要写 viewBox") + 9;
        let end = svg[start..].find('"').expect("viewBox 要收尾") + start;
        svg[start..end].to_string()
    };
    let plain = view_box(&[]);
    let with_bold = view_box(&["--font", "plain.ttf", "--bold-font", "bold.ttf"]);
    assert_ne!(plain, with_bold, "粗体文件应当改变图的宽度");
    let _ = fs::remove_dir_all(&dir);
}

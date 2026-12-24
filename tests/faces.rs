//! The faces a caller brings for one cut.
//!
//! A CJK family publishes each weight as its own file, so which file plays
//! "bold" or "italic" is the caller's choice. These pin that a run's cut picks
//! the file it was given, that layout measures in it, that `bold-italic` falls
//! back the way the help says, and that the PDF writer embeds the file a bold
//! run was measured in.

use std::fs;

use helixlang::{Cut, Face, Font, Vars, compile_with_font};

fn read(path: &str) -> Font {
    let bytes = fs::read(path).expect("读测试字体");
    Font::from_bytes(&bytes).expect("测试字体应当能读")
}

fn width(font: &Font, cut: Cut, text: &str) -> f32 {
    Face::Ui.width(font, cut, text, 10.0)
}

#[test]
fn a_bold_run_is_measured_in_the_file_the_caller_gave() {
    let plain = read("assets/fonts/NotoSansSC-ascii.ttf");
    let bold = read("assets/fonts/Arimo-ascii-italic.ttf");
    let family = plain.clone().with_bold(bold.clone());

    assert_eq!(
        width(&family, Cut::Bold, "abc"),
        width(&bold, Cut::Plain, "abc")
    );
    assert_ne!(
        width(&family, Cut::Bold, "abc"),
        width(&plain, Cut::Bold, "abc"),
        "给了粗体文件，就不该再量内置的粗体"
    );
}

#[test]
fn a_leaning_run_uses_the_italic_file_and_bold_italic_prefers_it() {
    let plain = read("assets/fonts/NotoSansSC-ascii.ttf");
    let bold = read("assets/fonts/Arimo-ascii-italic.ttf");
    let italic = read("assets/fonts/Tinos-ascii-italic.ttf");
    let family = plain.with_bold(bold.clone()).with_italic(italic.clone());

    assert_eq!(
        width(&family, Cut::Italic, "abc"),
        width(&italic, Cut::Plain, "abc")
    );
    assert_eq!(
        width(&family, Cut::BoldItalic, "abc"),
        width(&italic, Cut::Plain, "abc"),
        "粗斜体没有第四份文件，先落到斜体"
    );

    let upright_bold = bold.clone();
    let only_bold =
        read("assets/fonts/NotoSansSC-ascii.ttf").with_bold(upright_bold.clone());
    assert_eq!(
        width(&only_bold, Cut::BoldItalic, "abc"),
        width(&upright_bold, Cut::Plain, "abc"),
        "没有斜体文件时，粗斜体落到粗体"
    );
}

#[test]
fn a_figure_lays_a_bold_run_out_in_that_file() {
    let family = read("assets/fonts/NotoSansSC-ascii.ttf")
        .with_bold(read("assets/fonts/Arimo-ascii-italic.ttf"));
    let figure = match compile_with_font(
        "draw text([0, 0],\"[abc]{cut=bold}\") | size(10);",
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
fn the_pdf_writer_embeds_the_bold_file() {
    // The CFF fixture carries only `Helo`; a bold run with an `x` has no glyph
    // if, and only if, the writer reached for that file.
    let family = read("assets/fonts/NotoSansSC-ascii.ttf")
        .with_bold(read("tests/fixtures/cff-subset.otf"));
    let figure = match compile_with_font(
        "draw text([0, 0],\"[x]{cut=bold}\") | size(10);",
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
    let error = helixlang::pdf::to_pdf(&figure).expect_err("粗体文件里没有 x");
    assert!(error.contains("bold face"), "{error}");
}

#[test]
fn the_svg_names_the_face_and_its_slant() {
    let family = read("assets/fonts/NotoSansSC-ascii.ttf")
        .with_bold(read("assets/fonts/Arimo-ascii-italic.ttf"));
    let figure = match compile_with_font(
        "draw text([0, 0],\"[abc]{cut=bold}\");",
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
    let svg = helixlang::svg::to_svg(&figure);
    assert!(
        svg.contains("font-family=\"Arimo, "),
        "预览该先请粗体文件自己的 family：{svg}"
    );
    assert!(
        svg.contains("font-style=\"italic\""),
        "文件自己带斜度，预览该说斜体：{svg}"
    );
}

#[test]
fn the_svg_writes_the_weight_the_file_carries() {
    let family = read("assets/fonts/NotoSansSC-ascii.ttf")
        .with_bold(read("assets/fonts/NotoSansSC-ascii-bold.ttf"));
    let figure = match compile_with_font(
        "draw text([0, 0],\"[abc]{cut=bold}\");",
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
    let svg = helixlang::svg::to_svg(&figure);
    assert!(
        svg.contains("font-weight=\"700\""),
        "粗体文件写了 700，预览该照写：{svg}"
    );
}

#[test]
fn a_mono_run_keeps_the_mono_stack() {
    let family = read("assets/fonts/NotoSansSC-ascii.ttf")
        .with_bold(read("assets/fonts/Arimo-ascii-italic.ttf"));
    let figure = match compile_with_font(
        "draw text([0, 0],\"[abc]{cut=bold}\") | face('mono') | size(10);",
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
    let svg = helixlang::svg::to_svg(&figure);
    assert!(
        !svg.contains("font-family=\"Arimo"),
        "等宽文本走等宽栈，不该请那份粗体文件：{svg}"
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
        "draw text([0, 0],\"[abc]{cut=bold}\") | size(10);",
    )
    .expect("写不了测试文件");
    let base = env!("CARGO_MANIFEST_DIR");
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
    let with_bold = view_box(&[
        "--font",
        &format!("{base}/assets/fonts/NotoSansSC-ascii.ttf"),
        "--bold-font",
        &format!("{base}/assets/fonts/Arimo-ascii-italic.ttf"),
    ]);
    assert_ne!(plain, with_bold, "粗体文件应当改变图的宽度");
    let _ = fs::remove_dir_all(&dir);
}

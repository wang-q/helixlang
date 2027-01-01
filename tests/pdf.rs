//! PDF export of compiled HXS figures, with byte comparisons for the reference pages.

use std::fs;

use helixlang::{Figure, compile, pdf};

fn figure(src: &str) -> Figure {
    match compile(src) {
        Ok(figure) => figure,
        Err(diags) => panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

#[test]
fn the_faces_a_page_used_are_inside_it() {
    let src = fs::read_to_string("figures/tree.hxs").expect("读 figures/tree.hxs");
    let out = pdf::to_pdf(&figure(&src)).expect("树应当能出 PDF");
    let text = String::from_utf8_lossy(&out);
    assert!(text.contains("/FontFile2"), "字体文件应当嵌进 PDF");
    assert!(text.contains("/ToUnicode"), "字要能选、能搜");
    assert!(text.contains("/Identity-H"), "字形应当按 ID 命名");
    assert!(out.len() > 4096, "一份有字的 PDF 不会只有这么点字节");
}

#[test]
fn a_minimal_page_matches_its_golden_file() {
    let src = r#"draw line([10, 10],[110, 10], width=2);
draw rect([10, 20],[60, 40], fill='accent');
draw text([10, 60],"Hi", size=12);
"#;
    let out = pdf::to_pdf(&figure(src)).expect("PDF 应当能写出");
    let golden = fs::read("tests/golden/pdf/minimal.pdf").expect("读金样");
    assert!(
        out == golden,
        "PDF 与金样不一样：金样 {} 字节，这次 {} 字节",
        golden.len(),
        out.len()
    );
}

#[test]
fn patterns_match_their_golden_file() {
    let src = r#"draw rect([10, 10],[110, 70], fill='bg');
draw rect([20, 20],[60, 60], pattern=['dots','warm']);
draw rect([70, 20],[110, 60], pattern='bricks');
"#;
    let out = pdf::to_pdf(&figure(src)).expect("PDF 应当能写出");
    let golden = fs::read("tests/golden/pdf/patterns.pdf").expect("读金样");
    assert!(
        out == golden,
        "PDF 与金样不一样：金样 {} 字节，这次 {} 字节",
        golden.len(),
        out.len()
    );
}

#[test]
fn gradients_match_their_golden_file() {
    let src = r#"draw rect([10, 10],[110, 70], fill='bg');
draw rect([20, 20],[60, 60], shading='axis', fill=['text_dim','neutral']);
draw rect([70, 20],[110, 60], shading='radial', fill=['accent','bg']);
"#;
    let out = pdf::to_pdf(&figure(src)).expect("PDF 应当能写出");
    let golden = fs::read("tests/golden/pdf/shades.pdf").expect("读金样");
    assert!(
        out == golden,
        "PDF 与金样不一样：金样 {} 字节，这次 {} 字节",
        golden.len(),
        out.len()
    );
}

#[test]
fn compound_shadows_preserve_evenodd_holes() {
    let fig = figure(
        "draw paths(fill='accent', fillrule='evenodd', shadow=true) { draw circle([0,0],20); draw circle([0,0],10); };",
    );
    assert_eq!(fig.items.len(), 2);
    for item in &fig.items {
        assert_eq!(
            item.style().unwrap().fillrule,
            helixlang::ir::FillRule::EvenOdd
        );
    }
    let svg = helixlang::svg::to_svg(&fig);
    assert_eq!(svg.matches("fill-rule=\"evenodd\"").count(), 2);
    let out = pdf::to_pdf(&fig).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out)
            .lines()
            .filter(|line| *line == "f*")
            .count(),
        2
    );
}

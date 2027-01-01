//! PDF export of compiled HXS figures, with byte comparisons for the reference pages.

use std::fs;

use helixlang::ir::{Item, MathDraw};
use helixlang::{Anchor, Bounds, Figure, P, Rgba, compile, pdf};

const PT: f32 = 72.0 / 2.54 / 60.0;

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

fn bytes(src: &str) -> Vec<u8> {
    pdf::to_pdf(&figure(src)).expect("PDF 应当能写出")
}

/// The four numbers of the page's `/MediaBox`, in points.
fn media_box(pdf: &[u8]) -> Vec<f32> {
    let text = String::from_utf8_lossy(pdf);
    let start = text.find("/MediaBox").expect("页面要有 /MediaBox");
    let rest = &text[start..];
    let open = rest.find('[').expect("/MediaBox 后面是数组") + 1;
    let close = rest[open..].find(']').expect("/MediaBox 要收尾") + open;
    rest[open..close]
        .split_whitespace()
        .map(|v| v.parse().expect("MediaBox 里只有数"))
        .collect()
}

#[test]
fn a_page_has_a_header_and_an_end() {
    let out = bytes(r#"draw line([10, 10],[110, 10], width=2);"#);
    assert!(out.starts_with(b"%PDF-"), "{:?}", &out[..8]);
    assert!(out.windows(5).any(|w| w == b"%%EOF"), "PDF 要以 %%EOF 收尾");
}

#[test]
fn the_same_figure_comes_out_twice_the_same() {
    let src = r#"draw rect([10, 10],[60, 40], fill='accent'); draw text([10, 60],"Hi", size=12);"#;
    assert_eq!(bytes(src), bytes(src), "同一份 IR 两次写出的字节要一样");
}

#[test]
fn the_page_is_as_big_as_the_picture() {
    let src = r#"draw line([10, 10],[110, 10], width=2);"#;
    let figure = figure(src);
    let (width, height) = figure.size();
    let box_ = media_box(&pdf::to_pdf(&figure).expect("PDF 应当能写出"));
    assert_eq!(box_.len(), 4, "{box_:?}");
    assert!((box_[2] - width * PT).abs() < 0.01, "宽：{box_:?}");
    assert!((box_[3] - height * PT).abs() < 0.01, "高：{box_:?}");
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
fn a_translucent_gradient_gets_a_soft_mask() {
    let out =
        bytes(r#"draw rect([0, 0],[10, 10], shading='axis', fill=['accent','track']);"#);
    let text = String::from_utf8_lossy(&out);
    assert!(text.contains("/SMask"), "端点 alpha 要落成软蒙版：{text}");
    assert!(text.contains("/Luminosity"), "灰度图当透明度：{text}");
    assert!(text.contains("/DeviceGray"), "蒙版是灰度的：{text}");
}

#[test]
fn a_mask_does_not_outlive_its_item() {
    let out = bytes(
        r#"draw rect([0, 0],[20, 20], fill='accent', shadow=true);
draw rect([30, 0],[50, 20], fill='accent');"#,
    );
    let text = String::from_utf8_lossy(&out);
    assert!(
        text.contains("/SMask /None"),
        "蒙版后的状态要把它摘掉，否则下一句还戴着：{text}"
    );
}

#[test]
fn nested_clip_and_fading_restore_alpha_state_before_the_next_item() {
    let out = bytes(
        r#"draw rect([0, 0],[100, 100], name='window', stroke='none', fill='none');
draw group(clip='window') {
    draw rect([10, 10],[30, 30], fill='accent', fading='south');
    draw rect([40, 10],[60, 30], fill=alpha('warm',0.5));
}
draw rect([70, 10],[90, 30], fill=alpha('miss',0.25));"#,
    );
    let text = String::from_utf8_lossy(&out);
    assert!(
        text.contains("/SMask /None"),
        "淡出退出与裁切组退出后都要移除遮罩：{text}"
    );
    let plain_alpha = text
        .find("/ca 0.5")
        .expect("组内普通半透明图元要恢复 fill alpha");
    let outer_alpha = text
        .find("/ca 0.25")
        .expect("裁切组外普通图元要设置自己的 fill alpha");
    assert!(
        plain_alpha < outer_alpha,
        "应先恢复组内状态再写组外：{text}"
    );
    assert!(text[plain_alpha..outer_alpha].contains("/SMask /None"));
}

#[test]
fn a_fade_fill_gets_a_soft_mask() {
    let out = bytes(r#"draw rect([0, 0],[20, 20], fill='accent', shadow=true);"#);
    let text = String::from_utf8_lossy(&out);
    assert!(text.contains("/SMask"), "影子的淡出要落成软蒙版：{text}");
    assert!(text.contains("/Luminosity"), "{text}");
}

#[test]
fn fading_gets_a_soft_mask() {
    let out = bytes(r#"draw rect([0, 0],[40, 20], fill='accent', fading='south');"#);
    let text = String::from_utf8_lossy(&out);
    assert!(text.contains("/SMask"), "`fading` 要落成软蒙版：{text}");
    assert!(text.contains("/Group"), "蒙版是一张 form：{text}");
}

#[test]
fn a_ball_is_five_stops() {
    let out = bytes(r#"draw circle([10, 10],10, shading='ball', fill='accent');"#);
    let text = String::from_utf8_lossy(&out);
    assert!(
        text.contains("/FunctionType 3"),
        "五站要拼成一条函数：{text}"
    );
    assert_eq!(
        text.matches("/FunctionType 2").count(),
        4,
        "四段线性、一条拼接：{text}"
    );
    assert!(text.contains("/ShadingType 3"), "球面是径向坡：{text}");
}

#[test]
fn a_pattern_is_a_tiling_pattern() {
    let out = bytes(r#"draw rect([10, 10],[70, 70], pattern=['dots','warm']);"#);
    let text = String::from_utf8_lossy(&out);
    assert!(text.contains("/PatternType 1"), "面要落成瓦片：{text}");
    assert!(text.contains("/PaintType 1"), "瓦片画自己的墨：{text}");
    assert!(text.contains("/TilingType 1"), "{text}");
    assert!(text.contains("/BBox [0 0 6.326277 6.326277]"), "{text}");
    assert!(text.contains("/XStep 6.326277"), "{text}");
    assert!(
        text.contains("/Pattern cs"),
        "填之前要切到图案色空间：{text}"
    );
    assert!(text.contains("/P1 scn"), "{text}");
}

#[test]
fn all_five_tiles_are_written() {
    let out = bytes(
        r#"draw rect([0, 0],[60, 60], pattern='dots');
draw rect([70, 0],[130, 60], pattern='fivepointed-stars');
draw rect([140, 0],[200, 60], pattern='bricks');
draw rect([0, 70],[200, 90], pattern='horizontal-lines-light-blue');
draw rect([0, 100],[60, 160], pattern='crosshatch-dots-light-steel-blue');"#,
    );
    let text = String::from_utf8_lossy(&out);
    assert_eq!(
        text.matches("/PatternType 1").count(),
        5,
        "五种瓦片都要写出来：{text}"
    );
}

#[test]
fn a_pattern_can_carry_a_fading_mask() {
    let out = bytes(r#"draw rect([0, 0],[60, 60], pattern='dots', fading='east');"#);
    let text = String::from_utf8_lossy(&out);
    assert!(text.contains("/PatternType 1"), "{text}");
    assert!(text.contains("/SMask"), "`fading` 仍要落成软蒙版：{text}");
}

#[test]
fn a_fading_mask_multiplies_with_a_gradient_alpha() {
    let out = bytes(
        r#"draw rect([0, 0],[60, 40], shading='axis', fill=['accent','track'], fading='south');"#,
    );
    let text = String::from_utf8_lossy(&out);
    assert_eq!(
        text.matches("/SMask").count(),
        2,
        "填充自己的坡与 `fading` 各一张：{text}"
    );
    assert!(
        text.contains("/I true"),
        "两张掩膜靠一张隔离的组相乘：{text}"
    );
    assert!(text.contains("/Subtype /Form"), "{text}");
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
fn compound_paths_preserve_pen_lifts_and_individual_closure() {
    let out = bytes(
        "draw paths(fill='accent', stroke='text') { draw line([0,0],[10,0],[0,10]); draw line([100,100],[110,100],[100,110], close=true); };",
    );
    let text = String::from_utf8_lossy(&out);
    assert_eq!(text.lines().filter(|line| line.ends_with(" m")).count(), 2);
    assert_eq!(text.lines().filter(|line| *line == "h").count(), 1);
    assert_eq!(text.lines().filter(|line| *line == "B").count(), 1);
}

#[test]
fn compound_path_pen_lifts_survive_fill_effects_and_clipping() {
    let body = "draw line([0,0],[10,0],[0,10]); draw line([100,100],[110,100],[100,110], close=true);";
    for style in [
        "| with(fill=['accent','bg'], stroke='none')",
        "| with(pattern='dots', stroke='none')",
        "| with(fill='accent', fading='east', stroke='none')",
        "| with(fill=[alpha('accent',0.5),alpha('bg',0.8)], fading='east', stroke='none')",
    ] {
        let out = bytes(&format!("draw paths() {style} {{ {body} }};"));
        let text = String::from_utf8_lossy(&out);
        assert!(text.lines().any(|line| line == "100 100 m"), "{style}");
    }
    let mut clipped = figure(&format!(
        "draw paths(fill='accent', fillrule='evenodd') {{ {body} }};"
    ));
    let region = clipped.items.remove(0);
    clipped.items = vec![Item::Clip {
        region: Box::new(region),
        items: figure("draw rect([0,0],[120,120], fill='accent');").items,
    }];
    let out = pdf::to_pdf(&clipped).unwrap();
    let text = String::from_utf8_lossy(&out);
    assert!(text.lines().any(|line| line == "100 100 m"));
    assert!(text.lines().any(|line| line == "W*"));
}

#[test]
fn compound_double_dashes_keep_boundaries_in_both_strokes() {
    let out = bytes(
        "draw paths(stroke='accent', double=['bg',2], dash=[[8,4],3]) { draw line([0,0],[10,0],[0,10]); draw line([100,100],[110,100],[100,110], close=true); };",
    );
    let text = String::from_utf8_lossy(&out);
    assert_eq!(text.lines().filter(|line| line.ends_with(" m")).count(), 4);
    assert_eq!(text.lines().filter(|line| *line == "h").count(), 2);
    assert_eq!(text.lines().filter(|line| *line == "S").count(), 2);
    assert_eq!(text.lines().filter(|line| *line == "[8 4] 3 d").count(), 2);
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

#[test]
fn math_outline_closes_contours_and_resets_the_current_point() {
    let fig = helixlang::Figure {
        bounds: Bounds {
            min: P::new(0.0, 0.0),
            max: P::new(20.0, 20.0),
        },
        items: vec![Item::Math {
            rotate: 0.0,
            pos: P::new(0.0, 0.0),
            anchor: Anchor::West,
            latex: String::new(),
            size: 16.0,
            color: Rgba::rgb(1.0, 1.0, 1.0),
            style: helixlang::MathStyle::Display,
            metrics: helixlang::MathBox {
                width: 20.0,
                ascent: 20.0,
                descent: 0.0,
            },
            parts: helixlang::ir::MathLayout {
                width: 1.25,
                height: 1.25,
                depth: 0.,
                baseline: 1.25,
                axis: 0.25,
                items: vec![MathDraw::Path {
                    x: 0.,
                    y: 1.25,
                    commands: vec![
                        helixlang::ir::MathPath::MoveTo { x: 0., y: 0. },
                        helixlang::ir::MathPath::LineTo { x: 0.625, y: 0. },
                        helixlang::ir::MathPath::LineTo {
                            x: 0.625,
                            y: -0.625,
                        },
                        helixlang::ir::MathPath::Close,
                        helixlang::ir::MathPath::LineTo { x: 0.0625, y: 0. },
                        helixlang::ir::MathPath::LineTo { x: 0., y: 0. },
                    ],
                    fill: false,
                    color: Rgba::rgb(1.0, 1.0, 1.0),
                }],
            },
        }],
        ..helixlang::Figure::default()
    };
    let output = pdf::to_pdf(&fig).expect("PDF 应当写出");
    let content = String::from_utf8_lossy(&output);
    assert!(
        content.contains("\nh\n1 0 l\n"),
        "闭合后从轮廓起点续画：{content}"
    );
}

#[test]
fn repeated_formula_faces_share_subsets_and_keep_first_use_order() {
    let source = "draw math([0,0],'xxx+1');
                  draw text([0,20],'x');
                  draw math([0,40],'x+111');";
    let pdf = bytes(source);
    assert_eq!(pdf, bytes(source));
    let text = String::from_utf8_lossy(&pdf);
    assert_eq!(text.matches("/Subtype /Type0").count(), 3);
    let mut faces: Vec<_> = text
        .lines()
        .filter(|line| line.ends_with(" Tf"))
        .map(|line| line.split_whitespace().next().unwrap())
        .collect();
    faces.dedup();
    assert_eq!(faces, ["/F1", "/F2", "/F3", "/F1", "/F2"]);
}

#[test]
fn mathematical_letters_and_digits_keep_their_unicode_in_pdf() {
    let mut fig = figure("draw math([0,0],'𝐀+𝑥+𝟶+ℝ');");
    let Item::Math { latex, .. } = &mut fig.items[0] else {
        panic!()
    };
    latex.clear();
    let pdf = pdf::to_pdf(&fig).unwrap();
    let text = String::from_utf8_lossy(&pdf);
    for code in ["D835DC00", "D835DC65", "D835DFF6", "211D"] {
        assert!(
            text.contains(&format!("> <{code}>")),
            "missing Unicode mapping for {code}"
        );
    }
    assert!(!text.contains("/ActualText"));
}

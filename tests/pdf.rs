//! The PDF writer: a page that stands on its own.
//!
//! The golden file pins the bytes. These pin what a page has to keep: a header
//! and an end, the same bytes from the same figure twice, a box the size of the
//! picture, the faces it used carried inside the file, and an error instead of a
//! silent gap when a face has no glyph for a character.

use helixlang_figure::font as fonts;
use std::fs;

use helixlang::ir::{Item, MathDraw};
use helixlang::{
    Anchor, Bounds, Cut, Face, Figure, Font, P, Paint, Rgba, Style, Vars, compile,
    compile_with_font, pdf,
};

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

/// The `/Length1` of the embedded font stream.
fn font_stream_length(pdf: &[u8]) -> usize {
    let text = String::from_utf8_lossy(pdf);
    let start = text.find("/Length1").expect("字体流要有 /Length1") + "/Length1".len();
    let digits: String = text[start..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().expect("/Length1 后面是数")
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

/// The number in one `name="…"` attribute of an SVG line.
fn attr(line: &str, name: &str) -> f32 {
    let start = line
        .find(&format!("{name}=\""))
        .unwrap_or_else(|| panic!("这一行没有 {name}：{line}"))
        + name.len()
        + 2;
    let rest = &line[start..];
    let end = rest.find('"').expect("属性要收尾");
    rest[..end].parse().expect("属性里是数")
}

#[test]
fn a_turned_run_lands_where_the_svg_puts_it() {
    // The two writers rotate about the middle of the run's own box. The PDF
    // used to turn the frame at the baseline origin and then add that origin
    // again, which moved a turned run by `(I - R)b`; the pivot also took the
    // figure font's box for every face.
    for target in [None, Some(120.0)] {
        for src in [
            r#"draw text([30, 30],"abc", size=10, rotate=30);"#,
            r#"draw text([30, 30],"abc", size=10, rotate=30, face='mono');"#,
            r#"draw text([30, 30],"abc", size=10, rotate=30, face='serif');"#,
        ] {
            let mut figure = figure(src);
            if let Item::Text { text_length, .. } = &mut figure.items[0] {
                *text_length = target;
            }
            let out = pdf::to_pdf(&figure).expect("PDF 应当能写出");
            let text = String::from_utf8_lossy(&out);
            let end = text.find(" Tm").expect("文字要有 Tm");
            let bt = text[..end].rfind("BT").expect("文字要有 BT") + 2;
            let nums: Vec<f32> = text[bt..end]
                .split_whitespace()
                .filter_map(|v| v.parse().ok())
                .collect();
            let tm = &nums[nums.len() - 6..];

            let svg = helixlang::svg::to_svg(&figure);
            let line = svg
                .lines()
                .find(|line| line.starts_with("<text"))
                .expect("SVG 里要有一行字");
            let (x, y) = (attr(line, "x"), attr(line, "y"));
            let turn = line.find("rotate(").expect("SVG 要写 rotate") + "rotate(".len();
            let rest = &line[turn..];
            let close = rest.find(')').expect("rotate 要收尾");
            let v: Vec<f32> = rest[..close]
                .split_whitespace()
                .map(|v| v.parse().expect("rotate 里是数"))
                .collect();
            let (angle, cx, cy) = (v[0], v[1], v[2]);
            if let Some(width) = target {
                assert!((cx - x - width / 2.0).abs() < 1e-3, "{line}");
            }
            let rad = angle.to_radians();
            let (dx, dy) = (x - cx, y - cy);
            let (sx, sy) = (
                cx + dx * rad.cos() - dy * rad.sin(),
                cy + dx * rad.sin() + dy * rad.cos(),
            );
            assert!(
                (tm[4] - sx).abs() < 0.05 && (tm[5] + sy).abs() < 0.05,
                "{src}: PDF 的起点 ({}, {})，SVG 算出来 ({}, {})",
                tm[4],
                tm[5],
                sx,
                -sy
            );
        }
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
fn empty_text_does_not_create_a_font_subset() {
    let figure = Figure {
        bounds: Bounds {
            min: P::new(0.0, 0.0),
            max: P::new(20.0, 20.0),
        },
        items: vec![Item::Text {
            pos: P::new(10.0, 10.0),
            anchor: Anchor::West,
            text: String::new(),
            size: 12.0,
            color: Rgba::rgb(0.0, 0.0, 0.0),
            face: Face::Ui,
            cut: Cut::Plain,
            rotate: 0.0,
            text_length: None,
        }],
        ..Figure::default()
    };
    let out = pdf::to_pdf(&figure).expect("空字串不应需要字体或字形");
    let text = String::from_utf8_lossy(&out);
    assert!(!text.contains("/Type0"), "空文字不应创建字体对象");
    assert!(!text.contains("/FontFile"), "空文字不应嵌入字体");
    assert!(!text.contains("/ToUnicode"), "空文字没有字符映射");
}

#[test]
fn a_font_is_subset_to_the_glyphs_a_page_uses() {
    let bytes = fonts::bytes(Font::builtin());
    let font = Font::from_bytes(bytes).expect("测试字体应当能读");
    let src = r#"draw text([10, 10],"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789", size=12);"#;
    let figure = match compile_with_font(src, &Vars::new(), &font) {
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
    let out = pdf::to_pdf(&figure).expect("PDF 应当能写出");
    let length = font_stream_length(&out);
    assert!(
        length * 2 < bytes.len(),
        "子集应当比原字体小一半以上：原 {} 字节，子集 {length} 字节",
        bytes.len()
    );
    let text = String::from_utf8_lossy(&out);
    assert!(text.contains("/ToUnicode"), "子集也要能取字：{text}");
    assert!(text.contains("/Identity-H"), "CID 仍是新 GID：{text}");
}

#[test]
fn a_cff_font_is_embedded_as_cid_type0() {
    let bytes = fs::read("tests/fixtures/cff-subset.otf").expect("读 CFF 测试字体");
    let font = Font::from_bytes(&bytes).expect("CFF 测试字体应当能读");
    let src = r#"draw text([10, 20],"Hello", size=12);"#;
    let figure = match compile_with_font(src, &Vars::new(), &font) {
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
    let out = pdf::to_pdf(&figure).expect("CFF 字体应当能嵌进 PDF");
    let text = String::from_utf8_lossy(&out);
    assert!(
        text.contains("/CIDFontType0"),
        "CFF 走 CIDFontType0：{text}"
    );
    assert!(text.contains("/CIDFontType0C"), "字体流是裸 CFF 表：{text}");
    assert!(
        text.contains("/FontFile3"),
        "CFF 的字体流叫 FontFile3：{text}"
    );
    assert!(!text.contains("/CIDFontType2"), "CFF 不该再写成 TrueType");
}

/// The `/Tc` the page sets before its text, if it sets one.
fn char_spacing(pdf: &str) -> Option<f32> {
    let at = pdf.find(" Tc")?;
    let start = pdf[..at]
        .rfind(char::is_whitespace)
        .map(|index| index + 1)
        .unwrap_or(0);
    pdf[start..at].parse().ok()
}

#[test]
fn text_length_sets_character_spacing() {
    let bytes = fonts::bytes(Font::builtin());
    let font = Font::from_bytes(bytes).expect("测试字体应当能读");
    let src = r#"draw text([10, 20],"Hello", size=12);"#;
    let mut figure = match compile_with_font(src, &Vars::new(), &font) {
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
    match figure.items.first_mut().expect("图里要有一条字") {
        Item::Text { text_length, .. } => *text_length = Some(120.0),
        other => panic!("第一条不是字：{other:?}"),
    }
    let out = pdf::to_pdf(&figure).expect("PDF 应当能写出");
    let text = String::from_utf8_lossy(&out);
    let spacing = char_spacing(&text).expect("字距要落成 Tc");
    // Five characters, four gaps: the SVG writer's `lengthAdjust="spacing"`
    // spreads the difference between characters, not over all five.
    let expected = (120.0 - font.width("Hello", 12.0)) / 4.0;
    assert!(
        (spacing - expected).abs() < 1e-3,
        "五字四空：期望 {expected}，写出 {spacing}"
    );
}

#[test]
fn a_mono_line_with_a_chinese_character_is_an_error() {
    let error =
        pdf::to_pdf(&figure(r#"draw text([10, 20],"字", face='mono');"#)).unwrap_err();
    assert!(error.contains("monospace font"), "{error}");
    assert!(error.contains('字'), "{error}");
}

#[test]
fn a_character_the_face_does_not_have_is_an_error() {
    let error = pdf::to_pdf(&figure(r#"draw text([10, 20],"字");"#)).unwrap_err();
    assert!(error.contains("has no glyph for"), "{error}");
    assert!(error.contains('字'), "{error}");
}

#[test]
fn a_non_finite_font_size_is_rejected_even_when_it_is_nonpositive() {
    let figure = Figure {
        bounds: Bounds {
            min: P::new(0.0, 0.0),
            max: P::new(10.0, 10.0),
        },
        items: vec![Item::Text {
            pos: P::new(1.0, 1.0),
            anchor: Anchor::West,
            text: "x".into(),
            size: f32::NEG_INFINITY,
            color: Rgba::rgb(0.0, 0.0, 0.0),
            face: Face::Ui,
            cut: Cut::Plain,
            rotate: 0.0,
            text_length: None,
        }],
        ..Figure::default()
    };
    let error = pdf::to_pdf(&figure).unwrap_err();
    assert!(error.contains("contains a non-finite number"), "{error}");
}

#[test]
fn a_non_finite_gradient_alpha_is_rejected() {
    let figure = Figure {
        bounds: Bounds {
            min: P::new(0.0, 0.0),
            max: P::new(10.0, 10.0),
        },
        items: vec![Item::Rect {
            min: P::new(0.0, 0.0),
            max: P::new(10.0, 10.0),
            radius: 0.0,
            style: Style {
                fill: Some(Paint::Shade {
                    top: Rgba::rgb(1.0, 0.0, 0.0),
                    bottom: Rgba::with_alpha(0.0, 0.0, 1.0, f32::NAN),
                    angle: 0.0,
                }),
                ..Style::default()
            },
        }],
        ..Figure::default()
    };
    let error = pdf::to_pdf(&figure).unwrap_err();
    assert!(error.contains("contains a non-finite number"), "{error}");
}

#[test]
fn non_finite_ir_coordinates_and_math_colours_are_rejected() {
    let mut line_figure = figure("draw line([0,0],[10,10]);");
    let Item::Line { pts, .. } = &mut line_figure.items[0] else {
        panic!("没有路径");
    };
    pts[1].x = f32::NAN;
    let error = pdf::to_pdf(&line_figure).unwrap_err();
    assert!(error.contains("contains a non-finite number"), "{error}");

    let mut figure = figure(r#"draw math([0,0],"x");"#);
    let Item::Math { parts, .. } = &mut figure.items[0] else {
        panic!("没有公式");
    };
    let MathDraw::Glyph { color, .. } = parts
        .items
        .iter_mut()
        .find(|part| matches!(part, MathDraw::Glyph { .. }))
        .expect("公式有字形")
    else {
        unreachable!();
    };
    color.a = f32::NAN;
    let error = pdf::to_pdf(&figure).unwrap_err();
    assert!(error.contains("contains a non-finite number"), "{error}");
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
fn text_length_keeps_the_written_anchor_when_spacing_changes() {
    for (anchor, start) in [("base_west", 150.0), ("base", 90.0), ("base_east", 30.0)] {
        let mut fig = figure(&format!(
            "page options(bbox=[[0,0],[300,200]]); draw text([150,100],\"Hello\", size=12, anchor='{anchor}');"
        ));
        let Item::Text { text_length, .. } = &mut fig.items[0] else {
            panic!("没有文字");
        };
        *text_length = Some(120.0);
        let out = pdf::to_pdf(&fig).unwrap();
        let text = String::from_utf8_lossy(&out);
        let end = text.find(" Tm").unwrap();
        let begin = text[..end].rfind("BT").unwrap() + 2;
        let nums: Vec<f32> = text[begin..end]
            .split_whitespace()
            .filter_map(|v| v.parse().ok())
            .collect();
        let x = nums[nums.len() - 2];
        assert!((x - start).abs() < 1e-3, "{anchor}: {x} != {start}");
    }
}

#[test]
fn zero_size_ir_text_does_not_require_missing_glyphs() {
    let mut fig = figure("draw text([0,0],\"字\");");
    let Item::Text { size, .. } = &mut fig.items[0] else {
        panic!("没有文字");
    };
    *size = 0.0;
    pdf::to_pdf(&fig).expect("零字号不应收集字体或检查缺字");
}

#[test]
fn nonpositive_math_glyphs_are_not_collected() {
    let mut fig = figure(r#"draw math([10, 10],"x");"#);
    fn set_glyph_size(fig: &mut Figure, value: f32) {
        let Item::Math { parts, .. } = &mut fig.items[0] else {
            panic!("没有公式");
        };
        let glyph = parts
            .items
            .iter_mut()
            .find(|part| matches!(part, MathDraw::Glyph { .. }))
            .expect("公式要有字形");
        let MathDraw::Glyph { font, scale, .. } = glyph else {
            unreachable!();
        };
        *font = helixlang::MathFont::CjkRegular;
        *scale = value.into();
    }

    set_glyph_size(&mut fig, 0.0);
    pdf::to_pdf(&fig).expect("PDF 跳过零字号字形时也应跳过字体收集");

    set_glyph_size(&mut fig, -1.0);
    pdf::to_pdf(&fig).expect("PDF 跳过负字号字形时也应跳过字体收集");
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

/// Give A and B the same glyph using a small replacement Unicode cmap.
fn font_with_aliased_characters() -> Font {
    let mut bytes = fonts::bytes(Font::builtin()).to_vec();
    let gid = ttf_parser::Face::parse(&bytes, 0)
        .unwrap()
        .glyph_index('A')
        .unwrap()
        .0;
    let tables = u16::from_be_bytes(bytes[4..6].try_into().unwrap()) as usize;
    let record = (0..tables)
        .map(|i| 12 + i * 16)
        .find(|at| &bytes[*at..*at + 4] == b"cmap")
        .unwrap();
    let offset = bytes.len() as u32;
    let mut cmap = vec![0, 0, 0, 1, 0, 3, 0, 10, 0, 0, 0, 12];
    cmap.extend_from_slice(&12u16.to_be_bytes());
    cmap.extend_from_slice(&0u16.to_be_bytes());
    cmap.extend_from_slice(&40u32.to_be_bytes());
    cmap.extend_from_slice(&0u32.to_be_bytes());
    cmap.extend_from_slice(&2u32.to_be_bytes());
    for ch in ['A', 'B'] {
        cmap.extend_from_slice(&(ch as u32).to_be_bytes());
        cmap.extend_from_slice(&(ch as u32).to_be_bytes());
        cmap.extend_from_slice(&u32::from(gid).to_be_bytes());
    }
    bytes[record + 8..record + 12].copy_from_slice(&offset.to_be_bytes());
    bytes[record + 12..record + 16].copy_from_slice(&(cmap.len() as u32).to_be_bytes());
    bytes.extend(cmap);
    Font::from_bytes(&bytes).unwrap()
}

#[test]
fn characters_sharing_a_glyph_remain_drawable_and_distinct_text() {
    let font = font_with_aliased_characters();
    assert!(font.measured('A') && font.measured('B'));
    for (source, replacement) in [
        (r#"draw text([0,0],"AB");"#, "AB"),
        (r#"draw text([0,0],"A"); draw text([20,0],"B");"#, "A"),
        (
            r#"draw text([0,0],"A"); draw text([20,0],"B"); draw text([40,0],"A");"#,
            "B",
        ),
    ] {
        let fig = compile_with_font(source, &Vars::new(), &font).unwrap();
        let out = pdf::to_pdf(&fig).expect("共用字形的两个字符都应可写出");
        let text = String::from_utf8_lossy(&out);
        assert!(
            text.contains(&format!("/ActualText ({replacement})")),
            "原字符需要保留为替换文本"
        );
        assert!(text.contains("BDC") && text.contains("EMC"));
    }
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
fn missing_math_face_and_missing_glyph_have_distinct_errors() {
    for (font, expected) in [
        (
            helixlang::MathFont::CjkRegular,
            "PDF writer: math font `CJK-Regular` not found",
        ),
        (
            helixlang::MathFont::MathItalic,
            "PDF writer: the math font `Math-Italic` has no glyph for `汉` (U+6C49)",
        ),
    ] {
        let mut fig = figure("draw math([0,0],'x');");
        let Item::Math { parts, .. } = &mut fig.items[0] else {
            panic!()
        };
        let MathDraw::Glyph {
            font: id,
            char_code,
            ..
        } = &mut parts.items[0]
        else {
            panic!()
        };
        *id = font;
        *char_code = '汉' as u32;
        assert_eq!(pdf::to_pdf(&fig).unwrap_err(), expected);
    }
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

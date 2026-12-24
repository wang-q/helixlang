//! Drawing-specific arguments use the expression engine's array syntax.

use helixlang::{Item, Paint, compile, execute, expr::Value, svg::to_svg};

fn svg(source: &str) -> String {
    to_svg(&compile(source).unwrap_or_else(|d| panic!("{source}: {d:?}")))
}

#[test]
fn gradients_and_alpha_use_computed_colors_without_rounding_opacity() {
    let code = r##"
        0.45 as @a;
        alpha("warm", @a) as @warm;
        [@warm,mix(alpha("#000000",1),"#ffffff",1)] as @stops;
        draw rect([0,0],[40,10]) | fill(@stops);
        @warm
    "##;
    let run = execute(code).unwrap();
    let Some(Value::List(parts)) = run.result else {
        panic!()
    };
    let Item::Rect { style, .. } = &run.figure.items[0] else {
        panic!()
    };
    let Some(Paint::Shade { top, bottom, .. }) = style.fill else {
        panic!()
    };
    assert_eq!(parts.len(), 4);
    assert_eq!(top.a, 0.45);
    assert_eq!(bottom.hex(), "#ffffff");
    assert_eq!(
        svg(code),
        svg("draw rect([0,0],[40,10]) | fill([alpha('warm',0.45),'#ffffff']);")
    );
    assert_eq!(
        svg("draw line([0,0],[2,0]) | stroke(alpha('warm',0.5));"),
        svg("draw line([0,0],[2,0]) | stroke('warm') | opacity(0.5);")
    );
}

#[test]
fn annotation_arrays_and_option_groups_agree_on_position_and_text() {
    for key in ["label", "labelmath", "pin", "pinmath"] {
        let shape = "draw circle([0,0],12)";
        let simple = format!("{shape} | {key}(['east','A']);");
        assert_eq!(
            svg(&simple),
            svg(&format!(
                "{shape} | {key}(options() | position('east') | text('A'));"
            ))
        );
        assert_eq!(
            svg(&format!("{shape} | {key}('A');")),
            svg(&format!("{shape} | {key}(options() | text('A'));"))
        );
        let record = "[['angle',30],['text','A']] as @r;";
        let array =
            format!("{record} [@r:angle,@r:text] as @mark; {shape} | {key}(@mark);");
        let grouped = format!(
            "{record} {shape} | {key}(options() | text(@r:text) | position(@r:angle));"
        );
        assert_eq!(svg(&array), svg(&grouped));
    }
    assert!(svg("draw circle([0,0],10) | pin(options() | text('A') | position(90) | color('warm') | pinedge(options() | stroke('accent')));").contains(">A</text>"));
}

#[test]
fn steps_use_calls_and_spacing_accepts_a_computed_array() {
    assert_eq!(
        svg("draw line([0,0],hv([10,5]),vh([20,10]));"),
        svg("draw line([0,0],[10,0],[10,5],[10,10],[20,10]);")
    );
    let waves = svg("draw line([0,0],sine([10,5]),cosine([20,10]));");
    assert!(waves.contains("C "));
    assert_eq!(
        svg("draw line([0,0],cos (0) | if([10,20],[30,40]));"),
        svg("draw line([0,0],[10,20]);")
    );
    assert_eq!(
        svg(
            "[20,30] as @s; draw point([0,0],'a'); draw group() | spacing(@s) { draw circle(beside('a','above right'),1); }"
        ),
        svg("draw circle([20,30],1);")
    );
}

#[test]
fn malformed_arrays_and_groups_have_no_default_fallback() {
    for src in [
        "alpha('warm',1.5)",
        "alpha('warm',NaN)",
        "alpha('unknown',1)",
        "alpha([1,0,0,2],1)",
        "draw circle([0,0],2) | fill([alpha('warm',0.2),'none']);",
        "draw circle([0,0],2) | fill(['warm']);",
        "draw circle([0,0],2) | label(['north']);",
        "draw circle([0,0],2) | label([20,3]);",
        "draw circle([0,0],2) | label(options() | position(20));",
        "draw circle([0,0],2) | label(options() | position([1,2]) | text('X'));",
        "group() | spacing([1,2,3])",
        "group() | spacing([2,-1])",
    ] {
        assert!(execute(src).is_err(), "{src}");
    }
}

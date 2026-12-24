//! Several edges out of one place (`docs/DESIGN.md`).
//!
//! TikZ hangs edges off a node: `\node (e1) {} edge (w1) edge (c1);` is one
//! statement and three paths. It is the one sugar in the manual's Petri net that
//! this language did not have, and the reason that figure was 82 statements
//! against TikZ's 22.
//!
//! The keeper here is that it is **only** sugar: an arm is the `line` or `bend`
//! it spells, down to the border it is trimmed to and the head it carries, so
//! the writer, the path table and the goldens never learn a second thing.

use helixlang::{Item, compile};

fn ok(src: &str) -> helixlang::Figure {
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

fn err(src: &str) -> String {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(diags) => diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// Three arms, three items — the block is one statement to read and three to
/// draw.
#[test]
fn an_array_of_arms_draws_one_path_each() {
    let fig = ok("draw circle([0, 0],20) | name('a');
 draw circle([100, 0],20) | name('b');
 draw circle([0, 100],20) | name('c');
 draw edges('a',[
 arm('b') | arrow('end') | stroke('text'),
 arm('c') | arrow('end') | stroke('text'),
 arm('b') | angle(45) | stroke('text')
 ]);");
    let paths = fig
        .items
        .iter()
        .filter(|i| matches!(i, Item::Line { .. } | Item::Curve { .. }))
        .count();
    assert_eq!(paths, 3, "两条直线一条弧");
}

/// An arm that says `angle=` is the `bend` it spells; one that does not is the
/// `line`. Same source, same picture — written both ways.
#[test]
fn an_arm_is_the_statement_it_spells() {
    let block = "draw circle([0, 0],20) | name('a');
 draw circle([100, 0],20) | name('b');
 draw edges('a',[
 arm('b') | angle(45) | arrow('end') | stroke('text') | width(2) | name('e')
 ]);";
    let spelled = "draw circle([0, 0],20) | name('a');
 draw circle([100, 0],20) | name('b');
 draw bend('a','b') | angle(45) | arrow('end') | stroke('text') | width(2) | name('e');";
    assert_eq!(
        format!("{:?}", ok(block).items),
        format!("{:?}", ok(spelled).items),
        "块里的一条弧应当就是手写的那条弧"
    );

    let block = "draw circle([0, 0],20) | name('a');
 draw circle([100, 0],20) | name('b');
 draw edges('a',[arm('b') | arrow('end') | stroke('text')]);";
    let spelled = "draw circle([0, 0],20) | name('a');
 draw circle([100, 0],20) | name('b');
 draw line('a','b') | arrow('end') | stroke('text');";
    assert_eq!(
        format!("{:?}", ok(block).items),
        format!("{:?}", ok(spelled).items)
    );
}

/// The start point is written once, at the top, and every arm leaves from it —
/// including from an anchor when the block names one.
#[test]
fn every_arm_leaves_from_the_one_start() {
    let fig = ok("draw rect([0, 0],[40, 40]) | name('e');
 draw circle([100, 100],10) | name('w');
 draw edges(anchor('e','north'),[arm('w') | arrow('end') | stroke('text')]);");
    let Some(Item::Line { pts, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Line { .. }))
    else {
        panic!("应当有一条线");
    };
    assert!((pts[0].x - 20.0).abs() < 1e-3, "从顶边中点出发：{pts:?}");
    assert!((pts[0].y - 40.0).abs() < 1e-3, "{pts:?}");
}

/// An arm requires a destination before its modifiers.
#[test]
fn an_arm_starts_with_a_coordinate() {
    let message = err("draw point([0,0],'a');\ndraw edges('a',[arm() | arrow('end')]);");
    assert!(
        message.contains("2:17") && message.contains("Arity") && message.contains("arm"),
        "{message}"
    );
}

/// An edges statement needs at least one arm, as the syntax contract requires.
#[test]
fn an_empty_array_is_refused() {
    let message = err("draw point([0, 0],'a');\ndraw edges('a',[]);");
    assert!(
        message.contains("requires at least one valid arm"),
        "{message}"
    );
}

/// A single destination must still appear inside an array.
#[test]
fn the_destinations_need_an_array() {
    let message = err("draw point([0, 0],'a');\ndraw edges('a','a');");
    assert!(message.contains("array of arms"), "{message}");
}

/// Arms are trimmed to the border of what they name, exactly as a hand-written
/// `line` is — the start included.
#[test]
fn the_start_is_trimmed_too() {
    let fig = ok("draw circle([0, 0],20) | name('a');
 draw circle([200, 0],20) | name('b');
 draw edges('a',[arm('b') | stroke('text')]);");
    let Some(Item::Line { pts, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Line { .. }))
    else {
        panic!("应当有一条线");
    };
    assert!((pts[0].x - 20.0).abs() < 1e-3, "从 a 的东边出发：{pts:?}");
    assert!((pts[1].x - 180.0).abs() < 1e-3, "停在 b 的西边：{pts:?}");
}

/// Keys on the header reach every arm, which is what keeps a Petri net's four
/// `edges` blocks from writing `style=edge` three and four times each. TikZ
/// reads the same thing off the node's own style.
#[test]
fn a_key_on_the_header_reaches_every_arm() {
    let fig = ok("style e = options() | stroke('text') | width(3);
 draw circle([0, 0],20) | name('a');
 draw circle([100, 0],20) | name('b');
 draw circle([0, 100],20) | name('c');
 draw edges('a',['b','c']) | style('e');");
    let lines: Vec<&Item> = fig
        .items
        .iter()
        .filter(|i| matches!(i, Item::Line { .. }))
        .collect();
    assert_eq!(lines.len(), 2, "两臂两线：{lines:?}");
    for item in lines {
        let Item::Line { style, .. } = item else {
            continue;
        };
        assert_eq!(style.width, 3.0, "笔画从块头来：{style:?}");
        assert!(style.stroke.is_some(), "笔画从块头来：{style:?}");
    }
}

/// An arm's own key wins over the header's — the header is a default, not a
/// straitjacket.
#[test]
fn an_arm_overrides_a_key_from_the_header() {
    let fig = ok("draw circle([0, 0],20) | name('a');
 draw circle([100, 0],20) | name('b');
 draw edges('a',[arm('b') | width(6)]) | width(3);");
    let Some(Item::Line { style, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Line { .. }))
    else {
        panic!("应当有一条线");
    };
    assert_eq!(style.width, 6.0, "臂上的 `width=` 盖过块头");
}

/// The header takes keys only: the arm is where a destination goes.
#[test]
fn the_header_refuses_a_destination() {
    let message = err("draw point([0, 0],'a');\ndraw edges('a','b',['a']);");
    assert!(
        message.contains("Arity") && message.contains("edges"),
        "{message}"
    );
}

#[test]
fn the_header_cannot_give_every_arm_the_same_path_name() {
    let message = err("draw edges([0, 0],[[10, 0],[0, 10]]) | name('e');");
    assert!(message.contains("`edges` cannot share a name"), "{message}");
    let message = err(
        "style named= options() | name('e'); draw edges([0, 0],[[10, 0],[0, 10]]) | style('named');",
    );
    assert!(
        message.contains("`name=` cannot be written inside `style=`"),
        "{message}"
    );
}

//! `([shift=…] …)`：一个坐标自己的位移，TikZ 的坐标选项
//! （`pgfmanual-en-tikz-coordinates.tex:66-76`）。
//!
//! TikZ 允许一个坐标带只作用于它的选项，`shift` 是其中唯一一个变换：
//! `([shift=(10, 0)] 1, 1)` 就是 `(11, 1)`。`xshift=` 与 `yshift=` 是同一件事
//! 的两个单轴写法，手册第一张图就用了 `([xshift=3pt] 1,1)`。
//!
//! 守在这道门上的几条：位移真的加在那个坐标上、三个键说的是同一件事、极坐标
//! 的位移、组的转向带着位移转、与 `+` 的顺序、`++` 里也能带选项、四种写错各
//! 自说出来。

use helixlang::{Item, P, compile};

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

/// 名字表里那个点的位置。
fn named(fig: &helixlang::Figure, name: &str) -> P {
    match fig.names.get(name) {
        Some(place) => place.at(),
        None => panic!("没有叫 `{name}` 的点：{:?}", fig.names.keys()),
    }
}

fn close(a: P, x: f32, y: f32) -> bool {
    (a.x - x).abs() < 1e-2 && (a.y - y).abs() < 1e-2
}

/// `[shift=(10, 0)]` 把坐标挪过去。
#[test]
fn a_shift_moves_the_coordinate() {
    let fig = ok("point offset([20, 20],[10, 0]) name=a;");
    let a = named(&fig, "a");
    assert!(close(a, 30.0, 20.0), "位移加在坐标上：{a:?}");
}

/// `xshift=` 与 `shift=(n, 0)` 是同一个点，`yshift=` 与 `shift=(0, n)` 也是。
#[test]
fn the_three_keys_say_the_same_thing() {
    let shifted = ok("point offset([20, 20],[10, 6]) name=a;");
    assert!(close(named(&shifted, "a"), 30.0, 26.0));

    let across = ok(
        "point offset([20, 20],[10,0]) name=a; point offset([20, 20],[10, 0]) name=b;",
    );
    assert!(
        close(named(&across, "a"), 30.0, 20.0) && close(named(&across, "b"), 30.0, 20.0),
        "`xshift=10` 与 `shift=[10, 0]` 落到同一个点"
    );

    let down =
        ok("point offset([20, 20],[0,6]) name=a; point offset([20, 20],[0, 6]) name=b;");
    assert!(
        close(named(&down, "a"), 20.0, 26.0) && close(named(&down, "b"), 20.0, 26.0),
        "`yshift=6` 与 `shift=[0, 6]` 落到同一个点"
    );
}

/// 位移可以是极坐标：手册的 `[shift=(135:5pt)]` 就是这个形状。
#[test]
fn a_shift_can_be_a_polar_step() {
    let fig = ok("point offset([0, 0],polar(90,10)) name=a;");
    let a = named(&fig, "a");
    assert!(close(a, 0.0, 10.0), "90° 就是朝上：{a:?}");
}

/// 位移在语句自己的坐标系里量，组的转向带着它一起转。
#[test]
fn a_turned_group_turns_the_shift() {
    let fig = ok("group rotate=90 { point offset([0, 0],[10,0]) name=a; }");
    let a = named(&fig, "a");
    assert!(close(a, 0.0, 10.0), "x 方向的位移跟着组转到 y：{a:?}");
}

/// 选项只管它自己那个坐标，下一个坐标照旧。
#[test]
fn the_options_stop_at_the_coordinate() {
    let fig = ok("line offset([0, 0],[10, 0]) [0, 0] stroke=text;");
    let Some(Item::Line { pts, .. }) = fig.items.first() else {
        panic!("两点一线是 Line：{:?}", fig.items.first());
    };
    assert!(close(pts[0], 10.0, 0.0), "第一个点挪过：{:?}", pts[0]);
    assert!(close(pts[1], 0.0, 0.0), "第二个点没动：{:?}", pts[1]);
}

/// 位移先做，`+` 后做：`([shift=…] 20, 20 + (0, 5))` 是 (30, 25)。
#[test]
fn a_shift_comes_before_the_other_operators() {
    let fig = ok("point offset(offset([20, 20],[10, 0]),[0, 5]) name=a;");
    let a = named(&fig, "a");
    assert!(close(a, 30.0, 25.0), "{a:?}");
}

/// `++` 的括号里也能写选项，手册那张图的第二根红线就是这么画的。
#[test]
fn a_step_can_carry_options_too() {
    let fig = ok("line [0, 0] advance(offset([10, 0],polar(30,10))) stroke=text;");
    let Some(Item::Line { pts, .. }) = fig.items.first() else {
        panic!("两点一线是 Line：{:?}", fig.items.first());
    };
    assert!(close(pts[0], 0.0, 0.0), "{:?}", pts[0]);
    // (10, 0) 再沿 30° 走 10：(10 + 8.66, 5)。
    assert!(
        close(pts[1], 18.66, 5.0),
        "位移与步子在同一个坐标系里相加：{:?}",
        pts[1]
    );
}

#[test]
fn a_shift_cannot_contain_named_drawing_options() {
    let message = err("point offset([20,20],scale=2) name=a;");
    assert!(message.contains("(Syntax)"), "{message}");
}

#[test]
fn offset_takes_exactly_one_displacement() {
    let message = err("point offset([20,20],[10,0],[4,0]) name=a;");
    assert!(message.contains("Arity"), "{message}");
}

#[test]
fn the_displacement_needs_a_closing_bracket() {
    let message = err("point offset([20,20],[10,0) name=a;");
    assert!(message.contains("Syntax"), "{message}");
}

#[test]
fn a_shift_takes_a_step_not_a_number() {
    let message = err("point offset([20,20],10) name=a;");
    assert!(message.contains("Expected a point [x,y]"), "{message}");
}

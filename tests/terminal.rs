#![cfg(feature = "png")]
use helixlang::{
    compile,
    terminal::{Options, render},
};
#[test]
fn preview() {
    let f =
        compile(r#"bbox (0,0) (100,50); line (0,0) (100,50); text (50,25) "label";"#)
            .unwrap();
    let mut opt = Options {
        cols: 40,
        rows: 10,
        ..Default::default()
    };
    let s = render(&f, &opt).unwrap();
    assert_eq!(s.lines().count(), 10);
    assert!(s.contains("label") && s.chars().any(|c| ('⠀'..='⣿').contains(&c)));
    opt.ascii = true;
    assert!(render(&f, &opt).unwrap().is_ascii());
    opt.color = true;
    assert!(render(&f, &opt).unwrap().contains("\x1b["));
    opt.rows = 0;
    assert!(render(&f, &opt).is_err());
}
#[test]
fn tree() {
    let f = compile(r#"tree (0,0) "((A,B),(C,D));" depth=160 gap=40;"#).unwrap();
    let s = render(&f, &Options::default()).unwrap();
    assert!(s.contains("┤") && s.contains("┌"), "{s}");
    let ascii = render(
        &f,
        &Options {
            ascii: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(ascii.contains("+---") && ascii.contains("|"));
    for c in "ABCD".chars() {
        assert!(s.contains(c), "{s}");
    }
}

#[test]
fn label_width_and_errors() {
    let mut f = compile(r#"text (0,0) "中文é";"#).unwrap();
    let mut opt = Options {
        cols: 5,
        rows: 1,
        ..Default::default()
    };
    assert_eq!(render(&f, &opt).unwrap(), "中文é\n");
    opt.ascii = true;
    assert!(render(&f, &opt).is_err());
    opt.ascii = false;
    f.items.push(f.items[0].clone());
    assert!(render(&f, &opt).is_err());
    f.items.pop();
    if let helixlang::ir::Item::Text { text, .. } = &mut f.items[0] {
        *text = "\x1b[0m".into();
    }
    assert!(render(&f, &opt).is_err());
}

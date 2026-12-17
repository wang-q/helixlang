//! HXS behavior before migrating numeric evaluation.
use helixlang::{Item, Var, Vars, compile, compile_with};

#[test]
fn coordinates_before_and_after_normalization() {
    let mut vars = Vars::new();
    vars.insert("start".into(), Var::Num(180000000.0));
    for (offset, rounded) in [(0., 0.), (3., 0.), (10., 16.)] {
        let position = 180000000.0 + offset;
        vars.insert("position".into(), Var::Num(position));
        vars.insert("values".into(), Var::Nums(vec![position as f32]));
        vars.insert("local".into(), Var::Num(position - 180000000.0));
        let src = format!(
            "let v=item($values,0); let a={position} - 180000000; let b=$position - $start; let c=$v - $start; circle ($local,0) r=1;"
        );
        let fig = compile_with(&src, &vars).unwrap();
        for name in ["a", "b", "c"] {
            assert_eq!(fig.number(name), Some(rounded));
        }
        let Item::Circle { center, .. } = &fig.items[0] else {
            panic!("expected a circle")
        };
        assert_eq!(center.x, offset as f32);
    }
}

#[test]
fn host_semantics() {
    let fig = compile("let angle=sin(90); let ratio=10/3;").unwrap();
    assert_eq!(fig.number("angle"), Some(1.));
    assert_eq!(fig.number("ratio"), Some(f64::from(10f32 / 3.)));
    assert!(
        compile("let flag=0 && (1 / 0);")
            .unwrap_err()
            .iter()
            .any(|e| e.to_string().to_lowercase().contains("zero"))
    );
}

#[test]
fn formatted_inputs_keep_digits() {
    let vars: Vars = [
        ("label".into(), Var::Text("001 {position:0}".into())),
        ("position".into(), Var::Num(180000003.0)),
    ]
    .into_iter()
    .collect();
    let figure = compile_with("let measured=width($label,10);", &vars).unwrap();
    let expected = helixlang::font::Font::builtin().width("001 180000003", 10.);
    assert_eq!(figure.number("measured"), Some(f64::from(expected)));
}

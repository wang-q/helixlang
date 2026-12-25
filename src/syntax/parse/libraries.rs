//! In-memory library experiments before exposing file imports.

use super::{
    Drawing,
    drawing::Scope,
    eval::{self, Fault},
};
use crate::{
    Diag, Font, STATEMENTS, Var, Vars, compile, compile_with, execute_with, expr::Value,
    svg,
};

fn load(file: &str, source: &str) -> Result<Value, (String, Diag)> {
    let mut drawing = Drawing::new(source, &Vars::new(), Font::builtin(), None);
    drawing.source_id = file.into();
    let diagnostic = |fault| (file.to_owned(), drawing.diag(fault));
    let missing =
        || diagnostic(Fault::new(source.len(), "A library must return a value"));
    if drawing.expressions.tokens().len() == 0 {
        return Err(missing());
    }
    // Parse the entire file before evaluating initializers. An empty loop
    // would leave no drawing items for a post-evaluation check.
    let tree = drawing
        .expressions
        .program_with_registry(eval::arity)
        .map_err(|error| {
            let word = source.get(error.span.clone()).unwrap_or("");
            if STATEMENTS.contains(&word) {
                diagnostic(Fault::new(
                    error.span.start,
                    format!("Unexpected drawing statement `{word}` in a library"),
                ))
            } else {
                diagnostic(Fault::expression(&drawing, error))
            }
        })?;
    if !tree.returns_value() {
        return Err(missing());
    }
    let scope = Scope::default();
    drawing
        .bind(tree, 0, &scope)
        .and_then(|plan| plan.value(&scope.values, &drawing))
        .map_err(diagnostic)
}

#[test]
fn only_the_final_value_crosses_the_file_boundary() {
    assert_eq!(load("null.hxs", "null").unwrap(), Value::Null);
    for (source, line, col) in [
        ("", 1, 1),
        ("// draw\n  ", 2, 3),
        ("1 as @宽;", 1, 9),
        ("int('bad');\n", 2, 1),
    ] {
        let (file, d) = load("empty.hxs", source).unwrap_err();
        assert_eq!(file, "empty.hxs");
        assert_eq!((d.line, d.col), (line, col), "{d}");
        assert!(d.msg.contains("return a value"), "{d}");
    }
    let value = load("mark.hxs", "circle([1,2],3,fill='warm')").unwrap();
    let vars = Vars::from([("mark".into(), Var::Value(value))]);
    let actual = compile_with("draw @mark;", &vars).unwrap();
    let expected = compile("draw circle([1,2],3,fill='warm');").unwrap();
    assert_eq!(svg::to_svg(&actual), svg::to_svg(&expected));
}

#[test]
fn reject_drawing_syntax_before_running_any_statement() {
    for statement in [
        "draw circle([0,0],3);",
        "each [] as @i { draw circle([0,0],1); }",
        "page options(left=0);",
        "layer 2;",
    ] {
        let source = format!("int('bad') as @x;\n  {statement}\n42");
        let (file, d) = load("mixed.hxs", &source).unwrap_err();
        assert_eq!(file, "mixed.hxs");
        assert_eq!((d.line, d.col), (2, 3), "{d}");
        assert!(d.msg.contains("drawing statement"), "{d}");
    }
    let identity = load("names.hxs", "draw => @draw").unwrap();
    let vars = Vars::from([("f".into(), Var::Value(identity))]);
    assert_eq!(
        execute_with("@f('draw')", &vars).unwrap().result,
        Some(Value::Text("draw".into()))
    );
}

#[test]
fn initialization_errors_retain_the_library_position() {
    for (expr, kind, col) in [
        ("int('bad')", "Type", 10),
        ("@missing", "Unknown", 10),
        ("1 + )", "Syntax", 14),
    ] {
        let text = format!("// draw\n1 as @宽; {expr}");
        let (name, error) = load("nested/data.hxs", &text).unwrap_err();
        assert_eq!(name, "nested/data.hxs");
        assert_eq!(error.line, 2);
        assert_eq!(error.col, col, "{error}");
        assert!(error.msg.contains(kind), "{error}");
    }
}

#[test]
fn same_named_fields_capture_only_their_own_private_bindings() {
    let library = |file, r| {
        let source = format!(
            "{r} as @radius; (x => @x * @radius) as @hidden; [[\"dot\",@hidden]]"
        );
        Var::Value(load(file, &source).unwrap())
    };
    let vars = Vars::from([
        ("a".into(), library("a.hxs", 3)),
        ("b".into(), library("b.hxs", 6)),
        ("rows".into(), Var::Nums(vec![2., 4.])),
    ]);
    let output =
        execute_with("99 as @radius; [@a:dot(2),@b:dot(2),@a:dot(2)]", &vars).unwrap();
    assert_eq!(
        output.result,
        Some(Value::List(
            [Value::Int(6), Value::Int(12), Value::Int(6)].into()
        ))
    );
    assert!(!output.bindings().contains_key("hidden"));
    let private = execute_with("@hidden(2)", &vars).unwrap_err();
    assert!(private[0].msg.contains("Unknown"), "{private:?}");
    let (_, d) = load("data.hxs", "@rows").unwrap_err();
    assert!(d.msg.contains("Unknown"), "{d}");
    let mut vars = vars;
    vars.insert(
        "sum_rows".into(),
        Var::Value(load("data.hxs", "rows => sum(@rows)").unwrap()),
    );
    assert_eq!(
        execute_with("@sum_rows(@rows)", &vars).unwrap().result,
        Some(Value::Float(6.))
    );
}

#[test]
fn parameterized_symbols_match_inline_drawings_and_legends() {
    let doc = include_str!("../../../docs/maintenance/hxs-libraries.md");
    let mut examples = doc
        .split("## 双实例与散点图例")
        .nth(1)
        .unwrap()
        .split("```hxs\n")
        .skip(1)
        .map(|part| part.split_once("\n```").unwrap().0);
    let lib = examples.next().unwrap();
    let vars = Vars::from([(
        "symbols".into(),
        Var::Value(load("symbols.hxs", lib).unwrap()),
    )]);
    for count in [2, 28] {
        let main = examples.next().unwrap();
        let actual = compile_with(main, &vars).unwrap();
        let expected = compile(&format!("{{\n{lib}\n}} as @symbols;\n{main}")).unwrap();
        assert_eq!(actual.items.len(), count);
        assert_eq!(svg::to_svg(&actual), svg::to_svg(&expected));
    }
}

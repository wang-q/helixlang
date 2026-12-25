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
    initialize(&file_source(file, source), &[])
}

fn file_source<'s>(file: &str, source: &'s str) -> Drawing<'s> {
    let mut drawing = Drawing::new(source, &Vars::new(), Font::builtin(), None);
    drawing.source_id = file.into();
    drawing
}

fn initialize(
    drawing: &Drawing,
    libraries: &[&Drawing],
) -> Result<Value, (String, Diag)> {
    let source = drawing.source;
    let diagnostic = |fault| (drawing.source_id.to_string(), drawing.diag(fault));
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
                diagnostic(Fault::expression(drawing, error))
            }
        })?;
    if !tree.returns_value() {
        return Err(missing());
    }
    let scope = Scope::default();
    let plan = drawing.bind(tree, 0, &scope).map_err(diagnostic)?;
    let lookup = |id: &std::sync::Arc<str>| {
        std::iter::once(drawing)
            .chain(libraries.iter().copied())
            .find(|file| std::sync::Arc::ptr_eq(&file.source_id, id))
    };
    plan.run_with(
        &scope.values,
        drawing,
        |program, values, host| program.eval_detailed_with(values, host),
        |mut error, message| {
            let Some(origin) = error.source_id.as_ref().and_then(lookup) else {
                return diagnostic(drawing.expression_fault(0, error, message));
            };
            let frames = std::mem::take(&mut error.frames);
            let mut fault = origin.expression_fault(0, error, message);
            for frame in frames {
                if let Some(file) = frame.source_id.as_ref().and_then(lookup) {
                    let (line, col) = file.index.position(frame.span.start);
                    fault.msg.push_str(&format!(
                        " called at {}:{line}:{col}",
                        file.source_id
                    ));
                }
                if let Some(cb) = frame.callback {
                    fault.msg.push_str(&format!(
                        " in `{}` item {}",
                        cb.name,
                        cb.index + 1
                    ));
                }
            }
            (origin.source_id.to_string(), origin.diag(fault))
        },
    )?
    .ok_or_else(missing)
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

#[test]
fn callback_errors_follow_calls_across_files() {
    let core = file_source("core.hxs", "// private\n宽 => int(@宽)");
    let mut wrapper = file_source("wrap.hxs", "x =>\n  @convert(@x)");
    wrapper
        .inputs
        .insert("convert".into(), initialize(&core, &[]).unwrap());
    let mut main = file_source("main.hxs", "1 as @长; map(\n ['1','bad'], @f)");
    main.inputs
        .insert("f".into(), initialize(&wrapper, &[&core]).unwrap());
    let libraries = &[&core, &wrapper];
    let (name, d) = initialize(&main, libraries).unwrap_err();
    assert_eq!((name.as_str(), d.line, d.col), ("core.hxs", 2, 6), "{d}");
    assert!(d.msg.contains("Type"), "{d}");
    assert!(
        d.msg
            .ends_with("called at wrap.hxs:2:3 called at main.hxs:1:10 in `map` item 2"),
        "{d}"
    );
    main.inputs
        .insert("f".into(), initialize(&core, &[]).unwrap());
    let (_, d) = initialize(&main, libraries).unwrap_err();
    assert!(!d.msg.contains("wrap.hxs"), "{d}");
    let foreign = load("core.hxs", "x => int(@x)").unwrap();
    main.inputs.insert("f".into(), foreign);
    let (name, d) = initialize(&main, libraries).unwrap_err();
    assert_eq!((name.as_str(), d.line, d.col), ("main.hxs", 1, 10), "{d}");
    assert!(d.msg.contains("external function"), "{d}");
}

#[test]
fn host_errors_use_the_definition_argument() {
    let lib = file_source("mark.hxs", "x => circle([0,0],2,\n  fill=@x)");
    let mut main = file_source("main.hxs", "@make(42)");
    main.inputs
        .insert("make".into(), initialize(&lib, &[]).unwrap());
    let (name, d) = initialize(&main, &[&lib]).unwrap_err();
    assert_eq!((name.as_str(), d.line, d.col), ("mark.hxs", 2, 3), "{d}");
    assert!(d.msg.contains("called at main.hxs:1:1"), "{d}");
}

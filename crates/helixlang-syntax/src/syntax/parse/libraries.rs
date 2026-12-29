//! In-memory library experiments before exposing file imports.

use super::{
    Drawing,
    drawing::Scope,
    eval::{self, Fault},
};
use crate::{Diag, Font, STATEMENTS, Vars, expr::Value};

pub fn load(file: &str, source: &str) -> Result<Value, (String, Diag)> {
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

//! An inspection layer on the CLI's disposable copy of the compiled drawing.

use helixlang::{Bounds, Figure, P, Place, bounds_of};
use std::fmt::Write;

const CONTROLS: &str = r##"<meta name="viewport" content="width=device-width,initial-scale=1">
<style>
body {display:flex; flex-direction:column; align-items:center; justify-content:center; gap:1rem; font:14px system-ui,sans-serif}
fieldset {display:flex; flex-wrap:wrap; justify-content:center; gap:0.8em; border:0; padding:8px; margin:0}
legend {position:absolute; clip-path:inset(50%)}
label {cursor:pointer; display:flex; align-items:center; gap:0.3em}
input {accent-color:currentColor; margin:0}
svg {width:min(94vw,1100px); height:auto; max-height:80vh}
body:has(#page:not(:checked)) [data-hxs-bounds="page"],
body:has(#items:not(:checked)) [data-hxs-bounds="item"],
body:has(#names:not(:checked)) [data-hxs-bounds="name"] {display:none}
</style>
<fieldset><legend>Drawing bounds</legend>
<label style="color:#ffad56"><input type="checkbox" id="page" checked>Page</label>
<label style="color:#50cbe5"><input type="checkbox" id="items" checked>Items</label>
<label style="color:#e698ee"><input type="checkbox" id="names" checked>Names</label>
</fieldset>
"##;

fn frame(out: &mut String, b: Bounds, label: &str) {
    let (w, h) = b.size();
    writeln!(
        out,
        r#"<rect x="{}" y="{}" width="{w}" height="{h}" vector-effect="non-scaling-stroke"><title>{label} [{}, {}] – [{}, {}]</title></rect>"#,
        b.min.x, -b.max.y, b.min.x, b.min.y, b.max.x, b.max.y
    )
    .unwrap();
}

fn mark(out: &mut String, p: P, name: &str, r: f32) {
    writeln!(
        out,
        r#"<path d="M {} {} h {} M {} {} v {}" vector-effect="non-scaling-stroke"><title>{name} [{}, {}]</title></path>"#,
        p.x - r, -p.y, r * 2., p.x, -p.y - r, r * 2., p.x, p.y
    )
    .unwrap();
}

/// Grow only the inspection viewport. Measuring each top-level item retains
/// the compiler's clip semantics and treats a marker batch as one item.
pub(super) fn inspect(fig: &mut Figure) -> Result<String, String> {
    let page = fig.bounds;
    let mut view = page;
    let mut out = String::from(
        r##"<g fill="none" stroke-width="1" pointer-events="stroke">
<g data-hxs-bounds="item" stroke="#50cbe5" stroke-opacity=".8" stroke-dasharray="3 2">
"##,
    );
    for (i, item) in fig.items.iter().enumerate() {
        if let Some(b) = bounds_of(std::slice::from_ref(item), &fig.font) {
            view.include(b.min);
            view.include(b.max);
            frame(&mut out, b, &format!("Item {}", i + 1));
        }
    }
    out.push_str(
        r##"</g>
<g data-hxs-bounds="page" stroke="#ffad56" stroke-width="2" stroke-dasharray="8 3">
"##,
    );
    frame(&mut out, page, "Page");
    out.push_str(
        r##"</g>
<g data-hxs-bounds="name" stroke="#e698ee">
"##,
    );
    let (w, h) = view.size();
    let r = (w.max(h) * 0.008).max(1.);
    for (name, place) in &fig.names {
        if name.chars().any(
            |c| !matches!(c,'\t'|'\n'|'\r'|' '..='\u{fffd}'|'\u{10000}'..='\u{10ffff}'),
        ) {
            return Err("Position name contains an invalid XML character".into());
        }
        let label = name
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        if let Place::Shape(s) = place {
            let b = s.extent();
            view.include(b.min);
            view.include(b.max);
            frame(&mut out, b, &label);
        }
        let p = place.at();
        view.include(p);
        mark(&mut out, p, &label, r);
    }
    out.push_str("</g>\n</g>\n");
    fig.bounds = view.grow(2. * r + 2.);
    if !fig.bounds.is_finite() {
        return Err("Inspection bounds exceed the finite numeric range".into());
    }
    Ok(out)
}

pub(super) fn attach(document: &mut String, overlay: &str, html: bool) {
    let end = document.rfind("</svg>").expect("generated SVG");
    document.insert_str(end, overlay);
    if html {
        let start = document.find("<svg ").expect("inline SVG");
        document.insert_str(start, CONTROLS);
    }
}

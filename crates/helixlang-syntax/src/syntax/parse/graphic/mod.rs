//! Immutable drawing values. A constructor or transformation returns a HelixExpr
//! association list. Only `draw` turns that list into drawing statements.

mod composite;
mod mark;
mod options;
mod paths;
mod shapes;
mod source;
mod symbol;
mod tip;

pub(super) use source::Site;

pub(super) fn symbol(value: &Value, line: u32, col: u32) -> Result<Vec<Stmt>, String> {
    symbol::lower(value, line, col)
}

use super::{SourceIndex, coordinates, eval, project, slots};
use crate::{
    ast::{self, Key, Stmt},
    expr::Value::{self, List, Text},
    vars,
};
use std::{collections::BTreeMap, ops::RangeInclusive, sync::LazyLock};

fn take_key(keys: &mut Vec<Key>, name: &str) -> Option<Key> {
    let i = keys.iter().position(|k| k.name == name)?;
    Some(keys.remove(i)).filter(Key::enabled)
}

fn check_body(value: &Value) -> Result<(), String> {
    match value {
        Text(_) | Value::Int(_) => Ok(()),
        Value::Float(n) if n.is_finite() => Ok(()),
        _ => Err(format!(
            "Expected text or a finite number, got {}",
            value.type_name()
        )),
    }
}

fn string(value: &Value) -> Result<&str, String> {
    match value {
        Text(s) => Ok(s.as_str()),
        _ => Err(format!("Expected text, got {}", value.type_name())),
    }
}

pub(super) fn kind(value: &Value) -> Option<&str> {
    string(vars::field(value, "kind")?).ok()
}

pub(super) fn entry(key: &str, value: Value) -> Value {
    List([Text(key.into()), value].into())
}

fn pairs(
    value: &Value,
) -> Result<impl Iterator<Item = Result<(&str, &Value), String>>, String> {
    let List(items) = value else {
        return Err(EXPECTED.into());
    };
    Ok(items.iter().map(pair))
}

fn pair(item: &Value) -> Result<(&str, &Value), String> {
    match item {
        List(pair) => match pair.as_slice() {
            [Text(key), value] => Ok((key.as_str(), value)),
            _ => Err(EXPECTED.into()),
        },
        _ => Err(EXPECTED.into()),
    }
}

const EXPECTED: &str = "Expected a drawing value such as `text(position,body)` or `circle(position,radius)`";

// Positional arguments are fields too. `with` can replace one only
// when it also names a legal option, e.g. the body of a text label.
fn required(kind: &str) -> Result<&'static [&'static str], String> {
    Ok(match kind {
        "circle" | "rect" | "ellipse" | "point" => &["at"],
        "text" | "math" | "chem" | "latex" => &["at", "text"],
        "line" | "curve" | "spline" => &["points"],
        "hv" | "vh" | "sine" | "cosine" => &["at"],
        "bend" | "parabola" | "brace" | "grid" | "meet" | "chart" => &["a", "b"],
        "boolean" => &["op", "a", "b"],
        "svg" => &["d"],
        "options" | "arc" | "wedge" | "project" => &[],
        "tree" => &["at", "newick"],
        "row" => &["at", "pieces"],
        "edges" => &["at", "arms"],
        "arm" => &["at"],
        "tip" | "mark" => &["shape"],
        "group" | "paths" => &["children"],
        "usepic" => &["pic"],
        _ => return Err(format!("Unknown drawing kind `{kind}`")),
    })
}

struct Graphic<'a> {
    kind: &'a str,
    fields: BTreeMap<&'a str, Value>,
}

impl<'a> Graphic<'a> {
    fn new(kind: &'a str, fields: &[(&'a str, &Value)]) -> Self {
        Self {
            kind,
            fields: fields.iter().map(|&(k, v)| (k, v.clone())).collect(),
        }
    }

    // Host-supplied values must obey the same contract as constructor results.
    fn read(value: &'a Value) -> Result<Self, String> {
        let mut fields = BTreeMap::new();
        let mut tag = None;
        for pair in pairs(value)? {
            let (key, value) = pair?;
            let repeated = if key == "kind" {
                tag.replace(string(value)?).is_some()
            } else {
                fields.insert(key, options::normalize(key, value)).is_some()
            };
            if repeated {
                return Err(format!("Duplicate field `{key}` in drawing value"));
            }
        }
        let kind = tag.ok_or(EXPECTED)?;
        if fields.contains_key("fill") && fields.contains_key("pattern") {
            return Err(
                "A drawing record cannot contain both `fill` and `pattern`.".into()
            );
        }
        let result = Self { kind, fields };
        for &key in required(kind)? {
            if !result.fields.contains_key(key) {
                return Err(format!("Missing field `{key}` in `{kind}` drawing value"));
            }
        }
        Ok(result)
    }

    fn check_position(&self) -> Result<(), String> {
        match self.kind {
            "circle" | "ellipse" | "rect" => {
                coordinates::points(self.fields["at"].clone())?;
            }
            "chem" | "latex" => {
                coordinates::position(&self.fields["at"])?;
                string(&self.fields["text"])?;
            }
            "text" | "math" => {
                coordinates::position(&self.fields["at"])?;
                check_body(&self.fields["text"])?;
            }
            "arm" => {
                coordinates::point(&self.fields["at"])?;
            }
            "point" | "row" | "edges" | "tree" => {
                coordinates::position(&self.fields["at"])?;
                match self.kind {
                    "row" if !matches!(self.fields["pieces"], List(_)) => {
                        return Err("`row` requires an array of pieces.".into());
                    }
                    "edges" if !matches!(self.fields["arms"], List(_)) => {
                        return Err("`edges` requires an array of arms.".into());
                    }
                    "tree" => {
                        string(&self.fields["newick"])?;
                    }
                    _ => {}
                }
            }
            "usepic" if string(&self.fields["pic"])?.is_empty() => {
                return Err("`usepic` requires a nonempty picture name.".into());
            }
            "hv" | "vh" | "sine" | "cosine" => {
                self.leg_target()?;
            }
            "line" | "curve" | "spline" => {
                self.path_points()?;
            }
            "bend" | "parabola" | "brace" | "grid" | "chart" => {
                self.pair()?;
            }
            "boolean" | "meet" => {
                self.names()?;
                if self.kind == "boolean" {
                    ast::boolean_operation(string(&self.fields["op"])?)?;
                }
            }
            "svg" => {
                string(&self.fields["d"])?;
            }
            _ => {}
        }
        Ok(())
    }

    // Association list equality observes field order. Repeated items have
    // their own ordered list while singleton fields have a stable order.
    fn value(mut self) -> Value {
        self.fields.insert("kind", Text(self.kind.into()));
        List(self.fields.into_iter().map(|(k, v)| entry(k, v)).collect())
    }

    fn shift(&mut self, by: &Value) -> Result<(), String> {
        let at = self
            .fields
            .get("at")
            .ok_or_else(|| format!("`{}` has no position to offset", self.kind))?;
        let shift = |p: &Value| coordinates::call("offset", &[p.clone(), by.clone()]);
        let moved = if matches!(self.kind, "circle" | "rect" | "ellipse")
            && coordinates::is_collection(at)
        {
            let List(points) = at else { unreachable!() };
            List(points.iter().map(shift).collect::<Result<_, _>>()?)
        } else {
            shift(at)?
        };
        self.fields.insert("at", moved);
        Ok(())
    }
}

signatures! {
    arity,
    "circle" | "rect" | "point" => 1..=2,
    "ellipse" => 1..=1,
    "text" | "math" | "chem" | "latex" => 1..=2,
    "options" | "project" => 0..=0,
    "line" | "curve" | "spline" => 1..=usize::MAX,
    "hv" | "vh" | "sine" | "cosine" | "svg" => 1..=1,
    "bend" | "parabola" | "brace" | "meet" | "chart" | "tree" | "row" | "edges" => 2..=2,
    "tip" | "mark" | "arm" | "usepic" => 1..=1,
    "boolean" => 3..=3,
    "grid" => 2..=3,
    "arc" | "wedge" | "group" | "paths" => 0..=1,
    "with" => 1..=1,
    "label" | "pin" | "p" | "collapse" => 2..=2,
    "bar" | "histogram" | "tile" | "area" | "scatter" | "branch" | "face" => 1..=2,
}

// Operations that only append items are calls, never named arguments.
// Some names have both roles, e.g. `p` for a projected point.
pub(super) static NAMED_OPTIONS: LazyLock<Vec<&str>> = LazyLock::new(|| {
    crate::KEY_NAMES
        .into_iter()
        .filter(|name| {
            !matches!(
                *name,
                "label"
                    | "pin"
                    | "branch"
                    | "collapse"
                    | "line"
                    | "bar"
                    | "scatter"
                    | "histogram"
                    | "tile"
                    | "area"
                    | "point"
            )
        })
        .collect()
});

// The receiver of `with` determines which set of fields is legal.
static WITH_OPTIONS: LazyLock<Vec<&str>> = LazyLock::new(|| {
    let mut names = NAMED_OPTIONS.clone();
    for &field in tip::FIELDS.iter().chain(mark::FIELDS) {
        if !names.contains(&field) {
            names.push(field);
        }
    }
    names
});

/// HelixExpr appends an ordered association list to the positional
/// arguments of precisely these functions, even when that list is empty.
pub(super) fn named_arguments(name: &str) -> Option<&'static [&'static str]> {
    match name {
        "label" | "pin" | "p" | "collapse" | "hv" | "vh" | "sine" | "cosine" => None,
        "tip" => Some(tip::FIELDS),
        "mark" => Some(mark::FIELDS),
        "with" => Some(&WITH_OPTIONS),
        _ => arity(name).map(|_| NAMED_OPTIONS.as_slice()),
    }
}

pub(super) fn offset(base: &Value, by: &Value) -> Result<Value, String> {
    let mut graphic = Graphic::read(base)?;
    graphic.check_position()?;
    graphic.keys(0, 0)?;
    graphic.shift(by)?;
    Ok(graphic.value())
}

pub(super) enum Argument {
    Named(String, Option<usize>),
    FirstString(usize),
}

pub(super) struct CallError {
    pub argument: Option<Argument>,
    pub msg: String,
}

impl CallError {
    fn named(key: &str, msg: String) -> Self {
        Self {
            argument: Some(Argument::Named(key.into(), None)),
            msg,
        }
    }
}

impl From<String> for CallError {
    fn from(msg: String) -> Self {
        Self {
            argument: None,
            msg,
        }
    }
}

fn formula(kind: &str, text: &str) -> Result<ast::Formula, (usize, String)> {
    match kind {
        "chem" => crate::chem::equation(text).map(|f| ast::Formula::Chem(f.into())),
        "math" => ast::Formula::tex(text, crate::tex::Mode::Math),
        "latex" => ast::Formula::tex(text, crate::tex::Mode::Text),
        _ => unreachable!(),
    }
}

pub(super) fn call(name: &str, args: &[Value]) -> Result<Value, CallError> {
    let (args, named) = if named_arguments(name).is_some() {
        let Some((List(named), args)) = args.split_last() else {
            return Err(format!("Expected drawing options for `{name}`").into());
        };
        (args, named.as_slice())
    } else {
        (args, &[][..])
    };
    let mut graphic = match (name, args) {
        ("tip", [shape]) => {
            return tip::call(Graphic::new("tip", &[("shape", shape)]), named);
        }
        ("mark", [shape]) => {
            return mark::call(Graphic::new("mark", &[("shape", shape)]), named);
        }
        ("with", [base]) => {
            let mut graphic = Graphic::read(base)?;
            if graphic.kind == "tip" {
                tip::specification(&graphic)?;
                return tip::call(graphic, named);
            }
            if graphic.kind == "mark" {
                mark::specification(&graphic)?;
                return mark::call(graphic, named);
            }
            graphic.check_position()?;
            graphic.keys(0, 0)?;
            graphic.apply(named, true)?;
            return Ok(graphic.value());
        }
        (_, [base, rest @ ..])
            if kind(base).is_some_and(|owner| options::repeated(owner, name)) =>
        {
            let mut graphic = Graphic::read(base)?;
            graphic.check_position()?;
            graphic.keys(0, 0)?;
            let item = match rest {
                [value] if named.is_empty() => value.clone(),
                [] if !named.is_empty() => {
                    let mut opts = Graphic::new("options", &[]);
                    opts.apply(named, false)?;
                    opts.value()
                }
                _ => {
                    return Err(format!(
                        "Expected one value or named arguments for `{name}`"
                    )
                    .into());
                }
            };
            graphic.append(name, item)?;
            return Ok(graphic.value());
        }
        ("options" | "arc" | "wedge" | "project", []) => Graphic::new(name, &[]),
        ("group" | "paths", []) => Graphic::new(name, &[("children", &Value::Null)]),
        ("group" | "paths", [children @ List(_)]) => {
            Graphic::new(name, &[("children", children)])
        }
        ("tree", [at, newick]) => Graphic::new(name, &[("at", at), ("newick", newick)]),
        ("usepic", [pic]) => Graphic::new(name, &[("pic", pic)]),
        ("row", [at, pieces]) => Graphic::new(name, &[("at", at), ("pieces", pieces)]),
        ("edges", [at, arms]) => Graphic::new(name, &[("at", at), ("arms", arms)]),
        ("chem" | "math" | "latex", [body]) => {
            // Validate at the call site while the argument span is available.
            formula(name, string(body)?).map_err(|(at, msg)| CallError {
                argument: Some(Argument::FirstString(at)),
                msg,
            })?;
            Graphic::new("options", &[(name, body)])
        }
        ("text", [body]) => {
            string(body)?;
            Graphic::new("options", &[(name, body)])
        }
        ("arm", [at]) => Graphic::new(name, &[("at", at)]),
        ("arc" | "wedge", [center]) => Graphic::new(name, &[("at", center)]),
        ("line" | "curve" | "spline", [_, ..]) => {
            Graphic::new(name, &[("points", &paths::points(args)?)])
        }
        ("hv" | "vh" | "sine" | "cosine", [at]) => Graphic::new(name, &[("at", at)]),
        ("bend" | "parabola" | "brace" | "grid" | "meet" | "chart", [a, b]) => {
            Graphic::new(name, &[("a", a), ("b", b)])
        }
        ("grid", [a, b, step]) => {
            Graphic::new(name, &[("a", a), ("b", b), ("step", step)])
        }
        ("boolean", [op, a, b]) => Graphic::new(name, &[("op", op), ("a", a), ("b", b)]),
        ("svg", [d]) => Graphic::new(name, &[("d", d)]),
        ("rect", [a, b]) => {
            Graphic::new(name, &[("at", &List([a.clone(), b.clone()].into()))])
        }
        ("circle" | "rect" | "ellipse" | "point", [at]) => {
            Graphic::new(name, &[("at", at)])
        }
        ("circle", [at, r]) => Graphic::new(name, &[("at", at), ("r", r)]),
        ("point", [at, label]) if kind(at).is_none() => {
            Graphic::new(name, &[("at", at), ("name", label)])
        }
        ("text" | "math" | "chem" | "latex", [at, body]) if kind(at).is_none() => {
            Graphic::new(name, &[("at", at), ("text", body)])
        }
        _ => {
            return Err(
                format!("Invalid arguments for drawing function `{name}`").into()
            );
        }
    };
    graphic.check_position()?;
    // Positional shorthand can supply options such as radius or grid step.
    // The contents of an unpositioned label were checked with their source span.
    if graphic.kind != "options" {
        graphic.keys(0, 0)?;
    }
    graphic.apply(named, false)?;
    Ok(graphic.value())
}

pub(super) fn page(value: &Value, line: u32, col: u32) -> Result<Stmt, String> {
    if kind(value) != Some("options") {
        return Err("`page` requires an options value from `options()`.".into());
    }
    let mut keys = Graphic::read(value)?.keys(line, col)?;
    let bbox = take_key(&mut keys, "bbox").map(|key| {
        let Some(ast::Value::Corners(pair)) = key.value else {
            unreachable!("validated page corners")
        };
        *pair
    });
    let left = paths::number(&mut keys, "left")?;
    let right = paths::number(&mut keys, "right")?;
    if let Some(key) = keys.first() {
        return Err(format!(
            "`page` accepts only `bbox`, `left` and `right`. Unexpected option `{}`.",
            key.name
        ));
    }
    if bbox.is_none() && left.is_none() && right.is_none() {
        return Err("`page` requires `bbox`, `left` or `right`.".into());
    }
    Ok(Stmt::Page {
        bbox,
        left,
        right,
        line,
    })
}

pub(super) enum DrawError {
    Invalid(String),
    Input(String, usize, String),
}

impl From<String> for DrawError {
    fn from(msg: String) -> Self {
        Self::Invalid(msg)
    }
}

impl From<&str> for DrawError {
    fn from(msg: &str) -> Self {
        Self::Invalid(msg.to_owned())
    }
}

impl DrawError {
    pub(super) fn location(self, site: &Site, byte: usize) -> (usize, String) {
        match self {
            Self::Invalid(msg) => (byte, msg),
            Self::Input(kind, offset, msg) => (site.input_byte(&kind, offset), msg),
        }
    }
}

pub(super) fn draw(
    value: &Value,
    block: Option<Vec<Stmt>>,
    index: &mut SourceIndex,
    at: (u32, u32),
    depth: usize,
    site: Option<&Site>,
) -> Result<Vec<Stmt>, DrawError> {
    let graphic = Graphic::read(value)?;
    let (line, col) = at;
    if block.is_some() && !matches!(graphic.kind, "group" | "paths") {
        return Err(format!(
            "Only `group` and `paths` accept a drawing block. Found `{}`.",
            graphic.kind
        )
        .into());
    }
    let mut keys = graphic.keys(line, col)?;
    if graphic.kind != "edges" {
        mark::count(&keys, index)?;
    }
    if let Some(site) = site {
        site.keys(graphic.kind, index, &mut keys);
    }
    let statement = match graphic.kind {
        "options" => return Err("An options record cannot be drawn by itself".into()),
        "arm" => return Err("An arm belongs in `edges`.".into()),
        kind @ ("math" | "latex" | "chem") => {
            let at = coordinates::position(&graphic.fields["at"])?;
            let body = &graphic.fields["text"];
            let printed;
            let text = if kind == "math" {
                check_body(body)?;
                printed = ast::printed_label(body.clone(), &mut keys)?;
                &printed
            } else {
                string(body)?
            };
            let formula = formula(kind, text)
                .map_err(|(offset, msg)| DrawError::Input(kind.into(), offset, msg))?;
            Stmt::Math {
                at,
                formula,
                keys,
                line,
            }
        }
        "svg" => {
            let d = string(&graphic.fields["d"])?;
            let subpaths = super::svg_path::parse(d).map_err(|(offset, msg)| {
                DrawError::Input(
                    "svg".into(),
                    offset,
                    format!("SVG path: {msg} (byte {offset})"),
                )
            })?;
            Stmt::SvgPath {
                subpaths,
                keys,
                line,
            }
        }
        "tree" => Stmt::Tree {
            at: coordinates::position(&graphic.fields["at"])?,
            newick: string(&graphic.fields["newick"])?.into(),
            keys,
            line,
        },
        "chart" => {
            let (a, b) = graphic.pair()?;
            symbol::prepare(&mut keys, index)?;
            Stmt::Chart { a, b, keys, line }
        }
        "group" | "paths" => graphic.group(keys, block, index, at, depth)?,
        "usepic" => {
            let pic = string(&graphic.fields["pic"])?;
            let body = index.instance(pic, line, depth)?;
            Stmt::Group { body, keys, line }
        }
        "row" => graphic.row(keys, index, at)?,
        "edges" => return Ok(graphic.edges(keys, index, at)?),
        "project" => return Ok(project::expand(keys)?),
        "hv" | "vh" | "sine" | "cosine" => {
            return Err(format!("`{}` is a segment of a `line`", graphic.kind).into());
        }
        "circle" | "point" | "rect" | "ellipse" | "text" => graphic.shape(keys, line)?,
        _ => graphic.path(keys, line)?,
    };
    Ok(vec![statement])
}

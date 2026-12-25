//! The HelixLang compiler behind a C ABI, for `wasm32-unknown-unknown`.
//!
//! No `wasm-bindgen`: the library's whole surface is `&str → String`, so a few
//! C ABI functions and length-prefixed buffers are enough, and the caller
//! stays a plain `WebAssembly.instantiate` in JS.
//!
//! `helixlang` is linked with `default-features = false`, which drops the `cli`
//! feature — the only place in the crate that touches the filesystem
//! (`src/bin/hxs.rs`). Nothing here reads a file or opens a socket; the fonts
//! arrive through `include_bytes!` inside the library.
//!
//! Buffer protocol: every compile entry returns a pointer to
//! `[u32 little-endian byte length][UTF-8 JSON]`. Free it with
//! `hxs_free(ptr, 4 + len)`.
//!
//! The `_with_data` entries take a second buffer holding a restricted JSON
//! envelope: `{"tables":{"name":"tsv…"},"vars":{…}}`. Tables are read with
//! [`helixlang::table::read_value`] under their key. Variables preserve nulls,
//! booleans, integers, floats, text, nested arrays and records.
//! Optional `entry` and `files` supply a virtual project for imports.
//! Word, point and polyline tags remain available for drawing inputs.

use std::cell::RefCell;
use std::collections::BTreeMap;

use helixlang::{
    compile_with_source_map, execute_with_font, expr::Value, svg, Execution, Font,
    Record, SourceOrigin, Var, Vars,
};

const HEADER: usize = 4;
// JS writes directly to a live allocation. Moving a Vec into this list keeps
// its byte storage at the same address. Only the allocating instance owns it.
thread_local! {
    static BUFFERS: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
}

fn store(mut bytes: Vec<u8>) -> *mut u8 {
    let ptr = bytes.as_mut_ptr();
    BUFFERS.with_borrow_mut(|list| list.push(bytes));
    ptr
}

#[no_mangle]
pub extern "C" fn hxs_alloc(len: usize) -> *mut u8 {
    let mut bytes = Vec::new();
    if len == 0 || bytes.try_reserve_exact(len).is_err() {
        return std::ptr::null_mut();
    }
    bytes.resize(len, 0);
    store(bytes)
}

/// Release a previously returned allocation, including its header if present.
#[no_mangle]
pub extern "C" fn hxs_free(ptr: *mut u8, len: usize) {
    BUFFERS.with_borrow_mut(|list| {
        if let Some(i) = list
            .iter()
            .position(|b| b.as_ptr() == ptr && b.len() == len)
        {
            list.swap_remove(i);
        }
    });
}

/// Compiles one source. Returns `[len][json]`, or null if allocation failed.
///
/// Success includes `svg`, `w`, `h`, `has_drawing` and `result`. A result is
/// `{"type":"int","text":"42"}` or JSON null for no return value.
/// Failure gives `{"ok":false,"diagnostics":[{"line":…,"col":…,"msg":"…"}]}`.
#[no_mangle]
pub extern "C" fn hxs_compile(ptr: *const u8, len: usize) -> *mut u8 {
    compile_data_entry(ptr, len, std::ptr::null(), 0, false)
}

/// Compiles one source and tags SVG items with their source line and `each` copy.
/// Returns `[len][json]`, or null if allocation failed.
#[no_mangle]
pub extern "C" fn hxs_compile_traced(ptr: *const u8, len: usize) -> *mut u8 {
    compile_data_entry(ptr, len, std::ptr::null(), 0, true)
}

/// [`hxs_compile`] with variables and tables read from a JSON data buffer.
#[no_mangle]
pub extern "C" fn hxs_compile_with_data(
    ptr: *const u8,
    len: usize,
    data_ptr: *const u8,
    data_len: usize,
) -> *mut u8 {
    compile_data_entry(ptr, len, data_ptr, data_len, false)
}

/// [`hxs_compile_traced`] with variables and tables read from a JSON data buffer.
#[no_mangle]
pub extern "C" fn hxs_compile_traced_with_data(
    ptr: *const u8,
    len: usize,
    data_ptr: *const u8,
    data_len: usize,
) -> *mut u8 {
    compile_data_entry(ptr, len, data_ptr, data_len, true)
}

fn input<'a>(
    buffers: &'a [Vec<u8>],
    ptr: *const u8,
    len: usize,
    kind: &str,
) -> Result<&'a str, String> {
    let bytes = buffers
        .iter()
        .find(|b| b.as_ptr() == ptr)
        .and_then(|b| b.get(..len))
        .ok_or_else(|| format!("Invalid {kind} buffer"))?;
    std::str::from_utf8(bytes)
        .map_err(|e| format!("Invalid UTF-8 in {kind} buffer: {e}"))
}

fn compile_data_entry(
    ptr: *const u8,
    len: usize,
    data_ptr: *const u8,
    data_len: usize,
    traced: bool,
) -> *mut u8 {
    let result: Result<String, String> = BUFFERS.with_borrow(|list| {
        let src = input(list, ptr, len, "source")?;
        if data_len == 0 {
            return Ok(finish(src, &Vars::new(), traced));
        }
        let text = input(list, data_ptr, data_len, "data")?;
        let mut data = parse_data(text).map_err(|e| format!("Data: {e}"))?;
        let Some(entry) = data.entry else {
            return Ok(finish(src, &data.vars, traced));
        };
        if data.files.insert(entry.clone(), src.into()).is_some() {
            return Err("Data: duplicate entry file".into());
        }
        Ok(
            match helixlang::compile_files(
                &entry,
                &data.files,
                &data.vars,
                Font::builtin(),
            ) {
                Ok(mapped) => {
                    success_json(mapped.execution(), traced.then(|| mapped.origins()))
                }
                Err(errors) => {
                    let items = errors
                        .iter()
                        .map(|e| {
                            format!(
                                r#"{{"file":"{}","line":{},"col":{},"msg":"{}"}}"#,
                                esc(&e.file),
                                e.diag.line,
                                e.diag.col,
                                esc(&e.diag.msg)
                            )
                        })
                        .collect::<Vec<_>>();
                    format!(r#"{{"ok":false,"diagnostics":[{}]}}"#, items.join(","))
                }
            },
        )
    });
    out(&result.unwrap_or_else(|e| error_json(&e)))
}

fn finish(src: &str, vars: &Vars, traced: bool) -> String {
    if traced {
        match compile_with_source_map(src, vars, Font::builtin()) {
            Ok(mapped) => success_json(mapped.execution(), Some(mapped.origins())),
            Err(diags) => diagnostics_json(&diags),
        }
    } else {
        match execute_with_font(src, vars, Font::builtin()) {
            Ok(run) => success_json(&run, None),
            Err(diags) => diagnostics_json(&diags),
        }
    }
}

fn success_json(run: &Execution, origins: Option<&[SourceOrigin]>) -> String {
    let result = match run.result_text() {
        Ok(Some(text)) => {
            let value = run.result.as_ref().expect("a formatted value has a result");
            format!(
                r#"{{"type":"{}","text":"{}"}}"#,
                value.type_name(),
                esc(&text)
            )
        }
        Ok(None) => "null".to_owned(),
        Err(kind) => {
            return error_json(&format!("Cannot display program result ({kind:?})"))
        }
    };
    let fig = &run.figure;
    let (w, h) = fig.size();
    let mut json = format!(
        r#"{{"ok":true,"w":{w:.2},"h":{h:.2},"has_drawing":{},"result":{result},"diagnostics":[],"#,
        run.has_drawing()
    );
    if let Some(origins) = origins {
        let traced = svg::to_svg_with_source_map(fig, origins)
            .expect("compiler source map matches figure items");
        json.push_str(&format!(r#""svg":"{}","plain_svg":"#, esc(&traced)));
    } else {
        json.push_str(r#""svg":"#);
    }
    json.push_str(&format!(r#""{}"}}"#, esc(&svg::to_svg(fig))));
    json
}

fn diagnostics_json(diags: &[helixlang::Diag]) -> String {
    let items: Vec<String> = diags
        .iter()
        .map(|d| {
            format!(
                "{{\"line\":{},\"col\":{},\"msg\":\"{}\"}}",
                d.line,
                d.col,
                esc(&d.msg)
            )
        })
        .collect();
    format!("{{\"ok\":false,\"diagnostics\":[{}]}}", items.join(","))
}

fn error_json(msg: &str) -> String {
    format!(
        "{{\"ok\":false,\"diagnostics\":[{{\"line\":1,\"col\":1,\"msg\":\"{}\"}}]}}",
        esc(msg)
    )
}

fn out(body: &str) -> *mut u8 {
    let mut bytes = Vec::new();
    let Ok(len) = u32::try_from(body.len()) else {
        return std::ptr::null_mut();
    };
    if bytes.try_reserve_exact(HEADER + body.len()).is_err() {
        return std::ptr::null_mut();
    }
    bytes.extend_from_slice(&len.to_le_bytes());
    bytes.extend_from_slice(body.as_bytes());
    store(bytes)
}

/// Minimal JSON string escaping: quotes, backslash and control characters.
fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

/* ---------- restricted JSON data envelope ---------- */

#[derive(Debug)]
enum Json {
    Scalar(Value),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

#[cfg(test)]
fn vars_from_json(text: &str) -> Result<Vars, String> {
    Ok(parse_data(text)?.vars)
}

struct Data {
    vars: Vars,
    entry: Option<String>,
    files: BTreeMap<String, String>,
}
fn parse_data(text: &str) -> Result<Data, String> {
    let mut entry = None;
    let mut files = BTreeMap::new();
    let value = JsonParser::new(text).parse()?;
    let fields = match value {
        Json::Obj(fields) => fields,
        _ => return Err(
            "expected a JSON object with optional `tables`, `vars`, `entry` and `files`"
                .into(),
        ),
    };
    let has_files = fields.contains_key("files");
    let mut vars = Vars::new();
    for (key, value) in fields {
        match key.as_str() {
            "entry" => {
                let Json::Str(name) = value else {
                    return Err("Expected a string for `entry`".into());
                };
                entry = Some(name);
            }
            "files" => {
                let Json::Obj(entries) = value else {
                    return Err("Expected an object for `files`".into());
                };
                for (name, text) in entries {
                    let Json::Str(source) = text else {
                        return Err(format!("Expected source text for {name}"));
                    };
                    files.insert(name, source);
                }
            }
            "tables" => {
                let Json::Obj(tables) = value else {
                    return Err(
                        "`tables` must be an object mapping names to TSV text".into()
                    );
                };
                for (name, value) in tables {
                    let Json::Str(tsv) = value else {
                        return Err(format!(
                            "table `{name}` must be a string holding tab-separated text"
                        ));
                    };
                    let table = helixlang::table::read_value(&tsv)
                        .map_err(|e| format!("table `{name}`: {e}"))?;
                    insert(&mut vars, name, table.into())?;
                }
            }
            "vars" => {
                let Json::Obj(entries) = value else {
                    return Err(
                        "`vars` must be an object mapping names to values".into()
                    );
                };
                for (name, value) in entries {
                    let value = to_var(&name, value)?;
                    insert(&mut vars, name, value)?;
                }
            }
            other => {
                return Err(format!(
                    "unknown field `{other}`: expected `tables`, `vars`, `entry` or `files`"
                ));
            }
        }
    }
    if entry.is_none() && has_files {
        return Err("Missing `entry` for project files".into());
    }
    Ok(Data { vars, entry, files })
}

fn insert(vars: &mut Vars, name: String, value: Var) -> Result<(), String> {
    if vars.contains_key(&name) {
        return Err(format!("Duplicate input `{name}`"));
    }
    vars.insert(name, value);
    Ok(())
}

fn to_record(fields: BTreeMap<String, Json>) -> Result<Record, String> {
    fields
        .into_iter()
        .map(|(name, value)| {
            let var = to_var(&name, value)?;
            Ok((name, var))
        })
        .collect()
}

fn to_var(name: &str, value: Json) -> Result<Var, String> {
    Ok(match value {
        Json::Scalar(v) => Var::Value(v),
        Json::Str(s) => Var::Text(s),
        Json::Arr(items) => {
            let mut values = Vec::with_capacity(items.len());
            for item in items {
                // Array objects are records even when a sibling is a scalar.
                // A column called "point" or "word" must keep its name.
                let var = match item {
                    Json::Obj(fields) => Var::Record(to_record(fields)?),
                    other => to_var(name, other)?,
                };
                values.push(Value::from(&var));
            }
            Var::Value(Value::List(values.into()))
        }
        Json::Obj(mut fields) => {
            if fields.len() == 1 {
                if let Some(word) = fields.remove("word") {
                    let Json::Str(text) = word else {
                        return Err(format!(
                            "`word` in variable `{name}` must be a string"
                        ));
                    };
                    return Ok(Var::Word(text));
                }
                if let Some(point) = fields.remove("point") {
                    let (x, y) = as_pair(name, &point)?;
                    return Ok(Var::Point(x, y));
                }
                if let Some(line) = fields.remove("polyline") {
                    let Json::Arr(points) = line else {
                        return Err(format!("`polyline` in variable `{name}` requires an array of points"));
                    };
                    return Ok(Var::Polyline(
                        points
                            .iter()
                            .map(|p| as_pair(name, p))
                            .collect::<Result<_, _>>()?,
                    ));
                }
            }
            Var::Record(to_record(fields)?)
        }
    })
}

fn as_pair(name: &str, value: &Json) -> Result<(f32, f32), String> {
    let error = || format!("variable `{name}` expects a finite [x,y] pair");
    let Json::Arr(pair) = value else {
        return Err(error());
    };
    let [Json::Scalar(x), Json::Scalar(y)] = pair.as_slice() else {
        return Err(error());
    };
    let coordinate = |v: &Value| {
        v.as_f64()
            .map(|n| n as f32)
            .filter(|n| n.is_finite())
            .ok_or_else(error)
    };
    Ok((coordinate(x)?, coordinate(y)?))
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> JsonParser<'a> {
    fn new(text: &'a str) -> Self {
        JsonParser {
            bytes: text.as_bytes(),
            at: 0,
        }
    }

    fn parse(mut self) -> Result<Json, String> {
        let value = self.value(0)?;
        self.space();
        if self.at != self.bytes.len() {
            return Err(format!(
                "unexpected text after the JSON value at byte {}",
                self.at
            ));
        }
        Ok(value)
    }

    fn space(&mut self) {
        while self.at < self.bytes.len()
            && matches!(self.bytes[self.at], b' ' | b'\t' | b'\n' | b'\r')
        {
            self.at += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn expect(&mut self, byte: u8) -> Result<(), String> {
        if self.peek() == Some(byte) {
            self.at += 1;
            Ok(())
        } else {
            Err(format!("expected `{}` at byte {}", byte as char, self.at))
        }
    }

    fn value(&mut self, depth: usize) -> Result<Json, String> {
        // The envelope and input map surround the expression value.
        if depth > helixlang::expr::MAX_DEPTH + 2 {
            return Err(format!("JSON nesting limit exceeded at byte {}", self.at));
        }
        self.space();
        match self.peek() {
            Some(b'{') => self.object(depth + 1),
            Some(b'[') => self.array(depth + 1),
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') => {
                self.literal("true")?;
                Ok(Json::Scalar(Value::Bool(true)))
            }
            Some(b'f') => {
                self.literal("false")?;
                Ok(Json::Scalar(Value::Bool(false)))
            }
            Some(b'n') => {
                self.literal("null")?;
                Ok(Json::Scalar(Value::Null))
            }
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(other) => Err(format!(
                "unexpected `{}` at byte {}",
                other as char, self.at
            )),
            None => Err("unexpected end of JSON data".into()),
        }
    }

    fn literal(&mut self, word: &str) -> Result<(), String> {
        if self.bytes[self.at..].starts_with(word.as_bytes()) {
            self.at += word.len();
            Ok(())
        } else {
            Err(format!("expected `{word}` at byte {}", self.at))
        }
    }

    fn digits(&mut self) -> Result<(), String> {
        let start = self.at;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        if self.at == start {
            return Err(format!("invalid number: expected a digit at byte {start}"));
        }
        Ok(())
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.at;
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        let integer = self.at;
        self.digits()?;
        if self.bytes[integer] == b'0' && self.at > integer + 1 {
            return Err(format!("invalid number: leading zero at byte {integer}"));
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            self.digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            self.digits()?;
        }
        let text = std::str::from_utf8(&self.bytes[start..self.at])
            .map_err(|_| "invalid number".to_string())?;
        let invalid = || format!("invalid number `{text}` at byte {start}");
        let value = if text.contains(['.', 'E', 'e']) {
            let n = text
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or_else(invalid)?;
            Value::Float(n)
        } else {
            Value::Int(text.parse::<i64>().map_err(|_| invalid())?)
        };
        Ok(Json::Scalar(value))
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let Some(byte) = self.peek() else {
                return Err("unterminated JSON string".into());
            };
            self.at += 1;
            match byte {
                b'"' => return Ok(out),
                b'\\' => {
                    let Some(esc) = self.peek() else {
                        return Err("unterminated JSON escape".into());
                    };
                    self.at += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.hex4()?;
                            if (0xd800..=0xdbff).contains(&code) {
                                if self.peek() == Some(b'\\') {
                                    self.at += 1;
                                    if self.peek() == Some(b'u') {
                                        self.at += 1;
                                        let low = self.hex4()?;
                                        if (0xdc00..=0xdfff).contains(&low) {
                                            let cp = 0x10000
                                                + ((code - 0xd800) << 10)
                                                + (low - 0xdc00);
                                            if let Some(ch) = char::from_u32(cp) {
                                                out.push(ch);
                                                continue;
                                            }
                                        }
                                    }
                                }
                                return Err("invalid UTF-16 surrogate pair".into());
                            }
                            let Some(ch) = char::from_u32(code) else {
                                return Err("invalid Unicode escape".into());
                            };
                            out.push(ch);
                        }
                        other => {
                            return Err(format!(
                                "unsupported JSON escape `\\{}`",
                                other as char
                            ));
                        }
                    }
                }
                0..=0x1f => return Err("control character in JSON string".into()),
                _ => {
                    // The bytes come from a valid UTF-8 source string, so a
                    // multi-byte character can be read from the original slice.
                    let start = self.at - 1;
                    let width = utf8_width(byte);
                    if start + width > self.bytes.len() {
                        return Err("truncated UTF-8 sequence in JSON string".into());
                    }
                    let text = std::str::from_utf8(&self.bytes[start..start + width])
                        .map_err(|_| "invalid UTF-8 in JSON string".to_string())?;
                    out.push_str(text);
                    self.at = start + width;
                }
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, String> {
        if self.at + 4 > self.bytes.len() {
            return Err("truncated Unicode escape".into());
        }
        let text = std::str::from_utf8(&self.bytes[self.at..self.at + 4])
            .map_err(|_| "invalid Unicode escape".to_string())?;
        let value = u32::from_str_radix(text, 16)
            .map_err(|_| format!("invalid Unicode escape `{text}`"))?;
        self.at += 4;
        Ok(value)
    }

    fn array(&mut self, depth: usize) -> Result<Json, String> {
        self.expect(b'[')?;
        let mut items = Vec::new();
        self.space();
        if self.peek() == Some(b']') {
            self.at += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.value(depth)?);
            self.space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    return Ok(Json::Arr(items));
                }
                _ => return Err(format!("expected `,` or `]` at byte {}", self.at)),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Json, String> {
        self.expect(b'{')?;
        let mut fields = BTreeMap::new();
        self.space();
        if self.peek() == Some(b'}') {
            self.at += 1;
            return Ok(Json::Obj(fields));
        }
        loop {
            self.space();
            let key = self.string()?;
            self.space();
            self.expect(b':')?;
            let value = self.value(depth)?;
            if fields.insert(key.clone(), value).is_some() {
                return Err(format!("Duplicate JSON key `{key}`"));
            }
            self.space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    return Ok(Json::Obj(fields));
                }
                _ => return Err(format!("expected `,` or `}}` at byte {}", self.at)),
            }
        }
    }
}

fn utf8_width(byte: u8) -> usize {
    if byte & 0x80 == 0 {
        1
    } else if byte & 0xe0 == 0xc0 {
        2
    } else if byte & 0xf0 == 0xe0 {
        3
    } else {
        4
    }
}
#[cfg(test)]
mod tests;

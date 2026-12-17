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
//! [`helixlang::table::read`] under their key; variables accept numbers,
//! strings, runs (`["a","b"]`, `[1,2]`, or `[[x,y],…]`), and the tagged objects
//! `{"word":"accent"}`, `{"polyline":[[x,y],…]}`, and `{"point":[x,y]}`.

use std::alloc::{alloc, dealloc, Layout};

use helixlang::{Font, Vars, Var, compile_with_font, compile_with_source_map, svg};

const HEADER: usize = 4;
const ALIGN: usize = 8;

#[no_mangle]
pub extern "C" fn hxs_alloc(len: usize) -> *mut u8 {
    if len == 0 {
        return std::ptr::null_mut();
    }
    let layout = Layout::from_size_align(len, ALIGN).expect("layout");
    unsafe { alloc(layout) }
}

/// `len` is the whole allocation (header included), the same number passed in.
#[no_mangle]
pub extern "C" fn hxs_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    let layout = Layout::from_size_align(len, ALIGN).expect("layout");
    unsafe { dealloc(ptr, layout) }
}

/// Compiles one source. Returns `[len][json]`, or null if allocation failed.
///
/// JSON is `{"ok":true,"w":…,"h":…,"svg":"…","diagnostics":[]}` or
/// `{"ok":false,"diagnostics":[{"line":…,"col":…,"msg":"…"}]}`.
#[no_mangle]
pub extern "C" fn hxs_compile(ptr: *const u8, len: usize) -> *mut u8 {
    compile_entry(ptr, len, false)
}

/// Compiles one source and tags SVG items with their source line and `each` copy.
/// Returns `[len][json]`, or null if allocation failed.
#[no_mangle]
pub extern "C" fn hxs_compile_traced(ptr: *const u8, len: usize) -> *mut u8 {
    compile_entry(ptr, len, true)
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

fn compile_entry(ptr: *const u8, len: usize, traced: bool) -> *mut u8 {
    let src = match source(ptr, len) {
        Ok(src) => src,
        Err(json) => return out(&json),
    };
    finish(src, &Vars::new(), traced)
}

fn compile_data_entry(
    ptr: *const u8,
    len: usize,
    data_ptr: *const u8,
    data_len: usize,
    traced: bool,
) -> *mut u8 {
    let src = match source(ptr, len) {
        Ok(src) => src,
        Err(json) => return out(&json),
    };
    let vars = if data_len == 0 {
        Vars::new()
    } else {
        if data_ptr.is_null() {
            return out(&error_json("The data buffer is null"));
        }
        let raw = unsafe { std::slice::from_raw_parts(data_ptr, data_len) };
        let text = match std::str::from_utf8(raw) {
            Ok(text) => text,
            Err(e) => {
                return out(&error_json(&format!(
                    "Data is not valid UTF-8: {e}"
                )))
            }
        };
        match vars_from_json(text) {
            Ok(vars) => vars,
            Err(msg) => return out(&error_json(&format!("Data: {msg}"))),
        }
    };
    finish(src, &vars, traced)
}

fn source<'a>(ptr: *const u8, len: usize) -> Result<&'a str, String> {
    if ptr.is_null() {
        return Err(error_json("The source buffer is null"));
    }
    let raw = unsafe { std::slice::from_raw_parts(ptr, len) };
    std::str::from_utf8(raw)
        .map_err(|e| error_json(&format!("Source is not valid UTF-8: {e}")))
}

fn finish(src: &str, vars: &Vars, traced: bool) -> *mut u8 {
    let body = if traced {
        match compile_with_source_map(src, vars, &Font::builtin()) {
            Ok(mapped) => {
                let fig = mapped.figure();
                let (w, h) = fig.size();
                let svg = svg::to_svg_with_source_map(fig, mapped.origins())
                    .expect("compiler source map matches figure items");
                let plain_svg = svg::to_svg(fig);
                format!(
                    "{{\"ok\":true,\"w\":{w:.2},\"h\":{h:.2},\"svg\":\"{}\",\"plain_svg\":\"{}\",\"diagnostics\":[]}}",
                    esc(&svg),
                    esc(&plain_svg)
                )
            }
            Err(diags) => diagnostics_json(&diags),
        }
    } else {
        match compile_with_font(src, vars, &Font::builtin()) {
            Ok(fig) => {
                let (w, h) = fig.size();
                format!(
                    "{{\"ok\":true,\"w\":{w:.2},\"h\":{h:.2},\"svg\":\"{}\",\"diagnostics\":[]}}",
                    esc(&svg::to_svg(&fig))
                )
            }
            Err(diags) => diagnostics_json(&diags),
        }
    };
    out(&body)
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
    let bytes = body.as_bytes();
    let total = HEADER + bytes.len();
    let dst = hxs_alloc(total);
    if dst.is_null() {
        return dst;
    }
    unsafe {
        std::ptr::copy_nonoverlapping((bytes.len() as u32).to_le_bytes().as_ptr(), dst, HEADER);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst.add(HEADER), bytes.len());
    }
    dst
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
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

fn vars_from_json(text: &str) -> Result<Vars, String> {
    let value = JsonParser::new(text).parse()?;
    let fields = match value {
        Json::Obj(fields) => fields,
        _ => return Err("expected a JSON object with optional `tables` and `vars`".into()),
    };
    let mut vars = Vars::new();
    for (key, value) in fields {
        match key.as_str() {
            "tables" => {
                let Json::Obj(tables) = value else {
                    return Err("`tables` must be an object mapping names to TSV text".into());
                };
                for (name, value) in tables {
                    let Json::Str(tsv) = value else {
                        return Err(format!(
                            "table `{name}` must be a string holding tab-separated text"
                        ));
                    };
                    let table = helixlang::table::read(&tsv)
                        .map_err(|e| format!("table `{name}`: {e}"))?;
                    vars.insert(name, table.rows);
                }
            }
            "vars" => {
                let Json::Obj(entries) = value else {
                    return Err("`vars` must be an object mapping names to values".into());
                };
                for (name, value) in entries {
                    vars.insert(name.clone(), to_var(&name, &value)?);
                }
            }
            other => {
                return Err(format!(
                    "unknown field `{other}`: expected `tables` or `vars`"
                ));
            }
        }
    }
    Ok(vars)
}

fn to_var(name: &str, value: &Json) -> Result<Var, String> {
    Ok(match value {
        Json::Num(n) => Var::Num(*n),
        Json::Str(s) => Var::Text(s.clone()),
        Json::Bool(value) => {
            return Err(format!(
                "variable `{name}` is the boolean `{value}`; the language has no boolean slot"
            ));
        }
        Json::Arr(items) => {
            if items.is_empty() {
                return Err(format!(
                    "variable `{name}` is an empty array; its type cannot be inferred"
                ));
            }
            if items.iter().all(|item| matches!(item, Json::Num(_))) {
                Var::Nums(numbers(name, items)?)
            } else if items.iter().all(|item| matches!(item, Json::Str(_))) {
                Var::Texts(
                    items
                        .iter()
                        .map(|item| match item {
                            Json::Str(s) => s.clone(),
                            _ => unreachable!(),
                        })
                        .collect(),
                )
            } else if items.iter().all(|item| matches!(item, Json::Arr(pair) if pair.len() == 2 && pair.iter().all(|p| matches!(p, Json::Num(_)))))
            {
                Var::Points(points(name, items)?)
            } else if items.iter().all(|item| matches!(item, Json::Obj(_))) {
                let mut rows = Vec::new();
                for item in items {
                    let Json::Obj(fields) = item else {
                        unreachable!()
                    };
                    let mut row = std::collections::BTreeMap::new();
                    for (field, value) in fields {
                        row.insert(field.clone(), to_field(name, field, value)?);
                    }
                    rows.push(row);
                }
                Var::Records(rows)
            } else {
                return Err(format!(
                    "variable `{name}` is an array that is neither all numbers, all strings, all [x,y] pairs, nor all records"
                ));
            }
        }
        Json::Obj(fields) => {
            if fields.len() != 1 {
                return Err(format!(
                    "variable `{name}` is an object; write one of `{{\"word\":…}}`, `{{\"point\":[x,y]}}`, or `{{\"polyline\":[[x,y],…]}}`"
                ));
            }
            let (tag, value) = &fields[0];
            match tag.as_str() {
                "word" => match value {
                    Json::Str(s) => Var::Word(s.clone()),
                    _ => return Err(format!("`word` in variable `{name}` must be a string")),
                },
                "point" => {
                    let pair = as_pair(name, value)?;
                    Var::Point(pair.0, pair.1)
                }
                "polyline" => {
                    let Json::Arr(items) = value else {
                        return Err(format!(
                            "`polyline` in variable `{name}` must be an array of [x,y] pairs"
                        ));
                    };
                    if !items.iter().all(
                        |item| matches!(item, Json::Arr(pair) if pair.len() == 2 && pair.iter().all(|p| matches!(p, Json::Num(_)))),
                    ) {
                        return Err(format!(
                            "`polyline` in variable `{name}` must be an array of [x,y] pairs"
                        ));
                    }
                    Var::Polyline(points(name, items)?)
                }
                other => {
                    return Err(format!(
                        "unknown tagged variable `{other}` in `{name}`: expected `word`, `point`, or `polyline`"
                    ));
                }
            }
        }
        other => {
            return Err(format!(
                "variable `{name}` has an unsupported value ({})",
                json_kind(other)
            ));
        }
    })
}

fn to_field(name: &str, field: &str, value: &Json) -> Result<Var, String> {
    match value {
        Json::Num(n) => Ok(Var::Num(*n)),
        Json::Str(s) => Ok(Var::Text(s.clone())),
        Json::Obj(fields) if fields.len() == 1 && fields[0].0 == "word" => {
            match &fields[0].1 {
                Json::Str(s) => Ok(Var::Word(s.clone())),
                _ => Err(format!(
                    "`word` in field `{field}` of variable `{name}` must be a string"
                )),
            }
        }
        _ => Err(format!(
            "field `{field}` in record variable `{name}` must be a number, a string, or {{\"word\":…}}"
        )),
    }
}

fn numbers(name: &str, items: &[Json]) -> Result<Vec<f32>, String> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let Json::Num(n) = item else {
            unreachable!()
        };
        let f = *n as f32;
        if !f.is_finite() {
            return Err(format!(
                "variable `{name}` holds a number that does not fit a 32-bit float"
            ));
        }
        out.push(f);
    }
    Ok(out)
}

fn points(name: &str, items: &[Json]) -> Result<Vec<(f32, f32)>, String> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.push(as_pair(name, item)?);
    }
    Ok(out)
}

fn as_pair(name: &str, value: &Json) -> Result<(f32, f32), String> {
    let Json::Arr(pair) = value else {
        return Err(format!("variable `{name}` expects [x, y] pairs"));
    };
    let [Json::Num(x), Json::Num(y)] = pair.as_slice() else {
        return Err(format!("variable `{name}` expects [x, y] pairs"));
    };
    let (x, y) = (*x as f32, *y as f32);
    if !x.is_finite() || !y.is_finite() {
        return Err(format!(
            "variable `{name}` holds a number that does not fit a 32-bit float"
        ));
    }
    Ok((x, y))
}

fn json_kind(value: &Json) -> &'static str {
    match value {
        Json::Null => "null",
        Json::Bool(_) => "boolean",
        Json::Num(_) => "number",
        Json::Str(_) => "string",
        Json::Arr(_) => "array",
        Json::Obj(_) => "object",
    }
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
        let value = self.value()?;
        self.space();
        if self.at != self.bytes.len() {
            return Err(format!("unexpected text after the JSON value at byte {}", self.at));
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
            Err(format!(
                "expected `{}` at byte {}",
                byte as char, self.at
            ))
        }
    }

    fn value(&mut self) -> Result<Json, String> {
        self.space();
        match self.peek() {
            Some(b'{') => self.object(),
            Some(b'[') => self.array(),
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') => {
                self.literal("true")?;
                Ok(Json::Bool(true))
            }
            Some(b'f') => {
                self.literal("false")?;
                Ok(Json::Bool(false))
            }
            Some(b'n') => {
                self.literal("null")?;
                Ok(Json::Null)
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
        let n = text
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .ok_or_else(|| format!("invalid number `{text}` at byte {start}"))?;
        Ok(Json::Num(n))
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

    fn array(&mut self) -> Result<Json, String> {
        self.expect(b'[')?;
        let mut items = Vec::new();
        self.space();
        if self.peek() == Some(b']') {
            self.at += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.value()?);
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

    fn object(&mut self) -> Result<Json, String> {
        self.expect(b'{')?;
        let mut fields = Vec::new();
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
            let value = self.value()?;
            fields.push((key, value));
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

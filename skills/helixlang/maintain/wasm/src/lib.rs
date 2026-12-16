//! The HelixLang compiler behind a C ABI, for `wasm32-unknown-unknown`.
//!
//! No `wasm-bindgen`: the library's whole surface is `&str → String`, so two
//! exported functions and a length-prefixed buffer are enough, and the caller
//! stays a plain `WebAssembly.instantiate` in JS.
//!
//! `helixlang` is linked with `default-features = false`, which drops the `cli`
//! feature — the only place in the crate that touches the filesystem
//! (`src/bin/hxs.rs`). Nothing here reads a file or opens a socket; the fonts
//! arrive through `include_bytes!` inside the library.
//!
//! Buffer protocol: `hxs_compile` returns a pointer to
//! `[u32 little-endian byte length][UTF-8 JSON]`. Free it with
//! `hxs_free(ptr, 4 + len)`.

use std::alloc::{alloc, dealloc, Layout};

use helixlang::{Font, Vars, compile_with_font, compile_with_source_map, svg};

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

fn compile_entry(ptr: *const u8, len: usize, traced: bool) -> *mut u8 {
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
    let raw = unsafe { std::slice::from_raw_parts(ptr, len) };
    let src = match std::str::from_utf8(raw) {
        Ok(s) => s,
        Err(e) => {
            return out(&format!(
                "{{\"ok\":false,\"diagnostics\":[{{\"line\":1,\"col\":1,\"msg\":\"{} {}\"}}]}}",
                "源码不是 UTF-8：",
                esc(&e.to_string())
            ))
        }
    };

    let body = if traced {
        match compile_with_source_map(src, &Vars::new(), &Font::builtin()) {
            Ok(mapped) => {
                let fig = mapped.figure();
                let (w, h) = fig.size();
                let svg = svg::to_svg_with_source_map(fig, mapped.origins())
                    .expect("compiler source map matches figure items");
                let plain_svg = svg::to_svg(fig);
                format!(
                    "{{\"ok\":true,\"w\":{w:.2},\"h\":{h:.2},\"svg\":\"{}\",\"plain_svg\":\"{}\",\"diagnostics\":[]}}",
                    esc(&svg), esc(&plain_svg)
                )
            }
            Err(diags) => diagnostics_json(&diags),
        }
    } else {
        match compile_with_font(src, &Vars::new(), Font::builtin()) {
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

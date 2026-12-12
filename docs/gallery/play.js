// The play page: load hxswasm.wasm, compile on every keystroke, show the figure.
//
// The module's ABI is plain C -- hxs_alloc / hxs_compile / hxs_free over a
// [u32 little-endian length][UTF-8 JSON] buffer -- so this file needs no
// wasm-bindgen glue. See wasm/src/lib.rs for the contract.
(function () {
  "use strict";

  var $ = function (id) { return document.getElementById(id); };
  var srcEl = $("src");
  var gutterEl = $("gutter");
  var figEl = $("fig");
  var statusEl = $("status");
  var diagsEl = $("diags");
  var infoEl = $("info");
  var fromEl = $("from");
  var fatalEl = $("fatal");

  var DEFAULT_SRC = [
    "// 改一个数字，右边的图会跟着动",
    "layer 0;",
    "rect (0, 0) (360, 240) fill=bg;",
    "",
    "style axis = stroke=text_secondary width=1.2 arrow=end;",
    "line (40, 40) (330, 40) style=axis;",
    "line (40, 40) (40, 210) style=axis;",
    "",
    "let r = 70;",
    "let deg = 35;",
    "point (120, 120) name=o;",
    "circle (o) r=$r stroke=accent width=1.6;",
    "wedge center=(o) inner=0 outer=$( $r / 2 ) from=0 to=$deg fill=match@0.2 stroke=none;",
    "",
    'text (205, 160) "改 deg 试试" size=13 color=text;',
    'math (205, 118) "\\sin 35^\\circ" size=16 color=accent anchor=base_west;'
  ].join("\n");

  var wasm = null;
  var ready = false;
  var lastGood = "";
  var seq = 0;
  var timer = 0;

  /* ---------- small helpers ---------- */

  function esc(s) {
    return String(s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
  }

  function setStatus(text, kind) {
    statusEl.textContent = text;
    statusEl.className = "status" + (kind ? " " + kind : "");
  }

  function fail(text) {
    ready = false;
    setStatus("编译器不可用", "warn");
    fatalEl.hidden = false;
    fatalEl.innerHTML = text;
  }

  // hxs numbers its mask/clip ids per document ("mask0", "clip1"), so a page
  // that shows more than one figure collides with itself. Prefix every id.
  function prepare(svg, prefix) {
    var s = svg.replace(/<script[\s\S]*?<\/script>/gi, "");
    s = s.replace(/\bid="([^"]+)"/g, function (m, id) {
      return 'id="' + prefix + "-" + id + '"';
    });
    s = s.replace(/url\(#([^)]+)\)/g, function (m, id) {
      return "url(#" + prefix + "-" + id + ")";
    });
    s = s.replace(/\b(xlink:)?href="#([^"]+)"/g, function (m, xl, id) {
      return (xl || "") + 'href="#' + prefix + "-" + id + '"';
    });
    return s;
  }

  /* ---------- the wasm boundary ---------- */

  function load() {
    if (typeof WebAssembly === "undefined") {
      fail("这个浏览器不支持 WebAssembly，换一个（Chrome / Edge / Firefox / Safari 的新版本都可以）。");
      return;
    }
    setStatus("正在加载编译器…（4.7 MB，只此一次）", "busy");

    fetch("hxswasm.wasm")
      .then(function (r) {
        if (!r.ok) throw new Error("hxswasm.wasm 返回 " + r.status);
        return r.arrayBuffer();
      })
      .then(function (bytes) {
        // The module imports seven wasm-bindgen symbols, pulled in by a
        // transitive dependency (js-sys / web-sys). The ABI above never takes
        // those JS-interop paths, so stubs are enough. If that ever stops being
        // true the compile call throws and `fail` says so -- it does not fail
        // silently.
        var stub = function () { return 0; };
        var ns = function () {
          return new Proxy({}, { get: function () { return stub; } });
        };
        return WebAssembly.instantiate(bytes, {
          __wbindgen_placeholder__: ns(),
          __wbindgen_externref_xform__: ns()
        });
      })
      .then(function (res) {
        wasm = res.instance.exports;
        ready = true;
        setStatus("编译器就绪", "ok");
        compile();
      })
      .catch(function (e) {
        fail(
          "<b>加载失败：</b><code>" + esc(e.message) + "</code><br>" +
          "这个页面需要从 http(s) 打开，<code>file://</code> 下取不到 <code>hxswasm.wasm</code>。" +
          "本地预览请用 <code>python -m http.server</code>。"
        );
      });
  }

  function callWasm(text) {
    var bytes = new TextEncoder().encode(text);
    var ptr = wasm.hxs_alloc(bytes.length);
    if (!ptr) return { ok: false, diagnostics: [{ line: 1, col: 1, msg: "内存分配失败" }] };
    new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);

    var res = wasm.hxs_compile(ptr, bytes.length);
    wasm.hxs_free(ptr, bytes.length);
    if (!res) return { ok: false, diagnostics: [{ line: 1, col: 1, msg: "编译器返回空指针" }] };

    // memory.buffer may have grown during the call: read everything fresh.
    var len = new DataView(wasm.memory.buffer).getUint32(res, true);
    var json = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, res + 4, len));
    wasm.hxs_free(res, 4 + len);
    return JSON.parse(json);
  }

  /* ---------- render ---------- */

  function compile() {
    if (!ready) return;
    window.clearTimeout(timer);

    var text = srcEl.value;
    var out;
    try {
      out = callWasm(text);
    } catch (e) {
      fail("编译时抛出异常：<code>" + esc(e.message) + "</code>");
      return;
    }

    renderDiags(out);

    if (out.ok) {
      lastGood = out.svg;
      figEl.innerHTML = prepare(out.svg, "p" + ++seq);
      figEl.classList.remove("stale");
      infoEl.textContent = out.w + " × " + out.h + " px · " +
        text.split("\n").length + " 行 · " + out.svg.length + " 字节 SVG";
    } else {
      figEl.classList.toggle("stale", !!lastGood);
      infoEl.textContent = lastGood ? "这一版编译没通过，图停在上一版" : "还没编译成功过";
    }
  }

  function renderDiags(out) {
    if (out.ok) {
      diagsEl.hidden = true;
      diagsEl.innerHTML = "";
      return;
    }
    diagsEl.hidden = false;
    diagsEl.innerHTML = out.diagnostics.map(function (d) {
      return '<li><button type="button" data-line="' + d.line + '" data-col="' + d.col + '">' +
        "<b>" + d.line + ":" + d.col + "</b> " + esc(d.msg) + "</button></li>";
    }).join("");
  }

  function schedule() {
    window.clearTimeout(timer);
    timer = window.setTimeout(compile, 220);
  }

  /* ---------- editor plumbing ---------- */

  function syncGutter() {
    var n = srcEl.value.split("\n").length;
    if (gutterEl.childElementCount !== n) {
      var html = "";
      for (var i = 1; i <= n; i++) html += "<span>" + i + "</span>";
      gutterEl.innerHTML = html;
    }
    gutterEl.scrollTop = srcEl.scrollTop;
  }

  function jumpTo(line, col) {
    var lines = srcEl.value.split("\n");
    var offset = 0;
    for (var i = 0; i < line - 1 && i < lines.length; i++) offset += lines[i].length + 1;
    var row = lines[line - 1] || "";
    offset += Math.max(0, Math.min(col - 1, row.length));
    srcEl.focus();
    srcEl.setSelectionRange(offset, offset);
    syncGutter();
  }

  /* ---------- deep link: play.html#coordinates-01 ---------- */

  function hashId() {
    var h = (location.hash || "").replace("#", "");
    return h.indexOf("play/") === 0 ? h.slice(5) : "";
  }

  function codeFromHash() {
    var id = hashId();
    if (!id || !window.HELIX_DATA) return null;
    var pages = window.HELIX_DATA.pages || [];
    for (var i = 0; i < pages.length; i++) {
      var figs = pages[i].figs || [];
      for (var j = 0; j < figs.length; j++) {
        if (figs[j].id === id) {
          fromEl.textContent = "来自 " + pages[i].title + " · " + figs[j].label;
          return figs[j].code;
        }
      }
    }
    return null;
  }

  /* ---------- wiring ---------- */

  srcEl.addEventListener("input", function () {
    syncGutter();
    schedule();
  });

  srcEl.addEventListener("scroll", function () {
    gutterEl.scrollTop = srcEl.scrollTop;
  });

  srcEl.addEventListener("keydown", function (e) {
    if ((e.metaKey || e.ctrlKey) && e.key === "Enter") {
      e.preventDefault();
      compile();
      return;
    }
    if (e.key === "Tab") {
      e.preventDefault();
      var at = srcEl.selectionStart;
      var v = srcEl.value;
      srcEl.value = v.slice(0, at) + "  " + v.slice(srcEl.selectionEnd);
      srcEl.setSelectionRange(at + 2, at + 2);
      syncGutter();
      schedule();
    }
  });

  diagsEl.addEventListener("click", function (e) {
    var btn = e.target.closest("button[data-line]");
    if (!btn) return;
    jumpTo(+btn.dataset.line, +btn.dataset.col);
  });

  $("copy").addEventListener("click", function () {
    if (!lastGood) return;
    navigator.clipboard.writeText(lastGood).then(
      function () { setStatus("SVG 已复制到剪贴板", "ok"); },
      function () { setStatus("浏览器不允许复制，请手动选中", "warn"); }
    );
  });

  $("download").addEventListener("click", function () {
    if (!lastGood) return;
    var blob = new Blob([lastGood], { type: "image/svg+xml" });
    var a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = "figure.svg";
    a.click();
    window.setTimeout(function () { URL.revokeObjectURL(a.href); }, 1000);
  });

  function reveal() {
    var host = document.getElementById("play");
    if (host) host.scrollIntoView({ block: "start" });
  }

  var linked = codeFromHash();
  srcEl.value = linked || DEFAULT_SRC;
  syncGutter();
  if (linked) reveal();

  // The compiler is 1.7 MB compressed: let the gallery paint first, then stream.
  window.setTimeout(load, 260);

  // A card's "编辑器" link points at #play/<fig id>: same page, no navigation.
  window.addEventListener("hashchange", function () {
    var code = codeFromHash();
    if (!code) return;
    srcEl.value = code;
    syncGutter();
    reveal();
    compile();
  });
})();

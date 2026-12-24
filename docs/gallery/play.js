// 在线编译：把 hxswasm.wasm 加载进来，每敲一次键就重编译一次，显示诊断。
//
// 模块的 ABI 是纯 C —— hxs_alloc / hxs_compile / hxs_compile_traced / hxs_free 配一个
// [u32 小端长度][UTF-8 JSON] 的缓冲区 —— 所以这里不需要 wasm-bindgen 胶水。
// 契约见生成它的 wasm/src/lib.rs。
(function () {
  "use strict";

  var $ = function (id) { return document.getElementById(id); };
  var srcEl = $("src");
  var gutterEl = $("gutter");
  var hlEl = $("hl");
  var figEl = $("fig");
  var outputEl = $("program-output");
  var typeEl = $("result-type");
  var valueEl = $("result-text");
  var statusEl = $("status");
  var diagsEl = $("diags");
  var fromEl = $("from");
  var fatalEl = $("fatal");
  var caretEl = $("caret");
  var metricsEl = $("metrics");
  var presetEl = $("preset");
  var liveEl = $("live");
  var traceEl = $("trace");
  var runEl = $("run");
  var dirtyEl = $("dirty");

  // The two controls are top-level bindings in the editable drawing.
  var DEFAULT_SRC = [
    '// 改 r 和 deg 这两个数，图形会跟着变',
    'layer 0;',
    '',
    'style axis = options() | stroke("text_secondary") | width(1) | arrow("end");',
    'style slice = options() | fill(alpha("accent",0.18)) | stroke("accent") | width(1.4);',
    '',
    'draw line([-132,0],[132,0]) | style("axis");',
    'draw line([0,-118],[0,118]) | style("axis");',
    '',
    '84 as @r;      // 圆和扇形的半径',
    '42 as @deg;    // 扇形张开到多少度',
    '',
    'draw wedge([0,0]) | inner(0) | outer(@r) | from(0) | to(@deg) | style("slice");',
    'draw circle([0,0],@r) | stroke("accent") | width(1.6);',
    '',
    'draw math([-64,46],q(\\sin\\theta)) | size(16) | color("accent");'
  ].join("\n");

  var wasmModule = null;
  var wasmModulePromise = null;
  var worker = null;
  var workerGeneration = 0;
  var workerReady = false;
  var workerBusy = false;
  var pendingJob = null;
  var ready = false;
  var loading = false;
  var lastGood = "";
  var seq = 0;
  var requestSeq = 0;
  var timer = 0;
  var caretLine = 1;
  var hoverLine = 0;
  var currentData = null;

  /* ---------- small helpers ---------- */

  function esc(s) {
    return String(s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
  }


  // The gallery cards share this lexical highlighter with the editor.
  // Leave validation and expression binding to the compiler.
  var HL_KEYWORD = new Set((
    "line hv vh sine cosine curve spline bend parabola brace row arc wedge rect circle ellipse grid " +
    "text draw math point meet tree chart group style layer spacing edges bbox trim clip paths svg " +
    "boolean project pic usepic each options span formula arm newline as and or not true false null if"
  ).split(" "));

  // The closing delimiter can be absent while editing. Opaque strings keep
  // both comments and variable references literal inside a text or math run.
  var HL_TOKEN = new RegExp([
    /\/\/[^\n]*/.source,
    /q\((?:[^\\)]|\\[\s\S])*\)?/.source,
    /"[^"]*"?|'[^']*'?/.source,
    /@(?:\d+|[\p{L}_][\p{L}\p{N}_]*|"[^"]*"?|'[^']*'?)/u.source,
    /-?\d+(?:\.\d+)?(?:[Ee][+-]?\d+)?/.source,
    /[\p{L}_][\p{L}\p{N}_]*(?:-\p{L}[\p{L}\p{N}_]*)*/u.source
  ].join("|"), "gu");

  function hlClassOf(tok, src, end) {
    var c = tok.charAt(0);
    if (c === "/") return "t-c";
    if (c === '"' || c === "'" || tok.startsWith("q(")) return "t-s";
    if (c === "@") return "t-v";
    if (c === "-" || (c >= "0" && c <= "9")) return "t-n";
    if ((tok === "style" || tok === "clip") && /\|\s*$/.test(src.slice(0, end - tok.length))) return "t-k";
    if (HL_KEYWORD.has(tok)) return "t-w";
    if (/^\s*\(/.test(src.slice(end))) return "t-k";
    return "";
  }

  function highlightHelix(src) {
    var out = "";
    var last = 0;
    var m;

    HL_TOKEN.lastIndex = 0;
    while ((m = HL_TOKEN.exec(src)) !== null) {
      var tok = m[0];
      var end = m.index + tok.length;
      var cls = hlClassOf(tok, src, end);
      out += esc(src.slice(last, m.index));
      // Cards wrap individual lines. Close and reopen a multiline token
      // so each line is a complete HTML fragment.
      var span = '<span class="' + cls + '">';
      out += cls ? span + esc(tok).split("\n").join("</span>\n" + span) + "</span>" : esc(tok);
      last = end;
      if (tok === "") HL_TOKEN.lastIndex++; // 保险：空匹配不前进会死循环
    }
    out += esc(src.slice(last));

    // 源码以换行结尾时，<pre> 不会多出一行，textarea 会——补一个换行对齐行高。
    if (src.charAt(src.length - 1) === "\n") out += "\n";
    return out;
  }

  window.HelixHL = { highlight: highlightHelix };

  function setStatus(text, kind) {
    statusEl.textContent = text;
    statusEl.className = "status" + (kind ? " " + kind : "");
  }

  function fail(text) {
    ready = false;
    loading = false;
    if (worker) worker.terminate();
    worker = null;
    workerGeneration++;
    workerReady = false;
    workerBusy = false;
    pendingJob = null;
    outputEl.hidden = true;
    setStatus("编译器不可用", "warn");
    fatalEl.hidden = false;
    fatalEl.innerHTML = text;
  }

  // 「实时」开着就每敲一次键重编译；关掉则等「编译」或 Ctrl+Enter。
  function liveOn() {
    return !liveEl || liveEl.checked;
  }

  function setDirty(on) {
    dirtyEl.hidden = !on;
    runEl.classList.toggle("dirty", on);
  }

  function size(n) {
    if (n < 1024) return n + " B";
    if (n < 1024 * 1024) return (n / 1024).toFixed(1) + " kB";
    return (n / 1048576).toFixed(1) + " MB";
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
    // 浅色主题下把颜色换一套（形状不动），见 theme.js
    return window.HelixTheme ? window.HelixTheme.colorize(s) : s;
  }

  /* ---------- the wasm boundary ---------- */

  function dataText(data) {
    if (!data) return "";
    return typeof data === "string" ? data : JSON.stringify(data);
  }

  function loadWasmModule() {
    if (wasmModule) return Promise.resolve(wasmModule);
    if (wasmModulePromise) return wasmModulePromise;
    if (typeof WebAssembly === "undefined") {
      return Promise.reject(new Error("WebAssembly is unavailable"));
    }
    if (location.protocol === "file:") {
      return Promise.reject(new Error("Open the gallery over HTTP to load hxswasm.wasm"));
    }

    wasmModulePromise = fetch("hxswasm.wasm?v=__WASM_VERSION__")
      .then(function (response) {
        if (!response.ok) throw new Error("hxswasm.wasm returned " + response.status);
        return response.arrayBuffer();
      })
      .then(function (bytes) { return WebAssembly.compile(bytes); })
      .then(function (module) {
        wasmModule = module;
        return module;
      })
      .catch(function (error) {
        wasmModulePromise = null;
        throw error;
      });
    return wasmModulePromise;
  }

  function compileTraced(text, data) {
    return loadWasmModule().then(function (module) {
      return new Promise(function (resolve, reject) {
        var traceWorker = new Worker("play-worker.js");
        var finished = false;
        function finish(error, out) {
          if (finished) return;
          finished = true;
          traceWorker.terminate();
          if (error) reject(error);
          else resolve(out);
        }
        traceWorker.onmessage = function (event) {
          var message = event.data;
          if (message.type === "ready") {
            traceWorker.postMessage({
              type: "compile",
              id: 1,
              text: text,
              traced: true,
              data: dataText(data)
            });
          } else if (message.type === "result" && message.id === 1) {
            finish(null, message.out);
          } else if (message.type === "error") {
            finish(new Error(message.message));
          }
        };
        traceWorker.onerror = function (event) {
          finish(new Error(event.message || "Trace worker failed"));
        };
        traceWorker.postMessage({ type: "init", module: module });
      });
    });
  }

  window.HelixPlay = { compileTraced: compileTraced };

  function load() {
    if (ready || loading) return;

    if (typeof WebAssembly === "undefined") {
      fail("这个浏览器不支持 WebAssembly，换一个（Chrome / Edge / Firefox / Safari 的新版本都可以）。");
      return;
    }
    // 双击打开 index.html 是最自然的动作，而浏览器不允许 file:// 页面
    // fetch 同目录文件（origin 是 "null"），所以先说清楚，别让它表现成
    // 一句 "Failed to fetch"。
    if (location.protocol === "file:") {
      fail(
        "Online compilation requires HTTP. From the repository root, run " +
        "<code>python tools/package_wasm.py</code>, then " +
        "<code>python -m http.server 8000 --directory target/wasm-dist/pages</code>. " +
        "Open <code>http://localhost:8000/gallery/</code>."
      );
      return;
    }

    loading = true;
    setStatus("正在加载编译器…", "busy");
    metricsEl.textContent = "只取一次，之后全在本地跑";

    loadWasmModule()
      .then(function () {
        ready = true;
        loading = false;
        startWorker();
      })
      .catch(function (e) {
        fail(
          "<b>加载失败：</b><code>" + esc(e.message) + "</code><br>" +
          "取不到 <code>hxswasm.wasm</code>。若页面是经 http 打开的，检查该文件是否和 " +
          "<code>index.html</code> 在同一个目录。"
        );
      });
  }

  function startWorker() {
    if (worker) worker.terminate();
    workerGeneration++;
    var generation = workerGeneration;
    workerReady = false;
    workerBusy = false;
    worker = new Worker("play-worker.js");
    worker.onmessage = function (event) {
      if (generation !== workerGeneration) return;
      var message = event.data;
      if (message.type === "ready") {
        workerReady = true;
        setStatus("就绪", "ok");
        if (!requestSeq) compile();
        dispatchJob();
      } else if (message.type === "result") {
        workerBusy = false;
        if (message.id === requestSeq) showResult(message.out, message.ms);
        dispatchJob();
      } else if (message.type === "error") {
        workerBusy = false;
        fail("编译时抛出异常：<code>" + esc(message.message) + "</code>");
      }
    };
    worker.onerror = function (event) {
      if (generation !== workerGeneration) return;
      fail("编译工作线程出错：<code>" + esc(event.message || "未知错误") + "</code>");
    };
    worker.postMessage({ type: "init", module: wasmModule });
  }

  function dispatchJob() {
    if (!workerReady || workerBusy || !pendingJob) return;
    workerBusy = true;
    setStatus("正在编译…", "busy");
    worker.postMessage(pendingJob);
    pendingJob = null;
  }

  /* ---------- compile ---------- */

  function compile() {
    if (!ready) return;
    window.clearTimeout(timer);
    setDirty(false);

    pendingJob = {
      type: "compile",
      id: ++requestSeq,
      text: srcEl.value,
      traced: traceEl.checked,
      data: dataText(currentData)
    };
    if (workerBusy) startWorker();
    dispatchJob();
  }

  function showResult(out, ms) {
    renderDiags(out);
    outputEl.hidden = !out.ok || (out.has_drawing && !out.result);
    typeEl.textContent = out.result ? out.result.type : "";
    valueEl.textContent = out.result ? out.result.text : (outputEl.hidden ? "" : "无返回值");

    if (out.ok) {
      lastGood = out.has_drawing ? (out.plain_svg || out.svg) : "";
      figEl.hidden = !out.has_drawing;
      figEl.innerHTML = out.has_drawing ? prepare(out.svg, "p" + ++seq) : "";
      $("copy").disabled = $("download").disabled = !lastGood;
      updateTraceHighlight();
      figEl.classList.remove("stale");
      setStatus("就绪", "ok");
      var geometry = out.has_drawing
        ? out.w + " × " + out.h + " px · " + size(out.svg.length) + " SVG · "
        : "";
      metricsEl.textContent = geometry + ms.toFixed(1) + " ms";
    } else {
      figEl.classList.toggle("stale", !!lastGood);
      setStatus(out.diagnostics.length + " 处问题", "warn");
      metricsEl.textContent = lastGood ? "这一版没通过，图停在上一版" : "请查看下方的错误位置";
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
    if (!liveOn()) {
      setDirty(true);
      return;
    }
    timer = window.setTimeout(compile, 200);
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
    syncHighlight();
  }

  // 着色层永远跟着源码走：改字、载入示例、跳转深链接都从这里过。
  function syncHighlight() {
    if (!hlEl || !window.HelixHL) return;
    hlEl.innerHTML = window.HelixHL.highlight(srcEl.value);
    fitHighlightHeight();
    // 赋 scrollTop 会强制一次布局，所以放在 innerHTML 之后是安全的
    hlEl.scrollTop = srcEl.scrollTop;
    hlEl.scrollLeft = srcEl.scrollLeft;
  }

  // textarea 一旦出现横向滚动条，它的可视高度就比外框矮一条滚动条（Windows 上约 10px），
  // 而着色层是 overflow:hidden 不占这条。不对齐的话，滚到底时两者会差这一条的高度。
  function fitHighlightHeight() {
    if (!hlEl) return;
    var barH = srcEl.getBoundingClientRect().height - srcEl.clientHeight;
    if (barH > 0.5) {
      var wrapH = hlEl.parentNode.getBoundingClientRect().height;
      hlEl.style.height = wrapH - barH + "px";
    } else {
      hlEl.style.height = ""; // 没有横条时回到 CSS 的 inset:0
    }
  }

  function syncCaret() {
    var at = srcEl.selectionStart;
    var before = srcEl.value.slice(0, at);
    var line = before.split("\n").length;
    var col = Array.from(before.slice(before.lastIndexOf("\n") + 1)).length + 1;
    caretLine = line;
    caretEl.textContent = "第 " + line + " 行 · 第 " + col + " 列";
    updateTraceHighlight();
  }

  function targetLine(item) {
    return +(item.getAttribute("data-hxs-usepic-line") || item.getAttribute("data-hxs-line"));
  }

  function updateTraceHighlight(line) {
    if (!traceEl || !traceEl.checked) {
      figEl.classList.remove("source-linked");
      return;
    }
    var active = line || hoverLine || caretLine;
    figEl.classList.toggle("source-linked", !!active);
    var gutterLines = gutterEl.children;
    for (var i = 0; i < gutterLines.length; i++) {
      if (i + 1 === active) gutterLines[i].setAttribute("data-hxs-active", "");
      else gutterLines[i].removeAttribute("data-hxs-active");
    }
    figEl.querySelectorAll("[data-hxs-line]").forEach(function (item) {
      if (+item.getAttribute("data-hxs-line") === active || targetLine(item) === active)
        item.setAttribute("data-hxs-active", "");
      else item.removeAttribute("data-hxs-active");
    });
  }

  function jumpTo(line, col) {
    var lines = srcEl.value.split("\n");
    var offset = 0;
    for (var i = 0; i < line - 1 && i < lines.length; i++) offset += lines[i].length + 1;
    var row = lines[line - 1] || "";
    offset += Array.from(row).slice(0, Math.max(0, col - 1)).join("").length;
    srcEl.focus();
    srcEl.setSelectionRange(offset, offset);
    syncGutter();
    syncCaret();
  }

  /* ---------- 从画廊带过来的代码 ---------- */

  function figureById(id) {
    var pages = (window.HELIX_DATA && window.HELIX_DATA.pages) || [];
    for (var i = 0; i < pages.length; i++) {
      var figs = pages[i].figs || [];
      for (var j = 0; j < figs.length; j++) {
        if (figs[j].id === id) {
          return { fig: figs[j], slug: pages[i].slug, title: pages[i].title };
        }
      }
    }
    return null;
  }

  function showFrom(found) {
    if (!found) {
      fromEl.hidden = true;
      fromEl.textContent = "";
      fromEl.removeAttribute("href");
      return;
    }
    fromEl.hidden = false;
    fromEl.textContent = "来自 " + found.title + " · " + found.fig.label;
    fromEl.href = "#gallery/" + found.slug + "/" + found.fig.id;
    fromEl.title = "在画廊里看这一张";
  }

  function loadFigure(id) {
    var found = figureById(id);
    if (!found) return false;
    srcEl.value = found.fig.code;
    currentData = found.fig.data || null;
    syncGutter();
    syncCaret();
    showFrom(found);
    compile();
    return true;
  }

  /* ---------- wiring ---------- */

  srcEl.addEventListener("input", function () {
    syncGutter();
    syncCaret();
    showFrom(null); // 改过之后，「来自」就不再准确了
    schedule();
  });

  runEl.addEventListener("click", compile);

  traceEl.addEventListener("change", function () {
    hoverLine = 0;
    compile();
  });

  figEl.addEventListener("pointerover", function (e) {
    var item = e.target.closest("[data-hxs-line]");
    if (!item || !figEl.contains(item)) return;
    hoverLine = targetLine(item);
    updateTraceHighlight(hoverLine);
  });

  figEl.addEventListener("pointerout", function (e) {
    if (!e.relatedTarget || !figEl.contains(e.relatedTarget)) {
      hoverLine = 0;
      updateTraceHighlight();
    }
  });

  figEl.addEventListener("click", function (e) {
    var item = e.target.closest("[data-hxs-line]");
    if (!item || !figEl.contains(item)) return;
    jumpTo(targetLine(item), 1);
  });

  liveEl.addEventListener("change", function () {
    try {
      localStorage.setItem("helixlang-live", liveEl.checked ? "1" : "0");
    } catch (e) {
      /* 隐私模式下写不了，只是记不住偏好 */
    }
    // 切回实时时，把攒着的那一版补上，别让用户以为卡住了
    if (liveEl.checked && !dirtyEl.hidden) compile();
  });

  srcEl.addEventListener("scroll", function () {
    gutterEl.scrollTop = srcEl.scrollTop;
    if (hlEl) {
      hlEl.scrollTop = srcEl.scrollTop;
      hlEl.scrollLeft = srcEl.scrollLeft;
    }
  });

  // 初次的补偿值可能在布局稳定前就量了（那时框还矮二十来像素），这里补一次。
  // 只盯 window resize 不够：初次稳定、换主题都不会触发它。
  // 注意 ResizeObserver 只报盒子尺寸变化，横向滚动条出现时盒子尺寸不变，
  // 那条路径由「输入 → syncHighlight」覆盖，滚动时也不必重算。
  if (window.ResizeObserver) {
    new ResizeObserver(fitHighlightHeight).observe(srcEl);
  }
  window.addEventListener("resize", fitHighlightHeight);

  ["keyup", "click", "select"].forEach(function (ev) {
    srcEl.addEventListener(ev, syncCaret);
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
      syncCaret();
      schedule();
    }
  });

  diagsEl.addEventListener("click", function (e) {
    var btn = e.target.closest("button[data-line]");
    if (!btn) return;
    jumpTo(+btn.dataset.line, +btn.dataset.col);
  });

  presetEl.addEventListener("change", function () {
    var id = presetEl.value;
    if (!id) {
      srcEl.value = DEFAULT_SRC;
      currentData = null;
      syncGutter();
      syncCaret();
      showFrom(null);
      compile();
      return;
    }
    loadFigure(id);
  });

  $("copy").addEventListener("click", function () {
    if (!lastGood) return;
    navigator.clipboard.writeText(lastGood).then(
      function () { setStatus("SVG 已复制", "ok"); },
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

  try {
    if (localStorage.getItem("helixlang-live") === "0") liveEl.checked = false;
  } catch (e) {
    /* 读不到就用默认值：开 */
  }

  srcEl.value = DEFAULT_SRC;
  syncGutter();
  syncCaret();

  /* ---------- 视图状态：只有进到「在线编译」才去取 wasm ---------- */

  if (window.HelixTheme) {
    window.HelixTheme.onChange(function () {
      if (lastGood) figEl.innerHTML = prepare(lastGood, "p" + ++seq);
    });
  }

  function sync(s) {
    if (s.view !== "play") return;
    load(); // 幂等：ready 或 loading 时直接返回
    if (s.fig) loadFigure(s.fig);
    // 视图隐藏时着色层量不到高度，回来时对一次滚动位置
    syncHighlight();
  }

  if (window.HelixShell) {
    window.HelixShell.onChange(sync);
  } else {
    load();
  }
})();

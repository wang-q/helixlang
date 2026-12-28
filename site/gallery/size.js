// 代码量视图：同一张图，SVG 与 HelixLang 的源码行数与字符数。
// 图形取 size-data.js，颜色走 HelixTheme.colorize() 跟随深浅主题。
// 视图切换由 shell.js 驱动，只在第一次进入时建 DOM。
(function () {
  "use strict";

  var D = window.SIZE_DATA;
  var listEl = document.getElementById("sz-list");
  if (!D || !listEl) return;

  var seq = 0;
  var built = false;

  function esc(s) {
    return String(s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
  }

  function num(n) {
    return String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ",");
  }

  // 与 app.js 同源的 id 去重：一页多图，mask/clip id 会撞。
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
    s = s.replace(/^<svg\b([^>]*)>/, function (m, attrs) {
      var a = attrs.replace(/\s(?:width|height)="[^"]*"/g, "");
      return "<svg" + a + ' focusable="false" aria-hidden="true">';
    });
    return window.HelixTheme ? window.HelixTheme.colorize(s) : s;
  }

  function card(route, key, prefix, label) {
    var src = esc(route.code);
    if (route.rest) {
      src += "\n…（其余 " + num(route.rest) + " 行，结构相同）";
    }
    return (
      '<div class="cmp-card">' +
        '<div class="cmp-card-h"><span class="cmp-dot cmp-dot-' + key + '"></span>' +
          '<span>' + esc(label) + '</span>' +
          '<span class="cmp-who">' + num(route.lines) + " 行 · " + num(route.chars) + " 字符</span></div>" +
        '<div class="cmp-fig">' + prepare(route.svg, prefix) + "</div>" +
        '<p class="sz-way">' + esc(route.note) +
          (route.table ? ' <a download href="tables/' + encodeURIComponent(route.table) + '">下载 ' + esc(route.table) + '</a>' : "") +
          "</p>" +
        '<details class="cmp-src"><summary>查看源码（' + esc(label) + "）</summary>" +
          "<pre><code>" + src + "</code></pre></details>" +
      "</div>"
    );
  }

  function overview() {
    var rows = D.cases
      .map(function (c) {
        return (
          "<tr><td>" + esc(c.title) + "</td>" +
          "<td>" + num(c.svg.lines) + "</td><td>" + num(c.svg.chars) + "</td>" +
          "<td>" + num(c.hxs.lines) + "</td><td>" + num(c.hxs.chars) + "</td>" +
          '<td class="sz-big">' + c.rowRatio + "×</td>" +
          '<td class="sz-big">' + c.charRatio + "×</td></tr>"
        );
      })
      .join("");
    return (
      '<section class="sz-overview"><h2>总览</h2>' +
      '<div class="sz-scroll"><table><thead><tr><th>案例</th><th>SVG 行数</th><th>SVG 字符</th>' +
      "<th>HelixLang 行数</th><th>HelixLang 字符</th><th>行数倍</th><th>字符倍</th>" +
      "</tr></thead><tbody>" + rows + "</tbody></table></div></section>"
    );
  }

  // Keep the source row count in sync with the displayed code.
  function codeRows(code) {
    return code
      .split("\n")
      .map(function (line, i) {
        return (
          '<div class="sz-row"><span class="sz-ln">' + (i + 1) + "</span>" +
          '<span class="sz-lc">' + esc(line || " ") + "</span></div>"
        );
      })
      .join("");
  }

  function codePane(label, route, key, clipped) {
    var foot = clipped
      ? '<div class="sz-code-foot">共 ' + num(route.lines) + " 行，其余 " + num(route.rest) + " 行结构相同</div>"
      : '<div class="sz-code-foot">全在这里，没有省略</div>';
    return (
      '<div class="sz-code-pane">' +
        '<div class="sz-code-h"><span class="cmp-dot cmp-dot-' + key + '"></span>' +
          "<span>" + esc(label) + "</span>" +
          '<span class="who">' + num(route.lines) + " 行 · " + num(route.chars) + " 字符</span></div>" +
        '<div class="sz-code-body' + (clipped ? " is-clipped" : "") + '">' +
          codeRows(route.code) + "</div>" +
        foot +
      "</div>"
    );
  }

  function strongBlock() {
    var c = D.cases[0];
    var pct = ((c.hxs.lines / c.svg.lines) * 100).toFixed(2);
    return (
      '<section class="sz-strong">' +
        "<h2>代码对照 · " + esc(c.title) + "</h2>" +
        '<p class="cmp-note">同一张图的两份源码，直接铺开。左 ' + num(c.svg.lines) +
        " 行，右 " + num(c.hxs.lines) + " 行。</p>" +
        '<div class="sz-code-grid">' +
          codePane("SVG", c.svg, "svg", true) +
          codePane("helixlang", c.hxs, "hxs", false) +
        "</div>" +
        '<div class="sz-bars">' +
          '<div class="sz-bar"><span class="lab">SVG</span>' +
            '<span class="track"><i style="width:100%"></i></span>' +
            '<span class="num">' + num(c.svg.lines) + " 行</span></div>" +
          '<div class="sz-bar is-hxs"><span class="lab">helixlang</span>' +
            '<span class="track"><i style="width:max(9px,' + pct + '%)"></i></span>' +
            '<span class="num">' + num(c.hxs.lines) + " 行</span></div>" +
        "</div>" +
      "</section>"
    );
  }

  function build() {
    var out = D.cases.map(function (c) {
      var p = "s" + c.num + "-" + ++seq;
      return (
        '<section class="cmp-group">' +
          '<div class="cmp-group-h"><span class="cmp-num">' + esc(c.num) + "</span>" +
            "<div><h2>" + esc(c.title) + '</h2><p class="cmp-desc">' + esc(c.desc) + "</p></div></div>" +
          '<div class="sz-grid">' +
            card(c.svg, "svg", p + "-a", "SVG") +
            card(c.hxs, "hxs", p + "-b", "helixlang") +
          "</div>" +
          '<div class="sz-ratio"><b>' + c.charRatio + "×</b><span>字符 " +
            num(c.svg.chars) + " → " + num(c.hxs.chars) + "　行数 " +
            num(c.svg.lines) + " → " + num(c.hxs.lines) + "（" + c.rowRatio + "×）</span></div>" +
        "</section>"
      );
    });
    listEl.innerHTML = overview() + strongBlock() + out.join("");
    built = true;
    audit();
  }

  function audit() {
    var nodes = listEl.querySelectorAll("[id]");
    var seen = Object.create(null), dup = [];
    for (var i = 0; i < nodes.length; i++) {
      var id = nodes[i].id;
      if (seen[id]) dup.push(id); else seen[id] = true;
    }
    window.__sizeAudit = { ids: nodes.length, duplicates: dup };
    if (dup.length) console.warn("[size] id 冲突 " + dup.length + " 处：", dup.slice(0, 5));
  }

  function repaint() {
    if (!built) return;
    var y = window.scrollY;
    build();
    window.scrollTo(0, y);
  }

  if (window.HelixTheme) window.HelixTheme.onChange(repaint);
  if (window.HelixShell) {
    window.HelixShell.onChange(function (s) {
      if (s.view === "size" && !built) build();
    });
  } else if (location.hash.indexOf("#size") === 0) {
    build();
  }
})();

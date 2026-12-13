// 三方横评视图：5 类图形 × 直接SVG / TikZ / helixlang。
// 图形取 compare-data.js，颜色走 HelixTheme.colorize() 跟随深浅主题；
// 视图切换由 shell.js 驱动，只在第一次进入时建 DOM。
(function () {
  "use strict";

  var D = window.COMPARE_DATA;
  var listEl = document.getElementById("cmp-list");
  if (!D || !listEl) return;

  var seq = 0;
  var built = false;

  function esc(s) {
    return String(s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
  }

  // 与 app.js 同源的 id 去重：一页多图，hxs/SVG 里的 mask/clip id 会撞。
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
    // 内联 SVG 交给 CSS 定尺寸
    s = s.replace(/^<svg\b([^>]*)>/, function (m, attrs) {
      var a = attrs.replace(/\s(?:width|height)="[^"]*"/g, "");
      return '<svg' + a + ' focusable="false" aria-hidden="true">';
    });
    return window.HelixTheme ? window.HelixTheme.colorize(s) : s;
  }

  function routeCard(route, prefix) {
    var src = route.code;
    var lang = route.key === "tikz" ? "LaTeX" : route.key === "hxs" ? ".hxs" : "SVG";
    return (
      '<div class="cmp-card">' +
        '<div class="cmp-card-h"><span class="cmp-dot cmp-dot-' + route.key + '"></span>' +
          '<span>' + esc(route.name) + '</span><span class="cmp-who">' + esc(route.who) + '</span></div>' +
        '<div class="cmp-fig">' + prepare(route.svg, prefix) + '</div>' +
        '<details class="cmp-src"><summary>查看源码（' + lang + '）</summary>' +
          '<pre><code>' + esc(src) + '</code></pre></details>' +
      '</div>'
    );
  }

  function scoreTable() {
    var keys = [
      { k: "svg", label: "直接 SVG" },
      { k: "tikz", label: "TikZ/PGF" },
      { k: "hxs", label: "helixlang" }
    ];
    var rank = function (v, col) {
      var vals = D.scores.map(function (r) { return r[col + 1]; });
      var max = Math.max.apply(null, vals), min = Math.min.apply(null, vals);
      var cls = v === max ? "r1" : v === min ? "r3" : "r2";
      return '<td class="' + cls + '">' + v + "</td>";
    };
    var rows = D.scores.map(function (r) {
      return "<tr><td>" + esc(r[0]) + "</td>" +
        rank(r[1], 0) + rank(r[2], 1) + rank(r[3], 2) + "</tr>";
    });
    var tot = D.totals;
    var totalRank = function (v) {
      var vals = [tot.svg, tot.tikz, tot.hxs];
      var max = Math.max.apply(null, vals), min = Math.min.apply(null, vals);
      return v === max ? "r1" : v === min ? "r3" : "r2";
    };
    rows.push(
      '<tr class="cmp-total"><td>加权总分</td>' +
        '<td class="' + totalRank(tot.svg) + '">' + tot.svg.toFixed(1) + "</td>" +
        '<td class="' + totalRank(tot.tikz) + '">' + tot.tikz.toFixed(1) + "</td>" +
        '<td class="' + totalRank(tot.hxs) + '">' + tot.hxs.toFixed(1) + "</td></tr>"
    );
    return (
      '<section class="cmp-scores"><h2>综合评分矩阵</h2>' +
      '<p class="cmp-note">10 分制，越高越好；按维度权重加权得总分。分数为实测后的相对评价，含主观判断成分。</p>' +
      '<table><thead><tr><th>维度（权重）</th>' +
        keys.map(function (k) { return "<th>" + esc(k.label) + "</th>"; }).join("") +
      "</tr></thead><tbody>" + rows.join("") + "</tbody></table></section>"
    );
  }

  function build() {
    var out = D.groups.map(function (g) {
      var cards = g.routes.map(function (r) {
        return routeCard(r, "c" + g.num + "-" + r.key + "-" + ++seq);
      }).join("");
      return (
        '<section class="cmp-group">' +
          '<div class="cmp-group-h"><span class="cmp-num">' + esc(g.num) + '</span>' +
            '<div><h2>' + esc(g.title) + '</h2><p class="cmp-desc">' + esc(g.desc) + '</p></div></div>' +
          '<div class="cmp-grid">' + cards + "</div>" +
        "</section>"
      );
    });
    listEl.innerHTML = out.join("") + scoreTable();
    built = true;
    audit();
  }

  // 与画廊一致：不许有重复 id。
  function audit() {
    var nodes = listEl.querySelectorAll("[id]");
    var seen = Object.create(null), dup = [];
    for (var i = 0; i < nodes.length; i++) {
      var id = nodes[i].id;
      if (seen[id]) dup.push(id); else seen[id] = true;
    }
    window.__compareAudit = { ids: nodes.length, duplicates: dup };
    if (dup.length) console.warn("[compare] id 冲突 " + dup.length + " 处：", dup.slice(0, 5));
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
      if (s.view === "compare" && !built) build();
    });
  } else if (location.hash.indexOf("#compare") === 0) {
    build();
  }
})();

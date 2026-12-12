(function () {
  "use strict";

  var DATA = window.HELIX_DATA;
  var listEl = document.getElementById("list");
  var tabsEl = document.getElementById("tabs");
  var filtersEl = document.getElementById("filters");
  var counterEl = document.getElementById("counter");

  if (!DATA || !DATA.pages) {
    listEl.innerHTML = '<p class="empty">没有读到 data.js ——先运行 <code>python tools/gallery.py</code>。</p>';
    return;
  }

  var state = { slug: null, stmt: null };
  var seq = 0;

  /* ---------- helpers ---------- */

  function esc(s) {
    return String(s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
  }

  // Every figure is injected into one page, and hxs numbers its mask/clip ids
  // per document ("mask0", "clip1"), so two figures would collide. Prefix them.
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
    // The file carries width/height in pixels; the page owns the size.
    s = s.replace(/^<svg\b([^>]*)>/, function (m, attrs) {
      var a = attrs.replace(/\s(?:width|height)="[^"]*"/g, "");
      return '<svg' + a + ' preserveAspectRatio="xMidYMid meet" focusable="false" aria-hidden="true">';
    });
    return s;
  }

  function allFigs() {
    if (!allFigs.cache) {
      var out = [];
      DATA.pages.forEach(function (p) {
        p.figs.forEach(function (f) {
          out.push(f);
        });
      });
      allFigs.cache = out;
    }
    return allFigs.cache;
  }

  function visibleFigs() {
    var base = state.slug === "all" ? allFigs() : figsOf(state.slug);
    if (!state.stmt) return base;
    return base.filter(function (f) {
      return f.stmts.indexOf(state.stmt) !== -1;
    });
  }

  function figsOf(slug) {
    for (var i = 0; i < DATA.pages.length; i++) {
      if (DATA.pages[i].slug === slug) return DATA.pages[i].figs;
    }
    return [];
  }

  function bindHover(card) {
    var code = card.querySelector(".code");
    var fig = card.querySelector(".fig");
    code.addEventListener("mouseenter", function () { fig.classList.add("lit"); });
    code.addEventListener("mouseleave", function () { fig.classList.remove("lit"); });
    fig.addEventListener("mouseenter", function () { code.classList.add("lit"); });
    fig.addEventListener("mouseleave", function () { code.classList.remove("lit"); });
    // Touch and keyboard: tap either half to pin the highlight.
    card.addEventListener("click", function (e) {
      if (e.target.closest(".card-h")) return;
      var on = e.target.closest(".code") ? fig : e.target.closest(".fig") ? code : null;
      if (!on) return;
      on.classList.toggle("lit");
    });
  }

  /* ---------- render ---------- */

  function cardHTML(fig) {
    var prefix = "s" + ++seq;
    var lines = fig.code.split("\n").map(function (line, i) {
      return '<span class="ln" data-l="' + (i + 1) + '">' + esc(line) + "</span>";
    });
    var stmts = fig.stmts.slice(0, 6).join(" · ");
    return (
      '<article class="card" id="' + esc(fig.id) + '">' +
        '<div class="card-h">' +
          '<span class="name">' + esc(fig.label) + "</span>" +
          '<span class="stmts">' + esc(stmts) + "</span>" +
          '<a class="open" href="#play/' + esc(fig.id) + '">编辑器</a>' +
        "</div>" +
        '<div class="split">' +
          '<pre class="code"><code>' + lines.join("") + "</code></pre>" +
          '<figure class="fig">' + prepare(fig.svg, prefix) + "</figure>" +
        "</div>" +
      "</article>"
    );
  }

  // Writing the URL is a nicety. A sandboxed iframe (a preview panel, an embed)
  // throws SecurityError on replaceState, and that must not kill the click.
  function setHash(slug) {
    try {
      if (history.replaceState) {
        history.replaceState(null, "", slug === "all" ? "#" : "#" + slug);
      }
    } catch (e) {
      /* 沙箱里不允许改 history，标签页照常切换 */
    }
  }

  function renderTabs() {
    var items = [{ slug: "all", title: "全部", n: allFigs().length }].concat(
      DATA.pages.map(function (p) {
        return { slug: p.slug, title: p.title, n: p.figs.length };
      })
    );
    tabsEl.innerHTML = items
      .map(function (t) {
        return (
          '<button class="tab" role="tab" data-slug="' + esc(t.slug) + '" ' +
          'aria-selected="' + (t.slug === state.slug) + '">' +
          esc(t.title) + '<span class="n">' + t.n + "</span></button>"
        );
      })
      .join("");
    Array.prototype.forEach.call(tabsEl.children, function (btn) {
      btn.addEventListener("click", function () {
        state.slug = btn.dataset.slug;
        state.stmt = null;
        render();
        setHash(state.slug);
      });
    });
  }

  function renderFilters() {
    var counts = {};
    var base = state.slug === "all" ? allFigs() : figsOf(state.slug);
    base.forEach(function (f) {
      f.stmts.forEach(function (s) {
        counts[s] = (counts[s] || 0) + 1;
      });
    });
    var names = Object.keys(counts).sort(function (a, b) {
      return counts[b] - counts[a] || (a < b ? -1 : 1);
    });
    if (!names.length) {
      filtersEl.innerHTML = "";
      return;
    }
    filtersEl.innerHTML =
      '<button class="chip" aria-pressed="' + (state.stmt === null) + '" data-stmt="">全部语句</button>' +
      names
        .map(function (s) {
          return (
            '<button class="chip" aria-pressed="' + (state.stmt === s) + '" data-stmt="' +
            esc(s) + '">' + esc(s) + " " + counts[s] + "</button>"
          );
        })
        .join("");
    Array.prototype.forEach.call(filtersEl.children, function (btn) {
      btn.addEventListener("click", function () {
        state.stmt = btn.dataset.stmt || null;
        renderFilters();
        renderCards();
      });
    });
  }

  function renderCards() {
    var figs = visibleFigs();
    if (!figs.length) {
      listEl.innerHTML = '<p class="empty">这一组没有匹配的图。</p>';
    } else {
      listEl.innerHTML = figs.map(cardHTML).join("");
      Array.prototype.forEach.call(listEl.querySelectorAll(".card"), bindHover);
    }
    var page = state.slug === "all" ? "全部主题" : titleOf(state.slug);
    counterEl.textContent =
      "显示 " + figs.length + " / " + allFigs().length + " 组 · " + page +
      (state.stmt ? " · 语句 " + state.stmt : "");
    audit();
  }

  function titleOf(slug) {
    for (var i = 0; i < DATA.pages.length; i++) {
      if (DATA.pages[i].slug === slug) return DATA.pages[i].title;
    }
    return slug;
  }

  // Acceptance check for the id-prefix step: no duplicate ids may survive.
  function audit() {
    var nodes = document.querySelectorAll("[id]");
    var seen = Object.create(null);
    var dup = [];
    for (var i = 0; i < nodes.length; i++) {
      var id = nodes[i].id;
      if (seen[id]) dup.push(id);
      else seen[id] = true;
    }
    window.__galleryAudit = { ids: nodes.length, duplicates: dup };
    if (dup.length) console.warn("[gallery] id 冲突 " + dup.length + " 处：", dup.slice(0, 5));
    return dup.length;
  }

  function render() {
    renderTabs();
    renderFilters();
    renderCards();
  }

  var hash = (location.hash || "").replace("#", "");
  var parts = hash.split("/");
  var want = parts[0];
  // #play/<fig id> belongs to the editor, not to the tabs.
  var toEditor = want === "play";
  state.slug = !toEditor && want && (want === "all" || figsOf(want).length)
    ? want
    : DATA.pages[0].slug;
  render();

  // #paths/paths-47 lands on one figure -- handy for pointing at one example.
  if (!toEditor && parts[1]) {
    var target = document.getElementById(parts[1]);
    if (target) {
      target.classList.add("target");
      target.scrollIntoView({ block: "center" });
    }
  }
})();

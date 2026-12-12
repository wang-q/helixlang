(function () {
  "use strict";

  var DATA = window.HELIX_DATA;
  var listEl = document.getElementById("list");
  var tabsEl = document.getElementById("tabs");
  var filtersEl = document.getElementById("filters");
  var counterEl = document.getElementById("counter");
  var badgeEl = document.getElementById("gallery-n");

  if (!DATA || !DATA.pages) {
    listEl.innerHTML = '<p class="empty">没有读到 data.js——先运行 <code>python tools/gallery.py</code>。</p>';
    return;
  }

  var state = { slug: DATA.pages[0].slug, stmt: null };
  var seq = 0;
  var rendered = false;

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
    // 浅色主题下把颜色换一套（形状不动），见 theme.js
    return window.HelixTheme ? window.HelixTheme.colorize(s) : s;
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

  function figsOf(slug) {
    for (var i = 0; i < DATA.pages.length; i++) {
      if (DATA.pages[i].slug === slug) return DATA.pages[i].figs;
    }
    return [];
  }

  function titleOf(slug) {
    for (var i = 0; i < DATA.pages.length; i++) {
      if (DATA.pages[i].slug === slug) return DATA.pages[i].title;
    }
    return slug;
  }

  function visibleFigs() {
    var base = state.slug === "all" ? allFigs() : figsOf(state.slug);
    if (!state.stmt) return base;
    return base.filter(function (f) {
      return f.stmts.indexOf(state.stmt) !== -1;
    });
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
      // 逐行着色：字符串和注释都不会跨行，所以一行一行算是对的，
      // 也省得把整段 HTML 再按换行切开（那才是容易切坏的地方）。
      var body = window.HelixHL ? window.HelixHL.highlight(line) : esc(line);
      return '<span class="ln" data-l="' + (i + 1) + '">' + body + "</span>";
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

  function renderTabs() {
    var items = [{ slug: "all", title: "全部", n: allFigs().length }].concat(
      DATA.pages.map(function (p) {
        return { slug: p.slug, title: p.title, n: p.figs.length };
      })
    );
    tabsEl.innerHTML = items
      .map(function (t) {
        return (
          '<button type="button" class="tab" role="tab" data-slug="' + esc(t.slug) + '" ' +
          'aria-selected="' + (t.slug === state.slug) + '">' +
          esc(t.title) + '<span class="n">' + t.n + "</span></button>"
        );
      })
      .join("");
    Array.prototype.forEach.call(tabsEl.children, function (btn) {
      btn.addEventListener("click", function () {
        state.stmt = null;
        // The shell owns the hash; it comes straight back through onChange.
        if (window.HelixShell) window.HelixShell.go("#gallery/" + btn.dataset.slug);
        else {
          state.slug = btn.dataset.slug;
          renderTabs();
          renderFilters();
          renderCards();
        }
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
      '<button type="button" class="chip" aria-pressed="' + (state.stmt === null) + '" data-stmt="">全部语句</button>' +
      names
        .map(function (s) {
          return (
            '<button type="button" class="chip" aria-pressed="' + (state.stmt === s) + '" data-stmt="' +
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

  function focusFig(id) {
    var el = document.getElementById(id);
    if (!el) return;
    Array.prototype.forEach.call(listEl.querySelectorAll(".card.target"), function (c) {
      c.classList.remove("target");
    });
    el.classList.add("target");
    el.scrollIntoView({ block: "center" });
  }

  /* ---------- react to the shell's view state ---------- */

  function sync(s) {
    if (s.view !== "gallery") return;

    var slug = s.slug && (s.slug === "all" || figsOf(s.slug).length)
      ? s.slug
      : DATA.pages[0].slug;
    var changed = slug !== state.slug;

    if (changed) {
      state.slug = slug;
      state.stmt = null;
    }
    if (changed || !rendered) {
      renderTabs();
      renderFilters();
    }
    rendered = true;
    renderCards();

    if (s.fig) window.requestAnimationFrame(function () { focusFig(s.fig); });
  }

  badgeEl.textContent = allFigs().length;

  if (window.HelixTheme) {
    window.HelixTheme.onChange(function () {
      if (!rendered) return;
      var y = window.scrollY;
      renderCards();
      window.scrollTo(0, y);
    });
  }

  if (window.HelixShell) {
    window.HelixShell.onChange(sync);
  } else {
    renderTabs();
    renderFilters();
    renderCards();
  }
})();

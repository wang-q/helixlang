(function () {
  "use strict";

  var DATA = window.HELIX_DATA;
  var listEl = document.getElementById("list");
  var tabsEl = document.getElementById("tabs");
  var topicsEl = document.getElementById("topics");
  var filtersEl = document.getElementById("filters");
  var counterEl = document.getElementById("counter");
  var queryEl = document.getElementById("example-query");
  var tagsEl = document.getElementById("example-tags");
  var selected = new Set();

  if (!DATA || !DATA.pages) {
    listEl.innerHTML = '<p class="empty">Missing data.js. Build the site with <code>python tools/pages.py</code>.</p>';
    return;
  }

  document.getElementById("examples-link").textContent = "图稿集 " + DATA.examples.length;
  document.getElementById("handbook-link").textContent = "手册图例 " + DATA.total;

  // Keep the published landing page independent of the handbook's reading order.
  var firstTopic = "coordinates";
  var state = { slug: firstTopic, stmt: null, fig: "" };
  var seq = 0;
  var rendered = false;
  var traceCache = Object.create(null);
  var traceEnabled = Object.create(null);

  /* ---------- helpers ---------- */

  function esc(s) {
    return String(s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/"/g, "&quot;")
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
    // Standalone drawings keep their original palette in both themes.
    return window.HelixTheme && state.slug !== "examples" ? window.HelixTheme.colorize(s) : s;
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
    var traceToggle = card.querySelector(".trace-toggle");
    code.addEventListener("mouseenter", function () {
      if (!card.classList.contains("source-linked")) fig.classList.add("lit");
    });
    code.addEventListener("mouseleave", function () {
      if (!card.classList.contains("source-linked")) fig.classList.remove("lit");
    });
    fig.addEventListener("mouseenter", function () {
      if (!card.classList.contains("source-linked")) code.classList.add("lit");
    });
    fig.addEventListener("mouseleave", function () {
      if (!card.classList.contains("source-linked")) code.classList.remove("lit");
    });
    // Touch and keyboard: tap either half to pin the highlight.
    card.addEventListener("click", function (e) {
      if (e.target.closest(".card-h")) return;
      if (card.classList.contains("source-linked")) return;
      var on = e.target.closest(".code") ? fig : e.target.closest(".fig") ? code : null;
      if (!on) return;
      on.classList.toggle("lit");
    });

    if (!traceToggle) return;
    var source = card._figure;
    var original;
    window.HelixFigures.watch(fig, source, function (svg) {
      original = svg;
      if (traceEnabled[source.id] && traceCache[source.id]) setTraceEnabled(true);
      else fig.innerHTML = prepare(svg, card.dataset.prefix);
      traceToggle.disabled = false;
      audit();
    });

    function targetLine(item) {
      return +item.getAttribute("data-hxs-line");
    }

    function setActiveLine(line) {
      if (!card.classList.contains("source-linked")) return;
      Array.prototype.forEach.call(card.querySelectorAll(".ln[data-l]"), function (row) {
        if (+row.getAttribute("data-l") === line) row.setAttribute("data-hxs-active", "");
        else row.removeAttribute("data-hxs-active");
      });
      Array.prototype.forEach.call(fig.querySelectorAll("[data-hxs-line]"), function (item) {
        if (targetLine(item) === line)
          item.setAttribute("data-hxs-active", "");
        else item.removeAttribute("data-hxs-active");
      });
    }

    function setTraceEnabled(enabled) {
      if (enabled) {
        fig.innerHTML = prepare(traceCache[source.id], card.dataset.prefix);
        card.classList.add("source-linked");
        code.classList.remove("lit");
        fig.classList.remove("lit");
        traceEnabled[source.id] = true;
        traceToggle.textContent = "退出联动";
        traceToggle.setAttribute("aria-pressed", "true");
        card.querySelectorAll(".ln[data-l]").forEach(function (row) {
          row.setAttribute("tabindex", "0");
        });
        fig.querySelectorAll("[data-hxs-line]").forEach(function (item) {
          item.setAttribute("tabindex", "0");
          item.setAttribute("role", "button");
          item.setAttribute("aria-label", "定位到源码第 " + targetLine(item) + " 行");
        });
      } else {
        fig.innerHTML = prepare(original, card.dataset.prefix);
        card.classList.remove("source-linked");
        code.classList.remove("lit");
        fig.classList.remove("lit");
        traceEnabled[source.id] = false;
        traceToggle.textContent = "源码联动";
        traceToggle.setAttribute("aria-pressed", "false");
        card.querySelectorAll(".ln[data-l]").forEach(function (row) {
          row.removeAttribute("tabindex");
          row.removeAttribute("data-hxs-active");
        });
      }
    }

    function traceLineFrom(target) {
      if (!card.classList.contains("source-linked")) return 0;
      var item = target.closest("[data-hxs-line]");
      return item && fig.contains(item) ? targetLine(item) : 0;
    }

    traceToggle.addEventListener("click", function () {
      if (card.classList.contains("source-linked")) {
        setTraceEnabled(false);
        return;
      }
      if (traceCache[card._figure.id]) {
        setTraceEnabled(true);
        return;
      }
      traceToggle.disabled = true;
      traceToggle.textContent = "正在准备…";
      if (!window.HelixPlay || !window.HelixPlay.compileTraced) {
        traceToggle.disabled = false;
        traceToggle.textContent = "源码联动";
        traceToggle.title = "在线编译器不可用";
        return;
      }
      window.HelixPlay.compileTraced(card._figure.code, card._figure.data || null).then(function (out) {
        if (!out.ok) {
          var messages = out.diagnostics.map(function (diagnostic) {
            return "第 " + diagnostic.line + " 行：" + diagnostic.msg;
          });
          throw new Error(messages.join("\n") || "源码追踪编译失败");
        }
        traceCache[card._figure.id] = out.svg;
        if (card.isConnected) setTraceEnabled(true);
      }).catch(function (error) {
        traceToggle.textContent = "重试联动";
        traceToggle.title = error.message;
      }).then(function () {
        traceToggle.disabled = false;
      });
    });

    code.addEventListener("pointermove", function (event) {
      var row = event.target.closest(".ln[data-l]");
      setActiveLine(row ? +row.getAttribute("data-l") : 0);
    });
    code.addEventListener("focusin", function (event) {
      var row = event.target.closest(".ln[data-l]");
      if (row) setActiveLine(+row.getAttribute("data-l"));
    });
    fig.addEventListener("pointermove", function (event) {
      setActiveLine(traceLineFrom(event.target));
    });
    fig.addEventListener("focusin", function (event) {
      setActiveLine(traceLineFrom(event.target));
    });
    fig.addEventListener("click", function (event) {
      var line = traceLineFrom(event.target);
      if (!line) return;
      var row = code.querySelector('.ln[data-l="' + line + '"]');
      if (row) {
        row.focus();
        row.scrollIntoView({ block: "nearest" });
      }
    });
    fig.addEventListener("keydown", function (event) {
      if (event.key !== "Enter" && event.key !== " ") return;
      var line = traceLineFrom(event.target);
      if (!line) return;
      event.preventDefault();
      var row = code.querySelector('.ln[data-l="' + line + '"]');
      if (row) {
        row.focus();
        row.scrollIntoView({ block: "nearest" });
      }
    });
    card.querySelector(".split").addEventListener("pointerleave", function () {
      setActiveLine(0);
    });
  }

  /* ---------- render ---------- */

  function examplePath(fig) {
    return "examples/" + fig.id + "/" + fig.id;
  }

  function exampleSummary(fig) {
    return "<h2>" + esc(fig.title) + "</h2><p>" + esc(fig.description) + "</p>" +
      '<span class="example-keywords">' + fig.tags.map(esc).join(" · ") + "</span>";
  }

  function exampleInfo(fig) {
    var credits = [];
    if (fig.author) credits.push("原作者 " + esc(fig.author));
    if (fig.reference) credits.push('<a href="' + esc(fig.reference) + '">参考图稿</a>');
    if (fig.license) credits.push(esc(fig.license));
    if (fig.section) credits.push('<a href="#manual/' + esc(fig.section) + '">分步讲解</a>');
    return '<div class="example-info">' + exampleSummary(fig) +
      '<span class="example-credits">' + credits.join(" · ") + "</span></div>";
  }

  function exampleDownloads(fig) {
    return ["hxs", "svg", "pdf", "png", "zip"].map(function (ext) {
      var title = ext === "zip" ? "图稿包 ZIP" : ext.toUpperCase();
      return '<a class="section" download href="' + examplePath(fig) + "." + ext + '">' + title + "</a>";
    }).join("");
  }

  function cardHTML(fig) {
    var prefix = "s" + ++seq;
    var code = window.HelixHL ? window.HelixHL.highlight(fig.code) : esc(fig.code);
    var lines = code.split("\n").map(function (body, i) {
      return '<span class="ln" data-l="' + (i + 1) + '">' + body + "</span>";
    });
    var standalone = state.slug === "examples";
    var heading = standalone ? exampleDownloads(fig) :
      '<a class="section" href="#manual/' + encodeURI(fig.section) + '">' + esc(fig.name) + "</a>" +
      '<span class="name">' + esc(fig.label) + "</span>" +
      '<span class="stmts">' + esc(fig.stmts.filter(function (name) { return name !== "draw"; }).slice(0, 6).join(" · ")) + "</span>";
    return (
      '<article class="card' + (standalone ? " example-detail" : fig.id === state.fig ? " target" : "") +
        '" id="' + (standalone ? "drawing-" : "") + esc(fig.id) + '" data-prefix="' + prefix + '">' +
        (standalone ? exampleInfo(fig) : "") +
        '<div class="card-h">' + heading +
          '<button type="button" class="trace-toggle" disabled aria-pressed="false">源码联动</button>' +
          '<a class="open" href="#play/' + esc(fig.id) + '">编辑器</a>' +
        "</div>" +
        '<div class="split">' +
          '<pre class="code"><code>' + lines.join("") + "</code></pre>" +
          '<figure class="fig"></figure>' +
        "</div>" +
      "</article>"
    );
  }

  function renderExamples() {
    var drawings = DATA.examples;
    var detail = drawings.find(function (f) { return f.id === state.fig; });
    document.getElementById("example-search").hidden = !!state.fig;
    counterEl.hidden = !!detail;
    if (state.fig && !detail) {
      counterEl.textContent = "找不到图稿 " + state.fig;
      listEl.innerHTML = '<a href="#gallery/examples">返回图稿集</a>';
      return;
    }
    if (detail) {
      document.title = detail.title + " · HelixLang";
      listEl.innerHTML = cardHTML(detail);
      bindCards([detail]);
      return;
    }
    document.title = "图稿集 · HelixLang";
    var counts = new Map();
    drawings.forEach(function (f) {
      f.tags.forEach(function (tag) { counts.set(tag, (counts.get(tag) || 0) + 1); });
    });
    tagsEl.innerHTML = '<button type="button" class="chip" data-tag="" aria-pressed="' + !selected.size + '">全部标签</button>' +
      Array.from(counts.keys()).sort().map(function (tag) {
        return '<button type="button" class="chip" data-tag="' + esc(tag) + '" aria-pressed="' +
          selected.has(tag) + '">' + esc(tag) + " " + counts.get(tag) + "</button>";
      }).join("");
    var query = queryEl.value.trim().toLowerCase();
    var tags = Array.from(selected);
    var matches = drawings.filter(function (f) {
      return tags.every(function (tag) { return f.tags.includes(tag); }) &&
        [f.id, f.title, f.description].concat(f.tags).join(" ").toLowerCase().includes(query);
    });
    counterEl.textContent = "显示 " + matches.length + " / " + drawings.length + " 幅图稿";
    listEl.innerHTML = matches.length ? '<div class="example-grid">' + matches.map(function (f) {
      return '<a class="example-tile" href="#gallery/examples/' + f.id + '">' +
        '<img loading="lazy" alt="" src="' + examplePath(f) + '.png">' +
        '<div class="example-info">' + exampleSummary(f) + '</div></a>';
    }).join("") + "</div>" : '<p class="empty">没有匹配的图稿。请更换关键词或减少标签。</p>';
  }

  queryEl.addEventListener("input", renderExamples);
  tagsEl.addEventListener("click", function (event) {
    var tag = event.target.dataset.tag;
    if (tag === undefined) return;
    if (!tag) selected.clear();
    else if (!selected.delete(tag)) selected.add(tag);
    renderExamples();
    tagsEl.querySelector('[data-tag="' + tag + '"]')?.focus({ preventScroll: true });
  });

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
    centerTopic();
    Array.prototype.forEach.call(tabsEl.children, function (btn) {
      btn.addEventListener("click", function () {
        window.HelixShell.go("#gallery/" + btn.dataset.slug);
      });
    });
  }

  // Center the current topic in the narrow, horizontally scrolling list.
  function centerTopic() {
    var active = tabsEl.querySelector('[aria-selected="true"]');
    if (tabsEl.scrollWidth > tabsEl.clientWidth) {
      tabsEl.scrollLeft += active.getBoundingClientRect().left - tabsEl.getBoundingClientRect().left
        - (tabsEl.clientWidth - active.offsetWidth) / 2;
    }
    return active;
  }

  topicsEl.addEventListener("click", function () {
    centerTopic().focus({ preventScroll: true });
    tabsEl.scrollIntoView({ block: "start" });
  });

  function renderFilters() {
    var counts = {};
    var base = state.slug === "all" ? allFigs() : figsOf(state.slug);
    base.forEach(function (f) {
      f.stmts.forEach(function (s) {
        if (s === "draw") return;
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
      '<button type="button" class="chip" aria-pressed="' + (state.stmt === null) + '" data-stmt="">全部图形与指令</button>' +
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

  function bindCards(figs) {
    Array.prototype.forEach.call(listEl.querySelectorAll(".card"), function (card, i) {
      card._figure = figs[i];
      bindHover(card);
    });
    audit();
  }

  function renderCards() {
    window.HelixFigures.clear(listEl);
    if (state.slug === "examples") return renderExamples();
    var figs = visibleFigs();
    if (!figs.length) {
      listEl.innerHTML = '<p class="empty">这一组没有匹配的图。</p>';
    } else {
      listEl.innerHTML = figs.map(cardHTML).join("");
      bindCards(figs);
    }
    var page = state.slug === "all" ? "全部主题" : titleOf(state.slug);
    topicsEl.textContent = "↑ " + page;
    counterEl.textContent =
      "显示 " + figs.length + " / " + allFigs().length + " 组 · " + page +
      (state.stmt ? " · 语句 " + state.stmt : "");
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

  /* ---------- react to the shell's view state ---------- */

  function sync(s, resume) {
    if (resume && rendered) return;
    var examples = s.slug === "examples";
    counterEl.hidden = false;
    tabsEl.hidden = examples;
    document.getElementById("guide-intro").hidden = examples;
    document.getElementById("guide-filters").hidden = examples;
    document.getElementById("example-search").hidden = !examples;
    document.getElementById("examples-link").setAttribute("aria-current", examples ? "page" : "false");
    document.getElementById("handbook-link").setAttribute("aria-current", examples ? "false" : "page");
    if (examples) {
      state.slug = s.slug;
      state.fig = s.fig;
      rendered = true;
      renderCards();
      window.scrollTo(0, 0);
      return;
    }
    // Old chapter-only links open at the first example of the merged section.
    var figId = s.fig;
    if (!figId && !figsOf(s.slug).length) {
      if (s.slug === "gc-distribution") figId = "boxes-01";
      if (s.slug === "gaps" || s.slug === "synt") figId = s.slug + "-01";
    }
    var slug = s.slug && (s.slug === "all" || figsOf(s.slug).length)
      ? s.slug
      : firstTopic;
    // A shared link can name a figure that has moved to a different page.
    if (figId && slug !== "all") {
      var owner = DATA.pages.find(function (page) {
        return page.figs.some(function (fig) { return fig.id === figId; });
      });
      if (owner) slug = owner.slug;
    }
    state.slug = slug;
    state.fig = figId;
    if (!resume) state.stmt = null;
    renderTabs();
    renderFilters();
    rendered = true;
    renderCards();

    if (resume) return;
    var target = listEl.querySelector(".card.target");
    if (target) {
      target.style.scrollMarginTop = document.querySelector(".gbar").offsetHeight + "px";
      target.scrollIntoView({ block: "start" });
    } else window.scrollTo(0, 0);
  }

  if (window.HelixTheme) {
    window.HelixTheme.onChange(function () {
      if (!rendered) return;
      if (document.body.dataset.view !== "gallery") {
        rendered = false;
        return;
      }
      var y = window.scrollY;
      renderCards();
      window.scrollTo(0, y);
    });
  }

  window.HelixShell.onChange("gallery", sync);
})();

// One page, four views. The hash is the only state:
//
//   (empty)                 play
//   #play                   play
//   #play/<fig id>          play, with that figure's code loaded
//   #gallery                gallery, first topic
//   #gallery/<slug>         gallery, that topic
//   #gallery/<slug>/<id>    gallery, that topic, scrolled to one card
//   #compare                three-way comparison (SVG / TikZ / helixlang)
//   #size                   source size (SVG vs helixlang)
//   #<slug>                 back-compat: older links like #paths/paths-47
//
// Listeners register with onChange and get the current state immediately, so a
// script loaded later does not miss the first paint.
(function () {
  "use strict";

  var body = document.body;

  // 画廊有滚动条、编译页没有，两者内容宽度差一个滚动条，切换时会左右跳。
  // 量一次真实宽度挂成 --sbw，编译页用内边距补上这条缝。
  (function measureGutter() {
    var probe = document.createElement("div");
    probe.style.cssText =
      "position:absolute;top:-9999px;left:-9999px;width:100px;height:100px;overflow:scroll;";
    document.body.appendChild(probe);
    var width = probe.offsetWidth - probe.clientWidth;
    probe.remove();
    document.documentElement.style.setProperty("--sbw", Math.max(0, width) + "px");
  })();
  var views = Array.prototype.slice.call(document.querySelectorAll(".view"));
  var buttons = Array.prototype.slice.call(document.querySelectorAll(".seg-btn"));
  var subs = [];
  var current = { view: "play", slug: "", fig: "" };

  function parse(hash) {
    var h = String(hash || "").replace(/^#/, "");
    var parts = h.split("/");
    var head = parts[0] || "";

    if (head === "play") return { view: "play", slug: "", fig: parts[1] || "" };
    if (head === "compare") return { view: "compare", slug: "", fig: parts[1] || "" };
    if (head === "size") return { view: "size", slug: "", fig: parts[1] || "" };
    if (head === "gallery") {
      return { view: "gallery", slug: parts[1] || "", fig: parts[2] || "" };
    }
    if (!head) return { view: "play", slug: "", fig: "" };
    // #paths, #all, #paths/paths-47 -- what the gallery used before it had views.
    return { view: "gallery", slug: head, fig: parts[1] || "" };
  }

  function paint(state) {
    body.setAttribute("data-view", state.view);
    // Lock the document itself, not just <body>: a 1px rounding of
    // 100dvh minus the bar is enough to leave a scrollable root behind.
    document.documentElement.classList.toggle("is-locked", state.view === "play");
    views.forEach(function (v) {
      v.hidden = v.getAttribute("data-view") !== state.view;
    });
    buttons.forEach(function (b) {
      b.setAttribute("aria-selected", String(b.getAttribute("data-view") === state.view));
    });
  }

  function emit(state) {
    subs.forEach(function (fn) {
      try {
        fn(state);
      } catch (e) {
        console.error("[shell]", e);
      }
    });
  }

  function apply(state, opts) {
    var viewChanged = state.view !== current.view;
    current = state;
    paint(state);
    emit(state);
    if (viewChanged && !(opts && opts.keepScroll)) {
      window.scrollTo(0, 0);
    }
  }

  function go(hash, opts) {
    var next = parse(hash);
    // Keep the URL in step so Back leaves the view you came from. pushState
    // does not fire hashchange, hence the explicit apply below. A sandboxed
    // iframe throws here; the view must still switch, so the failure is local.
    try {
      if (history.pushState) history.pushState(null, "", hash);
      else location.hash = hash;
    } catch (e) {
      /* embedding context said no -- state is applied below anyway */
    }
    apply(next, opts);
  }

  buttons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      go("#" + btn.getAttribute("data-view"));
    });
  });

  window.addEventListener("hashchange", function () {
    apply(parse(location.hash));
  });

  window.HelixShell = {
    get state() {
      return current;
    },
    go: go,
    onChange: function (fn) {
      subs.push(fn);
      fn(current);
      return fn;
    }
  };

  apply(parse(location.hash), { keepScroll: true });
})();

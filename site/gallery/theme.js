// SVG colors are resolved sRGB values (see helixdraw_geometry::palette).
// Recolor the preview only. Exports keep the compiler's original SVG.
(function () {
  "use strict";

  var KEY = "helixlang-theme";
  var root = document.documentElement;
  var subs = [];
  var current = "dark";

  // Light theme overrides. Other hex colors use fallback().
  var MAP = {
    "#04060a": "#ffffff", // bg
    "#f2f7ff": "#10151d", // text
    "#b3d9ff": "#33465c", // secondary text
    "#808ca6": "#5d6779", // text_dim
    "#73d9ff": "#0a6f96", // accent
    "#ffb861": "#9a5c00", // warm
    "#6bf2ad": "#0d8a58", // match
    "#ff8c73": "#b03d27", // miss
    "#131821": "#eceff4", // neutral
    "#1b2230": "#e3e8ef",
    "#396c80": "#2a5a6b",
    "#5098b3": "#2a6f88",
    "#96e2ff": "#14657f",
    "#eaf9ff": "#0b2f3d",
    "#b8c4db": "#6b7a8f",
    "#808080": "#6f6f6f",
    "#f2944d": "#9c5300",
    // Comparison samples from SVG, TikZ and HelixLang.
    "#00a600": "#0a7d0a", // TikZ green
    "#0c0c0c": "#eceff4", // TikZ near-black fill
    "#131822": "#eceff4", // neutral in the architecture diagram
    "#1e1e1e": "#dfe4ea", // TikZ dark gray
    "#4c4cff": "#2a2ac4", // TikZ rose curve
    "#4cffff": "#0b8fa3", // TikZ cyan
    "#599ef2": "#2a6fa8", // base_c
    "#59cc85": "#17784a", // base_g
    "#9e73eb": "#6b3fb5", // base_u (T in DNA)
    "#a040a0": "#7a2a7a", // TikZ purple
    "#a0a0a0": "#6f6f6f", // gray
    "#a64ca6": "#7a2a7a", // TikZ magenta
    "#b9b9b9": "#7a7a7a", // light gray
    "#d9ffff": "#14657f", // light cyan
    "#e6e6e6": "#8a8f99", // light gray block
    "#ecd9ec": "#6b3f6b", // light purple
    "#f2994d": "#9c5300", // base_a
    "#ff4c4c": "#b03d27", // TikZ red
    "#ff8c19": "#9c5300", // TikZ orange
    "#ff9326": "#a35a00", // TikZ dark orange
    "#ffd79a": "#9c5300", // TikZ light orange
    "#ffecd9": "#e8c9a0", // TikZ orange background
    // Gradient endpoints for light backgrounds.
    "#ffffff": "#000000",
    "#000000": "#ffffff",
    // Nearby shades in the code size samples.
    "#040609": "#ffffff", // heatmap background
    "#9e72ea": "#6b3fb5", // base_u
    "#59cc84": "#17784a", // base_g
    "#f2994c": "#9c5300", // base_a
    "#f2934c": "#9c5300" // brightest heatmap cell
  };

  function hexOf(r, g, b) {
    return (
      "#" +
      [r, g, b]
        .map(function (n) {
          var v = Math.max(0, Math.min(255, Number(n))).toString(16);
          return v.length === 1 ? "0" + v : v;
        })
        .join("")
    );
  }

  // Cache each unmapped shade, including interpolated gradient colors.
  var computed = Object.create(null);

  function fallback(hex) {
    if (computed[hex]) return computed[hex];
    var r = parseInt(hex.slice(1, 3), 16) / 255;
    var g = parseInt(hex.slice(3, 5), 16) / 255;
    var b = parseInt(hex.slice(5, 7), 16) / 255;
    var max = Math.max(r, g, b), min = Math.min(r, g, b);
    var l = (max + min) / 2, h = 0, s = 0;
    if (max !== min) {
      var d = max - min;
      s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
      if (max === r) h = (g - b) / d + (g < b ? 6 : 0);
      else if (max === g) h = (b - r) / d + 2;
      else h = (r - g) / d + 4;
      h /= 6;
    }
    var nl = Math.min(0.95, Math.max(0.07, 1 - l));
    var ns = Math.min(0.55, s * 0.72);
    var q = nl < 0.5 ? nl * (1 + ns) : nl + ns - nl * ns;
    var p = 2 * nl - q;
    function ch(t) {
      if (t < 0) t += 1;
      if (t > 1) t -= 1;
      if (t < 1 / 6) return p + (q - p) * 6 * t;
      if (t < 1 / 2) return q;
      if (t < 2 / 3) return p + (q - p) * (2 / 3 - t) * 6;
      return p;
    }
    var out = hexOf(Math.round(ch(h + 1 / 3) * 255), Math.round(ch(h) * 255), Math.round(ch(h - 1 / 3) * 255));
    computed[hex] = out;
    return out;
  }

  function colorize(markup) {
    if (current !== "light" || !markup) return markup;
    return markup
      // Map the RGB bytes of #rrggbbaa first and preserve the original alpha.
      .replace(/#([0-9a-fA-F]{8})\b/g, function (m, hex) {
        var key = "#" + hex.slice(0, 6).toLowerCase();
        var to = MAP[key] || fallback(key);
        return to + hex.slice(6);
      })
      .replace(/#([0-9a-fA-F]{6})\b/g, function (m, hex) {
        var key = "#" + hex.toLowerCase();
        return MAP[key] || fallback(key);
      })
      .replace(/rgba?\((\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})\b/g, function (m, r, g, b) {
        var to = MAP[hexOf(r, g, b)];
        if (!to) return m;
        return (
          "rgba(" +
          parseInt(to.slice(1, 3), 16) + "," +
          parseInt(to.slice(3, 5), 16) + "," +
          parseInt(to.slice(5, 7), 16)
        );
      });
  }

  function emit() {
    subs.forEach(function (fn) {
      try {
        fn(current);
      } catch (e) {
        console.error("[theme]", e);
      }
    });
  }

  function set(value, persist) {
    current = value === "light" ? "light" : "dark";
    root.setAttribute("data-theme", current);

    var btn = document.getElementById("theme-toggle");
    if (btn) btn.setAttribute("aria-pressed", String(current === "light"));

    if (persist) {
      try {
        localStorage.setItem(KEY, current);
      } catch (e) {
        /* Storage may be disabled. Keep the current theme for this page. */
      }
    }
    emit();
  }

  window.HelixTheme = {
    get current() {
      return current;
    },
    colorize: colorize,
    toggle: function () {
      set(current === "light" ? "dark" : "light", true);
    },
    onChange: function (fn) {
      subs.push(fn);
    }
  };

  // Follow system changes until a preference is saved.
  var saved = null;
  try {
    saved = localStorage.getItem(KEY);
  } catch (e) {
    /* Use the system preference if storage is unavailable. */
  }
  var prefersLight =
    window.matchMedia && window.matchMedia("(prefers-color-scheme: light)").matches;
  set(saved === "light" || saved === "dark" ? saved : prefersLight ? "light" : "dark", false);

  if (window.matchMedia) {
    var mq = window.matchMedia("(prefers-color-scheme: light)");
    var onSystem = function (e) {
      var stored = null;
      try {
        stored = localStorage.getItem(KEY);
      } catch (err) {
        /* No stored preference is available. */
      }
      if (stored) return; // Keep the user's choice.
      set(e.matches ? "light" : "dark", false);
    };
    if (mq.addEventListener) mq.addEventListener("change", onSystem);
    else if (mq.addListener) mq.addListener(onSystem);
  }

  document.addEventListener("click", function (e) {
    var btn = e.target.closest && e.target.closest("#theme-toggle");
    if (btn) window.HelixTheme.toggle();
  });
})();

// 深浅两套主题。
//
// 图是编译器输出的 SVG，颜色已经解析成 sRGB 字面量，所以"跟着主题变"必须在
// 这里做一次重映射。这是编译器自己允许的，src/palette.rs 开头写着：
//
//   A consumer that draws the IR sees resolved sRGB values; it can map them
//   onto its own theme without consulting this table.
//
// 所以下面这张表不改变任何形状，只换颜色：纸变白，墨变深，色相保住，
// 亮度倒过来，饱和度压一点——深色底上的霓虹直接搬到白纸上会看不清。
(function () {
  "use strict";

  var KEY = "helixlang-theme";
  var root = document.documentElement;
  var subs = [];
  var current = "dark";

  // 深 → 浅。值取自 data.js 里实际出现的 19 种颜色，不多不少。
  var MAP = {
    "#04060a": "#ffffff", // bg，纸
    "#f2f7ff": "#10151d", // text，正文墨
    "#b3d9ff": "#33465c", // 最常见的那一级墨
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
    // 渐变的两端：深色上是"亮到纸"，浅色上就该是"暗到纸"，方向跟着翻。
    "#ffffff": "#000000",
    "#000000": "#ffffff"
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

  function colorize(markup) {
    if (current !== "light" || !markup) return markup;
    return markup
      // 先处理带透明度的 #rrggbbaa（42 张图有，漏了就会在浅色下消失），
      // 只换前六位，透明度原样带过去。
      .replace(/#([0-9a-fA-F]{8})\b/g, function (m, hex) {
        var to = MAP["#" + hex.slice(0, 6).toLowerCase()];
        return to ? to + hex.slice(6) : m;
      })
      .replace(/#([0-9a-fA-F]{6})\b/g, function (m, hex) {
        return MAP["#" + hex.toLowerCase()] || m;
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
        /* 隐私模式下记不住，不影响本次 */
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

  // 没存过就跟着系统走；系统之后变了也跟。
  var saved = null;
  try {
    saved = localStorage.getItem(KEY);
  } catch (e) {
    /* 读不到就按系统 */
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
        /* 忽略 */
      }
      if (stored) return; // 用户手动选过，就不跟着系统改了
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

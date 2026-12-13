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
    // 以下来自「横评」视图的三方对比图（直接 SVG / TikZ 预渲染 / hxs 编译）。
    // 同样是只换颜色不动形状：亮色压深、深底翻浅、色相保住。带透明度只换前六位。
    "#00a600": "#0a7d0a", // TikZ 绿
    "#0c0c0c": "#eceff4", // TikZ 近黑填充 → 浅底
    "#131822": "#eceff4", // neutral（hxs 与 01 架构）
    "#1e1e1e": "#dfe4ea", // TikZ 深灰
    "#4c4cff": "#2a2ac4", // TikZ 玫瑰线蓝紫
    "#4cffff": "#0b8fa3", // TikZ 青
    "#599ef2": "#2a6fa8", // base_c
    "#59cc85": "#17784a", // base_g
    "#9e73eb": "#6b3fb5", // base_u（DNA 的 T）
    "#a040a0": "#7a2a7a", // TikZ 紫
    "#a0a0a0": "#6f6f6f", // 灰
    "#a64ca6": "#7a2a7a", // TikZ 洋红
    "#b9b9b9": "#7a7a7a", // 浅灰
    "#d9ffff": "#14657f", // 浅青
    "#e6e6e6": "#8a8f99", // 浅灰块
    "#ecd9ec": "#6b3f6b", // 浅紫
    "#f2994d": "#9c5300", // base_a（DNA 的 A）
    "#ff4c4c": "#b03d27", // TikZ 红
    "#ff8c19": "#9c5300", // TikZ 橙
    "#ff9326": "#a35a00", // TikZ 橙（深）
    "#ffd79a": "#9c5300", // TikZ 浅橙
    "#ffecd9": "#e8c9a0", // TikZ 极浅橙（背景块）
    // 渐变的两端：深色上是"亮到纸"，浅色上就该是"暗到纸"，方向跟着翻。
    "#ffffff": "#000000",
    "#000000": "#ffffff",
    // 体量视图里几个与上面差一位的同色。
    "#040609": "#ffffff", // bg（热力图）
    "#9e72ea": "#6b3fb5", // base_u
    "#59cc84": "#17784a", // base_g
    "#f2994c": "#9c5300", // base_a
    "#f2934c": "#9c5300" // 热力图最亮格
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

  // 渐变图（热力图、螺旋）会产出成百上千个插值色，逐个写进表里不现实。
  // 兜底：保住色相，把亮度翻过来（深底上的暗色 → 白纸上的浅色，霓虹 → 墨色），
  // 饱和压一档。表里有的用表，表里没有的走这条。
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
      // 先处理带透明度的 #rrggbbaa（42 张图有，漏了就会在浅色下消失），
      // 只换前六位，透明度原样带过去。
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

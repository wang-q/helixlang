# 调色板（28 个名字）

颜色名取自 `crates/helixlang-geometry/src/palette.rs`，传入选项时要加引号，如 `fill="neutral"`。

| 名字 | hex | alpha | 说明 |
| --- | --- | --- | --- |
| `bg` | `#04060a` | 1.00 | sRGB |
| `accent` | `#73d9ff` | 1.00 | sRGB |
| `warm` | `#ffb861` | 1.00 | sRGB |
| `text` | `#f2f7ff` | 1.00 | sRGB |
| `text_secondary` | `#b8c4db` | 1.00 | sRGB |
| `text_dim` | `#808ca6` | 1.00 | sRGB |
| `paper` | `#edf2f7f2` | 0.95 | sRGB |
| `match` | `#6bf2ad` | 1.00 | sRGB |
| `miss` | `#ff8c73` | 1.00 | sRGB |
| `gap` | `#8594b2` | 1.00 | sRGB |
| `neutral` | `#131821` | 1.00 | sRGB |
| `unfilled` | `#0b0e12` | 1.00 | sRGB |
| `positive` | `#1a8094` | 1.00 | sRGB |
| `negative` | `#853340` | 1.00 | sRGB |
| `cold` | `#172133` | 1.00 | sRGB |
| `hot` | `#f2944c` | 1.00 | sRGB |
| `track` | `#73d9ff29` | 0.16 | sRGB |
| `border` | `#b2d9ff29` | 0.16 | sRGB |
| `base_u` | `#9e73eb` | 1.00 | sRGB |
| `base_c` | `#599ef2` | 1.00 | sRGB |
| `base_a` | `#f2994c` | 1.00 | sRGB |
| `base_g` | `#59cc85` | 1.00 | sRGB |
| `group_nonpolar` | `#e6bd5c` | 1.00 | sRGB |
| `group_polar` | `#61c2cc` | 1.00 | sRGB |
| `group_acidic` | `#eb7a6b` | 1.00 | sRGB |
| `group_basic` | `#8f8ff5` | 1.00 | sRGB |
| `lift` | `#fafcff` | 1.00 | sRGB |
| `none` | — | — | 不上色，如 `fill="none"` |

## 三条用法

1. 用 `alpha("match",0.16)`、`alpha("miss",0.09)` 指定颜色的不透明度。
   `text`、`math`、`chem`、`latex`、`row` 用 `color=alpha("accent",0.5)` 调整字色的不透明度。
2. `bg=true` 等价于 `bg="bg"`。`bg="warm"` 给文字换一块暖色底。
3. 十六进制色写成带引号的 `"#rrggbb"` 或 `"#rrggbbaa"`。

# 调色板：28 个名字，取自 `src/palette.rs` 的 `palette::get`

生成物，勿手改。这些是 HelixLang 自己的默认值：只写 `hxs` 也能画出同样的图，
所以除非用户给了别的调色板，一律用这些名字，别写 `#rrggbb`。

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
| `none` | — | — | 不上色（等价于 `fill=none`） |

## 三条用法

1. 淡写不写 `opacity=`：把 alpha 挂在颜色名上，`match@0.16`、`miss@0.09`。
   `text` / `math` / `row` 没有 `opacity=` 这个键，写了报「Text and math labels do not accept `opacity=`」。
2. `bg=bg` 合法：左边是键，右边是颜色名。
3. `#rrggbb` 与 `#rrggbbaa` 也收（`references/spec/HELIXLANG.md` §2.1 提醒：注释是 `//`，不是 `#`）。

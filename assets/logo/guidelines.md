# HelixLang 标志使用规范

## 1. 标志

- **创意**：从侧面看，螺旋线就是一次交叉。字标 helix 里的 x 用两股线画成，一股从另一股下面穿过；图标 hx 用的是同一套等线字母。
- **版本**

| 版本 | 文件 | 用在哪里 |
|---|---|---|
| 横排 helix·lang（主标志） | `masters/helixlang-horizontal.svg` | README 页头、文档站顶栏、幻灯片封面 |
| 横排 helix（短） | `masters/helixlang-horizontal-short.svg` | 空间窄、上下文里已经出现过全名的地方 |
| 竖排 | `masters/helixlang-stacked.svg` | 方形版面、海报、贴纸 |
| 图标 hx | `masters/helixlang-icon.svg` | 头像、应用图标、社交卡片 |
| 图标小尺寸版 | `masters/helixlang-icon-small.svg` | 32 px 以下（favicon） |
| 横排小尺寸版 | `masters/helixlang-horizontal-small.svg` | 高度不到 32 px 的横排（网页顶栏） |
| 字标 helix·lang / helix | `masters/helixlang-wordmark*.svg` | 已经有图标在旁边，或只需要文字 |
| 单色 | `one-colour/*` | 只能用一种颜色的场合（印章、激光雕刻、单色印刷） |

每个彩色版本都有 `-dark` 文件，用在深色背景上。

## 2. 安全空间

- 含字标的版本：四周留出 **1 个 x 高**（字标里字母 x 的高度）。
- 只有图标时：四周留出 **图标宽度的 1/4**。

安全空间随标志缩放，不用固定的像素值。

## 3. 最小尺寸

| 版本 | 屏幕 | 印刷 |
|---|---|---|
| 横排 helix·lang | 宽 120 px | 宽 30 mm |
| 横排 helix | 宽 88 px | 宽 22 mm |
| 字标 helix | 高 14 px | 高 4 mm |
| 图标 | 32 px（更小时用 `icon-small`，最小 16 px） | 6 mm |

## 4. 颜色

颜色直接取自 [`palette.rs`](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/src/palette.rs)，标志和项目图里的颜色是同一套。

| 名称 | palette.rs | HEX | RGB | CMYK（近似） |
|---|---|---|---|---|
| Ink 墨色 | `bg` | `#04060A` | 4, 6, 10 | 60 40 40 100（四色黑） |
| Paper 纸色 | `text` | `#F2F7FF` | 242, 247, 255 | 5 3 0 0 |
| Accent 青 | `accent` | `#73D9FF` | 115, 217, 255 | 55 15 0 0 |
| Dim 灰 | `text_dim` | `#808CA6` | 128, 140, 166 | 23 16 0 35 |
| Deep 深青（浅底专用） | 无，由 accent 加深 | `#0A78A3` | 10, 120, 163 | 94 26 0 36 |

CMYK 是按公式换算的近似值，正式印刷前请打样确认。没有指定 Pantone 色号。

**对比度**：Accent 在 Ink 上 12.7 : 1，Paper 在 Ink 上 18.9 : 1，Dim 在 Ink 上 6.0 : 1，Deep 在白底上 5.0 : 1，Dim 在白底上 3.4 : 1。lang 用 Dim 灰是有意让它退后，它在浅底上只够大字的标准，所以字标不要缩到最小尺寸以下。

**允许的搭配**：

- 浅色背景：彩色版（墨色 helix、灰色 lang、深色图标）
- 深色背景：`-dark` 版（纸色 helix、灰色 lang）
- 浅色主题里需要浅色图标时：`helixlang-icon-light.svg`（白底、墨色 h、深青 x）
- 照片或花哨背景：先放一块纯色底，或者只用图标
- 单色场合：`one-colour/` 里的黑、白或深青版本。单色版里 lang 和 helix 同色，图标只用字母、不带方块底

## 5. 字体

字标里的字母是自己画的等线几何字母，没有对应的字体文件。不要用任何字体打出 "helixlang" 来代替字标。README 和文档正文的字体不受这份规范约束。

## 6. 不要

- 拉伸、压扁、旋转、倾斜
- 改颜色，或者给 lang 换成调色板以外的颜色
- 加阴影、描边、渐变、发光
- 改变横排或竖排组合里图标和字标的大小比例或间距
- 把 x 的交叉画成实心交叉（缺口就是这个标志的意思）
- 在 32 px 以下使用标准图标（换成 `icon-small`）
- 只写 "Helix" 作为项目名（会和 Helix 编辑器混淆；短字标 helix 只在全名已经出现过的地方用）

## 7. 文件说明

- `masters/`：主文件，全部是填充路径，没有描边、文字、滤镜或位图，任何软件打开都一样。重叠的笔画放在同一个 path 里，靠 nonzero 规则合并，屏幕和印刷都没有接缝。如果要做切割、刺绣或雕刻，在矢量软件里先执行一次「合并（Unite）」。
- `one-colour/`：单色版（黑、白、深青）。
- `web/`：`favicon.ico`、`favicon.svg`、各尺寸 PNG、`apple-touch-icon.png`、`site.webmanifest`，以及 `head-snippet.html`（复制到网页 `<head>`）。
- `png/`：常用尺寸的透明 PNG。

`site/gallery/icons/` 来自 `web/`，`site/index.html` 顶栏里内联的标志是 `masters/helixlang-horizontal-small.svg`，只是 helix 改成 `currentColor`，跟着深浅主题换色。改了这里的主文件，那两处要一起换。

这个目录不进 crates.io 上的包（见 `Cargo.toml` 的 `exclude`）。

## 8. 还没做的事

- **商标检索**：没有做过，正式对外使用前建议查一次。已知 Rust 生态里有 Helix 编辑器，名字相近。

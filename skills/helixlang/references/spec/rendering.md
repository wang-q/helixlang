# 渲染与矢量输出

[规范目录](README.md) · [中间表示](ir.md) · [输出与字体](output.md) · [SVG 路径数据](paths.md#svg-路径数据)

根包将 `Figure` 借给写出端，写出端读取[绘制视图](ir.md#图形和图元) `Drawing`。编译器已经完成坐标变换、布局和锚点换算。
本章规定图元怎样写成 [SVG](#svg-坐标) 和 [PDF](#pdf-写出)，以及如何从图元定位到图稿原文。

## 绘制一幅图

1. 用 `Drawing::size()` 取得画框宽高，用 `bounds` 定位画框。各格式的原点与物理尺寸见[画框与单位](output.md#画框与单位)。
2. 按 `items` 的顺序绘制。宿主分层读取时用 `Figure::layers()`，各层在渲染器中的深度由调用方指定，
   同层保留[编译后的次序](painting.md#图层内的次序)。
   遇到 `Item::Markers` 时按批内次序逐个绘制。重合的半透明标记每次都参与混合。裁切组内的批次可跳过确定落在框外的标记，中心在框外而描边进入框内的标记仍绘制。原始中心和顺序见[数值散点的图元](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#数值散点的图元)。
3. `Item::Clip` 在指定窗口内绘制子图元。`Item::Opacity` 将子图元画在同一层，
   再将[整组的透明度](painting.md#透明组合成)应用于合成结果。
4. 路径的位置、长度与箭头端点由[路径几何](ir.md#路径几何)确定。
   [箭头轮廓与定位](arrows.md#箭头的轮廓与定位)按各端的箭头列表、线宽和路径方向计算。
5. 文字和公式使用编译时的基线。绘制公式部件时须支持[字形、横线、矩形和路径](ir.md#文字和公式)。

### 填充与描边

`Style` 的 `fill` 和 `stroke` 可分别省略。`paint_passes()` 的第一项保留路径，即使填充和描边都为空，路径仍可用作裁切窗口。
第二项只画双线的内层，沿用外层的线端、连接、虚线图案和相位。描边时，`Subpath.closed` 决定是否从该子路径的终点连回起点。
圆弧按[弓形与扇区的边界](paths.md#弓形与扇区的填充)填充。

| `Paint` 类型 | 填充效果 |
| --- | --- |
| `Solid` | 单色 |
| `Shade`、`Radial` | 两色线性渐变、两色径向渐变 |
| `Ball` | 五个色标的球面渐变 |
| `Fade` | 向边缘逐渐透明，用于阴影 |
| `Pattern` | 重复铺设图案。IR 指定 `Tile` 和颜色，写出端绘制单元图案 |

`Style.fading` 是作用于整个图元的渐变蒙版，同时影响填充、图案和描边。
渲染端若无法应用蒙版，必须报错。

### 基线换算

文本接口支持基线定位时，直接传入 `Text.pos`。如果接口按行盒顶边定位，且额外行距平均分配在上下两侧，
则从顶边向下量到基线的距离为

```text
baseline = ascent + (line_height − ascent − descent) / 2
```

其中 `line_height` 是行盒高度，`ascent` 和 `descent` 是字体 `hhea` 表对应的上高和下深。
按行盒中心定位时，从上式结果减去半个行高即可得到相对中心向下的偏移。

同一行中的斜体变量和正体数字可能使用不同的字体度量。绘制 `MathPart::Glyph` 时，
按各自的 `face` 查询度量并换算位置，使各字形的基线对齐。

## 文字与数值

`Item::Text` 允许制表符、换行符、回车符以及 U+0020 到 U+D7FF、U+E000 到 U+FFFD、U+10000 到 U+10FFFF。
SVG 用 `&#13;` 保留回车。HTML 标题也检查字符范围。Rust 调用方自行构造图元或接收外部标题时，
可用 `to_svg_with_options` 和 `to_html_with_options` 取得错误。直接返回字符串的 `to_svg` 和 `to_html`
要求输入合法。遇到非法字符，或画框、图元的几何数据中含有非有限数值时，这两个函数会 panic。

SVG 的普通几何数值舍入到小数点后两位。半径、线宽、字号和虚线起始相位等数值的绝对值不超过 0.005 时，
保留足以还原原始 `f32` 的数字。路径中相邻的两个不同点若横、纵坐标各相差不超过 0.01，
整条子路径用同样的高精度写出，控制点也参与比较。已经在 IR 中重合的点无法在写出时分开。

## SVG 坐标

IR 的纵坐标向上，SVG 的纵坐标向下。写出端把 `(x,y)` 写成 `(x,−y)`。
画框左上角为 `(min.x,−max.y)`，整幅图不再套一层翻转变换。下例中描边向外伸出 12。

```hxs
draw rect([0,0],[120,120], width=24);
```

图稿中的横、纵坐标范围都是 −12 到 132。SVG 的 `viewBox` 为 `"-12 -132 144 144"`，
故四边描边都在画框内。旋转文字时，`transform="rotate(a cx cy)"` 取原转角的相反数，
旋转中心取字盒中心，中心的纵坐标同样取负。

### 元素与属性

普通 SVG 由 `svg::to_svg` 写出，[HTML](output.md#svg-与-html) 将同一幅图放到页面中。
`svg::with_alt(document, alt)` 为这两种输出的根图形添加[替代文字](output.md#整图替代文字)，保留内部图元与源码属性。
主要元素按用途分为以下几组。

- `<svg>` 给出 `viewBox`、`width` 和 `height`。路径写成 `<path>`，几何数据使用 `M L C A Z`。
  [圆弧](paths.md#圆弧与扇区)的跨度绝对值大于 180° 时取大弧标志，跨度为负时取扫掠标志。
- 轴对齐矩形、圆和椭圆分别使用 `<rect>`、`<circle>`、`<ellipse>`。
  矩形用 `rx` 指定圆角，圆用 `r`，椭圆用 `rx` 和 `ry` 指定半径。
- 图形用 `fill` 和 `stroke` 指定颜色。描边属性包括 `stroke-width`、`stroke-dasharray`、
  `stroke-dashoffset`、`stroke-linecap`、`stroke-linejoin` 和 `stroke-miterlimit`。
  颜色写成 `#rrggbb` 或 `#rrggbbaa`，`Fade` 的末端另写 `stop-opacity="0"`。
- 普通图元的填充规则用 `fill-rule`。裁切组引用 `<clipPath>`。
  偶奇规则写在裁切区域内的图形上，使用 `clip-rule="evenodd"`，即使区域不填色也保留。
  窗口只取路径几何，排除箭头轮廓。
- `<text>` 的 `x`、`y` 给出基线位置，`text-anchor` 给出横向锚点。
  字族、字号、字重和字形分别用 `font-family`、`font-size`、`font-weight` 和 `font-style`。
  `white-space` 保留连续空格。多个字符的文字段用 `textLength` 指定排版宽度，`lengthAdjust="spacing"`
  让浏览器调整字符间距。IR 中已指定的目标宽度优先。单字没有间隙，默认沿用字形本身的宽度。
  字体替换仍可能改变字形轮廓。要固定每一笔的位置，用[轮廓模式](output.md#svg-与-html)。

### 文字与字体

默认 SVG 把普通文字写成 `<text>`。[字体模式](output.md#svg-与-html)决定查看器从哪里取得字形。
下列接口均返回 `Result<String, String>`，HTML 入口另收页面标题。

| SVG 接口 | HTML 接口 | 作用 |
| --- | --- | --- |
| `to_svg_with_options` | `to_html_with_options` | `SvgOptions { outline_text: true }` 把文字转成轮廓 |
| `to_svg_with_fonts` | `to_html_with_fonts` | 嵌入用到的完整字体文件 |
| `to_svg_with_subsets` | `to_html_with_subsets` | 嵌入本图的 TrueType 字形子集 |

轮廓模式按字族、切面与字形编号在 `<defs>` 中保存路径，`<use>` 通过 `xlink:href` 引用字形。
路径使用 `M L Q C Z`，按基线位置平移，再按字号与每 em 单位数之比缩放。空格只占宽度。
多字片段的指定宽度均摊到字间，单字保留自然宽度。

两种嵌入模式在 `<defs>` 的 `<style>` 中声明 `@font-face`，用 Base64 写入字体数据。
字体按首次使用的顺序分配字族名，内容相同的文件只嵌入一次。两种嵌入模式和轮廓模式下的等宽字都使用 Hxs Mono。
分发前需确认字体的嵌入和裁剪许可。

嵌入后按字族和已用字符裁剪字体的做法见[选择和嵌入字体](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#选择和嵌入字体)。

### 公式和图案

公式片段以逻辑像素为单位，写在 `<g transform="translate(x y)">` 中。
片段原点在字盒左上角，按基线和锚点平移。直接放入外层视口可以避免嵌套视口的宽高舍入误差，
也能保留斜体伸出字盒的部分。写出端按[公式的输入和度量](ir.md#文字和公式)生成轮廓。

SVG 直接按 `MathLayout.items` 写出字形轮廓、横线、矩形和路径，坐标乘以字号后再舍入。
整图按 `height × size` 将字盒顶边放在基线上方。PDF 和 PNG 用 `parts.projected(size)` 换算到基线坐标，
每个点的纵坐标为 `(height − y) × size`。墨迹撑高字盒时，三种格式仍按同一条基线定位。

渐变和图案在 `<defs>` 中定义，由 `fill="url(#…)"` 引用。线性渐变和径向渐变分别用
`<linearGradient>` 和 `<radialGradient>`，用 `<stop>` 指定色标。
`<pattern>` 使用 `patternUnits="userSpaceOnUse"`，单元内绘制路径、圆或矩形。
SVG 会裁去伸出[单元](painting.md#图案单元)的部分。`dots` 和 `bricks` 在四角重复绘制，
`horizontal-lines-light-blue` 的横带只需上下重复，其余两种图案各画一份。

[淡出](painting.md#淡出)用 `<g mask="url(#…)">`。蒙版按图元的绘制范围铺一层矩形，
使用 `maskUnits="userSpaceOnUse"`。灰度渐变的白色部分保留，黑色部分透明。
直线和圆形淡出由白到黑，环形淡出由黑到白再到黑。径向渐变先在单位圆内定义，
再用 `gradientTransform` 将两个半轴分别缩放到图元的范围。

## PDF 写出

[PDF 页面](output.md#画框与单位)和 IR 的纵坐标都向上。画框左下角为 `[x₀,y₀]`、宽高为 w 和 h，
每个逻辑像素对应 `s = 72 / 152.4` 个 PDF 点，`MediaBox` 为 `[0 0 w×s h×s]`。
内容流开头的 `cm` 使用矩阵 `[s 0 0 s −x₀×s −y₀×s]`，路径、线宽、虚线和字号共用这次换算。

各页通过 `Resources` 引用字体、着色、图形状态、平铺图案与外部对象。位图和透明组各用外部对象表示。
[标题、作者和主题](output.md#页面与局部位图)写入文档的 `Info`，三项都省略时不写该对象。
有替代文字的页面将整页内容标为 `MCID` 为 0 的 `Figure`，以从零开始的页序号作为 `StructParents`。
结构树按页序列出这些 `Figure`，每项用 `Pg` 指回页面，`Alt` 保存描述。
整份文件都没有替代文字时省略结构树。

### PDF 字体与文字

字体配置相同的页面共用[字体子集](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-render/src/pdf/font.rs)，按字族和切面分别收集字形。
写出端跳过空文字和字号不大于零的文字或公式，公式内部也跳过字号不大于零的单个字形。
其余字形缺失时按[缺字规则](output.md#pdf-与-png)报错。等宽正文用 Courier 系列，步进为字号的 0.6 倍。

TTC 取第 0 个字面。嵌入的 Type 0 字体使用 `Identity-H`，字符编号 CID 取子集的新字形编号。
`Tj`、宽度表 `W` 和 `ToUnicode` 使用同一套编号。多个字符共用一个字形时，
`ToUnicode` 记录最后出现的字符，其他字符用 `ActualText` 保留。
例如公式 `𝑥+x+𝑥` 中三个字母都用 `Math-Italic` 的同一个字形，中间的 `x` 单独标出原文。
PDF 记录绘制指令中的字符，命令 `\mathbb{R}` 和直接输入的 `ℝ` 分别对应 `R` 和 `ℝ`。
字宽按原字体的前进量换算到每 em 1,000 单位后取整，默认宽度 `DW` 为 1,000。
只支持下表两种轮廓，仅有 CFF2 轮廓的字体报错。

| 轮廓 | 后代字体 | 嵌入内容 | `CIDToGIDMap` |
| --- | --- | --- | --- |
| TrueType | `CIDFontType2` | `FontFile2` 内的字体子集 | `Identity` |
| CFF | `CIDFontType0` | `FontFile3` 内的 `CIDFontType0C`，只取 OpenType 容器中的 `CFF ` 表 | 省略 |

[文字写出](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-render/src/pdf/text.rs)使用 [IR 的定位结果](ir.md#文字和公式)，`Tm` 绕字盒中心旋转，转角与 IR 同向。
指定 `text_length` 时，多字片段的 `Tc` 取 `(目标宽 − 自然宽) / (字数 − 1)`，按目标宽度定位。
单字保留自然宽度。写完这段文字后将字距归零。

### PDF 路径与填充

[路径写出](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-render/src/pdf/path.rs)为每条子路径分别写 `m`，直段写 `l`，三次段写 `c`，
圆弧用 `geom::arc_cubics` 转为三次段。只有闭合子路径写 `h`。整条路径按同一规则填充，
裁切按非零或偶奇规则选 `W` 或 `W*`。双线先画外层再画内层，箭头与 SVG 共用放置后的轮廓。

- 线性渐变用轴向着色。两色插值函数的 `Domain` 为 `[0 1]`。
- 径向渐变从中心到单位框的半径 0.5。执行 `sh` 前用 `cm` 按宽高拉伸，圆变成椭圆。
- 球面着色沿用[五个色标](painting.md#渐变)。光源在左上方，SVG 的纵坐标 0.3 对应 PDF 的 0.7。
- 平铺图案的 `BBox`、`XStep` 和 `YStep` 使用逻辑像素。`Matrix` 包含[页面变换](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md#pdf-图案与蒙版)，
  图案与 SVG 共用画布原点。

### PDF 透明度与位图

填充和描边的不透明度分别写入 `ca` 和 `CA`。随位置变化的透明度用亮度软蒙版 `SMask`，
由灰度着色和 `DeviceGray` 透明组组成。渐变两端的不透明度相差超过 `1e-6` 时，
蒙版与颜色渐变共用轴线或椭圆。差值在容差内时只写 `ca`。

`Style.fading` 按整个图元的[绘制范围](painting.md#淡出)计算。蒙版区域的宽高各至少取 0.2 个逻辑像素，
再向四周各扩展较长边的一半，扩展量至少为 2 个逻辑像素。从有蒙版改为无蒙版时显式写 `/SMask /None`。

[局部位图](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#位图与分页)按指定图元次序插入。完全不透明的位图只写 RGB 图像，
其余位图另附灰度软蒙版。两个数据流[分别决定是否压缩](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md#pdf-图案与蒙版)。

## 源码位置

需要从图元定位到源语句时，调用 `compile_with_source_map(src, &vars, &font)`。
返回的 `SourceMappedFigure` 中，`origins()` 与顶层 `items` 一一对应。

| `SourceOrigin` 字段 | 含义 |
| --- | --- |
| `line` | 原始图稿的行号，从 1 开始 |
| `each_copy` | 最内层 `each` 的迭代序号，从 1 开始 |
| `usepic` | 注册图块的调用位置 `Some(PicCall { line, each_copy })`，普通语句为 `None` |
| `children` | 裁切或透明度组内各图元的来源，顺序与容器内的图元一致 |

用 `draw @dot;` 绘制绑定的组，组内的图元都指向这条 `draw`。`map` 返回的数组也遵守同一规则。
用 `draw group() { … }` 写出的子语句各自保留行号。`each` 还会记录每轮的序号。

图表的轴、刻度和独立系列指向 `draw chart` 所在行。用 `legend_key` 参加[复合图例](chart.md#复合图例)的系列，
图内数据和图例样本都指向该系列的 `line` 或 `scatter` 调用。文字指向写出 `legend` 的行。
从绑定或库里取得一整组选项时，未在现场写出的标签沿用系列调用行。把已组装的整张图交给 `draw` 时，来源仍为这条 `draw`。
[成批的散点](ir.md#绘制次序和画框)共用一条来源，SVG 在整批外面标一次行号。

使用注册图块时，调用 `Library::compile_with_source_map`。图元保留注册正文中的行号和迭代序号，
`usepic` 另记图稿内的调用行和调用所在循环的序号。图块在绘制时报错，诊断指向调用处，
消息里给出注册正文行号。正文和调用各有循环时，消息里分别列出两处的迭代序号。

`svg::to_svg_with_source_map(&figure, origins)` 给顶层和容器内的每个图元包一层
`<g data-hxs-line="…">`。由 `each` 展开的图元另带 `data-hxs-each-copy="…"`。
注册图块实例另带 `data-hxs-usepic-line`，在循环中调用时还带 `data-hxs-usepic-each-copy`。
常规的 `compile`、`compile_with_font` 与 `to_svg` 调用不添加来源属性。

## 核对方法

[SVG 测试](https://github.com/wang-q/helixlang/blob/main/tests/svg.rs)检查元素、文字和公式的写出。
[PDF 写出核对](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/rendering.md#pdf-写出核对)检查金样、分页、字体、蒙版和局部位图。
[来源测试](https://github.com/wang-q/helixlang/blob/main/tests/program_syntax/source_map.rs)核对图元、行号和迭代序号。
[文档示例](https://github.com/wang-q/helixlang/blob/main/tests/parse.rs)检查画框及 `viewBox`。
相同图稿在不同输出格式下的对照见[图形输出核对](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/rendering.md)。

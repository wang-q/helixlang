# 渲染与 SVG 写出

[规范目录](README.md) · [中间表示](ir.md) · [输出与字体](output.md) · [SVG 路径数据](paths.md#svg-路径数据)

写出端和外部渲染器都读取 `Figure`。编译器已经完成坐标变换、布局和锚点换算。
本章规定图元如何绘制、如何转换成 SVG 元素以及如何对应到图稿原文。

## 绘制一幅图

1. 用 `Figure::size()` 取得画框宽高，用 `bounds` 定位画框。各格式的原点与物理尺寸见[画框与单位](output.md#画框与单位)。
2. 按 `items` 的顺序绘制。分层读取时用 `Figure::layers()`，各层在渲染器中的深度由调用方指定，
   同层保留[编译后的次序](painting.md#图层内的次序)。
   遇到 `Item::Markers` 时按批内次序逐个绘制。重合的半透明标记每次都参与混合。
3. `Item::Clip` 在指定窗口内绘制子图元。`Item::Opacity` 将子图元画在同一层，
   再将[整组的透明度](painting.md#透明组合成)应用于合成结果。
4. 路径的位置、长度与箭头端点由[路径几何](ir.md#路径几何)确定。
   [箭头轮廓与定位](arrows.md#箭头的轮廓与定位)按各端的箭头列表、线宽和路径方向计算。
5. 文字和公式使用编译时的基线。绘制公式部件时须支持[字形、横线、矩形和路径](ir.md#文字和公式)。

### 填充与描边

`Style` 的 `fill` 和 `stroke` 可分别省略。描边时，`Subpath.closed` 决定是否从该子路径的终点连回起点。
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
要求输入合法，遇到非法字符会 panic。

SVG 的普通几何数值舍入到小数点后两位。半径、线宽、字号等尺寸的绝对值不超过 0.005 时，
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
  需要保留空白或指定宽度时使用 `white-space`、`textLength` 和 `lengthAdjust`。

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

公式排版时还有一次独立的坐标换算。ratex 的 `DisplayList` 以 em 为单位，纵坐标向下，
基线在 `y = height`。公式适配器将部件换算为逻辑像素，把原点移到基线左端，纵坐标转为向上。
从 IR 写出 SVG 时再按本章的画布规则定位。

渐变和图案在 `<defs>` 中定义，由 `fill="url(#…)"` 引用。线性渐变和径向渐变分别用
`<linearGradient>` 和 `<radialGradient>`，用 `<stop>` 指定色标。
`<pattern>` 使用 `patternUnits="userSpaceOnUse"`，单元内绘制路径、圆或矩形。
`bricks` 的边界笔画和 `horizontal-lines-light-blue` 的横带使用局部平移重复图案。

[淡出](painting.md#淡出)用 `<g mask="url(#…)">`。蒙版按图元的绘制范围铺一层矩形，
使用 `maskUnits="userSpaceOnUse"`。灰度渐变的白色部分保留，黑色部分透明。
直线和圆形淡出由白到黑，环形淡出由黑到白再到黑。径向渐变先在单位圆内定义，
再用 `gradientTransform` 将两个半轴分别缩放到图元的范围。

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
[来源测试](https://github.com/wang-q/helixlang/blob/main/tests/source_map.rs)核对图元、行号和迭代序号。
[文档示例](https://github.com/wang-q/helixlang/blob/main/tests/parse.rs)检查画框及 `viewBox`。
相同图稿在不同输出格式下的对照见[图形输出核对](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/rendering.md)。

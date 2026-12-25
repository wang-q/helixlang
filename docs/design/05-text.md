# 文字排版

字宽决定相邻两段字的起点，也决定围住文字的形状有多大。编译器先量文字，排好字盒、边框与锚点，
再把位置交给各个写出端。选项见[文本与数学](../HELIXLANG.md#25-文本与数学)，
图例见[节点](../topics/nodes.md)。表格中的数怎样传给图稿见[变量、数组和数据表](../spec/data.md)。

## 字宽和框宽

TikZ 的 `text width` 指定 TeX 排段落的宽度，`minipage` 断行后再加 `inner sep`
（`tikz.code.tex:1132,3888`）。CeTZ 用 Typst 的 `std.measure` 量内容
（`src/canvas.typ:147–204`、`src/draw/shapes.typ:1082`）。HXS 按图稿里的换行符或[指定的列宽](02-shapes.md#列宽与断行)分行。
同一份图稿换用 SVG、PDF 或 PNG 时，断行位置和边框保持不变。

[字体度量](../../src/text/font.rs)从字体的 `head` 读每 em 的单位数，从 `hhea` 读上伸和下伸。
`cmap` 把字符映到字形，`hmtx` 给出每个字形的步进。步进之和除以每 em 的单位数，
再乘字号，得到逻辑像素宽度。这里不做字偶距调整。`width("ABC",12)` 与 `text` 共用这套量法，
内置正体量得 21.90。

- 缺字时，排版按 ASCII 每字 0.55 em、其余每字 1 em 估宽。`Font::measured` 可以区分字形是否存在。
  默认的 SVG 由查看器寻找替代字体。需要字形的[嵌入、轮廓](../HELIXLANG.md#41-元素与属性)、
  [PDF](14-pdf.md#字体与文字)和 [PNG](16-png.md) 在找不到可用字形时报错。
- `face="mono"` 的步进、上伸和下伸固定为 0.600、0.935 和 0.265 em，换粗体或斜体仍占一格。
  PDF 用 Courier，SVG 的嵌入与轮廓模式用 Hxs Mono。

### 字族与切面

`face` 选字族，`cut` 选切面。形状里的字、独立文字和行内标记按所选切面量宽。
[《几何原本》](../tutorials/03-euclids-elements.hxs)的标题 `Proposition I` 用 16 号字，
内置无衬线正体宽 89.79，粗体宽 101.57。按正体宽度放下一段字会少留近 12 个像素。

内置无衬线与衬线的正体和粗体分别取自 Noto Sans SC 与 Noto Serif SC。
拉丁斜体分别用 Arimo 和 Tinos，95 个可打印 ASCII 字符的步进分别与 Arial 和 Times New Roman
的相应斜体逐字相同，中文仍用正体。调用方可以用 `Font::with_bold` 和 `Font::with_italic`
指定字体文件，命令行对应 `--bold-font` 和 `--italic-font`。

[语法图](../tutorials/04-diagrams-as-simple-graphs.hxs)中的非终结符用衬线斜体。
以 `draw rect([0,0], text="unsigned integer", face="serif", cut="italic");` 为例，
12 号字从正体换成斜体，字宽从 97.25 变为 80.32。矩形左右各留 3，
[切面测试](../../tests/cut.rs)核对的矩形宽度分别为 103.25 和 86.32。

## 多段文字

字符串里的 `[字]{color=warm cut=bold}` 给一段字指定颜色和切面。写法参考 Pandoc 和 djot 的
行内属性。方括号界定文字范围，属性写在右括号之后，嵌套时无需另找结束标记。
[行内标记解析器](../../src/text/runs.rs)分别从外层继承省略的属性。外层图形的参数仍按表达式求值。

```hxs
draw text([0,0],"[Proposition I]{cut=bold} at [A]{color=warm}", size=16);
```

[排版时](../../src/compile/emit/text.rs)把段首尾的空格计入位移，段的起点取整。
上例三段可见文字的横坐标是 0、105 和 123。SVG 为每段写出 `textLength`，
依次为 101.57、13.92 和 9.18，末段 `A` 也有宽度。`lengthAdjust="spacing"` 让查看器
在替换字体时调整字距。独立的单段文字通常按查看器的自然字宽绘制。

## 锚点、底色和文字颜色

`anchor="west"` 把字盒左边的中点放在给定坐标上，`anchor="base_west"` 放的是基线左端。
九个方位取字盒的中心、角和边中点。`base` 一组取基线，`mid` 一组取基线上方半个小写 x 高度处。
编译器把纵向对齐折算成基线的位移，IR 记录基线位置和横向对齐方式。
文字的上伸、下伸与公式的高度、深度分别决定字盒的上下边界，见[锚点测试](../../tests/anchors.rs)。

`bg=true` 在 `text` 或 `math` 前面插入一块与坐标轴平行的底色矩形。
`inset=3` 在字盒四周各留 3 个像素，组的 `scale` 不改变这段留白。`pad=2` 用于把数字 1 补成 01。
底色要求文字最终的转角为零。水平路径上的 `sloped=true` 可以满足这个条件，
沿路径逐字排列的 `along=true` 不能配底色。

`text`、`math` 和 `row` 用 `color` 指定文字颜色。边框与填充交给带文字的形状绘制。
[文字用色测试](../../tests/word_ink.rs)同时检查直接指定和从样式继承的选项。
没有笔画、填充面或端点可供设置时，对应的选项报错。`arrow="none"` 可以省略。

## 一行中的文字和公式

`row` 的各段共用一条基线。上一段的宽度、首尾空格和段间距决定下一段的位置。
公式按行内方式排，分数里的字号随之减小，求和符号的上下限排在右边。

```hxs
draw row([0,0],["A",math("x"),text("B", color="warm")], size=16, gap=4);
```

上例在公式两侧各留 4 个像素，`A` 和 `B` 的横坐标分别为 0 和 26。
[整行排版](../../src/compile/layout/content.rs)依次生成 `Item::Text`、`Item::Math`、`Item::Text`。
这里由 `row` 决定哪一段后面还有内容，SVG 给 `A` 写出 `textLength`，末段 `B` 用自然字宽。
[旋转整行](../../tests/row.rs)时，`Measure` 记录各段的宽、上高、下深和盒心到基线的距离。
编译器先把各段盒心绕整行中心旋转，再从盒心还原基线位置。写出端绕各段盒心转动文字和公式。

### 公式的外框

[公式片段](../../src/text/math.rs)优先读 ratex 输出的四个 `viewBox` 数值，
缺少有效的四元组时用布局量出的宽、高和深确定外框。
从保留两位小数的 `width` 与 `height` 反推尺寸，曾引入约 4×10⁻⁵ 的缩放误差。

SVG 把公式路径放进平移过的 `<g>`。嵌套 `<svg>` 的视口会裁掉斜体伸出字盒的部分，
部分只读单层 SVG 的工具还会漏掉整段公式。[公式测试](../../tests/math.rs)核对片段的结构，
包括同页多处公式合并后可能冲突的标识符。

## 路径上的文字方向

`sloped=true` 取路径切向来确定文字的转角。切向的横分量小于零时，两个分量一起取反。
竖直段保持原方向。PGF 的直线与曲线都按这个条件处理
（`pgfcoretransformations.code.tex:481–487,576–583`），手册的两条反向斜线见
`pgfmanual-en-tikz-shapes.tex:2016–2021`。

`offset` 沿调整后切向 `(tx,ty)` 的左法向 `(-ty,tx)` 量距离。
因此在一条向左的水平路径上，`offset=5` 仍把正向可读的标注放在上方。
[同时指定 `upsidedown=true`](../../tests/upsidedown.rs)会保留路径原方向，字转过 180°，标注落到下方。
可运行的例子见[沿路径放置文字](32-functions.md#沿路径放置文字)。

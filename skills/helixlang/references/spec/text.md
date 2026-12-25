# 文字、公式与标注

[规范目录](README.md) · [文字选项与数字格式](HELIXLANG.md#25-文本与数学) · [形状与锚点](shapes.md) · [字体度量的依据](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md#字体度量与公式排版)

本页的尺寸示例使用内置字体度量。默认 SVG 由查看器选择可用的中文字形。
直接导出 PNG 或 PDF 时，含中文的示例须用 [`--font`](output.md#命令行-hxs) 提供覆盖这些字的字体文件。更换字体会改变量出的尺寸。

## 字盒与基线

`text` 在给定坐标放置一块正文，`math` 放置一个公式。给出数字时，先按[数字格式](HELIXLANG.md#数字格式)得到文本。
正文中的 `$` 按普通字符排印。要在一句话中穿插公式，用 [`row`](#正文与公式混排)。

```hxs
draw rect([100,60], size=[80,40], name="b");
draw text([100,60],"ab", anchor="center");       // 字的中心落在 [100,60]
draw "b" | anchor("north") | text("标注", anchor="south");      // 字坐在 b 的北边，底边贴着那个点
draw math([200,60],q(\frac{a}{b}), anchor="center");
```

`anchor` 从[十五个方位](HELIXLANG.md#23-键)中选一个，默认 `base_west`。横向取左端、中间或右端。
纵向按以下位置对齐。

- `base` 一组取首行基线。`mid` 一组比基线高半个小写 x 的高度。
- `north` 和 `south` 取整块字盒的上沿和下沿，`center` 取两者的中点。
  正文上沿包括字体预留的上伸，下沿包括下伸。公式的高度与深度由排版引擎给出。
- 多行正文按同一个横向方位逐行对齐。相邻基线相距 `1.2 × 字号`，每增加一行，字盒向下增加一个行距。

图中 ab 和矩形 b 的中心重合。“标注”的下沿在矩形上边的中点，纵坐标为 80。
分式的盒心在 `[200,60]`。两段字号不同的字用 `base` 对齐时，两条基线重合，用 `mid` 则对齐小写 x 的中部。

## 正文、行内标记与字宽

独立的 `text` 只在换行符处换行。`face` 选择字族，行内标记改变一段字的颜色或切面。

```hxs
draw text([310,272],"replacement of\nthe [capacity]{color=miss}\nby [two places]{color=miss}", size=18, anchor="south");
draw text([400,310],"[Proposition I]{cut=bold}", size=16);
draw text([400,284],"[To construct an [equilateral triangle]{color=warm} on a given line.]{cut=italic}", size=16);
```

左边三行的基线间距是 21.6。右边标题为粗体，下一行整体用斜体，其中 `equilateral triangle` 还换了颜色。
嵌套标记分别继承外层的颜色与切面。属性的写法和转义见[行内标记](HELIXLANG.md#行内标记)。

量一行字时，按各段实际的字族和切面累加字形步进。切面改变字宽，上伸和下伸仍取所属字族的值。
内置拉丁斜体使用斜体字形，中文保留正体。等宽字的步进为 0.6 em。
度量不加字偶距修正。找不到字形时，ASCII 字符按 0.55 em、其他字符按 1 em 估宽。
估宽只用于布局。各个写出端对缺字的处理见[字体与缺字](output.md#字体与缺字)。

- 单段文字的首尾空格和连续空格都计宽。多段排版把各段两端的空格计入位移，段内的空格保留。
- 多行或多段时，按未取整的步进累计下一段的位置。每段可见文字起点的横坐标取整。
  SVG 用 `textLength` 固定这类段的宽度，用 `lengthAdjust="spacing"` 调整间距。
- `width(@label,12)` 以默认无衬线正体量所给字符串。下面只在左右各能留出 4 个逻辑像素时绘制文字。

```hxs
"Alpha" as @label;
60 as @bar;
draw rect([0,0],[@bar,20], fill="accent");
draw text([@bar / 2,10],@label, anchor="center",
    size=if(width(@label,12) + 8 <= @bar,12,0), color="bg");
```

柱宽为 60 时，标签的中心在 `[30,10]`。把宽度改为 20，字号为零，图中只剩矩形。
独立正文、公式和文字行的 `size=0` 省去绘制，仍检查选项、行内标记和公式。

### 多段文字的起点

下面把标题排成粗体，再接两个正体词。空格占用宽度。

```hxs
draw text([0,0],"[Proposition I]{cut=bold} at [A]{color=warm}", size=16);
```

按内置字体量，16 号的 `Proposition I` 用正体宽 89.79，粗体宽 101.57。
三个可见文字段的横坐标依次为 0、105 和 123。SVG 给每段写入 `textLength`，
宽度依次为 101.57、13.92 和 9.18。最后一段只有一个字母，也保留所量的宽度。

## 公式样式

带坐标的 `math` 默认用行间样式，`inline=false` 也取行间样式。`inline=true` 选择行内样式。
这个参数需要布尔值，省去等号和值或传入数字都报错。

```hxs
draw math([0,0],q(\frac{a}{b}), size=16);
draw math([40,0],q(\frac{a}{b}), size=16, inline=true);
```

两个分式的基线都在纵坐标 0。右边分式的分子和分母各缩小一级，上高和下深都小于左边。
求和符号在行间样式下把上下限放在正上、正下方，在行内样式下放在右侧。
形状、标注、引线文字和 `row` 中的公式都按行内样式排。
样式只控制公式内部的排版，位置仍由坐标与锚点确定。

公式内容取自表达式的字符串结果。`q(\tan\theta)` 与 `"\\tan\\theta"` 交给公式引擎的内容相同。
普通引号里的 `\t` 会先读成制表符，见[字符串插值](HELIXLANG.md#292-字符串插值与数字格式)。
支持的公式环境、禁用命令和失败处理见[公式内容与错误](HELIXLANG.md#公式内容与错误)。

### 公式禁用命令

公式内容在排版前检查以下命令。命令名后还有字母时按更长的名称处理。通过这项检查后，公式仍须满足排版引擎的语法。

- 颜色相关命令包括 `\color`、`\textcolor`、`\colorbox`、`\fcolorbox`、`\blue`、`\orange`、`\pink`、`\red`、`\green`、`\gray`、`\purple`。
- 正文命令包括 `\text`、`\textbf`、`\textrm`、`\textit`、`\textsf`、`\texttt`、`\textnormal`。
- 字号命令包括 `\huge`、`\Huge`、`\LARGE`、`\Large`、`\large`、`\normalsize`、`\small`、`\footnotesize`、`\scriptsize`、`\tiny`。
- 间距和外框命令包括 `\hspace`、`\hfill`、`\hskip`、`\kern`、`\mkern`、`\mskip`、`\raisebox`、`\rule`、`\fbox`、`\hbox`、`\boxed`、`\smash`、`\mathllap`、`\mathrlap`、`\mathclap`、`\llap`、`\rlap`、`\clap`。
- 分行、编号、链接和页面属性命令包括 `\newline`、`\tag`、`\htmlStyle`、`\htmlClass`、`\htmlData`、`\htmlId`、`\href`、`\url`。
- 定义和修改命令的写法包括 `\def`、`\gdef`、`\edef`、`\xdef`、`\let`、`\global`、`\long`、`\futurelet`、`\newcommand`、`\renewcommand`、`\providecommand`。

## 正文与公式混排

`row` 的坐标给出首行基线的左端，第二个参数是各段组成的数组。字符串直接排正文，
`text("速度", cut="bold")` 排带选项的正文，`math("v")` 排公式。段的内容须为文本，数值先用 `str` 或 `fmt` 转换。

```hxs
draw row([60,240],["半径 ",math("r")," 的圆面积是 ",math(q(\pi r^2))], size=15, gap=5);
```

四段共用纵坐标 240 的基线。每段从上一段的右端再向右量 5，正文中的空格另计。上高和下深各取所有段的最大值。
段内的 `size` 与 `color` 覆盖整行的默认值。正文段可以另设 `face` 与 `cut`，其中的行内标记优先。
公式段不接受这两个选项。段内不能单独设间距或旋转。

- 数组中单独的 `"\n"` 分行。段内的换行符和空行报错。
  例如 `draw row([0,60],["R",math("U/I"),"\n","P",math("UI")], matrix=true);` 排两行两列。
- `gap` 为一个数时只指定水平间距。默认的基线间距取 `1.2 × 整行字号` 和「上一行下深加下一行上高」中的较大值。
  `gap=[16,8]` 指定水平间距 16、两行字盒之间留白 8。行间留白不能为负。
- `matrix=true` 时各行段数必须相等。先取每列最宽一段的宽度，再按列左对齐。排完各列后，段起点的横坐标取整。

下面把第一行的公式先绑定给 `@term`。两行共用列宽，`color` 只作用于第一行的公式，`cut` 只作用于第二行的“根”。

```hxs
math("x^2", color="warm") as @term;
draw row([0,60],["平方",@term,"\n",text("根", cut="bold"),math("x")], matrix=true);
```

### 正文与公式之间的间距

```hxs
draw row([0,0],["A",math("x"),text("B", color="warm")], size=16, gap=4);
```

公式两侧各留 4 个逻辑像素。A 和 B 的基线都在纵坐标 0，横坐标分别为 0 和 26。
`row` 排到 A 时还要定位后面的公式，SVG 为 A 写入 `textLength`。末段 B 使用自然字宽。

## 旋转、路径与底色

`rotate` 绕整块字盒的中心逆时针旋转。多行、多段和公式一起排时，各段盒心围绕整块中心转，段内方向转相同的角度。
外层组的旋转改变普通正文的位置和朝向，对独立公式与 `row` 只改变位置。

### 沿路径放置文字

```hxs
draw parabola([0,0],[100,0], aspect=0.4, height=25, name="s");
draw on_path("s",0.5) | text("A", sloped=true, offset=-12);
draw circle([100,0],4, gap=40)
    | pin(["east",text("B", pinedge=options(snake=8))]);
```

`on_path("s",0.5)` 取抛物线的弧长中点。字母 A 沿切向排列，沿右法向移 12。
终点圆的引线从圆周向右走 8 个逻辑像素的直段，余下部分画成波浪线。

文字位置为 `on_path("p",t)` 时，用画布坐标系中的位置和切向，外层组的转角只计一次。

- `sloped=true` 让整块正文沿该点的切向排列。横分量为负时默认反向，竖直切向保持原方向。
  `upsidedown=true` 保留路径的原方向，必须和 `sloped=true` 一起用。`sloped` 与 `rotate` 互斥。
- 数值 `offset` 沿所用切向的左法向移动。路径向左时，单用 `offset=5` 向下移动 5，加 `sloped=true` 后向上移动 5。
- `along=true` 把单行正文逐字放在路径上。横向锚点决定文字在路径上占哪一段弧长。逐字按步进的中点取位置和方向，空白也占长度。
  字行超出路径两端、给出多行、另设 `sloped`、`upsidedown`、`rotate` 或加底色都报错。

路径的[单位切向](ir.md#弧长和切向)为 `(tx,ty)` 时，旋转角按 `atan2(ty,tx)` 换算成度，
左法向为 `(−ty,tx)`。把 `on_path("s",0.5)` 绑定给 `@p` 可以保留切向。
再做 `@p | offset([0,0])` 时只保留位置，不能用结果指定沿路径的文字方向。

`draw on_path("s",0.5) | text("Blue River", along=true, anchor="base", offset=5);`
把整行的基线中点放在弧长中点的左侧 5 个逻辑像素处。`base_west` 从该处开始排，`base_east` 在该处排完。
逐字按 Unicode 标量值拆分，保留各段颜色和字形，按各字符所在位置的法向计算纵向锚点与偏移。
方向始终沿路径前进，闭合路径也不绕回。不做连字和组合字符整形。

### 文字底色

```hxs
[40,240,120] as [@x2,@lab,@px];
each [@lab+4,304] as @y {
    draw line([10,@y],[136,@y], stroke="text_dim");
}
draw math([@x2,@lab],"1", size=13, color="text_secondary", anchor="base", bg="bg");
draw math([@px-8,300],q(\sin\alpha), size=14, color="miss", anchor="base_east", bg="bg",
    inset=3);
```

`bg` 在正文或公式之前、同一图层上绘制与坐标轴平行的矩形。宽取最宽一行，高取整个字盒的高度，四边各加 `inset`。
两条水平直线在字盒处被底色遮住。数字四周各加 2，正弦公式四周各加 3。这段距离不随组缩放。
只有最终转角为零时才能加底色。向右的水平路径上用 `sloped=true` 可以加底色，斜线上随路径转动的文字不能加。

## 按文字确定形状尺寸

矩形、椭圆和圆可以在构造时指定 `text` 或 `math`，两者互斥。
形状内的字号用 `font`，默认为 12。内文与拆分圆的下半段要直接给出，不能经 `style` 传入。
`font`、`color`、`inset` 等排版选项可以继承。前向引用锚点时也按合并后的选项量字。

```hxs
options(fill="accent") as @place;   // 库所：浅色的圆
options(fill="hot") as @trans;      // 变迁：深色的方块
draw circle([380, 470], math="p_1", style=@place, min=26, name="w1");
draw rect([270, 390], size=[22, 22], style=@trans, name="e1");
```

圆的直径至少为 26，公式较大时圆也增大。旁边的方块固定为 22 × 22。
给形状加文字后，若需要边线，须[指定描边](painting.md#默认描边和填充)。

排版后，把字盒宽、高各加两份 `inset`，记作 W 和 H。未指定精确尺寸或下限时，按以下规则确定形状。

- 矩形宽 W、高 H。梯形的上边宽 W、高 H，[下边向两侧伸出](shapes.md#边框与旋转)。
- 圆的半径为 `hypot(W/2,H/2)`。椭圆的横、纵半轴分别为 `W/√2` 和 `H/√2`，四角恰好落在椭圆上。
- 菱形两条对角线均长 `W + H`。
- 三角形顶角为 60°。令 `t = tan(30°)`，则底宽为 `2W + 2tH`，高为 `W/t + H`。
- 飞镖形取 `k = cot(22.5°)/2`。半高为 `max((W/2 + H)/k,H/2)`，半宽为半高的 k 倍。

`min` 为宽高指定下限。`min=[0,30]` 只限高度，`min=30` 同时限制两边。椭圆按外接盒的宽高取下限，
圆用两个下限中的较大值限制直径。`with(min=30)` 替换整个下限。扩大外框时，字盒仍在框中间。

`size` 或 `r` 指定精确尺寸。带内边距的字盒放不下时报错并给出所需尺寸。
椭圆要检查字盒的四个角是否都在曲线内或曲线上。多边形按转动 `borderrotate` 之前的边框检查。
`fit=true` 的形状不能带内文。外层组的合成缩放倍数与 1 相差超过 `1e-6` 时也不能带内文，即使已经给定尺寸。
可以在同一位置分两次画形状和文字。

## 形状内的换行与对齐

形状中的 `text` 统一使用一个字族、切面和颜色。它识别换行符，行内标记按字面显示。
每行去掉两端空白。未指定列宽时取最宽一行的宽度。行距为字号的 1.2 倍。

```hxs
draw rect([60, 60], text="第一行\n第二行", align="left", inset=6, stroke="accent");
```

用内置字体排这两行时，字宽 36，行距 14.4。四边各留 6，矩形宽 48、高 40.8。
`align` 控制每行在文字列中的位置。列整体在框里居中，设置 `min` 不会把短行推到框边。

```hxs
draw rect([60, 60], textwidth=120, text="A node grows from its words.", inset=6, stroke="accent");
```

`textwidth=120` 固定列宽，每个显式段落在列内折行。这里第一行是 `A node grows from its`，第二行是 `words.`。
即使两行都短于列宽，矩形仍宽 132。折行与对齐按以下顺序进行。

1. 允许在空格之后、相邻汉字之间和连字符 `-` 之后折行。折点两端的空格不排印。
   句号、逗号和右括号等不能留在行首，左括号等不能留在行尾。一个不可拆分的片段宽于整列时报错。
2. `left`、`center` 和 `right` 分别把各行放到列的左边、中间和右边。即使只有一行也按列宽对齐。
3. `justify` 将剩余宽度平分给自动折行的词间空档。段落末行、显式换行之前的行以及没有词间空档的行都靠左排。
   省去 `textwidth` 时没有自动折行，`justify` 与 `left` 的效果相同。

把列宽改为 85，按两端对齐排同一段文字。

```hxs
draw rect([0,0], text="A node grows from its words.",
    textwidth=85, align="justify", inset=6, stroke="accent");
```

首行的 `A`、`node`、`grows` 之间有两个空档，各分到剩余宽度的一半。
末行 `from its words.` 左对齐。框宽减到 97，高度仍为 40.8。

```hxs
draw rect([60, 60], text="y", textheight=21, textdepth=0, inset=6, stroke="accent");
```

`textheight` 和 `textdepth` 可以分别覆盖整块的上高和下深。两者都允许为 0，也可用于公式。
给出 `textheight` 后不再向这个数加行距。文字按字盒下沿定位。上例矩形的高度为 `21 + 0 + 2 × 6 = 33`。
形状旋转时，各行及两端对齐拆出的词都随字盒转动。

## 拆分圆

`circle` 的 `split` 指定下半段内容。上半段必须给出 `text` 或 `math`。矩形与椭圆不接受 `split`。

```hxs
draw circle([70,70], stroke="text", math="q_1", split=math("00"));
draw circle([210,70], stroke="text", text="state", cut="italic",
    split=text("output", size=9, cut="plain"));
```

左边上下两段都是行内公式。右边下半段改用 9 号正体。下半段默认继承上半段的字号、字族、切面和颜色。
可以直接给字符串，也可以用 `text` 或 `math` 设置这一段的选项。公式由引擎选择字形，切面须为 `plain`。
两段共用 `align` 与 `textwidth`。

令 w 为两段字宽的较大值，h 为两段字高的较大值。每半格宽 `w + 2 × inset`、高 `h + 2 × inset`。
两段分别在上下格内居中，取两格合起来的半对角线为圆半径。指定更大的 `r` 时，半径改变，两格间距不变。
`base` 与 `mid` 取上半段的基线与中线。

水平直径分隔两段。分隔线沿用圆的描边颜色、线宽和虚线设置。没有描边时不画分隔线。
`double` 加在外圈，分隔线仍只有一条。

```hxs
draw circle([0,0], math="q", split=text("output", size=9),
    stroke="text", double="bg", name="q");
draw bend("q","q", angle=[105,75], looseness=8, mindist=30, arrow="end");
```

这个状态的上半段是公式 q，下半段是 9 号文字。自环从圆周的 105° 处出发，回到 75° 处。
两端都以圆的外圈为边界，分隔线保持单线。

## 标注与引线

`label` 在形状旁排一行文字或公式。`pin` 另从形状到文字画一条引线。
同一形状可以[依次加上多个标注](FUNCTIONS.md#label)。标注参与画框测量，形状尺寸保持不变。

```hxs
draw circle([100, 80],40, stroke="accent", text="my", name="c") | label([60,"60"]) | label(["south","-90"]);
draw circle([300, 80],40, stroke="accent", math="q_0") | pin([60,"q"]) | pin(["east",math("x_1")]) | with(gap=30);
```

- 单个值如 `label("A")` 默认在北侧。两项数组给出位置和内容。位置可以是中心、四边、四角或以度为单位的有限角度。
  角度以 360° 为周期。位置与内容均可计算，`["east","A"] as @mark;` 后写 `label(@mark)` 与直接给出数组等价。
- 方位名取形状的[对应锚点](shapes.md#锚点)。角度取从中心发出的射线与边界的交点。
  在宽矩形上，`north_east` 取右上角，45° 射线交在上边。
- 先取位置，再按纸面上从中心到该位置的方向决定标注的锚点。距离主方向不超过 2° 时用朝向形状的一条边，其他方向用角。
  例如 2° 用 `west`，3° 用 `south_west`。上例左圆的 60° 标注用 `south_west`，南侧的标注用 `north`。
- `gap` 沿上述方向量距离，单位为画布上的逻辑像素。负值向内移，位置为 `center` 时没有位移。
  默认 `label` 贴着边界，`pin` 留出形状字体的三个 x 高度。形状上的 `gap` 适用于全部标注，单条标注的 `gap` 优先。
  上例右圆的两条引线各长 30。只给没有标注的形状设 `gap` 会报错。

```hxs
draw circle([100, 80],40, stroke="accent", text="q", name="c")
    | label(["north",text("亮", color="warm")])
    | label([180,text("贴", anchor="north", gap=10)]);
draw circle([300, 80],40, stroke="accent", text="q")
    | label(["north_west",math("a,b", name="la")])
    | pin(["east",text("X", pinedge=options(arrow=tip("to", at="start"), shorten=4), gap=30)]);
```

标注继承形状的文字选项。示例左圆的北侧文字改用 `warm`。西侧文字改用 `north` 锚点，字盒上沿的中点在圆边以西 10 的位置。
右圆的公式名为 `la`，后续可通过 `anchor("la","east")` 取公式盒的右边中点。
东侧的引线把起点从圆边向外移 4。单条标注接受的选项见[标注选项](HELIXLANG.md#标注选项)。

- 形状自身的旋转改变标注位置，标注文字保持朝向。组旋转还会转动标注正文，公式标注保持直立。
  `absolute=true` 让方向按纸面量。例如形状旋转后，`east` 仍沿纸面向右取与边框的交点。
- `outline=true` 给文字加同色边框，框的近边放在指定的标注位置，文字向内留出 `inset`。
  `name` 登记加框后的整体。单独写 `inset` 或 `width` 而未启用 `outline` 会报错。
- 引线默认用 `text_dim` 和默认线宽。`pinedge` 接收线条选项组，里面不能再套 `style`。
  `shorten` 从形状一端移动引线起点。负数移进形状，正数向字端缩，超过原长度时线段反向。
- `snake=true` 将引线变为周期 10pt、振幅 2.5pt 的正弦波，两端位置不动。
  `snake=d` 在起点保留 d 个逻辑像素的直段。d 不能为负，达到引线长度时整条保持直线。

### 旋转形状上的标注

```hxs
options(snake=8.44, arrow=tip("to", at="start")) as @lead;
draw rect([60,40], size=[64,30], rotate=30, text="A", stroke="accent")
    | label(["north",text("B", outline=true, color="warm")])
    | pin(["east",text("C", absolute=true, gap=48, pinedge=@lead)]);
```

矩形逆时针旋转 30°，北侧的 B 随边框移到左上方，文字保持直立。
`outline=true` 给 B 加框，默认四边各留三分之一字号。
C 用 `absolute=true`，从矩形中心向纸面正东取边界点。引线沿水平方向先走 8.44，再开始起伏，
箭头指向矩形。C 的字盒左边在横坐标 138 处。

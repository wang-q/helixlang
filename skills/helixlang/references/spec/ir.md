# 中间表示与路径几何

[规范目录](README.md) · [图层](HELIXLANG.md#211-图层) · [渲染与 SVG](rendering.md) · [输出与字体](output.md)

`compile` 和 `execute` 生成的 [`Figure`](https://github.com/wang-q/helixlang/blob/main/crates/helixlang-figure/src/ir/mod.rs) 使用绝对坐标，纵坐标向上，单位为逻辑像素。
图稿中出现的变量、坐标运算和样式在编译时求值。写出端按图元次序绘制。

## 图形和图元

单独构造图元可用 [`helixdraw-ir`](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/lib.rs)。
`helixlang::ir::Item` 和 `helixlang_figure::ir::Item` 都转出同一个类型。整图另存名称、绑定和字体。

`Figure::drawing()` 返回 [`Drawing`](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/drawing.rs)。
它借用整图的图元切片和字体，保留已经裁定的画框。名称、表达式绑定和分层位置留在整图中。
手工构造视图时，图元须按绘制次序排列。画框可以大于或小于图元的绘制范围。

下列简写列出 [`ir` 模块](https://github.com/wang-q/helixlang/blob/main/crates/helixlang-figure/src/ir/mod.rs)中的主要类型和字段，省略部分字段的类型。
数据结构的版本约定见[接口与版本](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#接口与版本)。

```text
Drawing<'a> {
    items: &'a [Item],
    bounds: Bounds,
    font: &'a Font,
}

Figure {
    items: Vec<Item>,
    names: BTreeMap<String, Place>,
    bounds: Bounds,
    splits: Vec<usize>,
    bindings: BTreeMap<String, expr::Value>,
    font: Arc<Font>,
}

Item =
    Line   { pts: Vec<P>, closed: bool, style }
  | Curve  { p0, c1, c2, p3, style }
  | Arc    { center, r, from, to, style }
  | Wedge  { center, inner, outer, from, to, style }
  | Rect   { min, max, radius, style }
  | Path   { subpaths: Vec<Subpath>, style }
  | Circle { center, r, style }
  | Ellipse { center, rx, ry, style }
  | Text   { pos, anchor, text, size, color, face, rotate, cut, text_length }
  | Math   { pos, anchor, rotate, latex, size, color, style: MathStyle, metrics, parts }
  | Point  { pos, name, dot, style }
  | Markers(Box<Markers>)
  | Clip   { region: Box<Item>, items: Vec<Item> }
  | Opacity { opacity: f32, items: Vec<Item>, excluded: Vec<usize> }

Subpath =
    { start: P, segs: Vec<Seg>, closed: bool }

Seg =
    Line(P)
  | Curve { c1, c2, to }

MathLayout = { baseline, axis, width, height, depth, items: Vec<MathDraw> }
MathDraw =
    Glyph { x, y, scale, font, char_code, color }
  | Line  { x, y, width, thickness, dashed, color }
  | Rect  { x, y, width, height, color }
  | Path  { x, y, commands: Vec<MathPath>, fill, color }

Place =
    Point(P)
  | Shape(Shape)

Style {
    stroke: Option<Rgba>,
    fill: Option<Paint>,
    width: f32,
    dash: Option<Dash>,
    dashphase: f32,
    dashexpand: bool,
    arrow: Arrow,
    heads: Heads,
    tips: Tips,
    cap: Cap,
    join: Join,
    miterlimit: f32,
    double: Option<Rgba>,
    core: Option<f32>,
    fillrule: FillRule,
    zigzag: bool,
    shadow: Option<f32>,
    fading: Option<Fading>,
}
```

### 绘制次序和画框

- `items` 按叠放次序保存[图元](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/item.rs)。编译器已按每层的 `depth` 排序，
  同深度保留源码次序。普通组展开为一列图元，树展开成树枝、标签等图元。
- [数值散点](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#数值散点的图元)的一批标记只占一项 `Markers`。
  `centers()` 按输入顺序保留实际绘制的中心，包括重复位置。`paths()` 按同一次序逐个生成 `Path` 或 `Circle`。
  `raster_scale()` 返回[导出倍率](output.md#散点层的导出倍率)或 `None`。指定倍率的数组和记录散点也按批次保存。
- `splits` 记录每个后续图层的起始下标。`Figure::layers()` 据此返回顶层图元的切片，
  没有分界时只有一层。图元移位时，[来源记录](rendering.md#源码位置)随之移动。
- `Clip` 只在 `region` 内显示 `items`，裁切边界本身不绘制。`Opacity` 先合成子图元再应用透明度。
  `excluded` 只在测量范围时排除对应的子图元。
- `bounds` 是应用[纸张设置](groups.md#纸张设置)后的画框，`Figure::size()` 返回宽高。
  [自动画框](painting.md#自动画框)计入描边和箭头，透明度不缩小范围。`bbox`、`left` 和 `right` 只改画框。
  浮动组可不参与自动画框，重新对全部图元调用 `bounds_of` 时会计入这些组。

### 名字与绑定

`names` 记录[命名的位置](HELIXLANG.md#位置路径与区域)。`Place::Point` 给出点，
`Place::Shape` 保存[形状](https://github.com/wang-q/helixlang/blob/main/crates/helixlang-figure/src/geometry/shape.rs)的中心、半宽向量 `u`、半高向量 `v` 和边界类型 `kind`。
向量含 `outersep` 和组变换。`base`、`mid` 给出沿 `v` 方向的比例，`tilt` 是边框自身的转角。
`Place::at()` 返回点或形状中心。路径名在编译时使用，不存入 `names`。

`bindings` 以名字为键，保存图稿顶层最后可见的 `helixlang::expr::Value`。
例如 `0.100 * @radius as @ring0_in;` 将内半径绑定给 `@ring0_in`，命中测试可以读取
`figure.number("ring0_in")`。该方法把整数和浮点数转为 `f64`，其他类型和未绑定的名字返回 `None`。
输入、字体度量和局部变量只在图稿顶层显式绑定后才出现在表中。
返回值和当前行另见[程序与求值](programs.md#取得结果)。

### 样式的处理阶段

[`Style::default()`](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/style.rs) 的 `stroke` 和 `fill` 均为 `None`，线宽为 1。
图稿省略颜色时的[默认描边](painting.md#默认描边和填充)由编译器补入。
手工构造图元时要显式指定描边或填充。

- 编译器把普通 `opacity` 乘入颜色的透明度。它还按 `zigzag` 改写路径，按 `shadow` 插入阴影图元，
  按 `dashexpand` 调整虚线图案和相位。这三个选项只在编译时使用。手工构造图元时直接给出折点、
  阴影副本和调整后的 `dash`、`dashphase`。
- `Style::include_geometry` 默认为 `false`。设为 `true` 时，即使路径没有填充和可见描边，
  量画框时也计入它的几何范围。这个字段不添加颜色。
- `Style::paint_passes()` 按次序给出[填充与描边](rendering.md#填充与描边)，包括[双线](painting.md#线型与双线)的两层。
  `outer_stroke()` 给出量画框用的外层描边。写出端对整个图元应用淡出蒙版。
  `dashphase` 指定虚线的起始相位，`core` 省略时双线的芯宽取 `width`。
- `arrow` 指定启用箭头的端点，`heads` 给出各端的箭头列表，`tips` 决定是否绘制。
  Rust 中 `Style` 和 `Heads` 用引用传递，需要独立修改时调用 `clone()`。
  `Heads::start` 和 `Heads::end` 的类型是 `helixlang::ir::TipStack`，可按下标读写。
  整个数组赋值用 `heads.end = tips.into()`，并按实际数量设置 `nend`。
  轮廓和定位见[箭头的轮廓与定位](arrows.md#箭头的轮廓与定位)。

### 手工构造

`figure_of(items)` 和 `figure_of_with(items, &font)` 从图元计算画框，名字表、层分界与绑定表均为空。
这两个函数不执行图稿编译中的合法性检查和图元变换。修改 `items` 后，调用方还要核对画框和层分界。
`splits` 须按非递减顺序排列，下标不能超过 `items.len()`，否则 `layers()` 切片可能引发 panic。

`Item::dot()` 给出可见命名点的位置和颜色。优先取填色，再取描边色。没有颜色或关闭圆点时，点名仍可用，圆点不计入画框。

`svg::to_svg` 直接返回文本，调用方须保证几何、颜色与字号有效。非法 XML 字符或散点位图导出失败会引发 panic。
要接收诊断时用 `svg::to_svg_with_options`。各格式另有
[画框要求](output.md#画框与单位)和[缺字处理](output.md#字体与缺字)。
用 Rust 直接构造图元的步骤见[集成配方](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#rust-调用方直接生成图元)。

## 文字和公式

`font` 保存量字和嵌入所用的字体。`Text` 与 `Math` 的 `pos` 是[基线锚点](text.md#字盒与基线)。
编译器将图稿指定的纵向锚点换算到基线，图元中的 `anchor` 只控制横向对齐。
`rotate` 以字盒中心为原点，逆时针为正，单位为度。接口按行盒定位时见[基线换算](rendering.md#基线换算)。

普通文字调用 [`item.text_placement(font)`](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/text.rs) 取得旋转前的基线左端、旋转中心、字盒和宽度。
只有多字片段指定 `text_length` 时，`gap` 才给出相邻字符之间增减的距离。
`positions()` 按原文次序给出每个字符与基线起点，空格也占位置。字形伸出字盒的部分另计入自动画框。
改动文字、字体或字号后重新取位置。非文字图元返回 `None`。

一个 `Math` 保存编译时排好的[绘制列表](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/formula.rs) `parts`。
`metrics = parts.metrics(size)` 给出逻辑像素下的宽度、基线到顶边和底边的距离，用于定位和量画框。
`metrics.place(pos, anchor)` 给出旋转前的基线左端、旋转中心和字盒范围。
`parts.horizontal_overhang()` 给出内置字形和矩形超出字盒左、右两端的距离，单位为 em。
自动画框计入这两段距离。相邻内容仍按字盒宽度定位，旋转中心也不变。
`latex` 字段记录公式范围内的原文，手工构图时可以为空。
`chem("H2O")` 和 `latex(q(\ce{H2O}))` 都保存 `"H2O"`，字形和位置相同。
`math("H2O")` 也保存 `"H2O"`，但 2 在基线上。`math(q(\ce{H2O}))` 保存整条公式 `"\ce{H2O}"`。
[`latex("Area $A$")`](text.md#latex-片段) 的正文和公式分别产生 `Text` 和 `Math`。
这个 `Math` 的 `latex` 字段只保存 `"A"`，不包含定界符和周围的正文。
`style` 和 `color` 记录排版时的样式和用色。各写出端按 `parts.items` 的次序绘制，颜色取自各条指令。

列表以 em 为单位，原点在字盒左上角，横坐标向右，纵坐标向下，几何量用双精度。
`height` 是计入墨迹后从顶边到基线的距离，`depth` 是下深。`baseline` 保留扩展前的上高，
供独立 SVG 片段接口使用。`axis` 给出数学轴高出基线的距离，供缺字时对齐字形。

- `Glyph` 给出字形的基线起点、相对字号、字面、字符编码和颜色。
- `Line` 从横线中心线的左端起算。虚线的每段与间隔均为线宽的三倍。
- `Rect` 从矩形左上角起算。`Path` 的指令相对于给定的起点，支持
  `MoveTo`、`LineTo`、`QuadTo`、`CubicTo` 和 `Close`。同一条指令内的子路径一起按非零规则填充。描边宽度为 0.04 em，使用圆头和圆角。

`parts.projected(size)` 按次序返回 [`ProjectedMathPart`](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/formula.rs)。
原点在公式基线左端，纵坐标向上，单位为逻辑像素。`Line` 对应 `Rule`，矩形改从左下角起算。
`Path.cmds.iter()` 逐条换算路径端点与控制点。有限的越界颜色通道取 0 到 1 中最近的端点。

`Glyph.font` 标识字面，`ch` 保存排版后的字符，`slot` 是查找字形用的字符。
例如 `𝑥` 在 `Math-Italic` 中查 `x`，因此 `ch` 是 `𝑥`，`slot` 是 `x`。
要单独保存绘制部件，用 `parts.pixels(size)` 取得 [`MathPart`](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/math.rs)。
它的 `Glyph.face` 是字面名称，`Glyph.ch` 对应上面的 `slot`，`Path.cmds` 是换算后的数组。

## 路径几何

`geom::resolve` 从一个 `Item` 取得路径，供写出端与外部渲染器共用。
下例的第一段长 30，第二段长 40。中点离起点 35，落在第二段上，坐标为 `[30,5]`，单位切向为 `[0,1]`。

```hxs
draw line([0,0],[30,0],[30,40], name="p", width=2);
draw on_path("p",0.5) | circle(2, fill="accent");
```

将首个图元交给 `geom::resolve`，再调用 `geom::at(&path,0.5)`，得到的位置与小圆的圆心相同。

### 从图元取得路径

`Line` 保存顶点列，`Curve` 保存四个控制点，`Arc` 保存圆心、半径和起止角。
圆角折线、曲线链、样条、抛物线、括号、旋转后的矩形与椭圆以及[复合路径](paths.md#复合路径)
用 `Item::Path` 表示。轴对齐的圆角矩形仍可用 `Rect`。

`Item::Path` 保存一列 `Subpath`。每支从 `start` 起笔，`ir::Seg` 只给出直段或三次段的后续点。
在 `paths` 中，圆用四段三次曲线表示，非零圆弧按跨度绝对值等分，每段至多 90°。
[`geom::Seg`](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/src/geom/mod.rs) 还保留每段起点或圆弧参数，供测长和取点。
公式轮廓使用 `ir::MathPath`，换算到逻辑像素时使用 `ir::PathCmd`。

```text
Seg =
    Line { a: P, b: P }
  | Cubic { p0: P, c1: P, c2: P, p3: P }
  | Arc { center: P, r: f32, from: f32, sweep: f32 }

Path { segs: Vec<Seg>, closed: bool }
Hit  { p: P, tangent: (f32, f32) }
End  { tip: P, dir: (f32, f32) }
Ends { start: End, end: End }

resolve(item: &Item) -> Option<Path>
length(path: &Path) -> f32
at(path: &Path, t: f32) -> Option<Hit>
at_distance(path: &Path, distance: f32) -> Option<Hit>
arrow_ends(path: &Path) -> Option<Ends>
```

| 图元 | `geom::Path` |
| --- | --- |
| `Line` | 每对相邻顶点生成一段 `Seg::Line`，沿用 `closed`。直角折线的拐点已在顶点列中 |
| `Curve` | 一段 `Seg::Cubic`，保留两个端点和两个控制点 |
| `Arc` | 一段 `Seg::Arc`，`sweep = to − from`。正值逆时针，负值顺时针，两角相等时长度为零。[图稿中的弧](paths.md#圆弧与扇区)跨度绝对值小于 360°。填充沿弦闭合，路径仍为开路径 |
| `Wedge` | 从 `from` 走外弧到 `to`，沿半径走向内弧，再反向走内弧。`closed` 补上起始角一侧的端线。`inner = 0` 时保留零长内弧 |
| `Path` | 各子路径从各自的 `start` 开始，`ir::Seg::Line` 转成 `Seg::Line`，`ir::Seg::Curve` 转成 `Seg::Cubic`。单支沿用 `closed`。多支时把每支的收口边写成直线，整条路径的 `closed` 为 `false`，子路径之间的跳跃不计入长度 |
| `Rect` | 圆角半径至多为半宽与半高中的较小值。直角矩形从左下角出发，圆角矩形从下边与右下弧的切点出发。两者都逆时针走，最后一边由 `closed` 补上 |
| `Circle` | 一段 `Seg::Arc`，起点为 `(cx + r, cy)`，从 0° 逆时针走 360°，`closed = true` |
| `Ellipse` | 四段 `Seg::Cubic`，从右端点起逆时针走一周，`closed = true` |
| `Markers` | 返回 `None`。可将 `paths()` 生成的图元逐个传给 `resolve` |
| `Point`、`Text`、`Math`、`Clip`、`Opacity` | 返回 `None`。裁剪组和透明组里的子图元可分别传给 `resolve` |

### 起点与收口

`t = 0` 对应表中每种路径的起点。矩形的有效圆角半径为 `r` 时，正半径取 `(max.x − r, min.y)`，
零半径取 `(min.x, min.y)`。改变起点会改变按弧长比例取得的位置。

`closed` 为真时，从末点向首点补一条收口边，并禁用箭头端点。收口边计入总长，零长时跳过。
整圆的收口边长为零，矩形的一边、扇区的端线和闭合折线的末段通常有正长度。
闭合路径在比例 1 处直接取首点。

### 弧长和切向

- `at(path,t)` 按总长的比例取点，`at_distance(path,d)` 按逻辑像素取点。
  两个 Rust 接口都把有限的越界值限制到两端。参数非有限、总长非有限或全长为零时返回 `None`。
  单个零长段不占弧长区间，其余段照常取点。图稿中的 [`on_path`](paths.md#参考点和端点) 对越界比例报错。
- 直段按两点距离计算。圆弧长度为 `r × |sweep| × π / 180`，切向为
  `(−sin θ, cos θ) × sign(sweep)`，其中 θ 为当前位置的弧度。
- 三次曲线按参数等分为 64 段，累加各段弦长，再按累计长度反求参数，代回三次式求点和导数。
  [几何测试](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/tests/geom.rs)用 256 段的结果作对照，样例的相对误差小于 `1e-3`。
  细长曲线的误差可能更大。
- 三次曲线的起点与第一个控制点重合，或终点与第二个控制点重合时，
  该端的切向从第一个控制点指向第二个控制点。例如[路径测试](https://github.com/wang-q/helixlang/blob/main/crates/helixlang-engine/tests/path_construction/paths.rs)中，
  起点和第一个控制点都是 `[0,0]`，第二个控制点是 `[0,1]`。即使终点在 `[1000,0]`，起点的切向仍竖直向上。
- 其余位置的一阶导数为零时，向参数增大的方向另取相距 0.01 的点。若会超过终点则向参数减小的方向取点。
  按行进方向连接两点确定切向。以上计算中，长度小于 `1e-6` 的向量视为零。
  两个控制点或取样得到的两点无法确定方向时，取从起点到终点的弦方向。
  [沿路径放置文字](text.md#沿路径放置文字)和箭头共用这个切向。

### 箭头端点

`geom::arrow_ends` 对闭合路径和没有路径段的路径返回 `None`。开路径有路径段时一次给出两端。
起点取弧长比例 0 的位置和反向切线，终点取比例 1 的位置和正向切线。
零长路径的方向与 `Style::heads_drawn` 的判据见[端点和可见性](arrows.md#端点和可见性)。

`arrow_ends` 只给出几何数据。编译器合并样式后再检查能否启用箭头。
没有端点的图形继承了箭头时，错误指向使用该样式的[绘图语句](diagnostics.md#绘图语句与循环)。
沿用纵坐标向上的渲染器直接使用 IR 坐标。圆弧与扇区按带符号的跨度取点，采样步长和三角形划分由渲染器决定。

## 核对方法

[图稿示例](https://github.com/wang-q/helixlang/blob/main/tests/parse.rs)核对中点和切向。[几何测试](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/tests/geom.rs)核对弧长、收口和零长段。
[公式测试](https://github.com/wang-q/helixlang/blob/main/tests/writers/math.rs)核对字盒、字形和轮廓。[直接生成图元](https://github.com/wang-q/helixlang/blob/main/examples/grouped.rs)对照两种输入的输出。

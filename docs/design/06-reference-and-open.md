# 参考实现与语言边界

对照 TikZ 和 CeTZ 时，先确定图上要保留的关系，再看它由谁计算、在哪一步计算。
例如，文字要贴着旋转后的边框，需分别确定边框上的点、文字盒的锚点和文字朝向。
[手册逐例记录](09-chapter-account.md)按图核对，[PGF 源码表](12-pgf-check.md)按问题查出处。
现行写法见[语言规范](../HELIXLANG.md)，新增能力的判据见[设计决定](../DESIGN.md#新增能力的判据)。

以下 PGF 文件来自 `ref/pgf_3.1.12.tds/tex/generic/pgf/`，手册源码来自同一发行包的 `pgf/`。
CeTZ 文件相对于 `ref/cetz-0.5.3/`。库的统计方法见[核对范围](#核对范围)。

## 表达式和绘制

### 求值与作用域

TikZ 用 TeX 宏解释路径，连标注里的冒号也在解析时单独处理（`tikz.code.tex:690–695`）。
作用域结束时由 TeX 恢复局部定义，PGF 另存线宽和颜色（`pgfcorescopes.code.tex:48–65`）。
CeTZ 在 Typst 里调用绘图函数，`canvas` 接收代码块的结果（`manual.typ:99–105,144–159`）。
当前点、样式、变换和节点都在 `ctx` 中。退出 `scope` 时只向外传递节点和共享状态
（`src/canvas.typ:43–71`、`src/draw/grouping.typ:85–100`）。

HXS 的图形是[表达式的值](../spec/graphics.md)。构造圆、给它加标注、将它放进数组都可以先做，
执行 `draw` 才在图上登记名字。`each` 逐项执行语句块，块内绑定随块结束而失效。
组自身的位置使用外层间距，组内省略距离的 `beside` 使用[局部间距](../spec/groups.md#局部间距)。
跨语句接续时，编译器为 `turn` 保留上一笔的末端和切向。这些计算都在写出 IR 之前完成。

### 样式与诊断

TikZ 的 `.style` 给一组键命名，键按出现次序生效（`pgfmanual-en-tikz-scopes.tex:198`）。
CeTZ 逐键合并函数、元素类型和全局样式（`docs/basics/styling.mdx:68`、
`src/styles.typ:203–220,269–345`）。HXS 的 `style` 接收一个[选项值](../spec/groups.md)，
同次调用中显式给出的选项优先，其余从样式和默认值取得。要分几步改同一项，用 `with`。

`line` 上的 `widht=2` 拼错了，诊断建议 `width`。`color="accent"` 拼写正确，
但这条路径用 `stroke` 设置描边。固定选项表让解析器和编译器能区分这两种错误。
[诊断测试](../../tests/dsl.rs)核对两条消息，[命名参数测试](../../tests/named_options.rs)还检查错误位置与重复项。

### 路径、文字和写出端

PGF 用 soft path 暂存路径命令，使用路径时才发送给驱动（`pgfsyssoftpath.code.tex:13–36`）。
CeTZ 在路径上求长度和位置（`src/path-util.typ:190–308`），最后由 `canvas` 排序并生成 Typst 的
`curve` 与 `content`（`src/canvas.typ:100–206`）。HXS 编译器先收集名字和路径，
再用同一份几何计算路径取点、裁边和装饰，见[源码的分工](../DESIGN.md#源码的分工)。

PGF 读取排好版的 TeX 盒子的宽、高、深（`pgfmoduleshapes.code.tex:851–854`），
CeTZ 用 `std.measure` 量内容（`src/draw/shapes.typ:1082`）。
HelixLang 在编译时按字体度量排字，公式交给 ratex。图框和文字位置都已写进 IR。
普通 SVG、轮廓 SVG、PDF 与 PNG 选择字形的方式见[跨格式核对](17-library.md#同一份图稿的跨格式核对)。

## 坐标与路径

### 基向量是单位阵

TikZ 的 `xyz` 把三个分量分别乘以基向量再相加，`xyz polar` 沿两根基向量确定的椭圆取点
（`pgfmanual-en-tikz-transformations.tex:59–149`、`pgfmanual-en-tikz-coordinates.tex:127–296`）。
HXS 的二维点 `[a,b]` 表示 `a·[1,0] + b·[0,1]`，长度按[逻辑像素](../DESIGN.md#长度单位与箭头尺寸)计。
例如 TikZ 默认的第三根轴 `(−3.85mm,−3.85mm)` 在图上对应 `[-23.1,-23.1]`，
见[第三条轴](../topics/coordinates.md#第三条轴)。

需要连同路径一起换基时，`paths` 的 `affine` 同时变换端点和控制点，描边宽度保持原值。
矩形数据范围到画框的映射用 `viewport`。变换顺序与精度见[路径锚点与局部坐标](01-coordinates.md#路径锚点与局部坐标)。
三维场景另由 `project` 处理[相机、近平面和遮挡](../DESIGN.md#三维投影与遮挡)。

### 何时能确定一个点

TikZ 在读坐标时计算点。CeTZ 将坐标作为数组或字典传递，再由 `_resolve-system` 分派，
还可注册新的坐标解析器（`src/coordinate.typ:283`、`src/draw/util.typ:45–57`）。
HXS 的 `lerp([0,0],[2,4],0.5)` 直接得到 `[1,2]`。`lerp("a","b",0.5)` 留到编译器能解析
两个名字时再取点，见[数组坐标](../spec/coordinates.md#何时能求出两个数)。

- TikZ 的 `+` 和 `++` 对应 `relative` 与 `advance`，区别在于是否更新[参考点](01-coordinates.md#相对坐标的参考点)。
  CeTZ 的 `rel` 和 `update` 见 `docs/basics/coordinate-systems.mdx:52–66`。
- TikZ 的 calc 库用 `!…!` 表示比例、距离和投影（`pgfmanual-en-tikz-coordinates.tex:1156–1313`）。
  [直线上取点](01-coordinates.md#比例定距和垂足)分别用 `lerp`、`toward`、`foot`。
  已知顶点时，重心坐标是加权平均。圆外一点引出的两条切线有两个切点，公式与实测见[手册第 13 章](09-chapter-account.md#13-章坐标)。
- 形状边界和路径交点按图上已有几何确定。CeTZ 的线段求交见 `src/intersection.typ:16–149`。
  这里用 `meet` [求交点](../topics/coordinates.md#两条线交在哪)，用 `through` 或 `spline` [定圆](01-coordinates.md#已知圆心与三点定圆)。

### 起点、接缝和闭合

TikZ 的 `current point is local` 在退出局部作用域时恢复参考点
（`pgfmanual-en-tikz-coordinates.tex:1033–1061`）。图稿可以把要回到的点绑定一次，下一步直接使用。
`current subpath start` 取本段起点。末点回到起点，两个端头仍各自封口。
`close=true` 才让首尾按折角相接，见[收口](../topics/paths.md#收口)。

`curve` 连写多段时共享接点，直线段也可写成控制点落在弦上的退化三次曲线。
`paths` 默认让各段单独起笔，`merge=true` 才把开放子路径接起来，空隙用直线补齐。
CeTZ 对应的两个入口是 `compound-path` 与 `merge-path`（`src/draw/shapes.typ:1982,2056`）。
[SVG 路径数据](../topics/paths.md#从-svg-取一条路径)从 `M` 或 `m` 开始，TikZ 还可接在已有路径后
（`pgfmanual-en-tikz-paths.tex:832–846`）。

### 同一路径的多次绘制

TikZ 的 `preaction` 和 `postaction` 把同一路径按另一套样式画在主图元的下方或上方
（`pgfmanual-en-tikz-actions.tex:1270–1400`）。第 187 页的蓝色外沿来自两次描边。
把矩形绑定一次，先画宽 24 的蓝色描边，再画宽 12 的红色描边，每侧露出 6 像素蓝色。

```hxs
rect([0,0],[120,120]) as @frame;
draw @frame | with(width=24, stroke="#0000ff");
draw @frame | with(width=12, stroke="#ff0000");
```

第 188 页的矩形和圆要合在一起填充。分开画时，交叠处会填两次，渐变也会各按自己的框计算。
把两者放入[同一条复合路径](01-coordinates.md#一条路径几段子路径)，只填充一次。
要保留各自的颜色再一起调淡，用[透明组](04-ink.md#透明组的交叠处)。

## 节点、连边和标注

### 形状与文字的旋转

TikZ 的 `transform shape` 把外层变换也作用在节点上。手册第 244 页第三行的 B 转了
90° + 60°（`pgfmanual-en-tikz-shapes.tex:1795–1810`）。在 HXS 中，形状的 `rotate`
同时转动边框和框内文字，多边形的 `borderrotate` 只转边框。[组的缩放](02-shapes.md#缩放组里的尺寸)改变几何尺寸，字号单独给出。
[旋转图例](../topics/coordinates.md#形状自己转)可用来核对各方位锚点的位置。

`fit` 取已有形状的边界来定框。PGF 见 `tikzlibraryfit.code.tex:22`，
CeTZ 的 `rect-around` 见 `src/draw/shapes.typ:2168`。
这里的矩形、椭圆和多边形共用[形状与锚点](02-shapes.md)的测量结果。
TikZ 默认在描边外沿取锚点，HXS 默认在边框的几何线上取点，
需要外移时给出[锚点间距](../topics/nodes.md#锚点在边框外面)。

### 连边与标注

TikZ 的 `edge` 可以挂在路径中间。HXS 用 `edges` 给一组分支指定共同起点，
起点在另一条路径上时，用 `on_path` 取点。
绘制 `draw edges([0,0],[[24,0],arm([24,12], width=6)], width=3);` 时，
[解析器](../../src/syntax/parse/graphic/composite.rs)先读分支的选项，再补共同选项，
两条直线的线宽依次为 3 和 6。指定出入角的分支展开为 `Bend`。
[连边测试](../../tests/edges.rs)将展开结果与逐条绘制的 SVG 对照。
[挂几条](../topics/paths.md#挂几条)用同一起点画出不同的连边。自环用 `bend("q","q")`。

`label` 与 `pin` 按顺序给形状追加标注。两者都要取边框点，并从方向算出文字盒的锚点。
例如 0° 取 `west`，90° 取 `south`，45° 取 `south_west`。主方向两度以内用边的中点，
超过两度用角。`pin` 另画引线，默认间距为形状字体的三个 x 高。
编译器生成普通文字或公式图元，写出端无需再次查找形状。

### 标注自己的选项

TikZ 给标注另建节点（`pgfmanual-en-tikz-shapes.tex:2170`）。
`quotes` 库把引号中的内容展开成 `label` 或 `edge node`（同文件第 2394、2407、2783 行）。
HXS 把字体、边框和引线选项交给标注自己的 `text` 或 `math`。下例给 B 加框，给 C 加引线。

```hxs
options(snake=8.44, arrow=tip("to", at="start")) as @lead;
draw rect([60,40], size=[64,30], rotate=30, text="A", stroke="accent")
    | label(["north",text("B", outline=true, color="warm")])
    | pin(["east",text("C", absolute=true, gap=48, pinedge=@lead)]);
```

B 在矩形自身的北侧。`outline=true` 给字盒加框，四边各留三分之一字号，
取自 PGF 的 `inner sep` 初值 `.3333em`（`pgfmoduleshapes.code.tex:888–889`）。
`inset` 改变留白，`width` 改变线宽。给标注命名时，后续语句可以引用整个框。
沿路径标字时可写 `draw on_path("s",0.25) | text("A", offset=4);`，
手册里的 `near start` 和 `near end` 分别对应 0.25 和 0.75。

### 标注的方向

第 250 页的两张图只差一个 `absolute`。第一张按主节点转过的东方取点，第二张按纸面正东取点。
上例 C 用 `absolute=true`，引线水平向右。两种情况下，文字盒的默认锚点都按纸面上的方向选择
（`tikz.code.tex:803–816,4486–4522`）。

第 251 页的主节点转了 90°，红色的 R 仍直立。PGF 在 `append after command` 中另起标注节点
（`tikz.code.tex:890–905`）。这里形状自身的旋转只改变标注位置，外层组的旋转还改变文字朝向。
公式标注保持直立。图例见[标注自己的样子](../topics/nodes.md#标注自己的样子)，
原图的方向和边框坐标见[文字与标注](12-pgf-check.md#文字与标注)。

### 引脚上的蛇形

第 252 页的三条波形引线都从 `4pt` 的直段开始（`pgfmanual-en-tikz-shapes.tex:2347–2354`）。
上例的 `snake=8.44` 给出换算后的像素数，`snake=true` 从起点就开始起伏。
`shorten` 另管起点离开边框的距离。多条引线可以共用 `@lead`。

PGF 的 `snake` 在首尾各用四分之一波，之间交替画半波
（`pgflibrarydecorations.pathmorphing.code.tex:162–207`）。周期 10pt、振幅 2.5pt
取自 `pgfmoduledecorations.code.tex:41–42`。`geom::snake` 每周期采样十六段，
两端固定在引线端点，箭头裁边也沿这条折线量。

## 核对范围

### TikZ 与 PGF

按 PGF 3.1.12 的文件名统计，`frontendlayer/tikz/libraries/tikzlibrary*.code.tex` 有 59 个，
`libraries/pgflibrary*.code.tex` 有 18 个。去掉前缀和后缀后有 13 个重名，合计 64 个库名。
早期对照排除了 `snakes` 和 `profiler`，因此记作 62 个。手册的示例数另按
[可见的 codeexample](09-chapter-account.md#数法)统计。

- 箭头的端点与裁线取自 `pgfcorearrows.code.tex:64–84` 和 `pgfcorepathusage.code.tex:303–347`。
  [路径连接与箭头](03-lines-and-tips.md)记录各类尖的尺寸、接法与弯曲方式。
- 图层、裁切、透明度和图案见[描边、填充与画框](04-ink.md)。图框 `ink` 量到当前语句之前，
  TikZ 的 `current path bounding box` 则只量正在构造的路径。
- `remember picture` 和 `current page` 依赖图在宿主页面中的位置
  （`pgfmanual-en-tikz-shapes.tex:2846–2993`）。HXS 的 `page` 只设置本图的纸张。
  [浮动组](04-ink.md#图元与自动画框)可以排除自动画框计算中的内容。
- `row` 可按列对齐文字和公式，`tree` 按显式树数据安排节点。
  TeX 宏、通用图布局、动画和外部图片的范围见[项目计划](../PLAN.md#不纳入近期计划)。

### CeTZ

CeTZ 0.5.3 的 `src/draw.typ` 从 `src/draw/` 下的八个文件导入 51 个名字。下面按各文件的共同用途核对。
同一用途可以横跨多个 HXS 函数，接口数量不能用来计算图稿覆盖率。

- `grouping.typ` 的 11 项涉及组、作用域、交点、锚点、层和可见性。
  HXS 的[组名](01-coordinates.md#组也是一个形状)指向量出的包围盒。组内名字仍在全图查找，
  不提供复制、枚举锚点的回调，也不读写 Typst 的上下文。
- `transformations.typ` 的 8 项涉及移动、旋转、缩放、原点和矩形映射。
  组做平移、旋转与统一缩放。六参数仿射变换用于路径，不把文字一起剪切。
- `styling.typ` 的 4 项涉及样式和记号。CeTZ 可注册记号，`src/mark.typ:243–337`
  处理路径端部的放置。HXS 从固定表选取形状，可沿路径[放置多个记号](../topics/paths.md#路径上的记号)。
- `shapes.typ` 的 19 项涉及基本图形、文本、曲线与路径。
  三点构造、Catmull–Rom 和单位张力的 Hobby 插值见[构造路径](17-library.md#构造路径和安排图层)。
  正多边形与星形生成闭合路径。文字与公式用[排版图元](../FUNCTIONS.md#排文字与公式)表示。
- `boolean.typ` 和 `clip.typ` 各 1 项。前者[计算区域边界](../DESIGN.md#区域布尔)，
  后者[限制组内图元的可见范围](01-coordinates.md#裁切组的范围)。不同图层可以引用同一个裁切窗口。
- `projection.typ` 的 5 项涉及正交、透视与三个坐标平面。
  [平面路径](../HELIXLANG.md#坐标平面与路径锚点)只作正交投影，场景中的复杂交错面需自行拆分。
- `util.typ` 的 2 项是版本断言与注册坐标解析器。HXS 使用构建时选定的库版本和固定的坐标运算。

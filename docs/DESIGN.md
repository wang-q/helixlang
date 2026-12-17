# 设计决定与依据

> 本文是总目：一项能力凭什么进来（下面的判据），每类决定写在哪一篇。语法与语义在
> [`HELIXLANG.md`](HELIXLANG.md)（冲突时以它为准），例子在 [`tutorials/`](tutorials/)。
>
> 参照：`ref/pgf_3.1.12.tds/`（TikZ 3.1.12 源码与手册），文中行号都指它。核过的事实记在
> [`design/12-pgf-check.md`](design/12-pgf-check.md)。

[弹簧的伸长量](topics/paths.md#弹簧的伸长量)沿用 CeTZ 的上弧和回弯，见
`ref/cetz-0.5.3/src/lib/decorations/path.typ:290–365`。PGF 在
`pgflibrarydecorations.pathmorphing.code.tex:214–264` 用四段三次曲线画一圈，末尾另排半圈。
这里按 CeTZ 默认的 150% 取半圈长的回弯。为使弯曲路径上的相邻圈共用端点，
回弯以弧长分界点为中心，沿该点切向两侧对称展开。每段的两个控制点从各自端点沿弦的左法向移出
振幅的 4/3，三次曲线在参数 1/2 处恰好达到指定振幅。回弯的弦方向相反，弧顶随之换边。

[时钟二分频](topics/paths.md#时钟二分频)的方波采用 CeTZ 的 `square` 默认分点，
见 `ref/cetz-0.5.3/src/lib/decorations/path.typ:455–499`。每个周期在中点换边。
CeTZ 把振幅除以二作为偏移量。这里的 `amplitude` 和锯齿、正弦波一样，直接给出到原路径的距离。
曲线上的折点按弧长取样，各自沿当地法向偏移。

[逐字沿路径排版](topics/nodes.md#逐字沿路径排版)沿用 PGF 的 `text along path`。
`pgflibrarydecorations.text.code.tex:114–122` 在放置字盒之前和之后各走半个字宽。
`along` 按这个顺序用 `geom::at` 取点与切向，逐字写成 `Item::Text`。路径回头时保留行进方向，
逐字翻正会让相邻的字朝向相反。`sloped` 仍取一处切向旋转整行。

[PDF 文档信息](design/14-pdf.md)由写出端接收。同一份 IR 可以用不同的标题、作者和主题导出。

[分类树的注释列](topics/tree.md)用枝端坐标对齐。按枝长或层级排布时，
`name=` 把带标签的节点登记为点，文字宽度与字号不改变枝端的位置。
按名读表时，TSV 的文本键和调用方的词键按相同的字符串比较。

[句法树](topics/tree.md#句法树的节点框)的父子框宽度不同。`src/tree/tidy.rs` 按 van der Ploeg
（2014）的非分层树算法排布。先从根向右累加框宽与间隔，再从叶向根合并上下轮廓。
相邻子树的轮廓按框的右边界向前走，短的走完后接到长的剩余部分。若两棵深子树之间
还有浅子树，新增的间距按兄弟次序分摊。最后从根向叶累加纵向位移。
登记锚点和写出框线用同一份测量结果，组缩放改变间距，字号和框内留白保持原尺寸。

## 判据：一项能力凭什么进来

不接受"TikZ 有，所以我们也应该有"。每一项先过这些：

1. **有图在用。** 没有一张真实的 `.hxs` 需要它，就不做。"真实"指 `figures/` 或调用方真生成
   的文件；教程里的旧写法不算——那是教学装置，不是需求。
2. **一次只加一种。** 一项从解析器到写出端走完、测试与文档补齐，再开下一项。
3. **图是数据，不是程序。** 不引入运行期求值、条件、宏；序列按元素复制语句，`each` 按列表展开语句块。两者都在解析前完成。
4. **不静默降级。** 语法不认识就报错，语义做不了就报错，不做"近似一下算了"。
5. **改规则与补能力分开。** 动一条已写死的规则要单独提、单独说理由，不能夹在功能里。
6. **每项要有验收面。** 解析器正例与错例、编译到 IR 的测试、SVG 输出、一张真实图、文档。

两条补充，是上面第 1、3 条的推论，但值得单列：

7. **结构性缺口优先于语法糖。** 像 `tan` 那种"一句话"的功能加十个，也不会让一张写不出来的
   图变得可写；"坐标不能算、路径不能拼"是这张图缺一个维度。
8. **每项要说出它删掉哪些手写数字。** 说不出具体位置就不做；"省两行"不是理由。

写法上还有两条：

- **语义在 TikZ 里找得到原话**，引行号；不同之处要说出理由，不靠"我觉得"。
- **同一件事只有一个说法。** 这条挡掉了 `left=` / `right=`（位置由 `anchor=` 与坐标管）、
  `right=24 of a`（盒子在哪有两个答案）、`[墨|字]`（行内标记有两个形状）。

## 目录

判据与下面两节留在本文，其余按主题分在 [`design/`](design/) 各篇：

- 本文：判据、度量、源码的分工
- [`design/01-coordinates.md`](design/01-coordinates.md)：坐标与代数、名字与路径、几何计算
- [`design/02-shapes.md`](design/02-shapes.md)：形状与盒子
- [`design/03-lines-and-tips.md`](design/03-lines-and-tips.md)：线与尖
- [`design/04-ink.md`](design/04-ink.md)：墨
- [`design/05-text-and-data.md`](design/05-text-and-data.md)：字与数据，包括表字段与两列计算结果如何组成折线
- [`design/06-reference-and-open.md`](design/06-reference-and-open.md)：参照与判过
- 核对记录与代码量：[`design/12-pgf-check.md`](design/12-pgf-check.md)、
  [`design/13-code-size.md`](design/13-code-size.md)

## 度量：六十像素一厘米

一厘米是六十像素，这一句定下纸的 dpi：60 × 2.54 = 152.4。其余长度都由它算：`1mm` 是 6，
`1pt` 是 `60 × 2.54 ÷ 72.27` = 2.1088，因为 TeX 的 pt 是 1/72.27 英寸。语法那一侧的表在
`HELIXLANG.md` §2.1。

这个常数曾经在三个文件里各写一份（`tips.rs`、`svg.rs`、`compile/style.rs`），现在只有
`src/units.rs` 的 `PT`。改 dpi 只改那一行。

箭头的尺寸表是唯一没跟上的地方。表里的数是按 96 dpi 换出来的（`1pt = 4/3`，`1mm = 3.78`），
比 `PT` 小 1.5875 倍，而 `stroked()` 里那两支画出来的箭头已经用 `PT`。同一份表里两套换算，
`ClassicalRight` 与 `CmRight` 因此比其余十一支大 1.59 倍。现在整张表乘 `PT ÷ (4/3)`，
十三支落在同一套数上。乘过之后箭头相对字号更大：字号与箭头成了两个独立的绝对量，改字号
不动箭头。

两家参照都只有一套长度。PGF 的箭头尺寸是 `\newdimen`，默认值写 `3pt 4.5`
（`pgflibraryarrows.meta.code.tex:130-135`、`:905-912`），TeX 排版时统一换算到输出设备。
CeTZ 的 mark 默认 `.2cm`（`src/styles.typ:21-24`），它的画布是 `length: 1cm`
（`src/canvas.typ:20`），所以写 cm 等于写坐标数。两边都没有"样式里的 pt 另按一个系数缩"
这一层，PGF 的箭头 `3pt` 与正文 `10pt` 是两个独立的数。

## 源码的分工

[`svg` 语句](topics/paths.md#从-svg-取一条路径)沿用 TikZ 的引号写法。解析器在 `src/syntax/parse/svg_path.rs` 中把相对位置和反射控制点换成绝对坐标。二次段按 CeTZ `src/bezier.typ:180` 升为三次。椭圆弧按 PGF `pgfcorepathconstruct.code.tex:460` 的端点算法求圆心，在单位圆上调用 `geom::arc_cubics`，再缩放、旋转到椭圆。编译器翻转纵坐标后交给 `paths` 的样式与区域处理。两个写出端共用原来的 `Item::Path`。

源码按职责分目录。公开模块由 `src/lib.rs` 导出，调用方仍用 `helixlang::parse`、
`helixlang::geom`、`helixlang::svg` 等路径。目录名只在 crate 内使用。

`src/syntax/vars/` 在解析前展开变量。`scan` 找语句边界，`bind` 处理绑定，`each` 和
`expand` 展开循环和语句，`columns` 记录替换前的列。`src/syntax/parse/` 的入口是
`parse_subset`。各语句共用坐标、键和值的 Chumsky 组合子，构造顺序集中在
`grammar.rs`。间距处理和诊断分别在 `spacing.rs` 与 `diagnostic.rs`。

`src/compile/mod.rs` 按顺序调用 `declare`、`collect`、`emit_all`，收齐裁切范围后求画框。
各阶段在同一个 `Compiler` 上工作。前向引用需要先收集名字，生成图元又要读同一张名字表。
`source.rs` 把诊断和图元位置映回原文，`library.rs` 管图块与坐标的登记。

| 编译器目录 | 分工 |
| --- | --- |
| `resolve/` | 声明和收集名字，解析坐标、组变换、树选项与子树 |
| `emit/` | 按语句分派，生成组、线、形状、区域、文字、公式、网格、图表与树 |
| `layout/` | 量字盒、排混合行、求框角与边界、放置标注和钉 |
| `path/` | 构造描边与区域边界，沿路径放置装饰和记号 |
| `scene/` | 处理图层、裁切与画框 |
| `style/` | 保存键名表，读取键，按固定顺序应用填色、线型、箭头和效果 |

收集有名字的路径与生成图元都调用 `path/stroke.rs` 的 `stroke_item`。前一轮供其他语句
按路径取点，后一轮按绘制顺序输出。两轮的相对坐标起点和诊断处理各由调用处管理。
组的斜放同样由两处共用 `resolve::sloped_group`。

`src/geometry/` 放路径几何与形状锚点。`src/path/` 读箭头和记号的写法，`Tip` 与
`Place` 等供调用方读取的数据留在 `src/ir/`。`src/text/` 负责字体、富文本与公式，
`src/data/` 读 TSV 和 Newick，树布局在 `src/tree/`。

两个写出端共用 IR。`src/render/svg/` 处理 SVG、HTML、字形轮廓与嵌入字体。
`src/render/pdf/` 的入口管理页面资源和图元分派，`font` 收集并嵌入字体，`text` 写文字
和公式，`path` 写路径与箭头，`paint` 写图案、渐变和蒙版，`validate` 检查数值。

### 线性图表的刻度与系列

`chart` 按 TikZ datavisualization 的两根轴组织系列。
`ref/pgf_3.1.12.tds/tex/generic/pgf/frontendlayer/tikz/libraries/datavisualization/tikzlibrarydatavisualization.code.tex`
第 1159–1202 行按相位和步长排刻度，第 1254–1302 行给出自动步长的分档。
这里固定相位为零，按 `euro about strategy` 把跨度除以期望间隔数，化到首位在 1 到 10 之间，
在 1.5、3、7 处分档，取 1、2、5、10，再乘回原来的十次幂。
每个位置单独乘序号，避免反复加步长积累偏差。次刻度默认关闭，`minor` 对应
`minor steps between steps`。

`pgfmanual-en-dv-visualizers.tex` 第 70–117 行分折线与散点。这里系列直接引用表名与列名，
共用一对轴，图例按声明顺序排在右边。
同一文件的 `logarithmic/.style` 把 1 映到 0、10 映到 1。这里按十进制指数套用原来的步长分档，再把刻度换回原值。
误差带沿用闭合折线，上下界先按读数加减误差，再分别映射。
PGF 的 `modules/pgfmoduleplot.code.tex` 用 `pgfplotstreamnewdataset` 结束一段采样。窗口表缺行时没有分隔符，
这里由 `gap` 指定最大的横坐标间距，在映射前按原始单位分段。为免 0.8 减 0.7 略大于 0.1，比较时容许阈值的万亿分之一。
每段单独围出误差带，整个系列只登记一个图例。
`ref/cetz-0.5.3/CHANGES.md` 第 149–150、184–185 行记载绘图库已移到包外，
第 253 行记载标记尺寸与画布缩放分开。组缩放改变数据框的宽高，散点与图例共用
`src/path/mark.rs` 的轮廓，按输出像素画。

## 核对记录

核过的事实（PGF 3.1.12 的行号与结论）在 [`design/12-pgf-check.md`](design/12-pgf-check.md)；`ref/` 是定版，
行号不漂，那份表留着免得再翻一遍源码。

## 代码量与口径

行、语句、字符与 TikZ 的对比是一张快照，在 [`design/13-code-size.md`](design/13-code-size.md)。

## 图块、投影与区域

图块按 TikZ pics 的局部变换展开。Rust 的 `Library::register_pic` 接收图块正文，`register_coordinate` 接收 `ast::Coord`。
调用 `Library::compile` 时坐标与图内的点一起解析。记号在路径上取点，用 `usepic` 放置。库的定义只供该次编译使用，重名报错。
投影沿用 CeTZ 的相机次序，区域运算沿用它的双绕数判定，见[设计记录](design/15-projection.md)。

多行按各行的上高与下深排版。矩阵参考 PGF 的 `pgfmodulematrix.code.tex`，先量每格再定列宽。
树的时间轴沿用图表的线性刻度，折叠在登记名字与排版前进行。

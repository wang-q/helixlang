# PGF 3.1.12 与 CeTZ 0.5.3 核对记录

按问题查两个项目的源文件、行号和测量值。按 TikZ 手册页码查例子见[第 13–17 章](09-chapter-account.md#页号)。
表中保留核对时的 HXS 记法，现行语法见[语言规范](../HELIXLANG.md)。

- `pgfmanual-*.tex` 在 `ref/pgf_3.1.12.tds/pgf/`，PGF 实现路径相对于 `ref/pgf_3.1.12.tds/tex/generic/pgf/`。
- CeTZ 的 `src/`、`docs/` 和 `cetz-core/` 相对于 `ref/cetz-0.5.3/`。只标行号时沿用前一个文件。

| 查源码和读数 | 查 HXS 的取舍 |
| --- | --- |
| [坐标与求交](#坐标与求交) · [路径与曲线](#路径与曲线) | [坐标与变换](../DESIGN.md#坐标求值与变换) · [求交](../DESIGN.md#求交与选点) · [曲线与接缝](../DESIGN.md#曲线构造与接缝) |
| [形状与锚点](#形状与锚点) · [文字与标注](#文字与标注) | [形状与锚点](../DESIGN.md#形状的测量与锚点) · [标注的方向](../DESIGN.md#标注的方向) |
| [图块与矩阵](#图块与矩阵) | [公开位置](../spec/groups.md#公开图块内的位置) · [组图排版](../DESIGN.md#组图中的范围和排版) |
| [描边与装饰](#描边与装饰) · [箭头与链尾](#箭头与链尾) | [路径与装饰](../DESIGN.md#路径与装饰) · [箭头与线端](../DESIGN.md#箭头轮廓与线端) · [虚线](../DESIGN.md#描边图案与阴影) |
| [填充与阴影](#填充与阴影) · [画框与裁切](#画框与裁切) | [图案与阴影](../DESIGN.md#描边图案与阴影) · [画框与绘制次序](../DESIGN.md#画框与绘制次序) · [裁切组的范围](../spec/painting.md#裁切窗口) |
| [语言与实现](#语言与实现) | [参考实现与语言边界](../DESIGN.md#参考实现与语言边界) |

## 坐标与求交

| 项 | 位置 | 事实 |
| --- | --- | --- |
| `-\|` / `\|-` | `pgfmanual-en-tikz-coordinates.tex:686-720` | 核心语法；`(2,1 \|- 3,4)` = `(3,4 -\| 2,1)` = `(2,4)` |
| `-\|` / `\|-`（路径） | `pgfmanual-en-tikz-paths.tex:278-305`、`frontendlayer/tikz/tikz.code.tex:2881-2905`、`:2916-2940` | "先横后竖"/"先竖后横"；拐点用 `\tikz@lasty`（或 `\tikz@lastx`）与目标点拼，两个都是画布坐标；目标是形状时边界射线朝拐点打 |
| `!t!` | `pgfmanual-en-tikz-coordinates.tex:1159-1200` | `(1−t)a + t·b`；`t` 可在 `[0,1]` 外；可带 `角度:` 旋转 |
| `!1cm!` 与投影 | `frontendlayer/tikz/libraries/tikzlibrarycalc.code.tex:271`、`:288` | 带单位的距离从起点量。`(a)!(p)!(b)` 取 `p` 到直线 `ab` 的垂足 |
| 极坐标（两套） | `frontendlayer/tikz/tikz.code.tex:5303-5322` | 带单位走 `\pgfpointpolar`，不带单位走 `\pgfpointpolarxy`（乘 x/y 单位向量） |
| 负半径 | `basiclayer/pgfcorepoints.code.tex:646` | `x=r·cos`、`y=r·sin`，负半径合法（就是镜像） |
| `tan` | `math/pgfmathfunctions.trigonometric.code.tex:192` | `sin × reciprocal(cos)` |
| `reciprocal(0)` | `math/pgfmathfunctions.basic.code.tex:203` | 报 "cannot divide any number by zero"——`tan(90)` 在 TikZ 里是错误 |
| `turn` 的参考方向 | `frontendlayer/tikz/tikz.code.tex:373–386`、`:3179–3223`、`:3249–3254` | TikZ 将 `\tikz@tangent` 指向当前点的单位向量作为横轴。读完两个控制点和端点后才更新切向，三处 `turn` 共用曲线起点的到达方向。第 148 页的[曲线](09-chapter-account.md#turn)中，重合的控制点和端点各距起点 1 cm，方向分别为 135° 和 45°，见[切向测试](../../tests/drawing_exports/turn.rs) |
| 所有名字一张表 | `modules/pgfmoduleshapes.code.tex:69`、`:329`、`:847` | `\coordinate` 就是一种 shape；`\xdef` 覆盖，重名不报 |
| 路径名 | `frontendlayer/tikz/libraries/tikzlibraryintersections.code.tex:39` | `name path` 在 `\tikz@intersect@namedpaths`，是库不是核心 |
| `name path` 的语义 | `pgfmanual-en-tikz-coordinates.tex:775-790` | 给路径命名并存几何；与 `name`（只挂 hyperlink）不同；手册第一个例子是椭圆与矩形求交 |
| `name intersections` | `pgfmanual-en-tikz-coordinates.tex:799-804` | 交点默认命名为 `intersection-1`、`intersection-2` 等。 |
| TikZ 的九个交点与 `sort by` | 手册第 145–146 页，`pgfmanual-en-tikz-coordinates.tex:839–846`、`:890–907`，`frontendlayer/tikz/libraries/tikzlibraryintersections.code.tex:123–136` | 两条三次曲线有九个交点。`sort by` 将指定的路径名与两个输入名比较，按第一条或第二条路径排序。HXS 的[九交点示例](../spec/paths.md#按顺序取交点)交换两条路径来选择次序。 |
| CeTZ 的交点锚点 | 手册第 27 页，`src/draw/grouping.typ:109–117`、`:184–211` | 示例的前两项是[圆与三次曲线](../spec/paths.md#圆与曲线)。`intersections` 收集交点后可用回调排序，再按精度去重，从 `"0"` 开始登记锚点。`for-each-anchor` 逐点放置记号。 |
| `intersections` 的采样 | `libraries/pgflibraryintersections.code.tex:689`、`:12` | 二分容差 `0.1pt`；文件头一处注释说两条曲线各 600 个采样点时还好，超过 700 就失败 |
| 基向量与 `xyz` | `pgfmanual-en-tikz-transformations.tex:59-149`、`pgfmanual-en-tikz-coordinates.tex:127-296` | `x` / `y` / `z` 三根向量，初始 1cm、1cm、`(-3.85mm, -3.85mm)`；`(a,b)` 是 `a·x + b·y`，`(a,b,c)` 再加 `c·z`；`xyz polar` 把 `radius` 乘在 `\|x\|`、`\|y\|` 两条半轴围出的椭圆上（`=2` 在 `x=1.5cm`、`y=1cm` 下 30° 落在 `(2.598cm, 1cm)`）。第 137–139 页那六例的 PDF 矢量逐个对上 |
| `barycentric cs:` | `pgfmanual-en-tikz-coordinates.tex:313-350`、第 140 页 PDF 的矢量字框 | 定义是 `(α₁v₁+…)/(α₁+…)`，取的是节点的 `center` 锚；那一例的三个角在 `(90:3cm)`、`(210:3cm)`、`(-30:3cm)`，是定数，十个标签的坐标按权重相加除以权重和即可求出。三角形顶点与十个标签逐个量过：横坐标逐位对上 PDF，纵坐标差 0.64–1.46pt，差在印出来的字框中心与写标签时用的基线 |
| `tangent cs:` | `frontendlayer/tikz/libraries/tikzlibrarycalc.code.tex:418-469`、第 143 页 PDF 的矢量 | 切点取在节点 `east` 锚点所定的那个圆上（`:441-449`），锚点含默认的 `outer sep` 半个线宽，所以那支 20pt 的圆按 20.2pt 解；角度是 `acos(半径/距离)`、`solution=2` 取负（`:447-452`），再转到指向外部点的那根方向上（`:459-463`）。那一例的圆心 `(1,1)`、点 `(3,2)`、半径 20pt 都是定数，两个切点量得 `(54.045, 102.174)` 与 `(90.164, 29.931)`（1cm = 60），算术表达式得到的两个数与之相差 0.013px 以内 |
| `circle-through` | `ref/cetz-0.5.3/src/draw/shapes.typ:150` | 收三个点，样式与 `circle` 同；TikZ 的 `through` 库只收一个点 |

## 路径与曲线

| 项 | 位置 | 事实 |
| --- | --- | --- |
| `grid` 相位 | `basiclayer/pgfcorepathconstruct.code.tex:1149-1156` | 首线 `ceil(近角/step)·step`，相位在**原点**；这里照做，`phase=corner` 是另一挂法 |
| `grid` 末线 | `basiclayer/pgfcorepathconstruct.code.tex:1172-1184` | 越过 `yb` 后退 0.01pt 硬补；超过就丢（手册承认 "last lines may be omitted"） |
| `grid` 与变换 | `pgfmanual-en-tikz-paths.tex:610` | "All coordinate transformations apply to the grid" |
| `rounded corners` | `pgfmanual-en-tikz-paths.tex:385`、`:390-393`、`:399-404`、`:406-415`、`:419-421`；`tikz.code.tex:282` | 参数是 **inset**，不是半径；裸 `rounded corners` 默认 4pt；inset 不随 `scale` 缩；中途开关写成列表，`0` 即 `sharp corners`；四例都画得出，第一例 `:391` 的 `line-to` 转 `curve-to` 接续角用 κ 三次写进一条 `curve` 链（第 157 页谷底那段弧，`tests/path_marks/corner.rs` 钉着） |
| 一条路径接两段 `curve-to` | `pgfmanual-en-tikz-paths.tex:326–335`；手册第 156 页 | `.. controls (c) .. p .. controls (d) and (e) .. q` 是一条路径、一次描边，接缝按 `line join` 补角；省略 `and` 时第二个控制点取第一个。PDF 量出那两段的控制点是 `(1,1)`、`(1,1)` 与 `(5,0)`、`(5,1)`，墨迹框 `(0,0)`–`(5,1)`；`curve` 接成一条后逐点对上（1cm = 60），见[连续曲线测试](../../crates/helixlang-engine/tests/path_construction/curve_chain.rs) |
| `rounded corners` 的直角弧 | `pgfcorepathprocessing.code.tex:396-416`；手册第 158 页 `:399-404` | 10pt inset 在直角上切出的四分之一圆，圆心恰是手册那枚 `(10pt,15pt)` 灰细圆的圆心；`tests/path_marks/corner.rs` 钉着切点与两个控制点 |
| `arc` 从当前点起笔 | `basiclayer/pgfcorepathconstruct.code.tex:274–276`、`:344–402`，`pgfmanual-en-tikz-coordinates.tex:990–995`，第 147 页的矢量路径 | `\pgfpatharc` 用当前点、起角和半径确定圆心。三段圆弧各转 30°，接出的直线前两段用 `[turn]0:1cm`，末段用 `[turn]30:1cm`。按 1 cm 折合 60 个逻辑像素，圆心为 `(-60,0)`、`(-90,51.96)`、`(-141.96,81.96)`，弧末为 `(-8.04,30)`、`(-60,103.92)`、`(-141.96,141.96)`，直线末为 `(-38.04,81.96)`、`(-111.96,133.92)`、`(-193.92,111.96)`。见[圆弧测试](../../crates/helixlang-engine/tests/path_construction/arc_from.rs) |
| 路径中途的选项 | `pgfmanual-en-tikz-paths.tex:37-74`；第 153 页 PDF 的矢量；`basiclayer/pgfcorepathconstruct.code.tex:181`、`basiclayer/pgfcorepathprocessing.code.tex:396-405` | 四例是四种写法、三张图：前两例同图（`:37-41` 的开关与 `:49-53` 的花括号），开关落在**被走到**的角上（记号先入路径、顶点取下一个坐标），两个切点各距顶点 4pt = 8.44px、控制点 0.5523·4pt；第三例（`:61-65`）两个 `color=` 只有后一个算数，整条蓝；第四例（`:70-74`）是手册自己拆的三句，黑红蓝各一段。`crates/helixlang-engine/tests/path_construction/path_options.rs` 钉着 |
| `\pgfsetcornersarced` | `basiclayer/pgfcorepathconstruct.code.tex:64` | 记的是 `{x}{y}` 两个内缩量 |
| 圆角的控制点 | `basiclayer/pgfcorepathprocessing.code.tex:396-416` | `C1 = P0 + 0.5522847·(顶点−P0)`；直角即 κ 圆弧，非直角 "not as nice"（`pgfmanual-en-tikz-paths.tex:417`） |
| 闭合路径的首角 | `basiclayer/pgfcorepathprocessing.code.tex:435-447` | `\pgfprocess@specialroundclose` 也圆第一个顶点，起点被挪到切点 |
| `save path` / `use path` | `pgfmanual-en-tikz-paths.tex:1405-1425` | 内置，把软路径存进宏 |
| `cycle` | `pgfmanual-en-tikz-paths.tex:242` | "the straight line from the current point to go to the last point specified by a move-to operation" |
| `bend left` | `frontendlayer/tikz/libraries/tikzlibrarytopaths.code.tex:204-221`、`:252-345` | 两端各落在"弦转过弯角"的射线上；控制点 `0.3915 × 距离 × 该端松紧`，两臂都不短于 `min distance`；`bend left=a` 就是 `out=a, in=180−a, relative`（`pgfmanual-en-library-edges.tex:114`） |
| `loop` 的两端 | `frontendlayer/tikz/libraries/tikzlibrarytopaths.code.tex:142-146`、`:225-230`、`:364-373` | 自环把同一个节点写成 `q.105` 与 `q.75` 两个锚点；不写 `relative` 的 `to` 按绝对角挪控制点；`looseness=8` 与 `min distance=5mm` 在样式里，`every loop` 另加 `->, shorten >=1pt`。手册那台自动机在 `pgfmanual-en-tikz-shapes.tex:1982-2000` |
| `.. controls ..` 的端点 | `frontendlayer/tikz/tikz.code.tex:3230-3240` | 朝相邻控制点裁 |
| `parabola` | `pgfmanual-en-tikz-paths.tex:691-785`、`basiclayer/pgfcorepathconstruct.code.tex:1261-1310` | 顶点默认在旧的当前点（`bend pos` 是 0），`parabola height` 是 `bend pos=.5` 加一个向上的偏移；两半各一条三次，系数 `.1125` / `.225` 是试出来的，这里换成精确的二次弧 |
| `plot coordinates` | `pgfmanual-en-tikz-plots.tex:113` | 一列坐标进一条路径，不需要 `foreach` |
| 闭合的平滑曲线 | `libraries/pgflibraryplothandlers.code.tex:114-240`、`frontendlayer/tikz/tikz.code.tex:1234` | `smooth cycle` 就是 `\pgfplothandlerclosedcurve`：控制点隔缝取邻点（首点的"前一个"是末点、末点的"后一个"是首点），末段从末点走回首点之后才收口；`plot[smooth]` 的松紧是 `0.5 × 0.2775 = 0.13875`（`:98-105`），这里按 CeTZ 的六分之一 |
| `plot file` | `pgfmanual-en-tikz-plots.tex:140-149`、`:265-308` | `plot file` 可读取 gnuplot 写出的 `.table`。用 `plot function` 调用 gnuplot 生成表时需要启用外部命令，已有匹配的表可以直接读取。 |
| 一条路径里的 move-to | `pgfmanual-en-tikz-paths.tex:174-186`、`:195-200` | 一句 `\path` 中间再给一个坐标就是一次 move-to："If a path is already under construction … a move-to operation will start a new part of the path that is not connected to any of the previous segments"；写下的仍是同一条路径，填一次、描一次 |
| 弧切成几步 | `basiclayer/pgfcorepathconstruct.code.tex:302-330` | 一步 90°；剩下的跨度落在 90° 到 115° 之间时改切 60°，免得最后一段太短（箭头裁边要它）。这里在 `paths` 里按等分切（`ceil(\|sweep\|/90)` 份），因为 `paths` 不收 `arrow=` |
| 一片弧一条 `curveto` | `basiclayer/pgfcorepathconstruct.code.tex:856-880` | `\pgfpatharcofellipse@` 用两端点处的切向造一条三次，把手 `4/3·tan(θ/4)·r`，四分之一即 κ |
| 第 188 页那两三段子路径的图 | `pgfmanual-en-tikz-actions.tex:186`、`:1306-1315`、`:1329-1339` | 一条 `\path`/`\draw` 里先给形状再给 `circle`：`(0,0) -- (1,1) circle[…]`、`[fill=red] (0,0) rectangle (1,2) (1,2) circle […]`、`[pattern=fivepointed stars] … (0,0) rectangle (1,2) (1,2) circle […]`；一次填充算整条路径，影子与渐变各是它的另一遍 |
| `current subpath start` | `pgfmanual-en-tikz-paths.tex:200-211`、`:268` | 手册自己写着那张方框 "is not closed (as `--cycle` would do) … the line just starts and ends at the origin"，2mm 的线宽下起点因此缺一个角；`:268` 说 `rounded corners` 把 `--cycle` 换写成 `(current subpath start)--cycle`，那个点就是这一段的 move-to |

## 形状与锚点

| 项 | 位置 | 事实 |
| --- | --- | --- |
| 不具名锚点 | `basiclayer/pgfcorepoints.code.tex:972` | `\pgfpointborderrectangle`：从中心朝给定方向射，取与边框的交点 |
| `minimum size` | `modules/pgfmoduleshapes.code.tex:896`、`:941-1000` | 它就是“宽、高各一个下限”的 style（`minimum width` / `minimum height`），**不是尺寸**；圆形的半径因此是它的一半，字撑大了才轮到字说话 |
| `at` + `anchor` | `pgfmanual-en-tikz-shapes.tex:1427-1481` | "新节点 south 与旧节点 north 正好差 1cm"；`node distance` 默认 `1cm and 1cm` |
| `spacing` | `pgfmanual-en-tikz-shapes.tex:1529`、`tikzlibrarypositioning.code.tex:59-91` | `node distance` 是 `… of` 那一族用的默认距离，初始 `1cm and 1cm`，量的是**中心距**；这里默认量边，量中心写 `beside(anchor("名字","center"),"above")`（TikZ 的 `on grid`，`:98-110`）。一个数与一对数在角上不同，两边都跟；一对数的次序相反（TikZ 的 `and` 之后那个给 x，`:76`），这里按先横后纵，与 `spacing` 一致 |
| `fit` 取四个方位锚点 | `pgfmanual-en-library-fit.tex:21-60` | 取 `east`/`west`/`north`/`south`；`inner sep` 可负（`:104`） |
| `circle` 形状的半径 | `pgfmoduleshapes.code.tex:1187-1250` | 半径向量的长度，即半对角线 |
| `\pgfpointshapeborder` | `modules/pgfmoduleshapes.code.tex:597`、`frontendlayer/tikz/tikz.code.tex:2702`、`:2829`、`:3230-3240` | 直线段从相邻点确定两端裁到形状边界的方向，三次曲线取各端相邻的控制点。 |
| 飞镖的两个角 | `libraries/shapes/pgflibraryshapes.geometric.code.tex:3000-3001` | `dart tip angle` 初始 45、`dart tail angle` 初始 135；两尾之间的分离由 `cosec(半尾角 − 半尖角)·sin·cos` 与尖的长度算出来（`:3108-3126`），凹口因此是一个长度 |
| 飞镖的四个点与路径 | `libraries/shapes/pgflibraryshapes.geometric.code.tex:3159-3180`、`:3443-3451` | 尖在东、两尾在西边两个角、凹口在两尾之间；路径按 尖 → 左尾 → 凹口 → 右尾 收口 |
| 飞镖的方位词 | `libraries/shapes/pgflibraryshapes.geometric.code.tex:3393-3442` | 九个方位词与 `base` / `mid` 的两端都走 `\pgf@anchor@dart@border`，也就是射线与边求交；另外还有 `tip` / `left tail` / `right tail` / `tail center` 与两条边中点（`:3425-3442`），这里还没收 |
| `shape border rotate` 的取整 | `libraries/shapes/pgflibraryshapes.geometric.code.tex:3060`、`:3077-3082`；`pgfmanual-en-tikz-shapes.tex:690-700` | 用 `incircle` 时按真实角度转，否则取整到 90° 的倍数，因为边框尺寸是从字的自然宽高算的；手册 230 页那四个飞镖与 231 页那两个梯形都靠 `incircle` 才转得动 |
| `ellipse` | `frontendlayer/tikz/tikz.code.tex:3601` | `\pgfpathellipse` 用样条网格逼近，不是 SVG 的 `<ellipse>` |
| `on grid` | `tikzlibrarypositioning.code.tex:31`、`:98-110`、`pgfmanual-en-tikz-shapes.tex:1498` | 只管 `of` 那一形：被摆的与参照的两个锚都换成 `center`；角上一个数乘 `0.707107`（`:13-24` 的最后一个参数），一对数才按轴 |
| `base` / `mid` 锚点 | `pgfmoduleshapes.code.tex:1025-1064`、`pgfmanual-en-tikz-shapes.tex:1222` | `base` 是中心把 `y` 设成 0（字的基线），`base west` / `base east` 是西南 / 东北同法；`mid` 把 `y` 设成 `.5ex`，所以要用 x 高——手册说它是"小写 x 的一半"，不是半行高。x 高取 `OS/2` 的 `sxHeight`（`ttf-parser` 的 `x_height`，要 version ≥ 2），没有就取半个 ascent |
| `outer sep` | `pgfmanual-en-tikz-shapes.tex:514-586` | 背景路径外的一圈看不见的空白，锚点因此外移；默认半个线宽，`auto` 按描不描边与线宽算 |
| 锚点与背景路径 | `modules/pgfmoduleshapes.code.tex:953-975`、`:1098-1101` | 锚点里有 `outer sep`（`northeast` / `southwest` 各加一份 `outer xsep` / `ysep`），背景路径把它减回去（四角各内缩一份），所以描了边的框锚点正好在描边外沿 |
| `minimum width` / `minimum height` | `pgfmanual-en-tikz-shapes.tex:588-628`、`modules/pgfmoduleshapes.code.tex:1243-1252` | 两把尺各管一边，矩形按轴取大；圆只有一条半径，两半各夹一次、大的那个算数 |
| `circle split` 的两段 | `libraries/shapes/pgflibraryshapes.multipart.code.tex:28`、`pgfmanual-en-tikz-shapes.tex:737-746` | 段名是 `text` 与 `lower`；下半段用 `\nodepart{lower}` 写在 node 的字里，选项只对这一段落 |
| `circle split` 的半径 | `libraries/shapes/pgflibraryshapes.multipart.code.tex:51-135` | 两个数当向量取长度：`max(半宽) + inner xsep` 与 `max(段高) + 2·inner ysep`（再加半个线宽）；段高是两段里更高的那段，不是两段之和 |
| `circle split` 的弦 | `libraries/shapes/pgflibraryshapes.multipart.code.tex:157-179` | 画在 `\beforebackgroundpath` 里：圆心两侧各一个"半径 − outer sep − 半线宽"的点，`\pgfusepath{stroke}` 一次；`double` 的芯不套在它上面（手册 231 页那幅边上两道、弦一道） |
| 菱形的尺寸与锚点 | `libraries/shapes/pgflibraryshapes.geometric.code.tex:236-276`、`:284-302`、`:328-341` | 两条半对角线是 `w/2 + aspect·h/2` 与 `w/2/aspect + h/2`；`north` / `east` / `south` / `west` 是四个顶点，四个斜词是 `(.5x, .5y)`；背景路径过 `(±(x−1.414·outer xsep), 0)` 与 `(0, ±(y−1.414·outer ysep))`——锚点带 `outer sep`、墨不带，差的是斜接量 |
| 等腰三角形的尺寸与锚点 | `libraries/shapes/pgflibraryshapes.geometric.code.tex:1994`、`:2230-2290` | 顶角是键 `isosceles triangle apex angle`，初始 60°；九个方位词全部走 `\pgf@anchor@isosceles triangle@border`（射线与三角形求交），不是写死的点；背景路径是 `\apex → \lowerleft → \lowerright → close` |
| 梯形的两个角与尺寸 | `libraries/shapes/pgflibraryshapes.geometric.code.tex:930-936`、`:1008-1012`、`:1076`、`:1120-1146` | `trapezium left angle` / `right angle` 各一个键，初始 60°；`leftextension = 2·half height·cot(angle)`（右边同法），存进 `\leftextension` / `\rightextension`；下半两角各加一份，上半两角只在 `leftextension < 0` 时往里收——所以盒子包住的是**上边**，底边挂在外头 |
| 梯形的八个边角锚点 | `libraries/shapes/pgflibraryshapes.geometric.code.tex:1390-1420` | `bottom left corner` / `top left corner` / `top right corner` / `bottom right corner` 是四个顶点，`left side` / `right side` / `top side` / `bottom side` 是四条边的中点（各取两顶点的一半）；点用带斜接量的 `borderpoint`，`shape border rotate` 之后跟着转 |
| 梯形、三角形、飞镖的基线两端 | `libraries/shapes/pgflibraryshapes.geometric.code.tex:1337`、`:1342`、`:1348`、`:1353`、`:2209-2229`、`:3372-3388` | `base east` / `base west` / `mid east` / `mid west` 都是"从基点或中点朝东西打一条射线，取边框上的交点"（`\pgf@anchor@…@border` 带一个参考点）；盒子与圆那边是 `\northeast\pgf@y=0pt` / `\centerpoint\advance\pgf@x by\radius\pgf@y=0pt`（`modules/pgfmoduleshapes.code.tex:1064`、`:1273`），写的是盒子东沿与圆东点，不求交 |

## 图块与矩阵

| 项 | 位置 | 事实 |
| --- | --- | --- |
| TikZ 的图块前缀 | 手册第 265–266 页，`pgfmanual-en-tikz-pics.tex:413–424`、`:466–471` | 给 `pic` 命名后，图块内部的节点名带上该前缀。`name prefix ..` 可以在图块内恢复外层的前缀。 |
| CeTZ 的组锚点 | 手册第 28–29 页，`src/draw/grouping.typ:315–345`、`:392–404` | `group` 按子图形名收集锚点，查找时将余下的名字交给子图形。`anchor` 可以在组内给一个位置命名。 |
| 形状与内容的缩放 | TikZ 手册第 244 页，`pgfmanual-en-tikz-shapes.tex:1786–1793`。CeTZ 手册第 15 页，`src/styles.typ:153`、`src/draw/shapes.typ:1268–1275` | `transform shape` 将外部变换应用于节点。CeTZ 的 `auto-scale` 默认关闭，开启时按变换矩阵前两列的长度缩放内容。 |
| TikZ 的矩阵原点 | 手册第 320–321 页，`pgfmanual-en-tikz-matrices.tex:120–157`、`modules/pgfmodulematrix.code.tex:441–467` | 单元原点可以落在画框之外。同行共用纵坐标的最大值和最小值，同列共用横坐标的最大值和最小值。 |

## 文字与标注

| 项 | 位置 | 事实 |
| --- | --- | --- |
| `pos=` | `pgfmanual-en-tikz-shapes.tex:1866` | 挂在**上一段**上；0 是上一个坐标，1 是当前坐标 |
| 文字与变换 | `pgfmanual-en-tikz-shapes.tex:1776-1806` | 变换默认不作用于节点；"Scaling text is evil, rotating slightly less so"；要缩写 `transform shape`；写在节点自己的选项里则总适用——`rotate=` 因此把字也转过去，只转边的是 `shape border rotate`（`:690-700`）。第 244 页底下那三行量过：第二行的框正着（外层的 `rotate=30` 只转坐标），第三行的 B 是 90+60 |
| 引号写法 | `pgfmanual-en-tikz-shapes.tex:2394`、`:2407`、`:2499`、`:2546`、`:2566`、`:2783`、`:2791` | node 的选项里 `"文字"` 一律展开成 `label={[选项]文字}`（`:2407`），标注那边先跑 `every label quotes`（`:2499`）；`quotes mean pin` 把同一个展开换成 `pin`（`:2546`），`node quotes mean` 换成使用者给的替换（`:2566`）。`edge` 的选项里展开成 `edge node=node[every edge quotes,…]{文字}`（`:2783`），后者默认 `auto`（`:2791`），所以那几段字落在行进方向的左侧 |
| `text width` | `pgfmanual-en-tikz-shapes.tex:923` | 定宽 TeX 盒子，断行交给段落算法；`align` 单独也有效 |
| 第 233 页那张 `tabular` | `pgfmanual-en-tikz-shapes.tex:881-888`；第 233 页的矢量坐标 | `node[draw]{tabular{cc}}` 画的是框装四个词、两列各居中：两列中心相距约 58pt、两行基线相距约 12pt，框比字四周各大一份 `.3333em` 的 `inner sep`。一个 `rect` 加四条 `text … anchor=center` 就是这张图 |
| 第 227 页的 "ABCD" | `pgfmanual-en-tikz-shapes.tex:359-365`；第 227 页第一个面板 | 全局 `execute at begin node={A}` / `execute at end node={D}` 加节点自己的 `execute at begin node={B}`、文字 `C`，印出来是一行 "ABCD"；三个键只往字前后接代码，一条 `text "ABCD"` 就是这张图 |
| 第 236 页的 `node halign header` | `pgfmanual-en-tikz-shapes.tex:1098-1101` | `codeexample` 标着 `code only`，正文是一句宏定义和带省略号的 `\tikz [node halign header=\myheader] ...`，没有画出图；判法同 16 章 `arrows={[bend]}` 那段没图的代码 |
| `align=justify` | `pgfmanual-en-tikz-shapes.tex:1057-1067` | 没有 `text width` 时与 `left` 相同；有宽度时行被撑满，手册自己说这个例子"排得很糟"（`:1068-1071`）。撑的是词间胶：段末是 `\parfillskip`、`\\` 是 `\hfil`，两处都不拉 |
| `remember picture` 与 `current page` | `pgfmanual-en-tikz-shapes.tex:2846-2993`；`pgfmanual.pdf` 第 259–261 页 | 前两例标着 `code only`；连箭头那张自己说"尺寸为零，箭头画在范围之外"，两个端点就是正文里的 `n1` / `n2`；第四例的一端也在正文里；`current page` 三例钉在页角与页心。八张都依赖页与正文的排版，判过不做 |
| 排版与量盒的次序 | `tikz.code.tex:1132`、`:3888`；`ref/cetz-0.5.3/src/canvas.typ:198`、`src/draw/shapes.typ:1082` | TikZ 的 `text width` 只记下宽度，断行交给 `minipage`，盒子由 TeX 排出来；CeTZ 用 `std.measure` 量 Typst 排完的内容。两边都是先排版、再量盒，这里先量字、再撑盒 |
| 回头路上的字 | `basiclayer/pgfcoretransformations.code.tex:481-487`、`frontendlayer/tikz/tikz.code.tex:1097`、`pgfmanual-en-tikz-shapes.tex:2008-2040` | `\pgftransformlineattime` 在 `sloped` 之后判 `\ifdim\pgf@xc<0pt`：为负就把切向两个分量都取反，`allow upside down` 关掉这一下；手册说默认 "text is never upside down"，两条线的例子（`:2016-2021`）靠它 |
| 公式扁平化 | `crates/helixlang-engine/src/text/math.rs` 的 `fragment()` / `four()` | 优先读 ratex 输出中恰好四数的 `viewBox`；无效时从布局量出的宽、高、深回退，不读会舍入的 SVG `width` / `height` 属性 |
| 公式片段 | `tests/golden/*.svg` | 标签只有 `path`、`rect`，无 `id` / `<defs>` / `<style>` |
| 字盒的高与深 | `pgfmanual-en-tikz-shapes.tex:1143-1165` | `text height` / `text depth` 换掉的是**字盒**（TeX 排出来的那个盒子）的高与深，形状再按新盒子加 `inner sep`；手册自己说"除特殊情况外推荐 `minimum size`"，两者的差别就是字坐在哪——`text height` 让字坐在盒子的下沿，`minimum height` 让字在框里居中 |
| `label` 的选项表 | `pgfmanual-en-tikz-shapes.tex:2170`、`:2309` | 值是 `[选项]角:字`，花括号只在括号里有逗号时才要；标注是又一个 node，选项是 node 的选项，`below` 在它身上就是 `anchor=north`（`:2238`），`every label` 的默认是 `draw=none,fill=none`（`:2297`） |
| `pin edge` 的两半 | `pgfmanual-en-tikz-shapes.tex:2344-2373` | `pin edge=<选项>` 设那条边的选项（`{<-,shorten <=1pt}` 是其中一例），`every pin edge` 的初值是 `help lines`；`pin distance` 在 `pin` 的选项里也能写，换掉语句上那个 |
| 第 252 页的蛇形引脚 | `pgfmanual-en-tikz-shapes.tex:2347-2354`、`libraries/decorations/pgflibrarydecorations.pathmorphing.code.tex:156-207`、`modules/pgfmoduledecorations.code.tex:41-42` | 那一例在作用域里写 `every pin edge/.style={<-,decorate,decoration={snake,pre length=4pt}}`，三条引脚印出来都是正弦波（第 252 页面板量过，不是直的）；`snake` 用三次曲线渐入四分之一段、cosine+sine 交替半波、渐出四分之一段，周期与振幅取一切装饰的初值 10pt / 2.5pt；`pre length` 让开头 4pt 不装饰 |
| 第 251–253 页那几张标注图 | 第 251、252、253 页 | `[red]center:R` 的 `main node` 转了 90°（`transform shape`），红 R 仍是**正的**：第 251 页 PDF 里 `main node` 那一行的方向是 `(0, −1)`，R 那一行是 `(1, 0)`；标注是另起的 node，主 node 的转角到不了它；`pin edge=<-` 的尖在**边框那一头**、尖朝形状，`shorten <=1pt` 让尖离开画出来的那道边；`pin edge={blue,thick}` 只改那条边，字仍是黑的 |
| 标注也是一个 node | `frontendlayer/tikz/tikz.code.tex:770-820`、`:890-905` | `label` 在 `append after command` 里另起一个 `node [anchor=@auto, every label, …]`，只挪到边框点，没有 `\pgftransformrotate`；`absolute` 那一支先 `\pgftransformreset`、再沿纸面角找边框点（`:778-785`） |
| 标注挂上去的那一边 | `frontendlayer/tikz/tikz.code.tex:803-816`、`:4486-4522` | 非 `absolute` 时取边框点与中心的差、在纸面上归一化，再按象限挑锚（`\tikz@auto@anchor`，死区 `0.05pt`）；`\tikz@compute@direction` 那张 4/87/94… 的表只用在 `absolute` 与"点落在中心"上 |
| 边框的 `inner sep` | `modules/pgfmoduleshapes.code.tex:888-889` | `inner xsep` / `inner ysep` 的初值都是 `.3333em` |
| 第 250 页那一对 | 第 250 页的矢量坐标 | 两张的标注都**正着**：主 node 的方向是 `(0.174, 0.985)`，`label` 那一行是 `(1, 0)`；没有 `absolute` 那张的框是 `[153.55 464.36 180.95 478.02]`（边框点在框的西北角），有 `absolute` 那张是 `[153.55 533.53 180.95 547.19]`（边框点在框的西边中点、竖直居中） |
| `node also` / `late options` | `pgfmanual-en-tikz-shapes.tex:2996-3053`、`frontendlayer/tikz/tikz.code.tex:4208`、`:4274-4277`、`:4430-4451` | 两例的图一模一样：一个 `draw,circle` 的 "Hello"，顶上一个 "world"。两种写法只是把 `label=above:world` 在后加给已建的 node——`node also` 走 `late options`，后者在 `\path` 上按 `name=a` 找同一个 node，各自经 `append after command` 再跑一次标注 node（`tikz.code.tex:4208`）。`late options` 在 TikZ 里不能改 node 的外观，只能加标注这类事后路径；这里标注是建形状时的键，无需事后一步 |

## 描边与装饰

| 项 | 位置 | 事实 |
| --- | --- | --- |
| `markings` 的 `at position` | `pgfmanual-en-library-decorations.tex:730` | 按 "a factor of the total path length"；负值从末端算；超过 1 不画 |
| `line width` | `pgfmanual-en-tikz-actions.tex:200` | 独立长度，初始 0.4pt，不参与坐标变换；七个名字（`tikz.code.tex:1577-1583`）各是一个固定的数，这里收成 `width=` 的七个取值 |
| `dash pattern` | `pgfmanual-en-tikz-actions.tex:326-410` | `on` / `off` 交替的图案，初始 `solid`；`dash phase` 挪起点（`:340`），对应 `dash` 数组的第二项；十几个现成图案（`tikz.code.tex:1584-1601`）收成 `dash=` 的取值，带点的那些拿线宽当点长，所以读在 `width=` 之后；`dash expand off` 在 TikZ 里借 decorations 重排（`:364`），这里自己按长度算，叫 `dashexpand` |
| `line join` | `pgfmanual-en-tikz-actions.tex:294-320` | 三个值，初始 `miter`；`miter limit` 初始 10，尖的倍数 `1 / sin(半角)` 超过它就改画 bevel，上限写在 `join=["miter",上限]` 里 |
| `double` | `pgfmanual-en-tikz-actions.tex:515-538`、`:563` | 同一条路径画两遍：先 `2 × 线宽 + 芯宽` 描边框色，再按芯宽描芯色；PGF 的 `double distance` 初始 0.6pt，这里用 `double` 数组的第二项指定，省略时取线宽；`between line centers` 数的是中心距，芯 = 中心距 − 线宽 |
| 蛇形装饰 | `pgflibrarydecorations.pathmorphing.code.tex:162-207` | 固定宽度的状态，剩下的弦画直线 |
| 锯齿装饰 | `pgflibrarydecorations.pathmorphing.code.tex:31-55` | 三个状态各半段：顶点在四分之一段处、`±amplitude` 交替，剩不足半段时回路径（`center finish`）再走到端点（`final`） |
| 装饰的初值 | `pgfmoduledecorations.code.tex:41-42` | 段长 10pt、振幅 2.5pt，每个装饰开始前都在这两个数上 |
| 装饰的两端 | `frontendlayer/tikz/libraries/tikzlibrarydecorations.code.tex:48-49`、`:60-65` | `pre length` / `post length` 初始 `0pt`；装饰是一串带 `width` 的状态（`pre` → `main` → `final`），两端各先走那一段直线，剩下的距离归 `main` |
| CeTZ 的 path 装饰 | `ref/cetz-0.5.3/src/lib/decorations/path.typ:30`、`:143` | 按段把路径换成装饰后的折线；`rest` 默认 `"LINE"`，剩下那段照画直线，闭合路径不加 |
| `dash expand off` | `frontendlayer/tikz/tikz.code.tex:154-186`、`pgfmanual-en-tikz-actions.tex:364-378` | 空档伸缩的四步：`phase' = max(on − phase, 0)`、`rest = 全长 − on + 2·phase'`、`n = max(⌊rest ÷ (on+off)⌋, 1)`、`off' = max(rest ÷ n − on, off)`，最后 `\pgfsetdash{{+on}{+off'}}{+phase'}`。第 176 页那四条线的 PDF 虚数组依次是 `[3.985 1.993]`、`[3.985 2.989]`、`[3.985 2.491]`、`[3.985 1.993]`，相位都是 3.985（1pt = 0.99628 大点）；按 26/24/22/20pt 的全长算，四步给出的数与它们逐位相同 |

## 填充与阴影

| 项 | 位置 | 事实 |
| --- | --- | --- |
| 两个颜色拼成一个 | `pgfmanual-en-tutorial-chains.tex:16-52`、`:188-192` | `red!50!black!50` 是“先掺黑、再掺白”，两刀，不是一次算：`#800000` 再与白对半成 `#C08080`；`black!20` 是`#CCCCCC` |
| 渐变与箭头 | `pgfmanual-en-tutorial-chains.tex:107-108`、`:191-192` | `top color` 和 `bottom color` 指定竖向渐变。`>={Stealth[round]}` 选择箭头形状，`tip/.style={->,shorten >=1pt}` 把箭头和缩短量存为一组样式。 |
| 默认 `shade` 的坡 | `frontendlayer/tikz/tikz.code.tex:628-637` | `axis` 声明的是 0/25/50/75/100bp 五个停点，上下各四分之一是平的，`top` 是 `gray`、`bottom` 是白。PDF 第 183 页渲出来是一条直线坡：1cm 那块方块的像素从 130 一路线性升到 251，两个四分之一处没有平台，所以两色的 `fill=a..b` 与 `\shade` 是同一张图 |
| 淡出的四支 | `libraries/pgflibraryfadings.code.tex:18-38` | `east` / `west` 是横向、`north` / `south` 是竖向的两色图，0bp 到 100bp；`south` 在 0bp（下沿）是 `pgftransparent!100`、75bp 起 `!0` |
| 淡出铺开时的框与次序 | `basiclayer/pgfcoretransparency.code.tex:176-206`、`:219-252` | 先挪到框心、再按 `w/50`、`h/50` 放大、`#2`（`fading angle` 的 rotate）在放大之内；描过的那一支把框各边多算一个线宽。注释写明"没有变换时路径的左下角落在 25bp、右上角落在 75bp" |
| 淡出是图状态 | `frontendlayer/tikz/tikz.code.tex:2247-2261`、`:553-581` | `path fading` 记的是名字与一个模式位，描边时走 `forcurrentpathstroked`；`fading` 的角度参数对应 `fading transform={rotate=…}` |
| 径向的四支 | `libraries/pgflibraryfadings.code.tex:39-57` | `circle with fuzzy edge 10 / 15 / 20 percent` 是中心 0bp 到 25bp 的径向坡，停点在 22.5 / 21.25 / 20bp 与 25bp；`fuzzy ring 15 percent` 在 21.25bp 与 25bp 之间夹一个 23.125bp 的实点。四条都写到 50bp（外圈），所以 25bp 那个圆正是框的边缘 |
| 三种坡的名字与停点 | `frontendlayer/tikz/tikz.code.tex:628-650` | `shading=` 只选名字；`axis` 是竖着的五个停点（0/25bp 是 `bottom`、50bp 是 `middle`、75/100bp 是 `top`），起手 `top = gray`、`middle = gray!50!white`、`bottom = white`；`radial` 是 0bp `inner`、25bp 与 50bp `outer`，起手 `gray` 与白；`ball` 的灯在 `(-10bp, 10bp)`，五站是 `ball!15!white` / `!75!white` / `!70!black` / `!50!black` / `black`，球色起手 `blue` |
| 这三种坡铺到框上 | `basiclayer/pgfcoreshade.code.tex:886-906` | `\pgfshadepath` 把路径的框铺在着色图的 25bp…75bp 之间（"the lower left corner of the path will lie on (25bp, 25bp)"），所以径向的 25bp 圆正是框的边中点；球的外圈 50bp 是它的两倍，`r="1"`，灯因此落在半宽的五分之二处 |
| 径向坡怎么铺 | `basiclayer/pgfcoreshade.code.tex:470-518` | 径向渐变的外圈半径是最后一个停点的半径，整张图是它的两倍宽（`:484-487` 那句"外圈直径 2cm 就得到 4cm 见方的一张图"），于是 `circle with fuzzy edge` 的外圈 50bp 给出 100bp 见方的一张图，与直坡同一张，`pgfsetfadingforcurrentpath` 那套 25bp…75bp 的铺法一字不改 |
| 第 183 页那三张 | `pgfmanual.pdf` 第 183 页的面板像素 | 三个 1cm 的方与圆：`axis` 那块的中线从 `#808080` 线性升到白（128→248，两个四分之一处没有平台）；`radial` 那块中心 128、到边中点 248，正是"0bp 在框心、25bp 在框边"；`ball` 最亮的一处在框心往左上各 48px（25bp 量得 121px，即 10bp） |
| 两块自带颜色的瓦片 | `libraries/pgflibrarypatterns.code.tex:201-217`、`:246-262` | `horizontal lines light blue` 是 100pt×4pt 的步长、两块 `blue!10` / `blue!15` 的矩形（下带 0–2.5pt、上带 2–4.5pt）；`crosshatch dots light steel blue` 是 8pt 见方、`light steel blue` 铺满一块底，两对半径 1pt 的点在 `(2, 1.75)` 与 `(6, 5.75)`，深的那对高半点。`pgf@lightsteelblue` 是 `rgb 0.6875, 0.765625, 0.8671875` |
| 第 189 页那张的矩阵 | `pgfmanual.pdf` 第 189 页内容流 | 白面那层是 `0.85376 0 0 1.42293 -21.43 -35.71 cm`（框 42.52×70.87，各除以 50 得这两个数，平移是框心的负值）；蓝面那层是 `0.6037 1.00615 -0.6037 1.00615 21.26 -65.18 cm`，即 `diag(w/50,h/50)·R(45)` |
| `even odd rule` | `pgfmanual-en-tikz-actions.tex:762`、`:804` | `nonzero rule` 与 `even odd rule` 是两个开关，前者是默认；奇偶按穿过次数，非零按方向 |
| 圆形阴影的默认值 | `frontendlayer/tikz/libraries/tikzlibraryshadows.code.tex:24–32`、`:62–72` | `circular drop shadow` 在 `general shadow` 的 `preaction` 中绘制。以 `current path bounding box.center` 为中心放大 1.1 倍，再平移 `(.3ex,-.3ex)`。填色为 `black!50`，边缘用 `circle with fuzzy edge 15 percent` 淡出 |
| 淡出的两个停点 | `libraries/pgflibraryfadings.code.tex:44-47` | `circle with fuzzy edge 15 percent` 是 `0pt` 与 `21.25bp` 处的 `pgftransparent!0`、`25bp` 起 `pgftransparent!100`：半径的 85% 以内实色，到 100% 透明 |
| 锯齿圆的阴影实测 | `pgfmanual-en-tikz-actions.tex:1443–1449`，手册第 189 页 | 本例指定 `shadow scale=1.05`。本体 93.2 × 93.7 pt，阴影 97.7 × 98.4 pt，实测宽度比为 1.048。框心从 `(134.2,648.75)` 移至 `(135.55,650.1)`，向右、向下各 1.35 pt（10 pt 字号下 0.3 ex 约为 1.29 pt）。填色为 `#808080`，沿半径测得的淡出范围约为 0.86 至 0.96。HXS 的设定见[阴影](../spec/painting.md#阴影) |
| 三块只给形状的瓦片 | `libraries/pgflibrarypatterns.code.tex:72-76`、`:90-100`、`:121-138` | `dots` 是 `(-1pt,-1pt)`–`(1pt,1pt)`、步长 3pt、半点的实心圆；`fivepointed stars` 是 `0`–`3mm`、步长 3mm，星心 `(1mm,1mm)`、半径 1mm，五个顶点按 18°/162°/306°/90°/234°；`bricks` 是 `(-1pt,-1pt)`–`5mm`、步长 4mm、线宽 0.8pt，横缝在 1mm 与 3mm，竖缝 `x=1mm`（0–1mm、3–4mm）与 `x=3mm`（1–3mm） |
| 图案库有多少种 | `libraries/pgflibrarypatterns.code.tex:15-140`、`:151-240` | 十二种 `\pgfdeclarepatternformonly`（只给形状）加八种 `\pgfdeclarepatterninherentlycolored`（自带底色），共二十种 |
| 图案的 CI 与锚 | `basiclayer/pgfcorepatterns.code.tex:207-280`、`frontendlayer/tikz/libraries/tikzlibrarypatterns.code.tex:7-19` | 颜色是每次用的时候传进去的（`\pgfsetfillpattern{#1}{#2}`），所以 `pattern color` 与 `pattern` 谁先写都一样；`\tikz@pattern@color` 初始 `black`，`\tikz@pattern` 初始 `dots` |
| xcolor 的 `red!20` | `pgfmanual-en-tikz-actions.tex:100-118` | `颜色!百分比` 是"这个色与白按比例混"，`颜色!百分比!另一个色` 是两刀；`\fill[color=red!20]` 与 `\fill[red!20]` 是同一个圆，后者只是 TikZ 给不认识的键一个"当颜色名再试一次"的机会（`:118`）。`red!20` 在 RGB 里是 `(1, 0.8, 0.8)`，即 `#ffcccc` |
| `preaction` 与 `postaction` 的次序 | `pgfmanual-en-tikz-actions.tex:1270-1400`、第 187–189 页 | 先按写下的次序画每一遍 `preaction`，再主画，再 `postaction`；一遍就是这条路径换一套样式用一次，同一个矩形描两遍写两条 `rect` 就是那张画 |
| 阴影那一页的灰 | `pgfmanual-en-tikz-actions.tex:1306-1316`、第 188 页 | 矩形加圆这一条路径填一次黑、50% 不透明，整片灰只有一种：PDF 里量得 `#7a7a66` = 50% 黑压在 `#f4f4cc` 上，两支子路径相交的那一弯没有更深的一层 |

## 画框与裁切

| 项 | 位置 | 事实 |
| --- | --- | --- |
| PGF 的画框估计 | 手册第 129 页，`pgfmanual-en-tikz-scopes.tex:101–110` | 按路径给出的坐标扩展画框。斜线的实际描边可能伸出估计范围，曲线的控制点又可能把画框撑得过大。 |
| CeTZ 的三次段范围 | `src/process.typ:26–43`、`src/path-util.typ:120–145`、`src/bezier.typ:400–403`、`cetz-core/src/lib.rs:84–123` | `bounds` 收集端点，将三次段交给 `cubic-extrema`。Rust 逐个坐标分量求导数的根，回到曲线上取点，再与端点一起定框。 |
| CeTZ 的调试画框 | 手册第 6 页，`src/process.typ:70–81` | `debug` 开启且图元有范围时，沿已算出的四角追加红色闭合折线。HXS 的[检查画框](../spec/output.md#检查画框)在输出时叠加。 |
| `use as bounding box` | `basiclayer/pgfcorepathusage.code.tex:78`、`:116` | 开关是 `\pgf@relevantforpicturesizefalse`，在 `\pgfusepath` 的末尾才执行；尺寸那一遍在同一个函数的上面，还没关。所以这一条路径进框、之后的都不进，再写一条也改不动（要 `\pgfresetboundingbox`）；组里的只到组的末尾（`pgfmanual-en-tikz-actions.tex:1048-1050`） |
| `\useasboundingbox` | `frontendlayer/tikz/tikz.code.tex:1959` | 就是 `\path[use as bounding box]`：不描边，只有两个角进框，没有半个线宽 |
| `current bounding box` | `modules/pgfmoduleshapes.code.tex:1116-1123` | 一个 `rectangle` 节点：`southwest` / `northeast` 直接读 `\pgf@picminx` / `\pgf@picminy` 那一族，单位变换是恒等，所以框永远是纸面轴对齐的，也永远没有自己的尺寸。手册那一例在 `pgfmanual-en-tikz-actions.tex:1056-1074`：两个红圆、一道细框、第三个红圆、一道粗框，粗框把细框也围进去 |
| `current path bounding box` | `modules/pgfmoduleshapes.code.tex:1126-1133`；定义 `pgfmanual-en-base-nodes.tex:672-675`、`pgfmanual-en-tikz-actions.tex:1060-1061` | 同是 `rectangle` 节点，但读的是 `\pgf@pathminx` 那一族：当前**路径**累积的框，不是整幅图。13–17 章没有一张 `codeexample` 用它（`:1063-1076` 那张用的是 `current bounding box`）；两处出现是影子缩放中心（`frontendlayer/tikz/libraries/tikzlibraryshadows.code.tex:28`）与 `path picture bounding box`（`pgfmanual-en-tikz-actions.tex:866-872`），分别由 `shadow` 的框心与 `group clip=` 覆盖 |
| `trim left` / `trim right` | `pgfmanual-en-tikz-actions.tex:1088`、`:1141` | 收一个长度或坐标，只用它的横坐标；"discard everything which is left of" 是说不进图的尺寸，画出来的仍在，由外层裁；`default` 复位；竖直方向归 `baseline` |
| 图框什么时候记点 | `basiclayer/pgfcorepathconstruct.code.tex:127-144`、`basiclayer/pgfcorepathusage.code.tex:116-127`、`frontendlayer/tikz/tikz.code.tex:1087-1090` | `\pgfpathmoveto` 在构造路径时更新画框，`\pgfusepath` 补描边的半个线宽。`overlay` 用 `\pgf@relevantforpicturesizefalse` 关闭更新。HXS 的测量规则见[图元与自动画框](../spec/painting.md#自动画框)。 |
| `path picture` | `pgfmanual-en-tikz-actions.tex:843-850`、`:875`、`:887`、`:901` | 填（`fill` / `pattern` / `shade`）做完之后开一个局部作用域，把路径临时装成裁剪路径，跑那段代码，作用域收掉以后再描边。三例：圆里一段字、圆与三角形上各一个叉（叉画的是 `path picture bounding box` 的两条对角线）、往形状里放一张外部图片 |
| 描边的半个线宽进包围盒 | `basiclayer/pgfcorepathusage.code.tex:121-127` | 描过的路径才加：`\pgf@pathminx` / `y` 各让开 `0.5\pgflinewidth`，`max` 那一侧加一半；`\pgf@up@stroke` 空着的路径（只填、`stroke=none`）一个字也不加 |
| 裁切之后谁还算纸 | `basiclayer/pgfcorepathusage.code.tex:170-175`、第 186–187 页 | 裁切那一支在 `\pgfsys@clipnext` 之后立刻 `\pgf@relevantforpicturesizefalse`，所以窗**下面**的路径一件也不进图的尺寸；窗自己的几何在构造时就记过（`pgfcorepathconstruct.code.tex:128`），进了。第 187 页那一例的窗是不画的圆（2cm 见方）、纸也是 2cm 见方，看得见的只 1cm 宽；第 186 页那例的圆画了，纸是 2cm 加一个线宽（两个面板 62.67 / 63.07pt，边框各自 5.77pt） |
| 双线到包围盒那一步的线宽 | `frontendlayer/tikz/tikz.code.tex:204-213`、`:214-219` | `double distance` 把 `\pgflinewidth` 换成 `2·线宽 + 芯`（不写芯时 `+0.6pt`），换在 `\pgfusepath` 之前，所以包围盒收的是外圈那道笔的一半 |

## 箭头与链尾

| 项 | 位置 | 事实 |
| --- | --- | --- |
| `tips` | `pgfmanual-en-tikz-actions.tex:620-640`、`basiclayer/pgfcorepathusage.code.tex:136-141`、`:186` | 手册第 636 行只画箭头。`\pgf@up@draw@arrows@only` 在路径不描边也不填充时单独绘制箭头。HXS 的[箭头轮廓](../spec/arrows.md#箭头的轮廓与定位)也单独计入[画框](../DESIGN.md#画框与绘制次序)，见[只画箭头](../spec/arrows.md#只画箭头) |
| `tips` 的取值与零长的路径 | `pgfmanual-en-tikz-arrows.tex:145`、`:150-193` | 五个值 `true` / `proper` / `on draw` / `on proper draw` / `never`（`false` 同 `never`），初始 `on draw`；子路径的坐标全在一处时尖画在那一点上、朝上，只有 `proper` 抑制它们（`:188-193`）；`cycle` 或 `circle` 出现时哪儿都不画（`:172-175`） |
| `arrows.meta` 的默认尺寸 | `libraries/pgflibraryarrows.meta.code.tex:903-910`、`:1032-1038`、`:1593-1597` | `Stealth` 取 `length = +3pt 4.5 .8`、`width' = +0pt .75` 和 `inset' = +0pt .325`。`Kite` 取 `+3.6pt +5.4`，宽和内缩量分别为长度的 0.5 和 0.25 倍。`Triangle` 由 `Stealth` 设零内缩和 60° 张角得到，`Turned Square` 由 `Kite` 设为等宽等长，内缩为长度的一半。 |
| `arrows.meta` 的 `sep` | `basiclayer/pgfcorearrows.code.tex:494-498`、`pgfmanual-en-tikz-arrows.tex:1474-1502` | 省略 `sep` 时相邻的箭头首尾相接。写 `sep` 而省略值时取 `0.88pt .3 1`。两个箭头之间的间距取内侧箭头的 `sep`。 |
| 五支链尾 | `libraries/pgflibraryarrows.meta.code.tex:1286`、`:1335`、`:1377`、`:1423`、`:1453` | `Round Cap` / `Butt Cap` / `Triangle Cap` / `Fast Triangle` / `Fast Round`，五支的 `length` 都是 `+0pt .5`（半个线宽），`Fast` 两支另加 `inset = +0pt .5`；`Butt Cap` 与 `Round Cap` / `Triangle Cap` 的画法从 `-0.75\pgflinewidth` 起笔（`:1308`、`:1348`、`:1399`），那截盖住描边自己的端帽；线端记在 `-.5\pgflinewidth`（`:1296`、`:1341`、`:1387`），`Fast` 两支只在倒过来时才动线端（`:1430`、`:1460`） |
| 链尾的摆放 | `pgfmanual.pdf` 第 220 页的矢量坐标 | `-{Round Cap[] . Fast Round[] Fast Round[]}` 的三段各占 1.25、1.0、1.0 个线宽，且首尾相接，最外那支的前沿在路径的端点上；几支之间没有 `sep` |
| `Implies` 的尺寸与轮廓 | `libraries/pgflibraryarrows.meta.code.tex:757-790` | `a = .25·outer + .25·inner`、`b = .5·outer − .5·inner`、笔宽就是 `b`；画法是两条三次曲线（`-1.4a/2.65a` 那套数再加 `x` 方向 `0.06a`），后端 `-1.36a + .5b`、视觉交点 `2.06a`、`tip end` 是 `2.06a + .5b`；`parameters` 只有 `\pgfarrowlength`，尺寸仍从线宽算 |
| 等号那三行的量 | `pgfmanual.pdf` 第 178、179 页的矢量坐标 | `\Huge`：外线 5.6044pt、内线 4.0104pt，笔 0.797pt，中心距 4.8074pt；`\normalsize`：2.3307 / 1.5338 / 0.3985 / 1.9323pt；`\tiny`：1.1654 / 0.7669 / 0.1993 / 0.9662pt。三行的 `a` 都正好是中心距的一半。`\normalsize` 那行量得线端 x=177.795、交点 x=179.785，相差 1.9902pt = 2.06a；线端即 `tip end` 的位置，写下的端点还在交点之前 `.5b` |
| `cap angle=` | `libraries/pgflibraryarrows.meta.code.tex:1361-1373` | 把 `length` 设成 `线宽 / (2 tan(角度/2))` |
| 箭头样的两段次序 | `pgfmanual-en-tikz-arrows.tex:1380-1383` | 起点那段最后写的最靠外，终点那段最后写的最靠里；两段次序相反，所以读的时候把止段倒过来 |
| `width'` 跟谁 | `pgfmanual-en-tikz-arrows.tex:435-458`、`:547-563` | `width'` 用最后设定的长度计算宽度。`length=10pt, width'=5pt 2, length=7pt` 的结果为 `5 + 2 × 7 = 19` 点。`scale` 最后缩放长度、内缩量和宽度，线宽不变。 |
| 尖的四个位置 | `basiclayer/pgfcorearrows.code.tex:64-84`、`:717-724` | `settipend` / `setbackend` / `setlineend` / `setvisualtipend`；`flex` 让视觉的那一对落在路径上；视觉后沿默认等于后角，`Stealth` 改记 `inset`（`libraries/pgflibraryarrows.meta.code.tex:994`） |
| 老式倒钩的两个 extend | `basiclayer/pgfcorearrows.code.tex:1143-1169`、`:1170` | `to` 的两个 extend 是 `−0.84pt − 1.3·线宽` 与 `0.21pt + 0.625·线宽`；形状全按 `t = 0.28pt + 0.3·线宽` 写，笔 `0.8·线宽`，圆端帽圆折角，线端不写（即 0），于是线让出 tip end 那一整段；`To /.tip = to` 把这一支接进 `arrows.meta` 的名字表 |
| 尖的三种摆法 | `pgfmanual-en-tikz-arrows.tex:995-1312`、`:1185-1190`、`:1239-1247` | `quick` 沿端点切线平移；`flex` 把尖转到视觉后沿落在曲线上，系数 0 照切线、1 照弦，中间插值；`flex'` 改量到整支的后角（"ultimate back end"），所以转得多一点 |
| `bend` 的映射 | `libraries/pgflibrarycurvilinear.code.tex:284-299`、`basiclayer/pgfcorearrows.code.tex:169-172` | 默认 `bending mode=orthogonal`：尖的局部 `(x, y)` 送到沿曲线量 `x`、再沿法向偏 `y` 的那点；另有 `polar`（保到原点的距离）与 `none` |
| 混用与沿曲线裁边 | `pgfmanual-en-tikz-arrows.tex:1453-1460`、`:1147-1160`、`basiclayer/pgfcorearrows.code.tex:801` | 一端有一支 `flex` / `flex'` / `bend`，同端其余 `quick` 一并按 `flex`，起止两段各判；`flex` 的裁边沿曲线量（那里把 `\pgf@precise@shorteningtrue`），手册说 `quick` 则"变形"了曲线 |
| `quick` 怎么裁 | `pgfmanual-en-tikz-arrows.tex:1093-1095`、`:1107-1113`、`basiclayer/pgfcorepathusage.code.tex:369-451`、`:437`、`:446-451` | 末段若是曲线且没开 `precise`，读成"两个支持点照旧、端点换掉"；新端点是 `\pgfpointlineatdistance{d}` 从端点朝第二支持点量的那一点（`:437`），支持点因此不动，之后 `\pgfsubpathstart` 把末段重写成这条曲线（`:446-451`）。手册把代价写在正文里：线不再是原来那条，尖端附近弯得更急。第 203 页那两图量过：支持点仍在 `(0,-0.5)`、`(0,0)`，端点落在 `0.366` cm；正文"第二支持点也挪同样多"那句与印出来的图不符，按图算 |
| 线端的回退量 | `basiclayer/pgfcorearrows.code.tex:806-824`、`:792`、`:804`；`pgfmanual-en-tikz-arrows.tex:1537-1569` | 每支尖贡献 `tip end − back end + sep`；`.` 之前那支按 `tip end + sep − line end` 算，`.` 把 `\ifpgf@arrow@after@line@end` 翻真以后只累总长、不再动线端；`. ` 由 `\pgf@dot@text` 认，手册说多个 `.` 时第一个赢（`:1559`）、写在 `.` 后的选项无效果（`:1569`） |
| 尖填什么色 | `pgfmanual-en-tikz-arrows.tex:775-857`、`libraries/pgflibraryarrows.meta.code.tex:957-958`、`:975` | 实心尖先描后填，`fill` 不写即笔色（`color` 空着取描边色），`open` / `none` 不填，`pgffillcolor` 取路径的填充色（图形状态里的一个寄存器）；`Stealth` 的线端记在 `inset + yc − 0.25·线宽`，`yc` 是凹口处的斜接量，所以实心尖也裁线；第 199 页那一例（`length=10pt`、`ultra thick`）的线端比路径终点缩进约六个点 |
| 每支尖的两个端点 | `libraries/pgflibraryarrows.meta.code.tex` 各支的 `setup code`：`:137-160`、`:265-289`、`:459-462`、`:839-852`、`:967-987`、`:1106-1119`、`:1230-1234` | `to` 的 tip end 是 `length + xc`、line end 是 `length − 0.5·线宽`；`Stealth` 的 tip end 就是 `length`（点上的斜接不计），line end 是 `inset + yc − 0.25·线宽`；`xc` 与 `yc` 是同一条斜接式，后者把长度换成凹口那一段；`Latex` 把 `length` 减半个线宽当作 tip end 与后沿；`Circle` 的 line end 是 `+0.5·线宽`；`Tee Barb`（`Bar`、`Bracket`）是 `−0.25·线宽`；`Hooks` 是 `+0.25·线宽`、tip end 多半个线宽 |
| 两支画出来的箭头的尺寸 | `libraries/pgflibraryarrows.meta.code.tex:529-544`、`:663-682`、`:552-560`、`:692-700` | `length` 与 `width'` 都按 painted length 记，`length` 含两端各半个笔宽，drawing code 先减一个笔宽再起笔；笔宽是路径线宽的 `0.8` 与 `1`；`visual backend` 也记在 `length` 上，所以 `flex` 没有弦可量；线端让出 `−.6` 与 `−.5` 个笔宽，`miter` 的斜接由末段控制点的两个比例（`0.3125 / 0.03125` 一类）给出 |

## 语言与实现

| 项 | 位置 | 事实 |
| --- | --- | --- |
| `\foreach` | `pgfmanual-en-pgffor.tex:11-80` | 迭代体在 TeX group 里执行 |
| `pgfkeys` 不认识的键 | `utilities/pgfkeys.code.tex:1150` | 只报 "I do not know the key … Perhaps you misspelled it"，不判断这个键在这条语句上有没有意义 |
| TikZ 的三层与路径语法 | `pgfmanual-en-introduction.tex:61`、`:88-96` | system layer 包住 dvips / dvipdfm / pdftex 的差别；basic layer 画一个三角形要五条命令，frontend 一条 |
| CeTZ 的 `canvas` | `ref/cetz-0.5.3/manual.typ:105`、`:155`、`:159` | draw 函数在 canvas 内导入（`line` 会盖住 Typst 的函数）；Typst 求值代码块，结果交给 canvas；canvas 无宽高，按内容伸缩 |
| CeTZ 的 ctx 与 `scope` | `ref/cetz-0.5.3/src/canvas.typ:43-71`、`src/draw/grouping.typ:85-100` | ctx 是一个字典，`shared-state` 也在里面；`scope` 退出时只把 nodes 与 shared-state 交回外层 |
| CeTZ 的坐标系统 | `ref/cetz-0.5.3/src/coordinate.typ:283`、`src/draw/util.typ:45` | `_resolve-system` 按键集判系统；`register-coordinate-resolver` 注册的解析器按逆序先走 |
| CeTZ 的收集与写出 | `ref/cetz-0.5.3/src/canvas.typ:108`、`:191` | 收集后按 `z-index` 排序；画 `std.curve` / `std.measure` 量过的 `content`，导出交 Typst |
| CeTZ 的样式合并 | `ref/cetz-0.5.3/docs/basics/styling.mdx:38`、`:68` | `set-style` 与 Typst 的 set rule 同义；三层 `function > element type > global`，`auto` 取父层 |
| CeTZ 的投影 | `ref/cetz-0.5.3/src/draw/projection.typ:166` | `_projection` 收 `sorted` 与 `cull-face`，4×4 矩阵在 ctx 里 |
| CeTZ 的目标 | `ref/cetz-0.5.3/README.md:3`、`docs/overview.md:8`、`docs/tutorials/karl.mdx:5` | API 受 TikZ 与 Processing 影响；画布自动伸缩、up is positive；教程是 Karl 那篇的平行版 |

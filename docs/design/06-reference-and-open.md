# 参照与判过

> 本文是 [`DESIGN.md`](../DESIGN.md) 的一篇：与 TikZ、CeTZ 的分歧与实现对照，刻意不跟的地方，以及还没有的。

## 目录

- 与两家参照的分歧
  - 入口：一门语法，一串函数
  - 状态：寄存器、一个字典、`Compiler`
  - 坐标：解析期成点，或是值
  - 样式：键表、三层字典、编译期展开
  - 元素与组：写下去就收不回，与先收集后写出
  - 几何：待解释的 token 与值
  - 输出与尺寸
  - 3D 与重活
  - 两边的目标
- 刻意不跟 TikZ 的地方
  - 基向量是单位阵：`xyz` 的三套写法
  - 一条路径用几遍：`preaction` 与 `postaction`
  - `transform shape`：外层的角写进 `rotate=`
  - `edge` 是一个语句，`label` 与 `pin` 是两个键
  - 标注自己的选项：一张小表，读在 `push_marks`
  - 引脚上的蛇形：一处装饰，收在 `pinedge` 里
  - 标注站得直，可以有自己的框
  - TikZ 的 62 个库去向
- 还没有的

## 与两家参照的分歧

同一张图，TikZ 写成一段路径语法，CeTZ 写成一串函数调用。两边取哪种形状由宿主决定，这里取
哪种形状由自己的 parser 与 IR 决定。下面按八处逐项对照，每处写完两边，再写这里；末节收尾。
### 入口：一门语法，一串函数

TikZ 的 `--`、`..` 是宏。它跑在 TeX 上，能用 catcode 把字符流重新解释成路径语言，一条语句
里可以同时有路径、样式与节点。Typst 的包不能新增语法，CeTZ 只能提供函数：`canvas` 收一个
代码块，Typst 先求值出一组 element 再交给它（`ref/cetz-0.5.3/manual.typ:105`、`:155`）。
draw 函数在 canvas 内导入，因为 `line` 这类名字会盖住 Typst 自带的函数。

这里有 parser，语法不必迁就宿主；文件里也没有宿主语言那样的循环、条件与函数值（判据第 3 条）。

### 状态：寄存器、一个字典、`Compiler`

TikZ 的状态在寄存器与全局键表里，scope 结束由 TeX group 恢复。CeTZ 的状态是一个字典，
`length`、`transform`、`prev`、`nodes`、`groups`、`style` 与 `shared-state` 都在里面
（`ref/cetz-0.5.3/src/canvas.typ:43-71`）；`scope` 在它上面开一层，退出时只把 nodes 与
shared-state 交回外层，样式与变换留在里面（`src/draw/grouping.typ:85-100`）。

这里的状态分在两个阶段：`Parser.spacing` 保存相对放置的默认距离，组内修改在组结束时恢复；
`Compiler.carry` 保存上一条笔画语句的末端与切向，供下一条 `turn` 起始的 `line` 接续。编译器还
收集名字、路径名、样式与图层，再把图元写入 IR。`spacing` 与 `carry` 都不进 IR（「`turn` 跨语句」）。

### 坐标：解析期成点，或是值

TikZ 的坐标在解析期算成寄存器里的点，`(a -| b)`、`(a.north)`、`!t!` 都是语法的一部分。CeTZ
的坐标是字典或数组，`_resolve-system` 按键集判断是哪个系统再分派（`src/coordinate.typ:283`）；
用户能注册解析器，坐标按注册的逆序先穿过它们（`src/draw/util.typ:45`）。写法反映求值时机：
TikZ 的 `($(a)!0.5!(b)$)` 解析时已是点，CeTZ 的 `(a, 0.5, b)` 是数组，等 `_resolve-system`
认出来才成为点。

这里的算子在 parser 里，`let` 只给数，不给新的坐标系。

### 样式：键表、三层字典、编译期展开

TikZ 的样式是全局键表里的键，scope 内后写的覆盖先写的，`foo/.style` 能给一组键起名。CeTZ
的样式是三层字典合并，`function > element type > global`
（`ref/cetz-0.5.3/docs/basics/styling.mdx:68`），`set-style` 与 Typst 的 set rule 同义
（`:38`）；字典逐键更新，`stroke: (paint: blue)` 只改颜色、不动线宽，但没有命名样式。

这里在编译期展开，次序固定（语句、`style=`、默认），没有运行时继承，也不在作用域链上查找。
两边相同的是逐键合并。

### 元素与组：写下去就收不回，与先收集后写出

TikZ 的 `\draw` 立刻把路径写进当前 picture，scope 只改键与变换，画下去的东西收不回来；要围住
一段取盒，得另建一个 `local bounding box` 节点。CeTZ 的 draw 函数返回 element，canvas 统一
收集、按 `z-index` 排序后写出（`ref/cetz-0.5.3/src/canvas.typ:108`）；`group` 把元素收成一个
有名元素并算包围盒（`src/draw/grouping.typ:266`）。

这里是 IR，先收集后写出，所以组除了变换还答得出一个盒（`01-coordinates.md` 的「组也是一个形状」）。

### 几何：待解释的 token 与值

TikZ 的路径是 soft path，一串待解释的 token；装饰是沿路径长度走的状态机；一支尖记四个位置：
tip end、back end、line end、visual tip end（`basiclayer/pgfcorearrows.code.tex:64-84`），
`flex` 让视觉的那一对落在路径上。CeTZ 的路径是 `(origin, closed, segments)`，段只有直线与
三次；mark 是形状数据，可以挂在路径两端，也可以当 draw 函数单独画
（`ref/cetz-0.5.3/docs/basics/marks.mdx:8`）。

这里的 IR 是值，一支尖也是值（`src/ir.rs` 中的 `Tip`），每支形各有自己的参数。"任意形状挂在
路径上"的表已落在 `src/mark.rs`（`mark=`，见 `03-lines-and-tips.md` 末节与 `HELIXLANG.md` §2.3）：
记号与路径解耦、任意位置、多个记号与各自的样式；仍缺的是沿路径按参数重复的装饰，那需要另一张
状态机式的表，见「还没有的」。

### 输出与尺寸

TikZ 的 system layer 把 dvips、dvipdfm、pdftex 的差别包起来
（`pgfmanual-en-introduction.tex:61`），图的大小由包围盒或页面给。CeTZ 直接写出 Typst 的
`curve` 与 `content`（`ref/cetz-0.5.3/src/canvas.typ:191`），导出交给 Typst；canvas 没有宽高
参数，按内容伸缩（`manual.typ:159`）。

这里写 SVG，标签白名单、坐标契约与字号自己守（`HELIXLANG.md` §4）。页面尺寸由调用方给，
图不反过来定页面。

### 3D 与重活

TikZ 的 3d 库把立体图投成二维的 soft path，画出来仍是同一种路径。CeTZ 把 4×4 矩阵放在 ctx
里，`ortho` 与 `perspective` 是普通变换，另有 `cull-face` 与 `sorted`
（`ref/cetz-0.5.3/src/draw/projection.typ:166`）；路径布尔与树布局在 Rust 编成 WASM 的
`cetz-core` 里。

这里是编译期的 Rust，没有解释器要喂，重活不必另起一个核心；3D 若要做，矩阵进 IR 比另起一套
语句自然。

### 两边的目标

TikZ 要的是一套可移植的 TeX 绘图语言：三层结构为驱动可移植
（`pgfmanual-en-introduction.tex:61`），路径语法为少写命令（`:88-96`），node 用 TeX 盒子为
直接拿到排版。CeTZ 要的是 Typst 里的一个绘图库：API 受 TikZ 与 Processing 影响
（`ref/cetz-0.5.3/README.md:3`），画布自动伸缩、纵坐标向上（`docs/overview.md:8`），教程是
Karl 那篇的平行版（`docs/tutorials/karl.mdx:5`）。

CeTZ 的文档没有架构说明：`docs/internals/internals.md` 只说打算讲，
`docs/advanced/context.mdx` 是空的。上面几处"为什么"因此是从 Typst 的结构推出来的，不是原话：
没有宏与 catcode，包不能新增语法；函数之间不共享隐式状态，跨元素的量只能靠值传；content 可
测量，画布才能按内容伸缩；自带导出器，包不必碰 PDF 操作符；解释器慢，重活放到 WASM。

两条路线的分界不在语法，在图是什么：TikZ 的图是排进 TeX 盒子的内容，CeTZ 的图是 Typst 值的
数组，这里的图是编译出的 IR。

逐项的三列对照与按流水线排的实现对照在 `docs/design/10-against-tikz-and-cetz.md`：哪一族有、
哪一族没有、证据在哪一行，都在那张表里。这一节留的是取舍的理由，不搬表。

## 刻意不跟 TikZ 的地方

判据是第 3 条与"不静默降级"：要么要求运行期求值，要么要求一个我们不打算拥有的输出模型，
要么要的是我们不打算有的那层组织（一条语句排几条路径、标注的选项挂在形状上、一层只为一句
用的作用域）。范围上另有一条：图只由这里的语句画出来，图片与 SVG 文件由调用方带进来。语法上收哪几条见 `HELIXLANG.md` §2.7。

13–17 章逐例的账（`docs/design/09-chapter-account.md`）记的是现在能画多少；全例覆盖不是目标，
剩下的例判过不做。

| TikZ 能力 | 不做的理由 |
| --- | --- |
| 整页的淡出 | 罩住整张图的那一层 `fading`：`fading=` 罩的是一句的墨（`<mask>` 包着那一句），要罩整页得先有"一页纸"这一层，13–17 章没有图要它 |
| shading 的其余形状 | `radial` 与 `ball` 已收（`shading=`，直线、径向、球三种）；库里的其余铺法（`color wheel`、`bilinear interpolation` 那一族）与 `inner color=` / `outer color=` / `ball color=` 那一套内外两层色的键没有 |
| `shade` / `shadedraw` 两个动词 | 它们是"把填充换成默认那条坡"的开关；这里要坡就写坡的名字，`shading=axis` 不写 `fill=` 时就是那条默认的灰到白，与 `\shade` 是同一张图 |
| `red!20` 的混色写法 | 混色只有值位置上那一处：`mix(甲, 乙, 量)`，参数是颜色名或 `#rrggbb`。`!` 是 xcolor 的简写，收它要先把 xcolor 那十几个名字搬进调色板；`red!20` 写成 `mix(#ffffff, #ff0000, 0.2)` 已经是同一个数（`#ffcccc`），两刀是两重 `mix` |
| pattern 的其余十五种 | 五块瓦片已经收了（「图案」）。另九种只给形状（线、格、棋盘……）、另六种自带底色，这五章的 417 个例子里没有一例用到，抄进来没有图可以核对 |
| 透明度组、滤镜 | `opacity` 是逐图元属性，组隔离不做 |
| `<use>`、外部化 | 没有"引用另一段图"的机制；复用由调用方拼数据 |
| 单位 `cm`/`pt`/`em` | 坐标就是逻辑 px；单位会让每个数都带换算上下文。名字表内部按 pt 换成 px（`width=thin`），但 `width=` 与 `dash=` 的值仍是一个数或一个名字，DSL 里不出现单位 |
| 3D、透视 | 真正的立体要动坐标、点、边界、弧长、文字摆放与写出端；要立体图时，调用方先把它投影成二维坐标再写进来，投影矩阵留在调用方。TikZ 那三套基向量的写法是另一件事，见下 |
| `x=` / `y=` / `z=` 与 `xyz` 坐标系 | 数是像素，`(a, b)` 已经是 `a·(1, 0) + b·(0, 1)`，基向量恒为单位阵；改基、三个分量、单位算术都是同一张图的另一种写法（第 137–139 页那六例量过），见下 |
| `barycentric cs:` | 重心坐标是 `(α₁v₁+…)/(α₁+…)`；手册第 140 页那张图的三个角是定数，十个标签的坐标因此都是能在 `let` 里折出的数，写成 `$( … )$` 就是同一张图（十个位置逐个量过，见 `12-pgf-check.md`）。要它收名字当向量、在建形状以后按权重取点，是一条坐标算术的新规则；没有第二张图要它 |
| `tangent cs:` | 过圆外一点作圆的切线，切点是闭式：`C + (r²/d)·u ± (r·√(d²−r²)/d)·u⊥`，`u = (P−C)/d`，正负各是一个解。手册第 143 页那一例的点、圆心与半径都是定数，两个切点就是两次 `$( … )$` 折出来的数，加上一条 `line … close` 就是那张图（量过，见 `12-pgf-check.md`）。收它要在坐标层按形状名取点、解一支二次方程，与 `barycentric` 同一条路，没有第二张图要它 |
| 正文里的 `$...$`、富文本 | `row` 是一行里并排几段，公式要显式写 `math "…"`；`text` 不偷偷解析 `$` |
| `tabular` 表格环境 | 列宽由各列最宽的一格定，要 LaTeX 的 `\halign`；这里把每格写在它该在的位置上：手册第 233 页那张四词的表是一个框加四条 `text … anchor=center`，同一张图，见 `02-shapes.md` 的「`textwidth=`：列宽是写下的，断点是算出来的」 |
| `execute at begin/end node` | 在节点的字前后接一段代码，要 LaTeX 的展开期；手册第 227 页那例把 `A` `B` `C` `D` 接成一行 "ABCD"，一条 `text "ABCD"` 就是同一张图。键本身不进语言，与 `foreach` 同类 |
| `node also` / `late options` | 事后往一个已经建好的 node 上挂标注的两条路（第 261 页两例画的是同一张图：一个 "Hello" 圆顶上挂 "world"）。这里标注是形状自己的键，写一条 `circle … text="Hello" label=north:"world"` 就是那张图；没有"改一个已存在的形状"这回事，与 `execute at begin node` 同类 |
| `node halign header` | 给 `align` 在不折行时用 `\halign` 排多行；手册第 236 页那例是 `code only`，没有图，折行与多行对齐由 `textwidth=` 与 `align=` 做 |
| `plot`（按公式采样） | 坐标槽里放自由变量 = λ；曲线走数据 |
| `svg` 操作 | `svg.path` 是输入格式，不是一门作图的语法；真要从 SVG 来，读它的是调用方 |
| 外部图片（`\includegraphics`） | 一张图只能由这里的语句画出来；读图是另一端的事。15 章那 1 例是在 `path picture` 里放图，`group clip=` 已经有窗，缺的只是图本身 |
| `intersections` 的通用版 | 采样加二分，好坏取决于步长；圆与直线、直线与直线都有闭式 |
| `foreach` | 展开期的边界；重复交给序列与 `each` |
| 箭头键的作用域（`arrows={[bend]}`） | 16 章那 1 例源码里只有 `...`，没有图；收它要一层作用域，没有第二张图要它 |
| 重名时静默覆盖 | "改错一个名字只能靠眼睛找" |
| 超短段静默 | `corner` 在那里只提醒 "inadvertent effects" |
| `line` 收 `controls`（接续角当路径语法） | TikZ 的一条 `\draw` 里 `(2,0) .. controls …` 把 `line-to` 接成 `curve-to`，`rounded corners` 连这个接续点也磨圆（手册第 157 页那张折线转曲线的谷底是一段弧）。这里不让 `line` 收 `controls`：整条路径写成一条 `curve` 链，直线段是退化三次、接续角是 κ 三次，就是同一张图（见 `02-shapes.md` 的「`corner=` 是内缩量」）。为圆角单开"一条语句里直线段接曲线段"的语法，与 `let` 的路径语法、`insert path` 同一族，不做 |
| 未知键只报存在性 | TikZ 的 `pgfkeys` 只报 "I do not know the key"（`pgfkeys.code.tex:1150`），键在这条语句上有没有意义另由作用域管；这里分两种报：键存在但不属于这条语句，与键根本不存在（后者给出最近的键名）。作者写错的通常是键站错了语句，只说键不存在，会把人引到别处找。`KEY_NAMES` 因此要收齐语言接受的每个键——包括只在 `node_in` 与形状键的读取循环里消费的那些（`shape=` / `borderrotate=` / `split=` / `textwidth=` / `textheight=` / `textdepth=` / `align=` / `cut=` / `face=` / `lower*` / `phase=`）。漏一个，它落在别的语句上就被当成拼错，还会指到不相干的近邻（`shape`→`scale`、`align`→`valign`、`cut`→`out`、`face`→`name`）；`tests/dsl.rs` 的两个测试钉着这张表 |
| `outer sep` 的默认值 | TikZ 默认半个线宽，锚点落在描边的外沿；这里默认 `0`，要就写 `outersep=`（见「锚点在边框外面」） |
| `outer sep=auto` | 它按节点被缩放的倍数把半个线宽除回去；这里的 `scale=` 只在 `group` 上，节点没有这个数 |
| `edge` 算子 | `edges` 是"一个起点挂几条"的那条语句；`edge` 是同一张图的另一种组织，见下 |
| 标注的选项表 | `label=` `pin=` 是键（见下）；标注自己那层方括号已经收成一张小表（`[red]` `[name=…]` `[anchor=…]` `[draw]` `[pin edge=…]`，见「标注自己的选项」），只有 `[centered]` 与 `every label` / `every pin edge` 两套样式不收：它们改的是整幅图或整条语句的默认值 |
| `preaction` / `postaction` | 同一条路径按另一套样式再用一遍；这里写成同坐标的两条语句，见「一条路径用几遍」 |
| `current path bounding box` | 量的是当前这一条路径自己的框（`\pgf@pathminx` 那一族），与整幅图的 `ink` 不同。13–17 章没有图用它，两处用途都有等价写法：影子的缩放中心由 `shadow` 绕框心放大，path picture 的定位由 `group clip=` 做。它要的是"路径内部再跑代码"的模型，这里没有（见 `04-ink.md` 的「此刻的框」） |
| `remember picture` / `current page` | 要第二层坐标：图在页上的位置，以及"一页纸"的四个角。这里的出口是一幅图，纸由墨量出来，只有图自己那一层。手册那两节的八张图没有一张是独立的一幅——两张是正文里的内联小图，另两张的一端在正文的句子里，`current page` 那三张钉在页角与页心（`pgfmanual-en-tikz-shapes.tex:2846-2993`，第 259–261 页）。`overlay` 那一半已有等价写法：`bbox` 写下纸之后画的墨不进尺寸 |
| `transform shape` | 外层的角加到节点自己的角上；这里把和写进 `rotate=`，`scale=` 写进 `size=` 与 `font=`，见下 |
| 路径里的作用域 `{ … }` 与 `current point is local` | 作用域在一条路径里只管"下一点从哪儿起"：`{ -- ++(0,1) }` 之后那一步仍从括号里走出来，`current point is local` 让它退回括号前的点（`pgfmanual-en-tikz-coordinates.tex:1033-1061`）。这里的路径是一列写下来的点，跳到哪儿就把那个点写出来，两张图一样（`tests/dsl.rs`） |
| `current subpath start` | 那个点就是这一段的 move-to，而这里每一段的起点都写在语句里。手册第 155 页那张 2mm 宽的方框走回 `(0,0)` 却没有 `--cycle`，写成 `line (0, 0) (60, 0) (60, 60) (0, 60) (0, 0)` 是同一张：起点是两个平头端点，缺一个角，`close` 才补上（`topics/paths.md` 的「收口」）。它省下的是把一个坐标再写一遍，`let` 造的是两条路径的交点那样没写过的点，两者不在一族 |
### 基向量是单位阵：`xyz` 的三套写法

手册的 `canvas`、`xyz`、`xyz polar` 三套坐标系说的都是"数乘上几根向量"：`(a, b)` 是
`a·x + b·y`，加第三个分量就是再加上 `c·z`；`xyz polar` 把 `radius` 乘在由 `x`、`y` 两条半轴
围出的椭圆上（`pgfmanual-en-tikz-transformations.tex:59-149`、
`pgfmanual-en-tikz-coordinates.tex:127-296`）。这里的数就是像素，默认的 `x`、`y` 是 `(1, 0)`
与 `(0, 1)`，基向量是单位阵，改基等于把数乘过去，图一样。

第 137–139 页那六例逐张写过、渲过，与印出来的 PDF 对过：`(xyz cs:x=1)` 是 `(60, 0)`；
`(0, 0, 1)` 是 `(-23.1, -23.1)`，TikZ 的 `z` 默认是 `(-3.85mm, -3.85mm)`；`x=1.5cm`、`y=1cm`
下 `xyz polar` 的 `radius=2` 从 `(180, 0)` 走到 `(0, 120)`；`x={(0cm,1cm)}, y={(-1cm,0cm)}` 那
条 `(30:1) … (180:1)` 是默认的六边形转了 90°，`tests/polar.rs` 钉着这一条。单位算术
（`(2cm, -5mm+2pt)`）同理，写成 `-25.78`。

一处不跟：基改成斜的以后，TikZ 的 `rect` 与 `circle` 跟着变成平行四边形与椭圆；这里的形状
只认两个角与一个半径，那种图要拆成四条 `line`。这五章没有这样的例子。

### 一条路径用几遍：`preaction` 与 `postaction`

TikZ 的这两个键说的是同一条路径按另一套样式再用一次：`preaction` 的几遍画在主画之下，
`postaction` 的几遍画在主画之上，各按写下的次序（第 187–189 页，
`pgfmanual-en-tikz-actions.tex:1270-1400`）。这里一条语句就是一条路径，一次填充与一次描边，
同一路径的两遍写成同一组坐标的两条语句，谁写在前面谁在下面。第 187 页那张（4mm 蓝在 2mm
红背后）与第 189 页那张（2mm 蓝在 4mm 红上面）因此画得出：`rect (0, 0) (120, 120)
width=24 stroke=#0000ff;` 后面跟一条 `width=12 stroke=#ff0000`，两条的角与尺寸相同。

另四例缺的不是这个键。第 188 页的阴影与第三例的头一句都是"一个矩形加一个圆"这一条路径，
拆成两句各填一次，两支子路径相交的那一弯会被填两遍，而手册那页的灰只有一种 `#7a7a66`（50%
的黑压在 `#f4f4cc` 上）：TikZ 是整条路径填一次。第三例的渐变也按并集的盒子算，拆开各有一段
坡。这三句现在由 `paths` 画（`01-coordinates.md` 的「一条路径，几段子路径」），账上从缺口里划掉。第 189 页第二个
要的 `path fading` 也收了（`fading=`，见「淡出」）；第 188 页第四个是那颗按钮，四层叠在同一
组坐标上，要的径向淡出与两块自带颜色的瓦片后来都收了，那一例因此也画得出。

### `transform shape`：外层的角写进 `rotate=`

外层的 `rotate=` 只转坐标，节点自己不动；`transform shape` 把外层的角加到节点自己的角上
（`pgfmanual-en-tikz-shapes.tex:1795-1810`，第 244 页底下那三行的图：第一行没有外层角，第二
行的框正着，第三行的 B 是 90+60）。这里的 `rotate=` 本来就是节点自己的角，转盒子也转字
（「形状自己转」），所以把两个角加起来写、位置写转过的数就是同一张画；`scale=1.5` 写进
`size=` 与 `font=`。那张图是六条 `rect … text=`。

### `edge` 是一个语句，`label` 与 `pin` 是两个键

第 17 章缺得最成片的两处是 `edge` 那一组（复议前十一例）与标注那一组，判法不一样。

`edge` 仍不做键，因为它有现成的对应物。手册把它写成挂在主路径末尾的一个算子，从那句再出去
几条线；这里的 `edges` 就是那条语句（§2.2），起点写一次、一臂一条路径、每臂带自己的键。
`edge` 那一节（257 页）的基本语法四例，起点都是节点的中心或一条路径的末端，`edges` 直接画
得出来：重画的第一例（四个字母与六条边），五个箭头的落点与那条虚线都对得上，图在
`topics/paths.md` 的「挂几条」。标注与摆位那节开头两例（四个圆点串成一条链）要的是
`circle`、`edges` 与两条 `text`。自动机那一例（两个自环）现在画得出：`loop above` 的环就是
`bend (q) (q)`，见「两端在一处」；这一组缺的只剩 `edge` 上的引号那五例。唯一对不上的是 TikZ
可以把 `edge` 挂在主路径中间的任意坐标后面；在"一条路径一条语句"里，那是另写一条 `edges`，
画的还是同一张图。

`label=` 与 `pin=` 改判为**键**，而且判成写法糖：形状语句在画完自己的框之后，按标注的位置
算出一个边框点，把一段字推在那里（`pin` 再加一条到字的细线）。IR 里多出来的就是一条 `text`
或 `math` 与一条 `line`，与作者自己写的那两条一模一样——「画与标注分开」说的是**模型**里
标注不归形状管，不是说不许有一个键替你算那个点。

这么判的理由是它替作者做的那件事要算：字的锚得**背对**形状。0° 的标注用 `west`、90° 用
`south`、45° 用 `south_west`，主方向左右两度以内取主方向、出了两度取角（`label=2` 与
`label=3` 因此落法不同）——这是一张表，写在每条 `text` 里就是每处都抄一遍。边框点也一样：
它读的是 `(b.60)` 读的那张表（`Shape::border_at`），所以同一个名字在坐标里与在标注上指一处。

键不收的几样，与别的糖一样：`every label` / `every pin edge` 两套样式与 `label position=`
（后者就是本语言的"不写位置"，默认 `north`）。它们改的是整幅图或整条语句的默认值，不是某一
处标注的样子；某一处要的样子由值前面那串键说（下一节）。

`pindistance` 的默认是 `3ex`，与手册一致：`ex` 现在能从字体里取（见「`mid` 的半个 x 从
字体里来」），所以它随字号与字面走，12 号字是 19.5、36 号字是 58.6，不再是一个固定数。

### 标注自己的选项：一张小表，读在 `push_marks`

标注在 TikZ 里是又一个 node（`label` 与 `pin` 内部再跑一遍 `node`，
`pgfmanual-en-tikz-shapes.tex:2170`），所以它收 node 的选项。这门语言里 node 没有选项表：一个
形状就是一条语句，键是语句的键。于是标注要的那几样另起一张小表，只在这个键的值前面生效：
`label=[red]north:"X"`。

三处写法与 TikZ 不同，都是这门语言自己的规矩：

- 不要那对花括号。TikZ 的 `label={[red]above:X}` 里括号是给逗号用的；这里的键用空格分开，
  一个值里不会出现逗号，所以 `[red]` 直接跟在 `=` 后面。
- `above` 在这里是 `north`。位置与 `anchor=` 都用那十五个方位词，与 `(a.north)` 一张表。
- `[below]` 写成 `anchor=north`。TikZ 的 `below` 是一个摆放键，效果是把标注的锚换成 `north`；
  这里没有摆放键，只有 `anchor=`，写出来的数与它一样。

颜色两样写法都收：一个裸的调色板名站在键的位置上（TikZ 的 `[red]` 就是这个），或者写
`color=`、写颜色字面量。仓库的调色板只有主题色，没有 TikZ 那套 `red` / `blue`，所以手册那
几例在这里写成 `[#ff0000]` 或 `[warm]`——判的是那张画，不是那个词。

`name=` 让那段字的盒子进形状表，用的是墨量出来的同一个盒子（`item_bounds` 的 `Text`
那一支，与 `group name=` 同一份量法），所以 `(名字.north)` 与围住这段字的框是同一条边。
名字在这一句**写完之后**才进表，与 `group name=` 一样：写在它上面的语句看不见它。

`pinedge=` 收一组花括号里的键，那是**线条样式键**（如 `stroke=` `width=` `dash=` `arrow=`），另加一个
`shorten=`。后者不进样式表，因为它不是线的样子而是几何：从边框那一头留出多远。手册那两例的
`pin edge={blue,thick}` 与 `pin edge={<-,shorten <=1pt}` 就是这两半。

### 引脚上的蛇形：一处装饰，收在 `pinedge` 里

手册第 252 页 `every pin edge` 那一例画三条波形引脚（上、右上、右各一支 `<-` 尖），源码写
`decorate, decoration={snake,pre length=4pt}`（`pgfmanual-en-tikz-shapes.tex:2347-2354`）。
这里不收 `decorations` 那套通用机制：按参数沿任意路径重复撒图案，是"路径上的程序"那一层，
这门语言没有；固定的单个记号已经由 `mark=` 收到 `src/mark.rs`。snake 只有引脚这一处要，所以收成
`pinedge={snake prelength=…}`——`snake` 是那条线自己的裸标志，`prelength=` 是起头留直的像素数
（手册的 `4pt` 按 `PT` 折成 8.44）。

波形取自 PGF 的 `snake` 装饰（`pgflibrarydecorations.pathmorphing.code.tex:162-207`）：它把一条
直线走成一个正弦，起头四分之一段爬上振幅、交替 down / up 两个余弦-正弦半波、收尾四分之一段
回到直线。这里按每周期十六个点采样成一条折线（`geom::snake`），周期与振幅仍用 PGF 给一切
装饰的初值 10pt / 2.5pt（`pgfmoduledecorations.code.tex:41-42`），首尾两点钉在边框与字上，
所以尖和字按各自的老规矩落位，箭头裁边也在同一条折线上量。写 `snake` 之前的那截线是直的，
`prelength=` 就说那截多长；不写是零，整条都起波，单写 `prelength` 报错。
`every pin edge` 那层整幅图的默认样式仍不收，三条引脚各写一遍 `pinedge={snake …}`。

### 标注站得直，可以有自己的框

标注是又一个 node，不是形状的一段字，所以形状自己写 `rotate=` 时，它只换位置、不换方向。
TikZ 的 `label` 在 `append after command` 里另起一个 node，主 node 的 `transform shape` 到
不了它（`tikz.code.tex:890-905`），手册 251 页那张的 `main node` 转了 90°、印出来的红 R 是
正的（第 251 页的 PDF 矢量量过）。图画自己的 `group rotate=` 是另一回事，那是整幅画的角，
标注跟着它转：本仓库里标注的转角取的是语句那一层（`xf`），不是形状自己转的那一层（`gx`）。
公式标注不转。这一条改过口径：它原先跟着形状的角转，是照着手册散文里那句 `transform shape`
推的，量了印出来的图才知道推反了。

`draw` 给标注一圈自己的框，就是 TikZ 的 node `draw`。框是字盒子四边各留 `字号 / 3`——TikZ 的
`inner sep` 初值是 `.3333em`（`pgfmoduleshapes.code.tex:888-889`）；`inset=` 换掉这个数，
`width=` 换线宽（`thick` 那七个名字照收），墨与字是同一个（`[#ff0000 draw]` 两样都红，
与 TikZ 的 `[red,draw]` 一条规矩）。写了 `draw`，字往里让一个 `inset`，框的近边才落在边框
点上：TikZ 挂的是框，不是字。`name=` 读到的是整个 node，有框时就是框的盒子。

`absolute` 把位置的角度量在纸面上。手册 250 页那一对是同一条语句（`rotate=-80` 的框），第二张
多一个 `absolute`，标注就从"它转过的东边"换到"纸上的正东"，两张的字都是正的。挂上去的那一
边（`anchor` 的默认值）按**纸上**的方向挑，TikZ 也是这么挑的（`tikz.code.tex:803-816`）：
转了 30° 的形状上写 `label=east`，标注用的是东南角。位置的角度量在哪一帧与框画在哪儿是两件
事，但在 TikZ 里它们是同一个 node 的两个选项，所以两张都收在同一张小表里。

TikZ 的 `quotes` 库另给标注一套引号写法：`"文字"` 后面跟选项，node 里展开成
`label={[选项]文字}`（`pgfmanual-en-tikz-shapes.tex:2394`、`:2407`），`edge` 上展开成
`edge node=…`（`:2783`）。前一半在这门语言里就是上面那张小表的写法：`"my label" red`
是 `label=[#ff0000]"my label"`，`"$90^\circ$" above` 是 `labelmath=north:"90^\circ"`，引号里
就是那段字（逗号、冒号照写），选项写在值前面。后一半是路径上的几段字，写 `text (路径, t)`
加 `above=` / `below=`，`near start` 与 `near end` 是 0.25 与 0.75。所以这里不收引号这一层
语法，画出来是同一张图；手册 17 章那两节 15 例按这一点数（`docs/design/09-chapter-account.md`），
15 例全部画得出：最后一例（矩阵第五行 `"label" {red,draw,thick}`）要的是上面那个 `draw`，
写成 `label=[#ff0000 draw width=thick]"label"`。

### TikZ 的 62 个库去向

逐个列不是为了抄，是为了说明**每一个都已经有归属**，不留"以后再说"。

| 类 | 库 | 去向 |
| --- | --- | --- |
| 坐标计算 | `calc`、`through`、`intersections`、`fixedpointarithmetic` | `calc` 的 `!t!` / `!1cm!` / `!角度:` / 投影都收了（§坐标与代数），坐标前的 `[shift=]` 也收了；`through` 是 `circle … through=`；`intersections` 的通用版不做（圆/线/线三对已由 `meet` 闭式覆盖） |
| 布局 | `positioning`、`fit`、`matrix`、`chains`、`trees`、`mindmap`、`graphs`、`automata`、`petri`、`er`、`circuits`、`folding`、`rdf` | 全是程序式布局。对应物是 `let` + 序列 + `tree`（布局在 Rust 里算，图只收结果）；`fit` 与 `(名字 below 42)` 是其中两个不需要迭代的特例，已经做了；`matrix` 的一行是 `row` |
| 路径加工 | `decorations` 一系、`snakes`、`scopes`、`backgrounds`、`spy`、`animations` | 沿路径撒东西要么要弧长参数化、要么要一条"任意路径"的语句。取点有 `(名字,t)`，任意位置的记号有 `mark=`（`src/mark.rs`，形状表与锚点）；按参数重复的 `decorations` 状态机仍不收；蛇形只做了两点开口线的 `wave=`，括号是 `brace` 一条语句 |
| 视觉 | `shadings`、`fadings`、`shadows`、`patterns`、`patterns.meta` | 渐变的 paint server 三样：线性两色（`fill=a..b`）、径向两色与球面（`shading=radial` / `ball`，见「三种坡」）；`patterns` 里的五块瓦片收了（`pattern=`，见「图案」），其余十五种与带参数的 `patterns.meta` 没有收；`shadows` 只收了 `circular drop shadow` 一支（`shadow=`，见「影子」），`drop shadow` / `copy shadow` / `circular glow` 没有图要；`color wheel`、bilinear 那几支与污点渐变也没有（`shadings` 库的其余声明） |
| 数据与绘图 | `datavisualization`、`plothandlers`、`plotmarks`、`calendar` | 数据在调用方；曲线走 `points()`，接起来是折线，穿过这列点是 `spline`（`plot[smooth]` 与 `smooth cycle` 两半，闭合的写 `close`；按公式采样的没有）；散点标记等第一张要它的图 |
| 形状 | `shapes` 及 8 个 `shapes.*` | 这一系是**节点形状**，要名字、九个锚点、`inner sep` / `minimum width` 一整套节点模型。我们的 `rect` / `circle` 是路径不是节点；`shapes.geometric` 里边界只由盒子定的那四条（`diamond`、`isosceles triangle`、`dart`、`trapezium`）成了 `rect` 的 `shape=`，边框自己转成了 `borderrotate=`，理由在 `02-shapes.md` 的「盒子里的多边形」与「边框自己的角」；`trapezium` 的两个角度键还没有，写死 60° |
| 文本与数学 | `math`、`quotes`、`angles`、`babel`、`svg.path`、`turtle`、`lindenmayersystems` | `math` 已由 ratex 承担；`quotes` 的引号是 `label=` 与路径上 `text` 的另一种拼法，不收（见「标注自己的选项」）；`angles` 要它时按锚点写；`svg.path` 是输入格式 |
| 3D 与系统 | `3d`、`perspective`、`views`、`fpu` | 不在输出模型内 |
| 已有对应物 | `arrows`、`bending`、`topaths` | `bend`、`curve`；`arrows.meta` 的十八种尖（十三支箭头与五支链尾）与 `Stealth[length=8, open]` 那一套选项已收（§10.2 与「箭头样式」），`tips=` 的四个写法也收了；老式 `arrows` 的 `>=` 与 `/.tip` 仍不收 |

## 还没有的

**等一个触发**：

- 标注的两层样式：`every label` / `every pin edge`，以及只有两行才有分别的 `centered`。
  某一处的墨、锚、名字、边框与位置量在哪一帧都已收（`[red]` `[name=…]` `[anchor=…]` `[draw]`
  `[absolute]` `pindistance=` `pinedge=`，见「标注自己的选项」与「标注站得直」），引号写法判成
  同一张图。第 252 页那三条 `every pin edge` 的蛇形引脚也画得出：每条各写一遍
  `pinedge={snake …}`（见「引脚上的蛇形」），整幅图的默认样式仍不收。第一张要给整幅图统一改
  标注样式、或要求两行标注的图。
- `current path bounding box`：与 `ink` 同页的那个节点，量的是当前这条路而不是整张图。手册
  只提了一句，没有例子，所以它的形状还要先有一个用途：`ink` 是一个框，而这个要跟着一条还没
  画完的路径走。第一张要它的图。
- `text` 这个锚点：它是形状坐标系的原点，而这个语言里的形状没有原点——只有中心与两根半轴。
- `tokens` 与字共处：node 还没有"内容"这个概念。
- 弧上的字 `auto` / `swap` / `pos=`、`shorten >=`：现在仍手写偏移。
- 曲线与曲线的交点（三次无闭式，只能采样）。
- 句内字号、`rand`（要先把随机种子写进文件）。
- 过三个已有点的圆：`circle through (A) (B) (C) name=o`。圆心是三个点的外心，由两条中垂线闭式
  解出，三个点共线时报错并给出这三个点。CeTZ 有 `circle-through(a, b, c)`
  （`ref/cetz-0.5.3/src/draw/shapes.typ:150`）；TikZ 的核心没有，`through` 库只收一个点，现在
  要自己解外心，或者用两条 `meet` 拼。第一张要用它的图。
- 线圈 `coil=`：第一张要它的图。锯齿已经落了地（`zigzag`，见「锯齿」），线圈与它不同，不必
  走那台状态机：照段长采样，法向从切向转 90°，两端各用半个波长把振幅从零拉到满，一条路径
  一次算完。`wave=` 仍是沿整条弦一次算完的 `sin²` 包络，两端振幅为零，只收两点开口的
  `line`，与 `corner=` 互斥。两家都把装饰当路径加工：TikZ 沿路径走一串带 `width` 的状态，
  两端各先留一段直线（`tikzlibrarydecorations.code.tex:48-49`、`:60-65`），CeTZ 按段换成装
  饰后的折线，`rest` 默认 `"LINE"`，剩下那段照画、闭合路径不画
  （`ref/cetz-0.5.3/src/lib/decorations/path.typ:30`、`:143`）。
- `cap angle=角度`：按线宽与张角算链尾的 `length`（`length = 线宽 / (2 tan(角度/2))`，
  `pgflibraryarrows.meta.code.tex:1361-1373`）。`Triangle Cap[length=…]` 现在能给同一个数；
  有人按角度写时收它，省掉自己算正切。
- 树把自己的节点交出来：`tree` 一条语句画完枝与叶名，节点不进形状表，`(树上的某个节点)`
  与挂在它上面的 `fit` 都没有名字可指。手册 244 页那张六节点的树是手写的（六个
  `rect … text= … name=` 加五条 `line`），这里要的是 Newick 那种画法里围住一整个分支的图。
  节点名字和内部节点支持度已有 Newick 字段可承载；若要补这项能力，还需确定它们怎样进入名字表、
  如何与现有形状和路径名冲突，以及 `fit` 如何围住一组树节点。第一张需要树节点作为端点或 `fit`
  成员的图再决定接口。
- 梯形的两个角度键：`trapezium left/right angle` 现在都写死 60°。收它们要先答"角度与盒子谁
  说话"：梯形是上边定宽、角度定斜、下边由两者算出，三角形是盒子定宽高、顶角跟着走，两种口径
  相反。第一张要直角梯形（90°/45°）的图。

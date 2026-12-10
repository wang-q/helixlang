# 设计决定与依据

> 这份文件是 2026-12-09 那十一轮（原 `PLAN.md`～`PLAN11.md`）的合并稿，按主题重排，
> 只留三样东西：**做了什么决定、为什么这么定、TikZ 在那里是怎么做的**。
>
> 分工：语法与语义在 `docs/HELIXLANG.md`（冲突时以它为准）；为什么在本文；例子在
> `docs/tutorials/`。原来每轮的 TODO、验收清单、逐日复盘、会漂移的代码行号都删了——
> 那些是一次性的，留着只会让人以为没做完。
>
> 参照：`ref/pgf_3.1.12.tds/`（TikZ 3.1.12 源码与手册），文中行号都指它。核过的事实集中在
> 「核对记录」一节，不要再为同一件事翻一遍 `ref/`。

## 判据：一项能力凭什么进来

不接受"TikZ 有，所以我们也应该有"。每一项先过这些：

1. **有图在用。** 没有一张真实的 `.hxs` 需要它，就不做。"真实"指 `figures/` 或调用方真生成
   的文件；教程里的旧写法不算——那是教学装置，不是需求。
2. **一次只加一种。** 一项从解析器到写出端走完、测试与文档补齐，再开下一项。
3. **图是数据，不是程序。** 不引入运行期求值、条件、宏；重复由序列的"一条语句复制成 N 条"
   负责，不由控制流负责。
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

## 坐标与代数

### 一个坐标是三个初值之一

绝对对 `(12, 40)`、命名点 `(名字)`、路径上的点 `(名字, t)`。这三种是**最终值**；要在它们上面
再算，用下面的算子。

### 七个算子

| 算子 | 右操作数 | 结果 |
| --- | --- | --- |
| `a -\| b` | 一个坐标 | `(b.x, a.y)`：过 `a` 的横线穿 `b` 的竖线 |
| `a \|- b` | 一个坐标 | `(a.x, b.y)`：过 `a` 的竖线穿 `b` 的横线 |
| `a + (dx, dy)` | **只能是一对字面数** | `(a.x+dx, a.y+dy)` |
| `a ! t ! b` | `t` 是数、`b` 是坐标 | `a + t·(b−a)`；`t` 可在 `[0,1]` 外，落在延长线上 |
| `a ! 1cm ! b` | 长度带 `cm`、`b` 是坐标 | `a + 60·û`，`û` 指向 `b`：从起点量，不随 `b` 动 |
| `a ! 1cm ! 90: b` | 角度后跟 `:` | 同上，`û` 先转 90° |
| `b ! (a) ! (c)` | 三个坐标，都带括号 | `a` 到直线 `bc` 的垂足 |

- `-|`、`|-`、`!t!` 是 TikZ 的核心语法，不是库（`pgfmanual-en-tikz-coordinates.tex:686-720`、
  `:1159-1200`）；`!1cm!` 与投影在 `calc` 库里（`libraries/tikzlibrarycalc.code.tex:271`、`:288`）。
  手册那两个例子照抄：`(2,1 |- 3,4)` = `(3,4 -| 2,1)` = `(2,4)`。
- **左结合**：`(a -| b -| c)` 是 `((a -| b) -| c)`。中间结果要留住就写一个 `point`——
  名字是这门语言已有的中间值，不造第二种。
- **算子在语句自己的坐标系里做**，整条坐标再走 `group` 的变换。转过 90° 的组里
  `(o -| p)` 仍是"过 `o` 的横线穿 `p` 的竖线"，那两条线跟着转；它不等于"转过之后再取世界
  坐标的 `-|`"。
- `+` 只收字面数，因为 `(o + p)` 是向量加法——没有图在用，先不开。
- `!t!角度:b` **是收的**，改过一次口径。原先的理由是"绕点旋转是 `group rotate=` 的活计，两个
  出口会让同一件事有两种说法"——那个理由只在"整组一起转"时成立：单独一个点要转，得把它包进
  一个 `group at=… rotate=…` 里，三行换一行。而且有一件事只有它做得出来：**按原长度转**。
  `(a ! 1 ! 60: b)` 是"整条 `ab` 转 60°"，长度自然不变——等边三角形的第三个顶点就是它
  （TikZ 手册 `pgfmanual-en-tikz-coordinates.tex:1288` 那条捷径的写法）。`group rotate=` 拿到
  的是角度，而角度在这门语言里算不出来（没有 `angle(a,b)`），所以它不是出口。
- 不提供 `$…$` 里放点的算式（`$( … )` 只认数，`let` 在解析前折完，而名字在编译期才存在，
  两个时间不能混在一条算式里）。

### 极坐标：只有一套，负半径报错

`(角度:半径)`，角度按度、逆时针，半径是逻辑 px。TikZ 有两套（带单位走 `\pgfpointpolar`，
不带单位走 `\pgfpointpolarxy`，`tikz.code.tex:5303-5322`），我们只有 px，取前者。

**负半径报错。** TikZ 允许（`pgfcorepoints.code.tex:646` 只是 `r·cos`、`r·sin`），我们不跟：
半径通常是 `$( $r - $pad )` 算出来的，负值几乎总是算错，而镜像会把它画成一张看起来对的图。
要反向就写角度加 180°——报错里直接把那个角度算给作者看。

已实现（`docs/topics/coordinates.md` 第 8 节是它第一次出场，`tests/polar.rs` 管着算法）。
实现上它和字面数对一个位置：写在语句自己的坐标系里，整条坐标再跟着 `group` 转，所以转过
90° 的组里 `(0:60)` 落在 `(0, 60)`。

### `(名字 below 42)`：量的是边

从形状在那个方向上的**边界**起步，再沿那个方向走 42。所以库所从 `r=18` 长到 `r=30`，那一列的
间隙还是 60，圆心自己往下让——**间隙是不变量，中心不是**。这正是 TikZ 不带 `on grid` 的
`below=of` 的行为。

- 四个方向词 `above` / `below` / `left` / `right`；两个可连写成角（`(p below left 30)`），
  第二个词必须落在另一根轴上，`above below` 报错。
- 角上的起步点是 `(名字.角词)` 那个点：圆的 135° 在弧上（`20·√½`），盒子的在盒角——PGF 的
  rectangle 角锚点写的就是 `\northeast`（`pgfmoduleshapes.code.tex:1065`）。所以
  `(r right above 0)` 与 `(r.north_east)` 同一点，而不是 45° 那条射线穿过上边的点：70×50
  的盒子差十像素，小到看不出来，量起来才见。
- 两个词的距离是每根轴各走那么多，不是斜着走那么多。
- 不写距离是 60。1cm 在这个语言里一直是 60。
- 方向在语句自己的坐标系里读：转过 90° 的组里 `below` 跟着转。
- **它是坐标，不是键。** `(load right 40)` 能进 `rect`、能进 `line`、能再套 `+ (0, 10)`；
  `right=40 of load` 只能贴在语句后面。位置本来就是表达式。

### `!…!`：一个记号，三种问法

TikZ 靠**单位的有无**区分比例与长度（`!0.5!` 与 `!1cm!`，`tikzlibrarycalc.code.tex:271`
"Distance case"）。那是它的历史：坐标本来带单位，`1cm` 与 `0.5` 天生长得不一样。我们只有一个
单位，本来没有这个区分可用——但这两个问题确实不同："这条路的中点"跟着两端跑，"从这儿走六十"
不跟。所以留下 `cm` 这个词，**只在 `!…!` 里出现**：它不表示单位，它表示"这是个长度"。
别处仍然没有单位，`(1cm, 2mm)` 照样报错。

两条边界由此定下来：比例在空射线上是那个点自己（一半的零还是零），长度在空射线上没有答案
（没有方向的六十是零除以零）——一个静默，一个报错。

转角 `!90:` 与垂足 `(b ! (a) ! (c))` 借用同一对感叹号，因为 TikZ 就借了：`calc` 把它们放在
同一段（`:288` "Projection case"）。垂足三个点都要括号，因为它问的是一条线；`!t!` 只问一个
方向，右边就只写一个坐标——这个不对称看着奇怪，但它说的是事实。

### `(名字.30)`：边界上的任意角度

九个方位词只覆盖四个方向与四个角：TikZ 的节点还能问"第 10 度那个点"，就是从这个中心朝那个
角度射一条线、取它离开边界的地方（`pgfcorepoints.code.tex:972` `\pgfpointborderrectangle`）。
我们已经有 `border_dir`（路径裁边用的那个），所以角度方位就是它加一条射线：矩形按"先碰到哪
条边"，圆落在弧上，与 `(a)` 当端点时停的地方是同一处。

角度在**形状自己的坐标系**里读（`u`、`v` 是它自己的半轴），所以转过 90° 的盒子 `(.0)` 指向
它的东——和 `north` 跟着转是同一条规矩。裸点没有边界，`(a.30)` 报"是一个点，没有方位"，
和 `(a.north)` 一样。

### 相对坐标在一条路径里，`foreach` 不做

`++` 与 `+` 收了（`HELIXLANG.md` §2.2），但只在一条路径里：`line` 的一条折线、`curve` 的
四个点、`bend` 的终点、`edges` 的一臂。TikZ 需要"当前点"这个隐式状态，是因为一条 `\draw`
里可以有几个子路径，`+` 与 `++` 才差在"要不要更新它"。这里一条 `line` 就是一条路径，
状态活不过分号，编译期折成绝对坐标之后 IR 里没有它，"图是数据"没有被破坏。

换来的限制是 `[relative]` 那种跨语句的作用域不收：要接着上一段走，就把它写成同一条 `line`
的一个点。

### `turn`：读的是位置，所以它是一个坐标写法

TikZ 的 `([turn]-45:1cm)` 是坐标上的一个选项（`/tikz/turn`，`pgfmanual-en-tikz-coordinates.tex:971`），
它在局部把原点挪到上一个点、把 x 轴转到那一截的切向上，再照常读极坐标。这一手在 TikZ 里成立，
因为坐标是**在路径里**读的，"上一个点"就是解析器手里那个当前位置。

这里的坐标是表达式：`(a -| b)` 只问两点的数字，写在哪里都一样。`turn` 问的是路径，不是名字：
"刚走过那一截朝哪"。两件事只能放在一起——要么给它一个名字（`(turn 路径名)`，等于问一条路径
末端的切向），要么让它读位置。取后者，因为手册的用法就是位置：`-- ([turn]-30:1cm)` 后面
没有名字可给，作者也没打算给。

于是它只写在 `line` 的坐标位置，第二个点之后才有位置与朝向；`curve`、`bend` 的一条语句自己
就是一截曲线，写在那里等于问"这一截的切向"，没有答案。跨语句接曲线的切向要每种语句各自报
告自己的切向（`[turn]` 接在 `to [bend left]` 后面），那是另一件事，在「刻意不跟」里。

一处次序是 load-bearing：方向在**语句自己的坐标系**里取，步子也在那里转。组的 `rotate=`
把这一截与这一步一起转过去，所以取世界坐标里的方向再去转世界坐标里的步子，会把那个角加两
遍：转过 90° 的组里一段"向右"的线，`turn 0:20` 仍沿着它走——在纸上那是向上，不是再歪 90°。

TikZ 的另一半自由代价更大：一句 `\draw` 可以有多个子路径（`(0,0)--(2,0) (0,1)--(2,1)`，
`pgfmanual-en-tikz-paths.tex:191`），`draw` 把它们一起描边，`fill` 按一个整体算绕数。这里的
图元是一条路径、一次描边、一块区域；断开就写两句，相接处因此是端点而不是拐角，填充时也
各算各的绕数。手册 155 页那幅两个"^"，在这里靠写几句来画（`docs/topics/paths.md`）。

`foreach` 是一门编程语言里的循环（`pgfmanual-en-pgffor.tex:11-80`），会带来展开期的边界
（次数、嵌套、作用域、循环里定义名字、错误行号）。重复交给序列与 `each`；需要"重复装饰"
时加数据原语（`grid` 是第一例），不加控制流。

### 坐标的选项只收位移

TikZ 把坐标括号里那对方括号交给一套完整的选项：`shift`、`scale`、`rotate`、颜色、样式
（`pgfmanual-en-tikz-coordinates.tex:66-76` 只说 "transformation options"，实际什么都收）。

这里只认三个键，都是位移：`shift=` 收一对数或极坐标，`xshift=` / `yshift=` 各收一个数。
`shift` 是其中唯一一个不改变"一个数是什么意思"的选项——它把坐标挪一段，`(5, 5)` 仍然是
"往右 5、往上 5"。`scale=2` 会让同一个 `(5, 5)` 变成 `(10, 10)`：`group scale=` 是整组的事，
边界看得见，一句语句中间冒出一个 `[scale=2]` 则要倒着算。颜色、样式也一样，它们是语句的键，
散在坐标前会让"这句话的墨"分成几处。

位移只从数上量。`[shift=(a)]` 是一处位置，不是一段位移：一段位移要有方向与长度，名字给的是
位置。组转过时它跟着转，因为它与 `++` 的步子读的是同一个坐标系；`++` 的括号里也能写，
因为 `++` 读的就是 `coord()`。

## 盒子与形状

### 三种写法，按"手里有什么"分

| 手里有 | 写法 |
| --- | --- |
| 两个角 | `rect (角) (角) …` |
| 尺寸与一个点 | `rect (点) size=(宽, 高) [anchor=方位] …` |
| 一列要围住的东西 | `rect fit (…) [pad=数] …` |

`anchor=` 指"盒子的哪个方位落在这个点上"，取值是九个方位名，默认 `center`。`anchor=west`
读作"盒子从这点往右长"。三种写法互斥，同时写两句就报错并给出"那你想写哪一种"，不猜。
`size=56` 与 `size=(56, 56)` 同义；宽或高为负报错（`-40` 不是尺寸，是把两条边对调）。

方向键 `right=24 of a` 不做：TikZ 写它是因为节点位置只能从别的节点算——它没有坐标可写。
我们有坐标，`rect (a.east + (24, 0)) size=(160, 56) anchor=west` 是同一句话，而且不用引入
"默认距离是多少"。**能力对齐，语法不抄。**

`size=` 可以写在 `style=` 里，所以**收集期也要认样式作用域**：收集期跑在写出期之前，若不压一个
作用域栈，`key_in` 顺着 `style=` 找不到定义，命名盒子就会按"没有尺寸"量，而它画出来有尺寸——
`(名字, t)` 与 `fit` 都会跟着错。同一条也修好了 `line … style=x` 里 `x` 带 `corner=` 时
`(名字, t)` 落在尖角折线上的旧错。

### `fit` 取四个角，不取四个方位锚点

TikZ 的 `fit` 取 `east`/`west`/`north`/`south` 四个锚点（`pgfmanual-en-library-fit.tex:57`）。
转过 30° 的盒子，这四个锚点在四条边的中点上，它们的包围盒**切掉两个角**——框压在形状上。
这里取 `center ± u ± v` 的四个角，框永远盖住，代价是转过的形状外面多出一点空隙。
宁可多，不可少：框压住形状是错，框宽两像素只是松。

`fit` 围的是点与形状，不收路径：一条 `line … name=elbow` 是路径不是形状，报"是一条线，
没有外框"。路径的包围盒等第一张真要它的图。

### 长度有三个家族

**几何**（随 `scale` 缩）：坐标、`circle r`、`wedge inner/outer`、`grid step`。
**墨**（不随 `scale` 缩）：`width`、`dash`、`size`（字号）、`corner`、`pad`、`inset`。
字是排出来的，不是画出来的；一张图里字比别处大，只可能是因为作者写了 `size=`。

`pad` 可负（TikZ 的 `inner sep=-2pt` 就在例子里），收到把框翻过来（宽或高变成负）就报错。

`group scale=0` 报错：`unapply` 要除以 `s`，而 `scale=0` 本来也把所有点乘成同一个点，输出的图
是空的。写完不报的那个零，是最难查的零。

### 形状由字撑开

`circle` / `rect` / `ellipse` 装 `text=` 或 `math=` 时，框按字撑，算法与 PGF 同源
（`pgfmoduleshapes.code.tex:1187-1250`、`pgflibraryshapes.geometric.code.tex:12-75`）：

- 矩形：`宽 = 字宽 + 2·inset`，`高 = ascent + descent + 2·inset`，各与 `min` 取大。
- 圆：`r = hypot(宽/2 + inset, 高/2 + inset)`，与 `min/2` 取大。**半对角线**，不是半条边，
  宽字才不会被圆切掉角。`circle fit` 也是它。
- 椭圆：两条半轴各取 `√2 ×(宽/2)`，与 `min/2` 取大。**两条半轴各乘 `√2`**，字框的四个角
  落在曲线上（下一节「椭圆」）。

字画在框正中（`push_node` 一处算，`Item::Text` 与 `Item::Math` 各走一次）。

### 三处故意的偏差

- **`size=` / `r=` 是精确的，不是下限。** TikZ 的 node frame 是 `max(字 + inner sep,
  minimum size)`，写死 `minimum size` 之后字更大，框还会长大。我们不这么做：写出来就是那个
  尺寸，字放不下就报错，并报出差多少。理由是"这个盒子多大"在图上只能有一个答案；要下限写
  `min=`。  (第 04 篇量出来之后改了主意：那张图的框宽是从 PDF 上量的，写死比"字撑开"更准。)

**渐变写在 `fill=` 里，不另开两个键。** TikZ 用 `top color=` 与 `bottom color=` 两个键说
shading，我们写 `fill=上..下`：`fill` 本来就在答"这个面怎么上色"，再加两个只在它成立时才有
意义的键，等于把一句话拆成三句。IR 里 `Style.fill` 因此是 `Option<Paint>`（平涂 / 渐变），
不是 `Option<Rgba>`——平涂成了特例，而不是另一种东西。两端都得是颜色：一头 `none` 的渐变不是
"更淡"，是没答完，报错。

方向是同一层漆的第三个事实，所以 `angle` 在 `Paint::Shade` 里，`shadeangle=` 落在它上面：
`fill=` 说"怎么上色"，`shadeangle=` 说"朝哪边"，两个键都在答同一个面的问题，而平涂不写它。
TikZ 的 `shading angle` 也是"转渐变不转形状"（`pgfmanual-en-tikz-actions.tex:988`）。数按
SVG 的框算：方向是 `(sin θ, cos θ)`，梯度轴穿过框心、长度取单位方框在这个方向的跨度
`|sin θ| + |cos θ|`，所以零度是 `(0.5, 0)→(0.5, 1)`、90° 是 `(0, 0.5)→(1, 0.5)`、45° 从
一个角到对角。SVG 的 `objectBoundingBox` 会把渐变拉成框的长宽比，宽高不等的框上斜着的方向
因此不是纸上那个角——TikZ 把渐变铺满外接矩形，同一个变形。
- **字撑开的形状不收 `scale=`。** 框是几何、字是排版；`group scale=2` 会把框放大而字不动，
  字就顶出去了。TikZ 是"忽略"，我们是一条报错——忽略等于让人以为框缩了。
- **`curve` 的端点朝相邻控制点裁，`bend` 按自己的去向裁**（下一节）。

### 路径裁到形状边界

`line (a) (b)` 的两端停在两个盒子的边上，不是中心——TikZ 的 `\pgfpointshapeborder`，画出来是
"两个盒子接起来"。

裁的是"光秃的形状名"，不裁三种：`(a.west)`（写了方位，是作者点的位置）、中间坐标（TikZ
在那里算两个边界点、中间插一个 move-to，`pgfmanual-en-tikz-coordinates.tex:437`；这里还没有，
`trim_ends` 只裁两端）、形状自己的坐标位（`circle (w1) r=3` 是在说圆心，不是连接）。

**`bend` 按它自己的方向裁，不按弦。** PGF 算 `bend left=45` 分两步
（`tikzlibrarytopaths.code.tex:252-345`）：两端各落在"弦转过弯角"的射线上（`out = angle`、
`in = 180° − angle`），控制点离两端各 `0.3915 × 两端距离`，角度还是那两个。弦 45°、弯角 45°
时终点方向正好 `45+135=180°`——圆的正西，弧在那里水平。这就是手册里"箭头指到水平直径"的
来源；按弦裁的版本，箭头会斜着扎进圆的左下角。

`bend` 的键因此从 `lift=` 换成 `angle=`（默认 30，即 `\def\tikz@to@bend{30}`），`curve` 不用
改——它一直朝相邻控制点裁，那正是 TikZ 对显式 `.. controls ..` 的做法。

**两个角拆开是后面的事。** `out=` 管起点那个控制点，`in=` 管终点的，两个都从弦量、正数朝
行进方向的左边；`angle=A` 收成 `out=A in=180−A` 的写法，所以老的句子一字不改。
`looseness=` 乘 `0.3915 × 两端距离`，与 TikZ 同名同义（`pgfmanual-en-library-edges.tex:170`）：
它让 `out` 与 `in` 相差 90° 时正好是一段四分之一圆（`:186`）。一处不同：TikZ 的 `out` / `in`
默认是**绝对角**，写了 `relative` 才从弦量（`tikzlibrarytopaths.code.tex:55`）；这里没有全局
选项层，一律从弦量，也就没有那个开关。

**两端各乘各的，另有一个下限。** PGF 把"控制点离端点多远"算一次，再分别乘两端的松紧
（`tikzlibrarytopaths.code.tex:204-205`）：`out looseness=` 只乘起点那一臂，`in looseness=`
只乘终点那一臂，`looseness=` 是两个共同值，单独的键写在它上面。`min distance=` 是下限，在
乘法**之后**才夹（`:207-220`）：它管的是"弯至少有多深"，不是"松紧至少是几"，所以一个
`looseness=0.1` 的贝塞尔配上 `mindist` 会从几乎直线变成一段弓。三个键都没乘进 `width`，
它们说的是几何，与线宽无关。

### 椭圆：同一个盒子，换一条曲线

TikZ 的 `ellipse` 有两层：`ellipse (2cm and 1cm)` 是路径算子，写两条半轴；
`shapes.geometric` 里的 `ellipse` 是节点形状，写 `minimum width` / `minimum height` 与
`inner sep`，大小由字撑（`pgflibraryshapes.geometric.code.tex:12`）。CeTZ 没有 `ellipse`
这个名字，椭圆是 `circle` 收一对半径（`src/draw/shapes.typ:56`），形状不装字，字是另一条
`content`。

这一门语言没有节点，只有"知道一个盒子的路径"，所以 `ellipse` 与 `rect` 是同一条语句的两种
画法：同一个 `size=`、同一个 `anchor=`、同一种字撑开、同一个 `fit`，只把盒子的四边换成
内接的曲线。名字取 TikZ 的，尺寸取节点的（直径），两处都有来路：

| | TikZ | CeTZ | 这里 |
| --- | --- | --- | --- |
| 名字 | 路径算子与节点形状都叫 `ellipse` | 没有，`circle` 收一对半径 | `ellipse` 语句 |
| 尺寸 | 路径写半轴，节点写 `minimum width/height` | 写半轴 | `size=(宽, 高)`，直径，同节点 |
| 字撑开 | 半轴乘 `√2` | 形状不装字 | 同 PGF |
| 角上的方位 | `0.707107 ×` 半轴 | 纸上的 45° 射线 | 同 PGF |
| 任意角度 | `\pgfpointborderellipse` | 射线与路径求交 | 同两家 |

`size=` 是直径，因为这条语句与 `rect` 一样是一个装字的形状，PGF 的节点问的也是"这个形状占
多大地方"，`minimum width` 与 `minimum height` 都是全长。半轴是这个盒子的一半。

三条后果：

- **没有两个角的写法。** `rect (a) (b)` 的两个点是盒子的对角；椭圆没有角可以指，所以
  `ellipse (a) (b)` 报"椭圆没有两个角"，要尺寸就写 `size=` 或让它围住东西。
- **字撑开时半轴乘 `√2`。** PGF 的椭圆不是"字框"，是"四角落在曲线上的椭圆"：两条半轴各取
  `√2 ×(字宽/2 + inner sep)`（`pgflibraryshapes.geometric.code.tex:39-40`），字框的四个角
  正好在曲线上。圆只有一条半径，要同时够到四个角，所以取半对角线
  （`√(w²+h²)/2`）；椭圆有两条半轴，各乘 `√2` 就够到同样的四个角。能调的轴数不同，
  两条规则也就不同。写死 `size=` 时判的是同一件事：字框的四个角在不在曲线里。
- **方位在曲线上。** 边上的四个词是半轴的端点，`(e.east)` 是 `(cx + rx, cy)`；角上的四个词
  是朝外接盒那个角的射线，落在曲线上的地方是 `0.707107 ×` 半轴（`pgfmoduleshapes.code.tex`
  `:1286`、`pgflibraryshapes.geometric.code.tex:148`）。`(e.45)` 量的是另一条射线：纸上的
  45°，解 `α² + β² = 1`，两个分量都是 `rx·ry / √(rx² + ry²)`。两者在圆上重合，在压扁的
  椭圆上分开，PGF 也把它们分开；CeTZ 把 `north-east` 当成 45°，于是那个词在两家给出两个
  点，这里取 PGF 的。`Shape` 因此是三条边，不是"圆与盒子"两种：盒子取
  `max(|α|, |β|) = 1`，圆与椭圆取 `α² + β² = 1`，只是圆多一个半径可问。
- **`anchor=` 与 `(名字.方位)` 是同一个点。** 两个读者共用一张表（`Shape::anchor`），
  `ellipse … anchor=north_east` 于是把曲线上的东北点放在写的坐标上，不是把盒角放上去。

`meet` 仍然只收圆：椭圆没有单一的半径，两个闭式解（圆与圆、圆与线）都用不上它。转进
`group rotate=` 的椭圆是四段三次贝塞尔，不是 `<ellipse>`——SVG 的椭圆标签不能转，同 `rect`
在转过之后变成闭合路径。

### 形状自己转：轴是它站的那个点

TikZ 的 node 能带变换：`\node[rotate=20] {…}` 把边、方位词与字一起转过去
（`pgfmanual-en-tikz-shapes.tex:1776-1806`），手册 142 页那张综合图里三个形状各转了一角。
这里是形状语句上的 `rotate=`，与 `text` 的 `rotate=` 同名同义（度、逆时针为正），转的是
形状自己。

两件事要先定：绕哪儿转，字要不要转。

**轴是形状写下的那个点。** `size=` 与字撑开的写法都有一个写下的坐标，`anchor=` 说的那一边
就落在它上面，盒子绕它转：`rect (50, 50) size=(100, 40) anchor=west rotate=30` 仍钉在
`(50, 50)`，长边转出去 30°。两个角的盒子与 `fit` 的框没有这个点，绕自己的中心转。TikZ 的
`rotate` 是路径选项，绕坐标系原点转（`\draw[rotate=20] (0,0) rectangle (1,1)`）；一个语句
在这里没有自己的原点，照抄会让 (400, 300) 上一个盒子转到页面外去。

**字跟着转。** TikZ 的 node 变换管字，手册那张图里 `An ellipse` 与两行 `A rectangle` 都斜着
排；"只转边、不动字"是另一个键 `shape border rotate`（`pgfmanual-en-tikz-shapes.tex:690-700`），
那是给形状的边框单开的一个口子，这里不做。所以 `rotate=` 落在 `Item::Text.rotate` 上，与
`text` 语句的 `rotate=` 走同一条路。

**转过之后是一条闭合路径。** SVG 的 `<rect>` 与 `<ellipse>` 都没有 rotation，与
`group rotate=` 底下一样按角出路径。`Shape` 里存的 `u` / `v` 是转过的向量，所以方位词、
`(名字.角度)` 与"连线停在边界上"全都跟着转，不需要第二套算法。

**`circle` 不收它。** 圆转过去还是同一个圆，锚点也不该跟着走——`(c.east)` 说的是页面上的
东边。要转的是字，字另写一条 `text … rotate=`。这与 `corner=` 写在椭圆上报"椭圆没有角"
是同一类：这个键在那条语句上没有意思，就说没有意思，不静默收下。

### `corner=` 是内缩量

键名照 TikZ 的 `rounded corners`，值是 **inset**——"how big the corner is"
（`pgfmanual-en-tikz-paths.tex:385`），低层 `\pgfsetcornersarced` 记的也是内缩量
（`pgfcorepathconstruct.code.tex:64`），不是弧半径。

几何照抄：`P0` 沿来路退 `d`、`P3` 沿去路进 `d`，`C1 = P0 + 0.5522847·(顶点−P0)`、`C2` 同式
（`pgfcorepathprocessing.code.tex:396-416`）。直角时这是半径 `d` 的四分之一圆；非直角时它是
一条两端切于线段、控制点朝顶点的贝塞尔，**不是圆弧**——TikZ 自己说那种情形 "still round,
but not as nice"。

也可以让它变成正圆弧（切点仍距顶点 `d`，半径 `d / tan(θ/2)`），但那样 `corner=8` 在 60° 的角
上成了半径 13.9 的圆，这个数就不再是"切掉多少"。两边只能选一个：**选"`corner` 永远是内缩量"**。

- 不随 `scale` 缩（手册：inset "is not scaled"）。
- 超短段报错（`d_left + d_right ≤ 段长`），带顶点坐标、段长与两个 `d`。TikZ 在这里不报，
  只提醒 "may cause inadvertent effects"。
- 闭合折线的第一个顶点也是角；代价是起点被挪到切点，写出端的 `M` 落在切点上，不落在顶点上。
- 轴对齐的 `rect` 仍走 `<rect rx>`（SVG 的真圆弧，精确），只有转过的 `rect` 走贝塞尔。

### 一个角一个数：一列数代替中途开关

TikZ 的第二种用法是在路径中间开关：`[rounded corners=10pt] -- … -- [sharp corners] -- …
[rounded corners=5pt] -- cycle`（`pgfmanual-en-tikz-paths.tex:406-411`），于是同一条折线
一半圆一半尖、每个角一个数。开关挂在两个点之间，而这里的一条语句就是整条路径，选项在语句
里没有位置可站。

同一个图形写成列表：`corner=(10, 0, 5)`，第 n 个数是路径第 n 次经过的角，`0` 就是 TikZ 在
那里的 `sharp corners`——顶点留在折线上，不补一段零长曲线。列表的长度是路径的事：开口折线
的两端不是角，四个点两个数，闭合的四个点四个数；对不上就报错，不按前几个数画。几何函数
因此按**顶点**收一列内缩量，端点补零，与它已经按顶点编号的分段循环对得上。

`rect` 只收一个数。它的四角按构造一样，会不一样的是"一个盒子"，那就不是盒子了；四角不同的
形状写成闭合的四点 `line`，与 `rect` 转过之后走的那条路是同一条。

### 端头与折角：各三个值，折角还有一个写死的上限

`cap=` 照 TikZ 的 `line cap`：`butt` 停在端点上，`rect` 与 `round` 各探出半个线宽，一个
方角一个半圆，初始 `butt`（`pgfmanual-en-tikz-actions.tex:276`）。词用 TikZ 的，落笔时才
换成 SVG 的 `square`：两个名字说的是同一件事，而 `rect` 在这门语言里已经是一个语句。

`join=` 照 TikZ 的 `line join`，三个值 `miter` / `round` / `bevel`，初始 miter
（`pgfmanual-en-tikz-actions.tex:294-296`）。TikZ 把它当路径中间的一次状态切换，这里当语句
上的键：一条语句一个值，与 `corner=` 同一种挂法。

两个键都在拐角上，动的地方不同。`corner=` 换路径：顶点沿两条边各退一段，填色与描边都走
新路径，几何真的变了。`join=` 不碰路径，只决定描边的外沿怎么连，所以 `rect (…) join=round`
是方盒子、圆外角，`rect (…) corner=8` 是圆盒子。TikZ 那边也是一样：`rounded corners` 进
路径构造，`line join` 进图形状态。

上限也可以改。尖的倍数 `1 / sin(半角)` 超过它就从 miter 改画 bevel；TikZ 的 `miter limit`
初始 10，SVG 的默认是 4，同一个尖在两处一个留着、一个切平。SVG 量的是同一个比值，所以数
可以照抄，`miterlimit=` 就是它。SVG 自己的下限是 1，更小的数那边夹到 1，这里报错而不装作
一样。默认取 10，每条 miter 描边都把这个数写出来（`systemlayer/pgfsys-dvisvgm.def:30` 也
这么写）；手册那半张图要 25，写 `miterlimit=25`。`join=round` 与 `join=bevel` 上没有尖可切，
在那两种接头上写它报错。

### 双线是同一路径画两遍

`double=` 的语义照 TikZ：不是两条路径，是同一条画两次——先按 `2 × width + 芯宽` 的全宽描
`stroke=`，再按芯宽在中间描 `double=` 的颜色（`pgfmanual-en-tikz-actions.tex:515-538`）。
`put` 在写出端做的正是这件事，所以 `circle`、`rect`、转角、虚线、端头都不必各写一遍。

两处要定的：

- **填充只跟第一遍**。`double` 说的是描边，第二遍是一笔描，没有面。`fill=` 与 `stroke=`
  同时写时，面跟着第一遍下；第二遍写 `fill="none"`。
- **芯宽是一个键 `core=`**。TikZ 的 `double distance` 数的不是两条线之间的空，而是画第二遍
  时那条芯的厚度：第一遍是 `2 × width + 这个数`，边框因此永远是各一个线宽
  （`pgfmanual-en-tikz-actions.tex:552`）。照这个意义叫 `core=`，比照抄原名叫得清在调什么。
  不写时它等于 `width`，整条三倍宽，与上一版每一张图都一样。没有 `double=` 时写它报错：
  没有芯可调，改了宽度也不会有东西变细。
- **同一个厚度有第二种数法 `centers=`**。TikZ 的 `double distance between line centers`
  数的不是芯，是两条线的中心之间（`:563`）：那个距离装着一道边框与整个芯，所以芯厚是它
  减一个线宽，第一遍 `2 × width + 芯` 正好等于手册写的 `width + distance`。它和 `core=`
  是同一个量的一对镜像，两个一起写是矛盾而不是"后写的赢"，报错。它量到 `width`，所以
  读它要排在这句的 `width=` 之后——两个键在 `apply_style_keys` 里的次序因此不是随意的。
  中心距不比线宽大时芯厚为零或负，报错并说出减剩多少。

### 数圈：一个带值的键，不是一个开关

`fillrule=` 的两个值与 TikZ 同义，只是 TikZ 把它写成两个不带值的开关——`nonzero rule`
（`:762`）与 `even odd rule`（`:804`）。收成一个带值的键，是因为这一层每个键都只占一个词，
`evenodd` 单写出来什么也不说明，而 `fillrule=evenodd` 说清了它是"面的规则"取哪个值。

规则本身照 SVG 的 `fill-rule`：默认 `nonzero`，与 TikZ 的默认相同，所以不写的时候两边一致。
能分辨两者的只有一条自己穿过自己的路径；手册演示它用的是"一条路径里一个矩形加一个圆"，
那要两段子路径，一条语句装不下，所以 `paths.md` 那张卡改用自穿的五角星，同一个规则。

## 名字与路径

### 两张表

`names` 放"一个地方"（点、形状），`paths` 放"一条可以走的线"。点与路径不共用名字空间：
`point x` 与 `line … name=x` 可以并存，`(x)` 取点、`(x, 0.5)` 取路径。

TikZ 里也是两张：点与形状本来就是一张表（`\coordinate` 建的是一个 shape，类型叫
`coordinate`，所有名字写进 `pgf@sh@ns@名字`，`pgfmoduleshapes.code.tex:69`、`:329`、`:847`），
真正分开的是路径名。所以两张表不改。

**重名报错，这一点不照抄 TikZ。** TikZ 的 `\xdef` 直接覆盖，前一个名字悄悄消失（`:69` 没有
检查）——那正是"改错一个名字只能靠眼睛找"，与"不静默降级"相反。

形状的名字标的是方位，不是一条可走的路：`(frame.north)` 取九个点之一，`(frame)` 是
`(frame.center)`；`(frame, 0.5)` 报"`frame` 是一个形状，只有方位，没有端点与参数"。

### 闭合的 `line` 也能命名

`t` 从写下的第一个点起、沿书写方向按周长量，`(l, 0)` 与 `(l, 1)` 落在同一点。这不是特例，
是 `at` 对闭合路径的定义：`length` 把收口边算进去，`at` 处理"剩余弧长落在收口边上"与
"`t = 1` 直接回起点"。

TikZ 那边有三种"名字"，没有一种要求路径是开口的：

| key | 名字给谁 | 闭合路径 |
| --- | --- | --- |
| `name=` | `node` 与 `coordinate` 的真名；写在**路径**上时只挂一个 hyperlink 目标，不存几何 | 写得下，没有几何 |
| `name path=` / `name path global=` | 构造完成后的路径，存进 `\tikz@intersect@namedpaths` 供求交 | 可以。手册讲 `intersections` 的第一个例子就是椭圆与矩形求交 |
| `save path=\macro` / `use path=\macro` | 把软路径存进一个 TeX 宏，随时恢复 | 可以，内置 |

而"沿路径取点"在 TikZ 里根本不靠名字，靠 `pos=` 与 `decorations.markings` 的 `at position`：
`cycle` 被读成"回起点的 `--`"（`pgfmanual-en-tikz-paths.tex:242`），所以 `pos=0.5` 挂在
`cycle` 之后量的是收口边的中点；`markings` 按"a factor of the total path length"取比例，
`0` 与 `1` 在环上是同一点，负值从末端数。

**名字要的是起点、方向与长度，不是端点。** 这与"闭合的形状画不了箭头"是两件事：箭头得有一个
能指的方向，闭合后没有；走路只要知道从哪出发、往哪走、走多远。当初把两句话写成一句，于是
闭合的 `line` 白禁了一阵子。`wedge` 仍不收名字，它的理由是"方位说不清一块扇形包住哪块"，
与端点无关。

### 裁切是组的一件事，不是一句状态

TikZ 的 `\clip (0,0) rectangle (2,1);` 是一句写进状态的路径，作用到它后面、同一层作用域里的
每一条语句——TikZ 有一串这样的状态（当前变换、当前墨、当前裁剪），因为它的语句是一条条往
同一个 picture 里画的。这里没有那种状态：一条语句交出图元，图元交出整张图，前后两条语句
之间没有任何东西可以"写在中间"。

所以裁切说在**两个语句之间唯一存在的边界**上，那就是组：`group clip=洞 { … }`。裁到哪里，
看那对花括号，而不是看某一句在文件里排第几行。写成一个键还有第二个好处：IR 里它是**一件**
东西（`Item::Clip`），不是每件图元身上的一份重复状态。

区域是**一个名字**，不是另一段路径语法。名字已经有两张表（点与形状、路径），裁剪区要的正是
"那块面"，所以 `clip=` 到那两张表里取：形状给出盒子、圆、椭圆的几何，路径给出它自己的段。
一个面在文件里怎么写，本来就已经定了；再给 `clip=` 一套写法，同一种面会有两种说法。

三条边界因此很清楚：

1. **区域只借几何，不借墨。** 掩膜里那个元素按原样写进 `<clipPath>`——SVG 读裁切子元素的
   裸几何、忽略它的描边与填充，所以写出端一套代码管两处，区域不会与它命名的形状走样。区域
   自己的墨照常画（不要就把那句写成 `stroke=none fill=none`），这是"名字指向已经画过的东西"
   的自然结果。
2. **图的边界收在区域里。** 裁掉的部分不算可见，`Item::Clip` 的边界是里面那堆与区域这两个
   边界的交；交成空，就是这一组什么都没露出来。
3. **不安静地近似。** 盒子写成四个角（转过也准；`corner=` 的圆角不带过来，那句话说的是
   盒子画出来多圆，不是它占多大一块地方），圆写成圆（组只等比缩放，一个半径说得清），
   椭圆只有在轴还正着时才收——转过一个角的椭圆，`ellipse` 这个图元说不出来，于是报错而不是
   画歪着的一个。带圆弧的路径同理：还不会走弧就先不裁，不拿折线冒充一条弧。

## 字与排版

### 行内标记：`[字]{键=值}`

方括号里只有字，属性写在后面，是语言本来就有的 `键=值`。形状取自 Pandoc 的 bracketed span
与 djot 的 `[français]{lang=fr}`。

在这之前用的是 `[墨|字]`——那个形状是早期 wiki 的管道链接（Everything2 的 `[link|url]`），
形搬过来了意思却换了；更要紧的是全语言只有这一处把**值**裸着写：`warm` 与 `bold` 挤在同一格。
颜色在语句层叫 `color=`，行内却不叫，这是不一致。

属性写在字**后面**，不写在前面——写在前面就得再找一个"字到此为止"的记号（AsciiDoc 为此用
`[red]#字#`，嵌套时 `#` 与句号打架）。不用语句上的 `bold` / `italic` 键，因为 TikZ 那边就是
行内的：一条语句里可以一半粗一半不粗，键做不到。方括号因此可以套，没再说的那一轴跟着外面走。

### 粗体与斜体都换字面，斜体换的是一族

| | `cut=bold` | `cut=italic` |
| --- | --- | --- |
| 是什么 | 同一族在变量轴上取 700 的**另一份字面** | **另一族**：真有斜体那一份 |
| 从哪来 | `NotoSansSC-ascii-bold.ttf`，66 KB 子集 | `Arimo-ascii-italic.ttf`，12 KB 子集，与 Arial Italic 逐字同宽 |
| 宽 | 真的更宽：`Proposition I` 16 号 89.79 → 101.57（+13%） | 与正体差 0.7%：154.00 → 152.99 |
| 参与排版 | **参与**：量错，下一个颜色的起点就错 12 px | 参与，按它自己那份量 |

粗体必须有一份真字面，因为宽度变了。斜体也一样，理由却不是宽度：CJK 族没有斜体面，让它们
斜下来只能靠渲染端合成，而渲染端各行其是——浏览器合一个假斜体，resvg 与 krilla 让这一段
立正。同一份 `.hxs` 出两张图，比字形像不像更要紧。

第一版选的是斜切，理由是"另找一族会变成混排，一句中文夹一句英文时更不像原图"。这条错了两次。
歪不是斜体：真斜体换的是字形，压歪只是把它推倒。混排在中文里也不是问题：正文宋体、强调楷体
本来就是两个族，读者认的就是这个。所以照它办——`face=sans` 的斜体是 Arimo Italic，`face=serif`
的斜体是 Tinos Italic，中文落回正体那一族。两份都挑了与系统字体**逐字同宽**的孪生（Arial 与
Times New Roman，九十五个可打印字符一个不差）：量宽用的是子集文件，画的时候用的是系统里那份，
只有 advance 相同，量出来的宽才是画出来的宽。

反过来说，这也把"斜体宽度照正体量"那条旧账还了：斜体参与排版，`textLength` 与下一个颜色的
起点都按斜体自己那份算。中文仍是一字一格，不受影响。

同一套两轴也给**形状里的字**用：TikZ 在样式里写 `font=\itshape`，我们写 `cut=italic`（第 04 篇
的非终结符就是斜的）。一个词表、一套量法——"这段字是什么切面"与"这段字从哪来"无关，所以
行内标记与形状的键共用一个 `Cut`。

字面本身是另一根轴，`face=sans|mono|serif`。TikZ 的一个 `font=` 同时说了两件事（哪一族、
哪种切面），我们拆成两个键，因为它们各自都有人要：`\ttfamily` 只换族、`\itshape` 只换切面。
衬线是本族之外的**第二份字面**（Noto Serif SC 的子集），有真的进格宽度，所以它参与量宽——
这与粗体必须有一份真字面是同一条理由。斜体的衬线（Tinos Italic）比宋体那一族窄得多，
`unsigned integer` 从 103.25 落到 86.32：Times 的字母本来就窄，这是换了族，不是换了刻度。

### `bg=` 是一个键，不是一条 `rect`

三条路都试过：手写 `rect`（位置要按字宽反推，七个刻度十四条语句）、让网格躲开数字（等于把
"网格"说两遍）、`bg=`（编译期在字之前插一块同色矩形，尺寸取墨盒加 `inset`）。选第三条：
不新图元、不改 IR、不改写出端。

选键的理由与 `width=` 选键一样：**它是"这一行字怎么画"的一部分**，不是第二件事。TikZ 也是
这么归的——`fill=white` 属于 node，不属于它底下的路径。

三条边界：框是轴对齐的，转过的字不能要（`rotate=` / `sloped=` / `group rotate=` 与 `bg=`
同写报错）；`inset` 不随 `scale` 缩；一块底只盖住它底下那一个图元。叫 `inset=` 不叫 `pad=`，
因为 `text` 上的 `pad=` 已经是"整数补零"（`pad=2` 把 `1` 写成 `01`）。

### 多段字的宽度写进 SVG

一行几段不同颜色的字，在渲染端没有那份字体时会互相压住。三层原因：

1. 段首尾的空格被渲染端吃掉（`xml:space="preserve"` 在 Blink 里对行首就不生效）。所以段按墨
   裁齐，空格由 `x +=` 走掉。
2. 每段的起点不在整像素上，一段从 513.76 起，二十个字母各自取整，整段会宽出八像素。起点取整。
3. 量出来的宽只在有那份字体时成立，换一份能差 6%。所以每段把宽度写进 SVG：
   `textLength="132.62" lengthAdjust="spacing"`。宽度由文件说，字体由渲染端挑；字距微调，
   字形不动。

只有"后面还跟着一段"的段才写 `textLength`；一段字单独站着时，它多宽是它自己的事。`None` 的段
在 SVG 里一个字节不变，所以 `figures/` 的金样不动。

### `row` 是一条语句，不是给 `text` 加键

一句话里夹一个公式，比如"半径 `r` 的圆面积是 `πr²`"，是四段：正文、公式、正文、公式。写成四条
`text` / `math` 要多给三个坐标，而那三个坐标取决于前一段多宽——宽度是排版的结果，作者算不出来。
所以整行写成一条语句：`row (x, y) size=… gap=… { "…" ; math "…" ; … }`。

三个决定跟着来：

1. **整行一套键。** 字号、颜色、间距属于这一行，不属于某一格；TikZ 的 `matrix` 也是这么想的
   （`row sep` / `column sep` 在 `\matrix` 上，不在格子上）。
2. **公式按行内排。** 行内与独立的区别在盒子里面（`\frac` 降一级、`\sum` 的上下限挂到右边），
   一行里夹的式子要的是行内那种。独立排法已经是 `math` 语句。
3. **没有新的 IR 变体。** 一条 `row` 发出的是若干个 `Item::Text` 与 `Item::Math`，与手写那几条
   一模一样：写出端、读回端、`bounds` 都不必知道"它们本来是一行"。`textLength` 的规则照旧
   用在每一段上，只是这一次"后面还跟着一段"由 `row` 自己知道。

整行落在一条基线上：公式的盒子带 ascent 与 descent，按盒子中心对齐会让 `\frac` 与 `\sqrt` 各
自沉下去一点，一行字就高低不齐。

空白也按距离处理。一段末尾的空格是这一段的位移，不是字，这与多段字的规则是同一条：`"半径 "`
的那个空格把下一段推远一个空格的宽度，`gap` 再加在外面。

### 公式不包在嵌套 `<svg>` 里

### 公式不包在嵌套 `<svg>` 里

一个 `Item::Math` 曾经写出一个嵌套的 `<svg x=… y=… width=… height=… viewBox=…>`。浏览器能显示，
但只认单层 SVG 的消费方会丢掉这层内容，教程导 PNG 时踩过；而且嵌套 viewport 默认
`overflow:hidden`，公式的斜体出挑是被裁掉的。现在是一条 `<g transform="translate(…)">`。

尺寸从 `viewBox` 读，不从 `width` / `height` 属性读：我们自己的 `fmt` 只留两位小数，按属性算会
凭空引入 4e-5 的缩放——旧的嵌套 `<svg>` 实际上已经把每个公式缩了这么多。`Fragment` 的
`width` / `height` 与 `viewBox` 同源（`src/math.rs:237-240`），比例恒为 1，所以没有 `scale`，
"取 `min` 再居中"那个分支跑不到，删了。

公式片段里没有 `id` / `<defs>` / `<style>`（`tests/golden` 审过），所以不需要前缀；这条在测试里
锁住（"输出里没有 `id=\"`"），否则 ratex 升级换了输出没人发现。

## 数据与重复

### 图是数据不是程序，所以读表在调用方

`compile(source)` 是**纯函数**：同样的字节进，同样的 IR 出。让 `compile` 读文件，这个签名就得
带上"工作目录"或一个文件回调，逐字节比对也不再只依赖源码。所以不在文件里写 `data "a.tsv";`。

读表是调用方的事：`hxs --data a.tsv` 把表变成 `Vars`，再交给 `compile_with`；下游应用做同一件
事。库一行不用改。

### 一张表

- **TSV**，第一行表头。文本列里逗号太常见，CSV 于是必须带引号规则与转义（RFC 4180 的一整套）；
  TSV 里 tab 几乎不出现。代价：Excel 默认存 CSV，要另存一次。
- **类型按整列判，不按格判。** 一列每格都能读成 `f64` 就是数值列，否则是文本列。
- **数值列里的空报错**，不补 0（会把"这里没有数据"画成"这里掉到 0"），也不整列退成文本
  （错误会跑到二十行之外）。
- **表名取文件名**，去掉扩展名。不是合法标识符就整张表都不收，不加 `--name`、不自动改名——
  一个只在出错时才有用的键，等它真被需要再说。
- **可重复**，`--data a.tsv --data b.tsv`；两张表算出同一个名字报错，不覆盖。
- 一行里的几个量属于同一个数据点，所以绑成 `Var::Records`，不绑成平行的几列——平行列等于让
  每个引用点自己保证"两列对齐"，错开一行图照样画得出来。

### `points()` 与 `each`

`line` 要一串点，而表是一条记录列，中间这一步不能靠引用语法补（`line $t:pos` 是一个数）。
`points( $coverage, pos, depth )` 只做这一次转换，产出一条 `Var::Polyline`。为什么不是
`line ( $t:pos, $t:depth )`：那会把"一行一个点"和"一条线"混在一起，`(…)` 是一个坐标位，
里面放不下一列。

`Var::Polyline` 必须是**新的变量种类**，不能复用"点的列"——那条规则的意思是"一条语句里出现
序列就复制成 N 条"，一列 200 个点会变成 200 条零长度的折线。

`each` 开了"控制流不做"的一个窄口子，但两条理由没有一条被推翻，只是承认"**这份列表本来就在
文件里**"也是重复的一种：值可以是数或字符串，没有条件、没有累积、不能嵌套，一次展开就没。
它在文本层做（与 `let` 同层），编译器看到的是展开后的句子；所以展开的同时记一张行表，诊断
再 `remap` 回作者写的那一行。

`edges` 是纯语法糖，解析期就展开成 `Line` / `Bend`（有 `angle=` 的一臂是弧），画出来与手写
三条逐字节相同。块头写公用的键、臂上自己的键先被读到（首个匹配），所以一臂的 `width=6` 盖过
块头的 `width=3`；没有这一条，02 那张图要把 `style=edge` 写二十八遍。

一条判据：**糖只加在"同一件事写 N 遍"上，不加在"图里有逻辑"上。**

### 曲线由数据来

不做 `plot (\x, {sin(\x)})`：坐标槽里放一个含自由变量的算式，那就是 λ，是"图是程序"的第一步。
TikZ 的 `plot file` 与 `plot function` 更远——后者要调外部 gnuplot，还要 `--shell-escape`。
采样与映射都在调用方，这门语言只负责把采样点接起来。

## 几何计算

### `grid` 的三处差异

TikZ 的 `\draw (1,1) grid (3,3)` 一条路径画完，我们用一条 `grid` 生成 N 条 `Item::Line`。
三处与它不同，都是有意：

1. **相位挂在两个角的最小值**，不是原点。TikZ 取 `ceil(min/step)·step`
   （`pgfcorepathconstruct.code.tex:1149-1156`），因为它的坐标常从原点长出来；我们的坐标是绝对
   画布，数据框的角是任意的，角点相位才能让网格贴住框。原点相位会让 70 这条框边没有线。
2. **末边不硬补。** TikZ 用 `−0.01pt` 的补偿补末线，越过 0.01pt 就丢（手册自己写着 "the last
   lines of a grid may be omitted"）。我们用 1e-3 px 容差、不缩进、不补边框。代价是：跨度不是
   step 整数倍时只有一边闭合——`(70,40)-(510,420) step=40` 竖线正好到 510，横线只到 400。
   要四边闭合就另写一条 `rect`，这条写进了规范，否则会被当成 bug 报上来。
3. **虚线各自起相。** TikZ 的网格是一条路径，dash 相位跨线连续，角上的 dash 会被切断；我们
   每条线一个图元，各自起相——虚线网格这样才整齐。

`fill=`、`arrow=`、`name=` 被拒：一组线没有面、没有单一的名字、也没有端点。

### `meet`：闭式，且只算这一段

两个圆：圆心距 `d`，公共弦离第一圆心 `(r₁²−r₂²+d²)/2d`，弓高 `√(r₁²−a²)`，两点是弦的中点
沿法向各走 `h`。圆与直线：一元二次 `|a + t·e − c|² = r²`。两条线：两段就是一对方程，
行列式 `r × s` 是它们夹角的正弦乘两个长度，相对这个量小于十万分之一就算平行（同一条边也
是零），跳过；两个参数都落在 `[0,1]` 才算。三种都是代数，没有一步采样。

**只有落在这一段上的根算数。** TikZ 的 `(B) -- (F)` 是一段路径，不是穿过 B 与 F 的整条直线，
`intersections` 也只在路径上找。所以一个交点不必写 `take=`；两个才要。

**`take=` 是方向，不是序号。** TikZ 的 `intersection-1` / `-2` 是"沿路径走一遍先遇到哪个"，
那是算出来的顺序，与作者眼里的图无关。写 `take=above`，用的是 `(名字 below 42)` 那四个词，
在语句自己的坐标系里读。不替作者挑：两个交点又没写 `take=` 就报错。

只收圆、线与线（盒子没有单一半径）。一条线可以交出多个点——折线穿另一条折线两回——所以
`take=` 对线也一样是"哪一侧"，不是"第几个"。闭合的 `line` 带收口边——`Path.closed` 只存标志
不存段，遍历 `segs` 会漏掉最后那条边。

**为什么不做通用的路径交点。** `intersections` 靠采样加二分，答案好坏取决于步长，两条路径谁
先谁后还决定编号。圆与直段有闭式解，是精确的；通用的那一套等第一张真要"曲线与曲线相交"的
图。曲线在这里是明说的不收——`edges_of` 报路径的名字，不说"没有交点"。

### `through=`：量的是"多远"

`circle (A) through=B` 的半径是两点距离。它和 `r=` 在组里不一样，因为量的是两样东西：

| 写法 | 量的是 | `group scale=3` 里 |
| --- | --- | --- |
| `r=10` | 这条语句自己的长度 | 半径 30 |
| `through=b`（`b` 在组外） | 那个点在纸上的位置 | 半径仍是 10 |

一个说"多大"，一个说"多远"，两者都是对的。

### `wave=` 的包络为什么是 `sin²`

PGF 的 snake 走固定宽度的状态，剩下的弦画直线
（`pgflibrarydecorations.pathmorphing.code.tex:162-207`）。我们画一条正弦，两端用 `sin²` 的
包络收拢：它要和 `sin` 一样在端点取零，还要在端点**斜率为零**——否则最后一个采样点仍带着
斜率，箭头顺着它就歪了。试过 `sin`：0.4mm 振幅、2mm 波长、32 个采样，最后一步歪 18°；
`sin²` 之后 3°，两端再各加 48 个采样，落到 0.1°。

三条限制，都是"说不清就不画"：只有两点的开口线；与 `corner=` 互斥；两端不在形状上裁。

### `brace` 是一条语句，不是装饰器

TikZ 的 `brace` 是 `decorations.pathreplacing` 的一个装饰：`\draw [decorate, decoration=brace]`
把一条直线换成括号，参数 `amplitude` 与 `aspect`（`pgfmanual-en-library-decorations.tex:423-434`）。
装饰器要求"沿一条任意路径走，按弧长撒东西"，那是这套输出模型没有的能力，也是
`decorations` 一系整体不做的理由。

括号只需要两个点，所以它在这儿是一条语句：`brace a b amp=n aspect=r`。几何照 PGF 的六步
（`pgflibrarydecorations.pathreplacing.code.tex:140-176`）：一个四分之一弯、一段平走、两段折
进尖、一段从尖出去、一个四分之一弯收尾，尖在弦的法向上、高出 `amp`。两处细节才让短括号
好看：两个肩本来是 `amp` 宽，若 `2 × amp` 放不进各自那半段，就缩到那半段的一半
（`:143-152`），于是短弦上的括号变扁而不是对折。`aspect` 只挪尖，不换别的数。

尖朝行进方向的左边，与 `bend` 的正角同侧；`mirror` 翻到另一边。这与 TikZ 的 `mirror` 同义：
它翻的是尖，不是整个图形。

### 抛物线用二次弧，不用 PGF 的试凑系数

PGF 的 `\pgfpathparabola` 把一条抛物线切成两半，每一半用一条三次贝塞尔画，控制点系数
`.1125` 与 `.225`，源码在那里写着 “found by trial and error”
（`basiclayer/pgfcorepathconstruct.code.tex:1261-1310`，系数在 `:1291-1292`）。半条抛物线本来
就是一条二次贝塞尔：控制点在两端切线的交点上。这里把它升阶成三次，交给只有三次曲线的渲染器，
曲线经过抛物线上每一点，误差为零，也没有一个说不出来由的系数。

顶点放在哪儿是作者的事，三种写法各说一件事：`apex=` 一个点，`bendpos=` 弦上的比例，
`height=` 从那个比例处抬多高。TikZ 的三条是 `bend`、`bend pos`、`parabola height`，最后一条
就是第二条的特例（`bend pos=.5` 加一个向上的偏移，`frontendlayer/tikz/tikz.code.tex:1215-1217`），
这里照同一个定义，所以只写 `height=` 时落点默认在中点。

顶点落在端点上时只剩一半，另一半是竖直的收口；顶点不在同一条抛物线上时两半仍是两条抛物线，
接缝处水平相接。两种情形都不报错：图能不能画取决于作者手里的三个点，报错会把一条画得出来的
曲线挡在门外。TikZ 也是这个态度，只说“结果不是一条抛物线”
（`pgfmanual-en-tikz-paths.tex:728`）。

### 正弦用 PGF 的系数，因为正弦不是多项式

抛物线有精确的三次写法，正弦没有：`sin` 不是多项式，任何三次贝塞尔都只是近似。PGF 的
`\pgfpathsine` 与 `\pgfpathcosine` 各用一条三次，控制点在宽度的 `.326` / `.638` 与
`.362` / `.674` 上（`basiclayer/pgfcorepathconstruct.code.tex:1339-1341`、`:1364-1366`）。
这里照这两个数，不为别的：让一条波形落在 TikZ 的波形上，比另找一个"更好的"近似有用。

这两条是同一个形状的两头。`sin` 从最陡处出发、到终点时切线水平，`cos` 反过来，所以交替
写就是一条光滑的正弦，极值都落在 `sin` 的终点或 `cos` 的起点上。接的顺序不能反：两者在
接缝处都朝目标走，接反了前一段还在往上、后一段已经往下，接缝处出一个角。

一步只能一种。`sin` 与 `cos` 都是"这一段怎么走"，同一步说两次就说不清；`wave=` 沿直线撒、
`corner=` 磨两条直边的夹角，都与它们说不到一起，写在同一句里报错。

### 直角拐弯的一步是两段直线

`-|` 与 `|-` 在 TikZ 里是路径操作（`pgfmanual-en-tikz-paths.tex:278-305`），在一个坐标的括号
里则是算子，`(o -| p)` 是一个点。两者位置不同，回答的也是两件事，所以这里分成两处：
`parse::Op::Across` / `Op::Down` 折一个点，`parse::Leg::Across` / `Leg::Down` 说一步怎么走。
`Leg` 与 `sin` / `cos` 同一个枚举、同一个槽（`Stmt::Line` 的 `steps`），因为三者都在回答
"从这一点到下一个点，路是怎么走的"。

IR 里没有拐角这个图元，也不必加：一步拐弯就是两段 `Seg::Line`，中间那个点是
`(b.x, a.y)` 或 `(a.x, b.y)`。某一半本来就没有长度时（两端已经对齐）只写一段，于是这种写法
在画出来是直线时不改变字节。

**拐的是纸上的横与竖。** TikZ 的实现拿 `\tikz@lasty` 与目标点的 `x` 拼拐点，两个都是画布
坐标（`frontendlayer/tikz/tikz.code.tex:2881-2905`），所以组转过 90° 之后 `-|` 仍先横后竖。
`++` 的位置不同：它是组自己的横轴，`++(1, 0)` 在转过的组里朝上。一条语句里两种"转"并存，
各有各的依据。

**裁边要朝拐点那头看。** PGF 在目标是一个形状时，射线打向拐点而不是那个形状的中心
（同文件 `:2889-2897`），两段里的后一段才落在它进来的那一侧。这里照做：`trim_ends` 因此
多收一个 `steps`，端点被拉的朝向是"路径上下一个东西"，拐弯的一步里那正是拐点。少了这一条，
`(r) -| …` 的起点会落在按弦方向算出来的边上，横的那一段从盒子里面出发。

**`corner=` 不数这个拐点。** 它一个数对一个写下的顶点，拐点是算出来的，没有数可对；所以
两者写在同一句 `line` 里报错，而不是让圆角在一半顶点上生效。`wave=` 同理：蛇形沿两点连的
直弦撒，拐过弯的一步不是一条直弦。

## 墨

### 默认墨

`circle (60, 45) r=20;` 的作者意思是"画一个圆"。这句话里没有墨，谁来补，两家参照答得不一样。

TikZ 把答案放在动词上。`\draw` 就是 `\path[draw]`（`frontendlayer/tikz/tikz.code.tex:1951`），
`\fill`、`\filldraw`、`\clip` 同理（`:1953-1957`）。路径读完选项，Step 10 把开关拼成一条
`\pgfusepath{fill, draw, clip}`（`:2387`），三个都为假就什么都不做——`\path` 是合法的写法。
颜色另算：`draw=` 除了开开关还设 `\tikz@strokecolor`，而 `draw=none` 关掉的是开关（`:519-531`），
所以 TikZ 里没有"用 none 色描边"这种话。不写颜色就用 PGF 当前的描边色，通常是黑；线宽在复位
时设成 0.4pt（`basiclayer/pgfcorelayers.code.tex:108`）。

CeTZ 把答案放在表里。`src/styles.typ:3` 的 `default` 写着 `fill: none`、
`stroke: (paint: black, thickness: 1pt)`；每个形状在 `styles.resolve(ctx.style, merge: style,
root: "circle")` 这一句上取自己那一格（`src/draw/shapes.typ:77`），格里的 `auto` 表示往上问，
`src/canvas.typ:51` 把 `styles.default` 放成栈底。只给几何写 `stroke: none`，留在那儿但不画是
`hide()`（`src/draw/grouping.typ:34`）。

我们的语句名字是图元，不是动词，墨挂在键上。TikZ 的办法没有地方可挂，CeTZ 的有：`Style` 就是
那个槽，缺的是"每个语句的默认是什么"这一格。于是定成一条按语句索引的默认：一个墨键都没写时，
`line` `curve` `bend` `arc` `rect` `circle` `grid` `wedge` `tree` 描一条 `stroke=text`，
`point … dot` 填一片 `fill=text`。

三处后果是定这条时要的：

- 只写 `fill=` 的语句不出边框。语料里 59 条这样写（`fill=bg` 铺底、实心圆点、树里的叶子），
  无条件补描边等于把 `\fill` 改成 `\filldraw`。
- `line (0, 0) (30, 0) arrow=end;` 从此能画。TikZ 的 `\draw[->]` 本来如此：箭头画在 `\draw`
  开出来的那条描边上。写了 `stroke=none` 再要 `arrow=` 仍报错，没有笔画，箭头没有落脚的地方。
- `rect … text="x"` 不补描边。它是 `\node {x}`：字是内容，框是形状，只写字不画框。

按语料实测，178 条路径与形状语句里没有一条落在"一个墨键都没写"上，所以这条规则落地时一张
已有的图都不动，金样逐字节比得出来。

### 名字是数

`width=thick` 与 `width=1.68695` 画出来是同一条线，`dash=dashed` 与
`dash=6.32626,6.32626` 画出来是同一条虚线。名字给出的是数：七个线宽是 0.1 到 1.6pt
（`tikz.code.tex:1577-1583`），十三个虚线图案是若干段 `on` 与 `off` 的长度（`:1584-1601`）。
两样都换成本书的像素，靠一个常数：1cm = 60px，TeX 的 1pt 是 1/72.27 inch。

TikZ 把它们写成裸词，`\draw[thick, dashed]` 一句里三个逗号三种含义。这里一律 `键=值`，名字
于是落在 `width=` 与 `dash=` 的值上，而不是成为第三种键。名字里本来有空格的地方写成横线，
因为空格是分键的东西：`densely dash dot dot` 写成 `densely-dash-dot-dot`。

手册用七条线、十三条线把这两组数讲了一遍，图上的差别在排列里，不在单条线里。名字收进来，
那两张图在这里也能画（`docs/topics/paths.md` 的「线宽」「虚线」）。

一处次序是 load-bearing：`dotted` 一族拿线宽当点长（`dotted` 是 `on \pgflinewidth off 2pt`），
所以 `dash=` 读在 `width=` 之后。同一个块里 `centers=` 也依赖 `width=`——两处都是"一个键写在
另一个键的取值上"，不是优先级。

## 刻意不跟 TikZ 的地方

判据是第 3 条与"不静默降级"。要么要求运行期求值，要么要求一个我们不打算拥有的输出模型。

| TikZ 能力 | 不做的理由 |
| --- | --- |
| 页面级的裁剪 | `group clip=` 裁的是一组图元；图超出 `size` 时仍由调用方按 `size` 摆位、超出部分溢出 |
| shading 的其余形状 | 只有线性的两色渐变（`fill=a..b`，方向 `shadeangle=`）；`ball`、`radial` 与内外两层色要另一条 paint server |
| pattern | 输出白名单里没有；加进来要把 SVG 的 `<pattern>` 纳入 IR |
| 透明度组、滤镜 | `opacity` 是逐图元属性，组隔离不做 |
| `<use>`、外部化 | 没有"引用另一段图"的机制；复用由调用方拼数据 |
| 单位 `cm`/`pt`/`em` | 坐标就是逻辑 px；单位会让每个数都带换算上下文。名字表内部按 pt 换成 px（`width=thin`），但 `width=` 与 `dash=` 的值仍是一个数或一个名字，DSL 里不出现单位 |
| 3D、透视 | 不在当前输出模型内 |
| 正文里的 `$...$`、富文本 | `row` 是一行里并排几段，公式要显式写 `math "…"`；`text` 不偷偷解析 `$` |
| `plot`（按公式采样） | 坐标槽里放自由变量 = λ；曲线走数据 |
| `svg` 操作 | `svg.path` 是输入格式，不是一门作图的语法；真要从 SVG 来，读它的是调用方 |
| `intersections` 的通用版 | 采样加二分，好坏取决于步长；圆与直线、直线与直线都有闭式 |
| `turn` 接上一句（`to [bend left] (2,1) -- ([turn]0:1cm)`） | 每种语句都要报告自己的末端切向；`-\|` 得先变成一段。同一条 `line` 里的 `turn` 已收，读的是前两点的方向 |
| `foreach` | 展开期的边界；重复交给序列与 `each` |
| 重名时静默覆盖 | "改错一个名字只能靠眼睛找" |
| 超短段静默 | `corner` 在那里只提醒 "inadvertent effects" |

### TikZ 的 62 个库去向

逐个列不是为了抄，是为了说明**每一个都已经有归属**，不留"以后再说"。

| 类 | 库 | 去向 |
| --- | --- | --- |
| 坐标计算 | `calc`、`through`、`intersections`、`fixedpointarithmetic` | `calc` 的 `!t!` / `!1cm!` / `!角度:` / 投影都收了（§坐标与代数），坐标前的 `[shift=]` 也收了；`through` 是 `circle … through=`；`intersections` 的通用版不做（圆/线/线三对已由 `meet` 闭式覆盖） |
| 布局 | `positioning`、`fit`、`matrix`、`chains`、`trees`、`mindmap`、`graphs`、`automata`、`petri`、`er`、`circuits`、`folding`、`rdf` | 全是程序式布局。对应物是 `let` + 序列 + `tree`（布局在 Rust 里算，图只收结果）；`fit` 与 `(名字 below 42)` 是其中两个不需要迭代的特例，已经做了；`matrix` 的一行是 `row` |
| 路径加工 | `decorations` 一系、`snakes`、`scopes`、`backgrounds`、`spy`、`animations` | 沿路径撒东西要么要弧长参数化、要么要一条"任意路径"的语句。取点有 `(名字,t)`；蛇形只做了两点开口线的 `wave=`，括号是 `brace` 一条语句 |
| 视觉 | `shadings`、`fadings`、`shadows`、`patterns`、`patterns.meta` | 渐变的 paint server 只有线性两色（`fill=a..b`）；径向、球面、图案、阴影都各要一套 |
| 数据与绘图 | `datavisualization`、`plothandlers`、`plotmarks`、`calendar` | 数据在调用方；曲线走 `points()`；散点标记等第一张要它的图 |
| 形状 | `shapes` 及 8 个 `shapes.*` | 这一系是**节点形状**，要名字、九个锚点、`inner sep` / `minimum width` 一整套节点模型。我们的 `rect` / `circle` 是路径不是节点，节点只有 `text` / `math` |
| 文本与数学 | `math`、`quotes`、`angles`、`babel`、`svg.path`、`turtle`、`lindenmayersystems` | `math` 已由 ratex 承担；`quotes` / `angles` 要它时按锚点写；`svg.path` 是输入格式 |
| 3D 与系统 | `3d`、`perspective`、`views`、`fpu` | 不在输出模型内 |
| 已有对应物 | `arrows`、`bending`、`topaths` | 内置两种箭头、`bend`、`curve`，不再扩 |

## 还没有的

**等一张图**：`clip`（第一张非裁不可的图）。

**等一个触发**：

- `positioning` 的 `node distance`：TikZ 把它放在图的选项里，一处改全图动；我们没有全局选项层。
- `edge` 一条语句挂多条边：`edges` 已经覆盖"一个点出发"，缺的是"从路径任意点出发"。
- `text width` 折行：要把排版交给段落算法，中文还要一张避头尾表。`row` 是一行，折行要的是多行。
- `tokens` 与字共处：node 还没有"内容"这个概念。
- 弧上的字 `auto` / `swap` / `pos=`、`shorten >=`：现在仍手写偏移。
- 曲线与曲线的交点（三次无闭式，只能采样）。
- 真的斜体字面、句内字号、`rand`（要先把随机种子写进文件）。

## 核对记录（PGF 3.1.12）

核过的事实，留着防反复。

| 项 | 位置 | 事实 |
| --- | --- | --- |
| `-|` / `\|-` | `pgfmanual-en-tikz-coordinates.tex:686-720` | 核心语法；`(2,1 \|- 3,4)` = `(3,4 -\| 2,1)` = `(2,4)` |
| `-|` / `\|-`（路径） | `pgfmanual-en-tikz-paths.tex:278-305`、`frontendlayer/tikz/tikz.code.tex:2881-2905`、`:2916-2940` | "先横后竖"/"先竖后横"；拐点用 `\tikz@lasty`（或 `\tikz@lastx`）与目标点拼，两个都是画布坐标；目标是形状时边界射线朝拐点打 |
| `!t!` | 同上 `:1159-1200` | `(1−t)a + t·b`；`t` 可在 `[0,1]` 外；可带 `角度:` 旋转 |
| `!1cm!` 与投影 | `libraries/tikzlibrarycalc.code.tex:271`、`:288` | 带 dimension 的 `!` 是距离（从起点量）；`(a)!(p)!(b)` 是 `p` 到直线 `ab` 的垂足 |
| 不具名锚点 | `basiclayer/pgfcorepoints.code.tex:972` | `\pgfpointborderrectangle`：从中心朝给定方向射，取与边框的交点 |
| 极坐标（两套） | `frontendlayer/tikz/tikz.code.tex:5303-5322` | 带单位走 `\pgfpointpolar`，不带单位走 `\pgfpointpolarxy`（乘 x/y 单位向量） |
| 负半径 | `basiclayer/pgfcorepoints.code.tex:646` | `x=r·cos`、`y=r·sin`，负半径合法（就是镜像） |
| `tan` | `math/pgfmathfunctions.trigonometric.code.tex:192` | `sin × reciprocal(cos)` |
| `reciprocal(0)` | `math/pgfmathfunctions.basic.code.tex:203` | 报 "cannot divide any number by zero"——`tan(90)` 在 TikZ 里是错误 |
| `grid` 相位 | `basiclayer/pgfcorepathconstruct.code.tex:1149-1156` | 首线 `ceil(min/step)·step`，相位挂在**原点** |
| `grid` 末线 | 同上 `:1172-1184` | 越过 `yb` 后退 0.01pt 硬补；超过就丢（手册承认 "last lines may be omitted"） |
| `grid` 与变换 | `pgfmanual-en-tikz-paths.tex:610` | "All coordinate transformations apply to the grid" |
| `rounded corners` | `pgfmanual-en-tikz-paths.tex:385`、`:393`、`:406-411` | 参数是 **inset**，不是半径；inset 不随 `scale` 缩；中途开关在这里写成列表，`0` 即 `sharp corners` |
| `\pgfsetcornersarced` | `basiclayer/pgfcorepathconstruct.code.tex:64` | 记的是 `{x}{y}` 两个内缩量 |
| 圆角的控制点 | `basiclayer/pgfcorepathprocessing.code.tex:396-416` | `C1 = P0 + 0.5522847·(顶点−P0)`；直角即 κ 圆弧，非直角 "not as nice"（`paths.tex:417`） |
| 闭合路径的首角 | 同上 `:437` | `\pgfprocess@specialroundclose` 也圆第一个顶点，起点被挪到切点 |
| `minimum size` | `modules/pgfmoduleshapes.code.tex:896`、`:941-1000` | 它就是“宽、高各一个下限”的 style（`minimum width` / `minimum height`），**不是尺寸**；圆形的半径因此是它的一半，字撑大了才轮到字说话 |
| 所有名字一张表 | `modules/pgfmoduleshapes.code.tex:69`、`:329`、`:847` | `\coordinate` 就是一种 shape；`\xdef` 覆盖，重名不报 |
| 两个颜色拼成一个 | `pgfmanual-en-tutorial-chains.tex:16-52` | `red!50!black!50` 是“先掺黑、再掺白”，两刀，不是一次算：`#800000` 再与白对半成 `#C08080`；`black!20` 是`#CCCCCC` |
| 渐变与箭头 | 同上 `:108-112` | `top color` / `bottom color` 是夹在两个键里的一层竖向 shading；`>={Stealth[round]}` 与 `tip/.style={->,shorten >=1pt}` 说明箭头是个具名形状（我们的三角不是它） |
| 路径名 | `frontendlayer/tikz/libraries/tikzlibraryintersections.code.tex:39` | `name path` 在 `\tikz@intersect@namedpaths`，是库不是核心 |
| `name path` 的语义 | `pgfmanual-en-tikz-coordinates.tex:775-790` | 给路径命名并存几何；与 `name`（只挂 hyperlink）不同；手册第一个例子是椭圆与矩形求交 |
| `name intersections` | 同上 `:790` 起 | 交点默认命名 `intersection-1`、`-2`…… |
| `save path` / `use path` | `pgfmanual-en-tikz-paths.tex:1405-1425` | 内置，把软路径存进宏 |
| `cycle` | `pgfmanual-en-tikz-paths.tex:242` | "the straight line from the current point to go to the last point specified by a move-to operation" |
| `pos=` | `pgfmanual-en-tikz-shapes.tex:1866` | 挂在**上一段**上；0 是上一个坐标，1 是当前坐标 |
| `markings` 的 `at position` | `pgfmanual-en-library-decorations.tex:730` | 按 "a factor of the total path length"；负值从末端算；超过 1 不画 |
| `bend left` | `frontendlayer/tikz/libraries/tikzlibrarytopaths.code.tex:204-221`、`:252-345` | 两端各落在"弦转过弯角"的射线上；控制点 `0.3915 × 距离 × 该端松紧`，两臂都不短于 `min distance`；`bend left=a` 就是 `out=a, in=180−a, relative`（`pgfmanual-en-library-edges.tex:114`） |
| `.. controls ..` 的端点 | `frontendlayer/tikz/tikz.code.tex:3230-3240` | 朝相邻控制点裁 |
| `parabola` | `pgfmanual-en-tikz-paths.tex:691-785`、`basiclayer/pgfcorepathconstruct.code.tex:1261-1310` | 顶点默认在旧的当前点（`bend pos` 是 0），`parabola height` 是 `bend pos=.5` 加一个向上的偏移；两半各一条三次，系数 `.1125` / `.225` 是试出来的，这里换成精确的二次弧 |
| 文字与变换 | `pgfmanual-en-tikz-shapes.tex:1776-1806` | 变换默认不作用于节点；"Scaling text is evil, rotating slightly less so"；要缩写 `transform shape`；写在节点自己的选项里则总适用——`rotate=` 因此把字也转过去，只转边的是 `shape border rotate`（`:690-700`） |
| `line width` | `pgfmanual-en-tikz-actions.tex:200` | 独立长度，初始 0.4pt，不参与坐标变换；七个名字（`tikz.code.tex:1577-1583`）各是一个固定的数，这里收成 `width=` 的七个取值 |
| `dash pattern` | 同上 `:326-410` | `on` / `off` 交替的图案，初始 `solid`；`dash phase` 挪起点（`:340`），这里叫 `dashphase=`；十几个现成图案（`tikz.code.tex:1584-1601`）收成 `dash=` 的取值，带点的那些拿线宽当点长，所以读在 `width=` 之后；`dash expand off` 要 decorations（`:364`），不收 |
| `tips` | 同上 `:620-640` | 不画路径也能只放箭头尖（`:636`）；箭头形状归 `arrows.meta`，是具名的尖而不是描边的端点 |
| `line join` | `pgfmanual-en-tikz-actions.tex:294-320` | 三个值，初始 `miter`；`miter limit` 初始 10，尖的倍数 `1 / sin(半角)` 超过它就改画 bevel，这里叫 `miterlimit=` |
| `even odd rule` | `pgfmanual-en-tikz-actions.tex:762`、`:804` | `nonzero rule` 与 `even odd rule` 是两个开关，前者是默认；奇偶按穿过次数，非零按方向 |
| `double` | `pgfmanual-en-tikz-actions.tex:515-538`、`:563` | 同一条路径画两遍：先 `2 × 线宽 + 芯宽` 描边框色，再按芯宽描芯色；`double distance` 初始 0.6pt，这里叫 `core=`，不写即线宽；`between line centers` 数的是中心距，芯 = 中心距 − 线宽 |
| `at` + `anchor` | `pgfmanual-en-tikz-shapes.tex:1427-1481` | "新节点 south 与旧节点 north 正好差 1cm"；`node distance` 默认 `1cm and 1cm` |
| `fit` 取四个方位锚点 | `pgfmanual-en-library-fit.tex:21-60` | 取 `east`/`west`/`north`/`south`；`inner sep` 可负（`:104`） |
| `circle` 形状的半径 | `pgfmoduleshapes.code.tex:1187-1250` | 半径向量的长度，即半对角线 |
| `\pgfpointshapeborder` | 同上 | 路径两端停在形状边界 |
| `text width` | `pgfmanual-en-tikz-shapes.tex:923` | 定宽 TeX 盒子，断行交给段落算法；`align` 单独也有效 |
| `plot coordinates` | `pgfmanual-en-tikz-plots.tex:113` | 一列坐标进一条路径，不需要 `foreach` |
| `plot file` | 同上 `:265-290` | 读 gnuplot 写出的 `.table`；`plot function` 要 gnuplot 与 `--shell-escape` |
| `ellipse` | `frontendlayer/tikz/tikz.code.tex:3601` | `\pgfpathellipse` 用样条网格逼近，不是 SVG 的 `<ellipse>` |
| `\foreach` | `pgfmanual-en-pgffor.tex:11-80` | 迭代体在 TeX group 里执行 |
| 蛇形装饰 | `pgflibrarydecorations.pathmorphing.code.tex:162-207` | 固定宽度的状态，剩下的弦画直线 |
| 公式扁平化 | `src/math.rs:237-240` | `width`/`height` 取自 ratex 的 `<svg>` 属性，与 `viewBox` 同源 |
| 公式片段 | `tests/golden/*.svg` | 标签只有 `path`、`rect`，无 `id` / `<defs>` / `<style>` |

## 代码量与口径

**口径**：行是非空非纯注释行；字符是这些行去掉首尾空白后的字数；语句以 `;` 计（`edges` 的
每一臂各算一条，所以它对 `edges` 偏严）。

| | 我们（行 / 语句 / 字符） | TikZ | 行、语句：我们 ÷ TikZ |
| --- | --- | --- | --- |
| 01 单位圆 | 72 / 68 / 2835 | 62 / 13 / 2456 | 行 1.16 倍，语句 5.2 倍 |
| 02 Petri 网 | 62 / 82（顶层 54）/ 3379 | 81 / 22 / 3469 | 行 0.77 倍，语句 3.7 倍 |
| 03 命题 I | 29 / 29 / 1296 | 53 / 11 / 2189 | 行 0.55 倍，语句 2.6 倍 |
| 03b 命题 II | 55 / 55 / 3196 | 72 / 18 / 3086 | 行 0.76 倍，语句 3.1 倍 |
| 04 语法图 | 37 / 37 / 1771 | 44 / 31 / 1367 | 行 0.84 倍，语句 1.19 倍 |

前四张图的语句数都是两到五倍，差的是**一条语句能装多少东西**，不是图：TikZ 的一条语句可以
横跨六行，`\foreach` 一次画七个刻度，一段说明整块塞进一个 `node`。行数上后三张已经反超或
接近，因为它的说明按 80 列硬折，我们每行一条 `text`。

第 04 张是例外：语句只多了一成九（37 对 31）。那张图本来就没什么可省的——它的十个 `support`
空节点在两边都得写出来（TikZ 写 `\node [p1] [point] {}`，我们写 `point … name=p1`），
省下的只有链的那几行，反过来每个节点要自己写 `size=` / `font=` / `face=`，而 TikZ 一句
`[nonterminal]` 就带上了。口径上 TikZ 那边算进了三个只给这张图用的 `\tikzset`。

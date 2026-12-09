# HelixLang 能力扩展计划（第二轮）

> 状态：**已定（2026-12-09，四条都按 TikZ 定），五项已落地（2026-12-09）**。第一轮在
> `docs/PLAN.md`：判据、完成定义、六条决定都在那里，结论已全部落地，本文不重复。本文排下一轮
> ——结论在 §0，盘点在 §1，逐项在 §3，TikZ 全表在 §5，核对记录在 §6，已定的四条在 §8。
>
> 落地时的验收面：`tests/dsl.rs`（坐标代数、锚点、`scale`）、`tests/corner.rs`（`corner=`）、
> `tests/data.rs`（`Var::Polyline`）、`figures/callout.hxs`（引线圆角）与
> `tutorial/unit-circle.hxs`（转过的 `rect` 圆角）。§3 里"现状"那几段写的是动手之前的样子，
> 留着当账。
>
> 参照：`ref/pgf_3.1.12.tds/`（TikZ 3.1.12 的源码与手册），文中行号都指它。

## 0. 结论

第一轮补的三样都是"能画出来"的局部账：扁平化是输出端欠的，`tan` 与 `grid` 各一句话。
这一轮要动的是两处**结构性**的：

- **坐标只能被命名，不能被计算。** `point (270, 200) name=o` 之后，`o` 只能整体拿来用；
  想写"离 `o` 偏上 6 像素"或"和 `o` 同一个 y"就得把 `270`、`200` 抄回算式。
- **一条路径只能是一个形状。** IR 的九个变体各自是一个闭合或开放的东西，没有"折线接弧再接
  折线"这一层，于是转角要圆就得拆成三条语句、三个端头。

两条都不是为了像 TikZ。理由是**图一大就写不出来**：`figures/` 三张加教程一张，一共 102 个
互不相同的坐标字面量（§1），每一个都是手算的。图能做，是因为图小。

| # | 缺口 | TikZ 的写法 | 结论 | 面 |
| --- | --- | --- | --- | --- |
| 1 | 命名点不能参与运算 | `(2,1 \|- 3,4)`、`($(a)!.5!(b)$)` | **做**：坐标代数，四个算子 | M |
| 2 | 闭合形状没有锚点 | `(box.north)` | **做**：`rect` / `circle` 的 `name=` 与九个方位 | M |
| 3 | 一条路径只能一个形状 | 路径本来就是通的段序列 | **做**：`Item::Path`，先由 `line corner=` 与转过的 `rect` 使用 | M/L |
| 4 | 一列点画不成一条线 | `plot coordinates` | **做**：`Var::Polyline`，一列点当一条线 | S |
| 5 | `scale` 把字号也缩了 | `scale` 不作用于文字 | **改**：字号退出相似变换，文字仍跟着转（§3.5） | S |
| 6 | 椭圆 | `ellipse` | **随图** | S |
| 7 | 正文与公式混排（`row`） | 节点里直接写 `$…$` | **随图** | M |
| 8 | 折角 `join=` | `line join=round` | **随图**（3 落地后只剩尖角） | S |
| 9 | `brace` 区间括号 | `decorations.pathreplacing` | **随图** | M |
| 10 | 极坐标 | `(30:1cm)` | **随图**（第一轮留的） | M |
| 11 | `plot`：按公式采样 | `plot (\x,{sin(\x)})` | **不做**：曲线是数据，不是公式 | — |
| 12 | `clip` | `\clip` | **不做**：裁剪是渲染端语义 | — |

"面"只表示改动大小，不表示日期。第 1—5 项是本轮排得下的：1、2、3 是结构性改动，
4、5 便宜且独立（4 没有 `.hxs` 样本可用，§3.4 会正面处理这件事）。

## 1. 盘点：可数的现状

| 项 | 数 |
| --- | --- |
| 语句 | 15（`line`…`layer`） |
| 键 | 27 |
| IR 变体 | 9（`Line` `Curve` `Arc` `Wedge` `Rect` `Circle` `Text` `Math` `Point`） |
| 坐标写法 | 3（绝对 `(x,y)`、命名点 `(名字)`、路径上的点 `(名字,t)`） |
| TikZ 3.1.12 | 核心 + 62 个库（`libraries/` 下 63 个 `.code.tex`，其中 `tikzexternalshared` 是共享片段；`decorations` 一系 8 个、`shapes` 一系 9 个） |

坐标字面量（`(数字, 数字)` 里互不相同的对数）：

| 文件 | 坐标对 | 不同字面量 |
| --- | --- | --- |
| `figures/bars.hxs` | 28 | 28 |
| `figures/primer.hxs` | 24 | 22 |
| `figures/tree.hxs` | 7 | 6 |
| `tutorial/unit-circle.hxs` | 46 | 46 |
| 合计 | 105 | 102 |

102 个数字里几乎没有一个是另一个算出来的——**因为算不出来**。`bars.hxs` 最能说明：十个柱心
是 `99, 145, 191, …`，十个样本名是 `113, 159, 205, …`，六个刻度标签都落在 `x=80`。三组数
各自手算，而它们的规律是"框左沿 + k·46"与"框左沿 − 10"。

还有一条更难看的：**语言里的序列（§2.10）没有任何一张 `.hxs` 在用**。`hxs` 不绑数据，
`figures/*.hxs` 就全是字面量；序列只活在 `tests/` 与调用方那里。`scale` 也一样，只有一条
测试用过（而且那条测试的名字与它断言的事相反，§3.5）。这不是要删它们，是提醒：**加进来的
能力要能被仓库里的图用上，否则它就是测试里的一行断言。** §3.4 会撞上这条。

## 2. 判据

沿用 `PLAN.md` §1 的六条（有图在用、一次一种、图是数据不是程序、不静默降级、改规则与补能力
分开、每项要有验收面），加两条——它们其实是六条里第 1 条的推论，但这一轮需要写下来：

7. **结构性缺口优先于语法糖。** 像 `tan` 那种"一句话"的功能加十个，也不会让一张写不出来的
   图变得可写；坐标不能算、路径不能拼，是"这张图缺一个维度"。
8. **每项要说出它删掉哪些手写数字。** 说不出具体位置就不做。"省两行"不是理由（第一轮
   §2.3 已经因为这条错判过一次：把教程的教学装置当成了需求）。

## 3. 逐项

### 3.1 坐标代数：`-|`、`|-`、`+`、`!t!`

**现状。** `Coord` 三个变体（`src/parse.rs:31`）：绝对对、命名点、路径上的点。组合方式
一个都没有——命名点是**最终值**，不是可以再运算的东西。

**痛点。** `bars.hxs` 的刻度标签写的是 `text (80, 60)`、`text (80, 116)`……，那个 `80`
是"框左沿 90 减 10"，手写。样本名 `113` 是"90 + 46/2"，手写。若框的位置改了，这十六个
数都要重算，而编译器不会告诉你漏了一个。

**TikZ。** `|-` 与 `-|` 是**核心语法**，不是库（`pgfmanual-en-tikz-coordinates.tex:686-720`）：

> `(2,1 |- 3,4)` 与 `(3,4 -| 2,1)` 都等于 `(2,4)`。

也就是 `|-` 取"左边那个的 x、右边那个的 y"，`-|` 取"右边那个的 x、左边那个的 y"。calc 库
另有 `!t!`（`:1159-1200`）：`a!t!b` 是 `(1−t)·a + t·b`，`t` 可以小于 0 或大于 1。calc 的
整个式子要包进 `$…$`（`($(a)!.5!(b)$)`），因为它的坐标槽里容不下空格与逗号；我们的
`$(` 已经是算式的开头，不能借这个符号。

**语法。** 坐标 = 一个初值 + 若干算子，**左结合**：

```text
point (o -| p) name=q;      // q = (p.x, o.y)：竖线过 o、横线过 p
point (o |- p) name=r;      // r = (o.x, p.y)
point (o + (0, 6)) name=s;  // 位移；负数写在分量里
point (a ! 0.5 ! b) name=m; // m = 中点；t=−1、t=2 也允许，落在延长线上
```

| 算子 | 右操作数 | 结果 |
| --- | --- | --- |
| `a -\| b` | 一个坐标 | `(b.x, a.y)` |
| `a \|- b` | 一个坐标 | `(a.x, b.y)` |
| `a + (dx, dy)` | **只能是一对字面数** | `(a.x+dx, a.y+dy)` |
| `a ! t ! b` | `t` 是数，`b` 是坐标 | `a + t·(b−a)` |

- `-|`、`|-`、`!t!` 的右操作数只能是**初值**（绝对对、命名点、`(名字,t)`），不能是另一个
  表达式；`+` 的右操作数是**一对字面数**。两种写法不同，因为 `(o + p)` 是向量加法——没有图
  在用，先不开。
- 于是 `(a -| b -| c)` 是链，解析成 `((a -| b) -| c)`——链是同一件事，括号不是。
- 中间结果要留住就写一个 `point`。名字是这门语言已有的中间值，不再造第二种。
- `scale` 与 `rotate` 不参与：算子在**局部坐标**里做（与 `grid` 同一条），整条坐标再走
  `group` 的变换。所以转过的 group 里 `(o -| p)` 仍是"过 o 的竖线穿 p 的横线"，只是那两条
  线跟着转了——它不等于"转过之后再取世界坐标的 `-|`"，见 §3.1 验收的最后一条。

**解析。** 三个新 token：`|`、`+`、`!`（现在 `Tok` 只有 `Ident`/`Num`/`Str`/`Color`/
`LParen`/`RParen`/`LBrace`/`RBrace`/`Comma`/`Semi`/`Eq`）。`-|` 与 `|-` 要**连读**：
`-` 在数字里是负号，`-|` 是算子，分词器要往前看一个字符。`Coord` 加一个变体：

```text
Coord::Derived { base: Box<Coord>, ops: Vec<Op> }
Op::{Across, Down, Offset(f32, f32), Partway(f32)}
```

**错误。**

- 右侧不是坐标：`(o -| 3)` 报"`-|` 右边要一个坐标，比如 `(p)` 或 `(10, 20)`"。
- `!t!` 的 `t` 不是有限数（`inf`/`nan`）：沿用 §2.9.1 的规则。
- 括号不配对、算子重复（`(o + (1,2) + (3,4))` 允许，是链）：不额外拦。

**与 TikZ 的差异。** 不提供 `a!t!角度:b` 的旋转版（绕点旋转是 `group rotate=` 的活计，两种
说法会让同一件事有两个出口）；不提供 `($ … $)` 的任意算式（我们有 `$( … )`，但只认数，
不认点——`let` 在解析前折完，命名点在编译期才存在，两个时间不可能混在一条算式里）。

**验收。**

- 手册那两个例子照抄：`(2,1 |- 3,4)` = `(2,4)`、`(3,4 -| 2,1)` = `(2,4)`。
- `a=(0,0)`、`b=(10,4)` 时 `(a ! 0.5 ! b)` = `(5,2)`；`t=-1` 得 `(-10,-4)`。
- 转过 90° 的 group 里算子在局部做：局部 `o=(0,0)`、`p=(10,0)`、`at=(100,100)`、`rotate=90`
  → `(o -| p)` 落在 `(100, 110)`（每个点都经过 `xf`），不是世界坐标里再取一次 `-|`。
- 链与嵌套等价：`(a -| b + (0,6))` = `((a -| b) + (0,6))`。
- 图：`figures/callout.hxs`（与 3.2 共用）。

### 3.2 形状锚点：`rect` / `circle` 的 `name=`

**现状是一条规则，不是疏忽。** `HELIXLANG.md` §2.4 写着闭合形状不能取名，理由原话是
"闭合的 `line` 没有端点，取不了名字"——那条说的是**路径名**，`(名字, t)` 要在一条线上走，
闭合的东西没有起点也没有终点。

**现在要的是另一个东西。** 一个盒子有方位：它的西沿、北沿、中心。名字标的是**形状**，不是
一条要走过去的路。所以这不是给闭合路径补 `t`，是加一张锚点表。

**语法。**

```text
rect (90, 60) (550, 340) name=frame;
circle (270, 200) r=120 name=disc;
text (frame.west) "0" anchor=e;
text (frame.north_east) "框内" anchor=w;
point (disc.north) name=top;      // 圆心 + (0, r)
```

- 九个方位：`center` `north` `south` `east` `west` `north_east` `north_west`
  `south_east` `south_west`。下划线，不用空格——坐标里不能有空格。
- `circle` 的方位落在圆上；`east` 是 `(cx + r, cy)`，不是外壳盒子的角。
- 转过的 group 里，锚点先在局部空间算，再过 `xf`。于是 `north` 永远是"形状自己的北"，
  与 `rect` 转过之后按四角出折线是同一条规则。

**名字表是两张，TikZ 也是两张。** 今天 `names`（点）与 `paths`（路径名）分开，是对的：
TikZ 里点和形状本来就是一张表（`\coordinate (a)` 建的是一个 shape，类型叫 `coordinate`，
`modules/pgfmoduleshapes.code.tex:329`、`:847`，所有名字都写进 `pgf@sh@ns@名字`，`:69`），
真正分开的是**路径名**——`name path` 走 `\tikz@intersect@namedpaths`
（`tikzlibraryintersections.code.tex:39`），而且那是库不是核心。所以两张表不改，要动的是
`names` 这张：锚点进它，一个名字只对应一个地方。`(frame)` 于是有唯一解释，`(frame.west)`
在它上面取方位。

**重名报错，这一点不照抄 TikZ。** TikZ 的 `\xdef` 直接覆盖，前一个名字悄悄消失
（`pgfmoduleshapes.code.tex:69` 没有检查）。那正是"改错一个名字只能靠眼睛找"，与我们
"不静默降级"相反：`point (0,0) name=frame` 与 `rect … name=frame` 同图时，在第二个上报。

**规则改动。** §2.4 那条要改写：`name=` 在闭合形状上**收下**，但它只给方位；写
`(frame, 0.5)` 报"`frame` 是一个形状，只有方位，没有端点与参数"，而不是今天那句"没有叫
`frame` 的路径"。按 `PLAN.md` §1 第 5 条，这是改规则，要单独提、单独说理由：**加的是"形状
有方位"，不是"闭合路径有参数"**。

**验收。**

- `rect (0,0) (100,40) name=b` 的 `north` = `(50,40)`、`west` = `(0,20)`、`center` = `(50,20)`。
- `circle (10,10) r=5 name=c` 的 `north` = `(10,15)`、`east` = `(15,10)`。
- 转 90° 之后 `b.north` 跟着转：`(50,40)` 落在 `(-40,50)`。
- `(b, 0.5)` 报"只有方位"；`point name=b` 与 `rect name=b` 重名报错。
- 图：`figures/callout.hxs`。

### 3.3 `Item::Path` 与 `corner=`

**现状。** 九个 IR 变体各自是一个形状；折线的角只有 miter，撞上限退成 bevel
（`HELIXLANG.md` §9.2 的 `join` 条目）。转过的 `rect` 写 `radius` 直接报错（`PLAN.md` §2.7）。
两件事的根是一个：**IR 里没有"由几段拼起来的路"**。

**缺口的具体形态。** 正交走线的连接线（从 A 出发向右、再向下到 B）今天写成
`line (a) (m) (b)`，转角是一个尖。`width=2` 时看得见，`width=1` 时是一个像素的刺。要圆角
就得拆成三条语句 + 三段 `arc`，三个端头各自起 `cap`，接缝处会露出来。

**设计。**

```text
pub enum Seg { Line(P), Curve { c1: P, c2: P, to: P } }
pub struct Path { start: P, segs: Vec<Seg>, closed: bool, style: Style }
```

写出端一条 `<path d="M … L … C … Z">`，填充规则写死 nonzero（不开放第二个值）。
`Seg::Arc` 不在第一版里：圆角用的是贝塞尔（下面会说为什么），弧没有第二个使用者，
等一张真要"折线接弧"的图再加。

**语法：一个键，`corner=`。**

```text
line (a) (m) (b) corner=8 stroke=accent width=2;
rect (90, 60) (550, 340) corner=8;
```

键名与值都照 TikZ：它的键叫 `rounded corners`，值是 **inset**——"The \meta{inset}
describes how big the corner is"（`pgfmanual-en-tikz-paths.tex:385`），低层
`\pgfsetcornersarced` 记的也是内缩量（`pgfcorepathconstruct.code.tex:64`）。我们只有一个
`键=值` 的语法，所以键是 `corner`，值是内缩 `d`：**沿相邻两段各量 `d`，把顶点切掉。**

**几何照抄 TikZ，包括那个常数。**

- `P0` = 沿来路从顶点退 `d`，`P3` = 沿去路从顶点进 `d`。
- `C1 = P0 + 0.5522847 · (顶点 − P0)`，`C2 = P3 + 0.5522847 · (顶点 − P3)`
  （`pgfcorepathprocessing.code.tex:396-416`）。直角时这就是半径 `d` 的四分之一圆
  （κ = 0.5522847），与 TikZ 逐点相同。
- 非直角时它是一条两端切于线段、控制点朝顶点的贝塞尔，**不是圆弧**——TikZ 手册自己说那种
  情形 "still round, but \emph{not as nice}"（`pgfmanual-en-tikz-paths.tex:417`）。也可以让
  它变成正圆弧：切点仍距顶点 `d`，半径取 `d / tan(θ/2)`（直角时就是 `d`）。但那样 `corner=8`
  在 60° 的角上成了半径 13.9 的圆，这个数就不再是"切掉多少"。**两边只能选一个：选"`corner`
  永远是内缩量"，几何于是与 TikZ 逐点相同。** 这一条要写进文档，它是最容易被问"为什么不画
  圆弧"的地方。
- `corner=0` → 尖角，输出与今天逐字节相同；不写 `corner` → 不发 `Item::Path`。
- **不随 `scale=` 缩。** 手册明说 "the \meta{inset} is \emph{not} scaled if you use a
  scaling option like `scale=2`"（`:393`）。于是 `corner` 与 `width`/`dash`/`size` 同族，
  是"墨"不是"几何"（§3.5 的同一把尺）。
- 合法性：一条段的两端各被切一次，要求 `d_left + d_right ≤ 段长`，否则报错，带顶点坐标、
  段长与两个 `d`。TikZ 在这里不报（手册只说"very short line segments … may cause
  inadvertent effects"，`:421`），我们不静默。
- 闭合折线的第一个顶点也是角（`\pgfprocess@specialroundclose`，
  `pgfcorepathprocessing.code.tex:437`），代价是起点被挪到切点：写出端的 `M` 落在切点上，
  不落在顶点上。
- 角只换曲线，不换 `cap` 与 `join`：一条 `Item::Path` 一个 `d` 串到底，端头仍归 `cap`。

**`rect radius=` 更名 `corner=`。** 矩形四个角都是直角，内缩就是半径，所以轴对齐的矩形
仍走 `Item::Rect` 与 `<rect rx>`——**输出逐字节不变**，只有 `.hxs` 与文档里的键名变
（`figures/primer.hxs:12` 一处）。转过的 `rect` 从报错变成 `Item::Path`（四段直线 + 四个
贝塞尔），`HELIXLANG.md` §2.2 那条规则随之改：改规则，单独提，与 3.2 一起。

**`Item::Line` 保留，不合并。** `Line`、`Curve`、`Arc` 各带语义（折线、四点贝塞尔、圆心与
角度），`Path` 是"拼起来的路"。单段的东西仍走三个简单变体，否则每个消费方（SVG、以后的
PDF、ink 填充、包围盒）都要写两遍分派。判据干净：**写了 `corner` 且大于 0、且这条语句
不是"轴对齐的 `rect`"才发 `Path`**。

**不新开 `path` 语句。** 把 TikZ 的 `--` `..controls..` `arc` 搬进来就是把"一条语句一个
形状"改成"一条语句一段程序"，`line`/`curve`/`arc` 三条也跟着白写。要圆角就说 `corner=`；
真需要"折线接弧再接曲线"的那天，按 `Item::Path` 加一条语句，并且先给出那张图。

**验收。**

- 直角：`line (0,0) (100,0) (100,60) corner=10` 的 `P0 = (90,0)`、`P3 = (100,10)`、
  `C1 = (95.52, 0)`、`C2 = (100, 4.48)`。
- 60° 的角：`d` 仍沿段量 10，两条切线各长 10；不换算半径（旧稿从半径出发，要算
  `d = 1.732r`，现在没有这一步）。
- `corner` 太大报错：`line (0,0) (60,0) (60,20) (100,20) corner=15` 里中间那条 20 的段
  两端各切 15，报错并带"顶点 `(60,0)`、顶点 `(60,20)`、段长 20"。
- 端点段只被切一次：`line (0,0) (40,0) (40,50) corner=30` 合法（两条段各只有一个角）。
- 闭合折线四个角都圆，`M` 落在第一个角的切点上；`corner=0` 时输出与今天逐字节相同。
- 转 90° 的 group 里 `rect … corner=` 能画，四个贝塞尔跟着转；`corner` 本身还是 8，不乘
  group 的 `scale`。
- 图：`figures/callout.hxs` 的引线（正交 + 圆角）。

### 3.4 `Var::Polyline`：一列点画成一条线

**现状。** `Var::Points` 是**一列**，规则是"一条语句里出现序列就复制成 N 条"（§2.10），
所以一列 200 个点画出来是 200 条零长度的折线。这不是缺陷，是那条规则的另一面——但结果
是：**画不出数据曲线**。

**方案：新的变量种类，不是新语句。**

```text
line $curve stroke=accent width=2;   // $curve 是 Var::Polyline：一条线
point $p name=tick;                  // $p 是 Var::Points：复制成 N 条
```

- `Var::Polyline(Vec<P>)` 写进坐标位置时展开成**整列坐标**，不复制语句；同一个槽位收
  `Var::Points` 仍是老的复制行为。
- 为什么不是新语句 `polyline`：`line (a) (b) (c)` 已经能画任意折线，缺的只是"一列坐标写在
  一句话里"。多一条语句等于给"折线"造一个同义词。
- 为什么不做 `plot`：`plot (\x,{sin(\x)})` 要在算式里放一个自由变量，那就是 λ，是"图是
  程序"的第一步。**曲线由数据来**：采样在调用方，这门语言只负责把采样点接起来。
- 错误：`Var::Polyline` 出现在不是坐标序列的槽（`circle r=$curve`）报"一条线不能当半径，
  这里要一个数"；`Var::Points` 写进 `line` 不变（复制）。

**TikZ 的先例正好是这个形状。** `\draw plot coordinates {(0,0) (1,1) (2,0)}` 就是"一列
坐标进一条路径"，既不要 `foreach` 也不要一门子语言（`pgfmanual-en-tikz-plots.tex:113`）。
它的 `plot` 有两种收法：`coordinates` 收数据（对应我们这里 `vars` 里的一列），
`(\x,{sin(\x)})` 收公式（对应 §3.7 判它不做的那个）。取前者。

**这一项没有 `.hxs` 样本，要如实写。** `hxs` 不绑数据，`figures/*.hxs` 全是字面量，所以
`Var::Polyline` 的验收只能落在 `tests/` 里的一张带轴、带标签的数据图（不是一行断言）。这
与完成定义第 5 条（至少一张真实 `.hxs`）冲突，两个出口：

- **(a)** 给 `hxs` 加 `--data 文件.tsv`，让样本图真的从数据长出来；
- **(b)** 接受 `tests/` 里的数据图当验收，并在 §7 记一条明确的例外。

**已选定 (b)**（§8 第 4 条），(a) 放进 §3.6 随图，触发是第一张"数据一改就要重出"的图。
理由：数据文件格式是产品决定（列名、类型、缺值），不是语言能力；先把"一列点能画成线"定下来，
格式等真需求。

### 3.5 `scale` 的口径：改代码，字号退出变换

**现状。** `Xf.s` 乘坐标、乘各种半径（`circle r`、`wedge inner/outer`、`rect radius`、
`grid step`），也乘 `text`/`math` 的 `size`（`compile.rs:750`、`:827`、`:1433`）；**不乘**
`Style.width` 与 `dash`。

**TikZ 的答案是一句话，而且分两半。** 手册原话："by default, transformations do not apply
to nodes. The reason is that you usually do \emph{not} want your text to be scaled or rotated
even if the main graphic is transformed. **Scaling text is evil, rotating slightly less so.**"
（`pgfmanual-en-tikz-shapes.tex:1776-1779`）要给节点加变换，得显式写 `transform shape`
（`:1787`）。

**决定：缩这一半听它的，转这一半不听。**

- **字号不缩**：删掉三处 `* xf.s`（`compile.rs:750`、`:827`、`:1433`）。`group scale=2` 里
  `text size=10` 仍是 10。理由是同一句话：字是排出来的，不是画出来的；一张图里字比别处大，
  只可能是因为作者写了 `size=`。**这是改规则**：`HELIXLANG.md:1036` 现在明写"字号仍随
  `scale=` 走"，要改成"字号不随 `scale`"。按 `PLAN.md` §1 第 5 条，改规则要单独说，不夹在
  功能 PR 里。
- **旋转仍然跟随**：`turn = xf.degrees()` 保留。TikZ 其实也不转文字，但它自己把缩放与旋转
  分了等级（"slightly less so"）；`tests/dsl.rs:706-720` 锁着"组转 30°、字自己再转 10° =
  40°"，那是有人写过的图（`figures/primer.hxs:45` 与教程的小卡片），翻了就要重画那张图。
  顺带说明：`HELIXLANG.md:1036` 那句"不再叠加组的旋转"说的是 `(名字, t)` 上的字——那个点是
  世界坐标，本来就没有组的角度，与这一条不冲突。
- **线宽、虚线节距不变**：`/tikz/line width` 是一个独立的长度（初始 0.4pt，
  `pgfmanual-en-tikz-actions.tex:200`），不参与坐标变换；`dash=2,4` 的 2 与 4 同理是墨。
  所以 `scale` 只乘**坐标与几何长度**（`r`、`wedge` 的 `inner`/`outer`、`grid step`），
  不乘 `size`、`width`、`dash`、`corner`。

**顺带修掉那个名字。** `tests/dsl.rs:113` 的 `group_scale_scales_the_stroke_too` 断言的是
`style.width == 1.0`，注释写着"线宽不该被 group 缩放带走"——**函数名说的正好相反**。改名成
`group_scale_leaves_the_stroke_alone`，并把断言补成三条：坐标乘 2、`width` 不变、`size` 不变。

**`HELIXLANG.md` §2.4 的 `group` 那一条（`:195`）随之写清**：`scale` 乘坐标与几何长度，不乘
`size`、`width`、`dash`、`corner`；`rotate` 乘坐标，也转文字。这条现在只活在 `:1036` 的一句
旁注里（"字号仍随 `scale=` 走"），把它提到规则的位置，并改掉那半句。

**为什么不做成"全缩"**：那要连 `dash` 一起缩，而 `dash=2,4` 的 2 与 4 是"两像素实线"，
缩了之后虚线在一张缩小图里变成点线——这不是数学问题，是"墨"的问题，答案相反。

### 3.6 随图五项

触发条件不成立就不动。写在这里是为了不让它们散落在"不做"里被误判。

| 项 | 触发条件 | 备注 |
| --- | --- | --- |
| `ellipse` | 第一张要**非均匀**椭圆的图（置信椭圆、透镜） | `circle` + `scale` 只能均匀；真要它时 IR 加一个变体、写出端一条 `<ellipse>`，二十行 |
| `row` | 第一张"一句话里既有中文又有公式"的图 | 三条语句、坐标各自给是今天的写法；`math` 的盒尺寸已经量好了，`row` 只差按序横排 |
| `join=` | 第一张粗线**锐角**的图 | 3.3 落地后，圆角有了；剩下的只有"尖角要 bevel 还是 miter" |
| `brace` | 第一张区间括号的图 | 四条 cubic；`wedge` 的先例是"一条语句就够"，不建"沿路径撒标记"的通用机制 |
| 极坐标 | 第一张"按角度摆点"的图 | 第一轮 §2.4 留的，负半径报错那条已经定了 |

### 3.7 不做的两项

**`plot`：按公式采样。** TikZ 的 `\draw plot (\x, {sin(\x r)})` 在坐标槽里求一个含自由变量
的算式（`pgfmanual-en-tikz-plots.tex:11` 起）。这等于在语言里放一个 λ：一旦表达式能带变量，
"编译期把每个数折出来"这句话就不成立了，字体子集的静态扫描也跟着失效。曲线走 §3.4 的数
据口子。

**`clip`。** 裁剪是渲染端语义：`size` 之外的东西由调用方按自己的画布处理（`PLAN.md` §2.9
已定）。真要做，先有一张"图确实溢出、而且非裁不可"的图；inset（放大镜）是唯一的强需求，
而它同时要 `clip` 与 `scale` 与 `Item::Path`，是另一个量级的事。

## 4. 顺序

| 顺序 | 项 | 面 | 依赖 | 为什么排这儿 |
| --- | --- | --- | --- | --- |
| 1 | `scale` 与字号（§3.5） | S | 无 | 删三处 `* xf.s`、改一个测试名；先做完，后面动 IR 时不会"顺手"改回去 |
| 2 | 坐标代数（§3.1） | M | 无 | 一处解析器改动；3 紧接着用它，两张图共用一份 |
| 3 | 形状锚点（§3.2） | M | 无 | 与 2 共用 `figures/callout.hxs`；两条合起来才删得掉手写数字 |
| 4 | `Var::Polyline`（§3.4） | S | 无 | 与 2、3 不相干，可以并行 |
| 5 | `Item::Path` + `corner=`（§3.3） | M/L | 无 | 最大；等前面把标注图写出来，正好知道它缺不缺 |

一个 PR 一项。每项完成时改 `HELIXLANG.md` 的语法表（§2.2 语句表、§2.4 名字、§3 IR），
不要只把"已完成"留在本文。

## 5. TikZ 的 62 个库去向

TikZ 的能力面基本等于"核心 + 一个库目录"。逐个列不是为了抄，是为了说明**每一个都已经有归属**，
不留"以后再说"。

| 类 | 库（个数） | 去向 |
| --- | --- | --- |
| 坐标计算（4） | `calc`、`through`、`intersections`、`fixedpointarithmetic` | 取 `calc` 的 `!t!`（§3.1）；`through`（过一点画圆）与 `intersections`（任意两条路径求交）**不做**——后者要路径参数化，前者是 `circle r=` 前的一行 `let` |
| 布局（13） | `positioning`、`fit`、`matrix`、`chains`、`trees`、`mindmap`、`graphs`、`automata`、`petri`、`er`、`circuits`、`folding`、`rdf` | **不做**：全是程序式布局。我们的对应物是 `let` + 序列 + `tree`（布局在 Rust 里算，图只收结果） |
| 路径加工（13） | `decorations` 一系 8 个、`snakes`、`scopes`、`backgrounds`、`spy`、`animations` | **不做**：沿路径撒东西要么要弧长参数化，要么要一条"任意路径"的语句。取点我们有 `(名字,t)`，撒标记一个都没做 |
| 视觉（5） | `shadings`、`fadings`、`shadows`、`patterns`、`patterns.meta` | **不做**：输出白名单里没有 paint server；加进来要把 `<defs>`、渐变、pattern 一并纳入 IR（`PLAN.md` §2.9 已定） |
| 数据与绘图（4） | `datavisualization`、`plothandlers`、`plotmarks`、`calendar` | **不做**：数据在调用方；曲线走 `Var::Polyline`（§3.4），标记（`plotmarks` 的星、三角）等第一张要它的散点图 |
| 形状（9） | `shapes` 及 8 个 `shapes.*`：`geometric`、`arrows`、`callouts`、`misc`、`multipart`、`symbols`、`gates.logic.IEC`、`gates.logic.US` | **不做**：这一系是**节点形状**——要名字、九个锚点、`inner sep`/`minimum width` 一整套节点模型。我们的 `rect`/`circle` 是路径不是节点，节点只有 `text`/`math`。`ellipse` 不在这里，它是核心的路径操作（与 `circle` 同级），排进 §3.6 |
| 文本与数学（7） | `math`、`quotes`、`angles`、`babel`、`svg.path`、`turtle`、`lindenmayersystems` | **不做**：`math` 已由 ratex 承担；`quotes`/`angles` 是标注语法糖，要它时按 §3.2 的锚点写；`svg.path` 是输入格式，不是语言 |
| 3D 与系统（4） | `3d`、`perspective`、`views`、`fpu` | **不做**：不在输出模型内（`PLAN.md` §2.9） |
| 已经有对应物（3） | `arrows`（内置两种）、`bending`（`bend`）、`topaths`（`curve`/`bend`） | 已实现，不再扩 |

## 6. 核对记录（PGF 3.1.12）

| 项 | 位置 | 事实 |
| --- | --- | --- |
| `\|-` / `-\|` | `pgfmanual-en-tikz-coordinates.tex:686-720` | 核心语法；`(2,1 \|- 3,4)` = `(3,4 -\| 2,1)` = `(2,4)` |
| `!t!` | 同上 `:1159-1200` | `(1−t)a + t·b`；`t` 可在 `[0,1]` 外；可带 `角度:` 旋转 |
| `!t!` 要 `$…$` | 同上 | calc 的式子必须包起来，因为坐标槽容不下空格与逗号 |
| `rounded corners` | `pgfmanual-en-tikz-paths.tex:385`、`:393` | 参数是 **inset**（"how big the corner is"），不是半径；inset 不随 `scale` 缩 |
| `\pgfsetcornersarced` | `basiclayer/pgfcorepathconstruct.code.tex:64` | 记的是 `{x}{y}` 两个内缩量，不是弧半径 |
| 圆角的控制点 | `basiclayer/pgfcorepathprocessing.code.tex:396-416` | `C1 = P0 + 0.5522847·(顶点−P0)`，`C2` 同式；直角即 κ 圆弧，非直角"not as nice"（`paths.tex:417`） |
| 闭合路径的首角 | `basiclayer/pgfcorepathprocessing.code.tex:437` | `\pgfprocess@specialroundclose` 也圆第一个顶点，代价是起点被挪到切点 |
| 名字 | `modules/pgfmoduleshapes.code.tex:69`、`:329`、`:847` | 所有名字写进一张 `pgf@sh@ns@`；`\coordinate` 就是一种 shape；`\xdef` 覆盖，重名不报 |
| 路径名 | `frontendlayer/tikz/libraries/tikzlibraryintersections.code.tex:39` | `name path` 在另一张表 `\tikz@intersect@namedpaths`，而且那是库不是核心 |
| 文字与变换 | `pgfmanual-en-tikz-shapes.tex:1776-1793` | 变换默认不作用于节点；"Scaling text is evil, rotating slightly less so"；要缩得写 `transform shape` |
| `line width` | `pgfmanual-en-tikz-actions.tex:200` | 独立长度，初始 0.4pt，不参与坐标变换 |
| `plot coordinates` | `pgfmanual-en-tikz-plots.tex:113` | 一列坐标进一条路径，不需要 `foreach` |
| `plot` | `pgfmanual-en-tikz-plots.tex:11` | 坐标槽里求带自由变量的算式 |
| `ellipse` | `frontendlayer/tikz/tikz.code.tex:3601` | `\pgfpathellipse` 用样条网格逼近（`pgfcorepathconstruct.code.tex:816` 的注释），不是 SVG 的 `<ellipse>` |
| 我们的序列规则 | `HELIXLANG.md` §2.10 | 一条语句里出现序列就复制成 N 条 → `Var::Polyline` 必须是**新种类**而不是"点的列" |
| 我们的 `scale` | `src/compile.rs:128-135`、`:321/502/550/613/674/750/827/1433` | 乘坐标、半径、字号；不乘 `Style.width` 与 `dash`。§3.5 要把 `size` 从这一串里去掉 |
| 已有的 `scale` 测试 | `tests/dsl.rs:113` | `group_scale_scales_the_stroke_too` 断言 `width == 1.0`——名字与断言相反 |
| 我们的坐标与分组 | `src/compile.rs:235-253` | `Xf` 一个 `s`，没有 `xscale`/`yscale`；锚点只能按"局部算再变换" |

## 7. 完成定义

沿用 `PLAN.md` §4 的七条，加一条例外：

- 第 5 条（至少一张真实 `.hxs` 用了它）对 **`Var::Polyline` 不成立**：`hxs` 不绑数据，
  样本只能在 `tests/` 里。替代验收是"`tests/` 里一张带轴与标签的数据图"，并在
  `HELIXLANG.md` 写明"曲线由数据来，采样在调用方"。这条例外只对 §3.4 有效，不推广。

> **2026-12-09 取消。** 第三轮给了 `hxs` 一个读表的口子（`PLAN3.md`）：`figures/coverage.hxs`
> 的 53 个点写在 `figures/coverage.tsv` 里，`--data` 把它读成一条 `Var::Records`。所以
> `Polyline` 有 `.hxs` 样本了，这条例外不再续期；§3.4 那条"已选定 (b)"也随之作废。
> 规则（"曲线由数据来，采样在调用方"）不变。

## 8. 四条已定（都按 TikZ）

四条问的都不是"要不要"，是"拿 TikZ 的哪一半"。结论：**语义照抄、几何照抄、常数照抄**。
刻意不抄的有三处，理由都在最后一列：重名与超短段（TikZ 在这两处选静默，而 `HELIXLANG.md`
§0 要根治的正是静默），以及旋转仍作用于文字（TikZ 连旋转也不给节点，但它自己把两件事
分了等级）。

| # | 问题 | 决定 | TikZ 的依据 | 偏离 |
| --- | --- | --- | --- | --- |
| 1 | 圆角参数是半径还是内缩 | **内缩量**，键名 `corner=`；几何用三次贝塞尔，常数 0.5522847 | `pgfmanual-en-tikz-paths.tex:385`；`pgfcorepathprocessing.code.tex:396-416` | 键名短一个词（它是 `rounded corners`，我们只有 `键=值`）；超短段报错（它只说 "inadvertent effects"） |
| 2 | 点、路径名、锚点的名字表 | **两张**：地方（点 + 锚点）一张，路径名一张 | `modules/pgfmoduleshapes.code.tex:69`；`tikzlibraryintersections.code.tex:39` | 重名报错（它的 `\xdef` 直接覆盖） |
| 3 | `scale` 缩不缩字号 | **不缩字号，仍转文字** | `pgfmanual-en-tikz-shapes.tex:1776-1779`："Scaling text is evil, rotating slightly less so" | 旋转：它默认连旋转都不给节点；我们转，`tests/dsl.rs:706-720` 锁着，`figures/primer.hxs:45` 在用 |
| 4 | `Var::Polyline` 没有 `.hxs` 样本 | **接受 `tests/` 里的数据图当验收** | `pgfmanual-en-tikz-plots.tex:113`：`plot coordinates` 就是"一列坐标进一条路径" | 数据来自 `vars`，不写进图里；CLI 的 `--data` 留给随图 |

四条落到 §3 的位置：1 → §3.3（键名、贝塞尔、`rect radius=` 更名）；2 → §3.2（名字表就两张，
锚点进 `names`）；3 → §3.5（删三处 `* xf.s`，测试改名）；4 → §3.4（验收口径与 §7 的例外）。

§4 的顺序因此有一处变：第 1 项从"零代码"变成"三行代码 + 一个测试名"，仍排第一——它是唯一
一项改完之后**会让现有测试的断言变化**的，越早做越不会和后面的 IR 改动混在一起。

# 交接

截至 2026-12-10。仓库没有远端，历史都在本地。语法以 `docs/HELIXLANG.md` 为准，
取舍的理由在 `docs/DESIGN.md`，说明文怎么写见 `docs/WRITING.md`。

## 这一轮落了什么

- **`grid` 的相位照 PGF 挂原点，另留 `phase=corner`**。默认第一条线是 `ceil(近角/step)·step`
  （`basiclayer/pgfcorepathconstruct.code.tex:1149-1156`，整数除法截断，商为负时正好是向上取整），
  框角不是步长的整数倍时那边就没有线——手册的图都这么画，用同一个相位才能对着手册核图。
  `phase=corner` 是旧的挂法（两角最小值），给数据框用：框的四边要压着线时写它。TikZ 没有这个
  键，它靠把框挪到格子上或者给 scope 加 `xshift`。`edges`、`figures/`、教程那张单位圆的网格
  都加了 `phase=corner`，**五份金样一个字节没动**，这是旧挂法被精确保住的证据。
  `paths.md` 的「网格」重写成两张卡：默认相位（框不齐，四边都没有线，用 `rect` 描出框）与
  `phase=corner`（八竖三横，边上有线）；`tests/grid.rs` 十四条从 `tests/dsl.rs` 搬出来又加了
  五条（原点相位、角相位、两者在框对齐时相同、负数一侧的相位、相位随语句原点走）。
- **`spacing`：`(名字 方位)` 不写距离时走多远**。TikZ 的 `node distance`（`pgfmanual-en-tikz-
  shapes.tex:1353-1357`，初始 `1cm and 1cm`）是同一个设置，收一对 `x and y`；这里
  `spacing 90, 20` 是同一对数，一个数则两轴同用。`Coord::Aside` 的 `dist` 因此从标量变成一对，
  角上两根轴各读一个。它是**语句**不是键：只改写在它之后的坐标，组里的只属于那个组（解析
  group 时存下、出组时放回）。`tests/aside.rs` 加六条；`coordinates.md` 新增「不写距离时走
  多远」一张卡（青色右边 90、绿色下边 20、橙色角上两轴各走）；`HELIXLANG.md` 的语句表与
  §2.1 / §2.2；`DESIGN.md` 删掉「等一个触发」里那条，补两段理由。
- **`|-` / `-|`：`line` 里的直角拐弯**。写在两个坐标之间，说这一步先走哪条边：`|-` 先竖后横、
  `-|` 先横后竖（`pgfmanual-en-tikz-paths.tex:278-305`）。拐点由两端算出来，写的时候只写两个
  端；一步拐弯在 IR 里就是两段 `Seg::Line`，某一半本来没有长度时只写一段。`Leg` 与 `sin` /
  `cos` 同一个枚举、同一个槽（`Stmt::Line` 的 `steps`），`Atom::Leg` 把裸的 `-|` / `|-` 带进
  解析。**拐的是纸上的横与竖**：TikZ 拿 `\tikz@lasty` 与目标点的 `x` 拼拐点，两个都是画布
  坐标（`frontendlayer/tikz/tikz.code.tex:2881-2905`），所以组转过 90° 之后 `-|` 仍先横后竖，
  与 `++` 量组自己的横轴不同（`tests/orthogonal.rs` 各有一条）。**裁边要朝拐点那头看**：
  `trim_ends` 因此多收一个 `steps`，端点被拉的朝向是"路径上下一个东西"；少了这一条，`(r) -|
  …` 的起点会落在按弦方向算的边上。`corner=` 与 `wave=` 同写报错（一个数对一个写下的顶点，
  蛇形沿两点连的直弦撒）。`tests/orthogonal.rs` 十八条；`paths.md` 的「直角拐弯」两张卡；
  `coordinates.md` 的「两条线的十字」补一句指路。
- **综合图里两个手写的拐点删掉了**。`coordinates.md` 的「四个形状一张图」原先写着
  `line (a) (70, 260) (150, 260) (c)` 与 `line (c) (150, 30) (b)`，两条红线各把一个拐点写成
  坐标；改成 `line (a) |- (150, 260) (c)` 与 `line (c) |- (b)` 之后，图上**一个字节没动**
  （`git diff` 只有那两行源码），这是收这两条步子时想要的证据。
- **形状自己的 `rotate=`**。`rect` 与 `ellipse` 收这个键（度，逆时针为正），转的是形状
  自己：几何、方位词与字一起转（TikZ 的 `\node[rotate=10]`，手册 142 页那张综合图里三个
  形状各转了一角，字也跟着斜）。轴是形状**写下的那个坐标**（`anchor=` 说的那一边落在它
  上面），所以 `rect (50, 50) size=(100, 40) anchor=west rotate=30` 仍钉在西边中点上；
  两个角的盒子与 `fit` 的框没有这个点，绕中心转——TikZ 的 `rotate` 是路径选项、绕坐标原点
  转，一个语句没有原点可绕，照抄会把盒子转到页面外。实现上是一个 `Xf::about(pivot, deg)`
  （先转、再过语句自己的 `xf`），`Shape` 里的 `u` / `v` 因此是转过的向量，方位词、
  `(名字.角度)` 与"连线停在边界上"全都跟着转，没有第二套算法；字落在 `Item::Text.rotate`
  上。`circle` 不收（圆转过去还是同一个圆，`(c.east)` 仍是东边，要转的只是字）；
  `rotate=0` 与不写一个字节。`tests/rotate.rs` 十四条；`coordinates.md` 新增
  「形状自己转」与「四个形状一张图」两张卡，`连两个形状` 的椭圆照手册转 10°；
  `HELIXLANG.md` 的键表与 §2.2 一段、测试表；`DESIGN.md` 新增一节。
- **手册 142 页那张综合图**。四个形状（椭圆 10°、圆、两个盒子 20° 与 −30°）、三种线，
  现在整幅画得出来：自动锚点早就在（`line (a) (b)` 两端各停在边界上），缺的只是形状自己
  的 `rotate=`。两处与手册的分别写在卡上：TikZ 的一句里有两次 move-to，这里按经过的形状
  断成三句。当时 `|-` / `-|` 只有坐标算子的写法，两个拐点因此写成了坐标；这一轮补上了步子
  那一半，那两行改回拐弯的写法，图没动。
- **坐标前的 `[shift=]`**。方括号写在坐标的括号里、坐标之前，只作用于这一个坐标：`shift=`
  收一对数或极坐标，`xshift=` / `yshift=` 各收一个数（`pgfmanual-en-tikz-coordinates.tex:66-76`，
  手册第一张图的两根红线就是 `([xshift=3pt] 1,1)` 与 `+([shift=(135:5pt)] 30:2cm)`）。位移在
  语句自己的坐标系里量，组的 `rotate=` 带着它转；`++` 的括号里也能写，因为 `++` 走的就是
  `coord()`。解析上是 `Coord::Shift { by, at }`，`by` 只要一对数或极坐标——位移不从名字那里量。
  词典上多了 `[` 与 `]` 两个 token，只在坐标里出现，写在语句层会报错并指路。
  `tests/shift.rs` 十一条；`coordinates.md` 的「坐标自己的选项」一张卡；`HELIXLANG.md` §2.1
  的坐标清单、一条算子说明与测试表；`README.md` 的说法数十九 → 二十。
- **`sin` / `cos`：`line` 里的四分之一周期**。写在一句 `line` 的两个坐标之间，说的是这一步
  怎么走（`pgfmanual-en-tikz-paths.tex:788-819`）：`sin` 从最陡处出发、到终点时切线水平，
  `cos` 从水平处出发、到终点时最陡。交替写就是整条正弦，`sin` 落在峰或谷上、下一段 `cos`
  从那里平着出去；接反了在接缝处出角，前一段还在往上、后一段已经往下。
  正弦不是多项式，三次贝塞尔没有精确写法，所以这里用 PGF 的两个系数（`.326` / `.512` /
  `.638` 与 `.362` / `.488` / `.674`，`pgfcorepathconstruct.code.tex:1339-1341`、`:1364-1366`），
  曲线与 TikZ 画的重合——这是它与 `parabola` 的分别，抛物线有精确的二次弧。改的是 `line`
  的步子：`Stmt::Line` 多了 `steps: Vec<Leg>`，`Leg` 只有 `Line` / `Sin` / `Cos` 三个值；
  `sin` / `cos` 在词法上是一个裸词（`Key` 无值），`build_line` 先把它认回 `Ident`。一步只能
  一种；`wave=` 与 `corner=` 同写报错。`tests/sine.rs` 十二条；`paths.md` 的「正弦与余弦」
  两张卡；`HELIXLANG.md` 的 `line` 行、§2.2 一段与测试表；`DESIGN.md` 新增「正弦用 PGF 的
  系数，因为正弦不是多项式」，并从「刻意不跟」表里删掉那一行。
- **`parabola`：一条 `y = x²`**。TikZ 的 `parabola` 把顶点（曲线转向、切线水平的那一点）默认
  放在旧的当前点上（`pgfmanual-en-tikz-paths.tex:693-705`），这里照同一个默认：不写顶点时，
  曲线从起点水平出发。顶点另有两说：`bendpos=` 是弦上的比例（TikZ 的 `bend pos`，`:739`），
  `height=` 是那个落点上方多高（`parabola height`，`:762`，它等于 `bendpos=0.5` 加一个向上的
  偏移，写了 `height=` 而没写落点时默认中点），`apex=` 直接给点；后两者与 `apex=` 只能写一种。
  几何不用 PGF 的试凑：`\pgfpathparabola` 把曲线切成两半，各用一条三次近似，系数 `.1125` /
  `.225` 旁边写着 “found by trial and error”（`pgfcorepathconstruct.code.tex:1291-1292`）；半条
  抛物线本来就是一条二次贝塞尔，这里升阶成三次，误差为零。顶点落在端点上时只剩一半，另一半是
  竖直的收口；顶点不在同一条抛物线上时两半仍是两条抛物线、接缝水平相接，不报错（TikZ 也不
  检查，`:728`）。`height=` 在语句自己的坐标系里量，组的 `rotate=` 因此带着它一起转。
  `tests/parabola.rs` 十二条；`paths.md` 的「抛物线」两张卡（顶点三种写法、`bendpos` 三个落点）；
  `HELIXLANG.md` 语句表、三个键、§2.2 一段与测试表；`DESIGN.md` 新增「抛物线用二次弧，不用 PGF
  的试凑系数」、对照表与出处表各一行。
- **`group clip=`：一组图元裁在一个面里**。TikZ 的 `\clip` 是写进状态的一句路径，管住它后面
  所有语句；这里没有那种状态，裁切因此说在两个语句之间唯一存在的边界上：`group clip=洞 { … }`。
  `洞` 是一个**起了名字**的形状或路径（两张名字表原本就有），区域只借它的几何——那句话自己的
  墨照常画，不要就写 `stroke=none fill=none`。IR 里是**一件**东西（`Item::Clip`），不是每件图元
  身上的一份重复状态；写出端把区域原样放进 `<clipPath>`（SVG 读裁切子元素的裸几何、忽略描边与
  填充，一套代码管两处），组包一层 `<g clip-path>`。图的边界收在区域里：裁掉的不算可见，
  `Bounds::and` 求交。三处不近似：盒子写四个角（转过也准，`corner=` 的圆角不带过来）、圆写成
  圆、转过角的椭圆与带圆弧的路径报错而不是画近似。`tests/clip.rs` 七条；`paths.md` 的
  「裁掉溢出的部分」一张卡；`HELIXLANG.md` 的 `group` 行、`clip` 键行、`group` 那段散文与
  三处清单；`DESIGN.md` 新增「裁切是组的一件事，不是一句状态」，对照表那行改写。
- **`turn`：按刚走过那一截的朝向走**。TikZ 的 `([turn]-45:1cm)` 是坐标上的一个选项
  （`pgfmanual-en-tikz-coordinates.tex:971`），它把原点挪到上一个点、x 轴转到那一截的切向上，
  再照常读极坐标。这里写成坐标本身：`(turn -45: 60)`、`(turn 10, 4)`——步子照 `++` 的两种
  写法给，但框是转过的。它要**两个**点（位置与朝向），所以只写在 `line` 的坐标位置；`curve`
  与 `bend` 的一条语句自己就是一截曲线，写在那里没有"刚走过的一截"可问。方向在语句自己的
  坐标系里取、步子也在那里转，组的 `rotate=` 因此不会叠两遍（`tests/dsl.rs` 有一条正是这个）。
  短缺的点、重合的两点、`curve` 里各报各的错。`tests/dsl.rs` 五条；`coordinates.md` 的
  「拐过来的下一步」一张卡（手册那条折返图，两个转折 −45° 与 −30°，后两段各 60）；页尾
  「没有的」那条从"`turn` 不做"改成"`turn` 接上一句"；`HELIXLANG.md` §2.1 的坐标清单与 §2.2
  的一段；`DESIGN.md` 新增「`turn`：读的是位置，所以它是一个坐标写法」，对照表那行改写。
- **七个别线宽、十三个虚线名字**。上一轮把这两样判成"同一件事的另一种写法"，只留数；这一轮
  按"手册用多张图讲同一件事，是为了展示能力"补齐。`width=` 的值多了一类：`ultra-thin` …
  `ultra-thick`（0.1 到 1.6pt，`tikz.code.tex:1577-1583`）；`dash=` 的值多了一类：
  `solid` `dotted` `densely-dotted` … `loosely-dash-dot-dot`（`:1584-1601`），另外收下多段
  图案 `dash=(20, 10, 4, 10)`，对应手册的 `on 20pt off 10pt on 4pt off 10pt`。名字换 px 靠
  一个常数：1cm = 60px，TeX 的 1pt = 1/72.27 inch。名字里本来有空格的地方写成横线，因为空格
  是分键的东西。**次序 load-bearing**：`dotted` 一族拿线宽当点长（`on \pgflinewidth off
  2pt`），所以 `dash=` 读在 `width=` 之后，与 `centers=` 依赖 `width=` 是同一类。
  `Style.dash` 从一对数变成 `Dash`（八格固定数组，保持 `Copy`；奇数个、全零、超过四对都
  拒绝）。`tests/style.rs` 十二条；`paths.md` 的「线宽」「虚线」各加一张卡（七条线宽、
  十三种图案），页尾「没有的」只剩 `dash expand off`；`HELIXLANG.md` 键表两行与一段
  「名字是键的取值」；`DESIGN.md` 新增「名字是数」，对照表两行跟上。
- **`row`：一行里排几段**。一句话里夹一个公式（"半径 r 的圆面积是 πr²"）要四段，四条
  `text` / `math` 得多给三个坐标，而那三个坐标取决于前一段多宽——宽度是排版的结果。所以整行
  写成一条语句：`row (x, y) size=… gap=… { "…" ; math "…" ; … }`，整行一个字号、一个颜色、一个
  间距。每一段的宽量出来，下一段从上一段的右边缘再加 `gap` 起；公式按行内排（TeX 的 `$…$`，
  `\frac` 降一级），与正文落在同一条基线上——按盒子中心对齐会让 `\frac` 与 `\sqrt` 各沉一点。
  没有新的 IR 变体：发出去的是若干个 `Item::Text` 与 `Item::Math`，与手写那几条一模一样，写出
  端、读回端、`bounds` 都不必知道"它们本来是一行"，`textLength` 的规则照旧（"后面还跟着一段"
  这一次由 `row` 自己知道）。段末的空格仍算距离。不收的：一段多行（`\n` 报错）、`group rotate=`
  之后行不跟着转（与一条 `text` 相同）、逐段的键。`tests/row.rs` 六条；`HELIXLANG.md` §2.5
  多一节「一行里排几段」，语句表与 `size` / `color` / `gap` 三行键表跟上；`DESIGN.md`
  「`row` 是一条语句，不是给 `text` 加键」。TikZ 的对应物是 `matrix` 的一行。
- **`brace`：两点之间的区间括号**（`97b4522`）。TikZ 的 `brace` 是
  `decorations.pathreplacing` 的一个装饰，装饰器要"沿任意路径按弧长撒东西"，这里不做那一套，
  所以括号是一条语句：`brace a b amp=n aspect=r mirror`。六段照 PGF
  （`pgflibrarydecorations.pathreplacing.code.tex:140-176`）：四分之一弯、平走、两段折进尖、从尖
  出去、平走、四分之一弯；尖在弦的法向上、高出 `amp`，`aspect` 说它落在弦的几分之几处，
  `mirror` 翻到另一侧。两处细节让短括号好看：肩本来是 `amp` 宽，若 `2 × amp` 放不进各自那半段
  就缩到那半段的一半（`:143-152`），于是短弦上的括号变扁而不是对折。`tests/brace.rs` 八条；
  `paths.md` 的「区间括号」一张卡（两条虚线弦，右图 `aspect=0.35` 两半一长一短）。
- **`bend` 两端各乘各的松紧**（`21606a8`）。`outloose=` / `inloose=` 各乘各的臂长
  （`tikzlibrarytopaths.code.tex:204-205`）；`looseness=` 是两个的共用值、写在它们上面
  （`:62-64`）；`mindist=` 是**乘完之后**的下限（`:207-220`），短弦上的弓因此不会被压平。三个
  负数各自报错。`bend_curve` 的参数一度涨到九个触发 clippy，收成 `Reach { near, far, min }`。
  `paths.md` 的「转弯」多一张卡：左图 `outloose=2.2 inloose=0.2`（起点那臂沿 45° 走出去很远才
  转弯，右半段陡得多），右图两条——`looseness=0.12` 几乎成直线、`mindist=22` 被抬成弓。默认折叠
  回原式，金样一个字节没动。
- **`centers=`：双线的中心距**（`aa48c00`）。TikZ 的 `double distance between line centers`
  （`pgfmanual-en-tikz-actions.tex:563`）数的不是芯厚，是两条线的中心距：第一遍 `width +
  distance`、第二遍 `distance − width`，所以这里 `core = centers − width`，与手册同一个和
  （`2 × width + core`）。比线宽小就没有芯，报错；与 `core=` 同写是矛盾不是优先级。读的次序是
  load-bearing：`centers=` 依赖 `width=`，整块因此挪到 `keys.num("width", …)` 之后——第一版读在
  前面，用默认线宽算，8/4 成了 9/5。`tests/svg.rs` 两条、`tests/dsl.rs` 一条；`paths.md` 的
  「芯宽」补一张卡（两列三条，左 `core=10` 线宽 1/3/5、右 `centers=12` 同样三条；芯用
  `double=track` 才看得见变窄）。
- **两线交在哪**（`f1fd9a8`）。`meet` 的第三对：两条有名字的线，两两直段联立一次二元方程。
  行列式相对两段长小于 `1e-9` 就是平行（同一条边也是零），跳过；参数都要落在 `[0, 1]`，所以
  "看上去该在这里"不算；闭合线的收口边算一段，折线可以交两次，`take=` 仍是"哪一侧"不是序号。
  取边的逻辑从 `rim_stroke` 抽成 `edges_of` 共用，曲线在那里明说"有曲线"、不收。`tests/meet.rs`
  从"两条线还不收"换成六条；`coordinates.md` 多一张卡：三角形三条中线交于重心，第三条虚线从
  顶点画到对边中点穿过它。
- **「颜色」卡**（本次提交）。第 15 章的颜色与 `opacity=` 一直只有键、页上没图。新增一节：
  四条一样大的带子，`accent`、`accent@0.5`、`accent` 加白边、同一句再加 `opacity=0.5`，把
  "一个颜色淡"与"一整套墨一起淡"摆在一起。顺手把 `## 描边` 开头那句"七张卡"换成不数数的
  说法——它早就落在九张后面了。
- **`shadeangle=`：渐变的方向**。`fill=a..b` 只会从上到下。TikZ 的 `shading angle`
  （`pgfmanual-en-tikz-actions.tex:988`）转的是渐变、不是形状，90° 把上→下转成左→右。键名
  避开 `shading angle` 的两个词：`fill=` 已经在答"怎么上色"，`shadeangle=` 补的是"朝哪边走"，
  平涂没有方向可转，所以 `fill=` 不是渐变时报错。方向落在 `Paint::Shade { angle }` 上；写出端
  按 `(sin θ, cos θ)` 求梯度轴，长度取单位框在该方向的跨度 `|sin θ| + |cos θ|`，零度于是正好是
  `x1=0.5 y1=0 x2=0.5 y2=1`——这一改把 `<linearGradient>` 的两个端点从 `0/1` 挪到 `0.5/1`，
  语料里没有一张图用渐变，金样一个字节没动。`paths.md` 的「填充」多一张卡（两个一样大的面，
  左边自上而下、右边自左而右），页尾「没有的」改成"只剩球面与内外两层色"。
- **`corner=` 的列表：一个角一个数**。TikZ 在路径中间开关选项
  （`[rounded corners=10pt] … [sharp corners] … [rounded corners=5pt]`，
  `pgfmanual-en-tikz-paths.tex:406-411`），这里一条语句就是整条路径，开关没有地方站，于是
  同一件事写成列表：`corner=(10, 20, 20, 0)` 的第 n 个数是路径第 n 次经过的角，`0` 就是那个
  角上的 `sharp corners`（顶点留在折线上，不补零长曲线）。列表长度跟着路径走：开口的两端不是
  角，四个点两个数、闭合的四个点四个数，对不上报错并说出两个数。几何函数 `geom::rounded` 因此
  按**顶点**收一列内缩量（端点补零），`TooShort` 多记两端的数，报错时说"两端要切 8 与 5"。
  `rect` 只收一个数：四角不同就不是盒子，写成闭合的四点 `line`。解析层多了 `Value::List`：
  `(a, b, c)` 三个数及以上才是列表，两个数仍是 `Pair` / `Coord::Abs`，所以两角不同的折线写
  `corner=(20, 0)` 也到得了同一个读者。没有列表的句子逐字节不变，五份金样与二十一张卡不动；
  `paths.md` 的「圆角」多一张卡（同一组四点，左边 `corner=20`、右边 `(10, 20, 20, 0)`）。
- **`grid` 的一向关掉**。TikZ 的规则是"x 步长或 y 步长为 0 时那一向不画"
  （`pgfmanual-en-tikz-paths.tex:656`），`grid [ystep=0]` 只画竖线。这里 `step=(40, 0)` 就是
  它：一项 0 关掉那一向；两向都 0 报错，负数也报错（两个角已经说定格子到哪儿为止，往回走
  只会把线全放到框外，那样"负的等于不画"就成了替写错的人圆场）。`paths.md` 的「网格」多
  一张卡：左边三竖、右边三横，同一对框、同一句语法。页尾「没有的」里的那条一并删掉。
- **`miterlimit=`**。TikZ 的 `miter limit`（`pgfmanual-en-tikz-actions.tex:307`），
  初始 10：尖的倍数越过它就改画 bevel。SVG 量的是同一个比值，数照抄；它自己的下限是 1、
  默认是 4，所以每条 miter 描边都把这个数写出来，默认仍是 10，五份金样与二十张卡一个字节
  没动。`join=round` / `join=bevel` 上写它报错，那里没有尖可切。`paths.md` 的「尖角」从两条
  换成三条：半角 6.5°、4.1°、4.1°，8.8 倍留着、14 倍切平、14 倍配 `miterlimit=25` 又留住；
  手册 175 页那半张图（两条浅 V、一条默认一条 25）因此画得出。页尾「没有的」与 `HELIXLANG.md`
  未决里的 `miter limit=` 一并删掉。
- **`core=`**。TikZ 的 `double distance`（`pgfmanual-en-tikz-actions.tex:552`）数的
  不是两条线之间的空当，是第二遍那条芯的厚度：第一遍画 `2 × width + core`，所以边框永远是
  各一个线宽。键名叫 `core=` 而不叫 `double distance`，它说清改的是芯。不写时等于 `width`，
  整条三倍宽，五份金样与已有的十九张卡一个字节没动。没有 `double=` 时写它报错：没有芯可调。
  `KEY_NAMES` 顺手补了先前漏掉的 `double`、`join`、`fillrule`，只影响"你是不是想写……"的
  提示。`paths.md` 多一节「芯宽」：三条半径 32 的四分之一弧，线宽与芯宽依次 4/4、4/1、1/12，
  整条 12、9、14 宽。TikZ 的 `double distance between line centers` 与
  `double equal sign distance` 不做，记在页尾。
- **`bend` 的 `out=` / `in=` / `looseness=`**。TikZ 的 `to[out=…,in=…]` 是两个角，
  各管一端；`bend left=a` 是它的特例 `out=a, in=180−a`，而且带着 `relative`
  （`tikzlibrarytopaths.code.tex:36-39`）。这里之前只有对称的 `angle=`，两端往同一侧甩的 S 形
  根本写不出来。`angle=a` 现在收成 `out=a in=180−a`，所以老句子一个字节没动：五份金样与
  已经画好的十七张卡都没变，全绿而且不需要重出。两个角都从弦量，也就是 TikZ 的 `relative`；没有绝对角
  的开关，因为这里没有全局选项层。`looseness=` 乘同一个 `0.3915` 的臂长，那个系数是 PGF 为
  "`out` 与 `in` 差 90° 正好四分之一圆"选的（`pgfmanual-en-library-edges.tex:186`）。
  `paths.md` 多一节「转弯」：同一条 200 长的弦上一条对称弓形、一条只把 `in` 从 135 换成 −135
  的 S 形，两条路都收在同一对端点上。没做 `out looseness=` / `in looseness=` / `min distance=`。
- **`dashphase=`**。TikZ 的 `dash phase`（`pgfmanual-en-tikz-actions.tex:340`）：
  图案从第几段开始。SVG 的 `stroke-dashoffset` 数的正是"已经走过多少图案"，所以数照抄、
  不取反；写成条件属性，零相位与没有虚线时都不写。`paths.md` 的「虚线」多一张卡：三条
  200 长的线、图案 30，相位 0 开头是整段、10 是半段、20 是一段空。
- **`paths.md` 四张新卡：线宽、虚线、箭头、网格**。对着手册补空白，代码一行没动。
  「线宽」一条 8 宽的边框，中间压一条细虚线，把"描边以路径为中线"摊开：外沿多 4，面也从
  +4 才开始。「虚线」三条都是 200 长、图案都是 30：直的一条末端落在短划尽头，V 的一条两段
  各 100、拐角正落在第三段短划中间所以那一段跟着弯，第三条 0.5 的短划配圆端头成了点。
  「箭头」`bend` 两端的切线离弦 34°，末端的尖因此是斜的；虚线上的尖仍是实心（尖是一块
  单独的填色）。「网格」两角定框、`step=30`，四条边各压一条线——当时相位挂在两角的最小值
  上，手册挂原点（`pgfmanual-en-tikz-paths.tex:669`）；后来默认改回原点、另留
  `phase=corner`，这张卡现在两种都画。没做的几处
  （`dotted` 一族、`\path[tips]` 与另一套箭头形状、`grid [ystep=0]`）进了页尾「没有的」与
  `DESIGN.md` 的对照表。
- **`fillrule=`**。TikZ 的 `nonzero rule` / `even odd rule` 是两个开关
  （`pgfmanual-en-tikz-actions.tex:762`、`:804`），这里收成一个带值的键，默认 `nonzero`
  （SVG 的默认也是它）。能分辨两者的只有自穿路径，`paths.md` 因此多了一节「填充」：
  两个五角星，左边中心实、右边中心空。手册用它钻洞（一条路径里一个矩形一个圆），那要两段
  子路径，一条语句装不下，卡上写明偏离。第 15 章的语言能力到此全了。
- **`double=`**。照 TikZ 的 `double`：同一条路径画两遍，先整宽（`2 × width +
  芯宽`）描 `stroke=`，再按芯宽描 `double=` 的颜色（`pgfmanual-en-tikz-actions.tex:515-538`）。
  写出端为此多了一个口子 `put`，所有元素都从它出去，所以 `circle` / `rect` / 拐角 / 虚线 /
  端头不必各写一遍；填充只跟第一遍。芯宽当时跟着线宽走（TikZ 是 `double distance=`，初始
  0.6pt），这一轮补成 `core=`。`paths.md` 加了「双线」一节：左边一个双线的圆（两层
  轮廓），右边一对交叉线，亮的那条带背景边、从暗的上面过去。
- **`cap=rect`**。TikZ 的 `line cap` 三个值，之前只有 `butt` 与 `round`；第三个
  探出半个线宽、切方角，TikZ 叫 `rect`、SVG 叫 `square`（`pgfmanual-en-tikz-actions.tex:276`）。
  `paths.md` 的「描边」因此有三节，第一节照手册 175 页那三条 10pt 的线排：线宽 18，端点
  用两条细竖线标出（手册拿 1pt 白线画在条子上，这里画在条子底下，只从空隙里露）。
- **`join=` 与十倍上限**。TikZ 的 `line join` 三个值、初始 `miter`
  （`pgfmanual-en-tikz-actions.tex:294-296`），这里落成语句上的键，与 `cap=` 各管一处：
  `cap` 是两端，`join` 是拐角。miter 的尖一旦越过十倍线宽就改画 bevel，TikZ 把这个上限叫
  `miter limit`，初始 10（`:307`）；SVG 自己的默认是 4，所以每条描边都写
  `stroke-miterlimit="10"`——PGF 的 SVG 后端也这么写（`systemlayer/pgfsys-dvisvgm.def:30`）。
  五份金样与坐标页十七张卡只多了这一个属性：剥掉它与上一版逐字节相同。`paths.md` 多了
  「描边」两节：**接头**照手册 175 页那三条 V（同一个 `(0,0) -- ++(.5,1) -- ++(.5,-1)`，
  线宽 16 让三条在 240 的卡里刚好相接，手册是 10pt 挤在 1 厘米上），**尖角**用两条回折线
  比 8.8 倍与 14 倍：一条留着针，一条被切平。
- **`docs/topics/paths.md`**。手册第 14 章与第 15 章的对照页，八张卡：`### 一句一段`（一句一条连续路径，手册的 move-to 用分号代替）、
  `### 接不接`（一条语句的拐点按 miter 连，两条语句只是碰巧共点）、`### 收口`（`close`
  补起点那个角，写回坐标只有一半）、`### 四个点`（`curve` 与控制多边形）、`### 矩形`
  （手册的 `rectangle` 是路径算子，这里是语句）、`### 圆角`（`corner=` 是内缩量、一条语句
  一个值）、`### 圆与椭圆`（手册括号里是半径、这里是圆心）、`### 弧`（方向的读法）。
  页尾「没有的」记了 `grid` 相位、`miter limit=`、`parabola` 等不做项。
- **`arc` 的方向照 PGF**。`to` 大于 `from` 逆时针、小于顺时针，差按写出来的算，不折回一圈
  （`pgfcorepathconstruct.code.tex:276`）。改动四处：`compile.rs` 的 `arc_span` 交出带符号的
  差、`wedge` 的同一个键同一个读法（`0.5 ≤ |span| ≤ 359.5`）；`svg.rs` 的 `sweep-flag` 看
  符号、`large-arc` 看绝对值，`wedge` 的内弧取反；`geom.rs` 的 `sweep_of` 只剩一个减法。
  `0 → −90` 从此是顺时针的四分之一，`350 → 10` 是顺时针 340°（要短的 20° 写 `350 → 370`）。
  语料里没有负的差，五份金样与 17 张坐标图一个字节没动。
- **`cap=round` 不再顺带改拐角**（`src/svg.rs`）。原来写 `stroke-linecap="round"` 时也写
  `stroke-linejoin="round"`，而 `HELIXLANG.md` 的未决清单早写着"`cap=round` 只管端头，
  折角按 miter"。TikZ 的 `line cap` 与 `line join` 是两个键，SVG 的默认 join 也是 miter。
  `tests/golden/tree.svg` 与 `coverage.svg` 因此重出，其余三份不动。
- **两章的账**。手册第 14 章 55 个 `codeexample`、第 15 章 75 个。第 14 章能写的集中在
  move-to / line-to / cycle / curve / parabola / sin / cos / rect / corner / arc /
  grid / `-|`，约 30 例；不做的是 `to` 的 9 例、`let` 的 4 例、svg / plot 的 3 例、
  `\pgfextra` 与 soft path 的 3 例、`insert path` 等 5 例。
  第 15 章能写的是颜色、线宽、`cap`、`dash`、`arrow`、`fill` 与 `filldraw`，约 30 例；
  缺的只剩 `clip`、pattern、shading、`bounding box`，都是判过不做的（`line join`、
  `double`、`even odd rule` 这几轮补上了）。逐条归属见页尾与 `DESIGN.md` 的两张表。
  页上的卡按小节分在第 14 章与第 15 章两片里。
- **相对坐标 `+` 与 `++`**。`line` 的折线逐点从前一点量，`++` 走完更新
  基准点、`+` 不更新；`curve` 的四个点按手册三条基准（首控制点量起点、次控制点量终点、
  终点量起点）；`bend` 只收终点；`edges` 的一臂从块头起点量。只在一条路径内，
  `[relative]` 那种跨语句的作用域不收。
- **`cut=bold-italic` 作形状键**（`073207d`）。连字符两侧都是字母时并进一个词，`-` 后是
  数字仍是负号。行内 `{cut=bold-italic}` 本来就没坏，坏的是词法那两个出口不一致。
- **斜体换字面**（`96c040a`）。Arimo / Tinos 两族，八份子集与 Arial / Times New Roman
  逐字同宽；斜体不是把正体歪一下。
- **出图三条路**。SVG 是金样；PNG 默认浏览器、`--engine resvg` 给没有桌面环境的机器；
  PDF 默认浏览器、`--engine krilla`（独立 crate `tools/svg-pdf`，不进 `helixlang` 的
  依赖）。PDF 不作金样：页面尺寸随引擎变。
- **第 13 章的例子账**。手册这一章 50 个 `codeexample`，能写 21、不做 28、部分 1。
  最大的一块是相对坐标 10 例，已经补上；剩下的是通用交点 5 例、三维与重心 4 例、
  等价写法 5 例。`docs/topics/coordinates.md` 新增 `### 一步一步`、
  `### 多边形的顶点` 与 `### 连两个形状`（手册 141 页椭圆+圆那幅），`### 垂足` 按手册
  口径重画。
- **`tools/manual.py`**。`python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，
  `--find "…"` 搜词。依赖 `pymupdf`。
- **`dot` 要开墨，现在改成默认墨**。写了 `dot` 却一个墨键都不写时不再报错：一条语句没有
  `stroke=`、`fill=`、`style=`，形状里也没有 `text=`，就描一条 `stroke=text`；`point … dot`
  是 `fill=text`。`arrow=` 因此能单独写了（同 TikZ 的 `\draw[->]`），写了 `stroke=none` 再要
  箭头仍报错。`svg.rs` 两处 accent 兜底早已删掉，默认值现在只有 `palette::text()` 一处。
  规则在 `HELIXLANG.md` §2.3「默认墨」，理由与两家的做法在 `DESIGN.md`「墨」。
- **`ellipse`**。`ellipse (中心) size=(宽, 高)`，与 `rect` 同一个盒子：`size=`、字撑开、
  `fit` 三种写法；`name=` 的方位落在曲线上（`(e.east)` 是 `(cx + rx, cy)`，`(e.45)` 解
  `α² + β² = 1`）；`meet` 不收它，它没有单一半径。转过 `group rotate=` 时是四段三次贝塞尔
  ——SVG 的 `<ellipse>` 不能转。两条角的形式被拒（椭圆没有角可指）。`DESIGN.md`「椭圆」。
- **形状的尺寸与方位回头照 PGF 对了三处**（2026-12-10 第二轮）。椭圆字撑开时半轴乘 `√2`
  （`pgflibraryshapes.geometric.code.tex:39-40`），字框四角落在曲线上；写死 `size=` 时判
  的也是四角在不在曲线里，不再判"字框在不在盒子里"。圆与椭圆的角上方位落在边界上：
  `north_east` 是朝外接盒那个角的射线，`0.707107 ×` 半轴（`pgfmoduleshapes.code.tex:1286`），
  之前给的是盒角，在圆外 `0.41 r`。`anchor=` 与 `(名字.方位)` 共用这一处，椭圆挂角时
  放的是曲线上的点。`docs/topics/coordinates.md` 的「连两个形状」因此去掉 `size=`，
  由字撑开；`DESIGN.md`「椭圆」补了一张三家对照表（名字、尺寸、字撑开、角方位、任意角度）。
- **坐标页逐图对手册 137–152 页**。十七张卡一张一张对着 `codeexample` 与
  PDF 截图看，查出四处：`(r right above 0)` 落在斜射线穿出的边上，不是盒角（70×50 的
  盒子差十像素，肉眼看不出来；PGF 的 rectangle 角锚点写的就是 `\northeast`，
  `pgfmoduleshapes.code.tex:1065`），改成盒角，「从边上让开一段」那张图的虚线因此移了
  十像素；「两个数」补一个负 y 的点（手册 137 页第二个点落在网格下面）；「名字上的角度」
  原说"盒子与圆上方位词是角度的特例"，盒子的角词是盒角、只有正方形才在 45° 射线上；
  「一步一步」补一句手册那两张图为什么一模一样（都写了 `close`，偏移又正好是方框的
  下一个角）。「没有的」补 `$…$` 坐标算术与 `xyz polar`／`x=` `y=` 两条。
- **`AGENTS.md` 与 `docs/WRITING.md`**。前者是接手入口，后者是散文的规矩；`## 对照参考`
  五条写的是画图前先渲手册页、分清照抄构图与按语义自排。

## 三章的样例账（13–15 章）

按 `codeexample` 逐个数的：第 13 章 50 个（其中 2 个在手册源码里被整段注释掉了，实际 48）、
第 14 章 55 个、第 15 章 75 个，合计 178。判据是"同一张图能不能画出来"，不是"同一种写法"：
`canvas cs:` 的长名、`x=` / `y=`、单位算术这些，这里用另一种写法，图画得一样。

| 章 | 例 | 同图能画 | 不在语言里 |
| --- | --- | --- | --- |
| 13 Specifying Coordinates | 48 | 34 | 14 |
| 14 Syntax for Path Specifications | 55 | 30 | 25 |
| 15 Actions on Paths | 75 | 40 | 35 |

第 14 章那一列在收了 `parabola` 之后涨了 3（三个 `codeexample`：默认顶点、`bend pos` 那张、
`parabola height` 那张），又在收了 `sin` / `cos` 之后涨了 2（单段那张、交替拼整波那张），
现在只剩 `plot` 与 `to` 的其余写法不画。第 15 章那一列在收了命名线宽与命名虚线
之后涨了 14：七个线宽、十三个图案、以及 `on 2pt off 3pt on 4pt off 4pt` 那种多段图案现在都
有对应的写法；13 章在收了同一条 `line` 里的 `turn` 之后涨了 1（那张折返图）；15 章在收了
`group clip=` 之后涨了 1（`\begin{scope} \clip …` 那一例）；13 章又在收了坐标前的 `[shift=]`
之后涨了 1（`([xshift=3pt] 1,1)` 那张），又在收了形状自己的 `rotate=` 之后涨了 1（§13.5 末尾
那张综合图：四个形状三种线）。13、14 章那两列是按小节粗核的，复议时会有一两例的出入；
15 章这一轮逐个点过。

不在这儿的那些，按小节分：

- **13 章**：`xyz cs` 与 `x=` / `y=` 当基底（4）、单位算术
  `(2cm,-5mm+2pt)`（1）、barycentric（1）、`(名字.tangent cs:…)`（1）、自定义坐标系（1）、
  `name intersections` 的通用版（1）、`[turn]` 接在弧、`bend`、`plot` 后面的四例（4）、
  `[relative]` 作用域（2）。
- **14 章**：一条语句里的 move-to（2）、路径中途改选项 `[rounded corners]` / `[color=]` 与作用域
  三种（3）、`insert path` 与 `append after command`（2）、一条语句两段曲线（1）、圆角只给一个角
  或给在圆上（3）、`svg`（1）、`every to` / `to path=` /
  `append after command`（4）、`foreach`（1）、`let` 的路径语法（4）、属性动画（1）、
  `\pgfextra`（2）、soft path（1）。
- **15 章**：`dash expand off`（1）、`double equal sign distance`（3）、`tips` 与箭头形状
  `-{Latex[…]}`（2）、pattern（3）、`shading=radial`（1）、`use as bounding box` 与
  `trim left` / `baseline`（6）、页面级的 clip 与 fading（2）、`preaction` / `postaction`（6）、
  `decorate` 与阴影（2）、`plot[smooth cycle]` 的双线（1）、`path picture`（2）、默认 `shade`
  的灰渐变（2）、PGF 的颜色混色 `red!20`（2）、一条语句里线段加圆（1）。

剩下的这些不是"同一样东西的另一种写法"：`clip`、`path picture`、`preaction` 是另外的输出模型；
`pattern` 要 SVG 的 `<pattern>`；`shading=radial` 要第二种 paint server；`use as bounding box`
是图与页的关系，不是图里的一条语句；`dash expand off` 要 decorations 重排图案。

判据仍是"同一张图能不能画出来"：`\draw[thick]` 与 `width=thick` 是同一张图，所以那七条线算
进来了；`\draw[dash dot]` 与 `dash=dash-dot` 也是同一张，所以那十三条也算。名字这一层原来
被当成"只是另一种写法"跳过了，现在补齐——手册用七条线、十三条线把这件事讲一遍，图上的差别
一眼能比，那两张图在这里也该画得出来（`docs/topics/paths.md` 的「线宽」「虚线」）。

**`[turn]` 那一组五例里，第一例现在能画了**（§13「Rotational Relative Coordinates」）：同一
条 `line` 里的 `turn` 读前两点的方向，所以 `(0,0) -- (1,1) -- ([turn]-45:1cm) --
([turn]-30:1cm)` 在这里是 `line (0,0) (100,100)…` 那一句。另外四例接的是**上一句**画完的
路径（弧、`bend`、`plot`），要每种语句各自报告自己的末端切向。见「未决」。

## 未决

- **第 14 章其余小节**。`bend` 的 `out` / `in` / `looseness` / `out looseness` /
  `in looseness` / `min distance` 都已落地；`sin` / `cos` 也在这一轮落了地，剩下的只有
  `plot` 与 `to` 的其余写法。其余逐例的归属见「三章的样例账」。
- **第 15 章剩下的都是判过不做的**：页面级的裁剪、pattern、`bounding box`、decorate、`path
  picture`、`preaction` / `postaction`、`shading=radial`、fading。颜色、`opacity=`、渐变与它的方向、
  七个别线宽、十三个虚线名字都已落地。逐例归属见「三章的样例账」。
- 两条提交标题是坏的：`53df6ed`（379 字符）、`073207d`（406 字符）。`git commit -F`
  的文件里 subject 后缺一个空行，git 把整段正文当成了标题。改要 rebase、hash 会变；
  没有远端，代价小，等决定。
- 相对坐标还差 `turn` 的跨语句用法（`to [bend left] (2,1) -- ([turn]0:1cm)`）。同一条
  `line` 里的 `turn` 已落地，读的是前两点的方向；接上一句要每种语句报告自己的末端切向。
  没有图真需要它之前不做。

## 下一轮的候选

- **明确不做**：自定义坐标系（要执行代码的钩子，与“坐标编译期折成数”冲突）、通用路径
  交点（采样答案随步长抖，与逐字节金样冲突）、`hxs --pdf`（`svgpdf` 的输入仍是 SVG
  文件，省不掉一次序列化）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时；Windows 读 TMP / TEMP，不读 TMPDIR
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ cargo fmt && cargo clippy --all-targets
$ python tools/manual.py 147 --panels          # 对照手册时
```

改完 `docs/topics/*.md` 里的图必须跑一次 `HXS_FILL=1`，SVG 由 `tests/topics.rs` 逐字节
绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；源码在
  `ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tikz-coordinates.tex`。第 14 章在 153–171 页
  （`pgfmanual-en-tikz-paths.tex`），第 15 章在 172–189 页（`pgfmanual-en-tikz-actions.tex`）。
- 这一轮的细节（字体度量、PDF 两条路的实测、krilla 的坑）在
  `.workbuddy/memory/2026-12-10.md`，该目录不入库。

## 这一轮踩过的

- **`ceil` 交出 −0，SVG 里印成 `-0`。** 相位的第一条线是 `((lo−tol)/step).ceil()·step`，
  框从 0 起时那个 `ceil` 是 `-0`，写出来 `M -0 -0`，与 `M 0 0` 差一个字节。要显式把 0 换回
  正零（`if k == 0.0 { 0.0 } else { k }`）。
- **`<!-- fig 名字 -->` 少了 `<!-- /fig -->` 会把后面的块吞掉。** `tests/topics.rs` 给每个
  代码块找"下面那个 marker 之后最近的 `<!-- /fig -->`"，所以一个没写收尾的 marker 会一路找
  到下下张图的收尾，把中间的块算成没有图。新加卡时先写空的 marker 与收尾两行，再
  `HXS_FILL=1` 填。
- **`trim_ends` 的"toward"是路径上下一个东西，不是下一个坐标。** 拐弯的一步里两者不同：
  按坐标拉，端点落在弦那一侧的边上，横的那一段会从盒子内部出发。第一版直接复用
  `pts[i ± 1]`，画出来才发现。
- **`-|` / `|-` 的拐点在画布上。** 转过 90° 的组里它仍是先横后竖（PGF 拼的是 `\pgf@x` /
  `\pgf@y`）；同一句里 `++` 量的却是组自己的横轴。测试第一版按"跟着组转"写，跑出来才发现
  两件事的依据不同。
- **转过的盒子是 `Item::Line`，不是 `Item::Path`。** `box_path` 走 `stroked`，四条直线于是
  落在折线那一支；写测试时先在 `Item::Path` 里找，找不到还以为没转。
- **`(r.0)` 是形状自己的 0°，不是页面上的东边。** 角度在 `u`/`v` 上读，形状转过 90° 之后
  `(r.0)` 指向页面上的北；第一版测试按"东边"写，跑出来才发现自己写错了期待。
- **python 的 `write_text` 在 Windows 会把整份文件写成 CRLF。** `tests/topics.rs` 逐字节比
  页面里的图，CRLF 于是报"两边一样长，却比不相等（行尾的空白？）"，而每一行看着都对。
  改文档用 `newline="\n"`，或者直接读写 bytes。
- **文档与代码说过两套话，是逐条对照翻出来的。** `HELIXLANG.md` 的未决清单写着"`cap=round`
  只管端头，折角按 miter"，`src/svg.rs` 却在 `cap=round` 时把 `linejoin` 也写成 round。
  两处都像是有意为之，只有拿手册的 `line cap` / `line join` 两个键去比，才知道该信哪一处
  （信文档）。改完金样会动两份，那是它们本来就画错了。
- 提交信息写成文件再 `git commit -F`，subject 后留一个空行；否则整段正文会顶掉标题。
- 不发明语法。`ref/` 里有 TikZ 与 CeTZ 的源码，先看它们怎么定形态，再落笔。
- **节点形状与路径算子是两套算法，同一个名字底下也要分开读。** PGF 的 `circle` 形状取字框
  的半对角线，`ellipse` 形状取两条半轴各乘 `√2`；椭圆那条初见像"同一个盒子换条曲线"，
  照盒子的算法抄下去，字的四角就在曲线外面。写形状的几何之前先把
  `pgfmoduleshapes.code.tex` 与 `pgflibraryshapes.geometric.code.tex` 里那一段读完。
- 说“没有图、没有测试、做不到”之前，先 grep `docs/topics/` 与 `tests/`。凭印象判过
  一次 `-|` 零张图，实际 `### 两条线的十字` 就是它。
- 画与手册对应的图，先用 `tools/manual.py` 渲那一页。示例常常画不出自己正文里那句话，
  这时自己排一张，并在提交信息里写明偏离在哪。
- **miter 的倍数看内角，不看转向角。** 一条浅浅的 V（两条臂的夹角 167°）倍数只有 1.006，
  回折的针（夹角 13°）才是 8.8：公式是 `1 / sin(内角 / 2)`。第一版按转向角读，想画的
  是尖，画出来是个圆顶，图上没有任何一处对得上正文。
- **SVG 的 miterlimit 默认 4，TikZ 是 10。** 属性不写，同一个尖在浏览器里比在 TikZ 里短
  一截；写成 10 之后 PGF 的 SVG 后端与这里说的是同一个数。

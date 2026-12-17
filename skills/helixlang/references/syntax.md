# 语法核心（对应 `docs/HELIXLANG.md` 的章节）

这份文件用于查一种写法的核心规则，不替代规范。章节号指向随 skill 打包的
`references/spec/HELIXLANG.md`（与上游 `docs/HELIXLANG.md` 逐字相同）；完整反例和边界见对应章节。

## 1 文件形态

| 规则 | 写法 | 规范 |
| --- | --- | --- |
| 后缀 `.hxs`，一行一条语句，**语句以 `;` 结尾** | `circle (0,0) r=10;` | §2.1 |
| 注释是 `//`，**不是 `#`**（`#` 留给 `#rrggbb` 颜色，写 `#` 注释会被读成颜色 + 注释） | `// 说明` | §2.1 |
| 标识符以 Unicode 字母或 `_` 开头，后续可为字母、数字、`_`；`-` 可连接以字母开头的词段。变量名不收连字符。数字 `-?[0-9]+(\.[0-9]*)?`，允许 `1.` | `left-node`、`r=12.5` | §2.1 |
| **没有单位**。1cm = 60，1mm = 6，1pt = 2.11，1in = 152.4（整门语言只有这一套换算） | TikZ 的 `5mm` → 写 `30` | §2.1 |
| y **向上**，与世界空间一致（写出 SVG 时才翻一次） | 图的上方 y 更大 | §2.1 |
| 中文可以写在字符串里；数学用 `math` 走 LaTeX 子集 | `text (0,0) "单位圆";` | §2.5 |

## 2 坐标

八种写法，同一个点（§2.1）：`(12, 40)`、`(30:60)` 极坐标、`(名字)`、`(名字, t)` 路径上的弧长比例、
`(frame.west)` 锚点、`(frame.30)` 形状边界上按角度、`(名字 below 42)` 相对摆放、`(o -| p)` 由它们算出来。

| 算子 | 结果 | 规范 |
| --- | --- | --- |
| `a -\| b` | `(b.x, a.y)` | §2.1 |
| `a \|- b` | `(a.x, b.y)` | §2.1 |
| `a + (dx, dy)` | 平移，右边只能是**一对字面数**，括号不能省 | §2.1 |
| `a ! t ! b` | `a + t·(b−a)`，`t` 可越界 | §2.1 |
| `a ! 1cm ! b` | 从 `a` 朝 `b` 走 60 | §2.1 |
| `b ! (a) ! (c)` | `a` 到直线 `bc` 的垂足，三个都要括号 | §2.1 |

- 算子**左结合**，右边是一个坐标原子；垂足按表中写法给出三个坐标。要留中间值就写一条 `point … name=x;`（§2.1）。
- 极坐标从**原点**量起，没有「绕某点」这一说；要绕就 `group at= rotate=`。半径负数报错（§2.1）。
- 路径上的一步：`++(dx, dy)` 走完**留在那儿**，`+(dx, dy)` 走完**退回上一处**（§2.2）。
  第一个点不能写 `++`；`circle`/`rect`/`text` 不收步子。
- 坐标自己的位移：`([shift=(10, 0)] 1, 1)`，只作用于这一个坐标（§2.1）。
- 变量与算式先替换成字面数，因此 `let dx=10;` 后可写 `(a + ($dx, 0))`（§2.9.1）。
- **这不是表达式**：`(2*$n, 0)` 是错的，要写 `($( 2 * $n ), 0)`（§2.1）。

## 3 语句（33 条，全表在 §2.2）

| 语句 | 最短写法 | 规范 |
| --- | --- | --- |
| `line` | `line <坐标> <坐标>… [close] 键…;` 两坐标间可写 `sin`/`cos`/`-\|`/`\|-` | §2.2 |
| `curve` | 三次贝塞尔，4 个点起，之后每 3 个一段 | §2.2 |
| `spline` | 过点曲线，控制点自动算，≥2 点 | §2.2 |
| `bend` | `bend <起> <终> [angle=|out= in=] 键…;` | §2.2 |
| `parabola` | `parabola <起> <终> [apex=|bendpos= height=] 键…;` | §2.2 |
| `brace` | 区间括号：`amp=` 尖离弦多远（**必须 > 0**），尖朝起点到终点的左法向；从左向右时朝上，`mirror` 换到另一侧 | §2.2 |
| `edges` | `edges <起> [公用键] { (<终>) 键…; … }`，至少一臂；空块报错 | §2.2 |
| `arc` | `arc [center=] r= from= to= 键…;` | §2.2 |
| `wedge` | `wedge center= inner= outer= from= to= 键…;` 环形扇区 | §2.2 |
| `rect` | `rect <角> <角> 键…;` / `rect <点> size=(w,h) [anchor=]` / `rect fit <坐标>… [pad=]` | §2.2 |
| `ellipse` | `ellipse <中心> size=(w,h) [anchor=]` / `ellipse fit …` | §2.2 |
| `chart` | `chart <角> <角> 键…;` 线性或 `logarithmic` 轴，折线的 `error=` 加 `fill=` 画误差带，`gap=` 限定相邻点的最大横坐标间距 | §2.13 |
| `grid` | `grid <角> <角> step=<n或(w,h)> [phase=origin\|corner] 键…;` | §2.2 |
| `circle` | `circle <心> r=<n>` / `circle <心> through=<名>` / `circle fit <坐标>… [pad=]` | §2.2 |
| `meet` | `meet (<名>) (<名>) [take=above\|below\|left\|right] name=…;` | §2.2 |
| `text` | `text <位置> <字符串或数> 键…;` | §2.2 |
| `math` | `math <位置> <公式字符串或数> [inline\|display] 键…;` | §2.2 |
| `boolean` | `boolean difference a b fill=accent;` 另有 union、intersection、xor | §2.2 |
| `project` | `project view=(20,30,0) line={p=(0,0,0) p=(1,2,3)};` | §2.2 |
| `pic` | `pic dot { circle (0,0) r=2; }` 在开头定义 | §2.2 |
| `usepic` | `usepic dot at=(20,30);` 按组变换放置，`at=(p,0.1) sloped upsidedown step=24 stop=0.9 above=10` 沿路径等距重复 | §2.2 |
| `row` | `row <左端> 键… { "文" ; math "式" ; … }` 每行共用基线，`\\` 换行，`matrix` 对齐各列。引号后的 `{size=18 color=warm}` 只改这一段，正文段还收 `face=` 和 `cut=` | §2.2 |
| `point` | `point <位置> name=<名> [dot] 键…;` 不可见坐标 | §2.2 |
| `tree` | `tree <位置> "Newick" depth=<n> [name=<节点前缀>] 键…;`。计时树用 `mode=chronogram`，带框树用 `mode=tidy`，`depth=` 为父子框横向间隔，`gap=` 为子树纵向间隔 | §2.6 |
| `group` | `group [style= at= rotate= sloped upsidedown scale= clip= name=] { … }` 作用域 + 变换 | §2.2 |
| `svg` | `svg "M0 0 H40 V20 Z" fill=accent;` 纵坐标向下，路径数据可跨行 | §4.3 |
| `paths` | `paths 键… { <形状>; … }` 几段子路径合成**一条**路径，只填/描一次，`name=` 供后续裁切 | §2.2 |
| `style` | `style <名> = 键…;` 命名样式 | §2.2 |
| `layer` | `layer <整数>;` 层号从 0 连续增加，每层须有图元（包括最后一层） | §2.2 |
| `spacing` | `spacing <n>[, <n>];` 相对摆放的默认距离（起始为 `60, 60`，两轴各 60；单数在斜向按斜长量） | §2.2 |
| `bbox` | `bbox <角> <角>;` 定纸，**只能一条**，不画东西 | §2.2 |
| `trim` | `trim left=<x> [right=<x>];` 切纸的左右 | §2.2 |
| `clip` | `clip (<名字>);` 管它**下面**的语句，只在顶层 | §2.2 |

两条不在 parser 里、在文本层先展开的写法：`let`（§2.9.1）与 `each`（§2.10.2）。
`let` 定义以 `;` 结尾，`each` 块的右花括号后不要求分号。`each` 可以写在组里。
`let` 写在顶层、组的前面，或写在 `each` 的副本内部；后者只在该副本中有效。

## 4 键：先问「这一句有没有笔画、有没有面」

开口直线或直角折线、`curve`、开口 `spline` 可写 `startborder=a endborder=b`，用命名闭合路径裁短两端（§2.3）。曲线沿相邻控制点或插值点的方向求交。

- 有笔画/有面：`stroke= fill= width= dash= opacity= pattern= shadow= fading= …`（全表 `references/keys.md`）。
- 只有字：`text` / `math` / `row` 共用 `color=`（墨）、`size=`（字号）、`anchor=`（`text`/`math`）、
  `rotate=`（绕盒心）、`sloped`/`along`/`above=`/`below=`（`text`）、`bg=`+`inset=`（`text`/`math`）、`gap=`（`row`）。
  写了 `stroke=` / `fill=` / `width=` / `tips=` 报「has no stroke」「has no face」「has no path」（§2.5）。
- `text`、`math`、`row`、`point`、`tree` 没有箭头端点：`arrow=none` 可取消继承的箭头，启用箭头时报错（§2.3）。
- **淡写不写 `opacity=`**：`color=text_dim@0.4`。`text`/`math`/`row` 写 `opacity=` 直接报错（§2.5「一行字收哪几个键」）。
- 颜色：28 个名字（`references/palette.md`）、`名字@alpha`、`#rrggbb`、`#rrggbbaa`；渐变 `fill=a..b`。
- `width=` / `dash=` 也收名字：`width=thick`、`dash=dashed`（§2.3 键表尾部）。
- 键只写在**有落点**的语句上；`style=` 里的键照样按落点检查（§2.5）。

## 5 文字与公式

- `text` 不自动折行：换行写 `\n`，行距写死 1.2 倍字号（教程 01 与 §2.5）。
- `math` 收的是 **LaTeX 子集**，`\text{}`、`\color{}`、`\Huge` 会被**拒绝**（§2.5）。
  要在一行里混正文与公式，用 `row { "正文" ; math "\alpha" ; }`（§2.5）。
- `anchor=` 说这个点落在字盒的哪个方位：15 个词，`base_west` 是 `text` 的默认、`center` 是形状的默认。
- `text` 支持**行内样式**：`[字]{color=warm}`、`[字]{cut=bold}`，一段话里能给关键词单独上色或加粗
  （实测会拆成多个 `<text>` 元素，按 `textLength` 累加排下去）。代价是字面的 `[` 必须写 `\[`，
  否则报「must be followed by `{…}` to say how these words are styled」——这条 lint 现在能抓。`math` 不受影响，`\left[ … \right]` 正常。
- `bg=bg` 合法：左边键、右边颜色名，垫一块压住穿过它的线；**`rotate=`/`sloped`/`along` 与 `bg=` 同写报错**（§2.5）。
- 形状里的字用 `rect (点) size=… text="…"`（写下 `size=` 是精确尺寸；省略它才由字撑开，`minw=`/`minh=` 托底），§2.5。

## 6 数与算式

- `let 名字 = 算式;` 定一个数；坐标里写 `$名字` 才取到值（`$c` 是值，`$( … )` 是算式）。
- `let 名字 = 算式 for 个数;` 定**一列**数，配 `$i`（从 1 起，保留名，`let i` 报错）。
- `let xs = 30 + $t:pos * 50 for $t;` 逐行换算横坐标。用 `let curve = points($xs, $ys);` 把两列等长的有限数配成一条折线，`line $curve;` 按行序绘制。表中已是坐标时用 `points($t, x, y)`（§2.10.1）。
- 算式里能写：数、`$名字`、`+ - * /`、括号、负号，以及
  `min max clamp abs round floor ceil sin cos tan atan2 sqrt ln log10 exp`、`width( $一句, 字号 )`。
  **三角函数收度、`atan2` 还度**（§2.9.1）。
- 一条语句里出现序列（一列数），就**复制成 N 条**，标量每份同值；多列必须等长（§2.10）。
- `each $x, $t in (…), (…), … { … }`：文件里写死的一列值，**一轮展开**，可嵌任意语句，
  变量只在块里有效；要单独成句、不能嵌套、可放进 `group`（§2.10.2）。
- `hxs fig.hxs --data t.tsv` 把表读进 `$t`（表名 = 文件 stem），字段 `$t:col`（§2.9.4）。
  skill 的 `render.mjs --data t.tsv` 做同一件事，出图逐字节一致；点、折线、词这类变量桶用
  导入接口 `loadCompiler().compile(src, data)`，`data` 是 `{"tables":…,"vars":…}`，
  形状见 `docs/gallery/README.md`。命令行传不了时，把数据写进文件（`each` 或 `let`）。

## 7 次序与纸

- **后画的压住先画的**；页面靠 `layer` 分层（`layer 0;` 在底、`layer 1;` 在上一摞），
  不写 layer 就都在 0 层（§2.11）。
- 一条语句画**一条路径**；断开就另写一句（两段各自描边，相接处不是拐角）；`close` 才收口（§2.2）。
- 纸的大小由**墨**量出来；要固定尺寸写 `bbox (0,0) (800,540);`（一条就够，第二条报错），
  `trim left= right=` 切左右；墨盒可读回：`ink.north_east`（§2.2）。
- `clip (名);` 只管它下面的语句、只在顶层；组里要裁写 `group clip=名 { … }`（§2.2）。

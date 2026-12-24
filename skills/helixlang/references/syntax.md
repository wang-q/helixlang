# 语法核心（对应 `docs/HELIXLANG.md` 的章节）

这份文件用于查一种写法的核心规则，不替代规范。章节号指向随 skill 打包的
`references/spec/HELIXLANG.md`（提取自上游 `docs/HELIXLANG.md`，链接按包内路径调整）；完整反例和边界见对应章节。

## 1 文件形态

| 规则 | 写法 | 规范 |
| --- | --- | --- |
| 后缀 `.hxs`，可跨行，普通语句以 `;` 结尾，块语句的 `}` 后可加一个 `;` | `circle [0,0] r=10;` | §2.1 |
| 文件末尾的结果表达式不带分号 | `10 as @x; @x + 1` 返回整数 11 | §2.9 |
| 行尾注释以 `//` 开头。`#` 在颜色值中引出 `#rrggbb` 或 `#rrggbbaa`，用它写注释会报语法错误 | `// 说明` | §2.1 |
| 标识符以 Unicode 字母或 `_` 开头，后续可为字母、数字、`_`；`-` 可连接以字母开头的词段。变量名不收连字符。小数点两边都要有数字，可写 `1.2e-3` | `left-node`、`r=12.5` | §2.1 |
| 表达式中的长度用逻辑像素。1cm = 60，1mm = 6，1pt ≈ 2.11，1in = 152.4。写长度时先换算成数值 | TikZ 的 `5mm` → 写 `30` | §2.1 |
| y **向上**，与世界空间一致（写出 SVG 时才翻一次） | 图的上方 y 更大 | §2.1 |
| 中文可以写在字符串里；数学用 `math` 走 LaTeX 子集 | `text [0,0] "单位圆";` | §2.5 |

## 2 坐标

点用两项数组 `[x,y]`。横坐标在前，纵坐标在后。`[12,40] as @p;` 之后，
`circle @p r=2;` 和 `circle [12,40] r=2;` 画出同一个圆。
`"a"` 引用图稿中 `name=a` 的对象，`@a` 读取表达式的绑定。自动裁边仍适用于命名图形。

| 表达式 | 含义 |
| --- | --- |
| `polar(30,60)` | 从原点出发，角度用度，半径用逻辑像素且不能为负 |
| `anchor("frame","west")`、`anchor("frame",30)` | 指定锚点或按角度取形状边界 |
| `on_path("s",0.5)` | 沿路径弧长取中点，保留切向 |
| `beside("a","below",42)` | 从边界向下量 42，省略距离沿用 `spacing` |
| `xy("a","b")` | 横坐标取自 a，纵坐标取自 b |
| `offset(@p,[10,0])` | 把点向右移 10 |
| `lerp("a","b",0.3)` | 由 a 到 b 的三成处，比例可越界 |
| `toward("a","b",60,90)` | 从 a 朝 b 的方向逆时针转 90 度，走 60。此函数与 `lerp` 都可省略末尾角度 |
| `foot("a","b","c")` | 从 a 向直线 bc 作垂线，取垂足 |

- 数值点计算得到的数组可用 `as [@x,@y]` 解构。涉及形状名、路径位置和步进的记录用 `as @p` 整体绑定，
  解构取到的是 `op` 和 `args` 两个字段。要保留切向，写 `text @p "A" sloped above=5;`，其中 `@p` 是 `on_path` 的结果。
  `offset` 按坐标轴移动点，结果不带切向。
- 管道 `|` 默认把左值传给右边调用的第一项。`"a" | xy("b")` 取 a 的横坐标和 b 的纵坐标。
  本层有 `_` 时只传到占位处，`"a" | xy("b",_)` 等价于 `xy("b","a")`。多步取点见[标注模板](../templates/34-pipe.hxs)。
- `line [0,0] relative([20,0]) advance([0,10]);` 的终点为 `[0,10]`。`relative` 保留参考点，
  `advance` 更新参考点。这两个函数都需要路径已有起点。`polar(45,20) | turn()` 按到达方向转弯，
  写在 `line` 开头时接着上一笔的末端画。
- `line [0,0] cosine [30,40];` 画四分之一周期。`cos(0)` 仍是公共余弦函数。
- 圆括号用于分组与调用。后一个参数以 `(`、`+`、`-` 开头时用表达式块分开，例如 `text @p {-1};`。

管道也能调用自己定义的函数（§2.9）。下面的 `@raise` 把路径中点向上移 8，文字的基线中点落在 `[40,8]`。

```hxs
((p,dy) => offset(@p,[0,@dy])) as @raise;
line [0,0] [80,0] name=s;
text on_path("s",0.5) | @raise(8) "50%" anchor=base;
```

## 3 语句（34 条，全表在 §2.2）

| 语句 | 最短写法 | 规范 |
| --- | --- | --- |
| `line` | `line <坐标> <坐标>… [close] 键…;` 两坐标间可写 `sine`/`cosine`/`hv`/`vh` | §2.2 |
| `curve` | 三次贝塞尔，4 个点起，之后每 3 个一段 | §2.2 |
| `spline` | 过点曲线，控制点自动算，≥2 点 | §2.2 |
| `bend` | `bend <起> <终> [angle=\|out= in=] 键…;` | §2.2 |
| `parabola` | `parabola <起> <终> [apex=\|bendpos= height=] 键…;` | §2.2 |
| `brace` | 区间括号：`amp=` 尖离弦多远（**必须 > 0**），尖朝起点到终点的左法向；从左向右时朝上，`mirror` 换到另一侧 | §2.2 |
| `edges` | `edges <起> [公用键] { <终> 键…; … }`，至少一臂；空块报错 | §2.2 |
| `arc` | `arc [center=] r= from= to= 键…;` | §2.2 |
| `wedge` | `wedge center= inner= outer= from= to= 键…;` 环形扇区 | §2.2 |
| `rect` | `rect <角> <角> 键…;` / `rect <点> size=[w,h] [anchor=]` / `rect fit <坐标>… [pad=]` | §2.2 |
| `ellipse` | `ellipse <中心> size=[w,h] [anchor=]` / `ellipse fit …` | §2.2 |
| `chart` | `chart <角> <角> 键…;` 线性或 `logarithmic` 轴，折线的 `error=` 加 `fill=` 画误差带，`gap=` 限定相邻点的最大横坐标间距 | §2.13 |
| `grid` | `grid <角> <角> step=<n或[w,h]> [phase=origin\|corner] 键…;` | §2.2 |
| `circle` | `circle <心> r=<n>` / `circle <心> through=<名>` / `circle fit <坐标>… [pad=]` | §2.2 |
| `meet` | `meet "<名>" "<名>" [take=above\|below\|left\|right] name=…;` | §2.2 |
| `text` | `text <位置> <字符串或数> 键…;` | §2.2 |
| `draw` | `draw text([0,0],"A") \| bg() \| inset(4);` 绘制一个文字图元。可先用 `as` 绑定再[多次绘制](../templates/35-draw.hxs) | §2.9.1 |
| `math` | `math <位置> <公式字符串或数> [inline\|display] 键…;` | §2.2 |
| `boolean` | `boolean difference "a" "b" fill=accent;` 两个区域名都用文本表达式。另有 union、intersection、xor | §2.2 |
| `project` | `project view=[20,30,0] line={p=[0,0,0] p=[1,2,3]};` | §2.2 |
| `pic` | `pic dot { circle [0,0] r=2; }` 在开头定义 | §2.2 |
| `usepic` | `usepic dot at=[20,30];` 按组变换放置，`at=on_path("p",0.1) sloped upsidedown step=24 stop=0.9 above=10` 沿路径等距重复 | §2.2 |
| `row` | `row <左端> 键… { "文" ; math "式" ; … }` 每行共用基线，`\\` 换行，`matrix` 对齐各列。引号后的 `{size=18 color=warm}` 只改这一段，正文段还收 `face=` 和 `cut=` | §2.2 |
| `point` | `point <位置> name=<名> [dot] 键…;` 不可见坐标 | §2.2 |
| `tree` | `tree <位置> "Newick" depth=<n> [name=<节点前缀>] 键…;`。计时树用 `mode=chronogram`，带框树用 `mode=tidy`，`depth=` 为父子框横向间隔，`gap=` 为子树纵向间隔 | §2.6 |
| `group` | `group [style= at= rotate= sloped upsidedown scale= clip= name=] { … }` 作用域 + 变换 | §2.2 |
| `svg` | `svg "M0 0 H40 V20 Z" fill=accent;` 纵坐标向下，路径数据可跨行，也可用文本表达式 | §4.3 |
| `paths` | `paths 键… { <形状>; … }` 几段子路径合成**一条**路径，只填/描一次，`name=` 供后续裁切 | §2.2 |
| `style` | `style <名> = 键…;` 命名样式 | §2.2 |
| `layer` | `layer <整数>;` 层号从 0 连续增加，每层须有图元（包括最后一层） | §2.2 |
| `spacing` | `spacing <n>;` 或 `spacing [dx,dy];` 相对摆放的默认距离（起始为 `[60,60]`，两轴各 60；单数在斜向按斜长量） | §2.2 |
| `bbox` | `bbox <角> <角>;` 定纸，**只能一条**，不画东西 | §2.2 |
| `trim` | `trim left=<x> [right=<x>];` 切纸的左右 | §2.2 |
| `clip` | `clip "<名字>";` 管它**下面**的语句，只在顶层 | §2.2 |

`表达式 as @名字;` 绑定一个值（§2.9）。`each 数组 as @项 { … }` 按数组顺序执行块内的绘图语句，
右花括号后不要求分号（§2.10.2）。组内或循环内的绑定在离开该组或本轮时失效。

## 4 键：先问「这一句有没有笔画、有没有面」

开口直线或直角折线、`curve`、开口 `spline` 可写 `startborder=a endborder=b`，用命名闭合路径裁短两端（§2.3）。曲线沿相邻控制点或插值点的方向求交。

- 有笔画/有面：`stroke= fill= width= dash= opacity= pattern= shadow= fading= …`（全表 `references/keys.md`）。
- 只有字：`text` / `math` / `row` 共用 `color=`（墨）、`size=`（字号）、`anchor=`（`text`/`math`）、
  `rotate=`（绕盒心）、`sloped`/`along`/`above=`/`below=`（`text`）、`bg=`+`inset=`（`text`/`math`）、`gap=`（`row`）。
  写了 `stroke=` / `fill=` / `width=` / `tips=` 报「has no stroke」「has no face」「has no path」（§2.5）。
- `text`、`math`、`row`、`point`、`tree` 没有箭头端点：`arrow=none` 可取消继承的箭头，启用箭头时报错（§2.3）。
- **淡写不写 `opacity=`**：`color=alpha("text_dim",0.4)`。`text`/`math`/`row` 写 `opacity=` 直接报错（§2.5「一行字收哪几个键」）。
- 颜色：28 个名字（`references/palette.md`）、`alpha("warm",0.5)`、`#rrggbb`、`#rrggbbaa`；渐变 `fill=["warm","accent"]`。
- 标注用 `label=["east","A"]`、`pin=[60,"A"]`，带选项写 `label={position="east" text="A" color="warm"}`。
- `width=` / `dash=` 也收名字：`width=thick`、`dash=dashed`（§2.3 键表尾部）。
- 键只写在**有落点**的语句上；`style=` 里的键照样按落点检查（§2.5）。

## 5 文字与公式

- `text` 不自动折行：换行写 `\n`，行距写死 1.2 倍字号（教程 01 与 §2.5）。
- 公式可用 `math [0,0] q(\tan\theta);`。单双引号里的 `\t`、`\n`、`\r` 会转义，写 `"\\tan\\theta"` 才保留命令。
  矩阵两行之间的 `\\` 在图稿里写成 `\\\\`。`q(…)` 里遇圆括号时用 `\(` 和 `\)`。
- `math` 收的是 **LaTeX 子集**，`\text{}`、`\color{}`、`\Huge` 会被**拒绝**（§2.5）。
  在一行里混排正文与公式用 `row [0,0] { "正文"; math q(\alpha); }`。两段都可写返回文本的表达式（§2.5）。
- `anchor=` 说这个点落在字盒的哪个方位：15 个词，`base_west` 是 `text` 的默认、`center` 是形状的默认。
- `text` 支持**行内样式**：`[字]{color=warm}`、`[字]{cut=bold}`，一段话里能给关键词单独上色或加粗
  （实测会拆成多个 `<text>` 元素，按 `textLength` 累加排下去）。代价是字面的 `[` 必须写 `\[`，
  否则报「must be followed by `{…}` to say how these words are styled」——这条 lint 现在能抓。`math` 不受影响，`\left[ … \right]` 正常。
- `bg=bg` 合法：左边键、右边颜色名，垫一块压住穿过它的线；**`rotate=`/`sloped`/`along` 与 `bg=` 同写报错**（§2.5）。
- 形状里的字用 `rect [x,y] size=… text="…"`（写下 `size=` 是精确尺寸；省略它才由字撑开，`minw=`/`minh=` 托底），§2.5。

## 6 表达式与数组

完整的 HelixExpr 程序可以原样运行。文件末尾的表达式返回一个值，末尾加分号则没有返回值。
`null` 返回空值。下例画两个圆并返回整数 30。

```hxs
[10,20] as @radii;
each @radii as @r { circle [0,0] r=@r; }
sum(@radii)
```

`tools/render.mjs` 将值写到标准输出。纯计算默认不生成 SVG。加 `--json` 后，
`has_drawing` 表示是否使用绘图语法，`result` 给出返回值的类型和显示文本。
无返回值时 `result` 为 JSON 的 `null`，空值对应 `{"type":"null","text":"null"}`。

图稿使用 HelixExpr 的表达式。绑定、数组和函数调用见 §2.9 至 §2.10。下面的三对数据各画一个点和一个标签。

```hxs
[[0,"A"],[40,"B"],[80,"C"]] as @labels;
each @labels as [@x,@label] {
    circle [@x,0] r=3 fill=if(@x > 0,"warm","accent");
    text [@x,10] @label anchor=base;
}
```

- `@x + 10 as @x;` 先读取原值，再从这里起使用新值。数组解构按位置绑定，项数要相同。
- 同一层的表达式语句共用作用域和计算额度。插入绘图语句后，先前定义的函数仍然读取定义时可见的值，
  后文对它的调用也按原来的参数个数检查（§2.9）。
- `range(3) | map(i => @i * 40) as @xs;` 得到 `[0,40,80]`。`item(@xs,-1)` 取末项，越界报错。
- `each` 可以嵌套。空数组执行零次，仍检查块体的语法和已知函数的参数个数。
  需要序号时写 `each @xs | count() | range() as @i { … }`，从零计数。
- 两列等长才能配对时用 `zip_strict(@xs,@ys)`。公共 `zip` 只保留较短一列的项数。
- `sin`、`cos`、`tan` 用弧度。角度用 `sin_deg`、`cos_deg`、`tan_deg`、`atan2_deg(y,x)`。
  `width("标题",14)` 以 UI 正体量单行纯文本宽度。`mix("warm","accent",0.5)` 返回颜色。
- 单引号、双引号中的变量名原样显示。写 `text [0,0] fmt("Depth: %(@v:.3)");` 可保留三位小数。
  直接给数值标签时，`fixed=3` 保留三位，`decimals=3` 删去多余末尾零。
- `hxs fig.hxs --data t.tsv` 和 `render.mjs fig.hxs --data t.tsv` 都把表读成行数组 `@t`。
  `line @t | map(r => [30 + @r:pos * 50,@r:depth]);` 按行序画折线。换成 `spline` 可画过点曲线，
  `curve` 的点列还要包含控制点。若要给每个点再画一个圆，先把点列绑定到 `@curve`，
  再写 `line @curve;` 和 `each @curve as @p { circle @p r=2; }`。
- `chart` 里的 `line={data=@t x="a" y="b"}` 按列名读当前可见的表。也可用 `data=@rows` 读其他行数组，
  或省去 `data`，直接给 `x=@xs y=@ys`。列须非空且等长。例见 `templates/31-chart.hxs`。
- 读取多张表时重复 `--data`，文件主名须互异。其他输入用导入接口
  `const compiler = await loadCompiler()`、`compiler.compile(src, {vars: {v: 1.25}})` 传入。
- Rust 的 `execute_with_row` 可以传入一条当前行，`@0` 取原行，`@1` 取第一列。
  命令行的 `--data` 把整张表传给图稿。要逐行取字段，写 `each @t as @r { text [0,@r:y] @r:label; }`。

## 7 次序与纸

- **后画的压住先画的**；页面靠 `layer` 分层（`layer 0;` 在底、`layer 1;` 在上一摞），
  不写 layer 就都在 0 层（§2.11）。
- 一条语句画**一条路径**；断开就另写一句（两段各自描边，相接处不是拐角）；`close` 才收口（§2.2）。
- 纸的大小由**墨**量出来；要固定尺寸写 `bbox [0,0] [800,540];`（一条就够，第二条报错），
  `trim left= right=` 切左右；墨盒可读回：`anchor("ink","north_east")`（§2.2）。
- `clip "名";` 只管它下面的语句、只在顶层；组里要裁写 `group clip=名 { … }`（§2.2）。

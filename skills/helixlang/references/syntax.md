# 语法核心（对应 `docs/HELIXLANG.md` 的章节）

章节号对应[总规范](spec/HELIXLANG.md)。查求值、布局和绘制规则用[规范目录](spec/README.md)，
查返回值、图元数和错误位置用[核验用例](spec/cases.md)。

## 1 文件形态

| 规则 | 写法 | 规范 |
| --- | --- | --- |
| 后缀 `.hxs`，可跨行，普通语句以 `;` 结尾，块语句的 `}` 后可加一个 `;` | `draw circle([0,0],10);` | §2.1 |
| 文件末尾的结果表达式不带分号 | `10 as @x; @x + 1` 返回整数 11 | §2.9 |
| 行尾注释以 `//` 开头。十六进制颜色也写成文本，如 `"#cc8844"` | `// 说明` | §2.1 |
| 标识符以 Unicode 字母或 `_` 开头，后续可为字母、数字、`_`；`-` 可连接以字母开头的词段。变量名不收连字符。小数点两边都要有数字，可写 `1.2e-3` | `left-node`、`r=12.5` | §2.1 |
| 表达式中的长度用逻辑像素。1cm = 60，1mm = 6，1pt ≈ 2.11，1in = 152.4。写长度时先换算成数值 | TikZ 的 `5mm` → 写 `30` | §2.1 |
| y **向上**，与世界空间一致（写出 SVG 时才翻一次） | 图的上方 y 更大 | §2.1 |
| 中文可以写在字符串里；数学用 `math` 走 LaTeX 子集 | `draw text([0,0],"单位圆");` | §2.5 |

在文件开头写 `import("plot.hxs") as @plot;`，从 WASM 内置的[绘图标准库](spec/FUNCTIONS.md#绘图标准库)按职责取函数。
例如[标记模板](../templates/36-import.hxs)用 `draw @plot:geom:dot("accent",6);`。在循环内反复调用的函数可先绑定到 `@jitter` 等变量。
少量数据可[写在图稿中](spec/data.md#在图稿中写表)。用 `@plot:data:rows(["id","x"],[["001",2],["002",3]]) as @rows;` 建表。
`import("./plot.hxs")` 指向项目文件，需要调用方提供虚拟文件表。参见[静态导入](spec/programs.md#静态导入)。

## 2 坐标

点用两项数组 `[x,y]`。横坐标在前，纵坐标在后。`[12,40] as @p;` 之后，
`draw circle(@p,2);` 和 `draw circle([12,40],2);` 画出同一个圆。
`"a"` 引用图稿中 `name="a"` 的对象，`@a` 读取表达式的绑定。自动裁边仍适用于命名图形。

| 表达式 | 含义 |
| --- | --- |
| `polar(30,60)` | 从原点出发，角度用度，半径用逻辑像素且不能为负 |
| `anchor("frame","west")`、`anchor("frame",30)` | 指定锚点或按角度取形状边界 |
| `on_path("s",0.5)` | 沿路径弧长取中点，保留切向 |
| `beside("a","below",42)` | 从边界向下量 42，省略距离沿用组的 `spacing`，初值 `[60,60]` |
| `xy("a","b")` | 横坐标取自 a，纵坐标取自 b |
| `offset(@p,[10,0])` | 把点向右移 10 |
| `lerp("a","b",0.3)` | 由 a 到 b 的三成处，比例可越界 |
| `toward("a","b",60,90)` | 从 a 朝 b 的方向逆时针转 90 度，走 60。此函数与 `lerp` 都可省略末尾角度 |
| `foot("a","b","c")` | 从 a 向直线 bc 作垂线，取垂足 |

- 数值点计算得到的数组可用 `as [@x,@y]` 解构。涉及形状名、路径位置和步进的记录用 `as @p` 整体绑定，
  解构取到的是 `op` 和 `args` 两个字段。要保留切向，写 `draw text(@p,"A", sloped=true, offset=5);`，其中 `@p` 是 `on_path` 的结果。
  `offset` 按坐标轴移动点，结果不带切向。
- 管道 `|` 默认把左值传给右边调用的第一项。`"a" | xy("b")` 取 a 的横坐标和 b 的纵坐标。
  本层有 `_` 时只传到占位处，`"a" | xy("b",_)` 等价于 `xy("b","a")`。多步取点见[标注模板](../templates/34-pipe.hxs)。
- `draw line([0,0],relative([20,0]),advance([0,10]));` 的终点为 `[0,10]`。`relative` 保留参考点，
  `advance` 更新参考点。这两个函数都需要路径已有起点。`polar(45,20) | turn()` 按到达方向转弯，
  写在 `line` 开头时接着上一笔的末端画。
- `draw line([0,0],cosine([30,40]));` 画四分之一周期。`cos(0)` 仍是公共余弦函数。
- 圆括号用于分组与调用。实参用逗号分开，例如 `draw text(@p,-1);`。

管道也能调用自己定义的函数（§2.9）。下面的 `@raise` 把路径中点向上移 8，文字的基线中点落在 `[40,8]`。

```hxs
((p,dy) => offset(@p,[0,@dy])) as @raise;
draw line([0,0],[80,0], name="s");
draw on_path("s",0.5) | @raise(8) | text("50%", anchor="base");
```

## 3 图形与指令

图形构造函数返回值。`[12,8] | circle(5, fill="warm")` 可以绑定到 `@dot`，用作参数或放进数组。
`draw @dot;` 才画出这个圆。以下表达式加上 `draw` 和末尾分号即可绘制，引用的名字要预先定义。

| 构造函数 | 图元表达式 | 用法 |
| --- | --- | --- |
| `line` | `line([0,0],hv([40,20]),[90,20])` | 折线。`hv` 先横后竖，`vh` 先竖后横，`sine` 和 `cosine` 各画四分之一周期。`close=true` 收口，`corner=4` 磨圆顶角。 |
| `curve` | `curve([0,0],[0,20],[30,20],[30,0])` | 三次贝塞尔曲线。第一段给起点、两个控制点和终点，之后每段再给两个控制点和终点。 |
| `spline` | `spline([[0,0],[24,36],[60,8]])` | 过点曲线。至少两个点，按邻点计算控制点。`via="hobby"` 和 `via="arc"` 另选算法。 |
| `bend` | `bend([0,0],[60,0], angle=30)` | 弯曲的边。`angle` 默认 30°，也可分别指定两个方向，如 `angle=[45,-135]`。`looseness` 调两臂长度。 |
| `parabola` | `parabola([0,0],[60,0], apex=[30,18])` | 抛物线。可用 `aspect=0.5, height=18` 代替 `apex` 指定顶点。 |
| `brace` | `brace([0,0],[60,0], amplitude=-8)` | 区间括号。`amplitude` 指定尖高和朝向，`aspect` 指定尖在弦上的比例，默认 0.5。 |
| `edges` | `edges([0,0],[[40,0],arm([40,30], angle=20)])` | 从同一起点画多条边。数组至少一项。每臂可单独命名，带 `angle` 的臂画成 `bend`。 |
| `arc` | `arc([0,0], r=30, angle=[0,90])` | 圆弧。半径须为正数。终角大于起角时逆时针画。省略圆心的 `arc()` 从上一笔末端起笔。 |
| `wedge` | `wedge([0,0], r=[8,30], angle=[0,90])` | 环形扇区。内半径可为零，须小于外半径。 |
| `rect` | `rect([0,0],[60,30], corner=4)` | 矩形。也可用 `rect([30,15], size=[60,30])`，或用 `rect(@points, fit=true)` 包住一组点。 |
| `ellipse` | `ellipse([30,15], size=[60,30])` | 椭圆。由外接盒、内文或 `fit=true` 确定大小。 |
| `chart` | `chart([0,0],[200,100]) \| line(x=[0,1], y=[3,4])` | 两角定坐标框。`x_axis`、`y_axis` 和系列都接收选项组。折线、散点、条形图和直方图见 §2.13。 |
| `grid` | `grid([0,0],[80,60],[20,10])` | 网格。步长可用一个数或 `[dx,dy]`，也可写在 `step` 里。`phase="corner"` 从给定框角起算。 |
| `circle` | `circle([0,0],12, name="a")` | 圆。半径也可以写成 `r=12`。`through="p"` 让圆经过命名点，`fit=true` 包住一组点。 |
| `meet` | `meet("a","b", take="above", name="c")` | 按方向或沿第一个对象从 1 起的序号取交点。只有一个交点时可省去 `take`。 |
| `text` | `text([0,0],"读入", bg=true, inset=4)` | 正文。可直接传数值。默认锚点 `base_west` 是基线左端，颜色用 `color`。 |
| `math` | `math([0,0],q(\alpha))` | 用 LaTeX 子集排公式。默认行间样式，行内样式加 `inline=true`。字号、颜色、方位与旋转同 `text`。 |
| `latex` | `latex([0,0],q(Area $\pi r^2$))` | 排[正文和公式](spec/text.md#latex-片段)。可用 `textwidth` 限宽，也可以放盒子、表格和列表。 |
| `chem` | `chem([0,0],"H2O")` | 排化学式或反应方程式，内容为字符串。字号、颜色、方位和行内样式同 `math`。 |
| `usepic` | `usepic("dot", at=[20,30])` | 放置 Rust 库注册的图块，变换同 `group`。按路径放置可用 `at=on_path("p",0.1), sloped=true, step=24`。 |
| `project` | `project(view=[20,30,0]) \| line(options() \| p([0,0,0]) \| p([10,20,30]))` | 三维投影。`point`、`line`、`face`、`text` 各接收一组选项。每次 `p` 添加一个三维点。 |
| `boolean` | `boolean("difference","a","b", fill="accent")` | 两个闭合区域做差。还可取 `"union"`、`"intersection"`、`"xor"`。 |
| `row` | `row([0,0],["值 ",math("x"),"\n",text("A", size=18)])` | 一行内各段共用基线。`"\n"` 换行，`matrix=true` 对齐各列。`gap` 给出段间距。 |
| `point` | `point([0,0],"p", dot=true)` | 登记命名坐标。省略 `dot=true` 时只登记位置。也可写 `point([0,0], name="p")`。 |
| `tree` | `tree([0,50],"(A,B);", depth=100, gap=24)` | Newick 树。`mode="chronogram"` 画计时树，`mode="tidy"` 画带框树，布局见 §2.6。 |
| `group` | `group(@items, at=[16,8], scale=2)` | 图元数组共用坐标系。用 `draw group() { … }` 写局部语句和绑定。 |
| `svg` | `svg("M0 0 H40 V20 Z", fill="accent")` | 读入 SVG 路径的 `d` 文本。纵坐标向下，数据可跨行，见[路径命令](spec/paths.md#svg-路径数据)。 |
| `paths` | `paths([rect([0,0],[30,20]),circle([30,10],10)], fill="warm")` | 把各子路径合成一条路径，统一填充和描边。也可写 `draw paths() { … }`。 |

下列指令决定何时绘制、如何展开以及图稿环境。绑定写 `表达式 as @名字;`。

| 指令 | 写法 | 作用 |
| --- | --- | --- |
| `draw` | `draw [0,0] \| circle(10, fill="warm");` | 在当前坐标系绘制一个图元值。`group` 和 `paths` 还可以带语句块。 |
| `each` | `each [8,24] as @x { draw circle([@x,0],4); }` | 按数组顺序执行语句块。每轮的局部绑定在离开该轮时失效。 |
| `layer` | `layer 0;` | 层号从零连续增加。显式分层时每层至少有一个图元。 |
| `page` | `page options(bbox=[[0,0],[120,80]], left=10);` | 在顶层应用纸张设置。`bbox` 定画框，`left` 和 `right` 裁纸。至少给一项。 |

图块用 `group([circle([0,0],3)]) as @dot;` 保存，用 `draw @dot | with(at=[20,30]);` 放置。
`usepic` 只查找 Rust 库注册的图块，技能包和网页编辑器都用变量复用图块。
组内默认与外层共用绘图名。写 `ports=[]` 隐藏所有内部名字，写 `name="a",ports=["p"]` 后用 `"a.p"` 取点。
`group(columns=2,gap=12)` 按实际范围排成两列。每个直接子图形占一格，格子内的名字互不影响。
`group(crossings=["a","b"])` 在所有交点放置记号。重复组不能向外登记名字。
形状内的字号和内距不随组缩放，指定的框缩小后须仍能容纳文字或公式。
一列图元用 `map` 和 `group` 组合。每轮要执行多条语句或保留迭代序号时用 `each`。

组的 `at` 使用外层间距。`draw group(spacing=[90,30]) { … }` 设置组内的横向和纵向间距。
`spacing=60` 让斜向也沿指定方向量 60。`usepic` 放置时也接受 `spacing`。

## 4 图形选项

先写位置参数，再写命名参数。每个名字在一次调用中只能出现一次。`close=true` 开启标志，
`close=false` 关闭标志。两项取值用数组，如 `support=[12,0.5]` 和 `dash=[[3,2],1]`。
`options(stroke="accent", width=2) as @edge;` 保存默认选项。`style=@edge` 应用样式，图元自己的选项优先。
`with(@dot, fill="warm")` 与 `@dot | with(fill="warm")` 都返回改过填色的副本，原值不变。
`label`、`pin` 和图表系列按管道中的调用次序追加。
[选项表](keys.md)按用途列出参数和默认值。

- 描边可用 `stroke="accent", width="thick", dash="dashed"`，填色可用 `fill="#cc8844"`。
  渐变写 `fill=["warm","accent"]`，透明色写 `fill=alpha("warm",0.5)`。颜色名见[调色板](palette.md)。
- `line`、`curve` 和开口 `spline` 的两端可用 `startborder="a", endborder="b"`
  裁到命名闭合路径。曲线沿相邻控制点或插值点的方向求交。
- `arrow="end"` 在终点画默认三角形。`arrow=tip("Stealth", angle=60, side=10)` 指定形状和尺寸。
  两端分别设置时写 `arrow=[tip("to", at="start"), tip("Latex")]`，见[箭头规格](spec/arrows.md)。
- `mark("bar", at=0.5) as @tick;` 构造一枚居中的短杠。用 `mark=[@tick, @tick | with(distance=20)]`
  在中点和距起点 20 个逻辑像素处各放一道，见[路径上的记号](spec/arrows.md#路径上的记号)。
- 文字、公式和文字行使用 `color` 和 `size`。淡色文字写 `color=alpha("text_dim",0.4)`。
  这三类图元没有描边、填充面和箭头。`arrow="none"` 可以取消继承的箭头。
- 标注用 `label(["east","A"])`、`pin([60,"A"])`，带选项写
  `label(["east",text("A", color="warm")])`。
- `join`、`split` 等用作函数时保留 HelixExpr 的含义。描边连接用 `join`，分隔圆用 `split="下半段"`，
  取交点用 `take`，尺寸和轴界用 `min`、`max`，误差带的上界用 `upper`。

## 5 文字与公式

- 独立 `text` 用 `\n` 换行，行距为字号的 1.2 倍。形状中的段落可[按列宽折行](spec/text.md#形状内的换行与对齐)。
- [化学式与反应方程式](spec/HELIXLANG.md#化学式与反应方程式)用 `draw chem([0,0],"NH4+ + OH- -> NH3 + H2O");`。
  分隔加号两边留空格。混排和标注中写 `chem("Fe^3+")`，数字和正号一起排成上标。
- 公式可用 `draw math([0,0],q(\tan\theta));`。单双引号里的 `\t`、`\n`、`\r` 会转义，写 `"\\tan\\theta"` 才保留命令。
  矩阵两行之间的 `\\` 在图稿里写成 `\\\\`。`q(…)` 里遇圆括号时用 `\(` 和 `\)`。
- `math` 直接接收公式正文。`math([0,0],"x^2")` 与 `latex([0,0],q(\[x^2\]))` 都排行间公式。
  排行内公式用 `math([0,0],"x^2",inline=true)` 或 `latex([0,0],"$x^2$")`。两种入口的公式都拒绝 `\text{}`、`\color{}` 和 `\Huge`。
- 一行内混排可以写 `draw latex([0,0],q(正文 $\alpha$));`。
  各段分别取值或设置间距时用 `draw row([0,0],["正文",math(q(\alpha))]);`。
- `anchor` 说这个点落在字盒的哪个方位：15 个词，`base_west` 是 `text` 的默认、`center` 是形状的默认。
- 正文字符串里的行内样式仍写 `[字]{color=warm}`、`[字]{cut=bold}`。字面的 `[` 写成 `\[`。
  公式里的 `\left[ … \right]` 不受影响。
- `bg=true` 使用调色板的 `"bg"` 色，`bg="warm"` 另选颜色。带底色的标签不能旋转或沿路径排字。
- 形状内文写 `draw rect([30,20], text="读入");`。`size=[60,30]` 给定精确尺寸，
  省略时由文字确定大小，`min=[宽,高]` 限定下界。

## 6 表达式与数组

完整的 HelixExpr 程序可以原样运行。文件末尾的表达式返回一个值，末尾加分号则没有返回值。
`null` 返回空值。下例画两个圆并返回整数 30。

```hxs
[10,20] as @radii;
each @radii as @r { draw circle([0,0],@r); }
sum(@radii)
```

`tools/render.mjs` 将值写到标准输出。纯计算默认不生成 SVG。加 `--json` 后，
`has_drawing` 表示是否使用绘图语法，`result` 给出返回值的类型和显示文本。
无返回值时 `result` 为 JSON 的 `null`，空值对应 `{"type":"null","text":"null"}`。

图稿使用 HelixExpr 的表达式。绑定、数组和函数调用见 §2.9 至 §2.10。下面的三对数据各画一个点和一个标签。

```hxs
[[0,"A"],[40,"B"],[80,"C"]] as @labels;
each @labels as [@x,@label] {
    draw circle([@x,0],3, fill=if(@x > 0,"warm","accent"));
    draw text([@x,10],@label, anchor="base");
}
```

- `@x + 10 as @x;` 先读取原值，再从这里起使用新值。数组解构按位置绑定，项数要相同。
- 同一层的表达式语句共用作用域和计算额度。插入绘图语句后，先前定义的函数仍然读取定义时可见的值，
  后文对它的调用也按原来的参数个数检查（§2.9）。
- `range(3) | map(i => @i * 40) as @xs;` 得到 `[0,40,80]`。`item(@xs,-1)` 取末项，越界报错。
- `each` 可以嵌套。空数组执行零次，仍检查块体的语法和已知函数的参数个数。
  需要序号时写 `each @xs | count() | range() as @i { … }`，从零计数。
- 两列等长才能配对时用 `zip_strict(@xs,@ys)`。公共 `zip` 只保留较短一列的项数。
- `sin`、`cos`、`tan` 用弧度。用 `rad` 转换度数，如 `60 | rad() | cos()`。`atan2_deg(y,x)` 返回度数。
  `rotate`、`angle`、`polar` 直接用度数。用正切计算端点时，可[先检查余弦](spec/HELIXLANG.md#291-算术)。
  `width("标题",14)` 以 UI 正体量单行纯文本宽度。`mix("warm","accent",0.5)` 返回颜色。
- 单引号、双引号中的变量名原样显示。写 `draw text([0,0],fmt("Depth: %(@v:.3)"));` 可保留三位小数。
  直接给数值标签时，`fixed=3` 保留三位，`decimals=3` 删去多余末尾零。
- `hxs fig.hxs --data t.tsv` 和 `render.mjs fig.hxs --data t.tsv` 都把表读成行数组 `@t`。
  `draw @t | map(r => [30 + @r:pos * 50,@r:depth]) | line();` 按行序画折线。换成 `spline` 可画过点曲线，
  `curve` 的点列还要包含控制点。若要给每个点再画一个圆，先把点列绑定到 `@curve`，
  再写 `draw line(@curve);` 和 `each @curve as @p { draw circle(@p,2); }`。
- [图表](spec/chart.md#表与列)里的 `line(data=@t, x="a", y="b")` 按列名读当前可见的表。也可用 `data=@rows` 读其他行数组，
  或省去 `data`，直接给 `x=@xs, y=@ys`。列须非空且等长。例见 `templates/31-chart.hxs`。
- [固定组序](spec/chart.md#固定类别内的组序)时，分类轴给 `dodge=["A","B"]`，系列给 `dodge="B"`。`scatter` 的 `low`、`high` 是绝对端点，分类系列的 `labels` 是逐行文字。
- 数值轴的 [`window`](spec/chart.md#只裁切数据的视窗) 只裁切数据图元。`min` 和 `max` 仍要覆盖所有读数和误差端点。
- `bin_counts(@xs,@edges)` 对数组分箱。原生 `hxs --columns samples.tsv` 还可以用 `bin_counts(@samples,"x",@edges)`，WASM 里的表仍按记录数组读取。
- `bin_sums(@xs,@edges,@w) as @b;` 同时返回 `@b:count` 和 `@b:sum`。`@plot:stat:bin_means(@b)` 对空箱返回 `null`，`@plot:stat:bin_weights(@b)` 要求各行权重非负、总和为正且有限。
- 散点和矩形的 `tone` 用 `domain=[-1,0,9]` 给三个颜色逐一指定位置。传相同的数值与颜色给 `@plot:scale:color_bar`，零值在色条宽度的十分之一处。
- 读取多张表时重复 `--data`，文件主名须互异。其他输入用导入接口
  `const compiler = await loadCompiler()`、`compiler.compile(src, {vars: {v: 1.25}})` 传入。
- Rust 的 `execute_with_row` 可以传入一条当前行，`@0` 取原行，`@1` 取第一列。
  命令行的 `--data` 把整张表传给图稿。要逐行取字段，写 `each @t as @r { draw text([0,@r:y],@r:label); }`。

## 7 次序与纸张

- 同一层后画的内容盖住先画的内容。未指定 `layer` 时都在第 0 层。
- 一条路径中的直角与两次独立描边不同。折线收口写 `close=true`。
- 默认按图形占用范围定纸。`page options(bbox=[[0,0],[800,540]]);` 在开始绘图前固定纸张范围。
  `bbox` 也会计入执行 `page` 前已画出的内容，一份图稿只能执行一次带 `bbox` 的 `page`。
  `page options(left=10);` 把左边界裁到横坐标 10。`anchor("ink","north_east")` 读取裁纸前的画框右上角。
- `draw group(@items, clip="window");` 只裁切这一组图元。多条语句可写 `draw group(clip="window") { … }`。
  `group` 的 `spacing` 指定组内 `beside` 的默认间距，如 `draw group(@items, spacing=[56,32], clip="window");`。

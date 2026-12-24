# 诊断速查：报什么、为什么、怎么改

诊断的形状是 `file:行:列  message`（`src/syntax/ast.rs` 的 `Diag::fmt()`；文件名由 `render.mjs` 加）。
解析器会在语句边界尽量恢复并继续解析（规范 §6）。结构错误可能让后续内容无法可靠解析，
所以先读完当前列出的诊断，再修复后重新运行；新错误可能要到下一轮才会出现。

每一行说明都指到源码文件或规范章节。章节号在随 skill 打包的
`references/spec/HELIXLANG.md` 里能查；`src/…` 指上游 helixlang 仓库的源码，没有随 skill 打包，只作溯源。

## 1 语法和位置

先看报错的字符和它所在的位置。绘图语法的错误常以 `Invalid syntax here: expected` 开头，
表达式语法的错误常以 `Invalid expression syntax at` 开头。例如 `circle [1,3 r=2];` 中，解析器在 `r` 处停下，需要在它前面补 `]` 并删掉原来的 `]`。

| 消息（片段） | 出处 | 为什么 | 怎么改 |
| --- | --- | --- | --- |
| `Unexpected end of input` | §6 | 普通语句末尾少了分号，或绘图块未闭合 | 给 `circle [0,0] r=1` 补 `;`，给未闭合的块补 `}` |
| `` Unknown statement `node` `` | §6 | 语句名写错或误用了其他语言的命令 | 用 `point` 命名位置，用 `text` 排文字。语句表见 `references/syntax.md` §3 |
| `` Unknown key `widthq` (did you mean `width`?) `` | §6 | 键名拼错，编辑距离不超过 2 时给出建议 | 查 `references/keys.md` |
| `` but found `%` `` 或 `` but found `#` `` | §2.1 | 行首用 `%` 或 `#` 写注释 | 注释以 `//` 开头 |
| `` Invalid expression syntax at `r` `` | §2.1 | 把 `r=` 写在坐标数组里 | `circle [1,3] r=2;` |
| `` Invalid expression syntax at `,` `` | §2.1 | 仍写 `circle (1,3) r=2;`，分组括号中不能写数对 | `circle [1,3] r=2;` |
| `Polar radius cannot be negative` | §2.1 | `polar` 的半径小于零 | 给角度加 180°，用正半径。例如把 `polar(30,-5)` 写成 `polar(210,5)` |
| `` Use `@name` for a variable `` | §2.9 | 坐标里仍写 `$n` 或 `$(…)` | `10 as @n;` 之后直接写 `[2 * @n,0]` |
| `Expected a point [x,y]` | §2.1 | `offset("a",10)` 的位移缺少纵坐标分量 | `offset("a",[10,0])` |
| `` Wrong number of arguments at `xy` (Arity) `` | §2.1 | `xy("a")` 缺少第二个点 | `xy("a","b")` 取 a 的横坐标和 b 的纵坐标 |
| `` Wrong number of arguments at `anchor` (Arity) `` | §2.1 | 给锚点加了路径参数，如 `anchor("c","north",0.5)` | 锚点用 `anchor("c","north")`，路径中点用 `on_path("路径名",0.5)` |
| `` Invalid expression syntax at `mm` `` | §2.1 | 直接写了 `toward("a","b",3mm)` | 3mm 折成 18，写 `toward("a","b",18)`。按比例取点用 `lerp("a","b",0.5)` |
| `` Wrong operand type at `+` `` | §2.1 | `line [0,0] +[10,0];` 尝试把两个数组相加 | `line [0,0] relative([10,0]);` 保留参考点。要更新参考点，用 `advance([10,0])` |
| `` `advance` and `relative` measure from the previous point `` | §2.2 | 在没有参考点的位置写了路径步进 | 圆心直接写 `[10,0]`，从指定位置平移写 `offset("a",[10,0])` |
| `` but found `,` `` | §2.2 | 写成 `spacing 90,20;` 或 `size=24,8` | 用数组 `spacing [90,20];` 或 `size=[24,8]` |
| `` but found `:` `` | §2.5 | 用冒号把标注位置与文字隔开 | 写成 `label=["west","s"]`。带颜色时写 `label={position="west" text="s" color="warm"}` |
| `` The position of `label` takes a finite angle `` | §2.5 | 把 `beside` 的方向词 `left` 用作标注方位 | `beside("a","left",20)` 向左量距离，`label=["west","s"]` 把字放在左边 |
| `` Invalid expression syntax at `.` `` 或 `` but found `.` `` | §2.3 | 仍写 `fill=miss@0.3` 或 `fill=warm..bg` | 单色带不透明度写 `fill=alpha("miss",0.3)`，渐变用 `fill=["warm","bg"]` |
| `Color channels and opacity must be between 0 and 1` | §2.3 | `opacity=1.1` 或 `alpha("warm",1.1)` 超出范围 | 取 0 到 1，含两端。要限制输入可写 `opacity=@a \| clamp(0,1)` |
| `` `line` requires at least two coordinates; found 1 `` | §2.2 | 只写了一个点 | 再给一个终点，如 `line [1,1] [3,4];` |
| `` An `edges` block requires at least one valid arm `` | §2.2 | `edges` 块为空 | `edges [0,0] { [10,10]; }` |
| `` A `row` block requires at least one text or math piece `` | §2.5 | `row` 块为空 | `row [0,0] { "正文"; math q(\alpha); }` |
| `Expected text, got int` | §2.5 | 给 `row` 的段直接传了整数 | `3 as @n; row [0,0] { fmt("%(@n)"); }` |
| `SVG path: expected a number` | §4.3、§6 | 路径命令缺少数值参数 | 对照 `svg "M0 0 L2 3";` 检查坐标对。若位置指向 `@d`，检查该变量保存的路径文本 |
| `` `each` requires an array, got int `` | §2.10.2 | 把次数直接交给循环 | `each range(3) as @i { … }` 得到 0、1、2 |
| `Layer numbers must increase by one: currently on layer 0, cannot jump to layer 2` | `src/compile`（`layer` 连续性） | `layer 2;` 之前没有 `layer 1;` | 层号从 0 逐个加上去；把内容按"墨 / 字"重排成 0、1 两摞最省事 |
| `Layer 1 has no items` | `src/compile/mod.rs` | 新层开出后没有画图元就结束文件，或后面只有命名点等不画东西的语句 | 给这一层加图元，或删掉多余的 `layer` |
| `` Could not read this tree: Character N: Subtrees must be separated by `,`; found `x` `` | `src/data/newick.rs` | 叶名带空格却没加引号（空格在 Newick 里是分隔符） | 带空格的叶名用单引号括起来：`('Homo sapiens':0.05,…)` |
| `` `each` item 1 requires an array of exactly 2 elements `` | §2.10.2 | 循环项的结构与目标不一致 | `each [[10,"A"],[20,"B"]] as [@x,@label] { text [@x,0] @label; }` |

## 2 编译期：键没有落点

| 消息 | 出处 | 为什么 | 怎么改 |
| --- | --- | --- | --- |
| `has no stroke` | `src/compile/style/mod.rs` | 在 `text` / `math` / `row` 上写了 `stroke=`、`width=`、`dash=`、`cap=`、`join=`… | 字没有描边；要框就写 `rect [0,0] size=[50,24] text="…";` |
| `has no face` | `src/compile/style/mod.rs` | 同一批语句上写了 `fill=`、`pattern=`、`shadeangle=` | 同上；要给字垫色用 `bg=` |
| `` `tree` branches are open segments and have no face to fill `` | `src/compile/resolve/tree.rs` | 树枝是开路径，不接受面填充、图案或绕数规则 | 删除 `fill=`、`pattern=`、`patterncolor=`、`shading=`、`shadeangle=`、`fillrule=` |
| `` `trim` removes the whole figure `` | `src/compile/scene/frame.rs` | 左沿在右沿右边，或与右沿重合 | 让 `left < right`，保留正宽的纸张 |
| `` Text and math labels do not accept `opacity=`; put transparency on the color value. `` | `src/syntax/parse/` | 字没有 `opacity=` 这个键 | 写成 `color=alpha("text",0.5)` |
| `` No color named `lime` `` | `src/compile/style/mod.rs` | 颜色名拼错，接近已知名字时会提示 | 对着 `references/palette.md` 的 28 个名字用 |
| `has no path`（`tips=` 一类） | §2.5 的表 | 在字上写了只属于路径的键 | 删掉，或换一条真的路径语句 |

`point … dot` 允许 `fill=` / `stroke=` / `opacity=`；不带 `dot` 时非空墨色会报错。
其他描边、填充与文字专用键按点的规则报告“has nowhere to apply”（规范 §2.5「一行字收哪几个键」）。

## 3 表达式与变量

| 消息 | 出处 | 为什么 | 怎么改 |
| --- | --- | --- | --- |
| `` Use `expression as @name;` instead of `let` `` | §2.9 | 使用了旧绑定 | `10 as @r;` |
| `` Invalid expression syntax at `r` `` | §2.9 | `10 as r;` 的目标缺少 `@` | `10 as @r;` |
| `` Wrong number of arguments at `@f` (Arity) `` | §2.9 | 已定义 `(x => @x) as @f;`，调用时少写实参。空循环也检查这种调用 | 把 `@f()` 写成 `@f(1)`，或传入当前循环项 |
| `` Unknown name or function at `@i` `` | §2.9 | 没有绑定该名字，或引用处在定义的组、循环之外 | 先在引用所在的作用域中绑定。需要序号时写 `each range(3) as @i { … }` |
| `` `tan_deg` is undefined at an odd multiple of 90 degrees `` | §2.9.1 | 余弦的绝对值小于 `1e-6` | 换一个角度，或直接用两点确定竖直方向 |
| `Number is outside the drawable range` | §2.9.1 | 把无穷大、非数值或超过绘图精度范围的数交给坐标或长度 | 先检查除数、开方的参数和比例尺 |
| `Expected a number, got list` | §2.10 | 需要一个数的位置得到数组 | 用 `item(@xs,0)` 取一项，或用 `each` 逐项画 |
| `` `zip_strict` requires equal lengths `` | §2.10.1 | 两列长度不一致 | 核对过滤条件，或按行计算端点与颜色 |

## 4 公式诊断与画面问题

| 消息 | 出处 | 说明 |
| --- | --- | --- |
| `Formula typesetting failed: …` | §6 | ratex 排不了这段 LaTeX（`\text{}`、`\color{}`、`\Huge`、括号不配对）。**没有自动改法**：要么把公式换成子集内的写法，要么拆成 `text` + `math` 两段 |
| 图能编译、但位置不对 | — | 编译器不报。按「后画压先画」「坐标是算出来的」两条自查：先看 `layer`，再看是不是把 `-\|` 的方向弄反了 |
| 花括号的尖朝错了一边 | — | `brace` 的尖默认朝起点到终点的左法向。用 `mirror` 换到另一侧。`amp` 必须为正，写 `amp=-16` 会报 `must be greater than zero` |

## 5 改错的顺序（不要跳步）

1. 先把**全部**诊断读完，按行号从小到大改——一处错会连带报三处。
2. 只改被指出的那一处。诊断指到 `:列` 的，改那个 token；指到语句开头的，整条语句有问题。
3. 不认识的键/语句优先查表，不要猜一个近义词试。
4. 改完再跑一次；连续两轮同一行报错，就回到规范那一行读边界说明，不要继续猜。

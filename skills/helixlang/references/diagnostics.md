# 诊断速查：报什么、为什么、怎么改

诊断的形状是 `file:行:列  message`（`src/syntax/ast.rs` 的 `Diag::fmt()`；文件名由 `render.mjs` 加）。
解析器会在语句边界尽量恢复并继续解析（规范 §6）。结构错误可能让后续内容无法可靠解析，
所以先读完当前列出的诊断，再修复后重新运行；新错误可能要到下一轮才会出现。

每一行说明都指到源码文件或规范章节。章节号在随 skill 打包的
`references/spec/HELIXLANG.md` 里能查；`src/…` 指上游 helixlang 仓库的源码，没有随 skill 打包，只作溯源。

## 1 解析期

| 消息（片段） | 出处 | 为什么 | 怎么改 |
| --- | --- | --- | --- |
| `` Statement is missing a `;` `` | `src/syntax/parse/` | 语句没收尾 | 普通语句和块内各条语句以 `;` 结尾；`group` / `row` / `each` 的右花括号后不要求分号 |
| `` Unknown statement `node` `` | `src/syntax/parse/` | 拼错，或写了 TikZ 的命令（`\draw`、`\node`、`\foreach`）这里没有 | 对着 `references/syntax.md` §3 的 33 条查；TikZ 的名字一个都不通用 |
| `` Unknown key `widthq` (did you mean `width`?) `` | §6 的例子 | 键名拼错（编辑距离 ≤2 才给提示） | 查 `references/keys.md` |
| `` Unknown character `%` `` + `` Statement is missing a `;` `` | `src/syntax/parse/` | 注释写成了 `%` | 注释统一 `//` |
| `` A color is written `#rrggbb` or `#rrggbbaa` `` + `` Statement is missing a `;` `` | 实测 | 注释写成了 `#`（`#` 只给颜色） | 注释统一 `//` |
| `` `r` is a coordinate option key; write `r=…` `` | `src/syntax/parse/` | 把样式键塞进了坐标括号里 | 键写在坐标**后面**，不在 `( … )` 里 |
| `` Use `@name` for a variable `` | §2.9 | 坐标中仍写 `$n` 或 `$(…)` | `10 as @n;` 后直接写 `(2 * @n,0)` |
| `` `+` must be followed by a pair of numbers, written `(0, 6)` `` | `src/syntax/parse/` | 平移 `+` 右边缺少一对括起来的数（`a + 10`） | `(a + (10,0))` 或 `(a + (2 * @dx,0))` |
| `` `-\|` must be followed by a coordinate, such as `p` or `10, 20` ``（`\|-`、`!t!` 同形） | `src/syntax/parse/` | 算子右边不是一个坐标原子 | 写名字或一对数，不带自己的括号：`(o -\| p)`、`(a -\| 10, 20)` |
| `` Options before a coordinate accept only `shift=` / `xshift=` / `yshift=`, not `x=` `` | `src/syntax/parse/` | 方括号里写了别的东西 | `([shift=(10, 0)] 1, 1)` |
| `` A direction takes no `t`: `(name.direction)` is already a point `` | `src/syntax/parse/` | 把锚点当路径用 `(c.north, 0.5)` | 路径参数只给**路径**名；锚点直接就是点 |
| `` `!3mm!` uses an unknown unit. `!…!` has only two forms: a fraction `!0.5!`, or a length `!1cm!` (1cm = 60px) `` | `src/syntax/parse/` | `!…!` 只认比例或 `…cm` | TikZ 的单位换成数：1mm = 6 |
| `… is missing its closing delimiter`（如 `{what} is missing its closing delimiter`；`{ … }`、`( … )`） | `src/syntax/parse/` | 括号/引号不配对（引号里的 `\n` 不会改变源码行号） | 数一数括号；`each` 的块最容易漏 `}` |
| `` `line` needs at least two coordinates; here there is only 1 `` | `src/syntax/parse/` | 只写了一个点 | 两个点起步；或用 `turn` 那种从上一笔接着走 |
| `` `edges` needs at least one arm: write `(end) keys…;` inside the block `` | `src/syntax/parse/` | 块里没有任何边 | 至少写一个终点和它的键 |
| `` `row`'s `{ }` accepts only "…" and math "…", separated by `;` `` | `src/syntax/parse/` | 在 `row` 块里写了别的语句 | 只放字符串段与 `math "…"` |
| `` `each` requires an array, got int `` | §2.10.2 | 把次数直接交给循环 | `each range(3) as @i { … }` 得到 0、1、2 |
| `Layer numbers must increase by one: currently on layer 0, cannot jump to layer 2` | `src/compile`（`layer` 连续性） | `layer 2;` 之前没有 `layer 1;` | 层号从 0 逐个加上去；把内容按"墨 / 字"重排成 0、1 两摞最省事 |
| `Layer 1 has no items` | `src/compile/mod.rs` | 新层开出后没有画图元就结束文件，或后面只有命名点等不画东西的语句 | 给这一层加图元，或删掉多余的 `layer` |
| `` Could not read this tree: Character N: Subtrees must be separated by `,`; found `x` `` | `src/data/newick.rs` | 叶名带空格却没加引号（空格在 Newick 里是分隔符） | 带空格的叶名用单引号括起来：`('Homo sapiens':0.05,…)` |
| `` `each` item 1 requires an array of exactly 2 elements `` | §2.10.2 | 循环项的结构与目标不一致 | `each [[10,"A"],[20,"B"]] as [@x,@label] { text (@x,0) @label; }` |

## 2 编译期：键没有落点

| 消息 | 出处 | 为什么 | 怎么改 |
| --- | --- | --- | --- |
| `has no stroke` | `src/compile/style/mod.rs` | 在 `text` / `math` / `row` 上写了 `stroke=`、`width=`、`dash=`、`cap=`、`join=`… | 字没有描边；要框就写 `rect (点) size=… text="…"` |
| `has no face` | `src/compile/style/mod.rs` | 同一批语句上写了 `fill=`、`pattern=`、`shadeangle=` | 同上；要给字垫色用 `bg=` |
| `` `tree` branches are open segments and have no face to fill `` | `src/compile/resolve/tree.rs` | 树枝是开路径，不接受面填充、图案或绕数规则 | 删除 `fill=`、`pattern=`、`patterncolor=`、`shading=`、`shadeangle=`、`fillrule=` |
| `` `trim` removes the whole figure `` | `src/compile/scene/frame.rs` | 左沿在右沿右边，或与右沿重合 | 让 `left < right`，保留正宽的纸张 |
| `` Text and math labels do not accept `opacity=`; put transparency on the color value. `` | `src/syntax/parse/` | 字没有 `opacity=` 这个键 | 把 alpha 挂到颜色名上 |
| `` No color named `lime` `` | `src/path/tips.rs` | 颜色名拼错（提示里会给最近的名字） | 对着 `references/palette.md` 的 28 个名字用 |
| `has no path`（`tips=` 一类） | §2.5 的表 | 在字上写了只属于路径的键 | 删掉，或换一条真的路径语句 |

`point … dot` 允许 `fill=` / `stroke=` / `opacity=`；不带 `dot` 时非空墨色会报错。
其他描边、填充与文字专用键按点的规则报告“has nowhere to apply”（规范 §2.5「一行字收哪几个键」）。

## 3 算式与变量

| 消息 | 出处 | 为什么 | 怎么改 |
| --- | --- | --- | --- |
| `` Use `expression as @name;` instead of `let` `` | §2.9 | 使用了旧绑定 | `10 as @r;` |
| `` Invalid expression syntax at `r` `` | §2.9 | `10 as r;` 的目标缺少 `@` | `10 as @r;` |
| `` Unknown name or function at `@i` `` | §2.9 | 没有绑定该名字，或引用处在定义的组、循环之外 | 先在引用所在的作用域中绑定。需要序号时写 `each range(3) as @i { … }` |
| `` `tan_deg` is undefined at an odd multiple of 90 degrees `` | §2.9.1 | 余弦的绝对值小于 `1e-6` | 换一个角度，或直接用两点确定竖直方向 |
| `Number is outside the drawable range` | §2.9.1 | 把无穷大、非数值或超过绘图精度范围的数交给坐标或长度 | 先检查除数、开方的参数和比例尺 |
| `Expected a number, got list` | §2.10 | 需要一个数的位置得到数组 | 用 `item(@xs,0)` 取一项，或用 `each` 逐项画 |
| `` `zip_strict` requires equal lengths `` | §2.10.1 | 两列长度不一致 | 核对过滤条件，或按行计算端点与颜色 |

## 4 公式诊断与画面问题

| 消息 | 出处 | 说明 |
| --- | --- | --- |
| `Formula typesetting failed: …` | §6 | ratex 排不了这段 LaTeX（`\text{}`、`\color{}`、`\Huge`、括号不配对）。**没有自动改法**：要么把公式换成子集内的写法，要么拆成 `text` + `math` 两段 |
| 图能编译、但位置不对 | — | 编译器不报。按「后画压先画」「坐标是算出来的」两条自查：先看 `layer`，再看是不是把 `-|` 的方向弄反了 |
| 花括号的尖朝错了一边 | — | `brace` 的 `amp` 只能取正数，写 `amp=-16` 报「must be greater than 0」。尖朝起点到终点的左法向；只有水平向右时才朝上，`mirror` 换到另一侧。这个错编译得过去，只有看图能发现 |

## 5 改错的顺序（不要跳步）

1. 先把**全部**诊断读完，按行号从小到大改——一处错会连带报三处。
2. 只改被指出的那一处。诊断指到 `:列` 的，改那个 token；指到语句开头的，整条语句有问题。
3. 不认识的键/语句优先查表，不要猜一个近义词试。
4. 改完再跑一次；连续两轮同一行报错，就回到规范那一行读边界说明，不要继续猜。

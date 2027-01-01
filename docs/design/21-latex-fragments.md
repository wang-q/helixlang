# 21 从单个公式到 LaTeX 片段

图中一条标注可以含正文、表格和公式。给定内容、字体、字号和可用宽度后，编译器应能独立量出它的宽度、上高和下深，
再按基线或其他锚点放到图中。本文用这个条件划分 LaTeX 的支持范围。现有用法见[公式内容与错误](../HELIXLANG.md#公式内容与错误)。

## 统一入口

`math` 和 `latex` 都把完整输入交给[片段解析器](../ARCHITECTURE.md#公式与化学式)。`math` 以数学模式开始，省去一对公式定界符。
`latex` 以正文模式开始，定界符内使用同一个数学解析器。编译器保留求值后的原文，直接传入初始模式，
避免拼接定界符改变注释、反斜杠和报错位置。

| 输入位置 | 数学模式 | 正文模式中的等价写法 | 验收 |
| --- | --- | --- | --- |
| 独立公式，默认行间样式 | `math([x,y],q(\sum_i a_i))` | `latex([x,y],q(\[\sum_i a_i\]))` | 上下限、字号、基线和锚点相同 |
| 独立公式，行内样式 | `math([x,y],"x^2",inline=true)` | `latex([x,y],"$x^2$")` | 小数坐标、旋转和背景相同 |
| 混排行、标注、引线、分隔框 | `math("x^2")` | `latex("$x^2$")` | 外层按同一字盒放置，输出逐字节相同 |

初始模式决定可用命令。行间定界符 `\[…\]` 用于独立公式，行内仍用 `$…$` 和 `\(…\)`。
数学部分只检查数学命令，正文的 `\textbf` 不会随之进入数学命令表。
`chem` 把参数交给 [`\ce` 宏](20-chemistry.md#宏包与宿主的分工)，从 HelixTeX 片段树起共用同一条路径。

### 迁移与核对

1. 将片段语法连同命令、环境、错误位置和资源限制移入 HelixTeX。分别从两种模式读同一个公式，
   检查语法树、原文范围和错误字节。混合输入中的数学节点也在此时生成。
2. 将工作区已有的 HelixTeX 依赖从 `engine` 移到 `syntax`。独立绘制、行片段和标注共用一类已解析的输入。
   检查带中文、转义、管道和绑定的错误位置，检查依赖树与原生、WASM 两份锁文件。
3. 正文、列表、表格和公式由 `helixdraw-typeset` 排版。编译包把解析结果转成排版节点，
   放置量好的字盒。纯公式不经过正文行的像素取整。核对独立排版测试、图元坐标和多种写出结果。
4. 当前锁定的版本只提供公式解析接口，语法包保留片段模块的临时副本。
   按[跨仓库核对](#跨仓库核对)比对源码，用本地路径覆盖验证新版，原生与 WASM 使用同一版本。

[入口对照](../../tests/writers/fragments.rs)选取求和、根式和分式、成对定界符、矩阵四个公式，
各配三组锚点、旋转与底色选项和三种定界符。36 组结果逐项比较 IR、画框、SVG、HTML、PDF 和 PNG。
把公式移入旋转组里的标注和分隔框时，单个公式仍然直立，图注中的公式随整段正文旋转。
错误用例检查中文、反斜杠、注释、管道、`with` 和形状内的 `math` 字段。

## 两个边界

用 Tectonic 编译不写 `\usepackage` 的 `article`，在 `equation` 里放
`\begin{array}{rl} x^2&=4\\ y&=3\mbox{ min}\end{array}`。两列分别靠右和靠左，
`min` 是正体，前面留一个词间空格。把环境改成 `aligned` 会报未定义环境。
HelixTeX 0.1.0 能读 `aligned`，遇到 `array` 和 `\mbox` 会报错。选择语法时要逐项对照图稿用途。

在第一页用 `\ref` 和 `\pageref` 引用第二页这个公式的 `\label`，首轮得到两个 `??`。
辅助文件写入 `\newlabel{eq:sq}{{1}{2}}`，下一轮才能排出编号 1 和页码 2。
标注本身的字盒不决定编号和页码。[多页 PDF](../spec/output.md#页面与局部位图)接收已排好的各页，
没有为文档分配页码、移动浮动体或回填交叉引用的步骤。

## 实施次序

| 阶段 | 工作范围 | 验收方式 |
| --- | --- | --- |
| 一、公式内的局部排版 | 先做 `array` 和 `\mbox`。沿用 `math` 的检查、行内与行间样式和错误定位 | 同一输入依次核对语法树、字盒和 IR。用独立公式、上下标与标注对照 LaTeX，复测已支持的公式和化学式 |
| 二、独立片段 | 先用一条图注验证正文字体、分组和 `$…$`，再做指定宽度的段落、盒子、`tabular` 和列表 | 同样的内容用 `row`、`text` 和 `math` 组合，核对字宽、基线和锚点。另查自动折行、嵌套、列间距、空单元格和越界诊断 |
| 三、整篇文档 | 单独评估文档类、用户宏、章节、浮动体、脚注、自动分页和跨页引用 | 用两页的编号例子检验是否需要文档状态和多轮排版。进入此阶段前另定产品范围 |

第二阶段用 `latex` 接收片段。下面是一条图注的内容。

```latex
\textbf{Area.} A circle of radius $r$ has area $\pi r^2$.
```

普通 `text` 中的 `$` 仍是字面字符。`math` 仍只接受单个公式，`chem` 省去外层的 `\ce{…}`。
片段中的数学部分共用公式命令白名单。各入口都拒绝未知命令和环境，禁止借片段执行文件操作或定义用户宏。

## 第一阶段的分工

1. HelixTeX 读取列格式、单元格和盒内文字，保留源位置，检查分组、分隔符和工作量。
   `array` 从 `l`、`c`、`r`、竖线、`\hline` 和行距开始。短行可留空，多出的单元格在对应 `&` 处报错。
   `\mbox` 读取单行文字，保留有意义的首尾空格。盒内 `$…$` 中的定界符和行列只在该公式内有效。
   例如外面有 `\left(…\right)` 时，盒内仍须另写一对定界符才能使用 `\middle`。
2. [编译包](../../crates/helixlang-engine/src/math/tex.rs)从语法树构造排版节点，保留原文供诊断和源码映射。
   列格式和文字模式由解析器给出。编译器不替换源码，也不把拒绝的输入再交给另一种语法。
3. [公式排版包](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-typeset/src/engine/array.rs)按列量宽、按行共用基线，排出横线和竖线。
   同一段 `\mbox{min}` 放在基线和下标里，文字均用正文大小。盒外的数学字面不改变盒内说明文字。
4. [IR 与写出](../ARCHITECTURE.md#公式与化学式)沿用字形和线条。清掉输入原文后再写 SVG、HTML、PDF 和 PNG，
   输出应逐字节相同。终端沿用已有的公式诊断。

正文、混排行与公式共用 IR 的[基线与字盒](../ARCHITECTURE.md#基线与字盒)，文字表格与数学阵列共用表格几何。
排版包不依赖 HelixTeX，IR 和写出端不读取 LaTeX 命令。

## 第一阶段的测量

下面这条图稿用于临时联测。`q(…)` 里的四个反斜杠给公式传入两个。`x^2` 和 `y` 靠右，
两个等号靠左。上、下各有一条横线，两列之间有双竖线。

```hxs
draw math([0,80],q(\begin{array}{|r||l|}\hline x^2&=4\\\\[2pt]y&=3\mbox{ min}\\\\\hline\end{array}),size=20);
```

列格式只接受 `l`、`c`、`r`、竖线和空格。`p{…}`、`@{…}`、`*{…}{…}`、冒号和可选的纵向对齐均报错。
列数取各行实际写出的单元格数的最大值。列格式为 `ccc` 时，`1&2\\3` 只用两列，`1&2&\\3` 的首行显式多写一列。
短行只画到最后一个单元格右侧的列界。竖线在相邻的横线之间断开。解析和排版在展开前都按竖线数乘行数估算工作量。
例如 300 条竖线跨 300 行，单计竖线便超过 65,536 的上限。

用 Tectonic 的默认 `article` 文档类，在 10 pt 下逐个测量。将下面的公式换成待测输入，
从日志读取 `\wd0`、`\ht0` 和 `\dp0`。HelixLang 用 `math::typeset` 的 `MathStyle::Inline` 和字号 10
读取 `metrics.width`、`ascent` 和 `descent`。两边都以字号的十分之一为计数单位，图稿坐标没有换算成物理点。

```latex
\documentclass{article}
\begin{document}
\setbox0=\hbox{$\begin{array}{cc}1&2\\3&4\end{array}$}
\typeout{MEASURE \the\wd0\space \the\ht0\space \the\dp0}
\copy0
\end{document}
```

表中各项依次为宽度、上高、下深。阵列各行的改动都以第一行为起点。

| 输入 | LaTeX | HelixLang |
| --- | --- | --- |
| 两行两列，四格各一个数字 | 30.00003，14.5，9.5 | 30，14.5，9.5 |
| 两列之间加双竖线 | 32.00003，14.5，9.5 | 32，14.5，9.5 |
| 表顶、行间、表底各加一条横线 | 30.00003，15.09999，10.09999 | 30，15.1，10.1 |
| 第一行后写 `\\[-2pt]` | 30.00003，13.5，8.5 | 30，13.5，8.5 |
| 脚本样式中的单格 `1` | 15.00002，7.75，4.25 | 15，7.75，4.25 |
| `\mbox{ABC}`，正文或脚本样式 | 21.8，7.16，0.21999 | 21.8056，7.16，0.21 |
| `\mbox{ A B }` | 24.57，7.16，0 | 24.5834，7.16，0 |

23 组阵列中三项读数的最大差为 0.00005。9 组文字盒的最大差为 0.0134。
文字盒用内置 `Main-Regular` 的字宽，普通词间距为三分之一字号。首尾空格和中间的一个空格共占 10，
对照字体中为 9.99。连续普通空白合成一个空格。

单独排 `\mbox{jACf}` 时，`j` 向左伸出，`f` 向右伸出。字号 10 时，左侧多 0.55，右侧多约 0.664。
`A` 的顶端超出数学度量给出的上边缘约 0.327。文字上高和下深计入字形轮廓。
左右伸出的部分与阵列外侧竖线的半个线宽都计入[自动画框](../spec/ir.md#文字和公式)，不改变基线锚点或下一段的起点。

## 第二阶段的分工

`latex` 接收求值后的字符串，按[统一入口](#统一入口)处理。正文和公式可以在同一组中交替出现。

1. HelixTeX 读分组、文字命令、公式、盒子、表格和列表。正文中的 `\mbox{…}` 取正文的字体。
   数学模式中的 `\mbox` 仍受数学命令表约束，和 `array` 一样需要新版 HelixTeX。
2. 排版包用正文实际的字体和切面量字宽。一个公式、一个不可拆的词或一个盒子作为整体换行。
   指定 `textwidth` 时沿用形状正文的折点和标点规则，单个整体放不下就报告所需宽度。表格按列量宽，列表的续行与条目正文对齐。
3. 编译包用第一行基线和整块的上高、下深解释锚点。旋转时共用盒心。排好的正文、公式、表格线和项目符号
   分别使用 `Text`、`Math`、`Line` 和 `Circle`。写出端不读取片段源码。

先把上面的图注和 `row` 对照，段间距设为 0，按相同的字族、切面、字号和颜色比较逐段位置。
再加限宽、多行、旋转和嵌套，检查同一段内容换行后是否保留了原来的字面和基线。
错误用例涵盖不成对的分组、公式和环境、越界单元格、无法容纳的字盒及过深的嵌套。

用第一阶段的测量方法，将 `\hbox` 的内容改成 `\begin{tabular}{cc}1&2\\3&4\end{tabular}`。
LaTeX 给出 34.00003、14.5、9.5。`array` 的同一组数字宽 30.00003。两者每列各有两个留白，
`tabular` 每侧 6 pt，`array` 每侧 5 pt。只在两列间加一条竖线，宽度不变，双线增加 2 pt。
去掉两行的第二格，宽度为 17.00002，保留首行末尾的 `&` 时为 29.00002。
这些间距按 10 pt 的字号比例换算。文字仍用图稿的字体，列表和段落沿用图稿的行距。

### 第二阶段的核对结果

[图注测试](../../tests/writers/fragments.rs)把上面的 Area 图注与等价的 `row` 排在同一位置。
字号 17、衬线体、段间距 0 时，两者各产生六个图元，SVG、PDF、PNG 分别逐字节相同。
把整块片段放入单格 `row` 再旋转 22°，SVG 也与直接旋转片段相同。

把 `a b c` 重复 6,000 次，每次末尾加一个空格，最后接 `$x$`。从横坐标 9 开始排字号 12 的等宽字。
前 36,000 个字符共占 `36,000 × 0.6 × 12 = 259,200`，公式应从 259,209 开始。
逐词累加逻辑像素时得到了 259,288。按[整段的字宽](../ARCHITECTURE.md#基线与字盒)定位后，
三种字族、三种字号和八种长度组合出的 72 个样例都与对应的 `row` 输出相同。
定宽回归还检查整段刚好放下、减少一个逻辑像素和两端对齐时的最后一个词。

在 `\parbox[t]{3em}{X\\[2pt]Y}` 中，LaTeX 量出的下深为 14 pt。改为 `[b]` 时下深为 0，
上高从 6.83 增至 20.83 pt。两行基线相距 14 pt。HelixLang 的正文边界按图稿字体计算，
字号 10 时基线间距同为 14，写 `[-1pt]` 后为 11。在 `\\` 和 `[2pt]` 间留空格不改变结果。

LaTeX 量出的 `\mbox{A B}` 宽 17.91 pt，去掉空格后宽 14.58 pt。
把空格换成从 `%` 到行末的注释，下一行缩进后再写 B，量出的宽仍为 14.58 pt。
片段读取注释时也略去该换行和下一行的缩进。正文中的连续连字符按图稿原字符传给字体，
内置 ASCII 子集可以直接排 `a--b`。

## 跨仓库核对

原生和 WASM 的锁文件仍指向 crates.io 的 HelixTeX 0.1.0。这个版本只公开公式解析接口。
[兼容模块](../../crates/helixlang-syntax/src/tex/compat.rs)用它读公式。片段、命令表和内置宏包来自 HelixTeX 提交 `b4256c4`。
这次提交的 `src/` 与发布标签 `v0.1.2` 中的内容相同。
0.1.0 只能从错误消息取得字节位置，解析后也只能统计顶层公式节点。排版包会检查整棵节点树并累计工作量。
新版直接给出结构化诊断和公式展开后的工作量，超限的片段可以在语法阶段拒绝。
例如 `α+x\\y` 中的换行命令从字节 4 开始。0.1.0 没有给这个错误标位置，兼容模块只能指到公式开头。
新版保留换行命令的区间，放进中文图注和嵌套文字盒后仍能定位到第一个反斜杠。

两个仓库放在同一级。在 HelixLang 根目录从 HelixTeX 的 `v0.1.2` 标签提取源码，
逐字核对片段模块、命令表和宏包目录。提取时无需切换 HelixTeX 的工作分支。

```console
$ tex=$(mktemp -d)
$ git -C ../helixtex archive v0.1.2 | tar -x -C "$tex"
$ compat=crates/helixlang-syntax/src/tex/compat
$ cmp "$tex/src/fragment.rs" "$compat/fragment.rs"
$ cmp "$tex/src/commands.txt" "$compat/commands.txt"
$ diff -r "$tex/src/package" "$compat/package"
```

继续用提取的版本联测。要另测开发版，在下面这组命令前改用 `tex=$(realpath ../helixtex)`。
`--config` 只覆盖当次命令的依赖路径，`--locked` 保持锁文件不变。先检查两棵依赖树中的 HelixTeX 路径。
`helixtex_next` 让语法包直接使用该版本的片段接口。最后一条命令回到锁定的注册表版本和兼容模块。

```console
$ cargo test --locked --manifest-path "$tex/Cargo.toml"
$ local_tex="paths=['$tex']"
$ cargo --config "$local_tex" tree --locked -p helixlang-syntax | grep helixtex
$ cargo --config "$local_tex" tree --locked --manifest-path skills/helixlang/maintain/wasm/Cargo.toml | grep helixtex
$ (export RUSTFLAGS="--cfg helixtex_next" RUSTDOCFLAGS="--cfg helixtex_next"
   cargo clippy --config "$local_tex" --locked --workspace --all-targets -- -D warnings &&
   cargo --config "$local_tex" test --locked --workspace &&
   cargo --config "$local_tex" test --locked --test writers latex:: -- --ignored &&
   cargo --config "$local_tex" build --locked --release --target wasm32-unknown-unknown --target-dir target --manifest-path skills/helixlang/maintain/wasm/Cargo.toml &&
   node skills/helixlang/maintain/verify_golden.mjs --wasm target/wasm32-unknown-unknown/release/hxswasm.wasm)
$ cargo test --locked --workspace
```

[排版测试](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-typeset/tests/array.rs)直接构造节点，在 HelixDraw 仓库运行 `cargo test --locked -p helixdraw-typeset --test array`。
[跨仓库测试](../../tests/writers/latex.rs)用公开入口检查尺寸、字面、诊断和输出，联测时显式执行。
原生与 WASM 还可用上面的图稿对照完整 SVG。把列格式中的 `r` 换成 `p` 后，两端应在同一个字节位置报告列格式错误。
核对后可删除 `mktemp` 创建的临时目录。

正式接入时，在语法包的 `src/tex.rs` 直接导出 `helixtex::{fragment, parse}`。
更新依赖、删除兼容代码和启用测试的步骤见[迁移清单](../PLAN.md#先接入已发布的片段接口)。

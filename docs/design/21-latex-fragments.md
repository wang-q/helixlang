# 21 从单个公式到 LaTeX 片段

图中一条标注可以含正文、表格和公式。给定内容、字体、字号和可用宽度后，编译器应能独立量出它的宽度、上高和下深，
再按基线或其他锚点放到图中。本文用这个条件划分 LaTeX 的支持范围。现有用法见[公式内容与错误](../HELIXLANG.md#公式内容与错误)。

第一阶段的 `array` 和 `\mbox` 已在 HelixTeX 本地提交 `78cb0e3` 和 HelixLang 中联测。
原生与 WASM 构建仍锁定 crates.io 的 HelixTeX 0.1.0。下文的新语法只在[临时覆盖依赖](#跨仓库核对)时生效。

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

第二阶段拟用独立的片段入口。下例说明输入形式，尚未列入绘图语法。

```latex
\textbf{Area.} A circle of radius $r$ has area $\pi r^2$.
```

普通 `text` 中的 `$` 仍是字面字符。`math` 仍只接受单个公式，`chem` 沿用[化学记号](20-chemistry.md)。
片段中的数学部分共用公式命令白名单。各入口都拒绝未知命令和环境，禁止借片段执行文件操作或定义用户宏。

## 第一阶段的分工

1. HelixTeX 读取列格式、单元格和盒内文字，保留源位置，检查分组、分隔符和工作量。
   `array` 从 `l`、`c`、`r`、竖线、`\hline` 和行距开始。短行可留空，多出的单元格在对应 `&` 处报错。
   `\mbox` 读取单行文字，保留有意义的首尾空格。盒内 `$…$` 中的定界符和行列只在该公式内有效。
   例如外面有 `\left(…\right)` 时，盒内仍须另写一对定界符才能使用 `\middle`。
2. [编译包](../../crates/helixlang-engine/src/math/tex.rs)从语法树构造排版节点，保留原文供诊断和源码映射。
   列格式和文字模式由解析器给出。编译器不替换源码，也不把拒绝的输入再交给另一种语法。
3. [公式排版包](../../crates/helixlang-math/src/engine/array.rs)按列量宽、按行共用基线，排出横线和竖线。
   同一段 `\mbox{min}` 放在基线和下标里，文字均用正文大小。盒外的数学字面不改变盒内说明文字。
4. [IR 与写出](../ARCHITECTURE.md#公式与化学式)沿用字形和线条。清掉输入原文后再写 SVG、HTML、PDF 和 PNG，
   输出应逐字节相同。终端沿用已有的公式诊断。

片段先复用现有的[基线与字盒](../ARCHITECTURE.md#基线与字盒)。等正文和表格有相同的布局计算时，
再按实际共用的数据划分模块。排版包不依赖 HelixTeX，IR 和写出端不读取 LaTeX 命令。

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

## 跨仓库核对

两个仓库放在同一级。从 HelixLang 根目录运行下列命令，`--config` 只对本次调用生效。
用 `cargo tree` 检查解析包的路径，`--locked` 保证不会改写锁文件。

```console
$ (cd ../helixtex && cargo test --locked)
$ local_tex="paths=['$(realpath ../helixtex)']"
$ cargo --config "$local_tex" tree --locked -p helixlang-engine | grep helixtex
$ cargo --config "$local_tex" test --locked --workspace
$ cargo --config "$local_tex" test --locked --test writers latex:: -- --ignored
$ cargo --config "$local_tex" build --locked --release --target wasm32-unknown-unknown --target-dir target --manifest-path skills/helixlang/maintain/wasm/Cargo.toml
$ node skills/helixlang/maintain/verify_golden.mjs --wasm target/wasm32-unknown-unknown/release/hxswasm.wasm
$ cargo test --locked --workspace
```

[排版测试](../../crates/helixlang-math/tests/array.rs)直接构造节点，两种依赖配置都执行。
[跨仓库测试](../../tests/writers/latex.rs)用公开入口检查尺寸、字面、诊断和输出，联测时显式执行。
原生与 WASM 还可用上面的图稿对照完整 SVG。把列格式中的 `r` 换成 `p` 后，两端应在同一个字节位置报告列格式错误。
发布后按[更新 HelixTeX](../maintenance/README.md#更新-helixtex)同步原生与 WASM 的依赖，
去掉这组测试的 `#[ignore]`，再将生效的规则和图例写入规范。

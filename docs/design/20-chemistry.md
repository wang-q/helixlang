# 20 化学式、反应方程式与结构式

[公式与化学式](../ARCHITECTURE.md#公式与化学式)说明各包的分工。
[RaTeX 对照读数](#ratex-对照读数)记录使用 RaTeX 0.1.16 时的实验。

[`chem`](../HELIXLANG.md#化学式与反应方程式) 已支持化学式和反应方程式。二维结构式的开发暂缓，
[接键、分支与闭环实验](#二维结构式实验记录)保留在 Rust 测试中。

## 入口和核对方法

`chem("H2O")` 省略了 `latex(q(\ce{H2O}))` 中的命令名和最外面一对花括号。
两个入口都用[片段解析器](../ARCHITECTURE.md#公式与化学式)展开 mhchem 4.10 的 `\ce` 定义。`math(q(\ce{H2O}))` 在数学模式中调用同一个命令。
例如 `A ->[\delta] B` 中的 `\delta` 是箭头上方的希腊字母。把 `\ce` 放进分式，
分子和分母中的化学式随分式缩小。

| 步骤 | 核对方法 |
| --- | --- |
| 在片段解析器中装入原版 `mhchem.sty`，用[内置解释器](#宏包与宿主的分工)展开宏，再按普通公式解析 | 对照 mhchem 手册、MathJax 和 RaTeX 的共同输入。核对元素、电荷、条件和嵌套数学式的原文范围，检查未知命令和超限输入 |
| 把 `chem` 作为省略外层命令的入口，和 `latex`、`math` 共用语法树 | 用相同的内容比较独立图元、混排行、标注、引线和分隔框的字形、位置和输出。另查中文、转义、变量和 `with` 的诊断 |
| 由编译包把同一棵数学语法树转为排版节点 | 保留 33 组行内和行间金样，检查接键实验所用的元素位置，比较 SVG、HTML、PDF 和 PNG |
| 按[跨仓库核对](21-latex-fragments.md#跨仓库核对)分别用注册表和本地源码构建 | 比较原生和 WASM 的图稿和错误，核对两份锁文件及临时兼容模块的来源 |

`chem` 直接传递参数记号，不给字符串补写 `\ce{` 和 `}`。错误位置按原文计算。
例如在 `A ->[\bad] B` 中，未知命令从字节 5 开始，写成 `\ce{A ->[\bad] B}` 时从字节 9 开始。
在 `chem("Cl-")` 中，负号指向 `2..3`。在 `latex(q(\ce{Cl-}))` 和 `math(q(\ce{Cl-}))` 中，
把公式起点加到负号节点的区间两端，得到 `\ce{Cl-}` 内的 `6..7`。
这三种写法由[语法测试](../../crates/helixlang-syntax/tests/chem.rs)核对。

单独的 `\ce` 沿用外层公式样式，混入一段正文时用行内样式。公式定界符对样式的选择见[统一入口](21-latex-fragments.md#统一入口)。

### 宏包与宿主的分工

原版 `mhchem.sty` 中的宏处理 `\ce` 的反应分项、箭头状态、元素、上下标和化学键。
读到 `\RequirePackage{expl3}` 时，宏包解释器只核对包名，不加载 `expl3.sty`。
Rust 负责参数代入、分组和局部赋值，也实现了 mhchem 所用的 [`expl3` 子集](https://github.com/wang-q/helixtex/blob/v0.1.2/docs/COMMANDS.md#化学式与反应方程式)，
包括记号列表、条件判断、向前查看和正则匹配。
图稿中的命令仍按公开命令表检查，不能调用这些内部操作、写入宏定义、读取文件或运行外部程序。

mhchem 的一部分输出宏需要量字宽、调字体或调用图形包。用随包的 TeX 文件将这些输出操作接到现有的
公式命令，字盒尺寸由 `helixdraw-typeset` 计算。核对时先执行与化学无关的宏，再改变测试副本中的一处宏定义，
检查展开结果是否随之改变。原版文件另用 Tectonic 独立编译，核对公式的解释。

原版在 `version=4` 下接受 `Ca(OH2`、`Fe^3`、`A+B` 和 `1/0H2O`。
它排的是输入的记号，不能据此判定括号、离子或反应在化学上成立。KaTeX 和 MathJax 的 `\pu`
不在该文件中。两类实现的共同输入用于对照，按原包的定义判定命令范围。

## `chem` 的实现范围

带坐标的 `chem` 独立排一行，省略坐标时可放入 `row`、`label`、`pin` 或 `split`。
下面第一行的 Fe 排在平衡箭头上方，heat 排在下方。第二行的 NH₃ 与“产物”共用基线。

```hxs
draw chem([0,48],"N2 + 3H2 <=>[Fe][heat] 2NH3", size=24);
draw row([0,0],["产物 ",chem("NH3", color="accent")]);
```

[带坐标的图元](../../crates/helixlang-syntax/src/syntax/parse/graphic/mod.rs)在 `text` 字段中保留原文。执行 `draw` 时才解析这个字段，因而 `with(text="CO2")` 会按新内容排版。
无坐标的片段在构造时展开宏并解析公式，错误可定位到字符串内。片段的 `chem` 字段保存原文。
行内内容也可由宿主传入，因此在读取[图元记录](../HELIXLANG.md#图元记录与外部输入)时按同一套规则解析。

## 从宏展开到排版节点

1. [语法包](../../crates/helixlang-syntax/src/tex.rs)调用 `fragment::parse_argument("ce", …)`。
   `chem("H2O")` 和 `latex(q(\ce{H2O}))` 中的公式范围分别是 `0..3` 和 `4..7`。
   两棵公式树中的 H 都从公式开头的第 0 字节开始。`math(q(\ce{H2O}))` 的公式范围包括整条命令。
2. [编译包](../../crates/helixlang-engine/src/math.rs)沿用普通公式的片段转换。它接收已解析的正体字母、
   上下标、分式和箭头等节点，不再从化学记号构造第二套节点。各层传递的数据见[公式与化学式](../ARCHITECTURE.md#公式与化学式)。
3. [排版包](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-typeset/src/engine/mod.rs)按样式、字体和内容确定字盒。
   例如 `\bond{~}` 产生三条短横线，`\vcenter` 要把盒内的横线和盒子一起移到数学轴上。
   [排版测试](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-typeset/src/tests.rs)直接检查线条的实际位置。
   另按 `\DeclareMathSymbol` 中的字面与类别区分连字符和单键。相对 `AB`，`A\hyphen B` 和 `A{-}B`
   都增加约 1/3 em，`A-B` 增加约 7/9 em。
4. [集成测试](../../tests/chem.rs)比较两种写法的图元、基线和字形，另用 `math` 调用同一命令，
   按字节核对 SVG、HTML、PDF 和 PNG。终端预览沿用公式的报错规则。

## 原版与迁移结果

[随包的源文件](../../crates/helixlang-syntax/src/tex/compat/package/assets/README.md)与 CTAN 的 `mhchem.sty`
逐字节相同。核对时在独立 TeX 文档中用 `\usepackage[version=4]{mhchem}`，以 `\ce` 为单位取样。
这条载入命令只用于对照文档，图稿不能自行载入宏包。

| 样本 | 核对结果 |
| --- | --- |
| mhchem 4.10 手册源文件第 129 至 587 行，去重后 82 条 `\ce` 调用 | 在 Tectonic 和 HelixLang 中均能排版。最后一条保留外层 `aligned`。逐页对照元素、上下标、键和条件的位置。字体、间距和箭头长度由各自的排版器决定 |
| MathJax 和 RaTeX 共同使用的 88 条 `\ce` 输入 | 84 条成功，两条使用了原版没有的 `\ca`，两条在原版触发 `cf/unexpected-input`。HelixTeX 的对照表保留这四条错例 |
| 使用注册表依赖和使用本地 HelixTeX 的两次构建 | 两种 WASM 构建各核对 580 项，包含上面两批样本、三种入口的对照和错误输入。各取 106 幅图，与相应的原生 `hxs` 逐字节比对 SVG，结果一致 |
| [33 组金样](../../tests/golden/chem.tsv)，每组各排一次行内和行间 | 28 组的 SVG 摘要保持不变。三组的气体或沉淀箭头改用宏包指定的算子间距，另两组分别涉及斜体 `h` 和角度符号的上标位置 |

换用原版时改写了五处输入。加合物的分隔符改用句点，连续反应的箭头两侧加空格，希腊字母用 `\Delta`。
这三处的画面与旧版相同。光照和温度条件分别改用 `[$h\nu$]` 和 `[{80 $^\circ$C}]`。
支持的写法和错误边界见[语言规范](../HELIXLANG.md#化学式与反应方程式)。

## RaTeX 对照读数

本节各表记录 RaTeX 0.1.16 在 `math` 中执行 `\ce` 的行为。`chem` 接受的写法见[化学记号表](../HELIXLANG.md#化学式与反应方程式)。
下面三行分别排括号外的下标、带电粒子的反应和带两行条件的可逆反应。

```hxs
draw math([0, 120],q(\ce{Ca\(OH\)2}), size=24, color="#172033");
draw math([0,  65],q(\ce{NH4+ + OH- -> NH3 + H2O}), size=24, color="#172033");
draw math([0,   0],q(\ce{N2 + 3H2 <=>[Fe][heat] 2NH3}), size=24, color="#172033");
```

`q(…)` 里的圆括号写成 `\(` 和 `\)`。第一行也可写成 `draw math([0,120],"\\ce{Ca(OH)2}", size=24, color="#172033");`。
下表列的是字符串解开后交给 `\ce` 的内容，圆括号按原样列出。字符串的规则见[语言规范](../HELIXLANG.md)，公式的行内、行间样式见[文字、公式与标注](../spec/text.md)。

### 数字和正负号属于哪一项

以下读数取自 `math::typeset` 的行间样式，字号为 24，单位为逻辑像素。字形原点相对于公式左端的基线，纵坐标向上。
表中“升高”和“降低”都指字形基线的位置。

| 输入 | 实测结果 | 核对位置 |
| --- | --- | --- |
| `NH4+`、`Fe3+` | 数字降低 3.60，正号升高 10.47 | 两者都把数字排成下标 |
| `Fe^3+`、`Fe^{3+}` | 排成 Fe³⁺ | 三价铁离子的 3 和正号同在右上方 |
| `A+B->C`、`A + B -> C` | 前者的加号升高 10.47，后者的加号在基线上 | 分隔两种物质时给加号两边留空格 |
| `^{14}_{6}C` | 14 和 6 都在 C 左侧 | 4 和 6 的横坐标同为 9.60，纵坐标分别为 10.47 和 −5.93 |
| `CuSO4 * 5 H2O`、`1/2H2O` | 星号排成居中的点，分数上下排列 | 5 在基线上，水里的 2 在下方 |
| `Ag+(aq) + Cl-(aq) -> AgCl v` | 电荷升高，物态留在基线上，末尾有向下的箭头 | `v` 前有空格 |

mhchem 4.10 第 5 页用 `CrO4^2-` 排铬酸根。Typsium 0.3.2 第 2 页把下列四种输入排成相同的离子。
把它们逐一交给锁定的 RaTeX，结果分成三种。

| 输入 | 4 的位置 | 2 和负号的位置 |
| --- | --- | --- |
| `CrO4^2-`、`CrO_4^2-` | 下标 | 右上方，2 在负号前 |
| `CrO4-2` | 下标 | 基线上，负号在 2 前 |
| `CrO-2_4` | 下标，跟在 2 后 | 基线上，连字符在 2 前 |

四种写法在旧版 `math` 的 `\ce` 中都能编译。原先的 Rust 化学式解析器只接受其中的 `CrO4^2-`。

### 反应箭头和条件

用 `A` 和 `B` 夹住每一种箭头，分别核对 mhchem 第 10 页和 Typsium 第 4 页的图形。

| 输入中间的记号 | 在 `\ce` 中的结果 |
| --- | --- |
| `->`、`<-`、`<->` | 向右、向左、两端带箭头的单条直线 |
| `<-->` | 上下两条方向相反的完整箭头 |
| `<=>`、`<=>>`、`<<=>` | 上下两条半箭头，依次为等长、上长下短、上短下长 |
| `=>`、`<=`、`-/>`、`</-` | Typsium 画成箭头，RaTeX 的 `\ce` 把各个符号分开排 |

mhchem 第 11 页分别用化学式、文字和数学表达式标注条件。`A ->[H2O] B` 的 2 在箭头上方的 H 右下方。
`A ->[{text above}][{text below}] B` 保留词间空格。`A ->[$x$][$x_i$] B` 把带下标的项排在箭头下方。
当时的公式检查拒绝 `\text{hot}`。现在可以在 `\ce` 的参数中使用 `\text`，也可以写 `A ->[{hot}] B`。

把合成氨反应中的 `<=>` 换成下表的三种写法，其余内容和字号保持不变。

| 箭头与条件 | 整式宽度 | 基线上方高度 | 基线下方深度 | 生成物系数 2 的横坐标 |
| --- | ---: | ---: | ---: | ---: |
| `<=>` | 217.47 | 17.26 | 3.60 | 155.87 |
| `<=>[Fe][heat]` | 224.00 | 28.74 | 16.92 | 162.40 |
| `<=>[heat][Fe]` | 224.00 | 28.92 | 16.74 | 162.40 |

RaTeX 的 `ratex-layout/src/engine.rs` 中，`layout_xarrow` 分别量上下两项，按各自的字号折算宽度并加左右留白，
再和箭头的最小宽度一起取最大值。交换条件后，生成物起点不动。上下两行的高度和深度仍要分开量。
表中的宽度包括反应物和生成物，不能拿它当箭身长度。

### 报错发生在哪一层

| 交给 `math` 的表达式 | 结果 | 检查位置 |
| --- | --- | --- |
| `q(\ce{Ca(OH)2})` | 在内部左圆括号处报语法错 | HXS 读取 `q(…)` |
| `"\\ce{Ca(OH2}"` | 排出未闭合的左圆括号 | 字符串完整，公式排版接受这段内容 |
| `q(\ce{A ->[Fe B})` | 画出箭头，`[Fe B` 留在右侧基线上 | 缺右方括号没有触发条件标注 |
| `q(\ce{Fe^{3+})` | `Unexpected end of input in a macro argument` | RaTeX 读取缺右花括号的宏参数 |
| `q(\ce{A &-> B})` | `Expected 'EOF', got '&'` | Typsium 第 3 页的对齐点不能直接移入独立公式 |
| `q(\chemfig{H-O-H})` | `Undefined control sequence` | `\chemfig` 没有注册为公式命令 |

现在将同一段 `Ca(OH2` 直接写进 `chem` 也会排出左圆括号。缺少右花括号时仍报错。
字节偏移和图稿列号的换算见[字符串内的位置](../spec/diagnostics.md#字符串内的位置)。

## 从公式到连接位置

### RaTeX 接收和交付的内容

旧版核对以当时 `Cargo.lock` 的 `ratex-parser` 和 `ratex-layout` 0.1.16 为准。两者的默认特性都含 `mhchem`，
后者还把该特性传给前者。`ratex-parser/src/mhchem/mod.rs` 标明移植自 KaTeX mhchem 3.3.0。
CTAN 的 mhchem 4.10 和 Typsium 是对照样本，判断具体输入时以锁定版本的输出为准。

1. 旧版编译器选定字号和样式。排版接口的 `box_of` 先检查公式命令，再调用 `ratex_parser::parse` 和 `ratex_layout::layout`。
2. `ratex-parser/src/macro_expander.rs` 的 `load_mhchem_macros` 注册 `\ce` 和 `\pu`。`\ce` 的参数经过记号处理、状态机和 `texify`，转回 TeX 片段交给数学解析器。`\pu` 是另一个入口，用于物理量和单位。
3. `math::typeset` 返回[公式框和绘制项](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/math.rs)。`MathBox` 给出宽度、上高和下深。`MathPart::Glyph` 给出字形原点、字号、字体、字符和颜色。PDF 和 PNG 使用这些绘制项，SVG 由 `math::fragment` 生成公式片段。

作为对照，`ref/typsium-main/src/ce.typ` 按字符串和 Typst 内容分别调用 `string-to-reaction` 和 `content-to-reaction`。
箭头上可放其他 Typst 内容。HXS 的 `math` 接收字符串，不能据此推断条件里也能插入任意 HXS 图块。

### 两个等宽的甲基

RaTeX 在转回 TeX 之前还提供 `ratex_parser::mhchem::ParserCtx::go`。用模式 `"ce"` 直接检查参数，
`CH3` 得到一个 `chemfive` 项，其中正体文字为 `CH`，下标为 `3`。`H3C` 得到两项，前一项是带下标的 H，后一项是 C。
同一个甲基换了左右次序，排版项的个数也变了。把排版项依次编号，无法得到稳定的原子编号。

| 输入 | 整式宽度 | C 的字形原点横坐标 | 按 C 的前进宽度算出的中点横坐标 |
| --- | ---: | ---: | ---: |
| `CH3` | 44.93 | 0.00 | 8.67 |
| `H3C` | 44.93 | 27.60 | 36.27 |

两式的框中心都在 22.47。表中最后一列用单独排出的 `C` 的宽度 17.33 计算，只说明沿基线的位置，
没有量字形轮廓。`H3C-CH3` 在状态机结果中有一项 `bond`，到 `MathPart` 时两侧的 C 之间是一个减号字形。
这个字形没有指向左右原子的引用，也没有出键角度。

将 `C` 和 `H3` 分开排在同一条基线上，宽度为 17.33 加 27.60，与整排一致。颠倒次序后 C 的原点也与上表一致。
下表用相同方法分别量两段，先把未取整的宽度相加，再保留两位小数。

| 整排输入 | 分段 | 整排宽度 | 两段宽度之和 | 核对位置 |
| --- | --- | ---: | ---: | --- |
| `H3C+` | `H3` 和 `C+` | 59.20 | 59.20 | C 从 27.60 开始，正号在 44.93 处升高 |
| `^{14}_{6}CH3` | `^{14}_{6}C` 和 `H3` | 64.13 | 64.13 | C 从 19.20 开始，H 从 36.53 开始 |
| `2H2O` | `2` 和 `H2O` | 62.27 | 58.27 | 整排时 H 从 16.00 开始，单独的 2 只宽 12.00 |

最后一行相差 4.00，来自计量系数与分子之间的间隔。`chem` 当时把整条方程式交给 RaTeX 排版。
[接键实验](#从元素位置画出化学键)另量各元素的位置。例如核素的左侧上下标计入留白，键仍接到 C。`Cl` 有两个字形，只占一个元素位置。

### 共享解析实验

[接键实验](../../crates/helixlang-engine/src/chemistry.rs)与 `chem` 共用 `Formula::command("ce", …)`。
实验需要按源位置指定连接点，例如 `CH3COOH` 中第二个 C 的起始字节是 3。
公式语法树保留了字形对应的源范围，没有规定一个化学元素应当包含哪些字形。

实验只用预先选定的 ASCII 标签。从展开后的公式树取基线上字母的源范围，跳过注释、上下标和占位盒。
将大写字形按次序与这些范围对照，再按该处大写字母和相邻小写字母的正体字宽找中心。`Cl` 的两个字形共用一个连接点。核素的左侧上下标已经计入第一个大写字形的横坐标。
这段测量代码只在实验中使用，不能从带任意宏的公式推断元素或键。

下表保留旧版实验的读数，字号 24，行间样式。横坐标从公式左端量到指定字形的原点。

| 输入 | 指定元素 | 横坐标 |
| --- | --- | ---: |
| `CH3`、`H3C` | C | 0.00、27.60 |
| `OH`、`HO` | O | 0.00、18.00 |
| `NH2`、`H2N` | N | 0.00、27.60 |
| `COOH`、`HOOC` | C | 0.00、55.33 |
| `CH3COOH` | 第二个 C，字节范围 `3..4` | 44.93 |
| `Ca(OH)2` | 括号内的 O | 38.67 |
| `^{14}_{6}CH3` | C | 19.20 |

在当时的 RaTeX 对照中，`ParserCtx::go` 把 `CH3COOH` 拆成 `CH` 和 `COOH` 两段。
其中任一段都可能含多个元素。按排版分组的序号选择连接点无法区分同一段中的两个 O。
[连接点测试](../../crates/helixlang-engine/src/chemistry/bonds.rs)仍按原文字节指定位置。

## 二维结构式实验记录

二维结构式暂缓开发。下面的几何规则和链式记号只用于复核实验，HXS 没有增加结构式语法。
曾讨论过把二维结构式放进与 `plot.hxs` 并列的标准库。是否采用这个方案、库如何取得元素位置和文字范围，都未定案。
实验未涉及楔形键、孤电子对、反应机理或从连接关系自动推算二维构图。

### 从哪个位置出键

Chemfig 1.9 第 11–12 页按从左到右的次序给组内原子编号，从 1 起。
`ref/chemfig/chemfig.tex` 中 `\CF_bondoutnode` 选择起点，`\CF_drawatomgroup` 处理到达的原子团，`\CF_drawbond` 画键。
Alchemist 0.2.0 第 30 页用 `from` 和 `to` 指定连接位置，从 0 起。
`ref/alchemist-master/src/elements/fragment.typ` 拆分片段，`src/drawer/link.typ` 记录键端，`src/utils/anchors.typ` 的 `link-fragment-index` 选择默认位置。

两个实现对水平排列的原子团有一处边界差异。下表只比较省略起点编号时从哪一端出发，角度从水平向右起算。

| 出键方向 | Chemfig | Alchemist |
| --- | --- | --- |
| 向右，0° | 末项 | 末项 |
| 向左，180° | 首项 | 首项 |
| 竖直，90° 或 270° | 首项 | 末项 |

Chemfig 在角度小于 90° 或大于 270° 时选末项。Alchemist 只在严格介于 90° 和 270° 时选首项。
Alchemist 手册第 30 页正文把 270° 归入选首项的区间，源码 `src/utils/angles.typ` 的 `angle-in-range-strict` 排除了两个端点。
上表按源码列出。以横排的 C 和 H₃ 两项为例，竖直出键时两个实现会分别选中 C 和 H₃。
[链式输入实验](#从文字读取分支和多重键)采用 Chemfig 的角度区间，也可显式指定两端的元素编号。

### 键长量到哪里

Chemfig 第 11 页的 `fixed length` 对照图给出两种量法。默认固定两个原子中心的距离，标签变宽会缩短可见的键。
固定可见键长时，两个中心随标签宽度向外移。画环时 Chemfig 恢复中心间距的量法。

[接键实验](#从元素位置画出化学键)固定中心间距，沿两端连线扣除标签框和留白。空顶点没有文字可扣。
若剩余长度不为正，实验报错并指出冲突的两个端点。

### 分支、闭环与共边

- Chemfig 第 15 页和 Alchemist 第 30–31 页给出分支写法。Alchemist 的 `src/drawer/branch.typ` 用子上下文画分支，`src/utils/context.typ` 的 `update-parent-context` 保留父级的连接位置和方向，带回新增的键与引用。异丙醇中间的碳接出 OH 后，主链应从这个碳继续到末端甲基。
- Alchemist 的 `src/drawer/cycle.typ` 按 360° 除以边数计算每步转角。第 38–39 页的五元环在 `AB`、`CDE` 等组上改用显式连接点。第一条键从 `AB` 的 B 接到 `CDE` 的 C，下一条仍从 C 出发。若改从 E 出发，组内的宽度也会计入绕环的位移。
- Chemfig 第 21 页给六元环接一个五元环，第二个环只新增四条边。先把已有边的两个端点用于新环，再在另一侧放三个新顶点。合起来有九个顶点、十条边。把第二个环也换成六元环，应有十个顶点、十一条边。重画一遍共享边在画面上可能看不出来，要在写入扁平 IR 前数连接关系。

共边环实验以顶点编号记录连接，闭环时引用第一个顶点。链式输入实验把同一对顶点之间的双键记为一条连接，
分别计算两条平行线的偏移。两组实验都用已有的公式和路径图元出图。

### 从元素位置画出化学键

[接键实验](../../crates/helixlang-engine/src/chemistry/bonds.rs)用实验标签中指定大写字母的起始字节选取连接位置。字号为 24，
中心间距、笔宽和留白只用于本次对照。原型生成已有的 `chem` 和 `line` 语句，再由 HelixLang 编译整张图。

先单独量指定元素。设元素在标签内从横坐标 `x` 开始，前进宽度为 `w`，上高和下深分别为 `a` 和 `d`。
从给定的顶点向左移 `x + w/2`、向下移 `(a − d)/2`，得到整段标签的左基线原点。
这样放置时，带不带电荷的 Fe 共用元素中心，电荷只扩大标签范围。`Cl` 的第二个字母、下标数字和电荷都不能指定为连接位置。

从两个顶点相向发出射线，用 `ShapeKind::leave` 求各自离开整段公式框的位置，沿射线再走 3 个逻辑像素作为键端。
空顶点直接用给定位置。若顶点重合，或两端裁剪后沿原方向的投影不再为正，实验报错。
以 `CH3` 的 C 为原点，每隔 1° 取一个方向，共 360 个，逐个核对键端退回 3 后落在公式框边界上。

| 位置 | 从元素中心到键端的距离 | 原因 |
| --- | ---: | --- |
| `H3C` 向右、`CH3` 向左 | 11.67 | C 的半宽加留白 |
| `CH3` 向上 | 11.20 | C 的半高加留白 |
| `CH3` 向下 | 14.80 | 整段标签的下标使下边界再低 3.60 |
| `^{14}_{6}C` 向左 | 30.87 | 核素占用左侧的 19.20 |

对照图从左到右有三组，合计 6 个公式和 15 条直线。

1. 乙烷两个碳相距 72，可见键从横坐标 11.67 到 60.33，长 48.67。调换两个端点，得到相同的线段。
2. 异丙醇中间的 `CH` 从 C 向上接 OH，再从同一个 C 向右接甲基。向上的键与 C 和 O 的中心共用横坐标 264。
   左右两侧碳的中心间距都是 72，右侧的键还要避开 H，可见长度从 48.67 减到 30.67。
3. 两个六元环沿相反方向使用同一条边。每走一步转过 360° 除以边数的角度，最后一条边接回起点。
   边长 48，合计十个顶点、十一条边。另将一个环换成五元环，取共边方向 0°、37°、90°、180° 和 271°，
   核对九个顶点、十条边、闭合边长以及各顶点所在的一侧。反向重复添加共享边和引用不存在的顶点都会报错。

用下面的命令复画。PNG、PDF 和 SVG 采用同一份图稿。测试打印的坐标已经算好，图稿里没有新增的结构式语法。

```sh
mkdir -p out/chemistry
cargo test --locked --test chemistry ethane_isopropanol_and_fused_rings -- --exact --nocapture > out/chemistry/check.log
grep '^draw ' out/chemistry/check.log > out/chemistry/bonds.hxs
cargo build --locked --bin hxs
for format in svg png pdf; do
    target/debug/hxs out/chemistry/bonds.hxs -o "out/chemistry/bonds.$format"
done
```

这组实验直接给出分支的连接关系，每段标签只指定一个连接位置。按整框裁剪会让远离下标的竖直键缩短。
例如 `CH3` 的下标在右侧，从左侧的 C 向下出键时仍要多留 3.60 个逻辑像素。

### 从文字读取分支和多重键

[链式输入实验](../../crates/helixlang-engine/src/chemistry/chains.rs)沿用 Chemfig 手册第 9–12、15 页的部分记号。
下表是 Rust 测试读取的字符串。HXS 仍只接收实验生成的 `chem` 和 `line`。

| 位置 | 实验输入 | 核对位置 |
| --- | --- | --- |
| 左上，异丙醇 | `H3C-CH(-[:90,,1,1]OH)-[,,1]CH3` | 竖键连接中间的 C 和上方的 O。退出分支后从同一个 C 向右接甲基 |
| 中上，乙酸 | `H3C-C(=[:90]O)-OH` | C 向上接双键，向右接单键 |
| 右上，甲氧基乙烷 | `H3C-CH2O-[,,3]CH3` | 中间一组从 C 入键，从 O 出键，标签只画一次 |
| 左下，二氧化碳 | `O=C=O` | 两条双键共用同一个 C |
| 中下，乙炔 | `HC~CH` | 三条平行线分别裁剪，两侧都接在 C 上 |
| 右下，丙烯 | `H2C=[:30]CH-[:-30,,1]CH3` | 双键斜向右上方，接着从 C 向右下方出键 |

方括号依次给出方向、长度系数、起点编号和终点编号。实验固定中心间距为 72，长度系数只能留空。
`:30` 是绝对角度，`::30` 从上一条键的方向再转 30°。省略角度时水平向右，沿上一条键继续用 `::0`。
编号从 1 起，只数标签中出现的元素，跳过下标。实验按 Chemfig 的角度区间取默认端点。

竖直向上接 `OH` 时，省略终点编号会接到 H。异丙醇的 `[:90,,1,1]` 同时指定两端的首项。
对照同一位置手工指定的三个连接，生成的绘图语句逐字相同。首组标签的定位点是首个元素的中心。
例如 `H3C` 的 H 放在横坐标 0 时，C 的中心在 27.27，向右接出的下一个元素中心在 99.27。
甲氧基乙烷中 `CH2O` 的 O 比这一组的 C 再向右 45.60，下一条键从这里量 72。

左圆括号后紧跟 `-`、`=` 或 `~` 时进入分支，保存当前位置、当前标签和入键角度。
`C(CH3)3` 中的括号交给 `\ce`。嵌套用例 `C-[:30]C(-[::90]C(-[::60]OH)-[::0]Cl)-[::0]C`
按输入次序得到 30°、120°、180°、120°、30°。后两项分别核对内层和外层退出后的方向。
实验把 `-` 读作单键，尚未处理负电荷与单键的区分。环仍由上一组实验单独构造。

双键在中心连线两侧各偏移 2.5，三键的外侧两条各偏移 5，单位为逻辑像素。
每条直线从偏移后的起点和终点分别求与标签框的交点，再沿键方向留出 3。
斜向 35° 的测试分别核对两端的偏移量和边界交点。六幅图合计 19 个公式和 19 条直线。

```sh
mkdir -p out/chemistry
cargo test --locked --test chemistry structures_from_text -- --exact --nocapture > out/chemistry/chains.log
grep '^draw ' out/chemistry/chains.log > out/chemistry/chains.hxs
cargo build --locked --bin hxs
for format in svg png pdf; do
    target/debug/hxs out/chemistry/chains.hxs -o "out/chemistry/chains.$format"
done
```

## 复核方法

从仓库根目录运行 `cargo test --locked -p helixlang-syntax --test chem`，核对两种入口的公式树与字节范围。
运行 `cargo test --locked -p helixlang --test chem`，核对独立排版、行内片段、错误位置与各写出端。
用 `cargo test --locked -p helixlang-engine --lib chemistry:: -- --nocapture` 复核标签测量、连接点和二维实验。
`cargo test --locked --test chemistry -- --nocapture` 用同一份[实验图稿](../../tests/chemistry.rs)核对各写出端，打印源码。

四份手册按 PDF 第一页起算，分别在 `ref/mhchem/mhchem.pdf`、
`ref/typsium-main/docs/manual.pdf`、`ref/chemfig/chemfig-doc.pdf` 和 `ref/alchemist-master/doc/manual.pdf`。

```sh
cargo tree --locked -p helixdraw-typeset
cargo build --locked --bin hxs
mkdir -p out
cat > out/chemistry.hxs <<'HXS'
draw chem([0,0],"N2 + 3H2 <=>[Fe][heat] 2NH3", size=24, color="#172033");
HXS
target/debug/hxs out/chemistry.hxs -o out/chemistry.svg
target/debug/hxs out/chemistry.hxs -o out/chemistry.png
target/debug/hxs out/chemistry.hxs -o out/chemistry.pdf
```

单独排一条公式时，可从 SVG 根元素的 `width` 核对整式宽度。量字形位置时，按 [公式测试](../../crates/helixlang-engine/src/math/tests.rs) 的 `glyphs` 取数。

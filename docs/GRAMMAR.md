# 语法结构图

本文说明解析器如何保留 HelixExpr 的程序语义，并把 `draw` 收到的图元值转换为语法树。
写法见[文件文法](spec/programs.md#文件与表达式)和[绘图指令](HELIXLANG.md#绘图指令)，表达式与宿主的分工见[设计判据](DESIGN.md#hxs-与-helixexpr-的关系)。

## 输入经过的阶段

```text
.hxs + Vars + Font + 可选的当前行
  → imports.rs          有静态导入时读取依赖，检查各库，确定入口正文的起点
  → HelixExpr           正文是完整表达式程序时，绑定并求值，保留结果和顶层绑定
  ↓ 含绘图扩展时
  → tokens.rs           识别记号、范围和配对的分隔符
  → drawing.rs          划分绘图块，同一层的计算交给 HelixExpr 作为一个程序执行
                        展开 each，保留绘图原文、作用域和来源
  → grammar.rs          读取指令和语句块
      → slots.rs        将指令参数作为一个公共表达式读取，按原文位置复用绑定计划
      → eval.rs         提供宿主函数和输入，交给 HelixExpr 求值
      → coordinates.rs  求出数值点或保留延后定位的坐标操作
      → graphic/        构造、修改图元值，在 draw 处校验并生成绘图语句
  → ast::Stmt           表达式已求值，图形名留待解析
  → compile             解析图形名、坐标和样式，写出 IR
```

绘图语法由[语法包的解析模块](../crates/helixlang-syntax/src/syntax/parse/)读取。
根包的 `helixlang::parse::parse_with` 接收原文、`&Vars` 和 `&Font`，返回带原图稿行号的 `Vec<Stmt>`。
`helixlang::parse::parse_subset` 使用内置字体和空的外部输入。
[编译入口](ARCHITECTURE.md#前端与求值)取得语法包的 `Program`，其中还保存程序返回值、顶层绑定和行号映射。
求值后没有留下绘图原文时，跳过绘图文法。
`crates/helixlang-syntax/src/syntax/vars/` 提供输入转换和标签格式。

### 静态导入与入口正文

单源码入口用 `Drawing::import_start` 检查开头的两个记号 `import` 和 `(`，遇到导入时由
[`imports::standalone`](../crates/helixlang-syntax/src/syntax/parse/imports.rs)加载内置库。
[多文件入口](../crates/helixlang-syntax/src/frontend.rs)先读取导入声明，项目文件由文件表或加载器提供。
没有导入声明时，两种入口都用 `Drawing::run_plain` 读取整份图稿。

有导入时，`imports::evaluate` 检查输入名和依赖，用 `entry_program` 尝试将导入声明之后的正文读成完整表达式程序。
若能读成完整程序，`Drawing::run_body` 一次绑定整个正文。若含绘图语句，则先划分语句块，在 `Stage::Bind` 下逐块检查。
绑定成功后，`Drawing::initialize` 按[依赖次序](spec/programs.md#静态导入)初始化库，把各库的返回值绑定到导入别名。随后执行正文。
库初始化、跨文件函数调用、入口表达式和绘图参数共用一份 `WorkBudget`。

## 词法与语句

没有导入时，先用 HelixExpr 的 `embed::Source` 对整份图稿分词，再用 `program_with_registry` 尝试读取完整程序。
解析成功后只绑定和执行一次。缺少输入或求值失败时就地报错。
公共库可消去成对的冗余圆括号，纯计算不受绘图块嵌套限制。
`eval.rs` 用 `bind_scoped` 分别传入当前行、宿主输入和外层局部名字。列号和带引号的流名字保留原来的输入位置，
见[输入与宿主](spec/programs.md#输入与宿主)。

对混合程序，`tokens::lex` 复用同一份记号，记录 UTF-8 字节位置、所在分组和跳过该分组后的下标。
连续套在同一段原文外的圆括号只计一层，未配对的左括号逐个计入深度。
字符串、`q(…)` 和 `//` 行尾注释中的分隔符不参与配对。十六进制颜色写在字符串内。
表达式中的 `|` 连接管道，`:` 读取字段。绘图层沿用公共记号的边界。

文件由零条或多条语句和可选的结果表达式组成。普通语句以分号结束，块语句以右花括号结束，
结果表达式一直写到文件末尾。语句可以跨行或同行连写。绘图块的右花括号后可加一个分号。
`Drawing::split` 在原文中处理这个分号，单独或连续的分号会报错。

`crates/helixlang-syntax/src/syntax/ast.rs` 的 `STATEMENTS` 列出绘图指令。`CONSTRUCTORS` 列出可生成图元的函数。
两类名字与 `Stmt` 变体的对应关系见[规范 §2.2](HELIXLANG.md#22-语句)。
`Drawing::starts_expression` 先识别形参和表达式起始记号。名字后跟 `:` 时，将全名调用和函数值都交给 HelixExpr。
四条指令后面的圆括号可以给参数分组。

| 原文 | 解析 |
| --- | --- |
| `circle => @circle + 1;` | 定义函数并丢弃结果 |
| `circle([0,0],3);` | 构造图元并丢弃结果 |
| `draw circle([0,0],3);` | 绘制一个圆 |
| `str:trim(" a ")`、`" a " \| str:trim()` | 都调用 HelixExpr 的字符串函数 |
| `options(left=10) as @paper;`、`page @paper;` | 先绑定选项，执行 `page` 时再设置纸张左边界 |
| `options(width=2) as @edge;`、`with(@g, style=@edge)` | 绑定选项值，调用函数给图元设置默认选项 |
| `with(@g, clip="a")`、`@g \| with(clip="a")` | 两种调用都把组裁到名为 `a` 的区域内 |

`Drawing::split` 为每个作用域建立一个 `Block`。相邻的表达式语句由 `expression_run`
记为一段。同层各段的原文范围一起交给 `Source::sequence_in`，按一个程序检查调用、绑定输入和计算工作量。
`Expression::declarations` 给出各段新增和替换的名字以及已知的函数参数个数。
HelixExpr 的 `Program::eval_segments_in` 依次给出这些名字的值，最后一段还可给出程序返回值。
纯计算文件用 `Program::eval_bindings_in` 一次取得结果和绑定。两者都由 [`Drawing::with_work`](../crates/helixlang-syntax/src/syntax/parse/eval.rs) 传入额度。
没有导入时，每次独立求值各用一份额度。

直接读取绑定可以避免额外求值或增加数组深度。例如 `str:len(fmt("%(:999974)中中",0)) as @n;`
把 999976 绑定到 `@n`。在同一程序末尾加上 `[@n]` 后，原生默认额度下返回 `[999976]`，
总扣费为 1,000,003。用 `--work-limit 1000000` 运行时，求数组的这一步超限。
深度为 96 的数组也不能再套一层。见[求值工作量](spec/output.md#求值工作量)和[边界测试](../tests/expression_values/expressions.rs)。

`Drawing::expand` 按原次序把绑定交给各条绘图语句。后来重绑同名变量时，先前语句持有的表仍然有效。
例如 `1 as @x; draw circle([@x,0],2); 3 as @x;` 中的圆心横坐标为 1。
传入的文字、路径点和数组都以值传递，文字中的分号不会生成新的绘图语句。

`tokens::expects_operand` 用前面的记号区分表达式块与绘图块。
`draw { [2,3] as @p; group(at=@p) } { draw circle([0,0],3); }`
中的第一对花括号给出图元，第二对包围一组绘图语句。
`Drawing::split` 标出绘图块，`grammar::Parser` 按相同边界读取展开后的片段。

| 块 | 块体 | 解析结果 |
| --- | --- | --- |
| `each 数组表达式 as 目标 { … }` | 每项执行一次的语句 | `Source::binding_target` 从循环头最后一个外层 `as` 后读取目标，展开块体 |
| `draw group() { … }` | 局部语句 | 一个带嵌套语句的 `Stmt::Group` |
| `draw paths() { … }` | 能合成一条复合路径的子路径 | 一个 `Stmt::Paths` |

`group([circle([0,0],3)]) as @dot;` 绑定组。`draw @dot;` 和 `draw usepic("dot");` 都会展开为 `Stmt::Group`。
前者读取普通变量，后者查找 `Library` 注册的图块。

块头可以是任意图元表达式。`group(@items)` 和 `paths(@items)` 已经接收子图元数组，
不能再带语句块。`paths(sides=6, r=12)` 用边数生成多边形，无需子路径。

`Stage::Syntax` 用于空循环体，保留名字和已知的函数参数个数，不绑定输入。
语法和调用方式在此阶段检查。`each [] as @p { draw line(@p,hv()); }` 中的 `hv()`
会少一个实参。`each [] as @p { draw point(@p); }` 没有实际绘制，因而不检查点名。
同层程序绑定失败时，`Stage::Bind` 检查错误位置之前的绘图参数，避免漏报更早缺少的输入。
`Stage::Run` 才求参数值并生成语法树。循环中的绑定和工作量上限见[规范 §2.10.2](HELIXLANG.md#2102-用-each-展开语句块)。

## 坐标、步进与键值

`draw on_path("s",0.5) | offset([0,8]) | text("A", bg=true);` 只有一个表达式。
前两次调用得到坐标，`text` 构造带底色的文字图元。HelixExpr 处理管道、参数分隔与局部绑定。

| 表达式值 | 读取位置 | 生成的坐标 |
| --- | --- | --- |
| `[12,40]` | 点 | `Coord::Abs`，两个分量都必须是有限数 |
| `"a"` | 点 | `Coord::Named`，名字待编译阶段查找 |
| `anchor("a","east")` 的结果 | 点 | `Coord::Anchor`，保留图形名与方位 |
| `advance([10,0])` 的结果 | 步进 | `Coord::Rel`，走完后更新参考点 |
| `[[0,0],"a",on_path("s",0.5)]` | 点列 | 三个坐标，按数组次序展开 |

`coordinates::call` 在能确定数值点时返回两项数组，其余操作返回含 `op` 和 `args` 的记录。
`coordinates::point` 检查记录形状和实参，包括从宿主传入的记录。`coordinates::points` 先识别
单个操作记录，再识别点列。文本只作为名字使用。名为 `a` 的图形可以在语句中写成 `"a"`，
或在前面写 `"a" as @p;`，在点的位置引用 `@p`。数值点与延后解析的点共用
[`coordinates.rs`](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/src/geom/coordinates.rs) 中的几何计算。各函数含义见[规范 §2.1](HELIXLANG.md#21-总体形状)。

`graphic/paths.rs` 将 `line`、`spline` 和 `curve` 的点数组展开，保留单个点与走法。
`line(@a,hv(@b),sine(@c))` 的两个走法各带一个终点，生成 `ast::Leg` 与坐标。
`relative`、`advance`、`turn` 各取一个位移数组。路径编译器确定步进基准。

### 构造与修改

`Drawing` 用 `Source::with_named_arguments` 登记接受命名参数的宿主函数及可用名字。
HelixExpr 检查位置参数的个数、顺序、命名参数的拼写与重复，处理管道传值、占位符和绑定。
这些调用在位置参数之后收到一份按源码次序排列的关联列表。未提供命名参数时列表为空。
内置函数和 Lambda 的命名选项由 HelixExpr 绑定。`Source::prefix_in` 只从外层作用域取得位置参数个数，
外层函数的选项名在实际调用时核对。

`graphic::call` 把位置参数存入图元记录，再由 `graphic/options.rs` 检查每个命名参数。
构造时不能用同名选项覆盖位置参数。`with` 校验输入记录，替换指定项并返回新值。
追加的标注、系列、树枝和投影对象按次序写入 `items`。
`graphic/tip.rs` 和 `graphic/mark.rs` 各自检查规格的命名参数。`arrow` 和 `mark` 在图元记录中各占一个字段，
可保存一枚规格或一个数组。绘制时分别转换为 `ast::Value::Tips` 和 `ast::Value::Marks`。
`options()` 与图元共用选项处理代码。`pin(options(text="A", color="warm"))`
转换成一组嵌套的 `ast::Key`。记录结构和对外函数名见[图元记录](HELIXLANG.md#图元记录与外部输入)。

`graphic::draw` 在使用处重新校验记录，包括从 `Vars` 传入的值。
`shapes.rs` 处理形状、点和普通文字，`paths.rs` 处理路径、网格和区域。
`composite.rs` 展开子图元数组、文字行与各臂。每个 `edges` 的臂生成 `Stmt::Line`
或 `Stmt::Bend`，臂的选项优先于共用选项。`row` 把字符串、`text`、`math`、`chem`、`latex` 选项组
和单独的 `"\n"` 转成 `RowPiece`。`project.rs` 读取三维对象，按[几何包返回的片段](ARCHITECTURE.md#前端与求值)生成二维语句。
带坐标的 `text` 和 `math` 接受字符串或数值，语法包的[内部函数 `printed_label`](../crates/helixlang-syntax/src/syntax/ast.rs)处理数值格式。
`chem` 和 `latex` 只接受字符串。`Stmt::Math`、`RowPiece::Math` 和标注选项共用 [`ast::Formula`](ARCHITECTURE.md#公式与化学式)。
`math` 和 `latex` 分别从数学模式和正文模式读取 [TeX 片段](ARCHITECTURE.md#latex-片段)。
`chem` 直接给出 `\ce` 的参数。三种写法都在片段中保存解析后的公式节点。

## 表达式与外部文本

`Drawing::argument` 在 `slots.rs` 中把指令参数的原文起点、可见函数的参数个数和宿主函数表
交给 `Source::prefix_in`。返回的表达式必须读到该参数的最后一个记号。函数名和实参之间
可留空白和注释。`draw text(@p,-1);` 中的逗号分开位置和正文，`@p (3,4)` 仍是函数调用。
`draw circle([3 as @x,0],@x+1);` 在两个实参之间共享绑定，`@x` 到本条指令结束时失效。

`eval::Plan` 按自由引用绑定输入。循环副本按原文起点复用绑定计划，
各轮重新读取当前作用域中的值和闭包。内层循环多次遇到空数组时，块体的语法只检查一次。
`eval::number` 在绘图边界检查数值与有限性。语法树中的图表列保留公共数组。
`chart` 的系列用 `data=@t` 取表，列名写作 `x="time"`，独立列写作 `x=@xs`。
读取数值列时转换为 `f64`，精度限制见[数值精度](spec/chart.md#数值精度)。

字符串先按[公共转义规则](HELIXLANG.md#292-字符串插值与数字格式)解码。
公式文字交给内置公式解析器，树文字交给 Newick 解析器，普通文字在排版时解释富文本标记。
例如 `q(\tan)` 把反斜杠和后三个字母交给公式引擎。

## 错误与恢复

诊断使用英文。`diagnostic::unknown_statement` 区分旧图形语句与未知词。
例如 `circle [0,0] r=3;` 会提示改为 `draw circle(...);`。表达式保留公共库的错误类别。
`eval::Fault` 根据 HelixExpr 给出的出错记号识别命名参数，提示相近的选项名。`Drawing::argument_span` 定位求值时出错的选项。

`grammar::Parser::block` 按已划分的片段读取指令。某一条失败后可以继续检查其他片段。
若块头有错，仍消耗对应块体，不把其中的语句当成外层语句。表达式内部的错误交给
HelixExpr 定位。只要出现错误，入口就不返回部分语法树。

`graphic/source.rs` 将可见的命名参数与追加调用对应到语法树中的键。遇到 `svg` 的字符串实参时，
路径数据的错误位置还要映射回字符串原文。通过变量传入的值只保留使用处的位置。
诊断使用原文行号与字符列。每个保留的语句片段记下原文起点和循环序号。
同一条语句展开多次时，解析器按不同的内部行号区分各份。`pictures.rs` 为注册图块的每个实例补记
定义处和调用处。`compile/source.rs` 在生成诊断和图元来源时把行号换回原文件位置。
同一份源码的表达式共用 `source_id`，字节位置相对于该文件。导入图中的每个文件有自己的 `source_id`。
函数报错时，`Arc::ptr_eq` 核对定义和各层调用是否属于本次编译，再用对应文件的原文换算行列。
从外部传入的函数即使使用同名标签，也只定位到当前图稿中能确认的调用处。
不同入口怎样报告文件名和行列见[跨文件的错误位置](spec/diagnostics.md#跨文件的错误位置)。

## 测试

[解析测试](../tests/parse.rs)编译仓库图稿、教程、技能包模板和规范中的示例。
[完整程序](../crates/helixlang-engine/tests/program_values/programs.rs)覆盖返回值、可见绑定与图形共存的情况。
[规范用例](../tests/expr_host/corpus.rs)把同一份原文交给公共库和绘图宿主。
[插图测试](../tests/topics.rs)核对规范、图形指南和数据分析案例的画布尺寸与 SVG 摘要。[表达式测试](../tests/expression_values/expressions.rs)
覆盖嵌入边界、作用域、类型、原文位置和错误恢复。[绘图语法测试](../tests/program_syntax/drawing_syntax.rs)
拒绝旧语句和裸选项，检查仅计算图元时没有绘制副作用。
[符号测试](../tests/program_syntax/symbols.rs)检查数组作用域、实参边界和已移除的写法。
[坐标值](../tests/expression_values/coordinates_as_values.rs)与[绘图参数](../tests/program_syntax/drawing_arguments.rs)分别核对几何函数、
选项组、颜色与标注。[解析器与手册的对照测试](../tests/parse/manual.rs)还核对规范的构造函数、指令与选项表。

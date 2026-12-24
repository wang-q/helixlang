# 语法结构图

本文说明 `.hxs` 输入如何变成绘图语句，供维护解析器时查阅。写法与语义见
[语言规范](HELIXLANG.md)。表达式文法由 [HelixExpr](design/26-expression-extensions.md#联调记录) 提供，
跨语句绑定的实现见[接入记录](design/23-hxs-expressions.md#绑定结果和可见范围)。

## 输入经过的阶段

```text
.hxs + Vars + Font + 可选的当前行
  → HelixExpr           能解析完整程序时直接绑定并求值，保留结果和顶层绑定
  ↓ 含绘图扩展时
  → tokens.rs           识别记号、范围和配对的分隔符
  → drawing.rs          划分绘图块，同一层的计算交给 HelixExpr 作为一个程序执行
                        展开 each，保留绘图原文、作用域和来源
  → grammar.rs          用 Chumsky 解析语句、块、坐标和键
      → slots.rs        选出各参数的表达式，检查绘图位置需要的类型
      → eval.rs         调用 HelixExpr，提供字宽、混色和其他绘图函数
      → coordinates.rs  把点、点列和操作记录转换为坐标语法树
  → ast::Stmt           表达式已求值，图形名留待解析
  → compile             解析图形名、坐标和样式，写出 IR
```

这些模块在 [src/syntax/parse/](../src/syntax/parse/) 下。`parse::parse_with`
接收原文、`&Vars` 和 `&Font`，返回原图稿行号下的 `Vec<Stmt>`。
`parse::parse_subset` 使用内置字体和空的外部输入。编译器调用同一目录的 `prepare`，
同时取得程序返回值、顶层绑定、原始输入和行号映射。没有绘图原文时跳过绘图文法。
`src/syntax/vars/` 提供输入转换和标签格式。

## 词法与语句

先用 HelixExpr 的 `embed::Source` 对整份图稿分词，再用 `program_with_registry` 尝试读取完整程序。
解析成功后只绑定和执行一次。缺少输入或求值失败时就地报错。
公共库可消去成对的冗余圆括号，纯计算不受绘图块嵌套限制。
`eval.rs` 用 `bind_scoped` 分别传入当前行、宿主输入和外层局部名字。列号和带引号的流名字保留原来的输入位置，
见[输入与宿主](design/25-programs.md#输入与宿主)。

对混合程序，`tokens::lex` 复用同一份记号，记录 UTF-8 字节位置、所在分组和跳过该分组后的下标。
连续套在同一段原文外的圆括号只计一层，未配对的左括号逐个计入深度。
字符串、`q(…)` 和 `//` 行尾注释中的分隔符不参与配对。`#` 可以引出颜色。
表达式中的 `|` 连接管道，`:` 读取字段。绘图层沿用公共记号的边界。

文件由零条或多条语句和可选的结果表达式组成。普通语句以分号结束，块语句以右花括号结束，
结果表达式一直写到文件末尾。语句可以跨行或同行连写。绘图块的右花括号后可加一个分号。
`Drawing::split` 在原文中处理这个分号，单独或连续的分号会报错。
`edges` 的每一臂以分号结束，`row` 的每一段后可加一个分号。
`paths` 块至少需要一条路径。用 `sides=` 生成多边形时，块体必须留空。
语句名见 `src/syntax/ast.rs` 的 `STATEMENTS`，各语句的写法见 `HELIXLANG.md` §2.2。
语句名与 `Stmt` 变体不一一对应。`chart`、`boolean`、`svg` 分别生成 `Stmt::Chart`、
`Stmt::Boolean`、`Stmt::SvgPath`。`project` 把三维几何投影后展开为二维语句。
`Drawing::split` 为每个作用域建立一个 `Block`。相邻的表达式语句由 `expression_run`
记为一段。同层各段的原文范围一起交给 `Source::sequence_in`，按一个程序检查调用、绑定输入和计算工作量。
`Expression::declarations` 给出各段新增和替换的名字以及已知的函数参数个数。
`Program::eval_segments_with` 依次给出这些名字的值，最后一段还可给出程序返回值。
`Drawing::expand` 按原次序把绑定交给各条绘图语句。后来重绑同名变量时，先前语句持有的表仍然有效。
例如 `1 as @x; circle [@x,0] r=2; 3 as @x;` 中的圆心横坐标为 1。
传入的文字、路径点和数组都以值传递，文字中的分号不会生成新的绘图语句。

下表列出主要的块语句。


| 块 | 块体 | 解析结果 |
| --- | --- | --- |
| `each 数组表达式 as 目标 { … }` | 每项执行一次的语句 | `Source::binding_target` 从循环头最后一个外层 `as` 后读取目标，块体逐项展开，进入语法树的只有块内绘图语句 |
| `pic 名字 { … }` | 文件开头的图块定义 | 登记到解析器的图块表，`usepic` 展开为 `Stmt::Group` |
| `group … { … }` | 通用语句 | 一个带嵌套语句的 `Stmt::Group` |
| `paths … { … }` | 可并成一条复合路径的形状语句 | 一个 `Stmt::Paths` |
| `edges … { … }` | 终点与该臂的键 | 展开为多条路径语句 |
| `row … { … }` | 正文、公式和换行 | 一个 `Stmt::Row` |

`tokens::expects_operand` 区分参数里的表达式块和绘图块。遇到 `key=not {…}` 时，
它调用 `Source::prefix_with` 查找表达式的末尾。例如 `edges [0,0] tips=not {false} shadow { [5,6]; }`
中，`shadow` 是下一个选项。`group name=not { circle [0,0] r=1; } {1};` 中，`not` 是组名，
`{1};` 是下一条语句。`Drawing::split` 标出绘图块的左花括号，解析参数时沿用这个边界。

空循环使用同一套语句文法。此时 `Stage::Syntax` 只传递名字和已知的参数个数。
`grammar::parse` 通过 Chumsky 的 `check_with_state` 检查语法，跳过取值、类型转换与几何构造。
语句中需要计数的参数由 `when_run` 保留出现次数。两种模式下都能检查 `bend` 的两个端点、
`text` 的一项正文、`line` 的走法顺序与 `row`、`edges`、`paths` 的块体。
`try_map` 检查这些结构和必填键。`build_with` 只在执行时转换值，例如把点列展开后再核对曲线的控制点数。
如果同层程序绑定输入失败，`Stage::Bind` 还会检查错误位置之前的绘图参数能否绑定，
以便先报告前文缺失的输入。正常执行时 `Stage::Run` 才给出参数值和绘图语法树。

`edges` 接受坐标或 `relative` / `advance` 给出的相对端点，合并共享键与每臂键后展开成 `line` 或 `bend`。
`row` 中的正文和 `math` 段都要求表达式返回文本，按源顺序构成 `RowPiece`，换行记为 `RowPiece::Break`。`text` / `math` 收字符串
或数值标签，`ast::printed_label` 处理 `decimals`、`fixed`、`pad`、`prefix`、`format`。

## 坐标、步进与键值

绘图语法指定参数的位置，每个位置读取一个公共表达式，求值后再按位置检查类型。
`grammar.rs` 中 `coord` 接受一个点。`point_array` 用于 `line`、`spline` 和 `curve`，
把一个点或一个非空点列展开为路径的点。具体转换由 `coordinates.rs` 处理。
例如 `text on_path("s",0.5) | offset([0,8]) "A";` 的整个管道占一个坐标位置。
HelixExpr 先确定管道的范围与传参位置，绘图解析器从 `"A"` 开始读第二个参数。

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
`src/geometry/geom/coordinates.rs` 中的几何计算。各函数含义见[规范 §2.1](HELIXLANG.md#21-总体形状)。

`line` 先读取表达式，再识别两个点之间的走法词。例如 `hv ([3,4])` 整体是一次调用。
`hv` 和 `vh` 分别先横后竖、先竖后横，`sine` 和
`cosine` 各画四分之一周期。`sin`、`cos` 仍为公共函数。`relative`、`advance`、`turn`
各取一个位移数组。走法和步进的组合由路径编译器检查。

键以空白分隔，写成 `key` 或 `key=value`。标志、枚举和调色板名可用裸词。表达式中的名字
按公共规则引用。看到等号后必须读完值，保留右侧表达式的错误位置。
`clip` 的一个对象名和 `meet`、`boolean` 的两个对象名都在表达式位置，值为非空文本。
`boolean` 的运算名是语句的一部分，按裸词读取，解析器和编译器共用 `ast::boolean_operation`。
普通键和键组内的键用同一套文法。`name=`、`through=`、`clip=` 先检查非空文本，
其中 `"#ff5500"` 是名字。自定义锚点的键由 `anchors=` 指定按坐标读取。
`slots::key_value` 按键把值转换为 `ast::Value`，例如 `size=[10,20]` 取数对，
`dash=[4,2,1,2]` 取数列，`fill=["warm","accent"]` 取两色渐变，`label=[60,"A"]` 取位置与文字。
标注也可写 `label={position=60 text="A" color="warm"}`。`slots::key_opener` 根据左花括号后面的
记号区分键组和表达式块。方括号总由公共文法读取。单值键重复时以先写的为准，标注、图表系列等
可重复键按书写顺序保留。

## 表达式与外部文本

`tokens::candidate` 排除绘图裸词、键和标志。`slots::expression` 调用 `Drawing::slot`，
把原文起点、作用域中已知的函数参数个数和宿主函数表交给 `Source::prefix_in`。
由公共解析器决定表达式的末尾。空白、换行和注释不截断调用。`@p (3,4)` 总是调用，
`@p` 绑定了点时会报类型错误。`line @p [3,4];` 中两个点的边界在求值前已经确定。
在点之后直接写 `-1` 会继续做减法。要给出另一个参数时可以写 `text @p {-1};`。

一次解析按展开后的字节位置缓存每个参数的范围、值或错误。`eval::Plan` 按自由引用绑定输入。
循环副本按原文起点复用已绑定的计划，各轮重新读取当前作用域中的值和闭包。
内层循环多次遇到空数组时，块体的语法只检查一次。
`eval::number` 在绘图边界检查数值与有限性。语法树中的图表列保留公共数组。
`chart` 的 `data=@t` 按当前作用域取表，列名写作 `x="time"`，独立列写作 `x=@xs`。
读取数值列时转换为 `f64`，精度限制见[图表数据](HELIXLANG.md#213-数据图表)。

字符串先按[公共转义规则](HELIXLANG.md#292-字符串插值与数字格式)解码。
公式文字交给 ratex，树文字交给 Newick 解析器，普通文字在排版时解释富文本标记。
例如 `q(\tan)` 把反斜杠和后三个字母交给公式引擎。

## 错误与恢复

解析与编译阶段的诊断都是英文。语句边界上的未知词报告 `Unknown statement`，给出几个可用语句名，
编辑距离不超过 2 时另给最近的一个；其他语法错误报告
`Invalid syntax here: expected … but found …`；输入在语句或块中间结束时提示检查未完成语句或
未闭合块。Chumsky 恢复时记录的错误同样作为解析失败返回，不返回部分语法树。

语句错误在分号或块边界恢复，随后继续解析；`edges` 的每臂和 `row` 的每格在各自分号处恢复。
查找分号时沿用分词时记录的边界，跳过单引号、双引号和 `q(…)` 字符串、行尾注释与配对的分隔符内部。
检查 `row`、`edges` 和 `paths` 是否为空时保留已报错的项，避免用空块诊断覆盖该项的错误。
只有绘图语句的起始位置才检查未知语句名，写在 `edges` 臂里的键不会被当作新语句。
因此解析器可以一次报告多条诊断，但结构错误可能改变后续分隔符的归属，不保证列出全部错误。
未闭合块在输入结束处报告，缺少分号定位到遇到的块边界。

诊断使用原文行号与字符列。每个保留的语句片段记下原文起点和循环序号。
同一条语句展开多次时，解析器按不同的内部行号区分各份。`pictures.rs` 为图块实例补记
定义处和调用处。`compile/source.rs` 在生成诊断和图元来源时把行号换回原文件位置。
所有表达式共用原图稿中的字节位置和本次编译的 `source_id`。函数报错时通过
`Arc::ptr_eq` 核对定义是否属于本次编译。外部函数即使使用同名标签，也只定位到图稿中的调用处。

## 测试

[解析测试](../tests/parse.rs)编译仓库图稿、教程、技能包模板、规范和迁移指南中的示例。
[完整程序](../tests/programs.rs)覆盖返回值、可见绑定与图形共存的情况。
[规范用例](../tests/expr_host/corpus.rs)把同一份原文交给公共库和绘图宿主。
[专题测试](../tests/topics.rs)另外按字节核对 SVG。[表达式测试](../tests/expressions.rs)
覆盖嵌入边界、作用域、类型、原文位置和错误恢复。`slots.rs` 的单元测试对照独立解析和嵌入解析
的语法树、结果与首错范围。
[符号测试](../tests/symbols.rs)检查数组作用域、相邻参数和已移除的写法。
[坐标值](../tests/coordinates_as_values.rs)与[绘图参数](../tests/drawing_arguments.rs)分别核对几何函数、
键组、颜色与标注。

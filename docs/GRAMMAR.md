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
紧挨着的 `-|`、`|-`、`..` 各合成一个绘图记号。连续套在同一段原文外的圆括号只计一层，未配对的左括号逐个计入深度。
字符串、`q(…)` 和 `//` 行尾注释中的分隔符不参与配对。`#` 可以引出颜色。
`|` 在表达式内连接管道，在路径上可与 `-` 合写成 `-|` 或 `|-`。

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
例如 `1 as @x; circle (@x,0) r=2; 3 as @x;` 中的圆心横坐标为 1。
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
它调用 `Source::prefix_with` 查找表达式的末尾。例如 `edges (0,0) tips=not {false} shadow { (5,6); }`
中，`shadow` 是下一个选项。`group name=not { circle (0,0) r=1; } {1};` 中，`not` 是组名，
`{1};` 是下一条语句。`Drawing::split` 标出绘图块的左花括号，解析参数时沿用这个边界。

空循环使用同一套语句文法。此时 `Stage::Syntax` 只传递名字和已知的参数个数。
`grammar::parse` 通过 Chumsky 的 `check_with_state` 检查语法，跳过取值、类型转换与几何构造。
如果同层程序绑定输入失败，`Stage::Bind` 还会检查错误位置之前的绘图参数能否绑定，
以便先报告前文缺失的输入。正常执行时 `Stage::Run` 才给出参数值和绘图语法树。

`edges` 接受坐标或 `+` / `++` 相对端点，合并共享键与每臂键后展开成 `line` 或 `bend`。
`row` 中的正文和 `math` 段都要求表达式返回文本，按源顺序构成 `RowPiece`，换行记为 `RowPiece::Break`。`text` / `math` 收字符串
或数值标签，`ast::printed_label` 处理 `decimals`、`fixed`、`pad`、`prefix`、`format`。

## 坐标、步进与键值

括号坐标由一个坐标原子和零个或多个坐标算子组成，按从左到右的顺序计算。

```text
coord       := "(" shift-option? coord-atom coord-op* ")"
coord-atom  := pair | polar | name | on-path | anchor | relative-placement | turn | name-expression
coord-op    := ("-|" | "|-") coord-atom | "+" "(" pair ")" | along | foot
pair        := number-expression "," number-expression
polar       := number-expression ":" number-expression
turn        := "turn" (pair | polar)
along       := "!" number-expression "cm"? "!" (number-expression ":")? coord-atom
foot        := "!" coord "!" coord
```

原子与算子的参数约束见 [§2.1](HELIXLANG.md#21-总体形状)。`(a + (0,2 * @dy))` 在坐标内平移。
路径上的相对步进写在坐标外。例如 `line (0,0) ++(max(10,@x),sqrt(36));` 中的 `++`
使下一步从新位置起算，函数括号内的逗号分开实参。
`line` 支持直线、`sin`、`cos`、`-|` 与 `|-` 步进，每步只允许一种走法。

在点的位置，含两个数的数组给出一个点。`slots::points` 把 `line`、`spline` 和 `curve`
中的非空点数组按原次序展开，语句按展开后的点数检查。相对步进的位移仍只收一个点。
`line item(@points,0) (3,4);` 中前一个调用的结果若为数组，后面的括号另起一个点。
若返回的是函数，同一对括号表示调用实参。`tokens::boundary` 与 `slots::Site::Point`
在这处边界检查已经求出的值。半径等数值位置没有这条规则。
括号内的表达式可以继续参与调用和管道。`slots::coord_opener` 在表达式越过右括号后
阻止解析器把前半段当成一个点名。例如 `('x') | missing()` 在 `missing` 处报错。

`pair`、`polar` 和 `turn` 共用首个分量的读取规则。`tokens::component_separator` 跳过内层分组，
用外层逗号确定直角坐标。`embed::field_key` 判断冒号后面的记号能否作字段名。
在 `(@row:angle:@row:radius)` 中，第一个和第三个冒号读取字段，第二个冒号后面是变量，
在这里分开两个分量。在 `(@a:abs(-4))` 中，若 `@a` 是数，`abs(-4)` 给出半径。
若 `@a` 是记录，也可以调用字段 `abs` 中的函数，由它返回一个点。
标注的角度或方位名后面可以接冒号和文字。普通键值中的冒号归公共表达式解析。

空循环不读取 `@a` 的值。单写 `(@a:abs())` 时，字段调用仍有可能成立。
`(90:abs())` 的首项已经是数，`(turn @a:abs())` 又必须给出两个分量，两处都在 `abs` 处报 `Arity`。
解析器按原文位置和 `slots::Site` 缓存结果。尝试点、坐标首项和普通值时各用自己的边界，
诊断通过 `SourceIndex::slots_at` 找到原来出错的表达式。

键通常以空格分开，写作 `key` 或 `key=value`；逗号不是键分隔符。值可以是数字、裸词（含
`text@0.3` 透明度后缀）、文字、颜色字面量、数对、三项以上的数值列表、范围或旁注形式，
也可以递归包含 `{键=值}` 键组与 `[键=值]` 标注选项。`text` 与 `math` 不接受 `opacity=`，
透明度写在颜色值上。同一解析阶段出现重复键时保留第一项，后来的值不覆盖它；具体哪些键
接受哪类值由编译阶段校验。

## 表达式与外部文本

`slots::key_opener` 区分数组与标注选项、表达式块与键组。`tokens::candidate` 排除绘图裸词和坐标对。
`slots::expression` 用 `Source::prefix_in` 传入外层函数的参数个数，从原文读一个表达式，
取得最后一个记号的末尾位置。
公共解析器在读完外层操作数时询问 `tokens::boundary` 是否遇到极坐标、路径操作等绘图分隔符。
调用实参、数组、分组和块的内部由公共文法读完。已出现运算符时，缺操作数直接报错。
`eval::Plan` 按自由引用绑定输入。循环里边界固定的参数只解析和绑定一次，各轮的值和闭包分别求出。
若 `@p (3,4)` 中的 `@p` 在不同轮次分别为点和函数，按当轮的值决定在哪里断开，
两种原文范围各自复用绑定结果。内层循环多次遇到空数组时，块体的语法只检查一次。
`eval::number` 在绘图边界检查数值与有限性。语法树中的图表列保留公共数组。
`chart` 在读取数值列时转换为 `f64`，精度限制见[图表数据](HELIXLANG.md#213-数据图表)。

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

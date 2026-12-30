# 29 语言前端、整图与执行结果

[绘制视图](26-drawing-view.md)让写出端只读取图元、画框和字体。语法包还经整图包取得字宽、坐标、
路径和箭头规格。以 `572ac392` 为起点，检查前端在哪一步需要完整图稿，执行结果又在哪一步需要保留绑定。

## 选择与验收

1. 核对语法包的导入。可以保留整图包的转导出，也可以直接使用已有的几何和绘制接口。
   线性轴的比例和刻度步长同时供图表和终端使用。试把这两项移入几何包，保留原调用路径。
   单独构建语法包，核对依赖树中没有整图包、排版包、编译包和写出包。再用坐标、图表与终端用例核对输出。
2. 在副本中把顶层绑定移到 `Execution`，对照 `compile`、`execute`、直接构图与分层调用。
   另一种做法是保留 `Figure.bindings`，执行结果借用同一份绑定。检查公开字段、类型、数值查询与源码映射，
   记录哪些用法需要迁移，避免同时保存两份可修改的绑定。
3. 沿输入、求值、坐标解析和整图生成检查前端交给编译器的内容。已有模块能分清职责时保留包数。
   对照工作区、独立包、浏览器构建和解包测试，确认原有图稿、诊断和 Rust 调用仍可用。

## 语法包用到的图稿数据

[语法包](../../crates/helixlang-syntax/src/lib.rs)从 ir 取得字体、点、颜色和路径段，
从 geometry 取得路径算法、箭头、记号、调色板和[线性轴](../../crates/helixlang-geometry/src/axis.rs)。
`fraction` 计算数值在轴上的相对位置，`nice` 选择刻度步长。两者只处理浮点数。
[大整数作差](../../crates/helixlang-syntax/src/chart.rs)要读表达式值的类型，留在语法包。
终端图表仍可经 `helixlang_figure::axis` 调用同一份计算。

修改前先在[依赖检查](../../tools/check_features.py)中要求语法包的工作区依赖只有 geometry 和 ir。
旧树多出 figure。改动后用 `cargo tree --locked -p helixlang-syntax -e normal` 复查，
语法包与整图包都直接依赖 geometry 和 ir，两者互不依赖。语法、整图和几何三个包共通过 115 项测试。

## 绑定放在哪里

在基线副本里去掉整图包的 HelixExpr 依赖，把绑定移到执行结果中。单独检查编译包通过。
运行 `cargo check --offline --tests --keep-going` 时，10 个测试目标报出 68 处编译错误。
其中 40 处调用 `Figure::number`，28 处访问 `Figure.bindings`。
只取 `compile` 返回值的程序也会查绑定，改用 `execute` 会改变这批调用。

保留整图包对 HelixExpr 的依赖。编译器将绑定表移入整图，
[执行结果](../../crates/helixlang-engine/src/compile/mod.rs)保留末表达式的返回值和绘制状态。
[调用测试](../../tests/parse.rs)比较两种查询取得的绑定表地址。
只画图的程序仍可传入 `Drawing`，写出包无需读取绑定。

## 从输入到图元

| 交接处 | 语法包 | 编译包 |
| --- | --- | --- |
| [输入行](../../crates/helixlang-syntax/src/syntax/parse/mod.rs) | 借用 `InputRow` 的列名和值求值 | 接收宿主传入的一行，求值后无需保留行引用 |
| [程序](../../crates/helixlang-engine/src/compile/mod.rs) | `Program` 保存语句、绑定、末表达式结果、绘制状态与行表 | 先声明名称，再解析位置，按绘制顺序生成图元 |
| [源码位置](../../crates/helixlang-engine/src/compile/source.rs) | `SourceLine` 记录展开前的行列、复制序号和图块调用位置 | 用行表还原诊断，按请求记录图元出处 |

图例符号和图块在编译期间仍会调用语法包解析。坐标表达式可在求值时算出数值，
按名称查锚点则要等编译器收集位置。保留现有 `compiler` 入口和八个包。

# HXS 接入 HelixExpr 与变量迁移

0.4.0 开发版的命令行、Rust 库和网页编辑器使用同一套 HXS 解析器和 HelixExpr。
本页以 v0.1.3 为基准，嵌入接口的联调见[在 HelixExpr 上扩展绘图语句](26-expression-extensions.md)。
本页记录实现与验收。编写图稿见[语言规范](../HELIXLANG.md#29-变量)，从 0.3.x 升级见
[语法对照及旧图稿迁移](24-hxs-migration.md)。下文的 `hxs` 示例用当前编译器运行，
`helixexpr` 示例可单独交给 `hxe -E` 求值。

## 已定范围

图稿只用 HelixExpr 的 `表达式 as @名字` 绑定变量。删除 HXS 的
`let 名字 = 表达式;`，不保留别名、自动回退或双语法开关。定长数组解构同样使用 `as`。
`@名字` 读取绑定，`@行:字段` 读取关联列表的键。变量和字段的拼写遵循
[公共文法](https://github.com/wang-q/helixexpr/blob/v0.1.3/docs/spec/syntax.md)。

`name("a")` 为形状或路径命名。`options() | width(2) as @edge;` 绑定一组选项，`style(@edge)` 给图元提供默认值。
调用方传入的变量、TSV 表和内置字体度量是输入，图稿可以直接读取它们。
Lambda 形参在调用时取得实参，`each` 在每轮开始时给当前项绑定名字。
数组按值传递，绘图重复用[显式遍历](24-hxs-migration.md#一个数组画几次)。

## 从单位圆迁移

[单位圆图稿](../tutorials/01-a-unit-circle.hxs)用半径、圆心和角度计算圆上的点。0.3.x 写法节选如下。

```text
let cx = 250;
let cy = 270;
let r = 130;
let deg = 30;
let c = $( cos($deg) );
let s = $( sin($deg) );
let px = $( $cx + $r * $c );
let py = $( $cy + $r * $s );
```

迁移后用两项数组给出点，数组解构把横坐标与纵坐标分别绑定到两个名字。

```hxs
250 as @cx;
270 as @cy;
130 as @r;
30 as @deg;
[@cx + @r * sin_deg(90 - @deg), @cy + @r * sin_deg(@deg)] as [@px,@py];
draw circle([@cx, @cy],@r);
draw circle([@px, @py],3) | fill("accent");
```

将两条 `circle` 换成末尾不带分号的 `[@px,@py]`，用 v0.1.3 的 `hxe -E` 求得
`362.583302491977` 和 `335`。第二个圆的圆心应在大圆右上方，比大圆圆心高 65 个逻辑像素。
v0.1.3 有 `sin_deg`，没有 `cos_deg`。这里用余角的正弦表示余弦，浮点舍入可能与原式不同。
完整图稿使用绘图宿主的 `cos_deg` 与 `tan_deg`。切线端点的横坐标为 380，
纵坐标约为 345.0555。[单位圆测试](../../tests/expr_baseline.rs)用弧度单独计算两处坐标。

[宿主对照测试](../../tests/expr_host/drawing.rs)按图稿顺序用 HelixExpr 求出 28 个数值和切点数组
`[@tx,@cy]`，逐项核对类型和值。给独立求值器提供同名的度数函数后，切点为 `[380,270]`。
把这些结果作为外部输入传给去掉绑定语句的图稿，得到的 SVG 与原稿逐字节相同。

## 绑定、结果和可见范围

按[公共绑定规则](https://github.com/wang-q/helixexpr/blob/v0.1.3/docs/spec/evaluation.md)，
先在旧环境计算左侧，再引入新名字。`as` 返回左侧的值，分号丢弃本条结果，已引入的名字仍可供后文使用。

```helixexpr
10 as @x;
@x + 2 as @x;
{ 3 as @x; @x * 2 } as @y;
[@x,@y]
```

结果为 `[12,6]`。第二条读取第一个 `x`，块内的 `x` 只在花括号内可见。
若第一条就写 `@x + 2 as @x;` 且没有输入 `x`，应在左侧引用处报未知名字。

```helixexpr
10 as @x;
(n => @n + @x) as @f;
20 as @x;
@f(1)
```

结果为 11。闭包保留定义时的绑定。把每次引用替换成最后一次出现的同名文本会得到错误结果 21。

绘图语句按下表确定名字的可见范围。公共表达式内部的分组、实参、分支、管道和短路规则均沿用公共库。

| 位置 | 名字可见到哪里 | 验收输入或结果 |
| --- | --- | --- |
| 图稿顶层 | 从绑定处到本次编译结束 | 两条绘图语句之间重新绑定，前一图元的位置保持不变 |
| 指令接收的表达式 | 同一条表达式里后面的实参和选项都能读取前面引入的绑定。指令结束时退出 | `draw circle([2 as @t,@t+1]) \| r(@t);` 的圆心为 `[2,3]`，半径为 2，下一条语句读不到这里的 `@t` |
| 绘图组 | 可读外层，组内新增名字到组末结束 | 组内遮蔽半径，出组后仍读外层半径 |
| `each` | 每轮读取同一个外层环境，轮内名字只对本轮有效 | 第二项的闭包捕获第二项的值 |
| 图块 | 图稿用 `as` 绑定组，`usepic` 放置 Rust 注册的图块 | 调换两个实例的顺序，再连续编译两次，局部值不串用 |
| 外部输入 | 同名局部绑定可遮蔽，不改调用方传入的数据 | 输入 `x=4`，执行 `@x + 1 as @x;` 后图稿读 5，下次编译仍从 4 开始 |

例如，下面两条绘图语句分别使用 10 和 30。第二次绑定需要在第一条绘图语句之后生效。

```hxs
10 as @x;
draw circle([@x, 0],2);
@x + 20 as @x;
draw circle([@x, 0],2);
```

[语句处理](../../src/syntax/parse/drawing.rs)把同层各段计算的原文范围一起交给公共解析器。
[求值入口](../../src/syntax/parse/eval.rs)对混合程序调用 `Program::eval_segments_with`，
每段结束时取得该段新增和替换的绑定。纯计算文件直接调用 `Program::eval_bindings_with`。
末尾分号使 `result` 为 `None`，`bindings` 仍含顶层绑定。
同名时取最后一个。块、分支和 Lambda 的局部名字已退出作用域，闭包保留定义时捕获的值。
图元读取它所在位置的环境。顶层的最终绑定写入 `Figure::bindings`，程序返回值见
[完整程序](25-programs.md)。

例如 `len(fmt("%(:999974)中中",0)) as @n;` 在公共库的工作量上限内，`@n` 为 999976。
取回 `@n` 时若再求值 `[@n]`，就会越过上限。深度达到 96 的数组也不能再套一层。
[边界测试](../../tests/expressions.rs)分别在图稿顶层和 `each` 中核对这两种情况。

同一条绘图语句在多轮循环中复用已绑定的程序。每轮重新提供当前值，闭包照常捕获定义时的值。
绑定目标检查、循环头与点列的具体入口见[语法结构图](../GRAMMAR.md)。

## 解析与诊断

完整公共程序直接交给 HelixExpr。混合图稿在指令接收的表达式起点调用公共解析器，后者返回表达式的末尾位置。
例如 `draw line([0,0],advance([max(10,@x),sqrt(36)]));` 中的两个数组、内部逗号与函数实参
都由公共文法读取。位移和直线取点分别可用 `offset` 和 `lerp`，见[坐标与路径](27-array-coordinates.md#坐标与路径)。

公共库负责表达式解析、绑定与求值。绘图层再检查各位置所需的类型、单位、有限性和范围。
独立程序 `2;` 没有返回值，`{ 2; }` 得到 `null`，坐标分量要求一个有限数。
表达式中的错误范围按 UTF-8 字节记录，转换成原图稿中从 1 开始的行号和字符列。
跨语句函数、外部函数和图块的定位见[规范 §6](../HELIXLANG.md#6-错误与诊断)。

| 输入 | 应检查的行为 |
| --- | --- |
| `let r = 10;` | 在旧关键字处报错，提示用 `as @名字` 绑定 |
| `10 as r;` | 公共解析器报告缺少合法绑定目标 |
| `[1] as [@x,@y];` | 解构长度不符，不能给缺项补零 |
| `{ [["x",2]] as @row; @row:x } as @v;` | 内层分号留在块内，外层绑定得到 2 |
| `draw circle([[1,2],0],1);` | 数组求值成功，圆心无法解释为数值点 |
| `draw circle([0,0],@missing);` | 指向未绑定的引用，保留原图稿位置 |

## 旧图稿与宿主接口

先按表达式、绘图参数、文字和公式区分引用位置。全局替换 `$` 会误改文字和公式。
Rust 接口的变化如下。完整类型表见[规范 §2.9](../HELIXLANG.md#29-变量)。

| 0.3.x 接口 | 0.4.0 开发版 |
| --- | --- |
| `calc`、`calc_syntax` | 移除。独立求值用 `helixlang::expr::parse`、`bind`、`eval`。绘图函数随图稿入口注册 |
| `vars::substitute`、`substitute_with`、`substitute_lets`、`substitute_lets_with`、`substitute_lets_mapped` | 移除，含根模块的重导出。直接把原文、`&Vars` 和 `&Font` 交给 `parse::parse_with`，或调用下列编译接口 |
| `parse::parse_subset` | 使用内置字体，无外部变量。解析过程中计算绑定与参数，返回带原图稿行号的 `Vec<Stmt>` |
| `compile`、`compile_with`、`compile_with_font` | 保留。`Var::Value` 可传入整数、布尔值、空值、日期、数组或函数等公共值。原有 `Var` 变体仍可作为输入 |
| `execute`、`execute_with`、`execute_with_font` | 与对应的 `compile` 接口使用相同参数，返回 `Execution`。库定义可用 `Library::execute`，带来源的编译结果可用 `SourceMappedFigure::execution()` |
| `execute_with_row` | 在 `execute_with` 的参数之后传入表头和当前行，按[公共库的列序](25-programs.md#输入与宿主)绑定 |
| `Figure::lets` | 改为 `Figure::bindings`，值类型为 `expr::Value`。`Figure::number` 仍返回 `Option<f64>`，保留大整数原值用 `bindings` |
| `compile_with_source_map` | `SourceOrigin` 增加 `usepic: Option<PicCall>`。`Library::compile_with_source_map` 为注册图块的定义与调用分别保留行号和循环序号。普通图元可用 `SourceOrigin::leaf` |
| `Library::register_pic` | 保留。需自定输入和字体时用 `register_pic_with`，在注册时求值 |
| 穷举匹配 `Var` 和 `ast::Value` | 分别补上 `Value(expr::Value)` 和 `Array(expr::SharedList)`。数组保留元素类型，`chart` 读取数值列时转为 `f64`，见[数据图表](../HELIXLANG.md#213-数据图表) |
| `ast::Value::Pair`、`ast::Value::Opts` | 移除。两项数值用 `Value::Coord(Coord::Abs(x,y))`，带选项的标注用 `Value::Keys`，位置与文字分别放入 `position` 与 `text` 键。直接标注数组仍转成 `Value::Beside` |
| `vars::interpolate`、`runs::parse` | 前者仍供 Rust 调用方显式格式化独立模板。后者接收已解码的文字，换行传实际换行符 |

例如，用整数作为绘图输入并读回半径时，调用方可以区分整数和浮点数。

```rust
use helixlang::{Var, Vars, compile_with, expr::Value};

let vars = Vars::from([("size".into(), Var::Value(Value::Int(10)))]);
let figure = compile_with("@size + 2 as @r; draw circle([0,0],@r);", &vars).unwrap();
assert_eq!(figure.bindings["r"], Value::Int(12));
assert_eq!(figure.number("r"), Some(12.0));
assert!(!figure.bindings.contains_key("size"));
```

网页端的整数、浮点数、文本、布尔值、空值、数组和对象经过 WASM 数据入口传入。
数组中的对象转为键值对数组。变量值与记录字段还可用[绘图类型标签](../gallery/README.md#在线编译)。
TSV 文件沿用[按列推断](../HELIXLANG.md#294-从-tsv-读表)，
数值列读成浮点数。编号 `001` 要保留前导零时，直接传文本 `"001"`。

## 依赖与发行

[HelixExpr v0.1.3](https://crates.io/crates/helixexpr/0.1.3) 的发布包对应上游提交
[`3d3293f`](https://github.com/wang-q/helixexpr/commit/3d3293f4d029fb53837451922d7de6371557ab3d)。
[根包清单](../../Cargo.toml)的 `[dependencies]` 中写
`helixexpr = { version = "0.1.3", default-features = false }`。
绘图编译器和[宿主测试](../../tests/expr_host/main.rs)共用这一项。原生与 WASM 两份锁文件记录了相同的版本与校验和。
`hxe` 是这个包启用 `cli` 特性时提供的命令。HXS 只用库接口，构建时不引入表格命令依赖 `helixtsv`。

[库入口](../../src/lib.rs)用 `pub use helixexpr as expr;` 保留 `helixlang::expr` 路径。
两个路径指向同一个 `Value` 类型。[闭包联测](../../tests/expr_host/drawing.rs)
把独立程序定义的函数传入图稿，在图稿中调用并捕获它，再将新函数交回独立程序求值。
发布包已包含[嵌入接口](26-expression-extensions.md#联调记录)。构建、测试和安装 HelixLang 无需检出 HelixExpr 源码。

### 更新依赖

先核对新版本的库接口、依赖和最低 Rust 版本。修改根包清单中的版本要求，
将下面两条命令里的 `0.1.3` 换成目标版本，分别更新原生与 WASM 锁文件。

```console
cargo update -p helixexpr --precise 0.1.3
cargo update --manifest-path skills/helixlang/maintain/wasm/Cargo.toml -p helixexpr --precise 0.1.3
cargo tree --locked -i helixexpr
cargo tree --locked --manifest-path skills/helixlang/maintain/wasm/Cargo.toml --target wasm32-unknown-unknown -i helixexpr
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
python3 tools/check_features.py
cargo package --locked
python3 tools/package_wasm.py
```

升级时复查同名遮蔽、解构、闭包和作用域退出。若公共规范增删用例，
同步[图稿用例](../../tests/expr_host/cases.tsv)的源码和阶段，复核成功与报错的条数。
有同级 `tva` 仓库时，再运行[跨宿主联测](22-expressions.md#验证命令与交接记录)。

### 原生与 WASM 构建

同一台 Linux x86_64 主机使用 rustc 1.100.1，分别从 `dae0aec` 和 `4c25bab` 的 Git 归档解包。
每轮从空目标目录开始，依次执行两条命令，WASM 和原生构建共用这一轮的目标目录。
三轮都计入依赖编译时间。后两轮的执行次序为旧、新、新、旧，以核对机器负载的影响。

```console
cargo build --offline --locked --release -p helixlang
cargo build --offline --locked --release --manifest-path skills/helixlang/maintain/wasm/Cargo.toml --target wasm32-unknown-unknown
```

| 构建 | 三次耗时（秒） | 输出字节数 |
| --- | --- | --- |
| 旧版 `hxs` | 105.48、105.23、105.98 | 15,779,952 |
| 新版 `hxs` | 24.49、24.19、24.11 | 15,556,648 |
| 旧版 `hxswasm.wasm` | 148.76、120.49、119.42 | 7,863,603、7,863,614、7,863,603 |
| 新版 `hxswasm.wasm` | 41.37、41.60、41.34 | 7,551,446、7,551,382、7,551,388 |

大小取 `target/release/hxs` 和 `target/wasm32-unknown-unknown/release/hxswasm.wasm`，
没有压缩或另做优化。时间只用于同机对照。

### 浏览器内存

先运行 `python3 tools/package_wasm.py`，再运行 `python3 tools/check_worker_memory.py`。
[测量脚本](../../tools/check_worker_memory.py)用本机浏览器加载站点包中的编译器和工作线程。
每种输入新建一个工作线程，连续编译 12 次。每次只改末尾注释，打开来源追踪，
核对普通 SVG 和圆的数量。脚本在实例就绪、首次编译和第 12 次编译后列出线性内存大小。

在 Linux x86_64 的 Firefox 161.0.1 比较 `dae0aec` 与 `8362135`。
实例就绪后分别为 3 和 3.0625 MiB。下表记录各组编译后的 `wasm.memory.buffer.byteLength`，
按 1 MiB 等于 1,048,576 字节换算。线性内存按 64 KiB 的页增长，释放临时对象后页面可复用。
这个值反映实例申请过的容量上限，不能据此推算仍被图稿引用的对象大小。

| 输入 | 旧版峰值（MiB） | 新版峰值（MiB） |
| --- | ---: | ---: |
| 覆盖度图和 53 行 TSV | 5.3125 | 5.4375 |
| 1,000 个圆 | 6.3750 | 5.8750 |
| 4,096 个圆 | 14.8750 | 14.6875 |
| JSON 传入 100,000 个整数，取末项画一个圆 | 7.8125 | 7.8750 |
| 闭包捕获图稿生成的 100,000 个整数，取末项画一个圆 | 无对应语法 | 6.9375 |
| `reduce` 生成 96 层数组，取最外层长度为半径 | 无对应语法 | 4.3125 |

下列两种写法只用于复现当时的测量。`dae0aec` 用 `let xs = $i for 4096; circle ($xs,0) r=1;`，`8362135` 用
`each range(1,4097) as @x { circle [@x,0] r=1; }`。两组圆的普通 SVG 分别与旧版逐字节相同。
现行写法是 `each range(1,4097) as @x { draw circle([@x,0],1); }`。
前四项交错复测三轮，每轮峰值相同。六组输入从首次编译到第 12 次均未继续申请页面。

另在运行前四项时采样 Firefox 及子进程的 `/proc/<pid>/smaps_rollup`，对 PSS 求和。
旧版三次采样峰值为 854.7、838.4、908.7 MiB，新版为 809.1、804.4、820.5 MiB。
这项数值含浏览器、脚本、编译器和其他进程共享的内存分摊。每次扫描后间隔约 30 毫秒，
会漏掉短时峰值。只把这组观测留作运行环境记录。

[工作线程测试](../../tools/test_gallery.mjs)另检查 JSON 嵌套、公共工作量、数组深度和 `each` 次数超限。
每次报错后立即用同一个工作线程重画一个圆，核对结果与报错前相同。

### 解析、求值和出图

下表记录 `4c25bab` 的结果。现用 `cargo run --offline --locked --release --example hxs_cost` 复测。
[计时程序](../../examples/hxs_cost.rs)把表格读取、表达式计算和整图编译分开。
首次解析单独计一次，其余各项预热后取七组均值的中位数。单次用时如下。

| 操作 | 微秒 |
| --- | ---: |
| 首次解析点数组表达式 | 100.596 |
| 读 53 行 TSV | 11.234 |
| 重复解析同一表达式 | 2.639 |
| 绑定三项输入 | 0.057 |
| 复用程序映射 53 个点 | 14.292 |
| 复用优化程序映射 53 个点 | 14.213 |
| 编译完整覆盖度图，输入表已读入 | 327.461 |
| 从已有图元写出覆盖度 SVG | 49.868 |
| 循环画 1000 个圆，坐标和颜色直接写在语句里 | 8673.892 |
| 同一循环先用 `as` 绑定坐标和颜色 | 7639.742 |

两种映射结果与图稿里的 `@curve` 逐项相等。两种画圆方式的 SVG 逐字节一致。
[循环内程序复用](../../src/syntax/parse/drawing.rs)接入前，同机两种画法分别为 12398.831 和
12825.068 微秒。计时不作为测试通过的阈值。

## 实施与验收顺序

| 范围 | 复查入口 | 结果 |
| --- | --- | --- |
| 公共库 | `cargo tree --locked -i helixexpr` | 核对绘图入口与宿主测试使用同一版发布包 |
| 表达式 | `cargo test --locked --test expr_host` 和[嵌入位置测试](../../src/syntax/parse/slots.rs) | 对照独立与嵌入解析、原程序与优化程序，保留类型、数值及首错范围 |
| 图稿 | [作用域](../../tests/expressions.rs)、[图块](../../tests/pic.rs)、[数据图](../../tests/point_columns.rs) | 覆盖同名遮蔽、捕获、解构、空数组、等长约束、重复调用和错误位置 |
| 文档 | [示例](../../tests/parse.rs)、[教程](../../tests/tutorials.rs)、[专题](../../tests/topics.rs) | 直接编译原文，专题图逐字节比 SVG |
| 写出 | [SVG 金样](../../tests/golden.rs)、[PDF](../../tests/pdf.rs)、[网页编辑器](../../tools/test_gallery.mjs) | 核对普通 SVG 与来源标记、字体和文件结构，网页工作线程编译每张专题图 |
| 分发 | `python3 tools/check_features.py`、`cargo package --locked`、`python3 tools/package_wasm.py` | 检查命令行、库、PNG 和 WASM 构建，核对两种无命令行的原生配置能编译测试，独立解包编译，复测站点和技能包 |

[公共规范](https://github.com/wang-q/helixexpr/blob/v0.1.3/docs/spec/cases.md)有 12 组共 386 条用例。
[图稿入口](../../tests/expr_host/corpus.rs)读取每条用例的源码和阶段，
[联测脚本](../../tools/check_expr_hosts.py)逐条与锁定版本的规范核对。
全部用例先原样执行。202 条成功用例核对返回值、类型和顶层绑定，184 条错误用例核对首错类别、
行列和原文片段。再在每条用例之前插入一个圆，按新行号复查结果和首错。成功用例还在每个
完整语句之后分别插入同一个圆，核对闭包调用的值或错误范围。嵌入绘图参数时，数值和文本分别
放进坐标和文字位置，语法错误核对带分号的写法，其他错误放在同一个表达式块中。

在 `dae0aec` 和 `4c25bab` 上用相同的数据分别编译教程、`figures/` 和 `ex-*.hxs`，
30 份图稿的 SVG 均逐字节相同。原有 177 张专题图中 173 张 SVG 不变。
`boxes`、`composition-panels`、`gene-spans` 按行展开后只有图元次序变化。
`histogram` 的一个纵坐标从 96.49 变为 96.50，来自表达式精度和最终舍入。
这四张图用原生 `--png` 以两倍分辨率重画，PNG 均逐字节相同。另加一张
[采样正弦图](../topics/chart.md)验证数组表达式直接生成图表列。

另用能覆盖图中文字的字体核对原生 PDF。常规文字使用 Noto Sans CJK 的正体和粗体，
时间轴含上标 ⁶，另用 AR PL UMing。两版本有 29 份 PDF 逐字节相同。
[状态机模板](../../skills/helixlang/templates/ex-stress-05-states.hxs)原先用公式排三条中文标注，
两版本都缺少公式字体 `CJK-Regular`。后续把位置、标签和颜色合成三行，逐行用 `text` 排版。
这份模板的 SVG 随之改变，标注坐标和颜色不变。提供对应的中文字体后，原生 PDF 和 PNG 均可写出。

从 `c99fe70` 切换到 crates.io 的 HelixExpr v0.1.2 后，复测 `figures/`、教程和技能包模板共 67 份图稿。
两次使用相同的数据和字体，SVG、HTML、原生 PDF 和 PNG 共 268 份输出逐字节相同。
终端预览用 100 列 30 行的 ASCII 和 320 列 120 行的 Unicode 各跑一轮。
两轮分别有 32 和 48 份图稿可显示，其余图稿的退出状态与诊断也和切换前相同。

将 HelixLang `b612c35` 使用的本地 HelixExpr `a9cfb61` 换成 crates.io 上的 v0.1.3 后，
在没有同级源码的目录中打包，解包后运行全部测试，分别安装 `hxs` 和 `hxe`。
两版 `hxs` 用同样的数据和字体编译 7 份图稿、6 份教程和 58 份技能包模板。
SVG、HTML、原生 PDF 和 PNG 共 284 对输出逐字节相同。沿用上面的终端尺寸，ASCII 能显示 33 份，
Unicode 能显示 52 份。两版的终端输出、退出状态和诊断一致。WASM 逐字节核对了 181 张专题图的 SVG。

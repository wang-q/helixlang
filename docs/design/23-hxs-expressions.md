# HXS 接入 HelixExpr

HelixLang 0.4.0 开发版的命令行、Rust 库和网页编辑器共用一份表达式实现。
构建前先核对[依赖与发行](#依赖与发行)。写图稿见[变量、数组和数据表](../spec/data.md)，
核对计算结果、作用域和绘图参数见[完整的 HelixExpr 程序与绘图扩展](../spec/programs.md)。

## 公共库与宿主的分工

HelixExpr 的原型来自 tva 的表达式引擎。早期 HXS 先替换源码中的变量，再读取绘图语句。
这种做法要额外记录替换前的行列，同名绑定和闭包还要区分每次引用所处的作用域。
现在公共库直接读取原文，负责解析、绑定、求值和错误范围。将它单独建库后，
绘图端可以复用求值器，也给 tva 调用绘图库留下了空间，两个宿主不必互相依赖。

例如 `mean(@xs)` 只用数组里的值，归公共库。表格程序决定哪些记录属于同一组，
绘图程序决定把均值画在哪里。`width` 要读图稿使用的字体，由绘图宿主提供。
[宿主测试](../../tests/expr_host/drawing.rs)检查普通程序和优化程序，选中调用 `width` 的分支时
只量一次字宽，跳过该分支时不量。表头、跨行状态和输出方式见[输入与宿主](../spec/programs.md#输入与宿主)。

## 依赖与发行

命名参数使用同级 [HelixExpr](https://github.com/wang-q/helixexpr) 仓库的提交 `2b16f9c`。
它在 v0.1.3 的 `embed::Source` 上增加 `with_named_arguments`，由宿主登记接受命名参数的函数。
[根包清单](../../Cargo.toml)暂用 `helixexpr = { path = "../helixexpr", default-features = false }`。
原生、WASM 和宿主联测都使用这一份源码。路径依赖的锁文件不固定 Git 提交，复现时需核对同级仓库。
`hxe` 是这个包启用 `cli` 特性时提供的命令。HXS 只用库接口，构建时不引入表格命令依赖 `helixtsv`。

[库入口](../../src/lib.rs)用 `pub use helixexpr as expr;` 保留 `helixlang::expr` 路径。
两个路径指向同一个 `Value` 类型。[闭包联测](../../tests/expr_host/drawing.rs)
把独立程序定义的函数传入图稿，在图稿中调用并捕获它，再将新函数交回独立程序求值。

表达式中的函数和图形构造函数共用名字。更新时先核对新增函数和参数签名，
再用[跨宿主联测](#跨宿主联测)检查原生程序、命令行和表格输入。
带命名参数接口的版本发布后，才能把路径依赖改为 crates.io 版本并打包 HelixLang。

### 更新依赖

使用同级源码时，在 HelixLang 根目录核对提交和两份依赖树。

```console
$ git -C ../helixexpr rev-parse --short HEAD
$ cargo tree --locked -i helixexpr
$ cargo tree --locked --manifest-path skills/helixlang/maintain/wasm/Cargo.toml --target wasm32-unknown-unknown -i helixexpr
```

改用发布包时，先核对新版本的库接口和最低 Rust 版本。在根包清单中把路径改成版本要求，
保留 `default-features = false`。将 `VERSION` 设为目标版本号，分别更新原生和 WASM 锁文件。

```bash
cargo update -p helixexpr --precise "$VERSION"
cargo update --manifest-path skills/helixlang/maintain/wasm/Cargo.toml -p helixexpr --precise "$VERSION"
```

再次核对两份依赖树和锁文件的版本、来源及校验和。公共规范增删用例时，
同步[图稿用例](../../tests/expr_host/cases.tsv)的源码和阶段，再做[发布前核对](#发布前核对)。

## 用单位圆核对角度

[单位圆图稿](../tutorials/01-a-unit-circle.hxs)用半径、圆心和角度计算圆上的点。
角度换成弧度后绑定到 `@theta`，求横坐标和纵坐标时共用这个值。数组解构把两个分量分别绑定给 `@px` 和 `@py`。

```hxs
250 as @cx;
270 as @cy;
130 as @r;
30 | rad() as @theta;
[@cx + @r * cos(@theta), @cy + @r * sin(@theta)] as [@px,@py];
draw circle([@cx, @cy],@r);
draw circle([@px, @py],3, fill="accent");
```

绘图宿主提供 `rad`，正弦、余弦和正切由 HelixExpr 计算。
用 v0.1.3 的 `hxe -E` 单独核对时，将 `30 | rad()` 换成 `30 * (3.141592653589793 / 180)`，
将两条 `draw` 换成末尾不带分号的 `[@px,@py]`。结果约为 `[362.5833,335]`，
第二个圆的圆心在大圆右上方，比大圆圆心高 65 个逻辑像素。切线端点的横坐标为 380，
纵坐标约为 345.0555。[单位圆测试](../../tests/expr_baseline.rs)用弧度单独计算两处坐标。

[宿主对照测试](../../tests/expr_host/drawing.rs)按图稿顺序用 HelixExpr 求出 28 个数值和切点数组
`[@tx,@cy]`，逐项核对类型和值。独立求值器同样注册 `rad`，切点为 `[380,270]`。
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

下面两次绘制读取各自位置上的绑定，两个圆的横坐标依次为 10、30。

```hxs
10 as @x;
draw circle([@x, 0],2);
@x + 20 as @x;
draw circle([@x, 0],2);
```

[语句处理](../../src/syntax/parse/drawing.rs)把同层各段计算的原文范围一起交给公共解析器。
[求值入口](../../src/syntax/parse/eval.rs)对混合程序调用 `Program::eval_segments_with`，
每段结束时取得该段新增和替换的绑定。纯计算文件直接调用 `Program::eval_bindings_with`。
顶层的最终绑定写入 `Figure::bindings`。循环的每轮复用已绑定的程序，重新传入当前项。
同一条指令内的实参共用局部绑定，指令结束后退出，见[混合程序的作用域](../spec/programs.md#混合程序的作用域)。

例如 `len(fmt("%(:999974)中中",0)) as @n;` 在公共库的工作量上限内，`@n` 为 999976。
取回 `@n` 时若再求值 `[@n]`，就会越过上限。深度达到 96 的数组也不能再套一层。
[边界测试](../../tests/expressions.rs)分别在图稿顶层和 `each` 中核对这两种情况。

## 解析与诊断

[指令参数](../../src/syntax/parse/slots.rs)由公共解析器从表达式的起点读取，
数组、调用、引号和注释中的分隔符按公共文法解释。
绘图层再检查类型、单位、有限性和范围。表达式中的错误范围按 UTF-8 字节记录，
映射回图稿中从 1 开始的行号和字符列。函数和图块的定位见[错误与诊断](../HELIXLANG.md#6-错误与诊断)。

| 输入 | 应检查的行为 |
| --- | --- |
| `let r = 10;` | 在 `let` 处报未知语句。绑定半径写成 `10 as @r;` |
| `10 as r;` | 公共解析器报告缺少合法绑定目标 |
| `[1] as [@x,@y];` | 解构长度不符，不能给缺项补零 |
| `{ [["x",2]] as @row; @row:x } as @v;` | 内层分号留在块内，外层绑定得到 2 |
| `draw circle([[1,2],0],1);` | 数组按点列读取，第二项 `0` 不是点 |
| `draw circle([0,0],@missing);` | 指向未绑定的引用，保留原图稿位置 |

## 旧图稿与宿主接口

从 0.3.x 图稿迁移时，变量改用 `表达式 as @名字;` 绑定。不要全局替换 `$`，
文字和公式里也可能有这个字符。旧图稿的三角函数用度数，现在可写 `90 | rad() | sin()`。
比较返回布尔值，逻辑运算按短路规则执行。大坐标先算差值，见[条件与数值](../spec/data.md#条件与数值)。

### 从 Rust 传入图稿

独立求值用 `helixlang::expr::parse`、`bind`、`eval`，替代 `calc` 和 `calc_syntax`。
绘图函数在图稿入口注册。原来调用 `vars::substitute` 或 `substitute_lets` 一类函数的地方，
现在直接把原文、`&Vars` 和 `&Font` 交给 [`parse::parse_with`](../../src/syntax/parse/mod.rs)。
无外部变量且使用内置字体时可用 `parse_subset`。两者都在解析时计算绑定与参数，返回带行号的 `Vec<Stmt>`。

取图形用 `compile`、`compile_with` 或 `compile_with_font`。还要取[程序结果](../spec/programs.md#取得结果)时，
用相同的参数调用 `execute`、`execute_with` 或 `execute_with_font`。传入表头和当前行时用
[`execute_with_row`](../spec/programs.md#输入与宿主)。已有图块库用 `Library::execute`，
带来源的编译结果用 `SourceMappedFigure::execution()`。

原有 `Var` 变体仍可作输入。`Var::Value` 直接传入[公共值](../HELIXLANG.md#29-变量)。
`Figure::lets` 改为 `Figure::bindings`。以整数半径为例，`bindings` 保留原类型，
`Figure::number` 则将数值转成 `f64`。读取大整数时用前者。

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
TSV 的列类型和原始编号的处理见[从表格读入的类型](../spec/data.md#从表格读入的类型)。

### 图块和语法树

`Library::register_pic` 在注册时求值。指定输入和字体用 `register_pic_with`。
`Library::compile_with_source_map` 分别保留图块定义与调用处的行号和循环序号。
[`SourceOrigin`](../../src/compile/source.rs) 的 `usepic: Option<PicCall>` 记录调用位置，
没有子项的普通图元可用 `SourceOrigin::leaf` 构造来源。

穷举匹配 `Var` 和 [`ast::Value`](../../src/syntax/ast.rs) 时，分别补上 `Value(expr::Value)`
和 `Array(expr::SharedList)`。数组保留元素类型，[图表](../spec/charts.md#数值精度)读取数值列时转为 `f64`。
原来的 `Pair` 改用 `Coord(Coord::Abs(x,y))`，带选项的标注由 `Opts` 改用 `Keys`，
位置与文字分别放入 `position` 与 `text` 键。直接标注数组仍转成 `Beside`。
独立模板用 `vars::interpolate` 显式格式化。`runs::parse` 接收已解码的文字，换行传实际换行符。

### 网页、画廊和技能包的表格输入

[WASM 入口](../../skills/helixlang/maintain/wasm/src/lib.rs) `hxs_compile_with_data` 和
`hxs_compile_traced_with_data` 都使用两个缓冲区，分别传入图稿和数据。数据用 JSON 表示，
`tables` 中每项是一张 TSV 的原文，`vars` 中每项是变量值。表格同样由 `table::read` 读取。
普通对象转成关联列表。点和点列等专用输入见[在线编译](../gallery/README.md#在线编译)。

[画廊](../gallery/tools/gallery.py)为专题图读取同名 TSV。技能包的 [`render.mjs`](../../skills/helixlang/tools/render.mjs)
将 `--data` 指定的表打包给同一个入口。[自测](../../skills/helixlang/tools/selftest.mjs)对照带表格的 SVG 字节。

## 跨宿主联测

在 HelixLang 根目录运行 `cargo test --locked --test expr_host`，只核对独立求值和绘图入口。
同级目录有包含提交 `5cd509f` 的 tva 仓库时，运行 `python3 tools/check_expr_hosts.py`。
[联测脚本](../../tools/check_expr_hosts.py)用 `cargo metadata --locked` 找到本次构建的 HelixExpr，
在临时目录解包指定版本的 tva，无需切换工作目录中的分支。

[公共规范](https://github.com/wang-q/helixexpr/blob/v0.1.3/docs/spec/cases.md)有 12 组共 386 条用例。
[图稿入口](../../tests/expr_host/corpus.rs)读取每条用例的源码和阶段，
脚本核对这些输入与本次使用的公共库规范一致。
全部用例先原样执行。202 条成功用例核对返回值、类型和顶层绑定，184 条错误用例核对首错类别、
行列和原文片段。再在每条用例之前插入一个圆，按新行号复查结果和首错。成功用例还在每个
完整语句之后分别插入同一个圆，核对闭包调用的值或错误范围。嵌入绘图参数时，数值和文本分别
放进坐标和文字位置，语法错误核对带分号的写法，其他错误放在同一个表达式块中。

命令行逐条运行 `hxe -F`、纯计算的 `hxs` 和插入一个圆的 `hxs`，核对退出状态、报错和出图条件。
`hxe` 额外提供标准环境和会话，[四条用例](../spec/programs.md#输入与宿主)因此可以单独在 `hxe` 中执行。

### 与 tva 核对表格运算

[同一份 TSV](../../tests/expr_host/inputs.tsv) 的首行数据为 `001`、空字段和 `9007199254740993`。
[绘图宿主](../../tests/expr_host/drawing.rs)按列推断类型，得到浮点数 1、
空字符串和浮点数 9007199254740992。[tva 联测](../../tools/tva_expr/tva.rs)按字段转换，
得到整数 1、`null` 和整数 9007199254740993。
[共用测试](../../tests/expr_host/shared.rs)在开启和关闭优化时分别核对三个字段。

[联测脚本](../../tools/check_expr_hosts.py)核对 74 个公共函数、7 个环境函数和原版 935 个独立测试的名单，
加上 388 条参数化用例，运行 tva 原来的 1,323 项表达式测试。名单可用来检查迁移时是否漏掉测试。

另用[两套求值器](../../tools/tva_expr/tva.rs)对照 896 条通用输入和 505 条按行输入。
其中 1,061 条成功且结果相符，通用表的标量浮点数允许绝对误差小于 `1e-10`。
两边都报错的 250 条分别核对[通用诊断](../../tools/tva_expr/errors-cases.tsv)和
[按行诊断](../../tools/tva_expr/errors-rows.tsv)中的类别与可用位置。
其余 90 条分别断言两边的不同结果，差异见 HelixExpr 的[迁移说明](https://github.com/wang-q/helixexpr/blob/v0.1.3/docs/maintenance/migration.md)。
[测试来源](https://github.com/wang-q/helixexpr/blob/v0.1.3/docs/maintenance/test-sources.md)列出 tva 和 Perl 的原始用例。

[命令行对照](../../tools/check_tva_expr.py)用原手册的 8 条命令处理 `diamonds.tsv` 的 53,940 行，
逐字节比较 5 种输出模式及 `extend`、`mutate` 两个别名。换文件时交换列序，
核对按名读取、同名遮蔽、按列号读取、跨行累计和首错前已写出的行。

## 发布前核对

```console
$ cargo fmt --check
$ cargo clippy --locked --all-targets -- -D warnings
$ cargo test --locked
$ python3 tools/check_features.py
$ python3 tools/package_wasm.py
```

| 范围 | 复查入口 | 结果 |
| --- | --- | --- |
| 公共库 | `cargo tree --locked -i helixexpr` | 核对绘图入口与宿主测试使用同一份源码 |
| 表达式 | `cargo test --locked --test expr_host` 和[嵌入位置测试](../../src/syntax/parse/slots.rs) | 对照独立与嵌入解析、原程序与优化程序，保留类型、数值及首错范围 |
| 图稿 | [作用域](../../tests/expressions.rs)、[图块](../../tests/pic.rs)、[数据图](../../tests/point_columns.rs) | 覆盖同名遮蔽、捕获、解构、空数组、等长约束、重复调用和错误位置 |
| 文档 | [示例](../../tests/parse.rs)、[教程](../../tests/tutorials.rs)、[专题](../../tests/topics.rs) | 直接编译原文，专题图逐字节比 SVG |
| 写出 | [SVG 金样](../../tests/golden.rs)、[PDF](../../tests/pdf.rs)、[网页编辑器](../../tools/test_gallery.mjs) | 核对普通 SVG 与来源标记、字体和文件结构，网页工作线程编译每张专题图 |
| 构建 | [特性组合](../../tools/check_features.py)与 [WASM 打包](../../tools/package_wasm.py) | 检查命令行、库、PNG 和 WASM 依赖，验证站点和技能包 |

切换到发布包后再运行 `cargo package --locked`，在没有同级源码的目录中解包编译。
切换前后的图稿使用同一份输入数据、字体和输出尺寸，分别核对内容、诊断和退出状态。

## 接入前后的测量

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

两组圆的普通 SVG 分别与旧版逐字节相同。复测 4,096 个圆用
`each range(1,4097) as @x { draw circle([@x,0],1); }`。
前四项交错复测三轮，每轮峰值相同。六组输入从首次编译到第 12 次均未继续申请页面。

另在运行前四项时采样 Firefox 及子进程的 `/proc/<pid>/smaps_rollup`，对 PSS 求和。
旧版三次采样峰值为 854.7、838.4、908.7 MiB，新版为 809.1、804.4、820.5 MiB。
这项数值含浏览器、脚本、编译器和其他进程共享的内存分摊。每次扫描后间隔约 30 毫秒，
会漏掉短时峰值。只把这组观测留作运行环境记录。

[工作线程测试](../../tools/test_gallery.mjs)另检查 JSON 嵌套、公共工作量、数组深度和 `each` 次数超限。
每次报错后立即用同一个工作线程重画一个圆，核对结果与报错前相同。

### 解析、求值和出图

运行 `cargo run --locked --release --example hxs_cost`。
[计时程序](../../examples/hxs_cost.rs)把读表、求值、编译和写出分开。
首次解析单独计一次，其余各项预热后取七组均值的中位数。下表单位为微秒。
两列分别来自早期接入和采用命名参数后的版本，图稿写法随版本变化。

| 操作 | `4c25bab` | `2ef6c99` |
| --- | ---: | ---: |
| 首次解析点数组表达式 | 100.596 | 49.005 |
| 读 53 行 TSV | 11.234 | 11.081 |
| 重复解析同一表达式 | 2.639 | 2.558 |
| 绑定三项输入 | 0.057 | 0.054 |
| 复用程序映射 53 个点 | 14.292 | 14.350 |
| 复用优化程序映射 53 个点 | 14.213 | 14.354 |
| 编译完整覆盖度图，输入表已读入 | 327.461 | 166.893 |
| 从已有图元写出覆盖度 SVG | 49.868 | 50.318 |
| 循环画 1,000 个圆，坐标和颜色直接写在语句里 | 8673.892 | 2359.993 |
| 同一循环先用 `as` 绑定坐标和颜色 | 7639.742 | 2658.479 |

两种映射结果与图稿里的 `@curve` 逐项相等。两种画圆方式的 SVG 逐字节一致。
引入[循环内程序复用](../../src/syntax/parse/drawing.rs)之前，
同机两种画法分别为 12398.831 和 12825.068 微秒。各项耗时只供定位开销。

[闭包计时](../../examples/expr_cost.rs)另测保留一列输入的成本。
在 HelixLang `2ef6c99`、HelixExpr `2b16f9c`、Linux x86_64、rustc 1.100.1 上，
运行 `cargo build --locked --release --example expr_cost`，再单独启动生成的程序五次，取中位数。
`@data` 是十万个整数。创建 `x => item(@data,@x)` 的闭包耗时 0.401 微秒，
随后调用 100 次共用 7.394 微秒。该程序还单独测量[百万点的图元构造](../maintenance/hosts.md#百万点的图元构造)。

### 原型的逐行求值

HelixLang `a1db7a2` 记录了与 tva `5cd509f` 的 release 联测。[逐行测试](../../tools/tva_expr/tva.rs)用
`@rocauc * 100 + 1` 计算 `tests/data/xlsx/rocauc.result.tsv` 的第 4 列。
各端复用解析结果，计入数字转换，排除读取、分列和输出。每轮重复 50 次，共 108,400 行。
九轮中位数在取消二元运算的临时参数数组前为 tva 12.53 毫秒、公共库 16.76 毫秒，
改后为 tva 12.75 毫秒、公共库 12.50 毫秒。日常联测只检查结果。

### 切换版本时的图稿对照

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

### 嵌入接口与图稿复核

以下两轮使用同级 HelixExpr `a9cfb61`，测量时使用的输入见[数据、字体与打包环境](#数据字体与打包环境)。
当时的本地清单仍写 `0.1.2`，两份锁文件都没有记录提交号。
发布的 v0.1.2 缺少下列嵌入接口。HelixLang 从 `cf839e2` 分出 `expr-extensions`，
该提交已修正 `sin`、`cos` 与路径步进的歧义。

- HelixExpr `f8d3a6a` 按原文位置读取表达式。`bc23dea` 让完整程序、指令参数和 `each` 的绑定目标
  共用一次分词。`a9cfb61` 公开字段名的读取规则。
- `7061cec` 用 `bind_scoped` 区分输入列和外层局部名字。`6accf99` 把不连续的原文范围按一个程序绑定，
  `8012ffd` 向内层传递已知函数的参数个数。
- 从 `42a853f` 起，各段交出的中间闭包共用一份额外额度。最后可见的闭包仍按 `eval_bindings` 的次序
  扣除捕获开销。取回闭包时不重复执行宿主调用。

#### 完整程序

HelixLang `a382586` 在 Linux 上核对了 [386 条公共程序](#跨宿主联测)和[混合程序的作用域](../spec/programs.md#混合程序的作用域)。
取 `cf839e2` 的图稿、教程和技能包模板共 67 份，分别用 `cf839e2` 和 `8800ec6` 编译。
SVG、HTML、PDF 和 PNG 共 268 对文件逐字节相同。178 组专题图的 SVG 与原图一致。
独立安装后 54 份模板都能编译，其中 29 份与金样逐字节相同。
对照结束后，`a382586` 用 `extract.py` 把 `as` 和 `each` 的模板改为 `label-jump` 和 `pic-sloped`。

#### 数据、字体与打包环境

两轮都给 `coverage.hxs` 传入 `figures/coverage.tsv`。有非 ASCII 文字的图使用 Noto Sans CJK 正体和粗体，
`ex-timeline.hxs` 的上标 `⁶` 另用 AR PL UMing 正体。

离线打包演练先将 HelixExpr 打包并解开。在 HelixLang 的临时归档中将路径依赖换成版本要求，
用临时 Cargo 配置的 `[patch.crates-io]` 指向解开的公共库。核对 `cargo tree` 后再打包、解包、
运行测试并安装 `hxe` 和 `hxs`，全程不从同级源码目录读取依赖。原生和 WASM 使用相同的嵌入接口。

#### 绘图参数

HelixLang `02b89bc` 至 `1bfbf9d` 复查了[绘图参数](../spec/programs.md#绘图参数)的求值范围、图形名的类型、
不透明度越界和空循环的检查。旧版按空白分隔实参，后一项以 `+`、`-` 或 `(` 开头时要加花括号。
现行构造函数用逗号分隔实参。

在 `1bfbf9d` 上，[编辑器测试](../../tools/test_gallery.mjs)把每段程序写入 26 个绘图位置，
部分位置用管道把返回值换成点、名字或不透明度，多语句程序写成表达式块。
386 条公共程序和 tva 原有的 935 条测试通过对照。

- 202 条成功程序共做 5,252 组直接写入和提前绑定的对照。2,678 组出图，SVG 逐字节相同。
  另 2,574 组因类型不符、差集为空或超出额度等原因报错，两种写法的诊断一致。
  另用 `[3,4]` 和 `"warm"` 补入数值点和颜色名，26 个位置都能核对成功出图的情形。
- 155 条检查或求值错误共 4,030 次，核对原因和表达式内的出错位置。
  29 条语法错误共 754 次，全部拒绝。缺少操作数时，新加的右花括号可能成为报错位置。
- 180 组专题图由带来源的编译结果还原 SVG，与页面逐字节相同。每组再放入空循环和单次循环，
  分别得到空画布与原图。独立技能包的 57 份模板全部编译通过，其中 30 份与金样逐字节相同。
- 7 份图稿、6 份教程和 57 份模板共 70 份源码，两版各写出四种格式，280 对文件逐字节相同。
  原有的 179 张专题图均未改变，新增[沿法向和沿纵轴移动](../topics/coordinates.md#沿法向和沿纵轴移动)。

Linux 上的 Firefox 161 用[工作线程测试](../../tools/check_worker_memory.py)连续编译 12 轮，
6 组输入各自第 12 轮与第 1 轮的 WASM 线性内存容量相同。画 4,096 个圆时，`02b89bc` 为 15.125 MiB，
增加空块标记后的 `1bfbf9d` 为 16.875 MiB，`40a5171` 用 `Option<NonZeroUsize>` 存储从 1 开始的
循环序号后为 14.125 MiB。[来源测试](../../tests/source_map.rs)逐项核对 4,096 个编号和循环后的第一条语句。
读数的含义见[浏览器内存](#浏览器内存)。

#### 程序边界与首错

早期宿主测试给有返回值的程序补分号或追加绑定。在 `3a3af78` 上把 202 条成功用例原样传给
`compile`，只有 3 条通过，另 199 条都被要求补分号。补分号会丢弃返回值，也就查不出这个问题。
[跨宿主联测](#跨宿主联测)先执行原文，再插入绘图语句。

在 `7d38ef1` 上，插入绘图指令把同层计算拆成几个独立的程序。分段传值丢失了函数的参数个数，
改变了报错顺序，还重置了工作量。对照[作用域用例](../spec/programs.md#混合程序的作用域)，
应报 `Arity` 的调用返回了 1，应报 `UnknownName` 的程序先报 `Bounds`，第二个 `range` 也没有触发 `Limit`。
[分段求值接口](#绑定结果和可见范围)按整个程序绑定，逐段交出当时的值，不重放宿主调用。

同一版还把[直接写进路径的 `cos(0)`](../spec/programs.md#表达式的结尾)误读为路径操作。
剩下的 `(0)` 让 `if` 选择了另一分支，画出到 `[30,40]` 的余弦曲线。`sin` 也有相同冲突。
当时空循环只检查语句边界等少数项目，漏过了缺少操作数和 `abs()` 缺参的错误。
给空数组补一项再检查会额外执行一次 `item([],0)`，因此空块的检查单独进行。

跨目标比较时，数学函数的末位可能不同。例如核对 `exp(1.0)`，Linux x86_64 的结果为
`2.718281828459045`，WASM 为 `2.7182818284590455`。两个值是相邻的双精度浮点数。
分别调用各自目标上的 Rust `f64::exp`、HelixExpr 和 HelixLang，三处的位模式一致。
要显示六位小数，写 `fmt("%(:.6)",exp(1.0))`，两边都显示 `2.718282`。

#### 数组坐标与标点

下表比较 HelixLang `9c1db87` 和 `2840999`，两次都使用同级 HelixExpr `a9cfb61`。
绘图参数的例子见[坐标](../../tests/coordinates_as_values.rs)、[样式与标注](../../tests/drawing_arguments.rs)
和[标点](../../tests/symbols.rs)。[图框测试](../../tests/current_box.rs)还核对了表达式、调用方输入和
注册图块提供的 `"ink"`，同一个锚点在不同语句中按各自使用时的图框取点。

| 对照内容 | 结果 |
| --- | --- |
| 公共程序 | [跨宿主联测](../../tools/check_expr_hosts.py)覆盖 386 条程序，其中 202 条成功、184 条报错。对照 `hxe`、`hxs` 和插入绘图语句后的 `hxs` |
| 原有图稿 | `figures/`、教程与技能包中原有的 67 份图稿各写出 SVG、HTML、PDF 和 PNG。64 份图稿的 256 个文件逐字节相同，另三份只改了图注 |
| 专题图 | 178 组中 177 组的 SVG 与迁移前逐字节相同。`spacing-corner` 的两段图注随间距语法更新。命令行和 WASM 各自编译的 178 组都与现行页面一致 |
| 网页与离线技能包 | 网页编辑器逐图检查来源位置。单独解包后 56 份模板都能编译，其中 29 份与金样逐字节相同 |

图稿对照时沿用[上一轮的字体和数据](#数据字体与打包环境)。
`callout.hxs` 的图注改为 `xy` 与 `lerp`。`ex-stress-08-decor.hxs` 改为渐变数组，
`ex-stress-10-table.hxs` 改为 `alpha` 调用，并将该行上移 3 像素。
这三份图稿的 SVG 和 HTML 各只改动一行文字。将 PDF 渲染为与 PNG 同尺寸的位图后，
两种位图的差异都落在相应的图注范围内。

这次对照的两个提交都通过 `../helixexpr` 读取嵌入接口。按[离线打包办法](#数据字体与打包环境)
在临时归档中改用本地生成的包，核对依赖树、测试解包后的代码，再分别安装 `hxe` 和 `hxs`。
当前使用的 HelixExpr 源码见[依赖与发行](#依赖与发行)。

#### 图元与绘图指令

从 `5c2a1c9` 的文字图元试点扩展到全部图形时，原有 7 份图稿、6 份教程和 58 份技能模板的 SVG、HTML、PDF 和 PNG 共 284 对，逐字节相同。
181 组专题图分别由原生编译器和 WASM 核对。独立技能包中的 31 份模板也与所附 SVG 逐字节相同。

对照 `05b3bcd` 和 `497b557` 的编译器，用相同的数据和字体分别运行迁移前后的图稿。

- 7 份图稿、6 份教程和 58 份技能模板写出的 SVG、HTML、PDF 和 PNG 共 284 对，全部逐字节相同。
- 53 段规范示例的 SVG 逐字节相同。181 组专题图中，180 组的 SVG 不变，`spacing-corner` 只改了两段文字。
- `tools/check_expr_hosts.py` 核对 386 个公共程序在 `hxe`、纯计算的 `hxs` 和含绘图语句的 `hxs` 中的结果或错误。

# HelixExpr 与绘图宿主的核对

构建版本与发行步骤见[维护目录](README.md#依赖与发行)。公共程序的[一致性判据](../spec/programs.md#完整程序的判据)
适用于输入和函数环境相同的两个入口。

## 跨宿主联测

在 HelixLang 根目录运行 `cargo test --locked --test expr_host`，只核对独立求值和绘图入口。
同级目录有包含提交 `5cd509f` 的 tva 仓库时，运行 `python3 tools/check_expr_hosts.py`。
[联测脚本](../../tools/check_expr_hosts.py)用 `cargo metadata --locked` 找到本次构建的 HelixExpr，
在临时目录解包指定版本的 tva，无需切换工作目录中的分支。

[公共规范](https://github.com/wang-q/helixexpr/blob/v0.2.3/docs/spec/cases.md)有 15 组共 673 条用例。
[图稿入口](../../tests/expr_host/corpus.rs)读取每条用例的源码和阶段，
脚本核对这些输入与本次使用的公共库规范一致。
全部用例先原样执行。346 条成功用例核对返回值、类型和顶层绑定，327 条错误用例核对首错类别、
行列和原文片段。再在每条用例之前插入一个圆，按新行号复查结果和首错。成功用例还在每个
完整语句之后分别插入同一个圆，核对闭包调用的值或错误范围。嵌入绘图参数时，数值和文本分别
放进坐标和文字位置，语法错误核对带分号的写法，其他错误放在同一个表达式块中。

命令行联测给两个 `hxs` 入口都传入 `--work-limit 1000000`，与 `hxe` 默认额度一致。脚本逐条运行 `hxe -F`、纯计算的 `hxs` 和插入一个圆的 `hxs`，核对退出状态、报错和出图条件。
`hxe` 额外提供标准环境和会话，[五条用例](../spec/programs.md#输入与宿主)因此可以单独在 `hxe` 中执行。

### 函数和坐标

[库入口](../../src/lib.rs)用 `pub use helixexpr as expr;` 保留 `helixlang::expr` 路径。
两个路径指向同一个 `Value` 类型。[闭包联测](../../tests/expr_host/drawing.rs)
把独立程序定义的函数传入图稿，在图稿中调用并捕获它，再将新函数交回独立程序求值。

[单位圆](../spec/coordinates.md#用单位圆核对角度)用 HXS 的 `rad` 换算角度，再用公共库里的正弦和余弦求坐标。
圆上的点约为 `[362.5833,335]`。[完整图稿](../tutorials/01-a-unit-circle.hxs)的切线端点横坐标为 380，纵坐标约为 345.0555。
[单位圆测试](../../tests/program_syntax/expr_baseline.rs)用弧度单独计算两处坐标。

[宿主对照测试](../../tests/expr_host/drawing.rs)按图稿顺序用 HelixExpr 求出 28 个数值和切点数组
`[@tx,@cy]`，逐项核对类型和值。独立求值器同样注册 `rad`，切点为 `[380,270]`。
把这些结果作为外部输入传给去掉绑定语句的图稿，得到的 SVG 与原稿逐字节相同。

### 与 tva 核对表格运算

[同一份 TSV](../../tests/expr_host/inputs.tsv) 的首行数据为 `001`、空字段和 `9007199254740993`。
[绘图宿主](../../tests/expr_host/drawing.rs)按列推断类型，得到浮点数 1、
空字符串和浮点数 9007199254740992。[tva 联测](../../tools/tva_expr/tva.rs)按字段转换，
得到整数 1、`null` 和整数 9007199254740993。
[共用测试](../../tests/expr_host/shared.rs)在开启和关闭优化时分别核对三个字段。

[联测脚本](../../tools/check_expr_hosts.py)核对 74 个公共函数、7 个环境函数和原版 935 个独立测试的名单，
加上 388 条参数化用例，运行 tva 原来的 1,323 项表达式测试。

另用[两套求值器](../../tools/tva_expr/tva.rs)对照 896 条通用输入和 505 条按行输入。
用例采用 HelixExpr 的语法，联测在执行 tva 前还原它的函数名、文本比较、乘方和位置参数。
其中 977 条成功且结果相符，通用表的标量浮点数允许绝对误差小于 `1e-10`。
两边都报错的 250 条分别核对[通用诊断](../../tools/tva_expr/errors-cases.tsv)和
[按行诊断](../../tools/tva_expr/errors-rows.tsv)中的类别与可用位置。
其余 174 条分别断言两边的不同结果，包含 127 条通用输入和 47 条按行输入。
例如 `pow(2,3)` 在 tva 返回浮点数 8，在 HelixExpr 返回整数 8。`default(0,20)` 在 tva 返回 20，在 HelixExpr 保留 0。
[测试来源](https://github.com/wang-q/helixexpr/blob/v0.2.3/docs/maintenance/test-sources.md)列出 tva 和 Perl 的原始用例。

[命令行对照](../../tools/check_tva_expr.py)用原手册的 8 条命令处理 `diamonds.tsv` 的 53,940 行，
按两边的文本比较语法分别构造筛选条件。`skip-null` 的表头包含表达式，分别核对两种写法。
其余输出逐字节比较，覆盖 5 种输出模式及 `extend`、`mutate` 两个别名。换文件时交换列序，
核对按名读取、同名遮蔽、按列号读取、跨行累计和首错前已写出的行。

## 分布与抽样

[公共函数](../spec/programs.md#概率分布与样本统计)可以先在 `hxe -E` 中单独计算。
用 `cargo test --locked --test expr_host --test imports --test quantiles --test regression --test plot_examples`
复测函数值、跨文件调用、数值和图上位置。换锁文件后重新构建原生和 WASM，再做[站点核对](gallery.md#构建与核对)。

| 输入 | 检查内容 |
| --- | --- |
| `dist:normal_quantile as @q; @q(0.025,upper_tail=true,sd=2,mean=10)` | 约 13.9199279691。把函数值从项目库传入图稿后仍按名字绑定选项 |
| `dist:normal_cdf(9,upper_tail=true)` | 约 1.1285884059538408 × 10⁻¹⁹。按相对误差 1e−10 比较，避免把 0 判成相等 |
| `dist:normal_sample(8,42)` | 与同种子抽取 12 项的前 8 项相同。绘图语句、无关的抽样和一次超限后重试不改变序列 |
| `first(dist:normal_sample(20000,42))` | 100 万单位下报工作量耗尽。下一次用同一工作线程抽取 8 项应成功 |
| `map([0.5,-1,0.9],dist:normal_quantile)` | 第二项报 `Domain`。核对独立求值器和图稿的首错位置，图稿中的项号从 1 起算 |

将以下程序保存为 `qq.hxs`，运行 `target/release/hxs qq.hxs --profile --work-limit 1000000`。
程序构造并排序样本、计算概率、逐项调用回调，最后只返回点数，不生成图元。

```hxs
import("plot.hxs") as @plot;
count(@plot:stat:qq(range(0,4000),dist:normal_quantile))
```

下表为原生发行构建的 `charged`，包含内置库初始化。第一行在 `f404d142` 的原生默认额度下测量，
其余两行使用 HelixExpr 0.2.3。把 `4000` 换成 `1000` 可复测第一列。

| 回调 | 1,000 项 | 4,000 项 | 4,000 项的 WASM 结果 |
| --- | ---: | ---: | --- |
| 0.2.2 下绘图库的有理函数近似 | 293,980 | 1,130,177 | 超限 |
| `@plot:stat:normal_quantile` | 209,134 | 791,134 | 4000 |
| `dist:normal_quantile` | 119,072 | 431,072 | 4000 |

[原生测试](../../crates/helixlang-engine/tests/quantiles.rs)还把输入倒序，逐项检查理论分位数递增和观测值顺序。
[工作线程](../../tools/test_gallery.mjs)核对首末横坐标。用 R 的 `qnorm(ppoints(4000))[c(1,4000)]` 复算，
两端约为 −3.6622599309 和 3.6622599309。回归临界值的复算见[拟合与诊断](large-data-graphics.md#用-r-复算)。

[共用样本的两幅图](../charts/quantiles.md#直方图和-qq-图共用一份样本)共扣 223,331 单位。
一次生成 1,000 个样本，分箱和 QQ 图各读一遍，理论密度曲线另取 81 个位置。
[整图测试](../../tests/plot_examples.rs)从右图每个点的纵坐标重建 16 个箱的频数，再按左图纵轴核对柱高。
检查抽样序列时固定 HelixExpr 版本。默认均匀数可逐位比较，含超越函数的结果允许[浮点末位差异](#程序边界与首错)。
在 Linux x86_64 上，Firefox 161 和 Edge 149 运行同一份 WASM。两端的 1,000 个正态样本分别与原生程序比较，
最大绝对差约为 1.24 × 10⁻¹⁴。两个面板合成的 SVG 与原生输出逐字节相同。

### 发行文件大小

使用 Linux x86_64、Rust 1.100.1，分别在 `f404d142` 和接入 0.2.3 后运行下列命令。
命令行与 WASM 都包含内置的 HXS 库，文件大小以字节计。压缩列使用 Python 3.11.11 的 `gzip.compress(data,compresslevel=6,mtime=0)`。

```console
$ cargo build --locked --release --bin hxs
$ cargo build --locked --release --manifest-path skills/helixlang/maintain/wasm/Cargo.toml --target wasm32-unknown-unknown
```

| 文件 | HelixExpr 0.2.2 | HelixExpr 0.2.3 | 压缩后 0.2.2 | 压缩后 0.2.3 |
| --- | ---: | ---: | ---: | ---: |
| `target/release/hxs` | 15,137,640 | 15,218,520 | 5,570,159 | 5,611,215 |
| `target/wasm32-unknown-unknown/release/hxswasm.wasm` | 7,935,471 | 8,012,959 | 2,753,738 | 2,779,333 |

## 程序边界与首错

先把程序原样交给两个入口。有返回值的程序若补上分号，结果会被丢弃。
按[混合程序的作用域](../spec/programs.md#混合程序的作用域)插入绘图指令后，
核对闭包捕获的值、函数参数个数、工作量和首错。
[分段求值接口](../GRAMMAR.md#词法与语句)按整个程序绑定，逐段交出当时的值，不重放宿主调用。

[路径中的 `cos(0)`](../spec/programs.md#表达式的结尾)要作为函数调用读完。
[空循环](../spec/programs.md#空循环也要读完块体)里的 `abs()` 应报缺参，`item([],0)` 不执行。
给空数组添一项会额外触发越界错误。

跨目标比较时，数学函数的末位可能不同。例如核对 `exp(1.0)`，Linux x86_64 的结果为
`2.718281828459045`，WASM 为 `2.7182818284590455`。两个值是相邻的双精度浮点数。
分别调用各自目标上的 Rust `f64::exp`、HelixExpr 和 HelixLang，三处的位模式一致。
要显示六位小数，写 `fmt("%(:.6)",exp(1.0))`，两边都显示 `2.718282`。

### 绘图调用的等价写法

固定输入、字体和图元次序，逐组比较 SVG 的字节。

| 组数 | 输入与改写 |
| ---: | --- |
| 27 | 圆心横坐标取 0、−12、12，纵坐标取 0、4、−4，半径取 1、10、0.25。比较直接调用、管道传圆心、管道用 `_` 传半径、命名参数 `r` |
| 56 | 同一个圆使用 `width`、`stroke`、`fill`、`opacity`、`dash`、`shadow`、`name`、`pattern` 中两个不同选项。保留书写次序，比较一次设置、用 `with` 设置第二项和绑定后再修改 |
| 25 | 上述前五个选项各取一个作样式默认值和直接设置，允许同名。交换 `style` 与直接设置的次序 |
| 60 | 圆、折线、文字、矩形、椭圆、弧、扇区、带箭头的直线、带记号的直线、文字行、公式、网格各试放大、旋转、平移、负缩放和组透明度。比较数组组、块体组和数组组再接 `with` |

把直接选项改成样式时，另查[默认描边](../spec/painting.md#默认描边和填充)。
`draw circle([0,0],5,width=2);` 有默认描边。将 `width=2` 改为 `style=options(width=2)` 后，
圆没有填充或描边。空的 `style=options()` 也会阻止补描边。要保留边框就显式设置 `stroke`。

[坐标](../../tests/expression_values/coordinates_as_values.rs)、[样式与标注](../../tests/program_syntax/drawing_arguments.rs)和[标点](../../tests/program_syntax/symbols.rs)各有绘图参数的对照。
[图框测试](../../crates/helixlang-engine/tests/drawing_coords/current_box.rs)核对同一个 `"ink"` 锚点在不同语句中按当时的图框取点。
三个 Rust 入口的输出对照见[写出与精度](rendering.md#写出与精度)。

### 命名参数的检查时机

将表中表达式分别放进 `if(false,表达式,1)`、`each [] as @i { 表达式; }` 和 `each [1] as @i { 表达式; }`。表中“通过”只表示未触发错误。

| 表达式 | 未选分支 | 零次 | 一次 |
| --- | --- | --- | --- |
| `circle([0,0],r=1,r=2)` | 报错 | 报错 | 报错 |
| `circle([0,0],1,r=2)` | 通过 | 通过 | 报错 |
| `window([1,2],1,1,step=1)` | 报错 | 报错 | 报错 |
| `circle([0,0],1,fil="bg")` | 报错 | 报错 | 报错 |

`point` 的第二个位置参数与 `name`、`text` 的第二个位置参数与 `text`、`grid` 的第三个位置参数与 `step` 都与第二行相同。HelixExpr 在解析调用时能看见两个同名键，也认识内置的 `window`。绘图函数的位置参数与字段名之间的对应关系由 [Graphic::set](../../crates/helixlang-syntax/src/syntax/parse/graphic/options.rs) 在调用时检查。

分别在 `circle([0,0],5,fil="warm")`、`circle([0,0],5) | with(fil="warm")` 和 `options(fil="warm")` 中拼错 `fill`。三处都报告 `UnknownName`，指向 `fil` 并建议 `fill`。在 `circle` 或 `with` 的同一次调用中写两次 `fill`，两处都报告 `Duplicate`，指向第二个键。

[命名参数测试](../../tests/program_syntax/named_options.rs)区分解析时检查的重复键和求值时才发现的位置参数冲突。

## 构建与运行测量

下列数据用 HelixLang `01df48c5`、HelixExpr 0.2.2、Linux x86_64 和 rustc 1.100.1 测得。

### 原生与 WASM 构建

每轮将 `CARGO_TARGET_DIR` 设为一个新的空目录。原生与 WASM 构建依次运行，共用这一轮的目录，耗时包含编译依赖。

```console
cargo build --offline --locked --release --bin hxs
cargo build --offline --locked --release --manifest-path skills/helixlang/maintain/wasm/Cargo.toml --target wasm32-unknown-unknown
```

| 构建 | 三次耗时（秒） | 输出字节数 |
| --- | --- | --- |
| `hxs` | 18.75、18.56、18.71 | 14,747,632 |
| `hxswasm.wasm` | 35.78、35.45、35.49 | 7,184,651 |

从该目录下的 `release/hxs` 和 `wasm32-unknown-unknown/release/hxswasm.wasm` 取文件大小，未压缩。

### 浏览器内存

先运行 `python3 tools/pages.py`，再运行 `python3 tools/check_worker_memory.py`。
[测量脚本](../../tools/check_worker_memory.py)用本机浏览器加载站点包中的编译器和工作线程。
每种输入新建一个工作线程，连续编译 12 次。每次只改末尾注释，打开来源追踪，
核对普通 SVG 和圆的数量。脚本在实例就绪、首次编译和第 12 次编译后列出线性内存大小。

本机 Firefox 161 和 Edge 149 的七个实例就绪后均为 3.125 MiB。首次与第 12 次编译后的容量逐组相同。
表中记录 `wasm.memory.buffer.byteLength`，按 1,048,576 字节换算为 1 MiB。
线性内存按 64 KiB 的页增长，释放临时对象后页面可复用。该读数只包含实例的线性内存。

| 输入 | 编译后容量（MiB） |
| --- | ---: |
| 覆盖度图 | 3.375 |
| `each` 画 1,000 个圆 | 5.875 |
| `each` 画 4,096 个圆 | 13.5625 |
| JSON 传入十万个整数 | 7.9375 |
| 闭包捕获十万个整数 | 4.875 |
| 数组嵌套 96 层 | 3.3125 |
| 在 SVG 中嵌入两倍采样的散点 | 3.8125 |

最后一例的内嵌 PNG 为 138 × 138 像素。四角依次是左上红、右上绿、左下蓝、右下黄。
中心先画半透明红点，再画半透明蓝点，得到 RGBA (85, 0, 170, 192)。组的透明度 0.5 留在外层 SVG。
脚本按通道允许两级舍入差，另查折线和文字是否仍在图像外。

[工作线程测试](../../tools/test_gallery.mjs)另检查 JSON 嵌套、公共工作量、数组深度和 `each` 次数超限。
每次报错后立即用同一个工作线程重画一个圆，核对结果与报错前相同。

### 解析、求值和出图

运行 `cargo run --locked --release --example hxs_cost`。
[计时程序](../../examples/hxs_cost.rs)把读表、求值、编译和写出分开。
首次解析单独计一次，其余各项预热后取七组均值的中位数。

| 操作 | 耗时（微秒） |
| --- | ---: |
| 首次解析点数组表达式 | 53.975 |
| 读 53 行 TSV | 10.503 |
| 重复解析同一表达式 | 2.629 |
| 绑定三项输入 | 0.053 |
| 复用程序映射 53 个点 | 15.964 |
| 复用优化程序映射 53 个点 | 15.938 |
| 编译完整覆盖度图，输入表已读入 | 185.928 |
| 从已有图元写出覆盖度 SVG | 50.259 |
| 循环画 1,000 个圆，坐标和颜色直接写在语句里 | 2517.832 |
| 同一循环先用 `as` 绑定坐标和颜色 | 2803.794 |

两种映射结果与图稿里的 `@curve` 逐项相等。两种画圆方式的 SVG 逐字节一致。

[闭包计时](../../examples/expr_cost.rs)另测保留一列输入的成本。
运行 `cargo build --locked --release --example expr_cost`，单独启动 `target/release/examples/expr_cost` 五次，取中位数。
`@data` 是十万个整数。创建 `x => item(@data,@x)` 的闭包耗时 0.431 微秒，
随后调用 100 次共用 9.498 微秒。该程序还单独测量[百万点的图元构造](hosts.md#百万点的图元构造)。

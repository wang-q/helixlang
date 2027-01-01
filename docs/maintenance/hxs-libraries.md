# HXS 绘图库的核对

按职责查[函数表](../FUNCTIONS.md#绘图标准库)，按画图任务查[用法](../INTEGRATIONS.md#绘图标准库的用法)和[图形与画法](../charts/README.md)。
修改库时分别检查[导入与诊断](#导入与诊断)、[单文件发行](#内置标准库与单文件发行)和[数据图规模](#数据图规模回归)。
文件返回值的取舍见[库文件与静态导入](../DESIGN.md#库文件与静态导入)。

## 双实例与散点图例

把下面三份文件放在同一目录。第二份和第三份只列正文，分别在开头加一行 `import("./symbols.hxs") as @symbols;`。

`symbols.hxs` 返回一个接收两个参数的匿名函数。它创建局部函数并返回记录。第二个字段里的函数会再调用第一个函数。

```hxs
(color,radius) => {
    (p => circle(@p,@radius,fill=@color)) as @dot;
    (p => group([@dot(@p)])) as @badge;
    [["dot",@dot],["badge",@badge]]
}
```

`main.hxs` 在创建两个实例后重新绑定半径，先画第一个实例。

```hxs
@symbols("accent",3) as @small;
@symbols("warm",6) as @large;
99 as @radius;
draw @small:badge([10,10]);
draw @large:dot([30,10]);
```

`chart.hxs` 把同一份库的组值交给散点系列。这里需要一个已经构造好的匿名组。

```hxs
@symbols("accent",3) as @small;
@small:badge([0,0]) as @mark;
draw chart([0,0],[200,100])
    | scatter(x=[1,2],y=[3,5],mark=@mark,legend="A");
```

在该目录运行 `hxs main.hxs` 和 `hxs chart.hxs`。[导入测试](../../tests/imports.rs)读取上面三段程序，用文件表和内联函数分别编译，对照两份 SVG。

| 图稿 | IR 项 | 独立核对的位置和外观 |
| --- | ---: | --- |
| `main.hxs` | 2 | 逻辑坐标 (10,10) 处是半径 3 的 `accent` 圆，(30,10) 处是半径 6 的 `warm` 圆。SVG 画框 29 × 12 |
| `chart.hxs` | 28 | 两个样本中心为 (0,0)、(200,100)，图例圆心为 (226,90.4)，三个圆的半径都是 3。图例纵坐标使用内置字体 |

只把库里的圆半径改为 `@radius + 1`。首图的半径变为 4 和 7，次图的两个样本及图例都变为 4。两次调用各自保留创建实例时传入的半径。

## 导入与诊断

在仓库根目录核对[静态导入](../spec/programs.md#静态导入)和磁盘文件。文件表和加载器的调用见[多文件图稿](../INTEGRATIONS.md#多文件图稿)。

```console
$ cargo test --locked -p helixlang-syntax --lib parse::libraries
$ cargo test --locked -p helixlang-syntax --lib parse::bundled
$ cargo test --locked -p helixlang-engine --lib libraries::
$ cargo test --locked --test imports --test expr_work
$ cargo test --locked --test cli project_
```

语法包检查[跨文件调用的错误位置](../../crates/helixlang-syntax/src/syntax/parse/libraries.rs)，并核对[内置库](../../crates/helixlang-syntax/src/syntax/parse/bundled.rs)与磁盘文件是否一致。
编译包的[作用域测试](../../crates/helixlang-engine/src/libraries.rs)区分无返回值和显式 `null`，检查私有绑定和报错次序。
库中第一行是 `int('bad') as @x;`、第二行是绘图指令时，先报告第二行的语法错误。只写 `1 as @宽;` 时缺少返回值，诊断位于文件末尾的第 1 行第 9 列。

| 输入 | 预期 |
| --- | --- |
| A 和 B 分别导入 `./c.hxs` 和 `../c.hxs`，指向同一文件 | 每次编译只读取、初始化 C 一次。用 1 和 2 调用返回的函数，分别得到 600001 和 600002 |
| 以 `./lib/a.hxs`、`lib/../lib/a.hxs` 两个名字导入 | 同一份文件，同一份结果。相同导入别名报重复绑定 |
| A 导入自身，或 A、B、C 首尾相接 | 在闭环的导入处失败，列出从入口到重复文件的路径 |
| 缺文件、路径越界、符号链接指向根目录外、虚拟文件重名 | 指出引用文件和目标。虚拟文件集合自身冲突时指出两个输入名 |
| 路径来自变量，导入写在未选分支中，普通语句后才导入 | 在导入位置拒绝，不能等分支运行时再读文件 |
| 库直接读取主文件的 `@rows`，或入口直接读取库内的 `@make` | 拒绝未绑定的名字。把 `@rows` 传给库返回的函数后可用 |
| 库只构造 `circle`，或在空循环中写 `draw` | 前者可以返回图元值，后者按指令拒绝，不能只检查最终 IR 项数 |
| 入口经 `wrap.hxs` 取得 `lib.hxs` 的函数，第二行写 `1 as @长; map(['1','bad'],@f)` | 首错指向 `lib.hxs:2:6` 的 `int`，调用处为 `main.hxs:2:10` 的 `map` 第 2 项。只转交函数的 `wrap.hxs` 不在调用链中 |
| 文件数、源码总量、依赖深度或图元展开超限 | 每项分别测边界及多一项。不得靠重新进入求值器重置计数 |

[导入测试](../../tests/imports.rs)另将[分组统计](../topics/groups.md#长表与样式表)的第一份图稿拆成三个文件。样式库导入标记，主图导入样式并接收 TSV。两组的颜色、半径和图例文字须与原图稿一致。
[命令行测试](../../tests/cli.rs)另查根目录外的符号链接、输出的硬链接和失败后保留的旧图。

运行 `python3 tools/pages.py` 复核打包的 Worker。CLI、Rust 和 WASM 都给入口传入
一行横坐标为 3 的表，库中半径先取 2 再取 4，分别与相同的内联圆对照。
库改为第二行调用 `int('bad')` 后，诊断指向 `dot.hxs:2:3`，错误类别为 `Type`，
调用点为 `main.hxs:3:6`。浏览器由调用方传文件表。

### 库和入口共用工作额度

另建一个目录，将 `str:len(fmt("%(:600000)",0))` 保存为 `lib.hxs`，下面的图稿保存为 `main.hxs`。

```hxs
import('./lib.hxs') as @a;
@a as @宽; draw circle([0,0],1); str:len(fmt("%(:600000)",0))
```

```console
$ hxs main.hxs --profile
$ hxs main.hxs --profile --work-limit 1000000
```

第一条命令使用[原生默认额度](../spec/output.md#求值工作量)。入口返回 600000 并画出一个圆。HelixExpr 0.2.2 的报告为 `budgets=1 charged=1200062`，两个 `fmt` 各扣 600013。
第二条命令在 `main.hxs:2:41` 的 `fmt` 超限，失败前已扣 600062。库初始化和入口共用一份额度，列号按字符计算。

[导入测试](../../tests/imports.rs)用 `WorkOptions::compile_with_loader` 指定 100 万单位，把第二次计算分别放入返回值、圆的半径、`each` 的输入和循环体。库正文换成 `1` 后这些入口都能完成。
另将计算放在两轮循环的绘图参数中。无导入时各轮有独立额度，导入后第二轮超限。
[独立求值测试](../../crates/helixlang-engine/tests/expr_work.rs)只用 HelixExpr，比对两次独立求值和一次求值内调用两个外部函数。

## 内置标准库与单文件发行

桌面程序和 WASM 从[嵌入表](../../crates/helixlang-syntax/src/syntax/parse/imports.rs)读取标准库。Linux 和 macOS 可在仓库根目录模拟[发行流程](../../.github/workflows/publish.yml)。

```console
$ cargo test --locked -p helixlang-engine --lib bundled::
$ cargo test --locked --test standard_library --test imports
$ cargo build --locked --release --bin hxs
$ python3 tools/math_notices.py
$ tar -czf target/hxs-local.tar.gz -C target MATH-LICENSES.txt -C release hxs
$ python3 tools/check_release.py target/hxs-local.tar.gz
```

[接口测试](../../tests/standard_library.rs)核对九组函数的 90 个字段、参数个数和两种导入方式的输出。
[语法包测试](../../crates/helixlang-syntax/src/syntax/parse/bundled.rs)核对磁盘与内置源码。[编译包测试](../../crates/helixlang-engine/src/bundled.rs)核对未知库名的诊断和初始化次数。
同时导入 `plot.hxs` 与 `./plot.hxs` 时，宿主只读取项目副本。删除副本后，带 `./` 的导入应报错。

| 交付物 | 核对方法 |
| --- | --- |
| [桌面归档](../../tools/check_release.py) | 含 `hxs` 或 `hxs.exe` 和 `MATH-LICENSES.txt`。解到空目录，检查四个圆、变宽线段的轮廓、堆叠面积的上沿和树图 PNG 的尺寸 |
| [Cargo 源码包](README.md#发布前核对) | HXS 语法包保留 [`library/plot.hxs`](../../crates/helixlang-syntax/library/plot.hxs) 和各子目录的 HXS 源码，解包后重新编译并运行测试 |
| [站点和独立技能包](gallery.md#构建与核对) | [工作线程测试](../../tools/test_gallery.mjs)对照 SVG、绘图来源和诊断。单文件传正文和数据，项目导入另传 `entry` 和 `files` |

在 Firefox 和 Edge 中检查同名导入，再用同一工作线程运行[循环取函数](#循环取函数)的 1,024 点示例。循环内直接取字段应超限，改为循环外绑定后应得到 1,024 个圆。

### 嵌入与初始化次数

`static LIBRARIES` 记录一个入口和 24 份依赖。Linux x86_64 优化构建和 WASM 中，25 份源码共 66,178 字节，逐字节查找时每份各出现一次。

完成[桌面构建](#内置标准库与单文件发行)和[站点构建](gallery.md#构建与核对)后，可用下面的程序统计每份源码在两个文件中出现的次数。次数随编译和链接方式而变，发行验收以解包后的运行结果为准。

```python
from pathlib import Path

library = Path("crates/helixlang-syntax/library")
for target in ("target/release/hxs", "target/wasm-dist/hxswasm.wasm"):
    binary = Path(target).read_bytes()
    for source in sorted(library.rglob("*.hxs")):
        print(target, source.relative_to(library), binary.count(source.read_bytes()))
```

运行时的初始化次数另查[工作量报告](../spec/output.md#求值工作量)。将 `import("plot.hxs") as @a; import("plot.hxs") as @b; 1` 保存为 `init.hxs`，运行 `hxs init.hxs --profile`。
两个别名指向同一份库。各处初始化表达式的 `visits` 都为 1。删去一条导入后，`charged` 仍为 14,043。只保留末尾的 `1` 时，扣费为 1，报告中没有 `std:` 项。
若把最后的 `1` 改为 `draw @a:geom:dot("warm",2); draw @b:geom:dot("cold",3);`，函数体中的表达式会执行两次。

取[分组统计](../topics/groups.md#长表与样式表)的第一份图稿保存为 `panels.hxs`，执行 `hxs panels.hxs --data docs/topics/groups/groups.tsv --profile`。
再把 `crates/helixlang-syntax/library/` 的内容连同各子目录复制到图稿旁，只把导入名改为 `./plot.hxs`。两次都将五行输入展开为十行，取出两组，每个面板各有两条折线和两组散点。

两种来源均为 `budgets=1 charged=22212`，得到 115 个图元和 13,979 字节的 SVG。用 `cmp` 比较两份输出，内容相同。
把样式表倒排后，图例的 `Signal +1` 排到 `Signal -1` 之前。

## 循环取函数

在 Linux x86_64、HelixExpr 0.2.2 和优化构建下，用[逐点示例](../LESSONS.md#逐点调用库函数时超限)比较三种写法。
依次替换 `range` 的上界，用 `--profile` 读取总扣费。每行的三份 SVG 逐字节相同。
第一种在循环内从 `@plot` 取函数。后两种分别在 `each` 外绑定 `@plot:position as @position;` 和 `@plot:position:jitter as @jitter;`。

| 点数 | `@plot:position:jitter` | `@position:jitter` | `@jitter` |
| ---: | ---: | ---: | ---: |
| 1 | 15,152 | 15,234 | 15,154 |
| 256 | 297,437 | 68,784 | 44,734 |
| 1,024 | 1,147,613 | 230,064 | 133,822 |
| 4,096 | 4,548,317 | 875,184 | 490,174 |

HelixExpr 的 `imports.rs` 在 `Plan::initialize` 初始化依赖。`eval.rs` 的 `load_inputs_from` 在每次求值时按外部值的结构计量。
因此初始化费用只付一次，反复从 `@plot` 取字段的费用却会随点数增加。
1,024 个点时，三种写法的 `unattributed` 依次为 985,196、86,060 和 4,140。循环外只绑定一次函数就能在网页额度内画完。
另外 `function.rs` 的 `Frame::invoke` 会对局部槽位和定义环境计量。合并实现文件后要同时检查这一项。
例如[位点布局](../../crates/helixlang-syntax/library/layout/groups.hxs)在进入逐行计算前取出 `p_score`，
[回归测试](../../crates/helixlang-engine/tests/manhattan.rs)用 8,192 个位点核对结果和额度。

用[净度分区散点图](../charts/pie.md#在净度分区内错开)单独检查定义文件的大小。图中有 2,000 个点，每个点各为角度和半径调用一次 `jitter`。
复制 `crates/helixlang-syntax/library/` 的内容，用 `./plot.hxs` 导入项目副本。将 `position/` 下 `points`、`areas`、`labels` 三份源码的函数定义放进同一个文件，
在文件末尾用 `concat` 按上述顺序合并原来的三份返回值。将 `plot.hxs` 中 `position` 的值和 `layout/groups.hxs` 中 `@dots` 的来源改成这个文件。
保持图稿中 `@jitter` 的绑定不变。三个文件分开时扣费 670,063，合并后为 910,107。
单看两处 `jitter` 调用，`exclusive` 合计从 170,000 升到 410,000，每次多 60。交换三段定义的顺序，六种排列的扣费和 SVG 分别相同。

### 复算画廊扣费

修改绘图库或升级 HelixExpr 前，先在仓库根目录构建发行程序，保存第一份报告。
[复算程序](../../tools/profile_gallery.py)使用 `target/release/` 中的 `hxs`，从工作目录提取图稿和表。

```console
$ mkdir -p out
$ cargo build --locked --release --bin hxs
$ python3 tools/profile_gallery.py > out/gallery-before.json
```

修改后重新构建。若有意改变画面，先[核对并更新插图清单](figures.md#更新页面和画廊)。

```console
$ cargo build --locked --release --bin hxs
$ python3 tools/profile_gallery.py > out/gallery-after.json
$ python3 tools/profile_gallery.py --compare out/gallery-before.json out/gallery-after.json
```

程序从[画廊](../../tools/gallery.py)选取含 `import` 指令的图稿。每幅图在独立的临时目录里运行
`hxs main.hxs --work-limit 1000000 --profile -o out.svg`，每张外部表各传一次 `--data`。
工作量报告须含 `std:plot.hxs` 的初始化位置。所有位置的 `exclusive` 与 `unattributed` 相加应等于 `charged`。
一幅图缺表、超限、报告不完整或 SVG 摘要与插图清单不符时，按图号、原文件和图名查错。修正后重跑全部样本。

接入 HelixExpr 0.2.3 后，428 幅图中有 160 幅导入标准库，
每幅使用一份[求值额度](../spec/output.md#求值工作量)。下表的读数为原生发行程序在每份 100 万单位下的 `charged`。
按主题另选的[跨格式样本](plot-composition.md#跨格式核对)单独核对。

| 报告分组 | 样本 | 中位数 | 最大值 | 对应图稿 |
| --- | ---: | ---: | ---: | --- |
| `charts_topics` | 图形指南 147 幅，数据分析案例 8 幅 | 32,487 | 964,421 | [`heatmap-11`，两组频数分别映射透明度](../charts/heatmap.md#两组频数分别映射透明度) |
| `spec` | 规范分册 5 幅 | 18,868 | 32,061 | [`chart-20`，分面中的类别与图例](../spec/chart.md#分面中的类别与图例) |

例如 [`bar-04`](../charts/bar.md#比较同一个月的两项读数) 的图名为 `monthly-pairs`，从 `charts/bar/rain.tsv`
取表，扣费 18,081。两份报告按图号对齐，分别列出增加、移除、位置或名称变动、图稿变化、表变化和 SVG 变化的图号。
`same_inputs` 只对图稿和各表名称、内容均相同的图累计扣费。`work_changed` 在这些图中列出
`budgets`、`charged` 或 `unattributed` 有变化的图号。若多幅图一起变化，先查[初始化次数](#嵌入与初始化次数)。
两边的中位数和最大值各取当次的完整样本。报告留在 `out/`，更新读数时保留原提交、样本范围和变化原因。

## 标记库验收

运行 `cargo test --locked --test marks_library`。[回归测试](../../tests/marks_library.rs)从内置入口取得点标记，
核对公开字段、私有绑定、错误位置和展开上限。两份[入口图稿](../INTEGRATIONS.md#点标记)与独立写出的内联图逐字节比较。
将[库源码](../../crates/helixlang-syntax/library/geom/marks.hxs)作为项目副本导入，只改横线颜色再恢复，普通放置、散点和图例须随之变化。分组统计另用原始行序和倒序表格各比一次。

在[点标记示例](../INTEGRATIONS.md#点标记)的散点图中只改 `barred` 的第三个参数。下表读取 SVG 中图例圆心、横线端点和文字起点的横坐标。两个样本中心始终为 (0,0) 和 (200,100)。

| 横线半长 | 图例圆心 | 横线两端 | 文字起点 | SVG 的 `width` |
| ---: | ---: | --- | ---: | ---: |
| 2 | 226 | 224 到 228 | 242 | 271.317 |
| 8 | 226 | 218 到 234 | 242 | 271.317 |
| 14 | 230.5 | 216.5 到 244.5 | 251 | 280.317 |

按[图例布局公式](data-graphics.md#图例布局)，默认左右各留 10。半长为 14、线宽为 1 时，两侧各需 14.5，图例圆心向右移 4.5，文字向右移 9。这一组可以检查图例列是否把描边也计入宽度。

另把标记换成 `@plot:geom:dot("accent",3)`，再与 `mark="Circle",stroke="accent"` 对照。两图均为 28 项，样本和图例中心相同。前者写出半径 3 的圆，后者在本例中写出从圆心向右伸出 4 的路径。两者不能只按图元数量判定等价。把 `dot` 调用换成 `group([circle([0,0],3,fill="accent")])` 后，SVG 逐字节相同。

## 分组库验收

[入口示例](../INTEGRATIONS.md#按样式分组)用 `shared.tsv` 画两组带误差的折线。`cargo test --test groups_library --test grouped_series` 从文档读取入口，用 Rust 文件表和空目录中的 CLI 编译，与分别指定两组数据的图稿对照。再用 `groups.tsv` 和 `composition.tsv` 核对样式顺序及其反序。缺键、键类型混用和未使用的重复样式键在库内检查。未知颜色和非法标记指向入口的选项，缺列、负误差和对数轴上的非正端点指向入口的 `draw`。

用[单面板试稿](large-data-graphics.md#单面板一次求值)的 8192 行、32 组输入，保留 `batch.hxs` 和 `series_rows.hxs`，在入口首行加 `import("plot.hxs") as @plot;`，将 `@batch:split` 换成 `@plot:data:split`。用发行构建的 `hxs --profile` 读取求值工作量，分别与同一绘制次序的试稿比对 SVG。

| 绘制次序 | 试稿 | `data:split` | SVG 对照 |
| --- | ---: | ---: | --- |
| 按组 | 792248 | 462110 | 逐字节相同 |
| 按层 | 792195 | 462057 | 逐字节相同 |

两种次序各生成 8314 个图元。`split` 先检查样式键唯一，再把每个键的样式和该键的全部数据行放在一起。第三次 `group_by` 的输入先列样式，再列数据组。它按键首次出现的次序返回结果，因此前面各项沿用样式顺序。若结果比样式多，第一项多出的键就是数据中首个没有样式的键，交给 `row_by_key` 报错。其余情况下，只有样式的项跳过，同时有样式和数据的项按这个次序解包。

单独测取组时，`rows.tsv` 的两列为 k、v。令 i 从 0 到 1023，k 为 K 后接 i 除以组数的余数，v 为 i。`styles.tsv` 只有 key 列，从最大编号倒排到 K0。入口用 `import("plot.hxs") as @plot;` 和 `count(@plot:data:split(@rows,@styles,"k"))`，两张表均用 `--data` 传入，读取 `--profile` 的 charged。

| 组数 | 2 | 32 | 128 | 256 | 512 | 1024 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `charged` | 36,801 | 41,251 | 52,235 | 67,067 | 95,411 | 151,631 |

这组入口不构造系列。分组后的行仍占内存，表中数值不能推算百万行的峰值内存。

[单文件发行检查](#内置标准库与单文件发行)用分组结果中的半径调用 `geom:dot`。站点和技能包另核对缺少样式键的诊断。

## 表格库验收

运行 `cargo test --locked --test table_library --test bars --test grouped_series`。
[`data:rows`](../../crates/helixlang-syntax/library/data/rows.hxs)用 `group_by` 检查列名是否为文本，按首次出现的次序取出各组，每组须能解构成 `[@unique_column]`。
重名时诊断指向这一处解构，给出组序号。列名通过检查后，`zip_strict` 将每行与表头配对。长行和短行的诊断都给出列数和本行项数，外层 `map` 给出从 1 开始的行号。

[字母频率](../charts/bar.md#保留最短的柱)从图稿和 `letters.tsv` 分别取得 26 行。两次编译的 SVG 均为 12,378 字节，逐字节相同。
[单点组](../INTEGRATIONS.md#单点组排在图例第一行)分别建立观测表和样式表。把观测行倒排后，A 组的散点按相反次序绘制，图例第一项仍为 B。

将以下代码保存为 `rows.hxs`，把 4096 依次换成 0、64、512 和 4096，运行 `target/release/hxs rows.hxs --profile`。
在 Linux x86_64、HelixLang 0.4.0 开发版和 HelixExpr 0.2.2 上，四次的 `charged` 分别为 13148、14684、25436 和 111452。
这些数包含构造输入数组和取行数的工作量。回归只检查结果和行数增加时的增长幅度。

```hxs
import("plot.hxs") as @plot;
count(@plot:data:rows(["i","v"],map(range(0,4096),i=>[@i,@i*2])))
```

每次调用只检查一次表头。N 行、C 列时，输入行数组和新记录数组在转换时同时存在，输出共 N×C 个键值对。
多组或多面板共用同一张表时，把 `rows` 的结果绑定在取组或逐面板绘制之前。内嵌数组和记录都占求值额度，大批数值散点沿用[数值表](large-data-graphics.md#四个散点系列共用图例)。

## 折线库验收

运行 `cargo test --locked --test lines_library --test lines`。函数签名和用法见[连续段与变宽折线](../INTEGRATIONS.md#连续段与变宽折线)。
[库测试](../../tests/lines_library.rs)把 `import("plot.hxs")` 与 `import("./lines.hxs")` 放在同一份图稿中。
前一份库从二进制程序取得，后一份只返回一个判定函数。把这个函数传给前一份库，得到两段观测，与直接给出的两段逐字节比较 SVG。

| 调用 | 核对方法 |
| --- | --- |
| `runs` | 在 100 行上用 `abs(@r)>49` 判定。`WorkProfile` 中 `abs` 所在位置执行 100 次。改为 `[1,2,"bad",4]` 时诊断保留第 3 行。首尾空值和连续空值都不产生空段 |
| `trail` | 从 (0,0) 到 (3,4) 的宽度由 2 变到 6，端点圆的半径分别为 1 和 3。交换端点和对应宽度后四个顶点的位置不变。长度不等时 `zip_strict` 拒绝输入。第二个宽度为负时指出 `std:geom/paths.hxs` 的 `nonnegative_width`、第 2 项和入口调用处 |
| `spread` | 四项高度都是 35，取间距 10 和范围 [0,40]，从上界推回得到 `[10,20,30,40]`。区间不足、间距非正或坐标非有限数时拒绝输入。交换顺序后检查输出仍与原记录配对 |

[画廊回归](../../tools/test_gallery.mjs)从集成说明取出同一份图稿，复核变宽线段的轮廓、排字结果和负宽度的调用位置。
另查折线插值时遇到重复横坐标的行号。真实输入、分组与组装的工作量见[折线图验收](data-graphics.md#折线图验收)。

## 面积库验收

运行 `cargo test --locked --test areas_library --test areas`。函数的输入与输出见[面积堆叠](../INTEGRATIONS.md#面积堆叠)。[库测试](../../tests/areas_library.rs)从项目的 `./areas.hxs` 读取两组数值，从 `plot.hxs` 取得内置函数，核对 SVG 和直接填写端点的版本一致。

- 三组共用横坐标 `[0,2,5]`。`position:stack_area` 求得的顶边是 `[10,4,3]`。第二组在位置 2 的读数为零，`position:normalize_area` 后它的两端都是 1/4。第一组在位置 5 的高度为零，第二组上沿在 2/3。
- 改动一组的中间位置，保持各列长度不变，库仍须报错。单独检查倒序、重复、缺项、负量、非有限数、累计溢出和总数为零。
- [画廊回归](../../tools/test_gallery.mjs)从集成说明读取同一份图稿，比较单文件与项目入口。把第二组第二项改为负值，诊断指向 `std:position/areas.hxs`，含 `map` 第 2 项、`scan` 第 2 项和入口第 4 行。
- 16 组各有 1,024 个位置，完整出图后逐项复算 16,384 个累计比例。分组数、长度和面板数的对照见[面积图验收](data-graphics.md#面积图验收)。

## 数据图规模回归

### 从各箱总量求均值和占比

数值表的[百万行分箱](large-data-graphics.md#按箱同时计数和求和)只把箱结果交给绘图库。增加原始行数时，统计工作量随所读列数和行数增加，库中的计算次数由箱数决定。增加面板时，输入列和箱界都相同的面板共用一次归箱，只有出现的组或所选行改变时才重算相应的组。

用下列短程序单独测量空格占多数时的开销。保存为 `weights.hxs`，用 `hxs weights.hxs --profile` 运行。把 `101` 依次改为边长加一，另将最后两行替换成 `first(first(@p:stat:bin_means(@b)))`。两种写法都返回 1。

```hxs
import("plot.hxs") as @p;
range(0,101) as @e;
bin_sums([0],@e,[0],@e,[1]) as @b;
@p:stat:bin_weights(@b) as @w;
last(last(@w:cumulative))
```

| 每轴箱数 | `bin_means` 总扣费 | `bin_weights` 总扣费 |
| ---: | ---: | ---: |
| 10 | 17,105 | 22,231 |
| 50 | 56,305 | 151,311 |
| 100 | 177,305 | 542,161 |
| 150 | 378,305 | 1,188,011 |
| 200 | 659,305 | 2,088,861 |

均值只返回一个矩阵，加权结果保留三份矩阵。二维累计量沿行和列各扫一次，不为每格重读左下方的矩形。上表只测计算和取出一个数。150 × 150 的加权计算已超过网页默认额度，尚未展开为图元。非零格更多时还要计入除法等求值，不能把这个边长用作固定上限。

### 分组、分箱和数值表

修改[数据图与库函数](../HXS-STYLE.md)时，在仓库根目录核对分组、数值表、库文件和[混合长表示例](../INTEGRATIONS.md#从一张混合长表绘制分组散点)。

```console
$ cargo test --locked --test grouped_series --test groups_library --test table_library --test columns --test bin_sums
$ python3 tools/test_grouped_grid.py
```

Python 测试构建当前仓库的 `hxs`，从 UTF-8 管道读取小样，比较分组图和显式系列的 PNG。另用超过百万行的输入检查首条超限记录的原表行号。拆表失败和编译失败都要清理临时表。

默认配置下跳过的 11 项规模测试可用发行构建一并运行。只复测一类图时，保留对应的 `--test` 参数。

```bash
cargo test --locked --release --test columns --test groups_library --test areas \
    --test bin_sums --test bubbles --test manhattan --test measured_panels \
    --test scatter_export --test terminal \
    -- --ignored --test-threads=1 --show-output
```

- `columns` 逐点核对单表网格和 PNG 尺寸，再查[四个关联系列](large-data-graphics.md#四个散点系列共用图例)的批量标记、图例样本和来源。`groups_library` 另查[三张表](large-data-graphics.md#三张数值表共用两种样式)的组间与组内次序，再增加一行检查累计上限。
- `bin_sums` 逐格对照原始行数和按四分之一为单位累加的权重。`measured_panels` 检查面板内外的各组共用一份数值行限额。
- `areas` 核对[百万行区间表](data-graphics.md#百万行区间表)的上下界和放大后的阶梯，`bubbles` 核对[各点的面积与颜色](large-data-graphics.md#逐点面积与颜色)，`manhattan` 核对[百万位点](large-data-graphics.md#百万位点)的位置和批次数。
- `scatter_export` 检查[散点层的混合导出](large-data-graphics.md#散点层的混合导出)。图元保留一百万个点的中心，SVG 只嵌入一张散点位图。
- [终端测试](../../tests/terminal.rs)的 `density_throughput` 分别打印 10 万点和 100 万点的用时，检查输出有 24 行且含实心色块。

[分组测试](../../tests/grouped_series.rs)提取 H01–H08 的全部程序和 H06 的输入，逐对比较返回值和 SVG。H08 另将轨迹按横坐标重排，检查比较能发现最后一段的方向变化。分组对照直接读取[逐条追加](large-data-graphics.md#分组系列试稿)和[一次组装](large-data-graphics.md#一次组装分组系列)的试稿，以及[按样式分组](../INTEGRATIONS.md#按样式分组)的示例。修改标题或移动代码块时同步检查测试的提取位置。

### 从试稿到公共库

先从两份真实图稿中找出相同的输入约定。用原来的局部函数作独立对照，换列名、样式和组数后，检查新函数是否仍依赖第一份图稿的常量。
[点标记](../INTEGRATIONS.md#点标记)只构造局部形状，[按样式分组](../INTEGRATIONS.md#按样式分组)只校验键和取组。折线怎样连接、是否画单点组的折线、哪个系列给图例，都由图稿选择。

| 所在位置 | 输入 | 结果 | 不应暗中改变的值 |
| --- | --- | --- | --- |
| 图稿入口 | TSV、宿主变量、面板位置 | 要展示的行、标题、面板矩形 | 原表的单位、列名、组的含义 |
| 应用里的转换函数 | 一行或一组业务记录 | 长表、派生列、明确的误差或箱界 | 其他面板的数据和样式 |
| `split` | 长表、有序样式表、组列名 | 有数据的组及其行 | 颜色、图例文字、外部表、系列绘制次序 |
| 系列组装 | 某组的行、选列和样式 | 按绘制次序排列的系列 | 之前构造的图表值、其他组的选项 |
| 图表编译 | 已求值的系列、轴选项、字体、绘图区 | 位置范围、刻度、图例与扁平图元 | 业务分类、统计口径 |
| 写出端 | 已定位的图元 | SVG、PDF、PNG 或终端表示 | 分组、数据位置和图例次序 |

增加[绘图函数](../DESIGN.md#绘图标准库的分工)时，先用独立调用和真实图稿核对参数、返回值、边界与错误位置。将函数加入相应源码，用 [`plot.hxs`](../../crates/helixlang-syntax/library/plot.hxs) 的末表达式选择公开的组和字段。
同步[函数表](../FUNCTIONS.md#绘图标准库)和[接口测试](../../tests/standard_library.rs)。在函数表的「结果」列链接对应用法，在「图例」列链接到有图的小节。
若另建文件，在[嵌入表](../../crates/helixlang-syntax/src/syntax/parse/imports.rs)的 `LIBRARIES` 中用 `bundled!` 登记一次路径。内置文件彼此使用[相对路径](../spec/programs.md#静态导入)，只从嵌入表读取。各平台共用这张表。
按[单文件发行检查](#内置标准库与单文件发行)重建源码包、桌面程序和 WASM。用同一份入口在不提供库文件的条件下核对[各宿主的结果和诊断](data-graphics.md#分层图的跨宿主与跨格式验收)。

若函数只处理行和样式，先在 HXS 里验证。通用表运算超限时，单独提取输入、期望值和扣费记录，再查 HelixExpr。
逐次追加图表值时，先查[系列组装](large-data-graphics.md#隔离追加分组与写出)。图例若依赖所有系列的画框和字宽，由[图表编译](data-graphics.md#布局和来源)统一定位。
另设一套 HXS 图层记录再解释，会重复已有的系列选项检查，错误也可能离开原来的调用位置。

### 修改绘图库时的验收方法

每轮只改变行数、组数、每个面板的系列数或面板数中的一项。固定轴范围、画幅、样式和行序。先只返回组数，再依次构造系列选项、组装图表和绘制，记录首次失败的步骤。若只在打开矢量文件时变慢，另测输出字节数和查看器内存。

小样逐字节比较 SVG。大样核对全部顶点或圆心、系列和图例次序以及错误来源。图像相同时用[工作量报告](#按源码位置核对扣费)检查重复计算。探索时遇到的超限位置可能随实现改变。只有明确规定的上限才要求越界时始终报错。

复测[独立进程基线](large-data-graphics.md#可重复的基线)时，记录提交、工具链、HelixExpr 版本、构建模式、输入生成命令、像素尺寸和输出字节数。同机重复运行，分别报告耗时和峰值常驻内存的中位数及运行次数。更新基线时列出原值、新值和原因，区分计量规则变化与图稿变化。

### 何时增加 Rust 批量操作

[单面板试稿](#单面板的系列选项)在附上数据前先完成样式，8192 行、32 组在两种覆盖次序下均能画完。[按样式分组](#分组库验收)用 HXS 按键合并样式与数据组。两项均保留 HXS 实现。

若两份真实长表在同一操作上耗尽额度，先比较一次组装、共享分组和预处理输入。评估新操作时须备齐以下证据。

- 有可重放的输入和目标规模，能排除其他阶段的开销。若在构造系列选项时失败，单独加速分组还不能解决该用例。
- 写清输入输出、排序稳定性、重复键、缺组、空组、错误来源和资源计量。检查返回的大数组是否又会完整计入求值。
- 与最佳 HXS 写法比较相同规模的工作量、峰值内存和输出。若已有数值表可以直接表达，先复用现有入口。
- 保留小样等价测试和大样规模测试。新增公开操作前决定它属于通用表达式、绘图宿主还是制表工具，并记录选择理由。

若 HXS 已满足目标，记录适用规模并结束该项。不得为通过测试提高默认额度、遗漏数据或改变覆盖次序。

### 分组与组装

在原生端用 `--work-limit 1000000` 复现网页额度下的失败位置。以下试验固定 HelixExpr 0.2.2。常规测试检查成功样本的结果，超限位置供定位开销。

| 输入和变化量 | 常规回归 | 探索结果 |
| --- | --- | --- |
| H01 每系列 8 点，单面板 | 一次组装 2、8、32、128、256 个系列，逐顶点检查。前四档与逐个追加的 SVG 相同 | 逐个追加 256 个系列在第 209 次进入 `line` 时超限 |
| 1024 行长表，每组两个系列 | 2、8、32、128 组，按组和按层分别核对顶点、标记和图例 | 原来的逐组筛选在 64 组时只返回组数也会超限，见[分组实验](large-data-graphics.md#隔离追加分组与写出) |
| 32 组，每组两个系列 | 1024、2048、4096 行，两种覆盖次序均完成 | 8192 行仍得到 32 组，构造系列选项时在第 23 组的 `with` 超限 |
| 1024 行、8 组，每面板 16 个系列 | 1、2、4 个面板，复用与重算的 SVG 相同，逐点检查面板偏移 | 两种写法均完成，扣费差见[位置统计](#按源码位置核对扣费) |
| 1024 行、32 组，单面板 | 31 个单点组和一个 993 行组，保留全部散点和 32 项图例，只有一条数据折线 | 单点组不补线 |

复核行数边界时，沿用[两种覆盖次序](large-data-graphics.md#两种覆盖次序)的文件。第 i 行从 0 开始，三列依次为 i、文本 K 后接 i 除以 32 的余数、i 除以 7 的余数。按 K0 至 K31 排列样式，依次使用 `accent`、`Circle` 和带编号的图例。依次截断图稿，返回 `count(@parts)`、`count(@sets)` 和组装后图表的 `count(@c:items)`。前三档分别得到 32、32、64。最后一档在绘制前就已失败。

### 两份图稿的复用范围

[分组统计](../topics/groups.md)把两列统计量整理成长表。折线和点共用同一组数据，两个面板各自选择纵坐标。试稿按组键稳定排序一次，切片后按样式表顺序取回各组。构造系列时仍会排序，返回的选项保留各组记录。复用分组没有消除这部分成本。

[共享范围](../charts/shared.md)的六行记录按 `panel` 分组。测试保留原图的范围、误差线和标注，只把两次筛选换成同一个 `split` 调用。样式键依次为 top、absent、bottom，中间的空组跳过，结果与原图逐字节相同。它检验了面板顺序和误差列的保留。只有两个组时，两次筛选已能完成任务，未据此修改原图。

共享范围表的两组各有三行。[碱基组成表](#单面板的系列选项)另有四组，列名和样式也不同。C 只有一次观测，改为先画所有折线时，折线按 T、A、G 绘制，散点和图例仍按 T、C、A、G 排列。
[同色路线](../INTEGRATIONS.md#两条同色路线与返回点)还要求保留返回的顶点。三种图稿都能共用 `split`。固定排序、线宽和单点策略的 `series_rows` 保留为[试稿](large-data-graphics.md#最后附上数据行)。

用[分组统计的长表](../topics/groups.md#长表与样式表)逐项检查复用范围。最后一项只筛选展开后的行，保留完整样式表。

| 改动 | 应跟着变化 | 应保持原样 |
| --- | --- | --- |
| 把圆的半径从 3 改为 6 | 两个面板的圆和图例中的圆，必要时图例画框 | 样本中心、折线顶点和刻度 |
| 调换原表的行序 | 读表时的行号 | 按横坐标和当前纵坐标排好后的图 |
| 调换样式表的两行 | 组的绘制先后和图例先后，重叠处可见的颜色 | 每个键对应的颜色、标记和标签 |
| 改一个窗口的条数，仍在给定范围内 | 下面板的一点及相邻线段 | 上面板、两面板的横轴和图例 |
| 只给折线加虚线 | 图中折线，以及采用复合图例时的线样 | 每个散点内部的短横线 |
| 在长表中只保留负组 | 两个面板只画负组，图例只剩一项 | 负组的含义、颜色和标记 |

### 数值散点与 PNG

[数值表测试](../../tests/columns.rs)固定两轴范围为 0 到 999，在 1000×1000 的绘图区逐点核对网格顺序和圆心，并将 1 倍 PNG 的宽高与整幅图外框向上取整后的尺寸比较。靠近边缘的标记可能扩大外框，固定绘图区不能保证文件像素尺寸相同。

独立进程的运行方法、耗时和峰值见[百万点 PNG](large-data-graphics.md#百万点-png-的测量)。

### 按源码位置核对扣费

[项目入口](../../crates/helixlang-syntax/src/syntax/parse/imports.rs)共享额度，[普通求值](../../crates/helixlang-syntax/src/syntax/parse/eval.rs)逐次汇总独立额度。核对开启和关闭报告时的图形、返回值和退出状态。初始化失败、跨文件调用和超限时都要保留首错和调用链，读取统计时不重复执行输入。

原生默认额度下的 [`--profile` 报告](../spec/output.md#求值工作量)可以比较图形相同的两种写法。将 [H01](../HXS-STYLE.md#h01-先构造系列再放入新图表) 的两段图稿分别保存为 `out/scale/append.hxs` 和 `out/scale/batch.hxs`。只替换第一行的系列数，每条折线仍有八个点。

```sh
cargo build --locked --bin hxs
for n in 32 128 256; do
    for mode in append batch; do
        stem="out/scale/$mode-$n"
        sed "1s/range(0,2)/range(0,$n)/" "out/scale/$mode.hxs" >"$stem.hxs"
        target/debug/hxs "$stem.hxs" --profile -o "$stem.svg"
    done
done
```

| 系列数 | 逐个追加的总扣费 | 其中 `line` 的自身扣费 | 一次组装的总扣费 |
| ---: | ---: | ---: | ---: |
| 32 | 27,739 | 24,880 | 5,463 |
| 128 | 387,307 | 376,000 | 21,687 |
| 256 | 1,511,851 | 1,489,280 | 43,319 |

逐个追加与一次组装的三对 SVG 分别相同。单独加 `--work-limit 1000000` 运行 `append-256.hxs`，第二行第 54 列的 `line` 在第 209 次调用时超限。
报告为 `budgets=2 charged=1006845`。第一行和第二行分别使用独立额度。总扣费含两次求值，可能超过单份额度。

[分组测试](../../tests/grouped_series.rs)核对一次组装时每系列平均扣费向上取整后不随系列数增加而上升，位置数不随循环次数增加。
按 `panels_reuse_the_same_series` 生成 1024 行、8 组、4 个面板，用 `--data` 传入两张表。
复用系列时扣费 273,920，重复分组和构造时为 658,667。两幅 SVG 相同。两种写法使用同一份库，各自从初始化到最后一幅图共用一份额度。

按[分组与组装](#分组与组装)生成 8192 行、32 组，求 `count(@sets)` 时加上 `--work-limit 1000000 --profile`。第 23 组在 `with(mark=...)` 超限。此前已扣 997,318，其中 130,151 未归入位置。`options`、设置标记的 `with` 和设置图例的 `with` 分别扣除 92,936、89,094 和 89,412。三项均取自身扣费。把显示图例时的两次 `with` 合成一次，超限推迟到第 29 组，仍未生成全部系列。

[命令行测试](../../tests/cli.rs)核对正常结果、循环、跨文件调用和初始化失败的输出。两次各生成 60 万个数的绘图参数在原生默认额度下都成功。指定 100 万单位时，独立额度下两次都成功，共享额度时第二次失败。开启统计不改变这个边界。[宿主测试](../../tests/expr_host/drawing.rs)另核对外部闭包与项目文件同名时的归属，以及复用报告时清除旧数据。

### 单面板的系列选项

按[行数边界实验](#分组与组装)生成 32 组，图例为 Item0 至 Item31。保存[单面板图稿和依赖](large-data-graphics.md#单面板的记录数组)，在文件所在目录执行以下命令。按层绘制时把 `by_group` 换成 `by_layer`。峰值内存取不带报告的三个独立 release 进程的中位数。

```console
$ hxs single.hxs --data rows.tsv --data styles.tsv --work-limit 1000000 -o single.svg --profile
$ /usr/bin/time -f %M hxs single.hxs --data rows.tsv --data styles.tsv --work-limit 1000000 -o single.svg
```

从[一次组装的入口](large-data-graphics.md#两种覆盖次序)逐步改写。先导入 `series_rows` 替换 `@batch:series`，保留两个绑定。再将构造 `@sets` 的表达式直接传给绘图函数。最后将 `@batch:split` 的结果直接传给 `@series_rows`。

| 写法 | 4096 行按组扣费 | 8192 行按组扣费 | 8192 行按层扣费 | 8192 行峰值 KiB（按组 / 按层） |
| --- | ---: | ---: | ---: | ---: |
| 先放记录，再设样式 | 734,887 | 第 23 组超限 | 第 23 组超限 | 未测 |
| 最后附上记录 | 542,137 | 装入系列时超限 | 装入系列时超限 | 未测 |
| 只绑定分组 | 474,606 | 922,862 | 922,809 | 26,624 / 26,976 |
| 单面板一次求值 | 408,248 | 792,248 | 792,195 | 26,620 / 26,764 |

固定覆盖次序，4096 行的四份 SVG 逐字节相同。8192 行的两份成功输出也逐字节相同，各有 8314 个图元、1,707,567 字节。
装入系列失败前已扣 791,422，未包含被拒绝的请求。去掉 `--work-limit` 后，按组绘制 8192 行时前两种写法分别扣 1,440,167 和 1,054,649，均能完成。

[分组测试](../../tests/grouped_series.rs)还单独检查轨迹保序和错误列名。常规回归检查新写法在指定规模完成、较小样本的输出等价和扣费下降，不固定扣费绝对值。该结果限于上述记录结构和图稿。

## 静态检查的离线核对

只查循环体里的函数名，会漏掉跨文件调用中的追加和整表筛选，也会把按组排序当成重复排序。
先用 `--profile` 定位重复调用，再核对每次的输入、形参绑定和覆盖次序。空面板还要检查提前求值会不会引入原来不触发的错误。
[H01、H02、H05](../HXS-STYLE.md)分别对照追加、取组和循环内的计算。
运行 `cargo test --locked --test grouped_series` 验证以下三段的返回值和排序开销。

### 重复排序

两个面板使用相同的数据和排序键。把数组绑定与排序写在同一份图稿里，分别运行下面两段程序。

```hxs
[3,1,2] as @rows;
map([1,2],panel => sort_by(@rows,v => @v))
```

### 共用排序结果

两个面板均得到 1、2、3。这里面板一定存在，提前排序不会改变空输入时的报错行为。

```hxs
[3,1,2] as @rows;
sort_by(@rows,v => @v) as @ordered;
map([1,2],panel => @ordered)
```

### 不能直接移出的计算

```hxs
[3,1,2] as @rows;
2 as @n;
[
    reduce(@rows,0,(a,v) => @a+@v),
    map([[1,2],[3]],part => filter(@part,v => @v>1)),
    map([1,-1],direction => sort_by(@rows,v => @direction*@v)),
    map([1,3],n => range(0,@n))
]
```

第一项只累加标量，结果为 6。第二项分别在两个分片中筛出 2 和 3。第三项按升序、降序各排一次。第四项的形参 `n` 遮蔽外层的 2，生成的数组长度分别为 1 和 3。若把 `range(0,@n)` 移到回调外，两组长度都会变成 2。

HelixExpr 0.2.2 下，前两段的排序调用从两次减为一次，总扣费从 45 降至 33。第三段的排序也执行两次，但第二次必须保留。仅凭调用次数或输入变量名无法判断是否能共用结果。

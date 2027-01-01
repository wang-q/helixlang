# 大规模数据绘图实测

大表先区分[记录数组和数值表](#可重复的基线)。系列多时，再分别检查[管道深度](#只改变系列数)、[逐条追加](#分组系列试稿)和[一次组装](#一次组装分组系列)。
百万点要分开量[批量标记](#批量标记)、[文件写出和打开](#百万点写出与查看)和[局部放大](#百万行局部放大)。日常复测见[数据图规模回归](hxs-libraries.md#数据图规模回归)。

| 输入与目标 | 已验证的写法 | 核对范围 |
| --- | --- | --- |
| 记录数组，按文本键取组 | [`data:split`](../INTEGRATIONS.md#按样式分组)按样式顺序返回各组原始行 | [1024 行、1024 组](hxs-libraries.md#分组库验收)只核对取组。8192 行、32 组另核对完整图稿 |
| 数值表，绘制内置散点 | [按表名分组](../INTEGRATIONS.md#分组绘制数值表)，坐标通过 `--columns` 传入 | [三张表共百万行](#三张数值表共用两种样式)，按系列次序逐点核对中心 |
| 保留轴与文字的矢量轮廓，压缩密集散点 | [混合导出](../INTEGRATIONS.md#散点图的混合导出)，图稿或命令行指定倍率 | [两组百万点](#散点层的混合导出)，比较文件、内存、预览、页面和文字 |
| 数值表，统计频数 | [直接按列分箱](#从数值列直接分箱)，矩阵供 `tile` 使用 | 一百万行，核对 100 格、总数与 SVG |
| 数值表，同时取频数和总量 | [按箱求和](#按箱同时计数和求和)，再[按箱换算](hxs-libraries.md#从各箱总量求均值和占比) | 一万至一百万行，按整数格号和四倍权重逐格复算 |
| 混合长表，绘制同一幅散点图 | [制表示例](../INTEGRATIONS.md#从一张混合长表绘制分组散点)按三个指定名称拆表 | 百万行 PNG 与预拆表输出逐字节相同。HXS 只处理表名与样式 |

## 先界定百万点

固定工具链、字体与绘图区。先用 1 万行对照 SVG、绑定结果与诊断，再用 10 万行分段量读表、求值、几何和写出的耗时、峰值内存与图元数。
100 万行时逐点核对位置，先写固定尺寸 PNG，再测 SVG、PDF 和终端。单幅图的数值表系列累计上限为 100 万行。
比较分组方式时固定总行数，只改变组数，分别用预拆表、图内分组和已排序长表。

一百万行、每行两个 `f64` 的裸数值载荷为 16,000,000 字节，约 15.26 MiB。若同时保留变换后的两列 `f32`，还要约 7.63 MiB。这两个数不含表头、输入文本、解析索引、画框、文字、图像缓冲、路径和输出字符串。不能据此承诺整个进程只占 23 MiB。

把一百万个点投到一千乘一千的绘图区，半径为 4 的标记会大量重叠。核对散点时保留所有观测，包括重合的点。密度图统计每格的个数，抽样改变观测集合，两者都要由图稿明确选择。

## 可重复的基线

以下基线在 Linux x86_64、Rust 1.100.1、HelixExpr 0.2.2 上测量。使用仓库根目录的发行构建和 GNU time。
原生默认额度为 1000 万单位，WASM 默认为 100 万。用 `--work-limit 1000000` 在同一台机器上只改变额度，输入仍由 CLI 读取。

先创建 `out/scale/`，保存下面的 `single.hxs`。另将 `count(@samples)` 保存为 `count.hxs`，将 `draw circle([0,0],1);` 保存为 `unused.hxs`。

```hxs
draw chart([0,0],[1000,1000]) | scatter(data=@samples,x="x",y="y");
```

```sh
cargo build --locked --release --bin hxs
mkdir -p out/scale
for n in 10000 100000 1000000; do
    awk -v n="$n" 'BEGIN {
        print "x\ty"
        for (i=0;i<n;i++) print i%1000 "\t" int(i/1000)
    }' >out/scale/samples.tsv
    for src in unused count single; do
        /usr/bin/time -f '%e s %M KiB' target/release/hxs "out/scale/$src.hxs" \
            --data out/scale/samples.tsv --profile
    done
    target/release/hxs out/scale/single.hxs --columns out/scale/samples.tsv \
        --profile -o "out/scale/columns-$n.svg"
done
```

网格先沿横坐标递增，再换行。首点是 (0,0)，百万点末点是 (999,999)。轴按数据自动取值。
表中记录 `--profile` 的 `charged`。复测 100 万单位时，在上面的 `--data` 命令里增加 `--work-limit 1000000`。
循环中有预期的失败。若终端设置为出错即退出，需分开运行各条命令。

| 行数 | `--data` 求行数 | `--data` 画散点 | 两项在 100 万单位下的结果 | `--columns` 画散点 |
| ---: | ---: | ---: | --- | ---: |
| 10,000 | 90,003 | 180,131 | 都成功 | 145 |
| 100,000 | 900,003 | 1,800,131 | 求行数成功，画散点超限 | 145 |
| 1,000,000 | 9,000,003 | 超限，已扣 9,000,057 | 两项都在装入输入时超限 | 145 |

`unused.hxs` 也读表，表达式没有引用表，三档都扣 32。`--columns` 用表名参加求值，另按[每幅图的累计行数](../HELIXLANG.md#294-从-tsv-读表)检查输入。
一万和十万行的两种输入生成的 SVG 分别逐字节相同。失败时用退出状态判断，原有输出可能仍在。

### 记录数组的开销

CLI 的 `--data` 和 WASM 的 `tables` 使用 `table::read_value`，按列判型后生成表达式值。
Rust 调用方若要取得映射表，用 `table::read`。字段顺序、字段类型和诊断见[输入测试](../../tests/expression_values/table_values.rs)。

上表每个数占 1 个单位，单字节列名占 2，每个数组自身占 1。每对字段占 1 + 2 + 1 = 4，每行占 1 + 4 + 4 = 9。N 行共 9N+1，求行数再扣 2。
列数、列名长度和字段类型变化时要重算。`scatter` 还要把记录带入返回的图表值。百万行时，原生默认额度够装入输入，在构造系列时耗尽。
指定 100 万单位时，装入输入的第一笔扣费已超过上限。两次诊断都指向 `scatter`，后一次报告 `charged=0`。

用原生默认额度将三份 `--data` 图稿各运行三次。百万行时，`unused.hxs`、`count.hxs` 和 `single.hxs` 的峰值常驻内存中位数分别为 435,064、434,968 和 435,468 KiB。最后一项只量到求值失败。
用 `--columns` 成功写出百万点 SVG 的峰值中位数为 276,784 KiB，包含整个输出字符串。

### 只改变系列数

把 1024 行预先拆成 G 张两列表。第 i 行的横坐标为 i，纵坐标为 i 除以 7 的余数，放入编号为 i 除以 G 的余数的表。每张表先画散点，第二种写法再画折线。使用普通系列调用，去掉 `filter`、`sort_by`、闭包、图例及库初始化。

```python
from pathlib import Path
import subprocess

root = Path("out/scale")
root.mkdir(parents=True, exist_ok=True)
for groups in (1, 8, 16, 32, 64, 128):
    args = []
    for i in range(groups):
        path = root / f"s{i}.tsv"
        rows = "".join(f"{j}\t{j % 7}\n" for j in range(i, 1024, groups))
        path.write_text("x\ty\n" + rows, newline="\n")
        args.extend(["--data", str(path)])
    for ops in [("scatter",), ("scatter", "line")]:
        calls = [f'| {op}(data=@s{i},x="x",y="y")'
                 for i in range(groups) for op in ops]
        src = root / "many.hxs"
        src.write_text("draw chart([0,0],[200,120])\n" + "\n".join(calls) + ";")
        run = subprocess.run(["target/release/hxs", src, "--profile", *args],
                             text=True, capture_output=True)
        print(groups, ops, run.returncode, run.stdout, run.stderr.splitlines()[0], run.stderr.splitlines()[-1])
```

| 组数 | 一组一系列 | 一组两系列 |
| ---: | --- | --- |
| 1、8、16、32 | 成功 | 成功 |
| 64 | 成功 | 第 96 行 `scatter` 失败 |
| 128 | 第 96 行 `scatter` 失败 | 第 96 行 `scatter` 失败 |

第一行是 `chart`，第 96 行是第 95 次追加。HelixExpr 0.2.2 在解析这条管道时触及深度上限。
失败的三种组合都报告 `budgets=0 charged=0`。把额度从 100 万改为 1000 万，报错位置不变。
将系列改成数组[一次组装](#隔离追加分组与写出)后可完成全部组合。另用[三列长表](#实测的规模边界)核对在循环中反复返回图表值的开销。

## 从文件到输出逐段检查

| 阶段 | 代码入口 | 数据形态与寿命 | 首先检查的量 |
| --- | --- | --- | --- |
| 文件输入 | [CLI](../../src/bin/hxs.rs) 的 `tables` 和 [TSV 读取](../../crates/helixlang-syntax/src/table.rs) | UTF-8 文本，分行分列，整列判型 | 同时存活的文本、切片和字段对象 |
| 输入绑定 | [变量转换](../../crates/helixlang-syntax/src/syntax/vars/value.rs) 与 [Drawing::new](../../crates/helixlang-syntax/src/syntax/parse/drawing.rs) | CLI 的 `--data` 直接生成表达式数组，`--columns` 登记数值表并绑定表名 | 表数据与表达式值各自占用的空间 |
| 表达式 | [宿主调用](../../crates/helixlang-syntax/src/syntax/parse/eval.rs) 和 [图形构造](../../crates/helixlang-syntax/src/syntax/parse/graphic/mod.rs) | 每次添加系列返回含旧系列的新图表值 | 工作额度与内存复制分别计量 |
| 图表编译 | [chart.rs](../../crates/helixlang-engine/src/compile/emit/chart.rs) 的 `column`、`samples`、`chart` | 按字段读各列，生成样本，求范围与轴位置 | 同时保留几列，在哪一处求误差端点 |
| 几何 | `Plot::draw`、`Plot::marker`、`Plot::symbol_marker` | 符合批量条件的系列保存中心和共用轮廓，图例另行放置 | 标记数、子图元数、来源项数 |
| 写出 | [各输出端](https://github.com/wang-q/helixdraw/tree/v0.1.0/crates/helixdraw-render/src) | SVG 文本、PDF 绘图操作、像素缓冲或字符格 | 输出字节数、写出缓冲和实际绘制次数 |

### 工作单位、引用共享和内存

宿主函数的返回值按完整结构计量。工作单位用来限制表达式计算，不能换算为行数或字节数。

设第 i 个系列使图表增加 Uᵢ 个单位，图表初值占 B 个单位。连续追加 K 次，仅返回结果的扣费合计为

```text
K × B + K × U₁ + (K − 1) × U₂ + … + Uₖ
```

每个系列等大时，新增结构这一项为 U × K × (K + 1) / 2。固定总行数且均分到各组时，每组的数据量随组数减少，旧系列的固定描述项仍会反复计入。共享数组可以让克隆便宜，但不改变按完整结构计量的规则。不能从这个公式推断分配器复制了同样多的字节。

把整个表直接作为宿主返回值的一个字段时，单次返回也可能超过总额度。调用点在 `scatter` 不说明耗时最多的代码就在 `scatter`。应从详细诊断读取 `LimitReason`，区分工作量、嵌套深度与其他限制。不要把 `each` 的循环数量限制当作散点行数限制。

### 终端已有的对照

[十万与百万个点](hosts.md#十万与百万个点)使用 Rust 迭代器直接生成终端字符。百万点的 `scatter_chart` 峰值为 3548 KiB，先建百万个圆再走 `render` 为 948520 KiB。前者没有经过 TSV、表达式图表值和逐点 IR，后者预先持有圆。该数据说明按所需输出组织计算有用，不能当作普通 HXS 的吞吐承诺。

## 数值表与批量图元

有逐行筛选、排序或其他表达式计算时用 `--data`。按列取数画散点、画面积或[分箱](#从数值列直接分箱)时，可用[数值表](../HELIXLANG.md#294-从-tsv-读表)。
下面的命令沿用基线最后一轮的百万行 `samples.tsv`。

```console
$ /usr/bin/time -f '%e s %M KiB' target/release/hxs out/scale/single.hxs --columns out/scale/samples.tsv -o out/scale/points-2x.png
out/scale/points-2x.png  1030×1026  23 items
```

### 表名怎样经过库函数

Rust 调用方把 `table::read_columns(text)` 的结果放进 `Var::Columns("samples".into(), columns)`，以 `samples` 为键放进顶层 `Vars`。CLI 按文件主名完成这两步。WASM 现有读表入口仍传入记录数组。

表达式看到的值是文本。定义 `t => chart([0,0],[240,120]) | scatter(data=@t,x="x",y="y")` 的库只把实参放进返回值。主图绘制这个值时，编译器在本次输入里查找同名数值表。传入记录数组时仍逐行读取字段。形参和外部输入同名时，按形参取值。

这里的名称公开给整幅图及其库。库可以写出已知表名，即使调用方没有把该表名作为实参传入。宿主应当只登记允许整幅图使用的表。文本没有打开文件的权限，查找范围也不包括以 `--data` 读入的记录。普通表达式和导入图的求值额度保持原值。

### 三张数值表共用两种样式

按[分组散点配方](../INTEGRATIONS.md#分组绘制数值表)准备 `main.hxs`，再用[混合长表的制表命令](../INTEGRATIONS.md#从一张混合长表绘制分组散点)生成 `long.tsv`。
从零开始编号，横坐标取行号除以 1000 的余数，纵坐标取整数商。按行号除以 3 的余数依次分给 left、middle 和 right。
三张表分别有 333,334、333,333、333,333 行，合计 7,780,012 字节，含三行表头。

在仓库根目录用[基线](#可重复的基线)的发行构建运行。第一条计时命令直接读取三张表，第二条从读取长表开始，包含校验和临时拆表。

```sh
export PATH="$PWD/target/release:$PATH"
mkdir -p out/scale
awk -F '\t' 'BEGIN {
    split("left middle right", names, " ")
    for (i=1;i<=3;i++) print "x\ty" > ("out/scale/" names[i] ".tsv")
}
NR>1 { print $2 "\t" $3 > ("out/scale/" names[(NR-2)%3+1] ".tsv") }' long.tsv
/usr/bin/time -f '%e s %M KiB' hxs main.hxs --columns out/scale/left.tsv \
    --columns out/scale/middle.tsv --columns out/scale/right.tsv --profile -o out/scale/grid.png
/usr/bin/time -f '%e s %M KiB' python3 examples/grouped_grid.py main.hxs out/scale/long.png < long.tsv
cmp out/scale/grid.png out/scale/long.png
```

HelixLang 0.4.0 开发版、HelixExpr 0.2.2 和 Python 3.11.11 下，各运行三次，时间和峰值常驻内存分别取中位数。
临时拆表的内存读数取脚本和子进程各自峰值中的较大值。

| 输入 | 用时（秒） | 峰值常驻内存（KiB） |
| --- | ---: | ---: |
| 三张数值表 | 3.64 | 87,912 |
| 混合长表 | 4.87 | 87,344 |

两份 PNG 均为 1030 × 1026，逐字节相同。直接读三张表时，三次报告均为 `budgets=1 charged=14186 unattributed=2234`。
其中包含[标准库初始化](hxs-libraries.md#嵌入与初始化次数)。`data:split` 只处理三条带表名的记录，绘制次序是 middle、left、right。
用 `cargo test --locked --release --test groups_library grouped_grid -- --ignored` 逐点核对中心，并检查总行数增加到 1,000,001 时的报错。

### 尚未消除的开销

读表时校验全部字段，每列保存一份连续的双精度数组。两列百万行的数值占 16,000,000 字节。系列借用各列，按行生成横坐标、纵坐标、误差三个数，百万行另占 24,000,000 字节。重复引用会重新构造系列。各系列累计行数在分配系列前检查，误差线和坐标轴仍会增加最终图元数。行数限制无法限制输入文件大小、列数或输出字节数。

[对照测试](../../tests/columns.rs)逐字节比较两种输入的 SVG，覆盖重复点、误差线、显式范围和对数轴，也检查库返回图表、同名形参、筛选后的记录和重复系列超限。另用前四行数据把横轴上限设为 1，超出范围的点触发原有轴范围诊断。

### 批量标记

若只在 PNG 写出时识别相邻标记，编译图稿和记录来源时仍会保留百万份路径。采用[公共批量图元](../INTEGRATIONS.md#数值散点的图元)后，编译器在数值表系列中保存一份局部轮廓、样式和变换方向。百万个中心各占两个 `f32`，合计 8,000,000 字节。指定误差列的系列和图例仍按原方式放置。数组和记录散点指定导出倍率时也按批次保存。

轴在双精度下定范围。每个中心映射到图面后只做一次外层变换。展开路径时沿用原先的浮点加法次序，避免旋转后控制点的末位变化。固定轮廓的每个控制点随中心平移，横纵坐标分别单调变化。因此先扫描中心的横纵坐标极值，再在包围框的两个对角放置标记，沿用原路径的曲线取样和描边量法。两个角只参与测量。

逐点检查百万个中心。第 i 项从零计，横坐标为 i 除以 1000 的余数乘 1000/999，纵坐标为整数商乘 1000/999。两者允许的绝对误差均为 0.001 个逻辑像素。
[数值表测试](../../tests/columns.rs)还用普通记录核对重复点、透明度、图例、来源、旋转、负缩放和系列次序。

### 百万点 PNG 的测量

按[基线](#可重复的基线)生成三档表格，每档运行三次上面的 PNG 命令，分别取耗时和峰值常驻内存的中位数。
计时包含读表、求值、自动定轴、放置标记、编码和写盘。三档都是 23 个图元。每档的三份 PNG 分别逐字节相同。

| 行数 | 耗时（秒） | 峰值（KiB） | 像素尺寸 | PNG 字节数 |
| ---: | ---: | ---: | --- | ---: |
| 10,000 | 0.08 | 34,208 | 2038×2053 | 32,041 |
| 100,000 | 0.40 | 43,908 | 2049×2053 | 77,407 |
| 1,000,000 | 3.60 | 64,220 | 2061×2053 | 31,053 |

CLI 显示取整后的逻辑尺寸，PNG 默认按两倍写出。百万点铺满绘图区，重复颜色多，压缩后的文件比十万点更小。检查是否漏点要数批内的中心。

同一网格在逐点构造路径的实现（`58aacdc`）中有 1,000,022 个图元，三次运行的峰值中位数为 1,360,628 KiB。
改为共享轮廓时曾在同一进程内分段测量，数据如下。每段开始前向 Linux 的 `/proc/self/clear_refs` 写入 5，结束时读取 `/proc/self/status` 的 `VmHWM`。峰值包括仍保留的输入和图元，不能相加。

| 步骤 | 耗时，毫秒 | 峰值，KiB |
| --- | ---: | ---: |
| 读入文件并调用 `table::read_columns` | 133.1 | 59,208 |
| `compile_with` | 36.9 | 54,188 |
| `png::to_png(&fig, 2)`，含编码，不含写盘 | 3,471.9 | 64,700 |

### 从 TSV 到百万点 PNG 的独立对照

[原生示例](../../examples/scatter_tsv.rs)用 `table::read_points` 校验整张表，只把两个选定数值列存成有序的双精度点对。调用方按已知范围 0 至 999 映射到 1000 × 1000 的绘图区，四边各留 4 个单位。沿用[批量散点图层](../INTEGRATIONS.md#组合数据图层)逐点画半径 4、透明度参数 0.08 的圆，保留重复点。示例不绘制轴和图例。

先按[基线命令](#可重复的基线)生成百万行的 `out/scale/samples.tsv`。只需生成表格时可单独运行其中的 awk 命令，令 `n=1000000`。

```console
$ cargo build --locked --release --example scatter_tsv
$ /usr/bin/time -f '%e s %M KiB' target/release/examples/scatter_tsv
1000000 points, 86932 PNG bytes
```

三次独立运行的中位耗时为 2.28 秒，峰值中位数 58,396 KiB。输出 `out/scale/points.png` 为 1008 × 1008。
这个示例直接绘制点列，图表另有自动定轴和文字。比较[密集图层](rendering.md#密集数据图层)时还要核对点位、半径、透明度和计时范围。

### 四个散点系列共用图例

[图例回归](../../tests/columns.rs)的 `linked_numeric_grid_keeps_the_batches_and_traces_each_sample` 核对四份批量标记、样本和标签的来源。
用一张 250000 行的数值表复核放置开销。两列 `x`、`y` 按行号 `i` 从 0 起取 `i % 500`、`floor(i/500)`。在 500 × 500 绘图区把同一张表交给四个 `scatter`，共一百万个点。四个系列都写 `legend_key=["g","A"]`，只在最后一个写 `legend="A"`。用 release 版和 `--columns batch.tsv --terminal --cols 90 --rows 28`，按 `/usr/bin/time -f %M` 各跑三次。未关联的对照同时省去标签。

| 实现 | 未关联峰值内存中位数（KiB） | 同格峰值内存中位数（KiB） |
| --- | ---: | ---: |
| 引入关联前 | 38164 | 不支持 |
| 保留四份样本数组到绘制结束 | 43904 | 43768 |
| 每画完一个系列就释放其样本数组 | 38020 | 37748 |

每个系列绘制后释放数组，两种写法的峰值中位数都约为 37 MiB。三次测量不足以判断关联本身对这几百 KiB 差异的影响。数值表仍受一幅图累计一百万行的限制。图例用一个普通标记表示一批散点，不会逐点展开整批。自定义标记仍需逐个放置，不能把这里的内存读数用于自定义组。

## 百万点写出与查看

### 原生写出

同一份 `single.hxs` 分别读入百万行网格的前 1 万、10 万和全部数据。每个规模重新自动定轴，纵坐标的最大值依次是 9、99 和 999。点间距离和标签宽度随之改变。表中每格依次写文件字节数、进程耗时（秒）和峰值常驻内存（KiB）。各运行一次，另见 [PNG 的三次测量](#百万点-png-的测量)。

| 格式 | 1 万行 | 10 万行 | 100 万行 |
| --- | ---: | ---: | ---: |
| SVG | 2,312,582 / 0.04 / 11,372 | 23,588,986 / 0.38 / 39,680 | 236,074,976 / 3.00 / 277,452 |
| HTML | 2,312,810 / 0.03 / 10,844 | 23,589,214 / 0.29 / 39,156 | 236,075,204 / 3.01 / 277,392 |
| PDF | 2,669,628 / 0.01 / 15,196 | 27,418,375 / 0.12 / 69,552 | 274,016,600 / 1.24 / 586,904 |
| PNG | 32,041 / 0.11 / 34,316 | 77,407 / 0.40 / 44,560 | 31,053 / 3.56 / 65,296 |
| TXT | 12,236 / 0.02 / 9,624 | 23,598 / 0.13 / 12,908 | 23,702 / 1.33 / 60,232 |

先按[基线](#可重复的基线)准备文件和发行构建。从仓库根目录运行下列命令。HTML 标题包含输入路径，换目录时这部分字节数会变化。

```bash
mkdir -p out/scale/d
cd out/scale/d
for n in 10000 100000 1000000; do
    mkdir -p "$n"
    head -n "$((n+1))" ../samples.tsv > "$n/samples.tsv"
    for ext in svg html pdf png txt; do
        args=()
        if [ "$ext" = txt ]; then args=(--cols 160 --rows 60); fi
        /usr/bin/time -f '%e s %M KiB' ../../../target/release/hxs ../single.hxs \
            "${args[@]}" --columns "$n/samples.tsv" -o "$n/p.$ext"
        wc -c "$n/p.$ext"
    done
done
```

- 三份 SVG 分别有一万、十万和一百万条圆形标记路径。HTML 在 SVG 字符串开头插入页头，两种格式的峰值均包含整份输出。
- PDF 的页面内容流分别占 2,664,689、27,413,435、274,011,657 字节。百万点文件其余 4,943 字节包含字体、页面字典和交叉引用等。页面为 486.705 × 484.819 pt。当前编码先完成内容流，再将它复制到文件缓冲，两个缓冲会同时存在。若引入 Form XObject，需要核对每点变换、透明度状态与页面尺寸。此次保留原绘图操作。
- PNG 按顺序把路径画进同一像素缓冲。百万点铺满绘图区，重复颜色多，压缩后比十万点更小。
- TXT 沿用普通图稿的栅格预览。它保留标记的面积和叠画次序，直接按中心点亮字符格会改变结果。十万点图在默认网格报告第 12 项标签碰撞。统一改用 160 列、60 行后三档都成功。这里没有调用密度统计。

### 散点层的混合导出

先用[两组散点](../INTEGRATIONS.md#散点图的混合导出)核对图层次序与倍率，按[测试范围](README.md#测试范围)运行散点写出测试。
[导出测试](../../tests/scatter_export.rs)比较同一幅图指定 `raster` 前后的画框、PNG 和终端字符，三者应分别相同。
另查面板平移后位图的位置、视窗边缘只露出一角的标记和多个系列累计超限时的诊断。
[命令行测试](../../tests/cli.rs)还把无散点和有散点的图稿放在同一批输入中。指定 `--raster-scatter 2` 后，
前一份报错，后一份仍写出含图像的 SVG。单独检查倍率非法或像素超限时，原有目标文件应保持不变。

估算[位图画布](../DESIGN.md#png-与混合输出)的内存时，按像素宽 × 像素高 × 4 字节计算。
若一个系列用满[整图的像素额度](../spec/output.md#散点层的导出倍率)，仅 RGBA 缓冲区就占 256 MiB。
输入列、标记中心、编码和输出缓冲区另计。多个系列的像素数合计受限，画布逐批分配。

沿用[基线](#可重复的基线)的 `single.hxs`、百万行网格和发行构建。
网格的标记互相覆盖，颜色高度重复。另测一张有半透明点、直线和文字的图，
把下面的程序保存为 `out/scale/cloud.hxs`。

```hxs
draw rect([-55,-40],[830,520],fill="bg",stroke="none");
draw chart([0,0],[800,450],x_axis=options(min=0,max=10000),y_axis=options(min=0,max=10000))
    | scatter(data=@samples,x="x",y="y",r=0.8,stroke="none",fill=alpha("#236cb0",0.12))
    | line(x=[0,10000],y=[2500,7500],stroke="#e06331",width=2);
draw text([400,490],"One million samples",anchor="center");
```

从仓库根目录执行。两份表均命名为 `samples.tsv`，分别放在不同目录。
每次独立启动进程，计入读表、求值、排版、绘制与文件写出。表中每格依次为字节数、秒和峰值常驻内存（KiB）。

```bash
mkdir -p out/scale/cloud
python3 - <<'PY' > out/scale/cloud/samples.tsv
from random import Random
r = Random(37)
print('x\ty')
for i in range(1_000_000):
    x = r.randrange(10000)
    print(x, x//2+r.randrange(5000), sep='\t')
PY
for name in single cloud; do
    dir=out/scale/$name
    mkdir -p "$dir"
    data=out/scale/samples.tsv
    if [ "$name" = cloud ]; then data="$dir/samples.tsv"; fi
    for mode in vector 2 3; do
        if [ "$name" = cloud ] && [ "$mode" = 3 ]; then continue; fi
        args=()
        if [ "$mode" != vector ]; then args=(--raster-scatter "$mode"); fi
        for ext in svg pdf; do
            file="$dir/$mode.$ext"
            /usr/bin/time -f '%e s %M KiB' target/release/hxs "out/scale/$name.hxs" \
                --columns "$data" "${args[@]}" --profile -o "$file"
            wc -c "$file"
        done
        pdfinfo "$dir/$mode.pdf" | grep 'Page size'
        pdfimages -list "$dir/$mode.pdf"
        pdftotext -layout "$dir/$mode.pdf" "$dir/$mode.txt"
        cmp "$dir/vector.txt" "$dir/$mode.txt"
    done
done
```

| 输入 | 采样 | SVG | PDF | 位图宽 × 高 |
| --- | --- | ---: | ---: | ---: |
| 网格 | 矢量 | 236,075,312 / 3.12 / 277,124 | 274,016,600 / 1.27 / 586,192 | 无 |
| 网格 | 2 倍 | 31,656 / 3.65 / 63,476 | 104,471 / 3.59 / 64,944 | 2018 × 2018 |
| 网格 | 3 倍 | 75,283 / 4.87 / 103,628 | 216,587 / 4.88 / 104,564 | 3026 × 3026 |
| 半透明散点 | 矢量 | 59,370,058 / 0.75 / 101,524 | 270,852,667 / 1.28 / 581,468 | 无 |
| 半透明散点 | 2 倍 | 2,499,460 / 2.10 / 62,336 | 1,952,676 / 1.93 / 62,600 | 1606 × 905 |

每个组合测一次。网格每次扣费 145，半透明散点每次 846。半透明散点的 PDF 约为原来的 1/139，
写出多用 0.65 秒。每个点仍须绘制。文件大小取决于采样面积、透明度、颜色变化和压缩效果。
同样是两倍采样，网格的压缩比不适合估计其他数据的文件大小。

网格各版的 PDF 页面均为 486.705 × 484.819 pt，半透明散点均为 418.11 × 264.567 pt。
同一图稿提取的文字逐字节相同。混合 PDF 各有一张 RGB 图像和一张同尺寸灰度软蒙版。
混合 SVG 各有一个 `image`，分别剩 12 和 15 条 `path`，在半透明点上方能看见橙色直线。
小图另查[浏览器像素](helixexpr.md#浏览器内存)，核对四角的方向、半透明点的叠画次序和组透明度。
运行 `cargo test --locked --release --test scatter_export -- --ignored`，核对百万个中心仍在图元里，文件中没有逐点矢量副本。

用 `pdftoppm -scale-to 1040 -singlefile -png` 预览网格，矢量和两倍版分别用 4.22 秒和 0.11 秒。
半透明散点按 900 像素长边预览，分别用 3.32 秒和 0.11 秒。两倍版的 SVG 在 Firefox 中、
HTML 在 Edge 中各约一秒可截图。放大时点的轮廓和重叠区颜色受采样影响，轴与参考线仍可按新尺寸重新绘制。

### 打开文件

下表记录从启动到生成首张截图或页面位图的耗时，单位为秒。每项使用新进程。Firefox 161.0.1 打开 SVG，Flatpak Edge 149.0.4022.98 用 [shot.py](../../tools/shot.py) 打开 HTML，窗口均为 1040 × 1040，倍率 1。PDF 用 Poppler 的 `pdftoppm -scale-to 1040 -singlefile -png` 转换。浏览器的耗时包括临时配置初始化，不能由启动器的常驻内存推断整个浏览器的内存。

| 查看方式 | 1 万行 | 10 万行 | 100 万行 |
| --- | ---: | ---: | ---: |
| Firefox，SVG | 1.14 | 1.74 | 22.90 |
| Edge，HTML | 1.42 | 2.19 | 62.08 |
| Poppler，PDF | 0.11 | 0.47 | 4.14 |

三组都生成了含散点的位图。这项检查只验证能打开和绘制。背景、页面缩放和抗锯齿随查看器而异。百万点时，预览原始点位可先用 PNG，交付矢量文件时应另留出查看器的时间和内存。

另做了一份仅用于测量的 SVG，把第一条圆形路径放进 `defs`，按网格坐标保留两位小数，逐点写 `use`。百万点文件降至 40,584,134 字节。Firefox 截取一万和十万点分别用 0.97 和 2.33 秒，与逐点路径的截图相比，单个颜色通道的最大差值分别为 2 和 8。局部轮廓与中心各自舍入后再平移，不能保证与绝对坐标舍入相同。此次未切换 SVG 编码，也未测百万次引用的截图耗时。

### Firefox 中的 WASM

每档在新页面实例化同一份 release WASM。将图稿和 `{"tables":{"samples":"…"}}` 分别编码为 UTF-8，写入 `hxs_alloc` 返回的两块内存，调用 `hxs_compile_traced_with_data`。调用前后读取 `memory.buffer.byteLength`，按返回的四字节长度头复制 JSON 到 JavaScript 后解析。表中的容量是 WASM 线性内存的字节数，不含浏览器的字符串、JSON 对象和返回副本。耗时仅含编译入口。

| 行数 | TSV 字节 | JSON 输入字节 | 调用前容量 | 调用后容量 | 返回副本字节 | 毫秒 |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 10,000 | 58,904 | 78,931 | 3,407,872 | 48,168,960 | 5,036,499 | 169 |
| 100,000 | 679,004 | 879,031 | 4,194,304 | 32,899,072 | 146 | 49 |
| 1,000,000 | 7,780,004 | 9,780,031 | 13,107,200 | 294,191,104 | 146 | 452 |

一万行返回带来源和普通两份 SVG。十万和百万行都在第 1 行第 33 列的 `scatter` 报求值超限，返回的是诊断。WASM 的 `tables` 仍按记录数组输入，未开放 CLI 的 `--columns`。

再把系列放进 `lib.hxs` 的单参数函数，入口写 `import('./lib.hxs') as @plot; draw @plot(@samples);`。增加 `entry` 和 `files` 后每档 JSON 输入多 106 字节，线性内存容量与上表相同。十万行定位到库的 `scatter`，百万行在入口装入参数时已超限，定位到 `main.hxs` 第 1 行第 34 列的 `@plot`。这两档都没有执行到写出阶段。

## 分组系列试稿

下列两个库用来重现逐条追加系列的开销。先用小表验证画面和次序，再将内联数据换成[不同规模的长表](#实测的规模边界)。
新图稿用[`@plot:data:split`](../INTEGRATIONS.md#按样式分组)取组，画法见[一次组装系列](#一次组装系列)。

以下文件均放在 `out/layers/` 下。先在仓库根目录运行准备命令。库文件的末表达式不加分号。自写的库用相对路径导入，点标记从 `plot.hxs` 取得。库只使用传入的值。

```console
$ cargo build --locked --bin hxs
$ mkdir -p out/layers/lib
```

### 试稿接受的输入

| 参数 | 试稿约定 | 为什么要单独传 |
| --- | --- | --- |
| `rows` | 记录数组，每行有文本组键和本面板需要的数值列 | 第二份入口要能直接换表，库不能捕获入口变量 |
| `g` | 组键所在列的名字 | 它可能叫 `k`、`g` 或项目里的其他名字 |
| `x`、`y` | 横纵坐标列名 | 同一组可先画均值、后画记录数。排序也依赖当前纵坐标列 |
| `styles` | 按期望顺序排列的记录数组，每个文本键只出现一次 | 与输入行第一次出现的顺序无关 |
| `s` | 一行样式，含 `key`、`ink`、`mark`、`legend` | 可使用内置标记名或匿名组。已填色的组不会被 `stroke` 自动重染 |
| `c` | 已有图表值 | 调用前可以已有系列和轴选项，调用后还可继续添加 |
| `show` | 是否在当前面板由散点提供图例 | 第二个面板可以复用同一份样式，省去重复图例 |

下文的函数沿用 `lookup`、`row_by_key`、`sort_by` 和系列自身的检查。`show=false` 时不读取标签，未出现的组不构造标记。公开的 `split` 只读取分组列和样式键，不要求样式里有 `ink`、`mark` 或 `legend`。这些字段由实际使用它们的图稿检查。

方案一先检查样式表的全部键，包括未使用的键。`row_by_key` 只取第一个匹配项，要另查键是否唯一。
再按数据中出现的键检查是否都有对应样式，按样式表顺序取组。每组按横坐标和当前纵坐标排序。单点组只画散点，空组跳过。
旧试稿把线宽固定为 2，现行库把排序、线宽、单点处理和图例选择留给图稿。

### 方案一 按组追加系列

保存为 `lib/series.hxs`。第一个函数返回样式行，第二个函数返回图表值。两个函数都不执行 `draw`。

```hxs
((rows,styles,g) => {
    map(@styles,s => @s:key) as @order;
    zip_strict(@order,unique(@order)) as @checked;
    unique(map(@rows,r => lookup(@r,@g))) as @used;
    map(@used,k => row_by_key(@styles,@k)) as @known;
    filter(@styles,s => contains(@used,@s:key))
}) as @present;
((c,rows,g,x,y,s,show) => {
    filter(@rows,r => lookup(@r,@g) == @s:key)
        | sort_by(r => [lookup(@r,@x),lookup(@r,@y)]) as @data;
    if(count(@data) > 1,
        @c | line(data=@data,x=@x,y=@y,stroke=@s:ink,width=2), @c) as @base;
    options(data=@data,x=@x,y=@y,stroke=@s:ink,width=2,mark=@s:mark) as @pts;
    @base | scatter(if(@show,@pts | with(legend=@s:legend),@pts))
}) as @add;
[["present",@present],["add",@add]]
```

`@checked` 和 `@known` 的右侧在绑定时执行。删去第一项会使重复键通过，删去第二项会使未知组被过滤。两个绑定只验证输入，未作为库的返回字段。公共名字 `present`、`add` 是本次实验用名。

### 入口一 乱序、不同列名和单点组

保存为 `demo.hxs`。原表的第一行在最右边。B 只有一个样本。A 使用圆，B 使用菱形。

```hxs
import("lib/series.hxs") as @series;
[
    [["t",3],["k","A"],["z",4]],
    [["t",1],["k","B"],["z",5]],
    [["t",1],["k","A"],["z",2]]
] as @rows;
[
    [["key","A"],["ink","accent"],["mark","Circle"],["legend","A"]],
    [["key","B"],["ink","warm"],["mark","Diamond"],["legend","B"]]
] as @styles;
@series:present(@rows,@styles,"k") as @shown;
draw reduce(@shown,chart([0,0],[200,120]),
    (c,s) => @series:add(@c,@rows,"k","t","z",@s,true));
```

```console
$ target/debug/hxs out/layers/demo.hxs
```

绘图区宽 200、高 120，横坐标范围为 1 至 3，纵坐标范围为 2 至 5。A 排序后得到 (1,2)、(3,4)，映射到 (0,0)、(200,80)。B 的 (1,5) 映射到 (0,120)。在 SVG 中纵坐标符号相反。图例从上到下为 A、B。基线为 34 个图元，含刻度和文字。这里检查了三处相互独立的选择。

- A 的折线从左至右，输入第一行不会决定第一个顶点。
- B 没有额外的折线或由孤立折线产生的第二个标记。
- 两组都在图例中出现，A 的图例仍只画圆。

### 入口二 两个面板共用长表

保存为 `panels.hxs`。宽表中的 `neg`、`pos` 分别和 `nneg`、`npos` 配对。若把正组条数误接给负组，图仍然能画出，必须按原始行检查。

```hxs
import("lib/series.hxs") as @series;
import("plot.hxs") as @plot;
(c => @plot:geom:barred(@c,3,2)) as @symbol;
[
    [["key","neg"],["ink","accent"],["mark",@symbol("accent")],["legend","Signal -1"]],
    [["key","pos"],["ink","warm"],["mark",@symbol("warm")],["legend","Signal +1"]]
] as @styles;
@groups | flat_map(r => [
    [["x",@r:kb],["g","neg"],["gc",@r:neg],["n",@r:nneg]],
    [["x",@r:kb],["g","pos"],["gc",@r:pos],["n",@r:npos]]
]) as @rows;
@series:present(@rows,@styles,"g") as @present;
draw rect([0,0],[542,358], fill="bg");
options(min=3700, max=4300, grid=true) as @xscale;
draw text([16,334],"A    Mean GC", anchor="west", size=14);
draw reduce(@present, chart([62,207],[420,312], x_axis=@xscale | with(inner=true),
    y_axis=options(min=10, max=60, ticks=options(step=10, suffix="%"))), (c,s) => @series:add(@c,@rows,"g","x","gc",@s,true));
draw text([16,157],"B    Windows", anchor="west", size=14);
draw reduce(@present, chart([62,46],[420,138], x_axis=@xscale | with(title="Bin center (kb)"),
    y_axis=options(min=400, max=900, ticks=options(step=100))), (c,s) => @series:add(@c,@rows,"g","x","n",@s,false));
```

```console
$ target/debug/hxs out/layers/panels.hxs --data docs/topics/groups/groups.tsv
```

第一行 `kb=3750` 展开为两行。横坐标均为 `62 + (3750 − 3700) × 358 / 600`，约 91.8333。纵坐标用各面板给出的显式范围计算。

| 键 | 上面板读数 | 上面板纵坐标 | 下面板读数 | 下面板纵坐标 |
| --- | ---: | ---: | ---: | ---: |
| neg | 23.5918 | 235.54278 | 659 | 93.656 |
| pos | 54.7143 | 300.90003 | 672 | 96.048 |

两面板各画 2 条数据折线、10 个样本标记，上面板另有 2 个图例标记。每个标记含一个圆和一条短横线。实测图宽 542、高 358，共 115 个图元，与分组统计案例的输出逐字节一致。下面的命令取[分组统计](../topics/groups.md#长表与样式表)的第一个代码块作独立对照。

```sh
awk '/^```hxs$/ { take=1; next } take && /^```$/ { exit } take' docs/topics/groups.md > out/layers/orig.hxs
target/debug/hxs out/layers/orig.hxs --data docs/topics/groups/groups.tsv
cmp out/layers/orig.svg out/layers/panels.svg
```

### 方案二 先取组，再分别绘制整层

保存为 `lib/prepared.hxs`。这里借用方案一的键检查，嵌套导入从当前库所在目录解析。每一组保留样式和行，排好组后仍可选择不同的排序规则。

```hxs
import("./series.hxs") as @series;
((rows,styles,g) => {
    @series:present(@rows,@styles,@g) as @shown;
    map(@shown,s => [
        ["style",@s],
        ["rows",filter(@rows,r => lookup(@r,@g) == @s:key)]
    ])
}) as @split;
((part,x,y) => sort_by(@part:rows,r => [lookup(@r,@x),lookup(@r,@y)])) as @ordered;
[["split",@split],["ordered",@ordered]]
```

#### 先画全部折线

保存为 `alt.hxs`。先完成全部折线，再绘制所有散点。把 `@prepared:ordered(...)` 换成 `@p:rows` 就能按原行序连接。这里的 `@sets` 只为当前纵坐标列准备，不能拿另一个面板的排序结果代用。

```hxs
import("lib/prepared.hxs") as @prepared;
[
    [["t",3],["k","A"],["z",4]],
    [["t",1],["k","B"],["z",5]],
    [["t",1],["k","A"],["z",2]]
] as @rows;
[
    [["key","A"],["ink","accent"],["mark","Circle"],["legend","A"]],
    [["key","B"],["ink","warm"],["mark","Diamond"],["legend","B"]]
] as @styles;
@prepared:split(@rows,@styles,"k") as @parts;
map(@parts,p => [
    ["s",@p:style],
    ["d",@prepared:ordered(@p,"t","z")]
]) as @sets;
reduce(@sets,chart([0,0],[200,120]),(c,u) =>
    if(count(@u:d) > 1,
       @c | line(data=@u:d,x="t",y="z",stroke=@u:s:ink,width=2), @c)
) as @lines;
draw reduce(@sets,@lines,(c,u) =>
    @c | scatter(data=@u:d,x="t",y="z",stroke=@u:s:ink,width=2,
                  mark=@u:s:mark,legend=@u:s:legend));
```

```console
$ target/debug/hxs out/layers/alt.hxs
$ cmp out/layers/demo.svg out/layers/alt.svg
```

三行数据的两个 SVG 相同，因为 B 只有一个点。用这个正例还无法选择方案。给两个入口同时把 B 的一行换成下面两行，比较两组共享的左端点。

```text
    [["t",1],["k","B"],["z",2]],
    [["t",3],["k","B"],["z",5]],
```

两个变体都得到 36 个图元。略去坐标轴和图例，按 SVG 元素次序检查，方案一在 A 的两个圆后写 B 的折线，方案二在两个圆前写 B 的折线。共享端点最后还会被 B 的菱形覆盖，不能单凭端点颜色判定次序。可再把 B 的两点放在 A 的某个内部样本两侧，让 B 线段穿过该样本而两端远离它。

| 选择标准 | 方案一 | 方案二 |
| --- | --- | --- |
| 保留原双面板图的系列次序 | 直接复现 | 按层遍历会改变顺序，须按组遍历才可逐字节比较 |
| 换成只画点、只画线或画误差带 | 需改 `add` 函数 | 复用分组结果，替换各层表达式 |
| 两面板共用同一批组内行 | 每个面板重新筛选 | 可取组一次，分别按当前面板的列排序 |
| 保留原始轨迹 | `add` 内部固定排序 | 可直接取 `rows` |
| 图稿中的领域含义 | 包含线宽和单点策略 | 调用方可看到各系列的具体设置 |
| 额外开销 | 重复筛选 | 同时保存分组结果和排好序的行，需要实测峰值 |

[分组回归](../../tests/grouped_series.rs)直接读取 `demo.hxs`、`alt.hxs` 和 `panels.hxs`。三行和四行分别与按对应次序给出系列的图稿比较，双面板另用原表和倒序表核对[分组统计](../topics/groups.md#长表与样式表)的 SVG。

### 错误和来源

以下错误是从 `demo.hxs` 分别修改一处后得到的。文件名按上文目录。表中位置按未改动的行号描述，改动行数后以实际诊断为准。

| 输入变体 | 已观察到的结果 | 对设计的影响 |
| --- | --- | --- |
| 把 B 的数据键改为 C，样式仍为 A、B | `lib/series.hxs:5:20` 找不到 C，列出 A、B，并附入口调用位置 | 保留主动校验，不能只遍历样式表 |
| 把 B 的样式键改为 A | 第 3 行的 `zip_strict` 报长度 2 和 1 | 验证确实执行，仍需改进重复键定位 |
| 把全体数据改为 B，样式仍有 A、B | 只有 B 的系列和图例，当前变体 32 个图元 | 缺席组不占图例位置 |
| 把 B 的图例文字改为 A | 两行 A 仍然存在 | 当前图例按系列排，不能按文字消重 |
| 把纵坐标列名改为 `junk` | 入口 `draw` 报列名和第 1 行 | 此处是交给系列的行号。排序后不一定等于原表行号 |
| 将输入换成空数组 | `reduce` 返回尚无系列的图表，绘制时报至少需要一个系列 | 入口若要空状态，应在绘制前显式分支 |

正式分组库对缺失字段、不同类型的键、未使用的重复键以及绘图阶段错误的处理见[分组库验收](hxs-libraries.md#分组库验收)。选列失败和系列消费失败可能位于不同文件。若某个应用必须追到原始行，转换时先保留稳定的行标识，避免把排序后的行号写成原表行号。

### 实测的规模边界

设展示行数为 N、出现组数为 G、面板数为 P。方案一的筛选部分每个面板每组扫一遍行，约 P × G × N 次条件判断。方案二若各面板使用完全相同的行子集，取组只需 G × N 次。两者还要查样式、排序、构造图表值和展开图元。仅从筛选次数无法判断总耗时或求值额度消耗。

使用 `cargo build --locked --release --bin hxs` 的发行版 CLI，按下述办法替换两个入口的内联表。保留第一次导入，删除后面的两份数据定义，从 `@series:present` 或 `@prepared:split` 开始保留其余内容。把替换后的入口分别保存为 `demo-data.hxs` 和 `alt-data.hxs`。所有样式行共用同一颜色和圆形，用不同键和图例文字区分。

```python
from pathlib import Path

root = Path("out/layers")
for name, start in [("demo", "@series:present"), ("alt", "@prepared:split")]:
    source = (root / f"{name}.hxs").read_text()
    body = source.splitlines()[0] + "\n" + source[source.index(start):]
    (root / f"{name}-data.hxs").write_text(body, newline="\n")
n, groups = 1024, 32
rows = "".join(f"{i}\tK{i % groups}\t{i % 7}\n" for i in range(n))
styles = "".join(f"K{i}\taccent\tCircle\tItem{i}\n" for i in range(groups))
(root / "rows.tsv").write_text("t\tk\tz\n" + rows, newline="\n")
(root / "styles.tsv").write_text("key\tink\tmark\tlegend\n" + styles, newline="\n")
```

```console
$ target/release/hxs out/layers/demo-data.hxs --work-limit 1000000 --profile --data out/layers/rows.tsv --data out/layers/styles.tsv
$ target/release/hxs out/layers/alt-data.hxs --work-limit 1000000 --profile --data out/layers/rows.tsv --data out/layers/styles.tsv
```

两条命令把额度固定在 100 万单位。去掉 `--work-limit 1000000`，保留 `--profile` 时，1024 行、32 组按组追加扣 2,083,960，按层追加扣 2,059,183。
两种覆盖次序均生成 1,148 个图元。检查画面时须分别与同一覆盖次序的图稿比较。

以下各项均指定 100 万单位，只改变 1024 行、32 组的入口末段。

| 保留到哪一步 | 结果 |
| --- | --- |
| 方案二只返回 `count(@parts)` | 32 |
| 方案二只返回 `count(@sets)` | 32 |
| 方案二构造各组折线，再 `draw @lines;` | 在 `reduce` 第 24 项调用 `line` 时达到上限 |
| 方案二把两处 `data=@u:d,x="t",y="z"` 改为分别映射两列数组 | 折线阶段通过，在散点 `reduce` 第 11 项达到上限 |
| 方案一按组追加点和线 | 第 20 组在 `line` 达到上限 |

在上述 1024 行、32 组的按层追加版中，以 `@parts` 结束，完整返回 32 组共 1024 行。原输入的组内横坐标已经递增，将 `@prepared:ordered(@p,"t","z")` 换成 `@p:rows`，从第 24 条折线改为第 26 条折线超限。提前按组将原表拆成 32 份，按样式次序将每组与对应的表配对，保留排序时在第 24 个散点系列超限，省去排序时在第 25 个超限。换成 8 组，预拆的两版和直接用原组内行序的长表版 SVG 相同。

不读表时，另按[逐个追加与一次组装](hxs-libraries.md#按源码位置核对扣费)单独测系列数与扣费。

## 一次组装分组系列

### 一次组装系列

[上述两份试稿](#分组系列试稿)在每次追加时返回一幅包含先前所有系列的图表。即使行数组共享存储，返回值的计量仍会多次包含这些行。这里先为每组建立独立的选项，再把全部系列按绘制次序放入[图表值](../HELIXLANG.md#图元记录与外部输入)的 `items` 字段。函数调用次数和返回值的形状都变了，求值额度沿用原值。

沿用[按组追加系列](#方案一-按组追加系列)的 `lib/series.hxs`，另存下列文件为 `lib/batch.hxs`。这是检验两种绘制顺序的试稿。传入的 `c` 须是还没有 `items` 的新图表，已经追加过系列的图表会产生重复字段。两个入口都按样式表顺序绘制各组，保留同名图例。单点组的 `lines` 为空数组，散点仍有一项。

```hxs
import("./series.hxs") as @original;
((rows,styles,g) => {
    @original:present(@rows,@styles,@g) as @shown;
    sort_by(@rows,r => lookup(@r,@g)) as @sorted;
    map(@sorted,r => lookup(@r,@g)) as @keys;
    count(@keys) as @n;
    filter(range(0,@n),i => if(@i==0,true,item(@keys,@i)!=item(@keys,@i-1))) as @starts;
    concat(@starts,[@n]) as @ends;
    map(range(0,count(@starts)),j => {
        item(@starts,@j) as @lo;
        [item(@keys,@lo),slice(@sorted,@lo,end=item(@ends,@j+1))]
    }) as @groups;
    map(@shown,s => [["style",@s],["rows",lookup(@groups,@s:key)]])
}) as @split;
((parts,x,y,show) => map(@parts,p => {
    @p:style as @s;
    sort_by(@p:rows,r => [lookup(@r,@x),lookup(@r,@y)]) as @data;
    options(data=@data,x=@x,y=@y,stroke=@s:ink,width=2) as @base;
    @base | with(mark=@s:mark) as @dots;
    [
        ["lines",if(count(@data)>1,[["line",@base]],[])],
        ["dot",["scatter",if(@show,@dots | with(legend=@s:legend),@dots)]]
    ]
})) as @series;
((c,sets) => concat(@c,[["items",
    flat_map(@sets,u => concat(@u:lines,[@u:dot]))
]])) as @by_group;
((c,sets) => concat(@c,[["items",
    concat(flat_map(@sets,u => @u:lines),map(@sets,u => @u:dot))
]])) as @by_layer;
[["split",@split],["series",@series],
 ["by_group",@by_group],["by_layer",@by_layer]]
```

分组先调用`series.hxs` 的 `present`，检查重复键和未知组，再按文本组键稳定排序，记录相邻键发生变化的行号。若排好的键为 A、A、B，起点数组为 `[0,2]`，补上行数后得到 `[0,2,3]`。两次 `slice` 分别取区间 [0,2) 和 [2,3)。空表没有起点，返回空数组，直接绘制没有系列的图表仍会报错。

`@groups` 是按组键查找的关联列表。最后遍历 `@shown` 恢复样式表的组序。若样式表把 B 放在 A 前面，结果先给 B 的一行，再给 A 的两行。分组阶段保持同组行的相对次序。趋势图的排序放在 `series` 中，轨迹图可直接使用 `@p:rows`。

逐组筛选要对 N 行做 G 次扫描。这里增加一次全表排序和一次相邻键比较，切片合计取 N 行。查样式和按键取组仍有与组数有关的开销。每组的折线和散点仍各带一份记录值，返回整个系列数组时仍按结构计量。一次组装减少了重复返回先前各组的次数。

### 两种覆盖次序

把入口保存为 `main.hxs`，按[生成脚本](#实测的规模边界)生成 `rows.tsv` 和 `styles.tsv`。写 `by_group` 时先完成第一组的折线和散点，再画第二组。将最后一行的 `by_group` 换成 `by_layer` 时，全部折线都位于散点下面。

```hxs
import("lib/batch.hxs") as @batch;
@batch:split(@rows,@styles,"k") as @parts;
@batch:series(@parts,"t","z",true) as @sets;
draw @batch:by_group(chart([0,0],[200,120]),@sets);
```

```console
$ target/release/hxs out/layers/main.hxs --work-limit 1000000 --profile --data out/layers/rows.tsv --data out/layers/styles.tsv
```

### 共用一次分组

[分组统计](../topics/groups.md)的两个面板使用同一批观测。展开宽表和筛选组各做一次。若两行横坐标相同，按 GC 均值排序和按窗口数排序可能得到不同的次序，因此每个面板分别调用 `series`。将下例保存为 `batch-panels.hxs`，传入 `--data docs/topics/groups/groups.tsv`。

```hxs
import("lib/batch.hxs") as @batch;
(c => group([
    circle([0,0],3, fill=@c),
    line([-2,0],[2,0], stroke="text")
])) as @symbol;
[
    [["key","neg"],["ink","accent"],["mark",@symbol("accent")],["legend","Signal -1"]],
    [["key","pos"],["ink","warm"],["mark",@symbol("warm")],["legend","Signal +1"]]
] as @styles;
@groups | flat_map(r => [
    [["x",@r:kb],["g","neg"],["gc",@r:neg],["n",@r:nneg]],
    [["x",@r:kb],["g","pos"],["gc",@r:pos],["n",@r:npos]]
]) as @rows;
@batch:split(@rows,@styles,"g") as @parts;
draw rect([0,0],[542,358], fill="bg");
options(min=3700, max=4300, grid=true) as @xscale;
draw text([16,334],"A    Mean GC", anchor="west", size=14);
draw @batch:by_group(chart([62,207],[420,312], x_axis=@xscale | with(inner=true),
    y_axis=options(min=10, max=60, ticks=options(step=10, suffix="%"))), @batch:series(@parts,"x","gc",true));
draw text([16,157],"B    Windows", anchor="west", size=14);
draw @batch:by_group(chart([62,46],[420,138], x_axis=@xscale | with(title="Bin center (kb)"),
    y_axis=options(min=400, max=900, ticks=options(step=100))), @batch:series(@parts,"x","n",false));
```

### 隔离追加、分组与写出

沿用[预拆表实验](#只改变系列数)的六档组数和两种系列次序。将每个管道调用改成一个 `["scatter",options(data=@s0,x="x",y="y")]` 或相应的折线条目，按相同次序一次性拼入 `items`。

- 长管道在 64 组、每组两系列及 128 组的两种组合都超过了解析深度。一次组装的 12 种组合都成功。两边都成功的 9 种组合，SVG 逐字节相同。
- 换回[三列长表](#实测的规模边界)，用 `--work-limit 1000000`。按组追加在第 20 组调用折线时失败，按层追加在第 24 组调用折线时失败，均为 1024 行、32 组。
- 先只更换图表组装方式，临时沿用 `prepared:split` 的逐组筛选。32 组成功，64 组只求 `count(@parts)` 就在 `lookup` 超限。换成上面的排序切片后，128 组也能完成绘制。

以下两表是发行构建 `fad88c9` 在 100 万单位下的观测。第一表固定 1024 行，使用相同的 `rows.tsv`、`styles.tsv` 生成方法。每项是五次单独启动 CLI 的耗时中位数，单位为毫秒。前两项在相应绑定后结束，以行数或组数的标量结果避免打印整幅图表。后三项写出 SVG。双面板复用相同的 `@sets`，第二幅图的绘图区为 `[0,150]` 至 `[200,270]`。各列都包含进程启动和读表，不能将相邻列相减作为单个函数的计时。

| 组数 | 返回 `count(@parts)` | 返回 `count(@sets)` | 按组 | 按层 | 按组双面板 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 2 | 2.6 | 3.0 | 9.0 | 9.2 | 15.6 |
| 8 | 2.6 | 2.8 | 9.1 | 9.4 | 15.9 |
| 16 | 2.8 | 3.0 | 10.0 | 9.6 | 16.9 |
| 32 | 2.8 | 3.2 | 10.3 | 10.2 | 16.8 |
| 64 | 2.8 | 3.5 | 11.0 | 10.8 | 18.5 |
| 128 | 2.9 | 4.2 | 12.7 | 13.1 | 21.3 |

再固定 32 组改变行数。表中内存为三次独立进程的峰值中位数，单位 KiB。检查图表值时把最后一行的 `draw` 去掉，结果绑定为 `@c`，以 `count(@c:items)` 结束。1024、2048 和 4096 行均得到 64 个系列。两种绘制顺序的图元总数相同。

| 行数 | 图元数 | 仅返回系列数 | 按组写 SVG | 按层写 SVG |
| ---: | ---: | ---: | ---: | ---: |
| 64 | 190 | 未测 | 8,856 | 9,120 |
| 256 | 380 | 未测 | 9,204 | 9,084 |
| 1024 | 1148 | 8,560 | 10,712 | 10,872 |
| 2048 | 2170 | 9,208 | 13,056 | 13,340 |
| 4096 | 4218 | 10,504 | 17,500 | 17,776 |

8192 行、32 组可以返回 32 个分组的计数，求 `count(@sets)` 时已在 `lib/batch.hxs` 的 `with(mark=...)` 超限。此时还没有调用 `draw`。这里记录的是这份长表和函数的实测边界。用数值表绘制百万点的结果不适用于这里的记录数组。

[回归测试](../../tests/grouped_series.rs)直接读取上述程序。小表按各自的绘制顺序与逐条追加的入口逐字节比较。大表检查各组折线的全部顶点、圆形路径数、图例数和总图元数。另用样式逆序、同名图例、重复横坐标、空表、未使用的重复键和未知组检查输出与报错来源。真实双面板分别读入原表和倒序表，两次都与分组统计案例的 SVG 逐字节相同。

用[第二份真实数据](#各位置占比最高的碱基)复核[分组操作的验收条件](hxs-libraries.md#两份图稿的复用范围)。

## 单面板的记录数组

对[一次组装](#一次组装分组系列)的 8192 行输入指定 100 万单位，先用 [`--profile` 定位扣费](hxs-libraries.md#按源码位置核对扣费)。原来的 `options` 把整组数据放进选项，随后设置标记与图例时，两次 `with` 返回的值都带有这些行。只合并这两次修改，仍会在第 29 组超限。

### 最后附上数据行

保存为 `lib/series_rows.hxs`，与 `lib/batch.hxs`、`lib/series.hxs` 放在一起。该函数只替换 `batch` 中的 `series`。先完成样式修改，再给折线和点各追加一个 `data` 字段。这里的 `@base` 只含列名、颜色和宽度等选项，不能预先包含同名字段。

```hxs
(parts,x,y,show) => map(@parts,p => {
    @p:style as @s;
    sort_by(@p:rows,r => [lookup(@r,@x),lookup(@r,@y)]) as @data;
    options(x=@x,y=@y,stroke=@s:ink,width=2) as @base;
    @base | with(mark=@s:mark) as @dots;
    if(@show,@dots | with(legend=@s:legend),@dots) as @style;
    [["data",@data]] as @rows;
    [
        ["lines",if(count(@data)>1,[["line",concat(@base,@rows)]],[])],
        ["dot",["scatter",concat(@style,@rows)]]
    ]
})
```

排序仍按横坐标、纵坐标依次比较。单点组只画散点，图例仍由散点提供。若列名为 `t`、`z`，纵坐标缺失时，诊断仍指向列 `z` 和排序后的组内行号。改用两个数值数组也能画完整幅图，缺失列的诊断却会写成 `y`。

### 单面板一次求值

保存为 `single.hxs`，使用[长表和样式表](#两种覆盖次序)。将 `by_group` 换成 `by_layer` 即可先画全部折线再画散点。

```hxs
import("lib/batch.hxs") as @batch;
import("lib/series_rows.hxs") as @series_rows;
draw @batch:by_group(chart([0,0],[200,120]),
    @series_rows(@batch:split(@rows,@styles,"k"),"t","z",true));
```

同一面板只用一次的分组和系列直接传给下一层。若把系列绑定到顶层的 `@sets` 再交给 `draw`，绘图表达式重新装入这个值时，折线和散点所带的数据都计入输入。即使已经构造完 32 组，仍可能在装入时超限。本节试稿在多个面板共用分组时，保留[共用一次分组](#共用一次分组)的 `@parts`，以免各面板重新按组键排序。各面板仍各自按坐标排序。不同写法的扣费和内存见[单面板验收](hxs-libraries.md#单面板的系列选项)。

### 各位置占比最高的碱基

把[碱基组成表](../topics/composition.tsv)作为 `@composition` 读入。每个位置只取占比最高的一项，并列时按 G、A、T、C 取第一项。图例按样式表的 T、C、A、G 排列。折线连接同一种碱基占比最高的各个位置，例如 G 从第 2 位连到第 6 位。C 只在第 1 位出现，图中只有一个圆点。

```hxs
import("lib/batch.hxs") as @batch;
import("lib/series_rows.hxs") as @series_rows;
map(@composition,r => {
    [@r:g,@r:a,@r:t,@r:c] as @values;
    max(@values) as @peak;
    first(filter_index(@values,v => @v==@peak)) as @i;
    [["position",@r:pos],["base",item(["G","A","T","C"],@i)],["percent",@peak]]
}) as @rows;
[
    [["key","T"],["ink","warm"],["mark","Diamond"],["legend","T"]],
    [["key","C"],["ink","base_c"],["mark","Circle"],["legend","C"]],
    [["key","A"],["ink","accent"],["mark","Triangle"],["legend","A"]],
    [["key","G"],["ink","text"],["mark","Circle"],["legend","G"]]
] as @styles;
draw @batch:by_group(chart([0,0],[200,120]),
    @series_rows(@batch:split(@rows,@styles,"base"),"position","percent",true));
```

## 逐点面积与颜色

[散点图](../charts/scatter.md)的数值表系列按输入顺序保存圆心。每个要画的圆占两个 `f32`，映射面积时另存一个 `f32` 半径，映射颜色时另存四个 `f32` 分量。两项都给出时一百万个圆的三列共 28,000,000 字节。输入表、临时坐标、数组容量和输出文件另计。只画固定半径和固定颜色时不分配两列。图例另画，带误差棒的系列按行绘制。

用下面的程序生成四列，另将图稿保存为 `out/full.hxs`。用 `--columns` 读数，按行追加图形记录不会得到同样的存储方式。SVG 和 PDF 仍分别写出每个圆。

```sh
mkdir -p out
python3 - <<'PYTHON'
with open("out/full.tsv","w",newline="\n") as f:
    print("x","y","n","t",sep="\t",file=f)
    for i in range(1_000_000):
        print(i%1000,i//1000,(i%4+1)**2,i%3,sep="\t",file=f)
PYTHON
```

```hxs
draw chart([0,0],[999,999])
    | scatter(data=@full,x="x",y="y",magnitude="n",max=16,r=0.48,
        tone="t",domain=[0,2],palette=["#59baff","#79e7bb","#ff8d60"]);
```

```sh
cargo build --locked --release --bin hxs
for ext in svg png pdf
do
    /usr/bin/time -f '%e %M' target/release/hxs out/full.hxs --columns out/full.tsv -o "out/full.$ext"
done
cargo test --locked --release --test bubbles -- --ignored
```

2026 年 12 月 28 日在本机 Linux 用 0.4.0 开发版单次运行，时间含读表、编译和写盘，PNG 用默认两倍分辨率。以 `time` 报告的最大驻留集计。PDF 的写出缓冲使进程占用高于另两个格式，不能把批量图元所占空间当作整个导出的内存需求。

| 格式 | 秒 | 最大驻留集 KiB | 输出字节 |
| --- | ---: | ---: | ---: |
| SVG | 0.86 | 132,956 | 52,782,937 |
| PNG | 1.44 | 110,812 | 79,533 |
| PDF | 1.25 | 533,252 | 228,809,917 |

[回归测试](../../tests/bubbles.rs)把最大半径换成 4，逐点检查整数半径 1、2、3、4 和三个颜色，另加一个系列验证超限诊断。轴上端点之间的大圆也可能决定画框，须逐个计算左右上下沿。

### 分箱与核密度的工作量

用 `--work-limit 1000000` 运行时，`map(range(0,101),i=>sum(map(range(0,2000),x=>exp(-(@x-@i)*(@x-@i)/2))))` 在第 34 个位置耗尽表达式额度。原生默认额度下能完成，扣费 3,030,812。对 10,858 个值逐箱筛选 400 次也会耗尽预算。由 HXS 组装、分组和换算坐标，数值部分采用 [`bin_counts`、`bin_sums` 和 `gaussian_kde`](../spec/chart.md#分箱与核密度)。分箱时每个观测每维用一次二分查找，同时求和时再读一列。核密度仍计算所有样本和位置的组合。三种操作都先检查本次输出大小与累计计算量，导入初始化和入口共用额度。用 `cargo test --test distributions --test bin_sums` 核对边界、随机网格、积分和重复调用。

`hxs 文件名.hxs --data 表名.tsv --profile` 报告的是表达式扣费，数值操作内的每次核求值不在这一列中。对[身高体重热图](../charts/heatmap.md#两组频数分别映射透明度)，先筛好成对的 10,858 行再读表，扣费见[画廊图稿的测量](hxs-libraries.md#循环取函数)。若从 10,879 行中先取体重再在图稿里筛身高、分组并逐列取数，当前写法超过一百万。两个例子分别保留所需的列和行，缺测身高不补零。

### 从数值列直接分箱

下图把一百万行归入 10 × 10 个箱。原始输入为两个整数列，数值表按 `f64` 读取。这组整数都能精确表示。前六行覆盖四个角、内部边界和紧邻边界的读数。其余行在纵向分布不均，交换行列会改变结果。

在仓库根目录生成 `out/bins/samples.tsv`。

```sh
mkdir -p out/bins
python3 - <<'PY' >out/bins/samples.tsv
first = [(0,0), (1000,1000), (0,1000), (1000,0), (100,200), (99,199)]
print("x\ty")
for i in range(1_000_000):
    k, x = divmod(i, 1000)
    x, y = first[i] if i < len(first) else (x, (k*k//1000 + 7*x//10) % 1000)
    print(x, y, sep="\t")
PY
```

把图稿保存为 `out/bins/col.hxs`。

```hxs
import("plot.hxs") as @plot;
map(range(0,11),i=>100*@i) as @e;
bin_counts(@samples,"x",@e,"y",@e) as @b;
@plot:geom:tiles(@b,@e,@e) as @cells;
sum(@cells:tone) as @total;
max(@cells:tone) as @max;
draw chart([0,0],[300,200],x_axis=options(ticks=options(step=200)),y_axis=options(ticks=options(step=200)))
    | tile(@cells | with(domain=[0,@max],palette=["#12304b","#246fa1","#46c7b1","#fcdd79","#fd805d"]));
draw text([0,220],fmt("N = %(@total)"),anchor="west",size=12);
draw text([300,220],fmt("Max = %(@max)"),anchor="east",size=12);
```

用记录数组对照时只换取列方式。原生默认额度下，第一次 `map` 就超限。只对这份记录输入指定 1 亿单位。下面的命令先构建，再分开测量表达式工作量和进程开销。

```sh
cargo build --locked --release --bin hxs
(
    cd out/bins
    bin=../../target/release/hxs
    sed 's/@samples,"x",@e,"y",@e/map(@samples,r=>@r:x),@e,map(@samples,r=>@r:y),@e/' col.hxs >row.hxs
    "$bin" row.hxs --data samples.tsv --work-limit 100000000 --profile -o row.svg
    "$bin" col.hxs --columns samples.tsv --profile -o col.svg
    "$bin" col.hxs --columns samples.tsv --work-limit 1000000 -o restricted.svg
    cmp restricted.svg col.svg
    for i in 1 2 3 4 5; do
        /usr/bin/time -f 'rows %e s %M KiB' "$bin" row.hxs --data samples.tsv --work-limit 100000000 -o row.svg
        /usr/bin/time -f 'columns %e s %M KiB' "$bin" col.hxs --columns samples.tsv -o col.svg
        cmp row.svg col.svg
    done
)
```

在 Linux x86_64、Ryzen 9 7945HX、Rust 1.100.1 上，交替运行五次。时间和最大常驻内存分别取中位数，包含读取 TSV、统计、图表编译和写出 SVG。`charged` 取单独运行的 `--profile`。改动标准库或图稿后，扣费可能改变。

| 输入 | 表达式工作量 | 墙钟时间 | 最大常驻内存 |
| --- | ---: | ---: | ---: |
| 记录数组取两列 | 24,022,415 | 0.65 秒 | 434,892 KiB |
| 数值表按列名取数 | 22,421 | 0.18 秒 | 60,388 KiB |

两份 SVG 逐字节相同，数值表把表达式上限降到 100 万后也相同。这一轮用的是原生 CLI。浏览器的 `tables` 仍走记录数组入口。
两种读法都用了 200 万次[统计工作量](../spec/chart.md#分箱与核密度)和 100 个输出格。重复分箱会累计。绘制散点和面积的行数上限另计。

用 `cargo test --locked --release --test columns million_column_bins -- --ignored` 重跑[逐格对照](../../tests/columns.rs)。
把读数 v 的箱号独立算成 `min(v//100,9)`，纵坐标选行，横坐标选列。总数为 1,000,000，最少一格为 5,219，最多一格为 27,480。总数相同仍需逐格核对，以免漏掉转置或边界归属的错误。

### 按箱同时计数和求和

用下列三列数据核对 [`bin_sums`](../spec/chart.md#分箱与核密度)。先按整数除法算出格号，最右和最上边界都落在末格。权重用四分之一的整数倍，可以先按整数求和再除以 4。编号 16 的格子有记录，权重全部为 0。前六行包括内部边界和四个角。

```sh
mkdir -p out/bins
python3 - <<'PY' >out/bins/cloud.tsv
first = [(0,0), (1000,1000), (1000,0), (0,1000), (100,200), (99,199)]
print("x\ty\tw")
for i in range(1_000_000):
    x, y = first[i] if i < 6 else (73*i % 1001, (101*(i//100)+37*i) % 1001)
    k = min(y//100,9)*10 + min(x//100,9)
    w = 0 if k == 16 else 7*i % 29
    print(x, y, w/4, sep="\t")
PY
```

保存下列程序为 `out/bins/weighted.hxs`。每种规模截取表头和前 N 行，保持文件名 `cloud.tsv`。用 `target/release/hxs out/bins/weighted.hxs --columns out/bins/cloud.tsv --profile` 复核扣费。另去掉 `--profile`，用 `/usr/bin/time -f '%e %M'` 计时。下表为 Linux x86_64 上五个独立进程的中位数，含读表、校验、归箱和输出两个数组。

```hxs
map(range(0,11),i=>100*@i) as @e;
bin_sums(@cloud,"x",@e,"y",@e,"w") as @b;
[flatten(@b:count),flatten(@b:sum)]
```

| 行数 | 统计工作量 | 表达式扣费 | 耗时（秒） | 峰值内存（KiB） |
| ---: | ---: | ---: | ---: | ---: |
| 10,000 | 30,000 | 622 | < 0.01 | 8,300 |
| 100,000 | 300,000 | 622 | 0.02 | 13,992 |
| 1,000,000 | 3,000,000 | 622 | 0.24 | 87,568 |

三档的两份结果都与按整数格号统计的 100 个值逐格相同。[百万行测试](../../tests/bin_sums.rs)另查四次调用的累计额度。改成记录数组后按格号 `collect_by`，对每组数行和求和，百万行一共扣 85,003,139 单位。只为比较这项开销，用 `--work-limit 200000000` 完成记录数组的计算。用箱结果再求密度见[绘图库的规模回归](hxs-libraries.md#数据图规模回归)。

### 百万行局部放大

使用上一节的 `cloud.tsv` 和以下图稿。保留所有中心时，输出中可以略过与画框没有交集的标记。预先只取中心在视窗内的点会漏掉边缘的圆。

```hxs
page options(bbox=[[-38,-30],[270,150]]);
draw chart([0,0],[240,120],
    x_axis=options(min=0,max=1000,window=[490.25,509.75]),
    y_axis=options(min=0,max=1000,window=[490.25,509.75]))
    | scatter(data=@cloud,x="x",y="y",r=4,fill=alpha("accent",0.35),stroke="none");
```

横纵方向每个数据单位分别占 240/19.5 和 120/19.5 个逻辑像素。把画框向外各放宽半径 4，可能相交的整数中心在两轴上都从 490 到 510。
独立筛出的 450 行只有 45 个不同的圆心。填充半透明，同一位置画十次和只画一次的颜色不同。保留原行序和重复值，各用完整表和筛过的表生成 SVG、PDF、PNG 和终端文本。

| 输出 | 逐点展开的基线 `10bf159c` | 按外沿排除框外标记 | 与独立筛出的 450 行比较 |
| --- | ---: | ---: | --- |
| SVG 字节 | 59,001,165 | 27,587 | 相同 |
| PDF 字节 | 286,767,569 | 130,141 | 相同 |
| PNG 字节 | 16,241 | 16,241 | 相同 |
| 终端文本字节 | 2,568 | 2,568 | 相同 |

基线和新输出的 PNG 逐字节相同。PDF 用 `pdftoppm -singlefile -scale-to-x 616 -scale-to-y 360 -png` 转图后也相同。
再从原表中只取横纵坐标都在 491 至 509 的记录，仍用原视窗画剩下的 380 行。与完整表比较，PNG 有 339 个像素不同，PDF 转图有 423 个像素不同，差异出现在画框边缘。

中间表示里仍有百万个圆心。测试用[带裁切的标记批次](../../tests/writers/marker_clipping.rs)另外核对旋转、嵌套裁切、描边、不同半径和透明度。额外开销为每个批次一次轮廓测量、每项一次外沿判断，内存随原行数增长，不另建可见点数组。

### 案例验收

[原例对照](../design/19-layered-graphics.md#g2-原例与图稿)中从散点图到径向图的六篇案例共 72 个图稿，另有[圆点映射](../spec/chart.md#面积与连续颜色)和[热图矩形](../spec/chart.md#热图矩形)两张规范图。按下表复查各组的计算。

| 图稿 | 回归测试 | 核对方法 |
| --- | --- | --- |
| 散点与气泡 | [圆点](../../tests/bubbles.rs)、[尺度](../../crates/helixlang-engine/tests/program_values/point_scales.rs) | 将 1、4、9 映射为面积，半径比应为 1∶2∶3。同值图例与圆点的颜色和半径一致 |
| 热图与直方图 | [矩形与堆叠](../../tests/painting/tiles.rs)、[分箱](../../crates/helixlang-engine/tests/distributions.rs) | 逐格筛选与二维计数互查。把一个样本放到两维的末界，核对右上格。堆叠时保留空箱，再只改一侧边界检查报错 |
| 密度、箱线与小提琴 | [分布](../../crates/helixlang-engine/tests/distributions.rs) | 复制全部样本后密度不变。样本、位置和带宽同时加倍后密度减半。围栏上的值计入须端，重复的离群点逐个计数 |
| 扇形、雷达与径向图 | [极坐标](../../crates/helixlang-engine/tests/plot_layout/polar_charts.rs) | 检查零权项的索引、满圈的孔、玫瑰图相邻两层的共边和雷达各轴的独立量程 |

导出与浏览器检查见[图形指南的导出](rendering.md#图形指南的导出)。
终端在 80 列 24 行时有 14 份报告文字相撞，改用 `--terminal --cols 240 --rows 150` 后全部通过。

## 多变量与关系图的工作量

[跨格式核对程序](plot-composition.md#跨格式核对)可复测全部 22 份图稿。下表按篇内次序列出 `charged`，使用 Linux x86_64、Rust 1.100.1、HelixExpr 0.2.3 和发行构建。
单测汽车图时另传 `--data docs/charts/radar/cars.tsv`。
按[原例对照](../design/19-layered-graphics.md#多变量与关系图的参考实现)复算读数时，先确定每张图共用的范围和次序。

| 图稿 | 库的输入与返回值 | 各图扣费 | 独立检查 |
| --- | --- | ---: | --- |
| [平行坐标](../charts/parallel.md) | [轴和量程](../INTEGRATIONS.md#平行坐标与阶段) | 472,860、20,275、18,034 | [逆序轴与缺测](../../crates/helixlang-engine/tests/plot_layout/parallel.rs)。汽车表 392 行、7 列。调换轴序时值、范围和轴题一起移动 |
| [漏斗与金字塔](../charts/stages.md) | [阶段](../INTEGRATIONS.md#平行坐标与阶段) | 17,116、17,017、20,238 | [共边与零分母](../../crates/helixlang-engine/tests/plot_layout/stages.rs)。两站共用同一宽度比例，前一项为零时转化率为 `null` |
| [子弹图与迷你图](../charts/micro.md) | [局部图元](../INTEGRATIONS.md#迷你图与交易图) | 16,412、25,574 | [共用范围](../../crates/helixlang-engine/tests/plot_layout/micro.rs)。零实绩仍保留目标线，常数列的顶点等高 |
| [K 线与成交量](../charts/stocks.md) | [价格位置](../INTEGRATIONS.md#迷你图与交易图) | 28,141、25,496 | [四价顺序](../../crates/helixlang-engine/tests/plot_layout/stocks.rs)。区分开收相等和全日同价，按交易日对齐两个面板 |
| [向量场与风羽](../charts/vectors.md) | [分量和来向](../INTEGRATIONS.md#向量与标量场) | 45,984、56,184、23,420 | [风速进位](../../crates/helixlang-engine/tests/plot_layout/vectors.rs)。65 节拆成 50、10、5 节，各画一旗、一长羽、一短羽 |
| [等高线与等值区域](../charts/contours.md) | [网格和界值](../INTEGRATIONS.md#向量与标量场) | 38,995、341,364、19,925 | [裁剪面积](../../tests/chart_data/contours.rs)。双峰网格 9 行、13 列，四档填色共用三道边界。平坦面的值恰等于界值时，归入以该值为下界的一档 |
| [韦恩图与交集矩阵](../charts/sets.md) | [集合](../INTEGRATIONS.md#集合与流量) | 16,334、17,812、20,012 | [集合归属](../../crates/helixlang-engine/tests/plot_layout/sets.rs)。同一集合内重复的成员只计一次，七个区域合计 11 个成员 |
| [桑基图与和弦图](../charts/flows.md) | [节点和端口](../INTEGRATIONS.md#集合与流量) | 29,256、29,796、38,419 | [重复边和分层](../../crates/helixlang-engine/tests/plot_layout/flows.rs)。第二图 5 个节点、4 条边，第三图 3 个节点、4 条边。逐条核对两端的带宽或角宽 |

这 22 份图稿用[跨格式核对程序](plot-composition.md#跨格式核对)比较各格式的结果，文字位置另查[浏览器中的字框](plot-composition.md#画廊和浏览器)。
[旋转场](../charts/vectors.md#网格上的旋转场)只有点和箭头。PDF 应提取不到文字。用 `pdftoppm` 将页面渲染为 1020 × 712，再与原生 PNG 对照。
按 0 到 255 计，红、绿、蓝三个通道的平均绝对差分别为 0.268、0.270、0.222。

### 区间裁剪

以下斜面只有一道线和一档填色。n 为 49 时返回 2,448，扣费 844,626。改为 65 时，原生默认额度足够，指定 `--work-limit 1000000` 会超限。图稿再画每个分片还要另计求值和图元。增加档数会重复遍历三角形，不能按单道等高线的测量推算多档图的上限。

```hxs
import("plot.hxs") as @plot;
49 as @n;
map(range(0,@n),j=>map(range(0,@n),i=>@i+@j)) as @z;
@plot:stat:contour_grid(@z,1,1) as @m;
count(@plot:stat:isolines(@m,@n-1))+count(@plot:stat:isoband(@m,0,@n-1))
```

在 Linux x86_64 上使用 HelixExpr 0.2.2。只改边长 n，分别给 100 万、500 万、1000 万和 5000 万单位。每次启动一个原生 release 进程，用 `--work-limit` 指定额度，开 `--profile` 读累计扣费。表中列出四档中能成功的最低一档。耗时和峰值常驻内存用这一档关闭统计后由 `/usr/bin/time -f '%e %M'` 另测一次，含启动时间。

| n | 返回计数 | 求值扣费 | 通过的最低档 | 秒 | 峰值 KiB |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 49 | 2,448 | 844,626 | 100 万 | 0.02 | 11,844 |
| 65 | 4,288 | 1,457,010 | 500 万 | 0.03 | 13,328 |
| 113 | 12,880 | 4,301,778 | 500 万 | 0.09 | 22,084 |
| 161 | 26,080 | 8,657,970 | 1000 万 | 0.16 | 35,376 |
| 257 | 66,304 | 21,904,626 | 5000 万 | 0.41 | 76,956 |

n 为 65 时再试相邻两个整数。给 1,457,009 单位，最后一个三角形在 `std:stat/contours.hxs` 中超限。给 1,457,010 单位，得到 4,288。与 n 为 49 时相差 612,384 单位。回归测试用这个差值求出两档的分界，以便单独检查网格计算和标准库初始化。高于所需额度时，计数与扣费都不随档位变化。这里仅统计分片和线段，逐片绘图与增加档数还会消耗额度。

[分片回归](../../tests/chart_data/contours.rs)对一个宽 3、高 4 的格子枚举四角分别取 0、1、2 的 81 种组合。每片按相邻顶点叉积之和的一半求有向面积，所有非空分片均为正，五档合计为 12。若两个三角形的公共边正好等于阈值，统一端点方向再去重，避免半透明描边加深。

同一组测试还分开检查高度插值和网格间距。

- 取宽高均为 2 的格子，左右两列高度分别为浮点数 2⁵³ 和整数 2⁵³+2。沿高度递增方向求交，
  等高线 2⁵³+1 和等值带 [2⁵³, 2⁵³+1) 的右边界都应落在横坐标 1。裁剪完下界后仍要保留顶点高度，供上界求交。
- 横向取三个间隔，间距分别试 `3074457345618258602` 和 `3074457345618258603`。
  总宽分别为 2⁶³−2 和 2⁶³+1，转为双精度后相等。将间距拆成 [1024 的倍数和余数](../DESIGN.md#原值比较与求差)，
  分别乘以间隔数，检查两者之和是否超过整数上限。每条轴只检查一次。前一个网格保留整数，后一个只把横向间距转为浮点数。

### 数组与内存

把 `range` 的结果绑定后再取长度，要求先生成整个数组。直接写在长度函数里可能省去数组分配。下例分别把上界换成 999980、4999980、9999980，额度比上界多 20。

```hxs
range(0,9999980) as @xs;count(@xs)
```

三个进程的峰值分别为 22,672、85,368、163,452 KiB。相同额度下，数组可以比等高线占用更多内存。工作量不能用来保证内存上限。百万点散点图仍走批量数据和图元。标准库重复扫描数据时，先用 `--profile` 查看访问次数和直接扣费，优先消除重复计算。

在 Firefox 161 和 Edge 149 中，画廊工作线程沿用 100 万单位。依次运行边长 49、65、49 的网格，两端均返回 2,448、工作量超限、2,448。超限后重新求值分别用时 30 和 33 毫秒。再用同一工作线程生成 999,980 项数组，改为 1,000,000 项触发超限，最后执行 `1+2` 得到 3。两端的 WASM 线性内存从网格计算后的 6.0625 MiB 增至 21.375 MiB，最后一次求值后仍保持该大小。这里量的是 `wasm.memory.buffer.byteLength`，浏览器进程还会分配其他内存。

### 成员归属与流量分层

三个集合共有 3n 个成员，按归属分为四类。逐个成员用 `contains` 扫描各集合，n 为 250 时扣费 890,117，500 时超过指定的 100 万单位额度。改为各组内先去重，给成员配上组号，再用 `collect_by` 按原值取组，用 `frequency` 统计相同编号数组。相同两个规模分别扣费 51,251 和 87,251。取 2,000 时扣费 303,251，四项计数分别为 1,000、1,000、2,000、2,000。见[集合回归](../../crates/helixlang-engine/tests/plot_layout/sets.rs)。

```hxs
import("plot.hxs") as @plot;
2000 as @n;
@plot:stat:regions([range(0,@n),range(int(@n/2),@n*2),range(@n,@n*3)]) as @r;
count(@r)
```

[流量布局](../../crates/helixlang-engine/tests/plot_layout/flows.rs)先按端点分组。下例只求节点和带的范围，100 个节点扣费 293,416。最长前驱距离最多用 n−1 轮传播，分层后每条边应指向更靠右的列。同一对端点的多条边按输入次序各占一个区间。跨列长边不自动绕开中间节点，交叉次序由节点编号和边序决定。

```hxs
import("plot.hxs") as @plot;
100 as @n;
map(range(1,@n),i=>[@i-1,@i,1]) as @e;
@plot:layout:sankey(@n,@e,400,200,5) as [@nodes,@bands];count(@nodes)
```

## 科研图的工作量

下表按每篇的图稿次序列出 HelixExpr 0.2.3 下前两张图的 `charged`。QQ 图的第三个示例将[一份样本画在两个面板中](helixexpr.md#分布与抽样)。
运行[跨格式核对程序](plot-composition.md#跨格式核对)可复测全部 17 份图稿。每一份都在 WASM 默认额度内。

| 案例 | 第一张 | 第二张 | 核对位置 |
| --- | ---: | ---: | --- |
| [森林图与点区间](../charts/forest.md) | 27,190 | 21,747 | 比值翻倍等距，差值为零的参考线 |
| [哑铃与棒棒糖](../charts/paired.md) | 24,065 | 23,118 | 环线两端重合，西线变化为 −18 |
| [蜂群与抖动](../charts/swarm.md) | 29,179 | 27,150 | 同高七点，只有蜂群保证最小间距 |
| [山脊](../charts/ridges.md) | 42,642 | 42,642 | 每组 81 个网格位置，带宽改变后峰高不同 |
| [火山图](../charts/volcano.md) | 43,954 | 48,302 | 阈值等号及左右各三个标签 |
| [曼哈顿图](../charts/manhattan.md) | 20,780 | 109,876 | 空组宽度与 390 个位点 |
| [QQ 与 ECDF](../charts/quantiles.md) | 18,936 | 19,040 | 中位数和并列读数 |
| [相关与散点矩阵](../charts/matrix.md) | 21,998 | 32,487 | 常量列、零相关与转置点对 |

蜂群逐点检查已占用的列，密集同值点会增加列数。标签只对选出的点排序。散点矩阵有 k 列、每列 n 行时绘制 n×k² 个点。
密度的样本数乘以网格位置数另计入[统计工作量](#分箱与核密度的工作量)。单看表达式额度不能估算绘制耗时。

### 百万位点

以下模拟表有十组，每组长度 100000，间隔 1000。局部位置为 0 到 99999。k 从零起算，累计位置为行号 i 加上 k 个间隔。
第 4 和第 9 组在局部位置 50000 附近降低模拟概率。真实数据应使用各组的声明长度和实际概率，按[位点映射](../INTEGRATIONS.md#显著性与位点)生成同名数值列。

```bash
mkdir -p out/science
cargo build --locked --release --bin hxs
LC_ALL=C awk 'BEGIN {
    print "pos\tscore\tband"
    for(i=0;i<1000000;i++) {
        k=int(i/100000)
        p=((i*7919)%100003+1)/100003
        d=(i%100000-50000)/600
        if(k==3 || k==8) p=p*10^(-5/(1+d*d))
        printf "%d\t%.8f\t%d\n",i+1000*k,-log(p)/log(10),k%2
    }
}' > out/science/sites.tsv
```

把下面的图稿存为 `out/science/million.hxs`。横坐标每 1000 单位占一个逻辑像素，组名放在各组中点。橙色横线对应 10⁻⁷。

```hxs
draw rect([-46,-39],[1032,208],fill="bg",stroke="none");
draw chart([0,0],[1009,160],x_axis=options(min=0,max=1009000),y_axis=options(min=0,max=8))
    | scatter(data=@sites,x="pos",y="score",r=0.6,tone="band",domain=[0,1],palette=["#62ccbc","#879cfa"]);
draw line([0,140],[1009,140],stroke="#ffa574");
each range(0,10) as @k {
    @k+1 as @id;
    draw text([101*@k+50,184],fmt("Chr %(@id)"),size=12,anchor="center");
}
```

```bash
/usr/bin/time -f "%e %M" target/release/hxs out/science/million.hxs --columns out/science/sites.tsv --profile --scale 1 -o out/science/million.png
cargo test --locked --release --test manhattan million_sites -- --ignored
```

本机一次发行构建从读取数值表到写完 PNG 用时 1.42 秒，峰值常驻内存 95104 KiB，表达式合计 1611 个单位。制表时间另计。两处峰顶都超过橙线。
[专项测试](../../crates/helixlang-engine/tests/manhattan.rs)改用行号除以 9 的余数作为纵轴读数，便于精确复算。它核对唯一的批量标记、全部一百万个圆心与逐组交替的颜色。

## 统计拟合与诊断图的验收

下表使用 HelixExpr 0.2.3，按每篇的图稿次序记录 `hxs 文件名.hxs --work-limit 1000000 --profile` 的 `charged`。短表嵌入入口，除内置库外不读其他文件。
整图输出见[跨格式核对](plot-composition.md#跨格式核对)，旋转文字的位置见[浏览器检查](plot-composition.md#画廊和浏览器)。

| 案例 | 第一张 | 第二张 | 独立检查 |
| --- | ---: | ---: | --- |
| [回归](../charts/regression.md) | 57,236 | 68,990 | [两种区间和大坐标偏移](../../crates/helixlang-engine/tests/regression.rs) |
| [局部平滑](../charts/loess.md) | 130,758 | 107,599 | [窗口、端点和退化邻域](../../crates/helixlang-engine/tests/statistical_plots/loess.rs) |
| [诊断](../charts/diagnostics.md) | 35,184 | 32,220 | [杠杆值之和、Cook 距离及无定义项](../../crates/helixlang-engine/tests/statistical_plots/diagnostics.rs) |
| [联合分布](../charts/joint.md) | 114,268 | 4,216 | [矩阵方向、积分和统计限额](../../crates/helixlang-engine/tests/statistical_plots/joint.rs) |
| [六边形](../charts/hexbin.md) | 25,677 | 199,926 | [逐点枚举最近格心](../../crates/helixlang-engine/tests/statistical_plots/hexbin.rs) |
| [雨云](../charts/raincloud.md) | 34,503 | 34,503 | [常量组与原始点序](../../crates/helixlang-engine/tests/statistical_plots/raincloud.rs) |
| [一致性](../charts/agreement.md) | 19,073 | 19,073 | [交换两列和常差](../../crates/helixlang-engine/tests/statistical_plots/agreement.rs) |
| [生存曲线](../charts/survival.md) | 43,612 | 61,993 | [同刻事件、删失及零时刻](../../crates/helixlang-engine/tests/survival.rs) |

回归、局部平滑、诊断和生存曲线按[独立读数](plot-composition.md#八份图稿的独立读数)复测。表中包含导入、组装样式和逐点定位的费用。单独增加随访行数和查询次数的实验见[风险集人数](plot-composition.md#风险集人数)。

### 换序和工作额度

用[四点直线](../LESSONS.md#换了单位或原点后读数改变)和横坐标为负的镜像样本复测。
[回归测试](../../crates/helixlang-engine/tests/regression.rs)对每个原点枚举 24 种行序，成对排列横纵坐标，预测网格保持递增。
两条区间带都应收缩到直线，诊断量仍按输入行序返回。另把大原点移到纵轴，绝对拟合值即使舍入，残差也应全为零。

以下数值检查取 B = 2⁵³。跨项目读数另见[与 tva 核对统计量](hosts.md#与-tva-核对统计量)。

- [局部平滑](../../crates/helixlang-engine/tests/statistical_plots/loess.rs)把无法精确转为双精度的整数放入样本或查询网格，分两次检查。
  例如横坐标取 B、B+2、B+4、B+6，纵坐标取 0、2、4、6，`span` 取 1，查询整数 B+1 应得 1。
- [列缩放](../../crates/helixlang-engine/tests/drawing_coords/matrix.rs)将四点直线的横坐标和逆序的同一列映射到 0 至 3，结果分别为 `[0,1,2,3]` 和 `[3,2,1,0]`。
- [配对测量](../../crates/helixlang-engine/tests/statistical_plots/agreement.rs)用整数 B+1、B+3 分别减去浮点数 B、B+2，两个差值、平均差、上下限均应为 1。
- [诊断测试](../../tests/standard_library.rs)把回归的两列分别写成 `[1,null,3]` 和 `[1,2,null]`。
  诊断应指出第 2 行，不能先筛掉缺项再编号。

[标准库预算测试](../../tests/standard_library.rs)还检查四组普通数据。
每次只执行一个表达式，包含导入开销，共用浏览器默认的 100 万单位。
5,000 行一元线性回归、两列各 7,000 行的相关矩阵、10,000 对测量的一致性界限、
6,500 个样本的六边形分箱都应完成。普通数列在进入回归循环前检查是否需要保留整数低位。
六边形分箱直接用两个格号作为 `frequency` 的键，免去每行格式化字符串和保留组内所有样本。

复查统计图时，在[画廊扣费报告](hxs-libraries.md#复算画廊扣费)中按图号取出 `docs/charts/` 下源码含 `@plot:stat:` 或 `@plot:scale:columns` 的图稿。
固定图稿、数据和 HelixExpr 0.2.2，比较 `a73a51e9` 修改前后的发行构建。46 幅图的 SVG 逐字节相同，总扣费从 5,586,512 增至 5,616,558，约增加 0.54%。

### 用 R 复算

在本机 R 4.4.2 中执行以下代码。MASS 的带宽参数在函数内除以 4，输出以横坐标为第一维。下面取核标准差 1 和 2，转置后第一行第一项约为 0.0429483。生存曲线按第 1 月事件发生前的 5 人计算，发生一次事件并删失一人后，第 2 月开始时剩 3 人。

```r
qnorm(ppoints(4000))[c(1, 4000)]
qt(ppoints(3), 4)
pnorm(9, lower.tail = FALSE)
qnorm(1e-20, lower.tail = FALSE)
x <- 1:6
y <- c(2, 4, 3, 7, 8, 9)
m <- lm(y ~ x)
qt(0.975, df.residual(m))
predict(m, data.frame(x = c(1, 3.5)), interval = "confidence")
predict(m, data.frame(x = c(1, 3.5)), interval = "prediction")
cbind(fitted(m), resid(m), hatvalues(m), rstandard(m), cooks.distance(m))
local_fit <- loess(y ~ x, span = 1, degree = 1, control = loess.control(surface = "direct"))
predict(local_fit, data.frame(x = c(1, 2.5, 5)))
t(MASS::kde2d(c(0, 1), c(1, 3), h = c(4, 8), n = c(3, 2), lims = c(0, 2, 0, 3))$z)
km <- survival::survfit(survival::Surv(c(1, 1, 2, 3, 4), c(1, 0, 1, 0, 1)) ~ 1,
                        conf.type = "log-log")
cbind(km$time, km$n.risk, km$n.event, km$n.censor, km$surv, km$lower, km$upper)
```

第三行标准化残差约为 −1.87850，Cook 距离约为 0.389805。局部线性拟合在 2.5 处约为 3.97616。生存率降至 0 时 R 将区间记为 NA，HXS 返回两个 `null`。R 只用于复算，仓库测试直接比较数值。

### 二维核密度的计算量

下例的横纵坐标都取 0 到 99，同一序号组成一对。每轴取 21 个位置，两个带宽均为 1。三层回调加上读入和返回共消耗 973,984 个表达式单位。将两个 21 都改成 22，网页默认预算在第 21 行第 13 列耗尽。

```hxs
range(0,100) as @xs;
map(range(0,21),y=>map(range(0,21),x=>mean(map(@xs,i=>exp(-0.5*((@x-@i)*(@x-@i)+(@y-@i)*(@y-@i)))))/6.283185307179586)) as @z;
count(@z)
```

原生函数在 22 × 22 网格上消耗 667 个表达式单位，另计 48,400 次统计计算和 484 个输出数。

```hxs
range(0,100) as @xs;
gaussian_kde(@xs,range(0,22),1,@xs,range(0,22),1) as @z;
count(@z)
```

将样本数改为 1000，每轴取 100 个位置，恰好达到一千万次统计计算。发行构建一次用时 0.15 秒，峰值常驻内存 7616 KiB，表达式扣费 11,317。只把横向位置数改成 101 就触发超限。统计额度与一维密度和分箱共用。

LOESS 每个取值位置都要排序样本距离。六边形分箱逐点求格号，计量随点数增加。两者在大表上应先用目标网格和实际组大小检查预算。需要外部制表时，分别输出有序的拟合点和带频数的格心，图稿仍可复用原有折线与六边形轮廓。

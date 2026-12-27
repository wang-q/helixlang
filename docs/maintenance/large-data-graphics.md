# 大规模数据绘图实测

[分层图形语法与 HXS 绘图库](../design/19-layered-graphics.md#实测的规模边界)的两份试稿在 1024 行、32 组时都达到求值上限。本篇分别检查行数、系列数、标记复杂度和输出大小。下文保留原第 20 篇的测量和试稿。各阶段使用当时的实现，日常复测见[数据图规模回归](hxs-libraries.md#数据图规模回归)。

[阶段 B](#阶段-b-的结果)验证数值表输入，[阶段 C](#阶段-c-的结果)逐点核对百万个散点中心。[阶段 E](#阶段-e-的结果)保留记录数组试稿，用来复现求值超限。当前图稿按输入选择写法。

| 输入与目标 | 已验证的写法 | 核对范围 |
| --- | --- | --- |
| 记录数组，按文本键取组 | [分组库](../INTEGRATIONS.md#分组库)按样式顺序返回各组原始行 | [1024 行、1024 组](hxs-libraries.md#分组库验收)只核对取组。8192 行、32 组另核对完整图稿 |
| 数值表，绘制内置散点 | [按表名分组](../INTEGRATIONS.md#分组绘制数值表)，坐标通过 `--columns` 传入 | 三张表共百万行，按系列次序逐点核对中心 |
| 混合长表，绘制同一幅散点图 | [制表示例](../INTEGRATIONS.md#从一张混合长表绘制分组散点)按三个指定名称拆表 | 百万行 PNG 与预拆表输出逐字节相同。HXS 只处理表名与样式 |

## 先界定百万点

| 输入 | 要回答的问题 | 检查方式 |
| --- | --- | --- |
| 1 万行、1 个系列 | 优化有没有改变普通图稿 | 固定工具链、字体与绘图区，对照原 SVG、绑定结果与诊断 |
| 10 万行、1 个系列 | 能否把读表、求值、几何、写出分别计量 | 逐阶段记录耗时、峰值常驻内存和图元数量 |
| 100 万行、1 个系列 | 能否保留每个有效样本并导出图 | 先核对两列数值、定位和固定尺寸 PNG，再测 SVG、PDF 和终端 |
| 固定总行数，改变组数 | 追加图层是否反复付出与已有数据规模相当的成本 | 比较预拆表、图内分组和已排序长表 |
| 1000 万行 | 哪一阶段首先耗尽时间或内存 | 未验证。超过当前单幅图数值表系列的累计行数上限 |

一百万行、每行两个 `f64` 的裸数值载荷为 16,000,000 字节，约 15.26 MiB。若同时保留变换后的两列 `f32`，还要约 7.63 MiB。这两个数不含表头、输入文本、解析索引、画框、文字、图像缓冲、路径和输出字符串。不能据此承诺整个进程只占 23 MiB。

把一百万个点投到一千乘一千的绘图区，半径为 4 的标记会大量重叠。减少存储和减少绘制次数是两个问题。第一轮必须保留所有观测。密度图统计每格的个数，抽样改变观测集合，两者都要由图稿明确选择。

## 可重复的基线

以下实验在仓库根目录运行，使用 Linux 上的 release CLI 和 GNU time。先创建 `out/scale/`，将图稿保存为 `out/scale/single.hxs`。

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
    /usr/bin/time -f '%e s %M KiB' target/release/hxs out/scale/single.hxs \
        --data out/scale/samples.tsv -o "out/scale/single-$n.svg"
done
```

每行在整数网格上取一个点，先沿横坐标递增，再换行。首点 (0,0)，百万点末点 (999,999)。轴按数据自动取值。生成 TSV 的时间不计入 CLI。下表为 `276e769` 的单次观测，失败时间只到报错为止。

| 行数 | 总耗时 | 峰值 KiB | 终点 |
| ---: | ---: | ---: | --- |
| 10,000 | 0.06 s | 33,604 | 写出 SVG，10,022 个图元 |
| 100,000 | 0.10 s | 135,984 | 在 `scatter` 求值时报 `Limit` |
| 1,000,000 | 1.06 s | 1,296,576 | 在同一处报错，未进入正常写出 |

失败时先看进程退出码。旧输出可能仍保留，不能按路径存在判定成功。不同实现需要同一次构建参数、同一份数据、不同的输出名。短时实验多次独立执行取中位数。记录 KiB，不把输出文件大小当作峰值内存。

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
        run = subprocess.run(["target/release/hxs", src, *args],
                             text=True, capture_output=True)
        print(groups, ops, run.returncode, run.stdout, run.stderr)
```

| 组数 | 一组一系列 | 一组两系列 |
| ---: | --- | --- |
| 1、8、16、32 | 成功 | 成功 |
| 64 | 成功 | 第 96 行 `scatter` 失败 |
| 128 | 第 96 行 `scatter` 失败 | 第 96 行 `scatter` 失败 |

第 1 行是 `chart`，第 96 行对应第 95 次追加。这不是固定的系列上限。用不同表宽、标记选项或行数会改变消耗。第 19 篇的三列表还要做分组、排序和样式查找，失败更早。两个实验一起说明只优化分组不足以解决问题。

## 从文件到输出逐段检查

| 阶段 | 代码入口 | 数据形态与寿命 | 首先检查的量 |
| --- | --- | --- | --- |
| 文件输入 | [CLI](../../src/bin/hxs.rs) 的 `tables` 和 [TSV 读取](../../src/data/table.rs) | UTF-8 文本，分行分列，整列判型 | 同时存活的文本、切片和字段对象 |
| 输入绑定 | [变量转换](../../src/syntax/vars/value.rs) 与 [Drawing::new](../../src/syntax/parse/drawing.rs) | CLI 的 `--data` 直接生成表达式数组，`--columns` 登记数值表并绑定表名 | 表数据与表达式值各自占用的空间 |
| 表达式 | [宿主调用](../../src/syntax/parse/eval.rs) 和 [图形构造](../../src/syntax/parse/graphic/mod.rs) | 每次添加系列返回含旧系列的新图表值 | 工作额度与内存复制分别计量 |
| 图表编译 | [chart.rs](../../src/compile/emit/chart.rs) 的 `column`、`samples`、`chart` | 按字段读各列，生成样本，求范围与轴位置 | 同时保留几列，在哪一处求误差端点 |
| 几何 | `Plot::draw`、`Plot::marker`、`Plot::symbol_marker` | 符合批量条件的系列保存中心和共用轮廓，图例另行放置 | 标记数、子图元数、来源项数 |
| 写出 | [各输出端](../../src/render) | SVG 文本、PDF 绘图操作、像素缓冲或字符格 | 输出字节数、写出缓冲和实际绘制次数 |

### 工作单位、引用共享和内存

在基线实验使用的 HelixExpr 0.1.6 源码中，`src/eval.rs` 的 `Node::Host` 先执行宿主函数，再调用 `budget.charge(&result)`。`src/diagnostic.rs` 的 `charge` 先检查嵌套深度，再扣除 `value.info().units`。默认工作额度为 1,000,000 单位。单位对应表达式工作，不能换算成行数或字节数。

设系列 i 使图表结构增加 Uᵢ 个单位，基值为 B，连续追加 K 次。若每次都按完整结果收费，仅返回结果这一项的总量为：

```text
K × B + K × U₁ + (K − 1) × U₂ + … + Uₖ
```

每个系列等大时，新增结构这一项为 U × K × (K + 1) / 2。固定总行数且均分到各组时，每组的数据量随组数减少，旧系列的固定描述项仍会反复计入。共享数组可以让克隆便宜，但不改变按完整结构计量的规则。不能从这个公式推断分配器复制了同样多的字节。

把整个表直接作为宿主返回值的一个字段时，单次返回也可能超过总额度。调用点在 `scatter` 不说明耗时最多的代码就在 `scatter`。应从详细诊断读取 `LimitReason`，区分工作量、嵌套深度与其他限制。不要把 `each` 的循环数量限制当作散点行数限制。

### 终端已有的对照

[十万与百万个点](hosts.md#十万与百万个点)使用 Rust 迭代器直接生成终端字符。百万点的 `scatter_chart` 峰值为 3548 KiB，先建百万个圆再走 `render` 为 948520 KiB。前者没有经过 TSV、表达式图表值和逐点 IR，后者预先持有圆。该数据说明按所需输出组织计算有用，不能当作普通 HXS 的吞吐承诺。

### 和第 19 篇的关系

ggplot2 的 `R/plot-build.R` 按层准备数据，再确定位置尺度，`R/geom-point.R` 的 `draw_panel` 对面板数据进行坐标转换。可借鉴的是保留按列计算的机会，以及把图例样本和观测位置分开。当前设计不推断 ggplot2 的百万点内存，也不要求把它的整套对象模型搬进 HXS。

## 分阶段验收

| 实验 | 实测结果 | 复测时检查什么 |
| --- | --- | --- |
| [A 记录数组](#阶段-a-的结果) | CLI 和 WASM 直接生成表达式值，百万行输入的峰值下降，求值仍超限 | 比较新旧入口的字段顺序、值和首错位置。把只求行数的用例与完整图稿分开 |
| [B 数值表](#阶段-b-的结果) | CLI 和 Rust 调用方按名称引用本次传入的列，百万点可以写出 PNG | 检查同名形参、缺列、对数轴、负误差和重复引用。保持记录数组的逐行运算语义 |
| [C 批量标记](#阶段-c-的结果) | `Item::Markers` 保存共用轮廓与按原次序排列的中心 | 逐点核对坐标和外框。重合的半透明点须分别叠画，带误差线的系列保留逐点绘制次序 |
| [D 写出与查看](#阶段-d-的结果) | 原生输出与浏览器分别测量。WASM 的记录输入仍受表达式额度限制 | 分开记录文件大小、生成峰值和查看器内存。使用[局部栅格化](../INTEGRATIONS.md#局部栅格化与印刷尺寸)时注明何时展开标记 |
| [E 一次组装系列](#阶段-e-的结果) | 1024 行、128 组能画完，8192 行、32 组在构造系列选项时超限 | 固定行数改变组数，比较按组和按层绘制时各自的次序、图例和错误来源 |
| [F 单面板传递系列](#阶段-f-单面板的记录数组) | 先完成样式再附上数据，8192 行、32 组两种绘制次序都能画完 | 对照[单面板验收](hxs-libraries.md#单面板的系列选项)的两份真实数据和合成输入 |

## 阶段 A 的结果

CLI 和 WASM 现在使用 `table::read_value`，保留原有表达式值。读取时共用一个连续的字段切片数组，整列判型后才构造最终值。列名按列共享，字段按旧的 `Record` 键序排列。需要读取 Rust 映射表的调用方继续使用 `table::read`。对照见[输入测试](../../tests/table_values.rs)。

### 两处工作额度分别在哪一步消耗

除了 `single.hxs`，再分别保存 `draw circle([0,0],1);` 和 `count(@samples)` 为 `unused.hxs`、`count.hxs`。三者都传入相同的 `--data` 参数。第一份只经过读表和绑定，不在表达式中引用表。第二份还要装入表，第三份还要构造系列。下表为改动前后分别运行三次的中位数，时间只统计散点命令。

| 行数 | 散点耗时，秒 | 散点峰值，KiB | 行数表达式 | 散点结果 |
| ---: | --- | --- | --- | --- |
| 10,000 | 0.08 → 0.07 | 34,660 → 27,740 | 成功 | SVG 逐字节一致 |
| 100,000 | 0.10 → 0.04 | 136,400 → 48,584 | 成功 | 两版均在求值时超限 |
| 1,000,000 | 1.03 → 0.37 | 1,295,544 → 435,444 | 超限 | 两版均在求值时超限 |

百万行时，`unused.hxs` 可完成，优化后峰值 435,108 KiB。`count.hxs` 的峰值为 434,304 KiB。三个进程的峰值接近，此时主要内存已经在装入图形之前分配。图表的峰值下降约 66.4%，这里只测到失败位置。

HelixExpr 0.1.6 的 `src/eval.rs` 中，`load_inputs_from` 对引用到的外部值调用 `charge`。若在这一步失败，错误使用该表达式最后一项的位置。因此 `scatter` 出现在诊断里时，宿主函数可能尚未调用。

按 `src/shared.rs` 的 `ValueInfo::container` 和 `Value::info` 算这份两列表的输入开销。数字占 1，单字节列名占 2，每个数组自身占 1。每对字段占 1 + 2 + 1 = 4，每行占 1 + 4 + 4 = 9。外层表的总开销是 1 + 9N。即使同名字符串在内存中共享，每处仍按值计量。

- 十万行需要 900,001 个单位，可以装入并读行数。此时余额小于 100,000。把同一份表放进返回的图表值中，还要再计至少 900,001，额度不足。
- 百万行仅输入就需要 9,000,001 个单位，超过默认额度。改进系列追加的计量仍然无法让这份表进入表达式。
- 输入列名长度、列数和字段类型都会改变计算。用这里的公式预测其他表时，要按实际结构重算。

### 从 TSV 到百万点 PNG 的独立对照

[原生示例](../../examples/scatter_tsv.rs)用 `table::read_points` 校验整张表，只把两个选定数值列存成有序的双精度点对。调用方按已知范围 0 至 999 映射到 1000 × 1000 的绘图区，四边各留 4 个单位。沿用[批量散点图层](../INTEGRATIONS.md#组合数据图层)逐点画半径 4、透明度参数 0.08 的圆，保留重复点。示例不绘制轴和图例。

先按[基线命令](#可重复的基线)生成百万行的 `out/scale/samples.tsv`。只需生成表格时可单独运行其中的 awk 命令，令 `n=1000000`。

```console
$ cargo build --locked --release --example scatter_tsv
$ /usr/bin/time -f '%e s %M KiB' target/release/examples/scatter_tsv
1000000 points, 86932 PNG bytes
```

三次独立运行的中位耗时为 2.24 秒，峰值中位数 58,668 KiB，包含读取文件、校验、坐标映射、绘制、编码和写盘。输出 `out/scale/points.png` 为 1008 × 1008。改为连续字段切片前，同一示例峰值为 121,384 KiB，两份 PNG 逐字节一致。旧的[密集图层实验](rendering.md#密集数据图层)使用不同的点位、半径和透明度，计时也不含输入，不能直接比较速度。

这个结果验证了已有的批量 PNG 写出能力。普通图稿中的 `scatter` 还没有连接到该入口。

## 阶段 B 的结果

同一份 `single.hxs` 可以选择两种输入。需要在图稿中筛选、排序或逐行运算时，继续用 `--data`。只按列取数画散点时，用[数值表](../HELIXLANG.md#294-从-tsv-读表)。

```console
$ cargo build --locked --release --bin hxs
$ /usr/bin/time -f '%e s %M KiB' target/release/hxs out/scale/single.hxs --columns out/scale/samples.tsv -o out/scale/final1.png
out/scale/final1.png  1030×1026  1000022 items
```

百万行输入与阶段 A 相同。三次进程耗时分别为 5.99、5.88、5.83 秒，峰值常驻内存分别为 1,360,628、1,360,576、1,361,216 KiB。三份 PNG 逐字节相同，各 31,053 字节。命令包含读表、求值、自动定轴、放置标记、PNG 编码和写盘。阶段 A 的普通图稿在求值时停止，两个峰值对应的工作量不同。

### 表名怎样经过库函数

Rust 调用方把 `table::read_columns(text)` 的结果放进 `Var::Columns("samples".into(), columns)`，以 `samples` 为键放进顶层 `Vars`。CLI 按文件主名完成这两步。WASM 现有读表入口仍传入记录数组。

表达式看到的值是文本。定义 `t => chart([0,0],[240,120]) | scatter(data=@t,x="x",y="y")` 的库只把实参放进返回值。主图绘制这个值时，编译器在本次输入里查找同名数值表。传入记录数组时仍逐行读取字段。形参和外部输入同名时，按形参取值。

这里的名称公开给整幅图及其库。库可以写出已知表名，即使调用方没有把该表名作为实参传入。宿主应当只登记允许整幅图使用的表。文本没有打开文件的权限，查找范围也不包括以 `--data` 读入的记录。普通表达式和导入图的求值额度保持原值。

### 尚未消除的开销

读表时校验全部字段，每列保存一份连续的双精度数组。两列百万行的数值占 16,000,000 字节。系列借用各列，按行生成横坐标、纵坐标、误差三个数，百万行另占 24,000,000 字节。重复引用会重新构造系列。各系列累计行数在分配系列前检查，误差线和坐标轴仍会增加最终图元数。行数限制无法限制输入文件大小、列数或输出字节数。

[对照测试](../../tests/columns.rs)逐字节比较两种输入的 SVG，覆盖重复点、误差线、显式范围和对数轴，也检查库返回图表、同名形参、筛选后的记录和重复系列超限。另用前四行数据把横轴上限设为 1，超出范围的点触发原有轴范围诊断。

## 阶段 C 的结果

若只在 PNG 写出时识别相邻标记，编译图稿和记录来源时仍会保留百万份路径。采用[公共批量图元](../INTEGRATIONS.md#数值散点的图元)后，编译器在数值表系列中保存一份局部轮廓、样式和变换方向。百万个中心各占两个 `f32`，合计 8,000,000 字节。指定误差列的系列、普通记录数组和图例仍按原方式放置。

轴在双精度下定范围。每个中心映射到图面后只做一次外层变换。展开路径时沿用原先的浮点加法次序，避免旋转后控制点的末位变化。固定轮廓的每个控制点随中心平移，横纵坐标分别单调变化。因此先扫描中心的横纵坐标极值，再在包围框的两个对角放置标记，沿用原路径的曲线取样和描边量法。两个角只参与测量。

### 同一输入的三次测量

运行阶段 B 的命令，将输出依次改为 `batch1.png`、`batch2.png` 和 `batch3.png`。保留提交 `58aacdc` 的输出，用 `cmp` 逐份核对。三份都与原文件相同。CLI 报告的 1030 × 1026 是取整后的逻辑尺寸，默认两倍输出的 PNG 为 2061 × 2053 像素。

| 表示 | 顶层图元数 | 中位耗时，秒 | 峰值中位数，KiB | PNG 字节 |
| --- | ---: | ---: | ---: | ---: |
| 逐点路径 | 1,000,022 | 5.88 | 1,360,628 | 31,053 |
| 共享轮廓 | 23 | 3.61 | 65,044 | 31,053 |

三次耗时为 3.63、3.59、3.61 秒，峰值分别为 65,044、65,276、64,436 KiB。峰值中位数下降约 95.2%。

另用 Rust 在同一进程分段测量一次，每段开始前向 Linux 的 `/proc/self/clear_refs` 写入 5，结束时读取 `/proc/self/status` 的 `VmHWM`。峰值包括该段仍保留的输入和图元，不能相加。

| 步骤 | 耗时，毫秒 | 峰值，KiB |
| --- | ---: | ---: |
| 读入文件并调用 `table::read_columns` | 133.1 | 59,208 |
| `compile_with` | 36.9 | 54,188 |
| `png::to_png(&fig, 2)`，含编码，不含写盘 | 3,471.9 | 64,700 |

编译后逐项检查一百万个中心。第 i 项从零计，横坐标为 i 除以 1000 的余数乘 1000/999，纵坐标为整数商乘 1000/999。两者允许的绝对误差均为 0.001 个逻辑像素。编码结果与阶段 B 的文件逐字节一致。

[小表测试](../../tests/columns.rs)用普通记录作对照，检查半透明重复点、图例、来源、旋转、负缩放、透明组和多系列次序。SVG 和 PDF 仍逐点写出路径。不同格式的开销见[阶段 D](#阶段-d-的结果)。

## 阶段 D 的结果

### 原生写出

同一份 `single.hxs` 分别读入百万行网格的前 1 万、10 万和全部数据。每个规模重新自动定轴，纵坐标的最大值依次是 9、99 和 999。点间距离和标签宽度随之改变。表中每格依次写文件字节数、进程耗时（秒）和峰值常驻内存（KiB）。各运行一次，阶段 C 另有 PNG 的三次测量。

| 格式 | 1 万行 | 10 万行 | 100 万行 |
| --- | ---: | ---: | ---: |
| SVG | 2,312,582 / 0.04 / 11,372 | 23,588,986 / 0.38 / 39,680 | 236,074,976 / 3.00 / 277,452 |
| HTML | 2,312,810 / 0.03 / 10,844 | 23,589,214 / 0.29 / 39,156 | 236,075,204 / 3.01 / 277,392 |
| PDF | 2,669,628 / 0.01 / 15,196 | 27,418,375 / 0.12 / 69,552 | 274,016,600 / 1.24 / 586,904 |
| PNG | 32,041 / 0.11 / 34,316 | 77,407 / 0.40 / 44,560 | 31,053 / 3.56 / 65,296 |
| TXT | 12,236 / 0.02 / 9,624 | 23,598 / 0.13 / 12,908 | 23,702 / 1.33 / 60,232 |

先按阶段 B 准备文件和 release 构建。从仓库根目录运行下列命令。HTML 标题包含输入路径，换目录时这部分字节数会变化。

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

- 三份 SVG 分别有一万、十万和一百万条圆形标记路径。HTML 在 SVG 字符串开头插入页头，剩余容量够用时沿用原分配。旧版用整份 SVG 格式化新字符串，百万点峰值为 507,876 KiB。修改后三档文件逐字节相同，峰值仍包括整份输出。
- PDF 的页面内容流分别占 2,664,689、27,413,435、274,011,657 字节。百万点文件其余 4,943 字节包含字体、页面字典和交叉引用等。页面为 486.705 × 484.819 pt。当前编码先完成内容流，再将它复制到文件缓冲，两个缓冲会同时存在。若引入 Form XObject，需要核对每点变换、透明度状态与页面尺寸。此次保留原绘图操作。
- PNG 按顺序把路径画进同一像素缓冲。百万点铺满绘图区，重复颜色多，压缩后比十万点更小。输出与阶段 B 的文件逐字节相同。
- TXT 沿用普通图稿的栅格预览。它保留标记的面积和叠画次序，直接按中心点亮字符格会改变结果。十万点图在默认网格报告第 12 项标签碰撞。统一改用 160 列、60 行后三档都成功。这里没有调用密度统计。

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

再把系列放进 `lib.hxs` 的单参数函数，入口写 `import('lib.hxs') as @plot; draw @plot(@samples);`。增加 `entry` 和 `files` 后每档 JSON 输入多 106 字节，线性内存容量与上表相同。十万行定位到库的 `scatter`，百万行在入口装入参数时已超限，定位到 `main.hxs` 第 1 行第 34 列的 `@plot`。这两档都没有执行到写出阶段。

## 阶段 E 的结果

### 一次组装系列

[第 19 篇的两份试稿](../design/19-layered-graphics.md#分组系列试稿)在每次追加时返回一幅包含先前所有系列的图表。即使行数组共享存储，返回值的计量仍会多次包含这些行。这里先为每组建立独立的选项，再把全部系列按绘制次序放入[图表值](../HELIXLANG.md#图元记录与外部输入)的 `items` 字段。函数调用次数和返回值的形状都变了，求值额度沿用原值。

沿用第 19 篇的 `lib/series.hxs`，另存下列文件为 `lib/batch.hxs`。这是检验两种绘制顺序的试稿。传入的 `c` 须是还没有 `items` 的新图表，已经追加过系列的图表会产生重复字段。两个入口都按样式表顺序绘制各组，保留同名图例。单点组的 `lines` 为空数组，散点仍有一项。

```hxs
import("series.hxs") as @original;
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

分组先调用原来的 `present`，检查重复键和未知组，再按文本组键稳定排序，记录相邻键发生变化的行号。若排好的键为 A、A、B，起点数组为 `[0,2]`，补上行数后得到 `[0,2,3]`。两次 `slice` 分别取区间 [0,2) 和 [2,3)。空表没有起点，返回空数组，直接绘制没有系列的图表仍会报错。

`@groups` 是按组键查找的关联列表。最后遍历 `@shown` 恢复样式表的组序。若样式表把 B 放在 A 前面，结果先给 B 的一行，再给 A 的两行。分组阶段保持同组行的相对次序。趋势图的排序放在 `series` 中，轨迹图可直接使用 `@p:rows`。

旧的逐组筛选要对 N 行做 G 次扫描。这里增加一次全表排序和一次相邻键比较，切片合计取 N 行。查样式和按键取组仍有与组数有关的开销。每组的折线和散点仍各带一份记录值，返回整个系列数组时仍按结构计量。一次组装减少了重复返回先前各组的次数。

### 两种覆盖次序

把入口保存为 `main.hxs`，使用第 19 篇的 `rows.tsv` 和 `styles.tsv`。写 `by_group` 时先完成第一组的折线和散点，再画第二组。将最后一行的 `by_group` 换成 `by_layer` 时，全部折线都位于散点下面。

```hxs
import("lib/batch.hxs") as @batch;
@batch:split(@rows,@styles,"k") as @parts;
@batch:series(@parts,"t","z",true) as @sets;
draw @batch:by_group(chart([0,0],[200,120]),@sets);
```

```console
$ target/release/hxs out/layers/main.hxs --data out/layers/rows.tsv --data out/layers/styles.tsv
```

### 共用一次分组

[分组统计](../topics/groups.md)的两个面板使用同一批观测。展开宽表和筛选组各做一次。若两行横坐标相同，按 GC 均值排序和按窗口数排序可能得到不同的次序，因此每个面板分别调用 `series`。将下例保存为 `batch-panels.hxs`，传入 `--data docs/topics/groups.tsv`。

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
options(x_axis=options(min=3700, max=4300, grid=true)) as @xscale;
draw text([16,334],"A    Mean GC", anchor="west", size=14);
draw @batch:by_group(chart([62,207],[420,312], style=@xscale,
    y_axis=options(min=10, max=60, ticks=options(step=10, suffix="%"))), @batch:series(@parts,"x","gc",true));
draw text([16,157],"B    Windows", anchor="west", size=14);
draw @batch:by_group(chart([62,46],[420,138], style=@xscale,
    y_axis=options(min=400, max=900, ticks=options(step=100))), @batch:series(@parts,"x","n",false));
draw text([242,10],"Bin center (kb)", size=11);
```

### 隔离追加、分组与写出

在 `fad88c9` 的 release CLI 上，先按[预拆表实验](#可重复的基线)固定 1024 行，取 2、8、16、32、64、128 组。每组先放一个散点系列，再单独测散点后接一条折线的写法。将每个管道调用改成一个 `["scatter",options(data=@s0,x="x",y="y")]` 或相应的折线条目，按相同次序一次性拼入 `items`。

- 原管道在 64 组、每组两系列以及 128 组的两种组合超限。一次组装的 12 种组合都成功。两边都成功的 9 种组合，SVG 逐字节相同。
- 换回第 19 篇的三列长表。原来的按组追加在第 20 组调用折线时失败，按层追加在第 24 组调用折线时失败，均为 1024 行、32 组。
- 先只更换图表组装方式，临时沿用 `prepared:split` 的逐组筛选。32 组成功，64 组只求 `count(@parts)` 就在 `lookup` 超限。换成上面的排序切片后，128 组也能完成绘制。

下表固定 1024 行，使用相同的 `rows.tsv`、`styles.tsv` 生成方法。每项是五次单独启动 CLI 的耗时中位数，单位为毫秒。前两项在相应绑定后结束，以行数或组数的标量结果避免打印整幅图表。后三项写出 SVG。双面板复用相同的 `@sets`，第二幅图的绘图区为 `[0,150]` 至 `[200,270]`。各列都包含进程启动和读表，不能将相邻列相减作为单个函数的计时。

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

8192 行、32 组可以返回 32 个分组的计数，求 `count(@sets)` 时已在 `lib/batch.hxs` 的 `with(mark=...)` 超限。此时还没有调用 `draw`。这里记录的是这份长表和函数的实测边界。阶段 C 用数值表绘制百万点的结果不适用于这里的记录数组。

[回归测试](../../tests/grouped_series.rs)直接读取两篇设计中的程序。小表按各自的绘制顺序与旧入口逐字节比较。大表检查各组折线的全部顶点、圆形路径数、图例数和总图元数。另用样式逆序、同名图例、重复横坐标、空表、未使用的重复键和未知组检查输出与报错来源。真实双面板分别读入原表和倒序表，两次都与分组统计案例的 SVG 逐字节相同。

阶段 F 用[第二份真实数据](#各位置占比最高的碱基)复核[分组操作的验收条件](../design/19-layered-graphics.md#b-确定可复用的分组操作)。

## 阶段 F 单面板的记录数组

在[阶段 E](#阶段-e-的结果)的 8192 行输入上，先用 [`--profile` 定位扣费](hxs-libraries.md#按源码位置核对扣费)。原来的 `options` 把整组数据放进选项，随后设置标记与图例时，两次 `with` 返回的值都带有这些行。只合并这两次修改，仍会在第 29 组超限。

### 最后附上数据行

保存为 `lib/series_rows.hxs`，与原来的 `lib/batch.hxs`、`lib/series.hxs` 放在一起。该函数只替换 `batch` 中的 `series`。先完成样式修改，再给折线和点各追加一个 `data` 字段。这里的 `@base` 只含列名、颜色和宽度等选项，不能预先包含同名字段。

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

保存为 `single.hxs`，使用[原来的长表和样式表](#两种覆盖次序)。将 `by_group` 换成 `by_layer` 即可先画全部折线再画散点。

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

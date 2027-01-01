# 组图验收

核对一份组图时，先查参加统计的行，再查[轴上的读数](#位置和刻度)、[各面板的范围和图例](#分面和图例)，最后量[文字和画幅](#主题与输出尺寸)。
[组图中的范围和排版](../DESIGN.md#组图中的范围和排版)说明哪些位置由图稿计算。图中坐标以逻辑像素表示，纵坐标向上。

## 位置和刻度

沿[图形选项](../../crates/helixlang-syntax/src/syntax/parse/graphic/options.rs)、[图表编译](../../crates/helixlang-engine/src/compile/emit/chart.rs)、扁平图元和写出端逐段核对。`options` 只表达已有的值。自动范围要等全部系列和端点已知后才能决定。
[数值轴与取点](../INTEGRATIONS.md#数值轴与取点)要求调用方把需要的读数传给 `axis`，或给出固定范围。`frame` 将位置函数和图表放在一份记录里。改变范围时要重建这份记录。

[坐标轴测试](../../tests/chart_axes.rs)用交换过的两角 (220,140) 和 (20,40) 确定绘图区。对数横轴从 0.25 到 4，0.25、0.5、1、2、4 五处刻度的横坐标为 20、70、120、170、220。把中间标签换成 Ref，位置不变。另作以下检查。

- 用同一份轴分别画带系列的图和仅含轴的图，刻度位置一致。删掉 `axes_only=true` 和全部系列后应报错，避免空分组产生一张看似完整的图。
- 单个数、常数列、很大的线性读数和很小的对数读数分别比较自动范围和 `axis` 的 SVG。十的负 323 次幂写回浮点数后落到支持的指数范围之外，不能用这个结果生成显式下限。
- 对同一张折线图加圆点标注。交换两角、改变宽度，再同时放入平移、缩放、旋转的外层组，圆心和对应顶点仍相差不到 0.002 个逻辑像素。
- 查空的刻度表、界外位置、两项投影重合、相邻文字重叠和多行题名。用长的货币前缀和转成竖排的类别名比较两根轴的题名位置，改动只影响相应一侧。自动步长和显式刻度的区别见[刻度文字](../LESSONS.md#某个刻度没有文字)。
- [科学计数示例](../spec/chart.md#窄范围的科学计数与粗线图例)的绘图区宽 460。测试只画轴，宽度分别取 600 和 110，给横轴刻度加前缀 `X` 和后缀 `!`。宽图中 1000 至 1005 的六项都能分开，窄图中保留的文字仍用相同精度。另给 `decimals=1`，宽图的六项都写成 `X1.0e3!`。
- 用 `axes_only=true` 画宽 600 的[对数横轴](../spec/chart.md#对数轴)。先指定 2 至 8，再将范围改为 1 至 10 并给 `window=[2,8]`，两份 SVG 应逐字节相同。七个整数都有主刻度，4 的网格线在正中。再查另外两个区间，25 至 26 每隔 0.2 一个主刻度，0.18 至 0.22 每隔 0.01 一个。

## 分面和图例

[面板测试](../../tests/panels.rs)分别检查分格、取组、轴的选择和图例样本。绘图区宽高只受两角、列数、格数和间距影响。
五幅图排三列，第三列只有第一行有图，所以第 3、4、5 幅显示横轴的文字。让第三幅错误地隐藏文字，只检查最后一行的测试就不会发现。

| 输入或操作 | 检查结果 |
| --- | --- |
| 两个值分别为数值 2 和文本 `"2"`，另有两条完全相同的行 | 两个值分属不同面板，重复行都保留，组内不按横坐标重排 |
| 上图有 0、1，下图有 1、10，面板高 100 | 共享纵轴时，1 在各自底边以上 10 处。各自定轴时，1 分别在上图顶边和下图底边 |
| [上下图缺不同的类别](../spec/chart.md#分面中的类别与图例) | 上图只有 A、C，下图只有 B、C。三个类别的横坐标为 120、200、280。上图 200 处留空。另用横向条形核对首项靠上 |
| 样式按 B、A、C、D 排列，交换上下图 | 图例仍是 B、A、C，C 只画一次，D 缺席。把三个标签全改成相同文字仍有三行。样式键重复或缺少实际用到的键时报错 |

用[双城降雨](../charts/bar.md#跨面板保留同一城市的柱位)区分类别和组。两个面板都保留月份清单，下图缺少伦敦的全部观测。
两图共用[组序](../spec/chart.md#固定类别内的组序)时，柏林的柱宽和中心保持不变，伦敦的位置没有柱和标签。去掉轴和系列上的 `dodge` 后，下图的柱占据每月可用的全部宽度。

## 主题与输出尺寸

[主题测试](../../tests/themes.rs)先固定样本、绘图区与画幅，分别用纸张和屏幕样式编译。点的位置、系列顺序和标签内容一致，底色、字面和画笔随所选样式变化。
另将局部图表的 `face`、`width` 覆盖一次，再绘制未改动的图表。两份图表的网格线宽都为 0.25，轴宽分别为 2 和 1.5，折线宽均为 3。轴、网格和线段使用相同的线宽名称。
[两份主题示例](../spec/chart.md#图表的字体和线宽)各自占一页。画幅固定时用实际字宽检查题名和右侧图例，留在纸边之外的文字会被裁掉。

[印刷尺寸](../INTEGRATIONS.md#局部栅格化与印刷尺寸)按 60 个逻辑像素一厘米换算。钻石价格图 900 × 420 的画幅写为 425.197 × 198.425 PDF 点，即 150 × 70 毫米。两倍 PNG 为 1,800 × 840 像素。核对纸张尺寸时量 PDF 的页面框，核对内容范围时去掉第一个整页矩形，单独量其余图元。

## 八份图稿的独立读数

每篇有两份图稿。[整图测试](../../tests/plot_examples.rs)从图元读出位置与数值，和独立计算的结果比较。
整图的求值工作量见[拟合与诊断图的验收](large-data-graphics.md#统计拟合与诊断图的验收)。

| 文章 | 核对的读数 |
| --- | --- |
| [回归](../charts/regression.md) | 横坐标 3.5 的均值区间约为 [4.319, 6.681]，单次预测区间约为 [2.375, 8.625]。切换为分组图后，原组的均值区间边界不变 |
| [局部平滑](../charts/loess.md) | 第 7 处两个窗口的估计值为 3.469535、5.155711。改按组拟合后，第一组 49 个位置与原曲线一致 |
| [诊断](../charts/diagnostics.md) | 第 3 行的拟合值约 4.771429，残差约 −1.771429。编号 3 的文字框下缘高于横轴 |
| [生存曲线](../charts/survival.md) | 七列人数的横坐标为 80 到 440，间隔 60，与月份刻度一致。查删失短线，以及第二组降至零的位置 |

## 五份组图

[分面与组图](../charts/panels.md)给出完整入口和 R 复算程序。下面按图名列出 HelixExpr 0.2.3 下 `--profile` 的 `charged`。带表的图稿用 `--data` 读表。[论文图 10 和图 16](../design/19-layered-graphics.md#论文图和分面复核)分别对应前两幅。图 10 的原始抽样行未知，只比较计算顺序和几何关系。图 16 采用完整频数表。

| 图名 | 工作量 | 检查点 |
| --- | ---: | --- |
| `diamond-price` | 624,308 | 左右各 1,000 个点，从左侧圆心反算数据，再逐点与右侧对数位置比较。拟合线两端为 0.23 和 3.65 克拉，预测值约为 405.07 和 40,041.00 美元 |
| `diamond-clarity` | 50,632 | 八类合计 53,940。每类比较柱高、扇形半径、起止角和填色。半径单位为每 100 行一个逻辑像素，角宽一律为 45° |
| `anscombe` | 56,969 | 四条拟合线的八个端点分别和 R 的结果比较。共 44 个点，第三组有 (13,12.74)，第四组恰有十个点的横坐标是 8 |
| `barley-sites` | 127,067 | 六个地点各有十对样本。右侧按年份只列两项。Morris 的十对中每一对的 1932 年产量都更高，其余五地的平均产量都下降 |
| `measured-panels` | 1,798 | 两个绘图区均为 180 × 92，第二幅左侧留足长刻度的宽度。两幅图的外框相距 12，按两倍采样输出 953 × 259 像素 |

## 工作量和规模

在仓库根目录运行 `mkdir -p out/panels` 和 `cargo build --release --locked --bin hxs`。以下实测使用 Linux x86_64、HelixExpr 0.2.2 和内置字体。
`--profile` 报告的 `charged` 只计表达式求值。读表、布局和写出的耗时与峰值内存另测。

### 风险集人数

把下列入口存为 `out/panels/risk.hxs`。这里让查询时刻与随访时刻一一对应，另在[生存测试](../../crates/helixlang-engine/tests/survival.rs)中核对空查询、零时刻、同刻事件和删失、两次记录之间及末次记录之后的人数。

```hxs
import("plot.hxs") as @plot;
range(0,1024) as @times;
@plot:stat:km(map(@times,t=>[@t,@t%2])) as @rows;
@plot:stat:risk(@rows,@times) as @risks;
[count(@risks),sum(@risks),first(@risks),last(@risks)]
```

对照图稿另存为 `out/panels/scan.hxs`。只把计算 `@risks` 的一行改成下面的表达式，每个时刻都筛一遍表。

```hxs
map(@times,t => count(filter(@rows,r => @r:time >= @t))) as @risks;
```

这个计数只适用于本例。每个时刻恰有一个人结束随访，`km` 返回的每行对应一个人。同一时刻有多条随访记录时，`km` 把它们合为一行，此时应核对该行的 `risk` 字段。
将两个文件中的 `1024` 换成下表中的行数。为量得完整开销，逐次筛选的对照单独指定一亿单位。两列都包含计算生存曲线的费用。

```console
$ target/release/hxs out/panels/scan.hxs --work-limit 100000000 --profile
$ target/release/hxs out/panels/risk.hxs --work-limit 1000000 --profile
```

| 行数和查询数 | 逐次筛选 | `stat:risk` | 两份图稿的返回值 |
| ---: | ---: | ---: | --- |
| 128 | 309,307 | 67,070 | `[128,8256,128,1]` |
| 256 | 1,144,187 | 118,910 | `[256,32896,256,1]` |
| 512 | 4,435,963 | 222,590 | `[512,131328,512,1]` |
| 1,024 | 17,507,579 | 429,950 | `[1024,524800,1024,1]` |

最后一组逐次筛选访问 `time` 字段 1,048,576 次。
[人数查询函数](../../crates/helixlang-syntax/library/stat/survival.hxs)先放查询记录再放随访记录，按时间稳定排序后反向扫描。相同时刻先访问随访记录，因而查询取到该时刻刚开始时的人数。在最晚一条记录之后，初始人数是零。
随访记录有 N 条、查询有 T 个时，排序的输入长度为 N + T，排序后只扫一遍。观察到的计量值包含求值器对内置排序的收费，不能把次数表直接当作比较次数。

要单独量字段检查的开销，把 `crates/helixlang-syntax/library/stat/survival.hxs` 复制到入口旁，改用 `import("./survival.hxs") as @plot;`，
将 `@plot:stat:km` 和 `@plot:stat:risk` 分别改为 `@plot:km` 和 `@plot:risk`。
取 1,024 行时，先用 `all` 检查每行七个键值对的形状，再取 `time` 和 `risk`，共扣 415,190 个单位。
若在 `reduce` 的每一步检查一个键值对并更新 `[time,risk]`，返回值相同，扣费增至 563,701。两次都只导入这一个文件。

### 增加行数和面板数

把下列入口存为 `out/panels/facets.hxs`，运行 `target/release/hxs out/panels/facets.hxs --work-limit 1000000 --profile -o out/panels/facets.svg`。
先固定组数增加行数，再固定行数增加组数。行数是 `range` 的第二项，取余和整除都用同一个组数。两轴的上限用 100 与每组行数中的较大者。

```hxs
import("plot.hxs") as @plot;
map(range(0,8192),i=>[["p",@i%32],["x",floor(@i/32)],["y",@i%100]]) as @rows;
options(min=0,max=256) as @axis;
@plot:facet:wrap(@rows,"p",[0,0],[1020,600],8,[20,25]) as @cells;
@plot:facet:shared as @shared;
each @cells as @c {
    draw @shared(@c,@axis,@axis) | line(data=@c:rows,x="x",y="y");
}
count(@cells)
```

| 行数 | 面板数 | 每组行数 | 工作量 |
| ---: | ---: | ---: | ---: |
| 512 | 8 | 64 | 77,774 |
| 1,024 | 8 | 128 | 132,558 |
| 2,048 | 8 | 256 | 242,126 |
| 2,048 | 16 | 128 | 249,718 |
| 2,048 | 32 | 64 | 264,902 |
| 4,096 | 32 | 128 | 484,038 |
| 8,192 | 32 | 256 | 922,310 |

最后一组在 `collect_by` 中取分面字段 8,192 次，组装折线 32 次。检查图元应有 32 条各含 256 个顶点的折线。
若换成对每一格筛一次原表，先用 `visits` 查取分面字段的次数。其他列数、更多系列或不同的标注需要按实图另测。

一幅图共用大表时另查[数值表按系列取列](../INTEGRATIONS.md#分组绘制数值表)、[百万点的写出与查看](large-data-graphics.md#百万点写出与查看)和[百万位点](large-data-graphics.md#百万位点)。

## 跨格式核对

在仓库根目录执行 `cargo build --release --locked --bin hxs`。
核对[多变量与关系图](large-data-graphics.md#多变量与关系图的工作量)的 22 份图稿、[科研图](large-data-graphics.md#科研图的工作量)的 17 份、[拟合与诊断](large-data-graphics.md#统计拟合与诊断图的验收)的 16 份，另加[五份组图](#五份组图)和图表分册的四张图。
下面的程序从画廊使用的同一批入口提取代码和表，临时目录里只放可执行文件、图稿、数据和输出。核对 `plot.hxs` 的离线导入和各格式的读数。运行时不需要 `ref/`。
系统命令 `pdfinfo` 和 `pdftotext` 用于检查 PDF。`TemporaryDirectory` 在检查结束后清理输出。

```bash
PYTHONPATH=tools python3 - <<'PY'
from collections import Counter
from math import ceil
from pathlib import Path
from tempfile import TemporaryDirectory
from xml.etree import ElementTree
import hashlib, re, shutil, struct, subprocess
from figures import goldens
from gallery import build

baseline = goldens()

pages, _, problems = build("docs")
assert not problems, problems
topics = {"parallel", "stages", "micro", "stocks", "vectors", "contours", "sets", "flows",
          "forest", "paired", "swarm", "ridges", "volcano", "manhattan", "quantiles", "matrix",
          "regression", "loess", "diagnostics", "joint", "hexbin", "raincloud", "agreement",
          "survival", "panels"}
examples = {"axis-overlay", "panel-keys", "chart-themes", "screen-chart"}
cases = [f for p in pages for f in p["figs"]
         if p["slug"] in topics or (p["slug"] == "chart" and f["label"] in examples)]
assert len(cases) == 64

def characters(text):
    return Counter(c for c in text if not c.isspace())

for f in cases:
    name = f["label"]
    with TemporaryDirectory() as folder:
        root = Path(folder)
        exe = shutil.copy("target/release/hxs", root)
        (root / "main.hxs").write_text(f["code"] + "\n", encoding="utf-8")
        cmd = [exe, "main.hxs", "--work-limit", "1000000"]
        for key, table in f.get("data", {}).get("tables", {}).items():
            (root / (key + ".tsv")).write_text(table, encoding="utf-8")
            cmd += ["--data", key + ".tsv"]
        for ext in ("svg", "html", "png", "pdf"):
            result = subprocess.run(cmd + ["--profile", "-o", "out." + ext],
                                    cwd=root, capture_output=True, text=True, check=True)
        print(name, re.search(r"charged=(\d+)", result.stderr)[1])
        raw = (root / "out.svg").read_bytes()
        key = (f["section"].split("#")[0], name)
        assert hashlib.sha256(raw).hexdigest() == baseline[key][2], name
        svg = raw.decode("utf-8").strip()
        assert svg in (root / "out.html").read_text(), name
        tree = ElementTree.fromstring(svg)
        w, h = (float(tree.attrib[k]) for k in ("width", "height"))
        assert struct.unpack(">II", (root / "out.png").read_bytes()[16:24]) == (ceil(w*2), ceil(h*2)), name
        pdf = root / "out.pdf"
        info = subprocess.check_output(["pdfinfo", pdf], text=True)
        assert re.search(r"Pages:\s+1\b", info), name
        labels = tree.iter("{http://www.w3.org/2000/svg}text")
        shown = "".join(part for label in labels for part in label.itertext())
        extracted = subprocess.check_output(["pdftotext", "-layout", pdf, "-"], text=True)
        assert bool(shown.strip()) == (name != "vector-vortex"), name
        assert characters(shown) == characters(extracted), name
        pts = re.search(r"Page size:\s+([.\d]+) x ([.\d]+) pts", info)
        for actual, pixels in zip(map(float, pts.groups()), (w, h)):
            assert abs(actual - pixels * 72 / 152.4) < 0.01, name
        for cols, rows in [(80,24), (120,50), (240,150)]:
            r = subprocess.run(cmd + ["--terminal", "--cols", str(cols), "--rows", str(rows)],
                               cwd=root, capture_output=True, text=True)
            if cols == 80 and name in {"diamond-clarity", "barley-sites"}:
                assert r.returncode and "Terminal label collision" in r.stderr, name
            else:
                assert r.returncode == 0 and r.stdout.strip(), (name, cols, r.stderr)
PY
```

核对 PDF 文字时逐字统计非空白字符的出现次数。没有文字的[旋转场](large-data-graphics.md#多变量与关系图的工作量)另查像素。
终端 120 × 50 和 240 × 150 都能显示。80 × 24 时净度图和六地大麦图分别在第 44 和 32 号图元报告文字碰撞。主题底色与图表题名另见[终端测试](../../tests/terminal.rs)。纵排方向和宽字符占位由 `helixdraw-render` 的 `tests/terminal.rs` 核对。

### 画廊和浏览器

```console
$ cargo test --locked --test chart_axes --test panels --test themes --test plot_examples
$ cargo test --locked --test survival --test lines_library --test terminal --test topics
```

[画廊测试](../../tools/test_gallery.py)核对图表分册和五份组图的次序。图表分册第 2 至 4 幅依次是对数误差带、分组柱和正弦曲线。
按[站点构建步骤](gallery.md#构建与核对)启动本地服务。自动启动浏览器可参考[工作线程检查](../../tools/check_worker_memory.py)。

1. 从打包后的画廊读取上述 64 项，传入每一项的程序和表。Firefox 和 Edge 各用一个工作线程，开启来源追踪，连续编译每幅图两次。每次都按完整的 `plain_svg` 计算 SHA-256，与[插图清单](figures.md#更新页面和画廊)中的摘要比较。
2. 将图放进页面，逐个读取文字的 `getBBox()`。用根 SVG 的 `getScreenCTM().inverse()` 左乘每段文字的 `getScreenCTM()`，变换字框的四个角。纵轴题名已经旋转，不能直接比较局部字框。
3. 在画框坐标中，检查字框越界是否超过 0.1 个逻辑像素，任意两段文字在横纵两个方向的交叠是否都超过 0.5 个逻辑像素。Firefox 161 和 Edge 149 的基线各有 856 个字框，均未超出阈值。点与文字的相对位置、区域填色和标记方向仍要看整幅图。

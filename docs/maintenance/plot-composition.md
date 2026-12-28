# 绘图库审核与组图验收

核对一份组图时，先查参加统计的行，再查各条轴的范围、刻度与图中读数，最后量文字和输出画幅。本次以 HelixLang `a9b74cd8` 为改写前的基线。加入组图后的版本为 `5293cf20`，随后统一了[绘图标准库的入口](hxs-libraries.md#开发版图稿迁移)。三个版本均用 HelixExpr 0.2.2、内置字体、Linux x86_64 和发行配置。下文的坐标以逻辑像素表示，纵坐标向上。

| 要查的内容 | 复查入口 |
| --- | --- |
| P0 图稿、库与宿主的分工 | [原有绘图库](#原有绘图库)、[图稿的写法](../HXS-STYLE.md)、[编译器的分工](../DESIGN.md#组图中的范围和排版) |
| P1 数值轴、刻度与标注 | [位置和刻度](#位置和刻度)、[改写八份图稿](#改写八份图稿) |
| P2 分面、共享范围和图例 | [分面和图例](#分面和图例)、[增加行数和面板数](#增加行数和面板数) |
| P3 样式与画幅 | [主题与输出尺寸](#主题与输出尺寸)、[跨格式核对](#跨格式核对) |
| P4 论文图和数据复算 | [四份组图](#四份组图)、[原图和参考实现](../design/19-layered-graphics.md#论文图和分面复核) |

## 原有绘图库

统计 `docs/topics/*.md` 中和插图配对的 `hxs` 块，排除索引里的示范。逐块检查字面写法，一幅图在同一列中只计一次。各列可以重叠。
例如从 `frame` 取出 `@f:chart` 的代码不含 `chart(`，仍会生成原生图表。`each` 内画文字的项还包括扇区名称和数据标注，须读图确定哪些是坐标轴的标签。

| 版本 | 文章 | 图稿 | 非空行 | `chart(` | `import(` | `ticks=` | 六位十六进制颜色 | `each` 内的 `draw text(` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 改写前 | 40 | 215 | 3,821 | 86 | 140 | 68 | 178 | 145 |
| 加入组图后 | 41 | 219 | 3,864 | 92 | 144 | 80 | 173 | 144 |
| 统一入口后 | 41 | 219 | 3,846 | 92 | 144 | 80 | 173 | 144 |

在仓库根目录运行下列程序。用 `git ls-tree` 和 `git show` 读取基线，不切换工作目录。`each` 一项只查到第一个闭合大括号，用来定位需要复读的例子。

```bash
PYTHONPATH=docs/gallery/tools python3 - <<'PY'
import re, subprocess
from pathlib import Path
from gallery import example_blocks

for rev in ("a9b74cd8", "5293cf20", None):
    def git(*args):
        return subprocess.check_output(["git", *args], text=True)
    def files(folder, suffix):
        names = (git("ls-tree", "-r", "--name-only", rev, folder).splitlines()
                 if rev else Path(folder).iterdir())
        return [Path(p) for p in names
                if Path(p).parent == Path(folder) and Path(p).suffix == suffix]

    paths = [p for p in files("docs/topics", ".md") if p.stem != "README"]
    code = []
    for p in paths:
        text = git("show", f"{rev}:{p}") if rev else p.read_text(encoding="utf-8")
        code.extend(m[1] for m in example_blocks(text, require_figures=True))
    patterns = [r"\bchart\(", r"import\(", r"\bticks=", r"#[0-9a-fA-F]{6}",
                r"\beach\b[^{]*\{[^}]*\bdraw text\("]
    print(rev, len(paths), len(code), sum(bool(l.strip()) for s in code for l in s.splitlines()),
          *(sum(bool(re.search(rx, s)) for s in code) for rx in patterns))
    used = {m for s in code for m in re.findall(r"""import\(["']([^"']+)["']\)""", s)}
    libs = {p.name for p in files("library", ".hxs")}
    print(len(libs), sorted(libs - used))
PY
```

这里按 `library/` 根目录计公开入口。三个版本依次有 29、31、1 个入口，每个入口都有数据案例直接导入。对照[内置库注册](../../src/syntax/parse/imports.rs)、各库最后的导出记录、案例中实际调用的参数和测试中的错例。下表保留 `a9b74cd8` 至 `5293cf20` 的审核记录，文件名和字段均用当时的写法。不同库里的长度可能分别以数据单位、逻辑像素、半径或直径表示，合并前要把数值代入同一幅图。

| 库 | 审核和处理 |
| --- | --- |
| `table`、`groups`、`marks` | 按列名建表、取组、构造样本。新面板的图例沿用 `groups:split` 的文本键和样式顺序。分面字段还可用数值，不先转成文本 |
| `scales`、`ranges`、`stocks`、`micro`、`parallel`、`matrix` | 显式数值轴的位置归到 `scales`。金融高低端点、反向排列的轴、常数列居中和相关矩阵的成对读数仍按各库原有规则计算 |
| `lines`、`signals` | 两者都按高度稳定排序，再从两端排开文字并恢复原序。统一使用 `lines:spread`，保留各自的参数顺序和空值规则。见[两个大数的反例](../LESSONS.md#文字给了间距仍叠在一起) |
| `areas`、`bins`、`distributions`、`quantiles`、`regression`、`agreement` | 分箱、分位数与预测值的行数可以不同于原始行数。先算各列，再交给系列。区间带的两条边界都要参加定轴 |
| `points`、`raincloud`、`ridges`、`hexbin`、`contours`、`vectors` | 碰撞直径、半箱宽、峰高、场的采样格和风羽方向各有含义。共用绘图区时保留各自的测量和几何计算 |
| `survival` | 一次查询扫描一次随访表，查询数增加时超限。改为把两组时间一起排序并扫描，见[风险集人数](#风险集人数) |
| `radial`、`sectors`、`stages`、`sets`、`flows` | 极坐标、集合和流程图继续使用各自的局部坐标和端口次序。图稿可以在外层分格和放置图例 |

## 位置和刻度

沿[图形选项](../../src/syntax/parse/graphic/options.rs)、[图表编译](../../src/compile/emit/chart.rs)、扁平图元和写出端逐段核对。`options` 只表达已有的值。自动范围要等全部系列和端点已知后才能决定。
[数值轴与取点](../INTEGRATIONS.md#数值轴与取点)要求调用方把需要的读数传给 `axis`，或给出固定范围。`frame` 将位置函数和图表放在一份记录里。改变范围时要重建这份记录。

[坐标轴测试](../../tests/chart_axes.rs)用交换过的两角 (220,140) 和 (20,40) 确定绘图区。对数横轴从 0.25 到 4，0.25、0.5、1、2、4 五处刻度的横坐标为 20、70、120、170、220。把中间标签换成 Ref，位置不变。另作以下检查。

- 用同一份轴分别画带系列的图和仅含轴的图，刻度位置一致。删掉 `axes_only=true` 和全部系列后应报错，避免空分组产生一张看似完整的图。
- 单个数、常数列、很大的线性读数和很小的对数读数分别比较自动范围和 `axis` 的 SVG。十的负 323 次幂写回浮点数后落到支持的指数范围之外，不能用这个结果生成显式下限。
- 对同一张折线图加圆点标注。交换两角、改变宽度，再同时放入平移、缩放、旋转的外层组，圆心和对应顶点仍相差不到 0.002 个逻辑像素。
- 查空的刻度表、界外位置、两项投影重合、相邻文字重叠和多行题名。用长的货币前缀和转成竖排的类别名比较两根轴的题名位置，改动只影响相应一侧。自动步长和显式刻度的区别见[刻度文字](../LESSONS.md#某个刻度没有文字)。

## 分面和图例

[面板测试](../../tests/panels.rs)分别检查分格、取组、轴的选择和图例样本。绘图区宽高只受两角、列数、格数和间距影响。
五幅图排三列，第三列只有第一行有图，所以第 3、4、5 幅显示横轴的文字。让第三幅错误地隐藏文字，只检查最后一行的测试就不会发现。

| 输入或操作 | 检查结果 |
| --- | --- |
| 两个值分别为数值 2 和文本 `"2"`，另有两条完全相同的行 | 两个值分属不同面板，重复行都保留，组内不按横坐标重排 |
| 上图有 0、1，下图有 1、10，面板高 100 | 共享纵轴时，1 在各自底边以上 10 处。各自定轴时，1 分别在上图顶边和下图底边 |
| [上下图缺不同的类别](../spec/chart.md#分面中的类别与图例) | 上图只有 A、C，下图只有 B、C。三个类别的横坐标为 120、200、280。上图 200 处留空。另用横向条形核对首项靠上 |
| 样式按 B、A、C、D 排列，交换上下图 | 图例仍是 B、A、C，C 只画一次，D 缺席。把三个标签全改成相同文字仍有三行。样式键重复或缺少实际用到的键时报错 |

固定类别清单只规定每个类别的位置。若某个面板少一条完整的并排系列，该面板仍按实际系列数分配柱宽。见[柱状图的复核条件](../ROADMAP.md#柱状图的复核条件)。

## 主题与输出尺寸

[主题测试](../../tests/themes.rs)先固定样本、绘图区与画幅，分别用纸张和屏幕样式编译。点的位置、系列顺序和标签内容一致，底色、字面和画笔随所选样式变化。
另将局部图表的 `face`、`width` 覆盖一次，再绘制未改动的图表。两份图表的网格线宽都为 0.25，轴宽分别为 2 和 1.5，折线宽均为 3。轴、网格和线段使用相同的线宽名称。
[两份主题示例](../spec/chart.md#图表的字体和线宽)各自占一页。画幅固定时用实际字宽检查题名和右侧图例，留在纸边之外的文字会被裁掉。

[印刷尺寸](../INTEGRATIONS.md#局部栅格化与印刷尺寸)按 60 个逻辑像素一厘米换算。钻石价格图 900 × 420 的画幅写为 425.197 × 198.425 PDF 点，即 150 × 70 毫米。两倍 PNG 为 1,800 × 840 像素。核对纸张尺寸时量 PDF 的页面框，核对内容范围时去掉第一个整页矩形，单独量其余图元。

## 改写八份图稿

以下比较 `a9b74cd8` 和 `5293cf20`。按每篇两份 `hxs` 块计算非空行，含导入、页面设置和图内短表。图稿从 206 行缩到 150 行，减少 56 行。工作量另用 `--profile` 读取，不能用行数估计。带取点函数的短图要增加范围检查和函数调用，整图费用见[拟合与诊断图的验收](large-data-graphics.md#统计拟合与诊断图的验收)。

| 文章 | 原行数 | 加入组图后 | [从图元核对的读数](../../tests/plot_examples.rs) |
| --- | ---: | ---: | --- |
| [回归](../topics/regression.md) | 53 | 33 | 横坐标 3.5 的均值区间约为 [4.319, 6.681]，单次预测区间约为 [2.375, 8.625]。切换为分组图后，原组的均值区间边界不变 |
| [局部平滑](../topics/loess.md) | 45 | 31 | 第 7 处两个窗口的估计值为 3.469535、5.155711。改按组拟合后，第一组 49 个位置与原曲线一致 |
| [诊断](../topics/diagnostics.md) | 49 | 38 | 第 3 行的拟合值约 4.771429，残差约 −1.771429。编号 3 的文字框下缘高于横轴 |
| [生存曲线](../topics/survival.md) | 59 | 48 | 七列人数的横坐标为 80 到 440，间隔 60，与月份刻度一致。查删失短线，以及第二组降至零的位置 |

## 四份组图

[案例页](../topics/panels.md)给出完整入口和 R 复算程序。下面按图名列出 `--profile` 的 `charged`。带表的图稿用 `--data` 读表。图 10 的原始抽样行未知，所以只比较计算顺序和几何关系。图 16 的输入来自完整频数表。

| 图名 | 工作量 | 检查点 |
| --- | ---: | --- |
| `diamond-price` | 631,405 | 左右各 1,000 个点，从左侧圆心反算数据，再逐点与右侧对数位置比较。拟合线两端为 0.23 和 3.65 克拉，预测值约为 405.07 和 40,041.00 美元 |
| `diamond-clarity` | 51,850 | 八类合计 53,940。每类比较柱高、扇形半径、起止角和填色。半径单位为每 100 行一个逻辑像素，角宽一律为 45° |
| `anscombe` | 55,167 | 四条拟合线的八个端点分别和 R 的结果比较。共 44 个点，第三组有 (13,12.74)，第四组恰有十个点的横坐标是 8 |
| `barley-sites` | 125,611 | 六个地点各有十对样本。右侧按年份只列两项。Morris 的十对中每一对的 1932 年产量都更高，其余五地的平均产量都下降 |

## 工作量和规模

先运行 `cargo build --release --locked --bin hxs`。下列程序从仓库根目录运行。`charged` 衡量 HXS 表达式求值，不能据此推算读表、布局和写出所需的时间或内存。
复测旧版时，把 `a9b74cd8` 的源码解到空的临时目录，使用该版本 `Cargo.lock` 对应的依赖。从仓库根目录运行 Cargo 时，`.cargo/config.toml` 会共用构建目录。给旧版单独指定 `--target-dir`，保留两份同名的程序。

```bash
mkdir -p out/panels/base
git archive a9b74cd8 | tar -xf - -C out/panels/base
cargo build --locked --release --bin hxs --manifest-path out/panels/base/Cargo.toml \
    --target-dir out/panels/base/target
```

### 风险集人数

把下列入口存为 `out/panels/risk.hxs`。这里让查询时刻与随访时刻一一对应，另在[生存测试](../../tests/survival.rs)中核对空查询、零时刻、同刻事件和删失、两次记录之间及末次记录之后的人数。

```hxs
import("plot.hxs") as @plot;
range(0,1024) as @times;
@plot:stat:km(map(@times,t=>[@t,@t%2])) as @rows;
@plot:stat:risk(@rows,@times) as @risks;
[count(@risks),sum(@risks),first(@risks),last(@risks)]
```

```bash
sed 's/"plot.hxs"/"survival.hxs"/; s/@plot:stat:/@plot:/g' out/panels/risk.hxs > out/panels/base-risk.hxs
out/panels/base/target/release/hxs out/panels/base-risk.hxs --work-limit 100000000 --profile
target/release/hxs out/panels/risk.hxs --work-limit 1000000 --profile
```

旧版用原来的库名和字段，临时提高单次上限以便算完。现行版沿用网页额度。把 `1024` 改成下表中的行数，记录两次的总工作量。每次都含求生存曲线的费用。

| 行数和查询数 | `a9b74cd8` | 现行版 | 返回值 |
| ---: | ---: | ---: | --- |
| 128 | 298,382 | 53,123 | `[128,8256,128,1]` |
| 256 | 1,137,038 | 92,995 | `[256,32896,256,1]` |
| 512 | 4,436,366 | 172,739 | `[512,131328,512,1]` |
| 1,024 | 17,523,086 | 332,227 | `[1024,524800,1024,1]` |

旧版对每个查询筛一次表，最后一组访问 `time` 字段 1,048,576 次。
[现行实现](../../library/stat/survival.hxs)先放查询记录再放随访记录，按时间稳定排序后反向扫描。相同时刻先访问随访记录，因而查询取到该时刻刚开始时的人数。在最晚一条记录之后，初始人数是零。
随访记录有 N 条、查询有 T 个时，排序的输入长度为 N + T，排序后只扫一遍。观察到的计量值包含求值器对内置排序的收费，不能把次数表直接当作比较次数。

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
| 512 | 8 | 64 | 75,802 |
| 1,024 | 8 | 128 | 130,586 |
| 2,048 | 8 | 256 | 240,154 |
| 2,048 | 16 | 128 | 247,746 |
| 2,048 | 32 | 64 | 262,930 |
| 4,096 | 32 | 128 | 482,066 |
| 8,192 | 32 | 256 | 920,338 |

最后一组在 `collect_by` 中取分面字段 8,192 次，组装折线 32 次。检查图元应有 32 条各含 256 个顶点的折线。
若换成对每一格筛一次原表，先用 `visits` 查取分面字段的次数。其他列数、更多系列或不同的标注需要按实图另测。

### 百万点写出

数值散点只通过 `--columns` 传给一条系列。用下列程序生成 1,000 × 1,000 个点，分别记录三次从读表到写完 SVG 的用时和峰值常驻内存。制表和文件比较另计。磁盘须能容纳两份 SVG。

```bash
awk 'BEGIN {
    print "x\ty"
    for(i=0;i<1000000;i++) printf "%d\t%d\n",i%1000,int(i/1000)
}' > out/panels/samples.tsv
echo 'draw chart([0,0],[1000,1000]) | scatter(data=@samples,x="x",y="y");' > out/panels/million.hxs
for phase in before after; do
    exe=target/release/hxs
    if test "$phase" = before; then exe=out/panels/base/$exe; fi
    for trial in 1 2 3; do
        /usr/bin/time -f "%e %M" "$exe" out/panels/million.hxs --profile \
            --columns out/panels/samples.tsv -o "out/panels/$phase.svg"
    done
done
cmp out/panels/before.svg out/panels/after.svg
```

| 版本 | 用时中位数（秒） | 峰值常驻内存中位数（KiB） | 工作量 | 图元数 |
| --- | ---: | ---: | ---: | ---: |
| 改写前 | 3.08 | 277,512 | 145 | 23 |
| 改写后 | 3.13 | 277,032 | 145 | 23 |

两份 SVG 各 236,074,976 字节，逐字节相同。23 个图元里有一项是整批圆点，文件中仍要逐点写出。以上对照只能说明本机这组输入的结果。百万点的分组和带颜色的位点另见[数值表](../INTEGRATIONS.md#分组绘制数值表)和[百万位点](large-data-graphics.md#百万位点)。

## 跨格式核对

共用四篇改写后的统计案例、四份组图和图表分册新增的四张图。下面的程序从画廊使用的同一批入口提取代码和表，临时目录里只放可执行文件、图稿、数据和输出。核对 `plot.hxs` 的离线导入和各格式的读数。运行时不需要 `ref/`。
系统命令 `pdfinfo` 和 `pdftotext` 用于检查 PDF。`TemporaryDirectory` 在检查结束后清理输出。

```bash
PYTHONPATH=docs/gallery/tools python3 - <<'PY'
from pathlib import Path
from tempfile import TemporaryDirectory
from xml.etree import ElementTree
import re, shutil, struct, subprocess
from gallery import build

pages, _, problems = build("docs/topics")
assert not problems, problems
topics = {"regression", "loess", "diagnostics", "survival", "panels"}
examples = {"axis-overlay", "panel-keys", "chart-themes", "screen-chart"}
cases = [f for p in pages for f in p["figs"]
         if p["slug"] in topics or (p["slug"] == "chart" and f["label"] in examples)]
assert len(cases) == 16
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
        svg = (root / "out.svg").read_text().strip()
        assert svg == f["svg"] and svg in (root / "out.html").read_text(), name
        attrs = ElementTree.fromstring(svg).attrib
        w, h = (int(attrs[k]) for k in ("width", "height"))
        assert struct.unpack(">II", (root / "out.png").read_bytes()[16:24]) == (w*2, h*2), name
        pdf = root / "out.pdf"
        info = subprocess.check_output(["pdfinfo", pdf], text=True)
        assert re.search(r"Pages:\s+1\b", info) and subprocess.check_output(["pdftotext", pdf, "-"]).strip()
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

16 份入口的 SVG 均与页面一致，HTML 中的图相同。终端 120 × 50 和 240 × 150 都能显示。80 × 24 时净度图和六地大麦图分别在第 44 和 32 号图元报告文字碰撞。保留这个错误可以发现终端上两个标签落到同一格的情况。纵轴题名的方向、宽字符占位和整页底色另见[终端测试](../../tests/terminal.rs)。

### 画廊和浏览器

新增示例只追加到同页已有示例之后。与 `b0abc85a` 中的图名逐一比较，原有 232 个画廊编号仍对应同一幅图。图表分册第 2、3、4 幅依次是对数误差带、分组柱和正弦曲线。图表分册和本轮四份组图的次序由[画廊测试](../gallery/tools/test_gallery.py)核对。

```bash
cargo test --locked --test chart_axes --test panels --test themes --test plot_examples
cargo test --locked --test survival --test lines_library --test terminal --test topics
python3 -m unittest discover -s docs/gallery/tools -p 'test_*.py'
python3 skills/helixlang/maintain/extract.py --check
python3 tools/package_wasm.py
python3 docs/gallery/tools/gallery.py --check --out target/wasm-dist/pages/gallery/data.js
```

打包脚本只带上 Git 已跟踪的文档和数据。检查 `target/wasm-dist/pages/gallery` 中的 `data.js`、`play-worker.js` 和 `hxswasm.wasm`。浏览器和临时服务的启动方式可沿用[工作线程检查](../../tools/check_worker_memory.py)。

1. 从打包后的画廊读取上述 16 项，传入每一项的程序和表。Firefox 161、Edge 149 分别用同一个工作线程连续编译每幅图两次，每次都将 `plain_svg` 与原生 SVG 去掉首尾空白后比较。
2. 将图放进页面，逐个读取文字的 `getBBox()`。用根 SVG 的 `getScreenCTM().inverse()` 左乘每段文字的 `getScreenCTM()`，变换字框的四个角。纵轴题名已经旋转，不能直接比较局部字框。
3. 在画框坐标中，检查字框越界是否超过 0.1 个逻辑像素，任意两段文字在横纵两个方向的交叠是否都超过 0.5 个逻辑像素。两种浏览器均未检出超出这两个阈值的情况。点与文字的相对位置、区域填色和标记方向仍要看整幅图。

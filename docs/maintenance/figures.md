# 文档图例维护

手册、画廊和在线编辑器共用 Markdown 里的图稿。每幅图的源码只写一次，
[原生测试](../../tests/topics.rs)将编译得到的 SVG 写在代码块下方，画廊从同一处读入源码、表格和成图。

## 添加示例

按图例要说明的问题选择文章。新建文章时，在相应目录的 `README.md` 中链接同级的 `.md` 文件。
手册和画廊依照链接首次出现的次序排列文章。带图文章的文件主名在三个目录之间也要唯一。

| 说明的问题 | 放置位置 | 例子 |
| --- | --- | --- |
| 语法、选项和边界条件 | [规范分册](../spec/README.md) | [折线的插值](../spec/chart.md#折线的插值) |
| 一类图形的画法与读数 | [图形与画法](../charts/README.md) | [折线的观测与连接次序](../charts/line.md#观测与连接次序) |
| 数据来源、制表与结果核对 | [数据分析案例](../topics/README.md) | [缺行窗口](../topics/windows.md#缺失的二十七个起点) |

按[写作约定](../WRITING.md)指出图里可以核对的位置。图形指南和数据案例中的每段 `hxs` 都要配图，规范分册也可以写独立的代码示例。
带图的代码块后面成对写入 `fig` 和 `/fig` 注释，首次生成时两行之间留空。
下例中的 SVG 仅表示插入位置，本页只检查代码能否编译。

````text
```hxs
draw point([60, 60],"p", dot=true);
```

<!-- fig absolute -->
<svg …>…</svg>
<!-- /fig -->
````

画背景时可先画一个填满画面的矩形。演示[固定纸张大小](../spec/paths.md#固定纸张大小)时先指定画框，再画背景。
[读取当前画框](../spec/paths.md#读取当前画框)的示例省略背景，否则背景也计入已绘制的范围。

## 给图稿配表

只供一幅图使用的少量数据，优先像[任务时段](../charts/bar.md#同一行保留多个时段)那样[写进图稿](../spec/data.md#在图稿中写表)。
篇幅较长或多幅图共用的表保存在 TSV 中。[销量表](../charts/bar/sales.tsv)只有五行，[原值图和最小高度图](../charts/bar.md#按原值画柱)共用这五行。

- 一篇的所有图都读同一张表时，把同名 TSV 放在文章旁边，如 `composition.md` 和 [`composition.tsv`](../topics/composition.tsv)。
  省略 `data` 注释的图稿都会读入这张表，包括已经内嵌数据的图稿。
- 一篇有多张表，或只有部分图需要外部表时，把 TSV 放在与文章同名的目录里。只在需要读表的 `hxs` 代码块前一行写 `<!-- data 表名 -->`，中间不留空行。
  例如[双城降雨](../charts/bar.md#并排与堆叠)里的 `<!-- data rain -->` 只给紧接着的图稿读入 [`bar/rain.tsv`](../charts/bar/rain.tsv)，表名为 `@rain`。
- 复用同级另一篇文章的表时，在表名前加目录名和 `/`。[日价面积图](../charts/area.md#按日历间距填色)的 `<!-- data line/quotes -->`
  读入 [`line/quotes.tsv`](../charts/line/quotes.tsv)，表名仍为 `@quotes`。注释中的目录名和表名都以英文字母或下划线开头，其余字符还可以是数字。只允许一层目录。

在手册中核对图下的下载链接，再点「在线编译」重画。
[三种鸢尾并排](../charts/boxes.md#三种鸢尾并排)的五数写在图稿里，图下没有 TSV 链接，保存源码后可以单独运行。
[窗口分组统计与分布](../topics/groups.md#运行图稿)中，按信号比较的图读 `groups.tsv`，箱线图读 `boxes.tsv`，两幅直方图读 `histogram.tsv`。

## 预览与导出

`preview.py` 并排显示规范、图形指南和数据案例中的图。`--page` 取文件主名，`--only` 取图名。

```console
$ python3 tools/preview.py --page coordinates
$ python3 tools/preview.py --page bar --only monthly-pairs
$ python3 tools/preview.py --page groups --only boxes,histogram,histogram-series
$ python3 tools/preview.py --page coordinates --only foot,turned --cols 2
```

从 Markdown 逐张导出 PNG 或 PDF 见[从 SVG 生成预览](../INTEGRATIONS.md#从-svg-生成预览)。
直接用 `hxs` 写文件时，字体选择见[字体与缺字](../spec/output.md#字体与缺字)。

## 更新页面和画廊

图号用于[画廊和编辑器的链接](../INTEGRATIONS.md#地址与视图)，通常由文件主名和篇内带图示例的次序组成。
[样式、组与纸张](../spec/groups.md)使用 `scopes`，`groups` 留给[数据专题](../topics/groups.md)。
图名取自 `fig` 注释，在篇内唯一。独立代码块不占图号。新图追加在已有图例之后，避免改变已发布的图号。

[窗口 GC 分布](../topics/groups.md#合并两组后的分布)中的三幅图保留了 `boxes-01`、`histogram-01` 和 `histogram-02`。
[箱线图](../charts/boxes.md)从 `boxes-02` 开始，[直方图](../charts/histogram.md)从 `histogram-03` 开始。
[缺行窗口](../topics/windows.md#缺失的二十七个起点)和[共线区块](../topics/intervals.md#按区块编号配对)分别保留 `gaps-01` 和 `synt-01`。
跨篇移动图例时，在[提取脚本](../../tools/gallery.py)的 `MOVED_FIGURES` 里登记原文件主名、新文章和图名，用[画廊测试](../../tools/test_gallery.py)核对图号与图名的对应关系。

修改图稿后，先生成 SVG，再核对差异。只改说明文字时可跳过第一条命令。

```console
$ HXS_FILL=1 cargo test --locked --test topics
$ cargo test --locked --test topics
```

第一条命令只写回发生变化的 SVG。第二条命令重新编译每个示例，逐字节核对页面里的 SVG。
画廊数据在打包时自动生成。单独生成与检查见[画廊维护说明](gallery.md#重新生成数据从仓库根目录运行)。

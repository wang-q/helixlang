# 数据作图案例

每篇案例给出数据、图稿和生成的 SVG，说明数据取自哪里、怎样换算位置，以及图中的读数对应哪些行。
查绘图规则见[规范分册](../spec/README.md)，从空白文件开始画一张完整的图见[教程](../tutorials/README.md)。

## 按数据选图

| 手里的数据 | 要比较的量 | 案例 |
| --- | --- | --- |
| 连续或缺行的窗口 | 同一位置的折线高度与颜色、两段记录之间的空档 | [窗口与 GC 含量](windows.md) · [缺行窗口](gaps.md) |
| 同一批窗口的分组结果 | 每组的均值和条数、合并后的中位数与四分位数、各区间的频数与累计数 | [分组统计](groups.md) · [同一位置的两种信号](groups.md#同一位置的两种信号) · [箱线图](boxes.md) · [直方图](histogram.md) · [频数和累计阶梯](histogram.md#同一张箱表换三种画法) |
| 两个面板各缺不同端点的样本 | 共用横轴与纵轴范围、误差端点、跨面板标注 | [共享范围与标注](shared.md) · [全表背景点](shared.md#在两个面板重复全表的背景点) |
| 每个位置的碱基百分比 | 各碱基所占的比例、同一碱基在不同位置的变化 | [堆叠图与热图](composition.md) · [单色折线和散点](composition.md#用线型和点形区分四列) |
| 带方向的基因组区间 | 区间长度、包含关系、两条序列上的配对位置 | [基因区间与长度](intervals.md) · [共线区块](synt.md) |
| 按类别列出的读数、计数或起止值 | 各项大小、组内占比、正负累计、区间和面积 | [柱状图与条形图](bar.md) |

## 运行案例

[画廊](../gallery/README.md)的编辑器随图稿读入对应的表格。用命令行重画时，内嵌数据的图稿可以直接运行。
例如[瀑布图](bar.md#由本月增减量求两个端点)把逐月收支写在图稿里。将图上方的 `hxs` 代码块保存为 `waterfall.hxs`，运行 `hxs waterfall.hxs` 即可。

[缺行窗口](gaps.md)从外部表读数。将图稿保存为 `gaps.hxs`，在仓库根目录运行以下命令。
文件名 `gaps.tsv` 决定了图稿中的[表名](../spec/data.md#从表格读入的类型) `@gaps`。

```console
$ hxs gaps.hxs --data docs/topics/gaps.tsv -o out/gaps.svg
```

复现原始数据的筛选与统计时，按各篇的制表命令运行。命令假定用到的 `intspan`、`anchr` 或 `hnsm` 仓库与 HelixLang 位于同一父目录。
[分组统计](groups.md#生成数据表)还使用 `tva stats`。命令把结果写到 `out/`，用 `diff` 与本目录的表比较。

## 按画法查规范图例

- 用[坐标和步进](../spec/coordinates.md)放置点，用[节点和锚点](../spec/nodes.md)确定框与文字的位置。
- 用[路径](../spec/paths.md)连接或围住对象，设置[箭头和路径记号](../spec/arrows.md)。
- 从表格[逐行取点](../spec/data.md#用覆盖度图核对点数组)，在[共用的坐标轴](../spec/chart.md#表与列)上比较实测值与预测值。
- 给[分类树加注释列](../spec/tree.md#按属名对齐)，或把[三维坐标投影到纸面](../spec/projection.md#透视下的立方体)。

## 预览与导出

`preview.py` 并排显示规范和案例中的图。`--page` 取文件主名，`--only` 取图名。

```console
$ python3 tools/preview.py --page coordinates
$ python3 tools/preview.py --page intervals
$ python3 tools/preview.py --page coordinates --only foot,turned --cols 2
```

从 Markdown 逐张导出 PNG 或 PDF 见[从 SVG 生成预览](../INTEGRATIONS.md#从-svg-生成预览)。
直接用 `hxs` 写文件时，字体选择见[字体与缺字](../spec/output.md#字体与缺字)。

## 添加示例

说明一种写法及其边界时，把示例放在对应的[规范分册](../spec/README.md#规范目录)里。
说明怎样从特定数据得到图中的读数时，在本目录按主题组织案例，并在[案例表](#按数据选图)登记。
两处引用同一条规则时，案例链接到规范中的相应小节。

只供一幅图使用的少量数据，优先像[任务时段](bar.md#同一行保留多个时段)那样[写进图稿](../spec/data.md#在图稿中写表)，图稿前省略 `data` 注释。
篇幅较长或多幅图共用的表保存在 TSV 中。例如[销量表](bar/sales.tsv)只有五行，[原值图和最小高度图](bar.md#按原值画柱)共用这五行。

一篇中的所有图共用一张表时，把同名 TSV 放在文章旁边，例如 `gaps.md` 和 `gaps.tsv`。没有 `data` 注释的图稿都会读入这张表。
一篇用到多张表或只有部分图需要外部表时，把 TSV 放在与文章同名的目录里。在需要外部表的 `hxs` 代码块的前一行写 `<!-- data 表名 -->`，中间不留空行。
例如[柱状图](bar.md#并排与堆叠)里的 `<!-- data rain -->` 只给紧接着的图稿读入 [`bar/rain.tsv`](bar/rain.tsv)，表名为 `@rain`。
表名只写文件主名，以英文字母或下划线开头，其余字符还可以是数字。

按[写作约定](../WRITING.md)指出图里可以核对的位置。案例页的每段 `hxs` 都要配图，规范分册也可以写独立的代码示例。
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

## 更新页面和画廊

画廊按文件主名和带图示例的顺序编号。新图追加在本页已有图例之后，原有的画廊和编辑器链接就能继续使用。
独立代码块不占编号。两个目录中的带图页面共用这一套编号。

修改图稿后，先生成 SVG，再核对差异。只改说明文字时可跳过第一条命令。

```console
$ HXS_FILL=1 cargo test --locked --test topics
$ cargo test --locked --test topics
```

第一条命令只写回发生变化的 SVG。第二条命令重新编译每个示例，逐字节核对页面里的 SVG。
画廊数据在打包时自动生成。单独生成与检查见[画廊维护说明](../gallery/README.md#重新生成数据从仓库根目录运行)。

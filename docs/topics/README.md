# 数据分析案例

每篇列出原始记录、筛选条件、制表命令和逐图使用的 TSV。在[在线手册](https://wang-q.github.io/helixlang/#search?topic=数据分析案例)中可以对照插图核对表中的位置和读数。
按图形种类选画法见[图形与画法](../charts/README.md)，从空白文件开始画一张图见[教程](../tutorials/README.md)。

## 按数据选图

| 数据与案例 | 要回答的问题 | 图上可以核对的位置 |
| --- | --- | --- |
| intspan 的[窗口 GC 含量与缺行](windows.md) | 固定间隔取样时，折线应在哪里断开 | 每隔 4 bp 取样时，[偏移 44 bp](windows.md#折线与色条对齐)的读数为 18%。逐个取样的另一段[缺了 27 个起点](windows.md#缺失的二十七个起点) |
| intspan 的[窗口分组统计与分布](groups.md) | 五个 100 kb 区间的两组信号相差多少，合并后分布怎样 | 在 3950 kb 处，[两组均值](groups.md#同一位置的两种信号)相差约 26 个百分点，[窗口数](groups.md#箱体与中位数)合计 1328。全部 6675 个窗口中，[GC 含量在 50% 到不足 55% 之间](groups.md#同一张箱表换三种画法)的有 1114 个 |
| anchr 的 [FastQC 碱基组成](composition.md) | 每个测序位置的四种碱基占比怎样变化 | G 从第一个位置的 19.55% 升至第二个位置的约 27.96%，可对照[堆叠柱和热图](composition.md#按列累加并映射颜色)与[单色折线](composition.md#用线型和点形区分四列) |
| intspan 与 hnsm 的[基因区间与共线区块](intervals.md) | 怎样从起止位置读出长度、链方向和两条序列上的对应区间 | 负链基因 `psbA` 的箭头朝左，[长度](intervals.md#从区间转成长度)为 1062 bp。另一份样本中，[区块 0](intervals.md#按区块编号配对)在两条序列上都从 250 延伸到 1339 |

## 运行案例

直接重画可以使用随文章提供的 TSV。[在线编译](../INTEGRATIONS.md#带表格的图稿)随图稿载入对应的表。
在本机重画[缺行窗口](windows.md#缺失的二十七个起点)时，将图上方的 `hxs` 代码块保存为 `gaps.hxs`，运行以下命令。
文件名 `gaps.tsv` 决定图稿中的[表名](../spec/data.md#从表格读入的类型) `@gaps`。

```console
$ hxs gaps.hxs --data docs/topics/windows/gaps.tsv -o out/gaps.svg
```

同一篇里的图可以使用不同的表。例如[分组统计与分布](groups.md#运行图稿)分别使用两组的均值与条数、各区间的五数概括和全部窗口的频数。

## 从原始记录重新制表

制表命令假定相应的 `intspan`、`anchr` 或 `hnsm` 仓库与 HelixLang 位于同一父目录。
在 HelixLang 根目录按文中顺序运行，结果写在 `out/`。制表命令末尾的 `diff` 与文中的表逐行比较。
[分组统计](groups.md#生成数据表)需要 `tva stats`，[合并两组后的分布](groups.md#生成分布表)使用 Python 3 的 `statistics.quantiles`。

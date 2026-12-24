# Tutorials

每篇教程讲解一张完整的图。打开同名的 `.hxs` 文件可以修改图稿，`.png` 是原图预览。
分节讲解的代码片段会用到图稿中其他位置定义的变量、样式和图形名。要单独运行一段示例，
可用各篇“完整文件”一节中的图稿。
初次作图可按下表顺序阅读。各篇末尾单独说明与 TikZ 的对应关系。

## 从几何图形到节点连接

| 教程 | 图中要解决的问题 | TikZ 手册源文件 |
| --- | --- | --- |
| [01 单位圆](01-a-unit-circle.md) | 用 `sin_deg` 和 `cos_deg` 计算圆上 30° 处的坐标，用 `each` 添加刻度 | `pgfmanual-en-tutorial.tex` |
| [02 Petri 网](02-a-petri-net.md) | 按节点大小确定连线端点，用弯边区分往返方向 | `pgfmanual-en-tutorial-nodes.tex` |
| [03 《原本》命题 I](03-euclids-elements.md) | 用已知线段作半径，从两圆交点中选出三角形的顶点 | `pgfmanual-en-tutorial-Euclid.tex` |
| [03b 《原本》命题 II](03b-euclids-second.md) | 在延长线上取点，用圆与线段的交点确定长度 | `pgfmanual-en-tutorial-Euclid.tex` |
| [04 简单图](04-diagrams-as-simple-graphs.md) | 排列一组节点，让折线绕过中间节点并在目标边界处结束 | `pgfmanual-en-tutorial-chains.tex` |

表中五篇对应 TikZ 手册第一部分的前四篇教程。《原本》的两个命题分别成篇。
第五篇（`pgfmanual-en-tutorial-map.tex`）的课程表需要思维导图的自动布局、日历库和圆之间的渐变连接
（`circle connection bar`）。这些功能超出当前范围，因此未收录该图。

## 从数据生成图稿

- [从 TSV 画覆盖度曲线](../topics/data.md)展示两列测量值如何转换为坐标。画廊会载入配套的 TSV。
- [从 nwr 的分类树生成图稿](nwr-common.md)用四个属说明 Newick 的内部节点和枝长。

## 添加教程

1. 对照手册时，先用 `python tools/manual.py 147` 渲染要核对的页码，再查对应的 `.tex` 文件。
   记录原图的布局、颜色与线宽。自行排布时说明差异和理由。
2. 给 `.md`、`.hxs` 与 `.png` 取相同的主文件名。手册教程用节号减一作为编号，后接小写连字符标题。
   独立的数据教程按数据来源命名。
3. 写好图稿后，用 `python tools/svg2png.py docs/tutorials/01-a-unit-circle.hxs` 生成两倍尺寸的预览，
   将参数换成对应的图稿路径。默认使用浏览器。无桌面环境可选 `--engine resvg`，两种引擎的字体可能不同，同一批预览使用同一引擎。
4. 在正文中解释每一步确定了图中的哪个位置或关系。手册教程末尾说明哪些 TikZ 写法可以直接对应，哪些需要改写。
5. 把文章加入本页，运行 `cargo test --test tutorials --test parse` 检查文件配对、图稿编译与正文片段的语法。

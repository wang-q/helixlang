# 设计笔记

这里按绘图问题查算法、参考实现和原始读数。现行取舍见[设计决定](../DESIGN.md)，
语法和参数见[语言规范](../HELIXLANG.md)与[函数索引](../FUNCTIONS.md)。
图稿见[规范分册](../spec/README.md)、[图形指南](../charts/README.md)和[数据分析案例](../topics/README.md)。

## 参考实现与核对方法

| 从哪里查起 | 笔记 | 适用范围 |
| --- | --- | --- |
| TikZ 手册里的某一幅图 | [09 逐例记录](09-chapter-account.md#页号) | 按第 13–17 章的页码查原例、判据和当时的写法 |
| PGF 或 CeTZ 的某个选项 | [12 源码核对表](12-pgf-check.md) | 按坐标、形状、文字、描边、填充和箭头查定义与实测值 |
| 论文、绘图库或 G2 的某个演示 | [19 分层图形语法](19-layered-graphics.md) | 查统计与绘制次序、[原例和图稿](19-layered-graphics.md#g2-原例与图稿)、[复核程序](19-layered-graphics.md#复核参考实现) |

09 和 12 保留核对时的示例与结论。复查原图用对应版本的手册和源码，版本与文件位置见各篇。
文中省略目录的 PGF 文件可按文件名在 `ref/pgf_3.1.12.tds/` 下查找。

## 几何与排版

| 要核对的关系 | 算法与依据 | 现行写法 |
| --- | --- | --- |
| 名字、相对坐标、路径取点和求交 | [01 坐标、名字与几何](01-coordinates.md) | [坐标](../spec/coordinates.md) · [路径](../spec/paths.md) |
| 字盒、边框、基线与锚点 | [02 形状与锚点](02-shapes.md) · [字体度量与公式排版](../DESIGN.md#字体度量与公式排版) | [节点](../spec/nodes.md) · [文字](../spec/text.md) |
| 路径接缝、箭头轮廓、停靠和记号 | [03 路径连接与箭头](03-lines-and-tips.md) | [箭头与路径记号](../spec/arrows.md) |
| 描边外沿、透明组、图层和画框 | [04 描边、填充与画框](04-ink.md) | [描边与合成](../spec/painting.md) |

## 表达式与绘图

| 要核对的关系 | 参考对照 | HXS 的取舍与验证 |
| --- | --- | --- |
| 导入和函数分组 | [文件返回值](../DESIGN.md#文件返回值的参考实现) · [入口和组件](19-layered-graphics.md#一个入口怎样组织绘图函数) | [标准库分工](../DESIGN.md#绘图标准库的分工) · [绘图库验收](../maintenance/hxs-libraries.md) |
| 统计、图层、尺度与图例 | [逐图读论文](19-layered-graphics.md#逐图读论文) · [统计和几何](19-layered-graphics.md#统计和几何的组合) | [统计量与图形](../DESIGN.md#统计量与图形的分工) · [分层图形验收](../maintenance/data-graphics.md#分层图形验收) |
| 多列数据与统计模型 | [多变量与关系图](19-layered-graphics.md#多变量与关系图的参考实现) · [科研图](19-layered-graphics.md#科研图的参考实现) · [拟合与诊断](19-layered-graphics.md#统计拟合与诊断) | [关系布局](../DESIGN.md#多列读数与关系布局) · [统计模型](../DESIGN.md#统计模型与网格计算) · [规模实测](../maintenance/large-data-graphics.md) |
| 论文图的数据、面板和画幅 | [论文图和分面复核](19-layered-graphics.md#论文图和分面复核) | [组图排版](../DESIGN.md#组图中的范围和排版) · [组图验收](../maintenance/plot-composition.md) |

## 写出端与调用接口

[14 从 Figure 写出 PDF](14-pdf.md)记录页面变换、字体子集、填充、蒙版和写出顺序。
其他格式见 [SVG 与 PDF](../DESIGN.md#svg-与-pdf)、[PNG 与混合输出](../DESIGN.md#png-与混合输出)和[终端字符绘图](../DESIGN.md#终端字符绘图)。
尺寸与分页见[图形输出规范](../spec/output.md)，调用方法见 [Rust 接口](../INTEGRATIONS.md#rust-调用入口)，
输出差异见[图形输出核对](../maintenance/rendering.md)。

## 补充笔记

已有主题补在原篇，写明图稿要表达的关系、参考版本和出处。方案定稿后，将取舍归入[设计决定](../DESIGN.md)，
复测步骤和资源用量归入[维护文档](../maintenance/README.md)，待办事项归入[近期计划](../PLAN.md)。
语义变化同步更新规范、分册和示例。移除临时稿前先更新引用，其余笔记保留原编号。

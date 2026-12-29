# 设计草稿与参考对照

这里暂存尚在讨论的方案和跨项目对照。方案定稿后，将取舍并入[设计决定与依据](../DESIGN.md)，
把语法和行为写入[语言规范](../HELIXLANG.md)及对应[分册](../spec/README.md)，
把复测步骤和读数放入[维护文档](../maintenance/README.md)。更新引用后删除原稿。

## 待实施

- [39 文档阅读与开发验收](39-development-workflow.md)记录浏览器按需生成插图的核对结果，区分局部复测、完整验收和发布检查，列出测试分组试验和画廊扣费的复算方法。

## 本轮验收

- [37 统计量的精度、诊断与跨项目核对](37-statistical-precision.md)列出统计标准库的数值判据、预算与 tva 对照样本。
- [38 百万点散点图的混合导出](38-scatter-export.md)规定如何选择散点、限制位图尺寸并核对各输出端。

## 暂存的参考对照

- [09 手册逐例记录](09-chapter-account.md#页号)按 TikZ 手册第 13–17 章的页码查原图、判据和核对结果。
- [12 PGF 与 CeTZ 源码核对表](12-pgf-check.md)按绘图问题查定义、行号和测量值。图块的命名、变换和排版见[图块与矩阵](12-pgf-check.md#图块与矩阵)。
- [19 分层图形语法](19-layered-graphics.md)按论文图号和绘图库查实现、[统计与几何](19-layered-graphics.md#统计和几何的组合)、[G2 原例](19-layered-graphics.md#g2-原例与图稿)与[复核程序](19-layered-graphics.md#复核参考实现)。

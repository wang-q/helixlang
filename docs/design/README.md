# 设计草稿与参考对照

这里暂存尚在讨论的方案和跨项目对照。方案定稿后，将取舍并入[设计决定与依据](../DESIGN.md)，
把语法和行为写入[语言规范](../HELIXLANG.md)及对应[分册](../spec/README.md)，
把复测步骤和读数放入[维护文档](../maintenance/README.md)。更新引用后删除原稿。

## 暂存的参考对照

- [09 手册逐例记录](09-chapter-account.md#页号)按 TikZ 手册第 13–17 章的页码查原图、判据和核对结果。
- [12 PGF 与 CeTZ 源码核对表](12-pgf-check.md)按绘图问题查定义、行号和测量值。图块的命名、变换和排版见[图块与矩阵](12-pgf-check.md#图块与矩阵)。
- [19 分层图形语法](19-layered-graphics.md)按论文图号和绘图库查实现、[统计与几何](19-layered-graphics.md#统计和几何的组合)、[G2 原例](19-layered-graphics.md#g2-原例与图稿)与[复核程序](19-layered-graphics.md#复核参考实现)。
- [20 化学式、反应方程式与结构式](20-chemistry.md)记录 `chem` 的实现范围与 RaTeX 对照读数。二维结构式暂缓开发，保留[实验记录](20-chemistry.md#二维结构式实验记录)。
- [21 Cargo 工作区与测试目标的拆分计划](21-crate-split.md)对照[测试分组](21-crate-split.md#测试分组的测量)和[试拆结果](21-crate-split.md#试拆结果)，列出图元包、编译包与根包的[迁移次序](21-crate-split.md#实施顺序与验收)。

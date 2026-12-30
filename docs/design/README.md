# 设计草稿与参考对照

这里暂存尚在讨论的方案和跨项目对照。方案定稿后，将取舍并入[设计决定与依据](../DESIGN.md)，
把语法和行为写入[语言规范](../HELIXLANG.md)及对应[分册](../spec/README.md)，
把复测步骤和读数放入[维护文档](../maintenance/README.md)。更新引用后删除原稿。

## 暂存的参考对照

- [09 手册逐例记录](09-chapter-account.md#页号)按 TikZ 手册第 13–17 章的页码查原图、判据和核对结果。
- [12 PGF 与 CeTZ 源码核对表](12-pgf-check.md)按绘图问题查定义、行号和测量值。图块的命名、变换和排版见[图块与矩阵](12-pgf-check.md#图块与矩阵)。
- [19 分层图形语法](19-layered-graphics.md)按论文图号和绘图库查实现、[统计与几何](19-layered-graphics.md#统计和几何的组合)、[G2 原例](19-layered-graphics.md#g2-原例与图稿)与[复核程序](19-layered-graphics.md#复核参考实现)。
- [20 化学式、反应方程式与结构式](20-chemistry.md)记录 `chem` 的实现范围与 RaTeX 对照读数。二维结构式暂缓开发，保留[实验记录](20-chemistry.md#二维结构式实验记录)。
- [21 Cargo 工作区与测试目标的拆分](21-crate-split.md)记录三个包的依赖方向、[测试分组](21-crate-split.md#测试文件的分组)和[拆分后的测量](21-crate-split.md#拆分后的测量)。
- [22 在项目内维护公式排版，继续拆分工作区](22-native-math.md)列出[移除 RaTeX 的顺序](22-native-math.md#实施顺序与验收)、[字体和 SVG 的对照](22-native-math.md#字体和-svg-的试换)与 [HXS 语法包的试拆](22-native-math.md#hxs-语法包的试拆)。
- [23 公式排版包的依赖边界](23-math-boundary.md)比较转换代码与共享类型的归属，核对重复排版和 SVG 精度。
- [24 公式从排版进入图元](24-formula-ir.md)记录各写出端共用的绘制指令与兼容范围。
- [25 绘制图元和整图的边界](25-drawing-ir.md)比较以整图和单个图元为界的拆分方案。
- [26 写出端读取的图稿](26-drawing-view.md)记录绘制视图和各包之间的依赖。
- [27 写出前的箭头、散点和公式](27-resolved-geometry.md)检查量画框和写出端共用的几何与用色。
- [28 正文的定位](28-text-placement.md)核对字距、旋转中心和字形位置。
- [29 语言前端、整图与执行结果](29-frontend-boundary.md)检查解析和编译分别需要哪些图稿数据。
- [30 从项目输入到绘图语句](30-program-inputs.md)检查多文件求值和坐标计算的分工。
- [31 三维投影和散点符号](31-projection-symbols.md)检查三维几何计算和自定义散点的展开时机。
- [32 IR 样式与箭头存储](32-ir-storage.md)核对图元内存、编译期样式和源码映射。
- [33 编译期装饰与图元样式](33-compile-style.md)核对路径变换、阴影画框和长度诊断。
- [34 画框、数值检查和箭头轮廓](34-checked-bounds.md)比较编译和写出时的重复测量。

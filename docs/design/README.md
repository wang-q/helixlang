# 设计笔记

[设计判据](../DESIGN.md)说明如何选择语言能力。这里按主题记录参考实现、取舍与核对结果。
现行写法以[语言规范](../HELIXLANG.md)为准。核对记录中的数据对应各篇注明的版本。
旧稿合并后保留原编号，故 06 之后直接接 09。

早期设计笔记和各篇审计的旧图稿按核对时的写法保留。涉及 `let` 和 `$变量` 的部分见
[表达式迁移](24-hxs-migration.md)，涉及 `(x,y)`、坐标算子和标点的部分见
[数组坐标迁移表](27-array-coordinates.md)。以图形名开头的语句和 `键=值` 选项见
[图形迁移表](29-drawing-values.md#旧图稿怎么改)。旧式声明见[样式和图块](30-reuse.md#旧图稿怎么改)，
组内裁切、间距和纸张见[指令迁移表](31-directives.md)。已改用管道的图稿见[图形函数迁移](32-functions.md)。

## 主题索引

| 文件 | 内容 | 类型 |
| --- | --- | --- |
| [`01-coordinates.md`](01-coordinates.md) | 坐标与代数、名字与路径、几何计算 | 正文 |
| [`02-shapes.md`](02-shapes.md) | 形状、边界与锚点 | 正文 |
| [`03-lines-and-tips.md`](03-lines-and-tips.md) | 曲线分段、描边端点、折角与箭头 | 正文 |
| [`04-ink.md`](04-ink.md) | 描边、填充、图案、阴影与包围盒 | 正文 |
| [`05-text-and-data.md`](05-text-and-data.md) | 字与排版、数据与重复 | 正文 |
| [`06-reference-and-open.md`](06-reference-and-open.md) | 与 TikZ、CeTZ 的差异及尚未解决的问题 | 正文 |
| [`09-chapter-account.md`](09-chapter-account.md) | TikZ 手册第 13–17 章各示例的支持情况 | 记录 |
| [`10-against-tikz-and-cetz.md`](10-against-tikz-and-cetz.md) | 0.2.0 时的功能与实现对照 | 快照 |
| [`11-spec-review.md`](11-spec-review.md) | 已完成的规范对代码审查与验收记录 | 归档 |
| [`12-pgf-check.md`](12-pgf-check.md) | PGF 3.1.12 的源码行号与核对结果 | 记录 |
| [`13-code-size.md`](13-code-size.md) | 同一图稿与 TikZ 写法的行数、语句数和字符数对比 | 快照 |
| [`14-pdf.md`](14-pdf.md) | PDF 的坐标、字体、Paint 映射与写出顺序，依赖 `pdf-writer` | 设计 |
| [`15-projection.md`](15-projection.md) | 三维投影、图块与区域布尔 | 设计 |
| [16-png.md](16-png.md) | PNG 导出路径、分阶段计时与验收条件 | 设计 |
| [17-library.md](17-library.md) | Rust 绘图库的调用入口与限制 | 核对 |
| [18-feature-audit.md](18-feature-audit.md) | TikZ、CeTZ 功能对照与专题图写出结果 | 审计 |
| [19-feature-audit.md](19-feature-audit.md) | 平面、图层与输出的功能复审 | 审计 |
| [20-tikzdevice.md](20-tikzdevice.md) | tikzDevice 回调、R 接口与位图实测 | 审计 |
| [22-expressions.md](22-expressions.md) | HelixExpr 原型、联测记录与切换判据 | 记录 |
| [23-hxs-expressions.md](23-hxs-expressions.md) | HXS 接入 HelixExpr 与变量迁移 | 记录 |
| [24-hxs-migration.md](24-hxs-migration.md) | HXS 与 HelixExpr 的语法对照及旧图稿迁移 | 指南 |
| [25-programs.md](25-programs.md) | 完整程序的执行、返回值、绘图扩展与兼容性验收 | 设计 |
| [26-expression-extensions.md](26-expression-extensions.md) | 绘图参数的表达式边界、混合程序的作用域和空循环检查 | 设计与联调记录 |
| [27-array-coordinates.md](27-array-coordinates.md) | 用数组和宿主函数表示坐标，统一参数和标点 | 设计与迁移 |
| [28-text-values.md](28-text-values.md) | 用管道构造文字图元，交给 `draw` 语句绘制 | 试点 |
| [29-drawing-values.md](29-drawing-values.md) | 图形、路径、图表和组合图的构造、选项与绘制 | 设计与迁移 |
| [30-reuse.md](30-reuse.md) | 样式的默认选项、图块的放置与 `as` 绑定 | 设计与迁移 |
| [31-directives.md](31-directives.md) | 组内裁切与间距、纸张设置和指令迁移 | 设计与迁移 |
| [32-functions.md](32-functions.md) | 图形函数的合并与旧图稿改写 | 设计与迁移 |

本仓库的源码行号对应各篇写作时的提交。代码变动后可按函数名定位。
参考实现的路径相对于 `ref/`，省略目录时可按文件名查找。

## 补充笔记

先写图稿需要表达的关系，再列出参考实现与对应的源码位置，最后说明适用范围和差异。
已有主题补在原篇，新增篇目在上表登记。涉及语义变化时同步更新规范和示例。
本目录主要对照 TikZ 与 CeTZ，近期范围见[计划](../PLAN.md#不纳入近期计划)。

[终端字符绘图后端](21-terminal.md)记录 tva 的现有实现、字符画布方案和验收样例。

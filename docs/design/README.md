# 设计笔记

这一目录收 [`DESIGN.md`](../DESIGN.md) 的六篇正文、五份记录与两篇设计，分两路。正文：[`01-coordinates.md`](01-coordinates.md)
写坐标、名字与几何；[`02-shapes.md`](02-shapes.md) 写形状与盒子；[`03-lines-and-tips.md`](03-lines-and-tips.md)
写一条曲线的几段与箭头；[`04-ink.md`](04-ink.md) 写描边、填充与影子；[`05-text-and-data.md`](05-text-and-data.md)
写字与数据；[`06-reference-and-open.md`](06-reference-and-open.md) 写与两家参照的分歧、刻意不跟的与
还没有的。`DESIGN.md` 只剩导语、判据、目录、度量与源码的分工。

记录五份：[`09-chapter-account.md`](09-chapter-account.md) 数手册 13–17 章每个 `codeexample` 在
这里画不画得出来；[`10-against-tikz-and-cetz.md`](10-against-tikz-and-cetz.md) 把两家与这里的差别
按功能与实现各排一遍；[`11-spec-review.md`](11-spec-review.md) 是已完成的规范对代码审查台账；[`12-pgf-check.md`](12-pgf-check.md)
收 PGF 3.1.12 的行号与结论；[`13-code-size.md`](13-code-size.md) 是代码量与 TikZ 的对比快照。
设计两份。[`14-pdf.md`](14-pdf.md) 是 PDF 写出端读 IR 直接写的设计：`pdf-writer` 管对象，字体、
着色、图案与遮罩自己写；写出的代码在 `src/render/pdf/`。[投影与图块](15-projection.md)记录相机参数、定义作用域与区域布尔的依赖选择。规范
以 `HELIXLANG.md` 为准，定下来的取舍与理由在 `DESIGN.md` 与这六篇里；记录都不提议改动，
`14-pdf.md` 的「还没定」列着还没做的那几条。

早先的八篇笔记（箭头、交点、过点曲线、字宽与折行、组的名字、三点圆与裁剪、不跟的五处、
两家参照的分歧）都已并入 `DESIGN.md`，源文件删了；并入时按 `ref/` 重核过
行号，那一份表在 [`12-pgf-check.md`](12-pgf-check.md)。`07` 与 `08` 两号空着：它们正是
`07-not-copied.md` 与 `08-two-engines.md`，并进 `DESIGN.md` 后编号没有重排。

## 各篇各管什么

| 文件 | 管什么 | 状态 |
| --- | --- | --- |
| [`01-coordinates.md`](01-coordinates.md) | 坐标与代数、名字与路径、几何计算 | 正文 |
| [`02-shapes.md`](02-shapes.md) | 形状与盒子的二十节 | 正文 |
| [`03-lines-and-tips.md`](03-lines-and-tips.md) | 一条曲线的几段、描边的端头与折角、十八支箭头 | 正文 |
| [`04-ink.md`](04-ink.md) | 描边、填、铺与影子，包围盒 | 正文 |
| [`05-text-and-data.md`](05-text-and-data.md) | 字与排版、数据与重复 | 正文 |
| [`06-reference-and-open.md`](06-reference-and-open.md) | 与两家参照的分歧、刻意不跟 TikZ 的地方、还没有的 | 正文 |
| [`09-chapter-account.md`](09-chapter-account.md) | 手册 13–17 章逐例的账，记现在能画多少 | 记录 |
| [`10-against-tikz-and-cetz.md`](10-against-tikz-and-cetz.md) | 三列功能表与按流水线的实现对照，每格带行号 | 记录 |
| [`11-spec-review.md`](11-spec-review.md) | 已完成的规范对代码审查与验收记录 | 归档 |
| [`12-pgf-check.md`](12-pgf-check.md) | PGF 3.1.12 的行号与结论；正文只写结论，出处来这一篇查 | 记录 |
| [`13-code-size.md`](13-code-size.md) | 行、语句、字符与 TikZ 的对比，改了图要重数 | 快照 |
| [`14-pdf.md`](14-pdf.md) | PDF 写出端：坐标、字体、Paint 映射与两步次序，依赖 `pdf-writer` | 设计 |
| [`15-projection.md`](15-projection.md) | 三维投影、图块与区域布尔 | 设计 |

行号按各篇写作时的提交记，改过代码以后会漂，按函数名找。参考项目的文件名在 `ref/` 下各只有
一份，正文省略目录，按文件名与行号找。

## 以后再加一篇

一篇只讲一件事：开头一句说它是什么、现在缺在哪，中间写参考实现与自己这边的代码行号，结尾写
边界与改动范围。新主题写进六篇正文之一，加进 `DESIGN.md` 的目录；核对与账留在这里的记录里。

## 没有收进来的

- 手册改写。[`HELIXLANG.md`](../HELIXLANG.md) 的语法与语义已经定稿，笔记里的改动等到实现时
  同批改。
- 第三个参考项目。`ref/` 里还有 forest 与 manim，两者的输出模型与本项目差得远。

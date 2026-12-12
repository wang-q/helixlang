# 设计笔记

这一目录收五份记录，分两路。核对类的三份：[`09-chapter-account.md`](09-chapter-account.md) 数手册
13–17 章每个 `codeexample` 在这里画不画得出来；[`10-against-tikz-and-cetz.md`](10-against-tikz-and-cetz.md)
把两家与这里的差别按功能与实现各排一遍；[`11-spec-review.md`](11-spec-review.md) 把
[`HELIXLANG.md`](../HELIXLANG.md) 与 [`DESIGN.md`](../DESIGN.md) 的每一句对过代码，逐条判正误、
落在哪、怎么改。留底的两份：[`12-pgf-check.md`](12-pgf-check.md) 收 PGF 3.1.12 的行号与结论，
[`13-code-size.md`](13-code-size.md) 是代码量与 TikZ 的对比快照。规范以 `HELIXLANG.md` 为准，
定下来的取舍与理由在 `DESIGN.md`；这些记录都不提议改动，缺的地方等触发条件，见「还没有的」。
`src/compile/` 怎么分成十二份，写在 `DESIGN.md` 的「源码的分工」。

早先的八篇笔记（01 箭头、02 交点、03 过点曲线、04 字宽与折行、05 组的名字、06 三点圆与裁剪、
07 不跟的五处、08 两家参照的分歧）都已并入 `DESIGN.md`，源文件删了；并入时按 `ref/` 重核过
行号，那一份表在 [`12-pgf-check.md`](12-pgf-check.md)。

## 五份各管什么

| 文件 | 管什么 | 状态 |
| --- | --- | --- |
| [`09-chapter-account.md`](09-chapter-account.md) | 手册 13–17 章逐例的账，记现在能画多少 | 记录 |
| [`10-against-tikz-and-cetz.md`](10-against-tikz-and-cetz.md) | 三列功能表与按流水线的实现对照，每格带行号 | 记录 |
| [`11-spec-review.md`](11-spec-review.md) | 两篇规范逐句对代码，判过的条数与改法 | 记录 |
| [`12-pgf-check.md`](12-pgf-check.md) | PGF 3.1.12 的行号与结论；正文只写结论，出处来这一篇查 | 记录 |
| [`13-code-size.md`](13-code-size.md) | 行、语句、字符与 TikZ 的对比，改了图要重数 | 快照 |

行号按各篇写作时的提交记，改过代码以后会漂，按函数名找。参考项目的文件名在 `ref/` 下各只有
一份，正文省略目录，按文件名与行号找。

## 以后再加一篇

一篇只讲一件事：开头一句说它是什么、现在缺在哪，中间写参考实现与自己这边的代码行号，结尾写
边界与改动范围。核对与账留在这里；结论与取舍并进 `DESIGN.md` 正文，出处留在这一目录。

## 没有收进来的

- 手册改写。[`HELIXLANG.md`](../HELIXLANG.md) 的语法与语义已经定稿，笔记里的改动等到实现时
  同批改。
- 第三个参考项目。`ref/` 里还有 forest 与 manim，两者的输出模型与本项目差得远。

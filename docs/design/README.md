# 设计笔记

这一目录收三份记录：[`09-chapter-account.md`](09-chapter-account.md) 数手册 13–17 章每个
`codeexample` 在这里画不画得出来，[`10-against-tikz-and-cetz.md`](10-against-tikz-and-cetz.md)
把两家与这里的差别按功能与实现各排一遍，[`11-compile-split.md`](11-compile-split.md) 是
`src/compile.rs` 的拆分计划，写清每一步搬什么、怎么验，等待执行。规范以
[`HELIXLANG.md`](../HELIXLANG.md) 为准，定下来的取舍与理由在 [`DESIGN.md`](../DESIGN.md)；
前两份都不提议改动，缺的地方等触发条件，见「还没有的」。11 执行完并进 `DESIGN.md`，只留结论。

早先的八篇笔记（01 箭头、02 交点、03 过点曲线、04 字宽与折行、05 组的名字、06 三点圆与裁剪、
07 不跟的五处、08 两家参照的分歧）都已并入 `DESIGN.md`，源文件删了；并入时按 `ref/` 重核过
行号，以 `DESIGN.md` 的核对记录为准。

## 三份各管什么

| 文件 | 管什么 | 状态 |
| --- | --- | --- |
| [`09-chapter-account.md`](09-chapter-account.md) | 手册 13–17 章逐例的账，判下一项做什么 | 记录 |
| [`10-against-tikz-and-cetz.md`](10-against-tikz-and-cetz.md) | 三列功能表与按流水线的实现对照，每格带行号 | 记录 |
| [`11-compile-split.md`](11-compile-split.md) | `src/compile.rs` 的拆分计划：目标布局、十步、验收 | 待执行 |

行号按各篇写作时的提交记，改过代码以后会漂，按函数名找。参考项目的文件名在 `ref/` 下各只有
一份，正文省略目录，按文件名与行号找。

## 以后再加一篇

一篇只讲一件事：开头一句说它是什么、现在缺在哪，中间写参考实现与自己这边的代码行号，结尾写
边界与改动范围。账与对照留在这里；计划类执行完并进 `DESIGN.md`，这一篇删掉，只留结论。

## 没有收进来的

- 手册改写。[`HELIXLANG.md`](../HELIXLANG.md) 的语法与语义已经定稿，笔记里的改动等到实现时
  同批改。
- 第三个参考项目。`ref/` 里还有 forest 与 manim，两者的输出模型与本项目差得远。

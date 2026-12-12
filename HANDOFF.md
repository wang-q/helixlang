# 交接

截至 2026-12-12。「源码组织」这一轮收尾了：`Shape` 与 `ShapeKind` 从 `ir.rs` 搬到 `src/shape.rs`，
`compile/shapes.rs` 的求角与 `grid` 拆成 `corners.rs`、`grid.rs`，`mod.rs` 的取键方法搬到
`keys.rs`（`Keys` 的类型与 `KEY_NAMES` 仍在 `style.rs`），`compile/` 从九份到十二份，十一个
子模块的 `use` 换成了精确清单。同一天把手册 13–17 章的账结掉：剩下的 33 例与教程 05
（mindmap、日历、背景）判过不做。代码逻辑一行没改，金样与 `docs/topics/` 的图没碰。
仓库没有远端，commit 号看 `git log -1`。

这一份只写会变的：停在哪、还差什么、下一轮先做哪一件。能画什么看 `docs/HELIXLANG.md`，
取舍的理由与十二份的分界看 `docs/DESIGN.md`，手册 13–17 章逐例的账看
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。

## 判过的，别再开

- **13–17 章的账到此为止**：剩下的 33 例判过不做。13 章 2 例、14 章 16 例早先判过；15 章外部
  图片 1 例、16 章 `arrows={[bend]}` 作用域 1 例、17 章动画与 `remember picture` / `current
  page` / `foreach` 自己 / `node halign header` / 非线性变换共 13 例，按「13–17 全例覆盖不是
  目标」判过不做。`09` 里的数仍是能画/不能画的事实，不是待办；这条判据写在 `DESIGN.md` 的
  「刻意不跟 TikZ 的地方」开头。
- **教程 05 判过不做**：mindmap、日历、背景整篇不画。自动摆位（`grow cyclic` 与 `sibling
  angle`）与日历库各占不跟表里的一行（「布局」与「数据与绘图」），概念之间那条渐变连接
  （`circle connection bar`）属装饰那一路；折行、`shadow`、`group clip=` 加渐变背景都画得出，
  剩下的不够单独成篇。理由在 `docs/tutorials/README.md` 那张表下面。
- **另几个输出模型**：整页淡出、图案库其余十五种的理由在 `DESIGN.md` 的「刻意不跟 TikZ 的
  地方」；`decorations` 的通用机制不在那张表里，理由在「引脚上的蛇形」那一节。都没有图要。
- **结构上的四件**（`DESIGN.md`「源码的分工」末尾）：`Tip` 留 `ir`（搬走要让 `ir::Heads` 反过来
  取 `tips::Tip`）；`parse.rs` 与 `vars.rs` 不按行数拆；`coords.rs` 不按 CeTZ 分三份；一条路径
  不照 PGF 分成构造、加工、使用三段。`compile/` 的 `use` 已是精确清单，别再换回 glob。

## 还差什么

- **`text` / `math` / `row` 同样吞掉笔那几类键**（同一族，`point` 这一轮已经是这个样子）：
  `text (0, 0) "x" width=4;` 与 `dash=dashed` 都不响。
- **pt 换算有两套口径**：两支画出来的尖的尺寸用代码里的 `PT`（`60×2.54/72.27`，1pt = 2.1088
  像素，与 `zigzag` / `snake` 同一个数），表里其余尖的尺寸是 `1pt = 4/3`（`src/tips.rs` 的
  注释与 `HELIXLANG.md` §3.1、09 的账都这么写）。两套差 1.58 倍，只在那两支尖上看得出来。
  要定就一起定：改表里的数会动所有金样，改代码就要重核 `zigzag` 与 `snake` 的图。
- **`point` 之外还有一处不查样式键**：不写 `dot` 的 `point` 什么都不画，四个墨键落在它上面
  也是空的，这一轮没有管（它没有画出别的东西，与"静默降级"不同）。

## 下一轮先做哪一件

`text` / `math` / `row` 的笔键：要接这三句，先定"一行字有没有面"（`text` 的 `bg=` 是面，
`width=` 仍不是笔）。

## 验收

三样都干净才算收尾，命令见 `AGENTS.md`；系统 temp 不可写时 `cargo test` 前面加
`TMP=$PWD/target/tmp TEMP=$PWD/target/tmp`。`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs`
逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`，CeTZ 是
  `ref/cetz-0.5.3/`。这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。

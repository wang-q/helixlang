# 交接

截至 2026-12-12。这一轮做文档：`HELIXLANG.md` 与 `DESIGN.md` 按 `docs/design/11-spec-review.md` 的
53 条逐句对过代码改完（`10fd4ca`），随后把两篇里的历史与过程清掉——`HELIXLANG.md` 的 §8 由里程碑
换成「代码位置与分工」、§10.4 删除、`.fig` 改名经过与日期去掉；`DESIGN.md` 的 PGF 核对记录与代码量
快照移到 `docs/design/12-pgf-check.md`、`13-code-size.md`。最后按主题把 `DESIGN.md` 拆成六篇
（`docs/design/14-coordinates.md` … `19-reference-and-open.md`），总目只剩导语、判据、目录、度量与
源码的分工；全仓指向搬走的章节的引用一并改到新文件。代码一行没动。

- 验收：`cargo fmt --check` 与 `cargo clippy --all-targets` 退出码 0（Windows 增量锁的 `os error 5`
  是环境噪音），`cargo test` 81 个 suite、1217 passed。

这一份只写会变的：停在哪、还差什么、下一轮先做哪一件。能画什么看 `docs/HELIXLANG.md`，取舍的理由
与六篇的分工看 `docs/DESIGN.md` 与 `docs/design/README.md`，手册 13–17 章逐例的账看
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。仓库没有远端，commit 号看 `git log -1`。

## 还差什么

没有待办。要再开一件，得有一个新判据——某支尖在手册上量出来与这里差多少、或哪条语法与
`HELIXLANG.md` 对不上。`11-spec-review.md` 的 53 条已改完，那份是记录，冻结不再往里加。

## 判过的，别再开

- **`end` 不是 `Triangle` 的别名**：两套数、两条来路（`design/16-lines-and-tips.md`「默认那一支」）。
  合并等于换掉所有默认箭头的图。
- **实心尖的裁量不照库里的 `.25·线宽`**：摆位要沿曲线退 `cut`，裁多少退多少，弯端上的尖会歪；
  `Circle` 也在这条里。
- **弯端上的尖歪一两度**：`tests/arrows.rs` 的容差 0.03 由此来；`tips::seats` 从裁过的端点沿
  `geom::curvature` 走回来。
- **13–17 章的账到此为止**：33 例判过不做，数仍是事实不是待办；判据在
  `design/19-reference-and-open.md`「刻意不跟 TikZ 的地方」开头。
- **教程 05 判过不做**：mindmap、日历、背景整篇不画；理由在 `docs/tutorials/README.md` 的表下。
- **另几个输出模型**：整页淡出、图案库其余十五种、`decorations` 的通用机制，都没有图要。
- **结构上的四件**（`DESIGN.md`「源码的分工」末尾）：`Tip` 留 `ir`；`parse.rs` 与 `vars.rs` 不按
  行数拆；`coords.rs` 不分三份；一条路径不分构造、加工、使用三段。
- **库里有、这里不画的尖**：名字不收，写出来报"不认识"；`Bar` / `Bracket` 的尺寸照 `Tee Barb`，
  名字仍不收。

## 下一轮先做哪一件

没有排好的。接手时先跑一遍验收，再读 `design/19-reference-and-open.md` 的判过表；真有新判据再开。

## 验收

三样都干净才算收尾，命令见 `AGENTS.md`；系统 temp 不可写时 `cargo test` 前面加
`TMP=$PWD/target/tmp TEMP=$PWD/target/tmp`（这台机器要加，否则 `tests/cli.rs` 全部报"建不了
临时目录"）。`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改，要重出就
`HXS_FILL=1`。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
  十六种 tip 的声明在 `libraries/pgflibraryarrows.meta.code.tex`（`Latex` `:810`、`Hooks`
  `:223-325`、`Kite` `:1032`、`Circle` `:1217`、`Arc Barb` `:334`、`Tee Barb` `:440`，别名表在
  `:1587-1601`）；`angle` 与 `length'` 这类三参数键的读法在
  `basiclayer/pgfcorearrows.code.tex:26-100`；线端（`\pgfarrowssetlineend`）的语义在
  `basiclayer/pgfcorearrows.code.tex:77-78`，裁多少由 `:795-820` 的
  `\pgfarrow@compute@shortening` 算成 `尖端 − 线端`。
- 量一支尖的真实尺寸，从手册 PDF 里抽矢量命令再量：`python tools/manual.py 214` 看页，
  `pymupdf` 的 `get_drawings()` 给的是 TikZ 自己写下的坐标，比照着图估准。量圆看 211 与 212 页
  （有/无 `[open]` 两张表）；`get_drawings()` 的 `rect` 是路径的框，不含描边，所以量出来的是
  `length − 线宽`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`（手册源码在
  `ref/pgf_3.1.12.tds/pgf/`），CeTZ 是 `ref/cetz-0.5.3/`。这一轮的细节在 `.workbuddy/memory/`
  当天的日志里，该目录不入库。

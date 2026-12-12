# 交接

截至 2026-12-12。这一轮把 `point` 的两半补齐：不写 `dot` 的点什么都不画，`fill=` / `stroke=` /
`opacity=` 写在它上面报一句；`color=` 从它的键表里删掉，因为这里的 `color` 是字的墨。代码在
`src/compile/style.rs` 的 `no_dot_ink`（映照 `only_colour` 的 `INK` 从五个减到四个），测试是
`tests/point_ink.rs` 的九条，语法写进 `HELIXLANG.md` §2.5「一行字收哪几个键」与 §2.3「默认墨」，
理由与两家的出处写在 `DESIGN.md` 同名那一节末尾。仓库没有远端，commit 号看 `git log -1`。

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

- **pt 换算有两套口径，要先定一套**：
  - 尖的尺寸表（`src/tips.rs` 的 `defaults`）按 `1pt = 4/3` 拟合，注释与 `HELIXLANG.md` §10.2
    都这么写。4/3 是"按 12 像素的字对 TikZ 的 10pt 量"：60 单位 = 1cm，而默认字号 12 单位只有
    0.2cm ≈ 5.7pt，字比 TeX 的小，沿途的 pt 数也按这个比例缩。
  - `PT`（`60×2.54/72.27`，1pt = 2.1088）是物理换算：1cm = 60 单位，所以 1mm = 6。命名线宽、虚线
    名字、`zigzag` / `snake` 都用它。`HELIXLANG.md` §10.2 那句"`1mm = 3.78`"是 CSS 的换算，与
    1cm = 60 冲突。
  - 差 1.58 倍只在那两支**画出来的**尖上看得出来：`ClassicalRight` 与 `CmRight` 用 `PT`，表里其余
    十一支按 4/3 拟合。要么把这两支改成 4/3（动 `tests/right_arrows.rs` 与 `arrows.md` 那一张
    卡），要么把整张表乘 1.58（动所有金样，并重新对着手册核一遍）。

## 下一轮先做哪一件

pt：先定"这张表按哪个口径"，再动数。

## 验收

三样都干净才算收尾，命令见 `AGENTS.md`；系统 temp 不可写时 `cargo test` 前面加
`TMP=$PWD/target/tmp TEMP=$PWD/target/tmp`。`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs`
逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`（手册源码在
  `ref/pgf_3.1.12.tds/pgf/`），CeTZ 是 `ref/cetz-0.5.3/`。这一轮的细节在 `.workbuddy/memory/`
  当天的日志里，该目录不入库。

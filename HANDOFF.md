# 交接

截至 2026-12-12。这一轮把度量收成一套。语言的比例尺是一厘米六十像素，也就是 152.4 dpi，
所以 1pt 是 `60 × 2.54 ÷ 72.27` = 2.11，1mm 是 6。`PT` 原来在 `tips.rs`、`svg.rs`、
`compile/style.rs` 各写一份，现在只有 `src/units.rs` 一份（`MM` 也在那里）。箭头的尺寸表
按的是另一套数：96 dpi 的 `1pt = 4/3`，比 `PT` 小 1.5875 倍，而 `ClassicalRight` 与
`CmRight` 两支本来就用 `PT`。这轮整张表乘 `PT ÷ (4/3)`，十三支平齐，连同 `>>` 那个间隔。
语法在 `HELIXLANG.md` §2.1「数字」那一条，理由与 PGF、CeTZ 的做法在 `DESIGN.md`
「度量：六十像素一厘米」。金样跟着重出：`docs/topics/arrows.md` 与 `nodes.md` 变了；
`docs/tutorials/` 三张 PNG 重出过而字节没变，那里的箭头走 `Tip::head`（`geom::head_len` 是
`6 + 2w`），不查这张表。

这一份只写会变的：停在哪、还差什么、下一轮先做哪一件。能画什么看 `docs/HELIXLANG.md`，
取舍的理由与十二份的分界看 `docs/DESIGN.md`，手册 13–17 章逐例的账看
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。仓库没有远端，commit 号看
`git log -1`。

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

- **`width'` 没有跟着写下的 `length=` 走**。`Stealth[length=20]` 把长度换成 20、`inset` 跟着
  变成 6.5，宽度却还是表里那一份：`tips.rs` 的 `apply` 只在笔宽非零时按比例缩宽度，填充型
  的尖不缩。TikZ 的 `width'` 是长度的比例，`length=` 写在前面时宽度跟着它走
  （`pgfmanual-en-tikz-arrows.tex:450-458`）。这一轮改表把这个差放大了，`tests/tips.rs` 的
  `an_open_tip_stops_the_line_inside_its_own_ink` 与 `the_other_open_tips_stop_under_their_own_ink`
  是按现状写下的数，修之前先改那两条。修完 `Stealth`、`Latex`、`Kite` 的形状都会变，含这些尖的
  图要重出。

## 下一轮先做哪一件

`width'`：先让 `apply` 的宽度按 `length ÷ 旧长度` 缩（不再看笔宽），再重出那几张图。

## 验收

三样都干净才算收尾，命令见 `AGENTS.md`；系统 temp 不可写时 `cargo test` 前面加
`TMP=$PWD/target/tmp TEMP=$PWD/target/tmp`。`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs`
逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`（手册源码在
  `ref/pgf_3.1.12.tds/pgf/`），CeTZ 是 `ref/cetz-0.5.3/`。这一轮的细节在 `.workbuddy/memory/`
  当天的日志里，该目录不入库。

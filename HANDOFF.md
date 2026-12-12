# 交接

截至 2026-12-12。这一轮补上「宽跟着长度走」：`Stealth[length=20]` 现在宽 15，与 TikZ 一样。
每支尖的倍数记在 `ir::Tip::width_of`（TikZ 的 `width'`），`tips::apply` 读到 `length=` 时用它
算宽；同一次里写下的 `width=` 或 `width'=` 会盖掉它。`to`、`Bar`、五支链尾与 `Hooks` 的这个数
是零，宽不跟长度走。语法写在 `HELIXLANG.md` §10.2「写 `length=` 会带走宽」，理由与各支的倍数
在 `DESIGN.md`「宽是长度的几倍」。金样只有 `docs/topics/arrows.md` 动了，其中 `quick-cut` 那张
卡的 `length=72` 改成 48：宽跟上之后 72 太长，尖的墨出了框。

上一轮把度量收成一套：一厘米六十像素，即 152.4 dpi，1pt 是 2.11，1mm 是 6。`PT` 只有
`src/units.rs` 一份（`MM` 也在那里），箭头尺寸表整张乘 `PT ÷ (4/3)`，与两支画出来的箭头平齐。
语法在 `HELIXLANG.md` §2.1「数字」那一条，理由在 `DESIGN.md`「度量：六十像素一厘米」。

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

都是同一支尖上的账，没有排定要做：

- **`to` 的默认尺寸与库里的老式 `to` 对不上**。表里是长 `5.3` 像素加 4 个线宽、宽 `2.4` 个
  线宽；库里的 `to` 是长 `1.05pt` 加 `1.925` 个线宽、宽 `2.24pt` 加 `2.4` 个线宽
  （`basiclayer/pgfcorearrows.code.tex:1143-1169`），线宽 1 时我们 12.4×2.4、库里 4.1×7.1。
  另外老式 `to` 不读 `length=`，这里收。要改就连形状一起回 PGF 重核，`yc` 与 `shorten` 的几条
  测试跟着动。
- **三支的比例是照图拟合的**：`Latex` 的 `width_of` 是 `.66`（库里 `width'` 是 `.75`），
  `Triangle` 是 `.84`（库里 `Triangle` 就是 inset 为 0 的 `Kite`，`.5`），`Bracket` 是 `.6`
  （库里那一支没有 `width'`，宽是常数）。改成库里的数会动所有含这三支尖的金样，得重新对着
  手册的图核一遍。

## 下一轮先做哪一件

没有排定的。要接着做，从 `to` 开始：先把它按老式 `to` 的形状重画（长与宽都含 `pt` 常数），
再看 `tests/tips.rs` 里 `to_is_the_barbed_head_and_it_stops_the_line_half_a_width_in` 与该支在
`topics/arrows.md` 的卡要不要重出。

## 验收

三样都干净才算收尾，命令见 `AGENTS.md`；系统 temp 不可写时 `cargo test` 前面加
`TMP=$PWD/target/tmp TEMP=$PWD/target/tmp`。`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs`
逐字节绑定，不能手改，要重出就 `HXS_FILL=1`。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`（手册源码在
  `ref/pgf_3.1.12.tds/pgf/`），CeTZ 是 `ref/cetz-0.5.3/`。这一轮的细节在 `.workbuddy/memory/`
  当天的日志里，该目录不入库。

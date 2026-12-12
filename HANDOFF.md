# 交接

截至 2026-12-13。这一轮换的是 `Hooks` 的尺寸与轮廓，都照库里那一支的声明。

- 长是 `0.75pt + 1.25` 个线宽，声明的 `setup code` 又拿走半个，往后伸的因此是 `0.75pt +
  0.75`；宽写的是 `width' = +0pt 4 -1`，那一处再减一个线宽，合起来正好是 `4 · length`，
  写下的 `length=` 照样带走宽（`libraries/pgflibraryarrows.meta.code.tex:223-250`）。
- 形换了一对椭圆弧：x 半径是长、y 半径是四分之一宽，两只在离正面一个长处相交成尖；`arc=`
  是每只弧各几度。浅于 90 度时弧到不了椭圆最前面，库把尖端拉回 `sin(arc)·length`，这里跟着
  退，墨仍落在端点（`:262-267`、`:307-314`）。`harpoon` 只留上面那只，线端也不再让四分之一
  线宽（`:286`、`:311-314`）。
- 核对的办法是量 PDF 的矢量命令：第 197 页 `\tikz[ultra thick]` 的三支、第 214 页三列
  （0.4 / 0.8 / 1.6pt）的深与高都对得上 4:1，`arc=270` 那一支的 x 跨度正好是两倍长，说明
  背面在离正面一个长处。

动过的：`src/tips.rs`（两张表的 `Hook` 行、`arc_between`、轮廓那一段）、`src/ir.rs`
（`hook_reach`、harpoon 的线端、`TipKind::Hook` 的注）、`tests/tips.rs`（`-Hooks` 的长、宽、
线端，另加一条量形的）、`docs/topics/arrows.md` 的十支形卡（`HXS_FILL=1` 重出）。散文改了
`HELIXLANG.md` §3.1 三处（宽跟着长走、默认尺寸、`arc=`）与 `DESIGN.md` 的「宽是长度的几倍」
「每支尖自己的线端」。金样与教程没动，它们不画 `Hooks`。

这一份只写会变的：停在哪、还差什么、下一轮先做哪一件。能画什么看 `docs/HELIXLANG.md`，
取舍的理由与十二份的分界看 `docs/DESIGN.md`，手册 13–17 章逐例的账看
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。仓库没有远端，commit 号看
`git log -1`。

## 判过的，别再开

- **实心尖的裁量不照库里的 `.25·线宽`**：那一条与摆位绑在一起，不只是个数。摆位要沿曲线退
  `cut` 那么多，裁得多就退得多，弯端上的尖就歪。要照库里的数，得先把 `seats` 走的那一段与线端
  的裁量拆成两件事，那是另一轮的事。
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
- **库里有、这里不画的尖**（`Straight Barb`、`Arc Barb`、`Tee Barb`、`Rectangle`、`Ellipse`
  等）：名字不收，写出来报"不认识"，不拿相近的一支顶上（`DESIGN.md`「老式的那支倒钩」末段）。
  `Bar`/`Bracket` 的尺寸照 `Tee Barb` 改了，名字仍不收。

## 还差什么

都是同一支尖上的账，没有排定要做：

- **`Circle` 的默认尺寸还是照图定的**：表里 `2.4 + 2`（线宽 1 时 5.8），库里的声明是
  `length = +2.39365pt +3.191538`（`:1219`，线宽 1 时 8.24）、`width' = 1`。改它要重核
  `topics/arrows.md` 的十支形与含 `o` 的图。
- **裸 `arrow=end` 走 `Tip::head`**（`geom::head_len` = `6 + 2w`、`0.84` 宽），不查尺寸表，
  与 `defaults` 不同名不同源；手册第 42 页那张小图里 `->` 是倒钩，这一门语言的 `end` 一直是
  三角。两者现在差得更多了（`Triangle` 8.05 × 9.29 对 8 × 6.72）。未动。

## 下一轮先做哪一件

先做 `Circle` 那一件：改两个数与 `width' = 1`，重核 `topics/arrows.md` 的十支形与含 `o` 的图，
金样会跟着动一处。`arrow=end` 那件要先定它与 `Triangle` 的关系，不是改数。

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
  `\pgf@arrow@compute@shortening` 算成 `尖端 − 线端`。
- 量一支尖的真实尺寸，从手册 PDF 里抽矢量命令再量：`python tools/manual.py 214` 看页，
  `pymupdf` 的 `get_drawings()` 给的是 TikZ 自己写下的坐标，比照着图估准。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`（手册源码在
  `ref/pgf_3.1.12.tds/pgf/`），CeTZ 是 `ref/cetz-0.5.3/`。这一轮的细节在 `.workbuddy/memory/`
  当天的日志里，该目录不入库。

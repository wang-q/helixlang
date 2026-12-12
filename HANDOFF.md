# 交接

截至 2026-12-13。这一轮修的是实心尖的线端：线一直画到尖的点上，而那里轮廓宽为零，方的端头
从尖里冒出来，尖看着是平的。

- 实心的尖现在也裁线（`ir::Tip::shorten` 的 `_ if !self.is_open()` 一支，量在 `ir::covered`）：
  侧边从点往后张开 `宽 ÷ 长`，线宽在 `线宽 · 长 ÷ 宽` 之后才整个被包住，线停在那里。默认那支
  `arrow=end` 是 8 长、6.72 宽，线宽 1 时停 1.19，正好在两根侧边的宽度等于线宽处。
- 与 TikZ 差一处，是判过的（见「判过的，别再开」）：库让线停在 `长 − .25·线宽` 处
  （`libraries/pgflibraryarrows.meta.code.tex:975`），深得多。深的那一截同样藏在尖里，但尖是按
  "退到线停处"摆回来的（`tips::seats` 的 `cut`），走的路长，刀口与曲线在弯端上差得就多。
- `tips::shortening` 里"实心非帽尖不裁"那一支删了：画得出墨的尖现在走同一个 `shorten`。
- 代价：弯的端点上尖会歪一两度。`bend (0,0) (10,0) angle=60` 的那一支量到 2°（`tests/arrows.rs`
  的容差因此从 0.01 放到 0.03）：开口的尖本来就是这么摆的，一直带着这个差，实心的这一轮才带着
  它走同样的路。

动过的基准与图：`tests/golden/primer.svg`（弯头上那一支的刀口与 0.01 的转角）、
`docs/topics/` 三页（arrows、coordinates、paths）、`docs/tutorials/` 三张 PNG。散文改了
`DESIGN.md` 的「每支尖自己的线端」「尖填什么色」与链尾那一段，`HELIXLANG.md` §3.1 与「源码的
分工」，`topics/arrows.md` 那一节改名成「尖把线停住」。测试改五处：`tests/tips.rs` 两条
（默认头停 1.19、实心叠尖的 `.` 现在移线）、`tests/tip_ink.rs` 一条数（框到 100.0）、
`tests/arrows.rs` 的容差，`tests/loop.rs` 与 `tests/tutorials.rs` 改成量尖的尖端——线自己让出了
一截，压在边框上的是尖。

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

- **`Hooks` 的默认尺寸与轮廓都不照库里的声明**：库里那一支是 `length = 0.75pt + 1.25`、
  `width' = 0pt 4 −1`（`libraries/pgflibraryarrows.meta.code.tex:223-226`），弧画在一个 x 按
  `length`、y 按 `0.25·width` 缩放的单位圆上（`:307-311`），默认那支因此是 2.83 深、10.33 高的
  一条扁弧。这里 `tips::outline` 的 `Hook` 取 `r = length / 2`，默认长 10.33、深 5.17、高 10.33：
  看着像同一支，写下的 `length=` 却差得更远（`Hooks[length=20]` 在这边是直径 20，库里是深 20、
  高 79）。改它要换成库里的两个数与椭圆弧，金样会跟着动。
- **`Circle` 的默认尺寸还是照图定的**：表里 `2.4 + 2`（线宽 1 时 5.8），库里的声明是
  `length = +2.39365pt +3.191538`（`:1219`，线宽 1 时 8.24）、`width' = 1`。改它同样要重核
  `topics/arrows.md` 的十支形与含 `o` 的图。
- **裸 `arrow=end` 走 `Tip::head`**（`geom::head_len` = `6 + 2w`，`0.84` 宽），不查尺寸表，
  与 `defaults` 不同名不同源；手册第 42 页那张小图里 `->` 是倒钩，这一门语言的 `end` 一直是
  三角。两者现在差得更多了（`Triangle` 8.05 × 9.29 对 8 × 6.72）。未动。

## 下一轮先做哪一件

先做 `Hooks` 那一件：它不只是尺寸，`length=` 的含义与 TikZ 不同，是这一层唯一的语义分叉。
轮廓换成库里的椭圆弧、默认数换成 `0.75pt + 1.25` 与 `width' = 0pt 4 −1`，画出来的默认图会变
矮一些，但 `length=` 从此与手册同义。`Circle` 与 `arrow=end` 排在它后面。

## 验收

三样都干净才算收尾，命令见 `AGENTS.md`；系统 temp 不可写时 `cargo test` 前面加
`TMP=$PWD/target/tmp TEMP=$PWD/target/tmp`（这台机器要加，否则 `tests/cli.rs` 全部报"建不了
临时目录"）。`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改，要重出就
`HXS_FILL=1`。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
  十六种 tip 的声明在 `libraries/pgflibraryarrows.meta.code.tex`（`Latex` `:810`、`Kite`
  `:1032`、`Circle` `:1217`、`Arc Barb` `:334`、`Tee Barb` `:440`，别名表在 `:1587-1601`）；
  `angle` 与 `length'` 这类三参数键的读法在 `basiclayer/pgfcorearrows.code.tex:26-100`；
  线端（`\pgfarrowssetlineend`）的语义在 `basiclayer/pgfcorearrows.code.tex:77-78`，裁多少由
  `:795-820` 的 `\pgf@arrow@compute@shortening` 算成 `尖端 − 线端`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`（手册源码在
  `ref/pgf_3.1.12.tds/pgf/`），CeTZ 是 `ref/cetz-0.5.3/`。这一轮的细节在 `.workbuddy/memory/`
  当天的日志里，该目录不入库。

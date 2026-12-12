# 交接

截至 2026-12-12。这一轮把三支照图拟合的尖换回库里的声明，并修了 `angle=` 的半角。

- `Latex`：`width'` `.66` → `.75`，长从 `4.8 + 5.4` 回到 `3pt + 4.5`（`:812-813`）。那一行原先
  是照 `Kite` 抄的，`3.6pt + 5.4` 才是 `Kite` 的数（`:1034`）。
- `Triangle`：从 `6 + 2`、宽 `.84` 换成 `Stealth[inset=0, angle=60:2.7pt 3.6]`（`:1593`），由新
  的 `tips::triangle` 造：长 `cos 30° × (2.7pt + 3.6 线宽)`、宽就是那一段。线宽 1 时 8.05 长、
  9.29 宽，比 `Stealth`（10.83 × 8.12）短而宽。
- `Bar` 与 `Bracket`：同一支 `Tee Barb`，宽都是 `3pt` 加 4 个线宽（`:443`、`:1596-1597`）。
  `Bracket` 的长 `0.75pt + 1`、`inset` 等于长（`inset'=0 1`），线宽 1 时 2.58 长、10.33 宽；
  `Bar` 是它的长度零。
- `angle=角度:长度` 原先按整角取余弦、按半角取正弦，两个数不是同一支形；现在都按半角
  （`basiclayer/pgfcorearrows.code.tex:568-577`），`angle'=` 同样（`:579-585`）。`Triangle` 的
  60° 就靠这一条。
- 尺寸表因此改成三份数：长一份（`dim` + 线宽倍数）、宽一份（绝对项 + 长度的倍数 + 线宽的
  倍数）。`width_of` 仍是宽那一份里"长度的倍数"，为零的尖不让 `length=` 带走宽。

金样只动了 `docs/topics/arrows.md` 六张（十支形、哪一端、叠起来、转向、曲线上的尖），都没有
出框。测试：`tests/tips.rs` 里 `angle` 与 `Latex` 两个数按新的写，另加一条
`three_tips_are_sized_as_the_library_declares_them`。

上一轮把度量收成一套：一厘米六十像素，即 152.4 dpi，1pt 是 2.11，1mm 是 6。`PT` 只有
`src/units.rs` 一份（`MM` 也在那里），箭头尺寸表整张乘 `PT ÷ (4/3)`。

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
- **库里有、这里不画的尖**（`Straight Barb`、`Arc Barb`、`Tee Barb`、`Rectangle`、`Ellipse`
  等）：名字不收，写出来报"不认识"，不拿相近的一支顶上（`DESIGN.md`「老式的那支倒钩」末段）。
  这一轮 `Bar`/`Bracket` 的尺寸照 `Tee Barb` 改了，名字仍不收。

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
  三角。这一轮 `Triangle` 改名成库里的形状之后，两者差得更多了（8.05 × 9.29 对 8 × 6.72）。
  未动。

## 下一轮先做哪一件

先做 `Hooks` 那一件：它不只是尺寸，`length=` 的含义与 TikZ 不同，是这一层唯一的语义分叉。
轮廓换成库里的椭圆弧、默认数换成 `0.75pt + 1.25` 与 `width' = 0pt 4 −1`，画出来的默认图会变
矮一些，但 `length=` 从此与手册同义。`Circle` 与 `arrow=end` 排在它后面。

## 验收

三样都干净才算收尾，命令见 `AGENTS.md`；系统 temp 不可写时 `cargo test` 前面加
`TMP=$PWD/target/tmp TEMP=$PWD/target/tmp`。`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs`
逐字节绑定，不能手改，要重出就 `HXS_FILL=1`。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
  十六种 tip 的声明在 `libraries/pgflibraryarrows.meta.code.tex`（`Latex` `:810`、`Kite`
  `:1032`、`Circle` `:1217`、`Arc Barb` `:334`、`Tee Barb` `:440`，别名表在 `:1587-1601`）；
  `angle` 与 `length'` 这类三参数键的读法在 `basiclayer/pgfcorearrows.code.tex:26-100`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`（手册源码在
  `ref/pgf_3.1.12.tds/pgf/`），CeTZ 是 `ref/cetz-0.5.3/`。这一轮的细节在 `.workbuddy/memory/`
  当天的日志里，该目录不入库。

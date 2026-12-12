# 交接

截至 2026-12-12。这一轮定的是 `arrow=end` 与 `Triangle` 的关系：**不合并**，两者是同一段轮廓
的两套比例。

- 轮廓同是 `TipKind::Triangle`；`end` 是 `6 + 2·线宽` 长、`0.84` 倍宽（顶角 `2·atan(0.42)`，
  约 45.6°），`Triangle` 是库里 `angle=60:2.7pt 3.6` 那一次走（顶角 60°，宽比长还大）。线宽 1
  时 8 × 6.72 对 8.05 × 9.29。
- 不合并的理由：`end` 不是一支尖的名字，是"这一端有默认那支头"；TikZ 没有 `end`，它的 `->`
  是倒钩（这里的 `to`），也没有拿它当默认。所以默认头是这门语言自己的选择，库里没有声明可查；
  借 `Triangle` 的数只是拿一对同样没有出处的数换掉旧的一对，还要换掉每一张画了裸 `arrow=end`
  的图（`figures/primer.hxs` 的弯头、教程 01/02/04 三张 PNG）。`Tip::head` 留着旧数另有一条
  用处：尖出现之前写的图，画出来一字不差。
- 数的来路也不同：默认头的宽跟着长走（`width_of = 0.84`，与 `Stealth` 的 `.75` 同一种写法），
  `Triangle` 的宽由 `angle` 那一次走定下，`width_of` 是零。同一段轮廓配两套数不算重复，`Bar`
  与 `Bracket` 就是这样共用一支 `Tee Barb` 的。

动过的：`src/ir.rs`（`Tip::head` 的注）、`src/geom.rs`（`head_len` 与 `ARROW_HEAD_HALF` 的注、
`End` 的注：尺寸归尖，不归端点）、`tests/tips.rs`（新加 `the_default_head_is_not_the_triangle_
the_library_names`，把两套数与两个顶角都钉住）、`docs/DESIGN.md`（新一节「默认那一支」、
「宽是长度的几倍」的倍数表补上 `.84`）、`docs/HELIXLANG.md`（§3.1 的默认尺寸与「源码的分工」
两处）、`docs/topics/arrows.md`（「哪一端」里那句"默认的 `Triangle`"）。**图一个字节没动**：
金样、卡片、教程 PNG 都不变，`Tip` 的数没改。

这一份只写会变的：停在哪、还差什么、下一轮先做哪一件。能画什么看 `docs/HELIXLANG.md`，
取舍的理由与十二份的分界看 `docs/DESIGN.md`，手册 13–17 章逐例的账看
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。仓库没有远端，commit 号看
`git log -1`。

## 还差什么

没有待办。尖这一路的四件（实心尖的线端、`Hooks`、`Circle`、默认头）都做完了，剩下的都在下面
「判过的」里。要再开一件，先得有一个新的判据——某支尖在手册上量出来与这里差多少、或哪条语法
与 `HELIXLANG.md` 对不上——否则就是在判过的条目上重走一遍。

## 判过的，别再开

- **`end` 不是 `Triangle` 的别名**：见开头三条。要改成别名，就是换掉所有默认箭头的图，那得有
  一个比"两个名字合一"更重的理由。
- **实心尖的裁量不照库里的 `.25·线宽`**：那一条与摆位绑在一起，不只是个数。摆位要沿曲线退
  `cut` 那么多，裁得多就退得多，弯端上的尖就歪。要照库里的数，得先把 `seats` 走的那一段与线端
  的裁量拆成两件事，那是另一轮的事。`Circle` 也在这条里：实心的它停在 `covered` 算出的那一点，
  不照库里 `length − 0.5·线宽`，差的半条线宽埋在圆里。
- **弯端上的尖歪一两度**：`bend (0,0) (10,0) angle=60` 量到 2°（`tests/arrows.rs` 的容差因此是
  0.03），根子同上——`tips::seats` 从裁过的端点沿 `geom::curvature` 的半单位平均走回来，走得
  越长差得越多。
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

## 下一轮先做哪一件

没有排好的。接手时先跑一遍验收，再读 `DESIGN.md` 的判过表；真有新判据再开。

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
  `pymupdf` 的 `get_drawings()` 给的是 TikZ 自己写下的坐标，比照着图估准。量圆看 211 与 212 页
  （有/无 `[open]` 两张表）；`get_drawings()` 的 `rect` 是路径的框，不含描边，所以量出来的是
  `length − 线宽`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`（手册源码在
  `ref/pgf_3.1.12.tds/pgf/`），CeTZ 是 `ref/cetz-0.5.3/`。这一轮的细节在 `.workbuddy/memory/`
  当天的日志里，该目录不入库。

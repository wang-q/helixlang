# 交接

截至 2026-12-12。这一轮把 `to` 换成库里那一支：老式倒钩，两支三次曲线、圆端帽圆折角，尺寸全按
`t = 0.28pt + 0.3 × 线宽` 写——长 `3.75t`、宽 `8t`、笔 `0.8 × 线宽`（`tips::barb`）。此前它是
两道直线配一个斜接：线宽 1 时长 12.4、宽 2.4，斜接顶出点外 5.19；现在是 3.34 长、7.12 宽的两支
宽钩，线停的位置也从"点后半个线宽"变成库里记的 `0.21pt + 0.625` 个线宽（`ir::Tip::shorten` 的
`to` 那一条答 `0.2 × length`，即 `0.75t`）。同一处核了名字：`To` 归 `Computer Modern
Rightarrow`，`Straight Barb` 不再当 `to` 的别名、写它报不认识——现在 `to` 是弯的，顶不了那支
直臂的。理由在 `DESIGN.md`「老式的那支倒钩」与「宽是长度的几倍」，语法在 `HELIXLANG.md` §3.1。

金样动了 `docs/topics/arrows.md` 四张（十支形、哪一端、叠起来、线停在哪一支）与
`docs/topics/nodes.md` 一张（锚点在边框外面），都没有出框。测试跟着动的：`tests/tips.rs` 一条
重写并新增一条（大小写与不收的名字）、`tests/tips_when.rs` 两条按新的 `lead`（半个笔）改、
`tests/quick.rs` 里叠三支那条的 y 下限从 2.0 降到 1.0（尖短了，三个叠起来够不着那么远）。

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
  等）：名字不收，写出来报"不认识"，不拿相近的一支顶上。这一轮把 `Straight Barb` 从 `to` 的
  别名里摘掉，就是这条判据执行的结果（`DESIGN.md`「老式的那支倒钩」末段）。

## 还差什么

都是同一支尖上的账，没有排定要做：

- **三支的比例是照图拟合的**：`Latex` 的 `width_of` 是 `.66`（库里 `width'` 是 `.75`），
  `Triangle` 是 `.84`（库里 `Triangle` 是 `Stealth[inset=0, angle=60:2.7pt+3.6]`，
  `pgflibraryarrows.meta.code.tex:1593`），`Bracket` 是 `.6`（库里那一支是
  `Tee Barb[inset'=0 1, length=0.75pt+1]`，没有 `width'`）。改成库里的数会动所有含这三支尖的
  金样，得重新对着手册的图核一遍。
- **裸 `arrow=end` 走 `Tip::head`**（`geom::head_len` = `6 + 2w`，`Triangle`），不查尺寸表，与
  `defaults` 表不同名不同源；手册第 42 页那张小图里 `->` 是倒钩，这一门语言的 `end` 一直是
  三角。未动。

## 下一轮先做哪一件

没有排定的。要接着做，从那三支拟合的比例开始：先把 `Triangle` 按 `Stealth[inset=0,
angle=60:2.7pt 3.6]` 重算（长 `cos 60° × (2.7pt + 3.6 线宽)`、宽同数），再看 `Latex` 与
`Bracket`，每一支都要重出 `topics/arrows.md` 的卡并对着手册的图核。

## 验收

三样都干净才算收尾，命令见 `AGENTS.md`；系统 temp 不可写时 `cargo test` 前面加
`TMP=$PWD/target/tmp TEMP=$PWD/target/tmp`。`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs`
逐字节绑定，不能手改，要重出就 `HXS_FILL=1`。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
  老式 `to` 的声明在 `basiclayer/pgfcorearrows.code.tex:1143-1169`，`To /.tip` 的两次定义在
  `:1170`（基础层）与 `libraries/pgflibraryarrows.meta.code.tex:1598`（`arrows.meta`）；手册
  217 页明说 `To` 是 `Computer Modern Rightarrow` 的简写。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`（手册源码在
  `ref/pgf_3.1.12.tds/pgf/`），CeTZ 是 `ref/cetz-0.5.3/`。这一轮的细节在 `.workbuddy/memory/`
  当天的日志里，该目录不入库。

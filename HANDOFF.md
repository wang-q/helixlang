# 交接

截至 2026-12-10，最后一次改语言是 `c27bb02`，最后一次动文档是 `baee5fb`。仓库没有远端，
历史都在本地。

这一份写四样：能画什么、这一轮停在哪、还差什么、下一轮先做哪一件。语法与边界见
`docs/HELIXLANG.md`，取舍的理由见 `docs/DESIGN.md`，手册那三章逐个例子的账见
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。

## 现在能画什么

- **坐标**：绝对、极坐标、`+` / `++`、坐标自己的 `[shift=]`、`turn`（同一句里，或从
  上一条语句的末端起笔）、`!t!`、形状的方位词与 `(名字.角度)`、`at(path, t)`、`meet`
  （两圆、圆与线、两线）。
- **路径**：`line`（含 `|-` / `-|` 的拐弯）、`curve`、`bend`、`arc`、`parabola`、
  `sin` / `cos`、`rect`、`circle`、`ellipse`、`grid`、`brace`、`edges`（一个起点挂几条边），
  加 `close` 与 `corner=`。
- **形状**：`size=` / `r=` / `min=` / `inset=` / `through=` / `anchor=` / `fit` / `rotate=`；
  框里的字 `text=`（`\n` 分行，`align=` 说靠哪一边）/ `math=`、`cut=` / `face=` / `font=`。
- **描边与填充**：`width=` / `dash=` / `dashphase=` / `cap=` / `join=` / `miterlimit=` /
  `arrow=` / `double=` / `core=` / `centers=` / `fill=` / `fill=a..b` / `shadeangle=` /
  `fillrule=` / `opacity=`。
- **文字与组织**：`text` / `math` / `row`、`sloped` / `above=` / `below=`；`group`
  （`rotate=` / `scale=` / `shift=` / `clip=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或
  `--engine krilla`，独立 crate `tools/svg-pdf`）。

## 这一轮

十一次提交：`2da7d90` 形状自己的 `rotate=`，`efbfba3` `line` 里的 `|-` / `-|`，
`0d13d92` `grid` 的相位与 `spacing`，`3cc0107` `turn` 接上一条语句，`7abc661`
`docs/topics/shapes.md` 与手册第 17 章的账，`4ff1461` 判 `edge` 与 `pin=`（不动代码），
`c27bb02` 多行的框与 `align=`，`244b87e` 教程的散文对一遍（不动图），`00df436` 五篇教程
对着手册的图与 TikZ 源码再核一遍，改正二十来处说法、三张图，`6d67242` 补一句：扇形那支绿是
借 `match` 的，不是调色板给"角"起的名，`189c183` 把圆挪到刻度前面（`1` 不再被圆周穿过），
`baee5fb` 把 x 轴刻度往下让 4px（分数的底色不再切轴）。
前四件的理由分别在 `DESIGN.md` 的「形状自己转：轴是它站的那个点」「直角拐弯的一步是两段
直线」「`grid`：相位两种，末边不硬补」「`spacing` 是语句不是键」「`turn` 跨语句：记一对
末端与切向」；图在 `topics/coordinates.md` 的「形状自己转」「四个形状一张图」「拐过来的
下一步」与 `topics/paths.md` 的「直角拐弯」「网格」。

十一次的证据各不同：`rotate=` 是新增，不碰既有句子；`|-` 那一次把「四个形状一张图」的两行
源码从手写拐点改成拐弯写法，SVG 一个字节没动；相位那一次给三张既有网格加 `phase=corner`，
五份金样仍是原样；`turn` 那一次只在 `topics/coordinates.md` 里多一张图，其余卡与五份金样
零字节变化——不以 `turn` 起笔的语句，编译出来的路径与从前一样；`shapes.md` 是新页，十六张
图都是新写的，另外两页与五份金样零字节变化；判 `edge` 那一次不动代码，只在 `paths.md` 的
「挂几条」添一张卡；多行那一次只在 `topics/shapes.md` 里多一张卡，单行的框仍走原来那条路，
五份金样与另两页零字节变化；教程那一次只改散文，六篇的 `.hxs` 与 `.png` 一个字节没动；
最后那一次是对着 `pgfmanual.pdf` 的图与 `…tutorial*.tex` 的源码核的，改的是三张图里的
颜色与直角（`match` 的扇形、`warm` 的 A、不磨角的非终结符）与若干句"源码里并不是这么写"，
`tests/tutorials.rs` 的 04 那条跟着钉住"非终结符 radius == 0"。`189c183` 只动第 1 篇：
圆从句首挪到刻度前面，重出一张 PNG，其余四篇的 `.hxs` 与 `.png` 零字节变化，添的那条断言
守的是图元次序，不比对像素。`baee5fb` 也只动第 1 篇：x 轴刻度的 `lab` 从 `cy - 16` 挪到
`cy - 20`，重出一张 PNG，新断言守的是"刻度底色不得跨过水平轴"。

`turn` 这一件顺带纠了一处账：手册 §13 那组五例只有 `bend` 与 `plot` 两例能画（另两例把
`[turn]` 写作弧后面与 `controls` 里），13 章因此是 36 / 12；先前按四例算出的 38 / 10 是错的。

`7abc661` 是两件一起：第 17 章按 `codeexample` 数完（128 例，当时数成 49 画得出来、79 不可，
这一轮复议成 54 / 74），以及照着那 49 例写的十六张卡。口径两条写在
`09-chapter-account.md`：另一条 `text` 写出来的标注算同一张图（`label=` 的方位与距离，这是
`DESIGN.md` 的「画与标注分开」）；`foreach` 只在它自己是那一例的题目时才算不在语言里。

写「框里的字」时碰上一处静默降级：形状 `text=` 里的 `\n` 会原样写进 `<text>`，量一行、看
两行。当时改成报错（`HELIXLANG.md` §2.5、`DESIGN.md` 的「等一个触发」各一行）。

判 `edge` 与 `pin=` 这一件没有改语言，改的是账与取舍：两件都判过不做，理由写在 `DESIGN.md`
的「`edge` 与 `pin`：判过不做」。`edges` 本来就是 `edge` 那条语句：本轮用 `edges` 重画了手册
257 页那节的第一例（四个字母与六条边），五个箭头的落点与那条虚线都对得上；`pin=` 要三条语句
换一个键，还要把标注挂回形状。账因此复议：17 章从 49 / 79 改成 54 / 74（概览 2 例与基本语法
3 例挪进能画，引号那 5 例仍在缺口）。

`c27bb02` 补的是上一轮那个报错：形状 `text=` 里的 `\n` 现在断行，与一条 `text` 语句同一对
字符、同一个行距，框按行数长高；新键 `align=` 收 `left` / `center` / `right`，默认中正。
两处踩过的写进了 `DESIGN.md` 的「多行的框」：首行基线要按 `(down − up)/2 + 行距` 落（漏了
那个 `+ 行距`，两行字挂在框外），转过的框里每行的偏移要从框心算（绕自己转则基线不跟着转）。
账不动：第 17 章「字的排版」那 6 例以前用一个框加两条 `text` 拼，现在一条语句就够，画出来
是同一张图。

`244b87e` 把六篇教程重新对了一遍语言：01 的"没有极坐标、没有 `++`、没有 `clip`、`text` 只
排一行"，02 的"`xshift` 没有对应的词、`auto` 那一套（含 `pos=`）没有"，03、03b 的"对齐与
断行也没有"，03b 的"`meet` 不算两条线、坐标算子里没有'转'"，04 的"`-|` 展开成四个点"，都
换成了现在的说法；README 里第 1 章后半那七节从"还没有这些能力"改成"有能力、那七节的小图
还没画"。同一次里把测试条数与 02 的源文件行数对到现在的值。

`00df436` 换了个方向：不是核"语言有没有这个能力"，是把每篇的说法对回源码，再把编出来的
图与 `pgfmanual.pdf` 第 31、50、62、67、70 页的图摆在一起看。二十来处说法与源码不符，没有
一处是能力不够：01 的 `\draw (p) -- (t)` 根本不存在（源码是 `\draw (0,0) -- (t)`，就是那条
射线），`important line` 是 `very thick` 1.2pt 而不是 0.8pt；02 的 `below=of` 在这张图里带着
`on grid`，量的是中心距；03 的 `\draw [output]` 是两条不是一个折线，`rand` 有
`\pgfmathsetseed{1}` 钉着，不是"每次编译都换样子"；03b 的 `\A` 用了十四次不是十处，说明是
七块不是六段；04 的第 12 格是空格子不是下划线，折角十个不是七个。三张图跟着改：扇形与
`α` 换成原图的绿（橙留给正切线）、03b 的 A 换成橙（原来与 L 同色）、04 的非终结符去掉圆角
（源码是 `rectangle`）。

这一轮的方法值得记：**颜色也在源码里**（`\colorlet{anglecolor}`、`\def\A{\textcolor{orange}}`、
`nonterminal` 是 `rectangle` 还是 `rounded rectangle`），印出来的图用来核位置与字距，不用来
替代源码。README 的「加一篇的步骤」第一条按这个改了半句。

`baee5fb` 之后还有一次改动，撤了。它要给 `math` 补纵向锚：`valign=base|middle|top|bottom`，
有 `bg=` 时锚量白底的边；01 的 x 轴刻度因此从 `cy - 20` 回到 `cy`，y 轴四个数字用
`anchor=e valign=middle` 竖直居中。用户中断了这一轮，四个文件（`compile.rs`、01 的 `.hxs`
`.md` `.png`）已 `git checkout` 回 `baee5fb`，工作区干净。

`189c183` 与 `baee5fb` 都在挪同一个位置上的数：先把圆挪到刻度前面，再把 `lab` 从
`cy - 16` 挪到 `cy - 20`。改完图好看一点，语言没动。缺的那块在手册第 17 章 "Nodes and
Edges" 的 §17.5 "Positioning Nodes"：`anchor=` 一个词管九个点，`above` / `below` 是它的糖
（`tikz.code.tex:1008` 里 `above` 就是 `\def\tikz@anchor{south}` 再加一段位移）。我们这边
`text` 把两维拆成 `anchor=`（横向）与 `valign=`（纵向），形状的 `anchor=` 有九点，`math`
只有横向。

## 还差的

- **手册 13–15、17 章剩下的**都记在 `09-chapter-account.md`（哪一例、几条），判过不做的在
  `DESIGN.md` 的「刻意不跟 TikZ 的地方」。13 章剩的两例要先动结构（`[turn]` 接在弧后面、
  写在 `controls` 里）；17 章的 74 例缺得最成片的是 引号写法的标注（10）、`remember picture`
  （11）、折行 `text width=` 与要它的 `align=flush*` / `justify`（8）、`on grid` 一族（9）、
  `pin=`（5），另有 `tabular`、`node halign header`、`text height` 各 1。`anchor=` 的九点与
  `above` / `below` 一族是这一轮才认出的缺口，账里散在 Positioning 那几节，此前没单列。
  `edge` 与 `pin=` 判过不做，理由在 `DESIGN.md` 的「`edge` 与 `pin`：判过不做」。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**：两条都写着「等 `pdf.rs`」（一条是
  `arc_to_cubics` 的非弧入参，一条是改名），而 PDF 走 SVG → 浏览器 / krilla，IR 不再出 PDF，
  `hxs --pdf` 也判过不做。要么删两条，要么给改名另找一个触发条件——改名本身还值得做，只是
  不该等 `pdf.rs`。
- **两条提交标题是坏的**：`53df6ed`（379 字符）、`073207d`（406 字符）。`git commit -F` 的
  文件里 subject 后缺一个空行，git 把正文当成了标题。改要 rebase、hash 会变；没有远端，
  代价小，等决定。

## 下一轮的候选

- **节点的锚与 `above` / `below`（下一轮第一件）**。手册第 17 章 §17.5 "Positioning Nodes"
  （`\label{section-nodes-anchors}`）：`anchor=` 收九个点（`north`、`north east`、`base`、
  `mid` 等），`above` / `below` / `left` / `right` / `above left` 是 `anchor=south` 一类的糖，
  另带一段位移。要判三件：① 语言里用一个 `anchor=` 管两维（贴 TikZ），还是保持 `anchor=`
  （横向）加 `valign=`（纵向）两套词、只把 `math` 缺的纵向补上；② `above=` / `below=` 现在
  在 `text` 上是路径法向的像素位移，与 TikZ 同名不同义，做糖要先解决这个名字；③ 有 `bg=`
  时锚量白底的边还是字墨的边。按用户的意见，先在 `docs/topics/` 新建一页（候选名
  `nodes.md`）把这一节的图与说法立起来，再改代码；这一页与 `shapes.md` / `paths.md` /
  `coordinates.md` 并列，图照旧由 `tests/topics.rs` 绑定。
- **折行 `text width=`**（要先把中西文切一刀）。多行已经能写，缺的是"这段多宽"这个
  输入：给形状 `text width=`，行宽定死，字在里面断开，`align=left` / `right` / `center` 才
  真正有用（`flush*` 与 `justify` 是断开之后右边怎么参差）。中文断行是另一件事（避头尾表、
  标点不能起行），可以先把西文按空格断开、中文整段不断做出来，说清哪一半成立。账里折行
  这一片 8 例，`tabular` 与 `node halign header` 另算（`09-chapter-account.md`）。
- **引号写法与 `label` 的变体（15 例）判一次**（半天，只出结论）。它们是同一层语法糖：
  把字放在键的位置上，隐藏 `label=`。账里仍记缺口，但图另写一条 `text` 就有；判过不做就
  把 `quotes` 那一行从「等一个触发」挪进「刻意不跟」，账里这 15 例随之挪进能画。
- **半天杂事**：两条坏提交标题（rebase，hash 变，无远端）；§9.1 那两条；`README.md` 与
  `AGENTS.md` 里过时的说法核一遍；第 16 章（箭头，190–222 页）还没数。

**明确不做**：自定义坐标系（要执行代码的钩子，与「坐标编译期折成数」冲突）、通用路径交点
（采样答案随步长抖，与逐字节金样冲突）、`hxs --pdf`（`svgpdf` 的输入仍是 SVG 文件，省不掉
一次序列化）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时；Windows 读 TMP / TEMP，不读 TMPDIR
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ cargo fmt && cargo clippy --all-targets
$ python tools/manual.py 147 --panels          # 对照手册时
```

改完 `docs/topics/*.md` 里的图必须跑一次 `HXS_FILL=1`，SVG 由 `tests/topics.rs` 逐字节
绑定，不能手改。44 个测试目标全绿是现在的基线。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 这一轮的细节（字体度量、PDF 两条路的实测、krilla 的坑）在
  `.workbuddy/memory/2026-12-10.md`，该目录不入库。

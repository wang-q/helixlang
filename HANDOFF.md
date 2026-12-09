# 交接

截至 2026-12-10。仓库没有远端，历史都在本地。语法以 `docs/HELIXLANG.md` 为准，
取舍的理由在 `docs/DESIGN.md`，说明文怎么写见 `docs/WRITING.md`。

## 这一轮落了什么

- **相对坐标 `+` 与 `++`**（本次提交）。`line` 的折线逐点从前一点量，`++` 走完更新
  基准点、`+` 不更新；`curve` 的四个点按手册三条基准（首控制点量起点、次控制点量终点、
  终点量起点）；`bend` 只收终点；`edges` 的一臂从块头起点量。只在一条路径内，
  `[relative]` 那种跨语句的作用域不收。
- **`cut=bold-italic` 作形状键**（`073207d`）。连字符两侧都是字母时并进一个词，`-` 后是
  数字仍是负号。行内 `{cut=bold-italic}` 本来就没坏，坏的是词法那两个出口不一致。
- **斜体换字面**（`96c040a`）。Arimo / Tinos 两族，八份子集与 Arial / Times New Roman
  逐字同宽；斜体不是把正体歪一下。
- **出图三条路**。SVG 是金样；PNG 默认浏览器、`--engine resvg` 给没有桌面环境的机器；
  PDF 默认浏览器、`--engine krilla`（独立 crate `tools/svg-pdf`，不进 `helixlang` 的
  依赖）。PDF 不作金样：页面尺寸随引擎变。
- **第 13 章的例子账**。手册这一章 50 个 `codeexample`，能写 21、不做 28、部分 1。
  最大的一块是相对坐标 10 例，已经补上；剩下的是通用交点 5 例、三维与重心 4 例、
  等价写法 5 例。`docs/topics/coordinates.md` 现有 17 张卡，新增 `### 一步一步`、
  `### 多边形的顶点` 与 `### 连两个形状`（手册 141 页椭圆+圆那幅的替身：没有 `ellipse`，
  换成矩形与圆，只讲两端各裁到边界），`### 垂足` 按手册口径重画。
- **`tools/manual.py`**。`python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，
  `--find "…"` 搜词。依赖 `pymupdf`。
- **`dot` 要开墨**。`point … dot` 是"画这一个点"，写了 `dot` 却既无 `fill=` 也无 `stroke=`
  时报错，口径与 `arrow` 要 `stroke=` 相同；不写 `dot` 的 `point` 仍是一个地方。
  同时删掉 `svg.rs` 里两处 accent 兜底（点与箭头各一处）：谁也没写的颜色不是默认值。
  `dot` 本身颜色取 `fill` 优先、其次 `stroke`，仍是原来那条次序。
- **`AGENTS.md` 与 `docs/WRITING.md`**。前者是接手入口，后者是散文的规矩；`## 对照参考`
  五条写的是画图前先渲手册页、分清照抄构图与按语义自排。

## 未决

- 两条提交标题是坏的：`53df6ed`（379 字符）、`073207d`（406 字符）。`git commit -F`
  的文件里 subject 后缺一个空行，git 把整段正文当成了标题。改要 rebase、hash 会变；
  没有远端，代价小，等决定。
- 相对坐标还差一项 `turn`（顺着上一段的走向走）。它要的是末端切向而不是点，每种语句
  都得报告自己的切向，`-|` 也要从坐标算子变成一段路径。没有图真需要它之前不做。
- **默认墨**：`stroke` 与 `fill` 都不写、也没有 `text=` / `style=` 的图元语句，现在照样
  什么都不画。语料里 178 条路径/形状语句中 0 条这样写，所以两种做法都不动已有图：
  一是条件默认描一条 `stroke=text`（对上 TikZ 的 `\draw`，`stroke=none` 成了唯一说
  "只给几何"的写法），二是只加诊断（写了却看不见就报错，语言里仍留着看不见的语句）。
  两者选一之前不动。`dot` 与 `arrow` 已经按"要墨就报错"走，不等这一条。

## 下一轮的候选

- **直线与直线的交点**。圆与圆、圆与直线已有闭式解；两条直线更简单，加上之后画垂足、
  中线这类图不必再摆辅助线。
- **小件**：`hit=`、`ellipse`、`row` 混排、`join=`、`brace`、`node distance`。先做哪个
  看有没有一张图等着用，不要按清单顺序补。
- **明确不做**：自定义坐标系（要执行代码的钩子，与“坐标编译期折成数”冲突）、通用路径
  交点（采样答案随步长抖，与逐字节金样冲突）、`hxs --pdf`（`svgpdf` 的输入仍是 SVG
  文件，省不掉一次序列化）。

## 验收

```console
$ cargo test                                   # 系统 temp 不可写时，把 TMP 与 TEMP 指到仓库 .tmp
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ cargo fmt && cargo clippy --all-targets
$ python tools/manual.py 147 --panels          # 对照手册时
```

改完 `docs/topics/*.md` 里的图必须跑一次 `HXS_FILL=1`，SVG 由 `tests/topics.rs` 逐字节
绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；源码在
  `ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tikz-coordinates.tex`。
- 这一轮的细节（字体度量、PDF 两条路的实测、krilla 的坑）在
  `.workbuddy/memory/2026-12-10.md`，该目录不入库。

## 这一轮踩过的

- 提交信息写成文件再 `git commit -F`，subject 后留一个空行；否则整段正文会顶掉标题。
- 不发明语法。`ref/` 里有 TikZ 与 CeTZ 的源码，先看它们怎么定形态，再落笔。
- 说“没有图、没有测试、做不到”之前，先 grep `docs/topics/` 与 `tests/`。凭印象判过
  一次 `-|` 零张图，实际 `### 两条线的十字` 就是它。
- 画与手册对应的图，先用 `tools/manual.py` 渲那一页。示例常常画不出自己正文里那句话，
  这时自己排一张，并在提交信息里写明偏离在哪。

# AGENTS.md

HelixLang：`.hxs` 声明式作图语言 → IR → SVG / HTML。几何、字宽、行的摆放都来自文件自己的
`let` 与调用方传入的数据；crate 不认识任何应用层，也没有窗口与 GPU。

## 语言

- 与用户交流、写文档（`HANDOFF.md`、`docs/`）：中文。`README.md` 是给仓库外人看的，写英文。
- 提交信息：英文，标题与正文都是。中文标题从 `4ff1461` 起有一批，是那一下午漂移出来的，
  不为此重写历史；往后照英文写。
- 代码注释（`//!`、`///`、`//`）：英文。`src/calc.rs`、`src/vars.rs` 里早先写的中文注释
  不必为语言重写。
- 报错信息：中文。它是给写图的人看的，写图的人写的是中文。

## 原则

**先想再写。** 不确定就问，别先动手再解释。同一件事有两种做法时，先把两种说出来再挑。
"加在哪个文件"、"新建还是改现有那页"、"要不要动旧判据"，都属于这一种，先问再写。

**简单优先。** 只加被要求的那一种能力，不做"以后也许用得着"的开关与抽象。同一个模式写到
第三处才抽出来。

**只改要改的。** 不顺手重排相邻的代码与散文。自己的改动留下的死代码、过期说法、指向旧名字的
引用，同一批清掉。

**先说要怎么验。** 一步以上的事，先写"做什么 → 怎么知道做对了"；加能力先写测试。

## 硬性要求

- 交出去之前三样都干净：`cargo fmt`、`cargo clippy --all-targets`（零警告）、`cargo test`
  （全绿）。动过 `docs/topics/*.md` 的图，再加一条 `HXS_FILL=1 cargo test --test topics`。
- 不引入新依赖。现在只有 `clap`、`ttf-parser`、`ratex-*`；要加，先说明 `std` 或现有的
  为什么做不到，同意了再动 `Cargo.toml`。
- 不用 `unsafe`。
- 不写半成品：`TODO` 与占位要写明下一步做什么，或者这一处不做。
- 一轮收尾提交一次。提交前 `git status` 过一遍：`target/`、`out/`、`shots/`、临时脚本不进
  提交，不相关的东西不混进同一个提交。`ref/` 与 `.workbuddy/` 已忽略，不要 `-f` 加进来。

## 命令

```console
$ cargo test                                   # 全量
$ cargo fmt                                    # rustfmt.toml 已定风格
$ cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改完 topics 里的图，写回页面
$ python tools/preview.py --page coordinates   # 把这一页的图并排看
$ python tools/svg2png.py figures/tree.hxs     # 出 2× PNG，调本机无头浏览器
$ python tools/svg2png.py figures/tree.hxs --engine resvg   # 同上，不用浏览器
$ python tools/svg2pdf.py figures/tree.hxs     # 出 PDF，页面就是图的大小
$ cargo build --manifest-path tools/svg-pdf/Cargo.toml   # 编 svgpdf，只在用 krilla 时
$ python tools/svg2pdf.py figures/tree.hxs --engine krilla   # 同上，不用浏览器
$ python tools/manual.py 147                    # 渲手册一页 / --panels 只裁示例面板
```

## 先读哪份

| 要查的东西 | 文件 |
| --- | --- |
| 接到的是哪一轮、剩下什么 | `HANDOFF.md` |
| 语法、语义、报错口径 | `docs/HELIXLANG.md`（冲突时以它为准） |
| 为什么这样定、TikZ 里怎么做 | `docs/DESIGN.md` |
| 读 TikZ 与 CeTZ 时记的几处对照 | `docs/design/`（笔记，不改规范） |
| 一篇文章配一张图 | `docs/tutorials/` |
| 一个主题配十几张小图 | `docs/topics/` |
| 说明文怎么写 | `docs/WRITING.md` |

同一件事只写一处：改了一句判据，去别处确认没有它的旧版本还在。改语法、报错口径、默认值、
键表，`HELIXLANG.md` 与 `docs/topics/` 里对得上的那页同一批改。

`HANDOFF.md` 每轮**重写**，不往后追加。只写会变的：停在哪、还差什么、下一轮先做哪一件。
过程留给 `git log`，测试的条数留给 `cargo test` 的输出，commit 号写 `git log -1`。写完量一眼
行数，超过一屏就是又长回去了。

## 写文档的字

`docs/` 下的说明文按 `docs/WRITING.md` 写。动笔前读一遍，交稿前按它的清单过一遍。要点：

- 句子次序：是什么 → 怎么写 → 边界情况 → 图里哪一处对得上。
- 不写对偶加点评（"好处是…代价是…"）、比喻拟人（"网格就是尺子"、"一条路有尽头"）、
  加粗的短断言、成串的破折号、招呼读者的话（"剩下的你自己数格子"）。
- 正文写横坐标、纵坐标。**路径**是一条语句画出来的线（`(s, t)` 量它），**直线**是两点之间
  那条（`!t!` 量它），两者不互称"线"。
- 交稿前划掉"值得、其实、显然、干脆、说白了"。

## 图

- `docs/topics/*.md` 里的 SVG 不是贴上去的：`tests/topics.rs` 抽出上面的 `hxs` 块编译，
  与 `<!-- fig … -->` 之间的字节逐一比。改了代码就跑 `HXS_FILL=1 cargo test --test topics`，
  不要手改 SVG。新加一张卡时先写空的一对 `<!-- fig 名字 -->` 与 `<!-- /fig -->`：少写收尾，
  测试会一路找到下下张图的收尾，把中间的块吞掉。
- `docs/tutorials/`、`figures/` 的 `.png` 由 `tools/svg2png.py` 从同一 stem 的 `.hxs` 生成，
  不单独保存别的版本。默认走浏览器（读者所见）；`--engine resvg` 是给没有桌面环境的
  机器的，两者的几何一致、字不一致，一个 PNG 只能有一个来源，不要混着出。
- 要矢量、要贴进论文，用 `tools/svg2pdf.py` 出 `.pdf`，不把 PDF 当成仓库里的金样：
  页面尺寸随引擎变，逐像素比不稳，那一层比的是 PNG。默认走浏览器（读者所见）；
  `--engine krilla` 是给没有浏览器的机器的，顺带页面尺寸精确、中文是 CID 可选。
  它自己一个 crate（`tools/svg-pdf`），不进 `helixlang` 的依赖：编它要
  `cargo build --manifest-path tools/svg-pdf/Cargo.toml`，`.cargo/config.toml` 把它的
  target 指回仓库根，不另起一份。
- `assets/fonts/` 的八份子集由 `tools/make_font_subset.py` 重切，不要手改。斜体那一对
  （Arimo / Tinos）是真斜体，且与 Arial / Times New Roman 逐字同宽：换掉它们等于换掉
  所有斜体字的宽度。中文在斜体段里留在正体，这是有意的。
- 坐标是逻辑像素，y 向上。
- 出图不是每轮必修课：改动真动了画面（几何、字宽、写出端、图里的字）才重出 PNG / PDF 核对，
  一两张说得清就够。纯逻辑、测试、散文的改动不重出全部，也不做多尺寸、多版本的对照。

## 对照参考

- 画一张与 `ref/` 对应的图之前，先把手册那一页渲出来看：`python tools/manual.py 147`。
  `.tex` 只说明写了什么，不说明画出来是什么样：147 页（3.1.12 的页号，下同）那两组 `++` / `+`
  的示例是同一张画（墨迹包围盒都是 355×296），差别全在正文里；152 页的投影示例三个垂足都落在
  段内，它自己正文允许的"延长线上"并没有画。
- 说"照手册画"要分清是哪一种：照抄它那幅的构图，还是只按它的语义自己排的图。自己排的，在
  提交信息里写明偏离在哪、为什么——`一步一步`（要画出 `+` 与 `++` 的差别，手册那幅画不出）
  和 `多边形的顶点`（把手册的开放折线收成了六边形）都属于后者。
- 一张图要教的那句话，得能在图里指出一处。指不出就是白画。手册的示例在这一点上不作数，
  它画不出自己那句话的时候，自己排一张，再写清为什么偏离。
- 说某个语法点"没有图""没有测试""做不到"之前，先 grep `docs/topics/` 与 `tests/`。凭印象的
  缺口不算缺口：`-|` 本来就有卡，凭印象判成"零张图"，差点白推一张。
- 参考实现已经定死的形态不要自己发明：`+` 与 `++` 的差别、`curve` 的三条基准，手册写着
  （`pgfmanual-en-tikz-coordinates.tex:919`、`:945`），先看 `ref/` 再落笔。

## 改代码

- 一次只加一种能力，从解析器到写出端走完、测试与文档补齐，再开下一项。
- 不静默降级：语法不认识就报错，语义做不了就报错。
- 每条能力一个测试文件（`tests/<name>.rs`），含正例、错例和一条真实图。
- 行尾一律 LF：`.gitattributes` 写死了 `eol=lf`，编辑工具不要写成 CRLF。改 `docs/` 的 python
  脚本用 `newline="\n"`：Windows 的默认会把整份文件写成 CRLF，而 `tests/topics.rs` 逐字节比
  图，报出来的是「两边一样长，却比不相等（行尾的空白？）」，每一行看着都对。
- 提交信息写成文件再 `git commit -F`，subject 后留一个空行；否则整段正文会顶掉标题。

## 源码

```
src/parse.rs     词法与递归下降
src/calc.rs      `let` 与 `$( … )` 的算式，解析前折成数
src/compile.rs   AST → IR：样式、组变换、名字表、坐标算子
src/ir.rs        IR：扁平、y 向上、逻辑像素
src/geom.rs      一条路径的几何：段、弧长、任意比例的点与切线
src/font.rs      字体的字宽与上下高度
src/runs.rs      多行、多色、多字重的字符串
src/math.rs      与 LaTeX 引擎的唯一接口
src/newick.rs    Newick 解析
src/tree.rs      树布局
src/table.rs     TSV → 记录
src/vars.rs      `$name` 变量
src/palette.rs   颜色名
src/svg.rs       写出端
```

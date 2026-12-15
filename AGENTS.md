# AGENTS.md

此文件是 AI 助手在本仓库工作时的行为准则。所有规则都是硬性要求，除非用户明确覆盖。

## 语言规则

- **与用户交流**：中文
- **本文件**：中文
- **代码注释**（`///`、`//!`、`//`）：英文，包括现有注释
- **源码中的用户可见信息**（报错、诊断、提示与 CLI 帮助）：英文
- **Git 提交信息**：英文，标题与正文都是。中文标题从 `4ff1461` 起有一批，是当时漂移出来的，不为此重写历史
- **文档正文**：中文（`HANDOFF.md` 与 `docs/`）
- **`README.md`**：英文，它给仓库外的人看

## 核心工作原则

### 编码前先思考

**不要假设。不要隐藏困惑。呈现权衡。**

- 不确定就问，别先动手再解释。
- 同一件事有两种做法时，先把两种说出来再挑。"加在哪个文件"、"新建还是改现有那页"、"要不要动旧判据"，都属于这一种。
- 有更简单的做法就说出来，必要时提出反对意见。

### 简洁优先

**只加被要求的那一种能力，不做"以后也许用得着"的开关与抽象。**

- 同一个模式写到第三处才抽出来。
- 不为不可能发生的场景写错误处理。
- 问自己："资深工程师会觉得这过于复杂吗？"

### 精准修改

**只改要改的。**

- 不顺手重排相邻的代码与散文。
- 自己的改动留下的死代码、过期说法、指向旧名字的引用，同一批清掉。
- 不重构没坏的东西；匹配现有风格。
- 每一行改动都应该能追溯到用户的请求。

### 目标驱动执行

**定义成功标准，循环到验证通过。**

- 一步以上的事，先写"做什么 → 怎么知道做对了"。
- 加能力先写测试。
- 多步骤任务列成清单：步骤 → 验证方式。

## 必须遵守（硬性）

- 交出去之前三样都干净：`cargo fmt`、`cargo clippy --all-targets`（零警告）、`cargo test`（全绿）。
- 动过 `docs/topics/*.md` 的图，再加一条 `HXS_FILL=1 cargo test --test topics`。
- 不引入新依赖。现在只有 `clap`、`ttf-parser`、`pdf-writer`、`subsetter`、`ratex-*`；要加，先说明 `std` 或现有的为什么做不到，同意了再动 `Cargo.toml`。
- 不用 `unsafe`。
- 不写半成品：`TODO` 与占位要写明下一步做什么，或者这一处不做。
- 不静默降级：语法不认识就报错，语义做不了就报错。

## 禁止

- **不手改 `docs/topics/*.md` 里的 SVG**：`tests/topics.rs` 逐字节比，要重出就用 `HXS_FILL=1`。
- **不把临时产物混进提交**：`target/`、`out/`、`shots/`、临时脚本都不进；`ref/` 与 `.workbuddy/` 已忽略，不要 `-f` 加进来。
- **不重写 Git 历史**，不删用户资产，除非用户明确要求。
- **不为了"以后"加开关**：只加被要求的那一种能力。

## 项目概览

**当前状态**：活跃开发 | **主要语言**：Rust（无 `unsafe`）

HelixLang：`.hxs` 声明式作图语言 → IR → SVG、HTML 或直接写出的 PDF。三个写出端都读同一份 IR。几何、字宽、行的摆放都来自文件自己的 `let` 与调用方传入的数据；crate 不认识任何应用层，也没有窗口与 GPU。

- 公式经 `math` 语句交给 ratex 引擎，排成路径，不依赖 TeX / KaTeX / 网页字体。
- 字宽从 TTF 的 `head` / `hhea` / `cmap` / `hmtx` 里量，不模拟 kerning；找不到的字按 1em 估（ascii 0.55）。
- 参考实现在 `ref/` 下各一份：PGF 3.1.12（`ref/pgf_3.1.12.tds/tex/generic/pgf/`）与 CeTZ 0.5.3（`ref/cetz-0.5.3/`）。
- 手册第 13–17 章逐例的账在 `docs/design/09-chapter-account.md`；哪些跟、哪些不跟的理由在 `docs/DESIGN.md`。

## 构建与运行

```console
$ cargo build
$ cargo test                                    # 全量
$ cargo fmt && cargo clippy --all-targets       # 交出去之前
$ cargo run --bin hxs -- figures/tree.hxs -o out/tree.svg
$ cargo run --bin hxs -- figures/tree.hxs -o out/tree.html -H
```

出图与核对：

```console
$ python tools/preview.py --page coordinates    # 一页的图并排看
$ python tools/svg2png.py figures/tree.hxs      # 2× PNG，调本机无头浏览器
$ python tools/svg2pdf.py figures/tree.hxs      # PDF，页面就是图的大小
$ python tools/manual.py 147                    # 渲手册一页，画 ref/ 的图之前先看
$ HXS_FILL=1 cargo test --test topics           # 改完 topics 的图，写回页面
```

`svg2png.py --engine resvg` 与 `svg2pdf.py --engine krilla` 是给没有桌面环境的机器的；
krilla 要先 `cargo build --manifest-path tools/svg-pdf/Cargo.toml`。

CI 在 `.github/workflows/`：`build.yml` 每次 push / PR 在 Linux、macOS、Windows 跑 `cargo test`；
Ubuntu job 另跑 `cargo package`、gallery 数据一致性检查与 MSRV 检查；`publish.yml` 在推 `v*` tag 时
先跑测试，再上传 Linux x86_64、macOS arm64、Windows x86_64 三平台二进制到 Release；
`codecov.yml` 在 push 到 `main` 时跑 tarpaulin 传覆盖率；`dependabot.yml` 每周把依赖与
action 的更新各并成一条 PR。
fmt / clippy / rustdoc 不进 CI：runner 装的是当周的 `stable`，比开发用的工具链新，报的是本地
不存在的 lint，这三样按「必须遵守」在提交前手工跑。

## 架构

数据流：`.hxs` → `parse` → `calc` → `compile` → `ir` → `svg` / `pdf`（HTML 是 SVG 的页面外壳）。

- `src/parse_next.rs`：Chumsky 主解析器，输出 `parse::Stmt`。
- `src/parse.rs`：`Stmt` 等 AST、诊断与共用小工具；旧递归下降 `parse` 只供测试对照。
- `src/calc.rs`：`let` 与 `$( … )` 的求值，解析前折成数。
- `src/calc_next.rs`：算式的 Chumsky 语法检查，交给 `calc.rs` 求值。
- `src/compile/`：AST → IR：样式、组变换、名字表、坐标算子（十二份，分界见 `docs/DESIGN.md`「源码的分工」）。
- `src/shape.rs`：`Shape` 与 `ShapeKind`，一个框的边框与十五个锚点。
- `src/ir.rs`：IR，扁平、y 向上、逻辑像素。
- `src/geom.rs`：一条路径的几何：段、弧长、任意比例的点与切线。
- `src/font.rs`：字体的字宽与上下高度。
- `src/runs.rs`：多行、多色、多字重的字符串。
- `src/tips.rs`：TikZ 的箭头尖写法（`arrow=`、`tips=`）读成端点装饰。
- `src/math.rs`：与 LaTeX 引擎的唯一接口。
- `src/newick.rs`：Newick 解析。
- `src/tree.rs`：树布局。
- `src/table.rs`：TSV → 记录。
- `src/vars.rs`：`$name` 变量。
- `src/palette.rs`：颜色名。
- `src/units.rs`：一像素有多长：厘米六十、点二点一一、毫米六（`PT` 与 `MM`）。
- `src/svg.rs`：SVG 与 HTML 写出端。
- `src/pdf.rs`：直接从 IR 写出 PDF。
- `src/bin/hxs.rs`：命令行。
- `tests/`：每条能力一个文件；`tests/topics.rs` 与 `tests/tutorials.rs` 管文档里的图。
- `tools/`：出图与核对脚本（`preview.py`、`svg2png.py`、`svg2pdf.py`、`manual.py`，共用模块 `figures.py`、`shot.py`、`resvg.py`、`svgpdf.py`、`paper.py`）。

## 关键约定

### 图与文档绑定

- `docs/topics/*.md` 里的 SVG 不是贴上去的：`tests/topics.rs` 抽出上面的 `hxs` 块编译，与 `<!-- fig … -->` 之间的字节逐一比。要重出跑 `HXS_FILL=1 cargo test --test topics`，不手改 SVG。
- 新加一张卡先写空的一对 `<!-- fig 名字 -->` 与 `<!-- /fig -->`：少写收尾，测试会一路找到下下张图的收尾，把中间的块吞掉。
- `docs/tutorials/`、`figures/` 的 `.png` 由 `tools/svg2png.py` 从同一 stem 的 `.hxs` 生成，不单独保存别的版本。
- 一个 PNG 只能有一个来源：默认走浏览器（读者所见）；`--engine resvg` 给没有桌面环境的机器，几何一致、字不一致，不要混着出。
- PDF 用 `tools/svg2pdf.py`，不把 PDF 当金样：页面尺寸随引擎变，逐像素比的是 PNG。默认走浏览器；`--engine krilla` 顺带页面尺寸精确、中文是 CID。
- 出图不是每轮必修课：改动真动了画面（几何、字宽、写出端、图里的字）才重出 PNG / PDF 核对，一两张说得清就够。

### 字体

- `assets/fonts/` 的八份子集由 `tools/make_font_subset.py` 重切，不要手改。
- 斜体那一对（Arimo / Tinos）是真斜体，且与 Arial / Times New Roman 逐字同宽：换掉它们等于换掉所有斜体字的宽度。
- 中文在斜体段里留在正体，这是有意的。

### 坐标与 IR

- 坐标是逻辑像素，y 向上。
- IR 扁平；渲染端与 SVG 写出端只认它。

### 对照参考

- 画一张与 `ref/` 对应的图之前，先把手册那一页渲出来看：`python tools/manual.py 147`。`.tex` 只说明写了什么，不说明画出来是什么样。
- 说"照手册画"要分清是照抄它那幅的构图，还是只按它的语义自己排。自己排的，在提交信息里写明偏离在哪、为什么。
- 一张图要教的那句话，得能在图里指出一处。指不出就是白画。
- 说某个语法点"没有图""没有测试""做不到"之前，先 grep `docs/topics/` 与 `tests/`。凭印象的缺口不算缺口。
- 参考实现已经定死的形态不要自己发明：`+` 与 `++` 的差别、`curve` 的三条基准，手册写着（`pgfmanual-en-tikz-coordinates.tex:919`、`:945`），先看 `ref/` 再落笔。

## 开发工作流

### 加一种能力

1. 语法进 `src/parse_next.rs`（AST 形状在 `src/parse.rs`），语义进 `src/compile/`，新的图元进 `src/ir.rs` 与 `src/svg.rs`，几何进 `src/geom.rs`。
2. 新建 `tests/<name>.rs`：正例、错例、一条真实图。
3. `cargo test` 全绿后同步文档：`docs/HELIXLANG.md` 的语法与键表、`docs/topics/` 里对得上的那一页。
4. 改动动了画面才重出 PNG / PDF 核对。
5. 收尾提交一次（见「Git 工作流」）。

### 写文档

`docs/` 下的说明文按 `docs/WRITING.md` 写，动笔前读一遍。要点：

- 句子次序：是什么 → 怎么写 → 边界情况 → 图里哪一处对得上。
- 不写对偶加点评（"好处是…代价是…"）、比喻拟人（"网格就是尺子"、"一条路有尽头"）、加粗的短断言、成串的破折号、招呼读者的话（"剩下的你自己数格子"）。
- 正文写横坐标、纵坐标。**路径**是一条语句画出来的线（`(s, t)` 量它），**直线**是两点之间那条（`!t!` 量它），两者不互称"线"。
- 交稿前划掉"值得、其实、显然、干脆、说白了"。

## 测试约定

- 每条能力一个测试文件（`tests/<name>.rs`），含正例、错例和一条真实图。
- `tests/topics.rs` 管 `docs/topics/*.md` 里的图：抽出 `hxs` 块编译，逐字节比 SVG。
- `tests/tutorials.rs` 管 `docs/tutorials/` 三件套（`.md` / `.hxs` / `.png`）的配对。
- 金样在 `tests/golden/*.svg`：逐字节比，改基线时说明原因。
- 行尾一律 LF：`.gitattributes` 写死了 `eol=lf`。改 `docs/` 的 python 脚本用 `newline="\n"`，否则整份文件写成 CRLF，而 `tests/topics.rs` 逐字节比图，报出来的是「两边一样长，却比不相等（行尾的空白？）」。
- `cargo test` 全绿才算完成。

## Git 工作流

- 有 `origin`（`github.com/wang-q/helixlang`），不 push；一轮收尾提交一次，不边做边提。
- 提交前 `git status` 过一遍：`target/`、`out/`、`shots/`、临时脚本不进提交，不相关的东西不混进同一个提交。
- 一条提交只做一件事；提交信息写成文件再 `git commit -F`，subject 后留一个空行；英文。
- 不重写历史；`ref/` 与 `.workbuddy/` 已忽略，不要 `-f` 加进来。

## 文档维护

- 同一件事只写一处：改了一句判据，去别处确认没有它的旧版本还在。改语法、报错口径、默认值、键表，`HELIXLANG.md` 与 `docs/topics/` 里对得上的那页同一批改。
- `HANDOFF.md` 每轮**重写**，不往后追加。只写会变的：停在哪、还差什么、下一轮先做哪一件。过程留给 `git log`，测试的条数留给 `cargo test` 的输出，commit 号写 `git log -1`。写完量一眼行数，超过一屏说明写长了。

| 要查的东西 | 文件 |
| --- | --- |
| 接到的是哪一轮、剩下什么 | `HANDOFF.md` |
| 语法、语义、报错口径 | `docs/HELIXLANG.md`（冲突时以它为准） |
| 为什么这样定、TikZ 里怎么做 | `docs/DESIGN.md` |
| 读 TikZ 与 CeTZ 时记的几处对照 | `docs/design/`（笔记，不改规范） |
| 手册第 13–17 章逐例的账 | `docs/design/09-chapter-account.md` |
| 一篇文章配一张图 | `docs/tutorials/` |
| 一个主题配十几张小图 | `docs/topics/` |
| 说明文怎么写 | `docs/WRITING.md` |

# AGENTS.md

此文件是 AI 助手在本仓库工作时的行为准则。所有规则都是硬性要求，除非用户明确覆盖。

## 语言规则

- **与用户交流**：中文
- **本文件**：中文
- **代码注释**（`///`、`//!`、`//`）：英文，包括现有注释
- **源码中的用户可见信息**（报错、诊断、提示与 CLI 帮助）：英文
- **Git 提交信息**：英文，标题与正文都是。中文标题从 `4ff1461` 起有一批，是当时漂移出来的，不为此重写历史
- **文档正文**：中文（`docs/`）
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

- **所有版本升级均由用户手工处理，包括开发版。** 助手只将变更记入 `CHANGELOG.md` 的 `Unreleased`，不自行修改 `Cargo.toml` 的 `[package].version` 或其他文件中的项目版本号，不代为打发布标签或发布。
- 开发中按[测试范围](docs/maintenance/README.md#测试范围)先复现首个错误，再复测受影响的目标，确认过滤后确实运行了用例。
- 交付前在最终内容上运行 `cargo fmt --all`、`cargo clippy --locked --workspace --all-targets -- -D warnings` 和 `cargo test --locked --workspace`，核对格式差异、零警告和全部通过。做[完整核对](docs/maintenance/README.md#完整核对)时先运行 `cargo fmt --all`，脚本已包含后两项，同一轮无需再跑。
- 动过 `docs/spec/*.md`、`docs/charts/*.md` 或 `docs/topics/*.md` 的图，再加一条 `HXS_FILL=1 cargo test --test topics`。
- 不引入新依赖。现有直接依赖见各包 `Cargo.toml` 的 `[dependencies]`，共用版本见根清单的 `[workspace.dependencies]`；要加，先说明 `std` 或现有的为什么做不到，同意了再动 `Cargo.toml`。
- 不用 `unsafe`。
- 不写半成品：`TODO` 与占位要写明下一步做什么，或者这一处不做。
- 不静默降级：语法不认识就报错，语义做不了就报错。

## 禁止

- **不在规范、图形指南或数据案例里手写生成的 SVG，不手改 `tests/golden/topics.tsv`**。图稿变动后用 `HXS_FILL=1` 更新插图清单并核对差异。
- **不把临时产物混进提交**：`target/`、`out/`、`shots/`、临时脚本都不进；`ref/` 与 `.workbuddy/` 已忽略，不要 `-f` 加进来。
- **不重写 Git 历史**，不删用户资产，除非用户明确要求。
- **不为了"以后"加开关**：只加被要求的那一种能力。

## 项目概览

**当前状态**：活跃开发 | **主要语言**：Rust（无 `unsafe`）

HelixLang 将声明式图稿 `.hxs` 编译成扁平 IR，支持 SVG、HTML、PDF、PNG 和终端字符输出。几何、字宽、行的摆放都来自文件自己的 `as` 绑定与调用方传入的数据；crate 不认识任何应用层，也没有窗口与 GPU。

- 公式由 HelixTeX 解析、HelixDraw 排版，不依赖外部 TeX 安装或网页字体。
- 字宽从 TTF 的 `head` / `hhea` / `cmap` / `hmtx` 里量，不模拟 kerning；找不到的字按 1em 估（ascii 0.55）。
- 参考实现在 `ref/` 下各一份：PGF 3.1.12（`ref/pgf_3.1.12.tds/tex/generic/pgf/`）与 CeTZ 0.5.3（`ref/cetz-0.5.3/`）。
- 手册第 13–17 章逐例的账在 `docs/design/09-chapter-account.md`；哪些跟、哪些不跟的理由在 `docs/DESIGN.md`。

## 构建与运行

```console
$ cargo build
$ cargo test --locked                           # 在仓库根目录跑四个包
$ cargo test --locked -p helixlang-engine       # 只测编译包
$ cargo fmt --all && cargo clippy --locked --workspace --all-targets -- -D warnings
$ cargo run --bin hxs -- figures/tree.hxs -o out/tree.svg
$ cargo run --bin hxs -- figures/tree.hxs -o out/tree.html -H
```

出图与核对：

```console
$ python tools/preview.py --page coordinates    # 一页的图并排看
$ python tools/svg2png.py figures/tree.hxs      # 2× PNG，调本机无头浏览器
$ python tools/svg2pdf.py figures/tree.hxs      # PDF，页面就是图的大小
$ python tools/manual.py 147                    # 渲手册一页，画 ref/ 的图之前先看
$ python tools/pages.py                         # 构建并核对在线手册、画廊、WASM 与技能包
$ HXS_FILL=1 cargo test --test topics           # 更新插图清单中的画布尺寸与 SVG 摘要
```

自动检测失败时，先按[浏览器核对步骤](docs/maintenance/README.md#浏览器预览核对)检查实际安装方式和启动错误。Linux 上也要检查 Flatpak Edge 和 Firefox。报告具体的检测或启动结果，不据此断言本机没有浏览器。

`svg2png.py --engine resvg` 与 `svg2pdf.py --engine krilla` 是给没有桌面环境的机器的；
krilla 要先 `cargo build --manifest-path tools/svg-pdf/Cargo.toml`。

CI 在 `.github/workflows/`：`build.yml` 每次 push / PR 在 Linux、macOS、Windows 跑 `cargo test`；
Ubuntu job 另跑 `cargo package --workspace --locked`、解包后的测试、gallery 数据一致性检查与 MSRV 检查；`publish.yml` 在推 `v*` tag 时
先跑测试，再上传 Linux x86_64、macOS arm64、Windows x86_64 三平台二进制、WASM 与技能包到 Release；
`pages.yml` 验证在线手册、画廊和技能包，主分支更新时部署 `target/pages/`；
`codecov.yml` 在 push 到 `main` 时跑 tarpaulin 传覆盖率；`.github/dependabot.yml` 每周把依赖与
action 的更新各并成一条 PR。
fmt / clippy / rustdoc 不进 CI：runner 装的是当周的 `stable`，比开发用的工具链新，报的是本地
不存在的 lint，这三样按「必须遵守」在提交前手工跑。

## 架构

数据流：`.hxs` → `vars`（带类型的输入）→ `parse`（含 HelixExpr 求值） → `compile` → `ir` → `svg` / `pdf` / `png` / `terminal`（HTML 是 SVG 的页面外壳）。

[工作区](docs/ARCHITECTURE.md#工作区依赖)有四个包。以下 `src/` 和 `tests/` 相对于所在包。

- 根包 `helixlang` 的 `src/lib.rs` 保留公开路径，`src/compile/` 把调用参数与 PNG 支持情况传给编译包。`src/chart.rs` 提供图表接口，`src/render/` 将整图转成绘制视图并保留终端图表接口，`src/bin/hxs.rs` 是命令行。
- `crates/helixlang-engine/` 的 `src/compile/` 将 AST 编成 IR，入口与共享状态在 `mod.rs`，分工见[源码的分工](docs/ARCHITECTURE.md#编译与布局)。`src/data/` 读 Newick，`src/tree/` 排树。
- [HelixTeX](docs/maintenance/README.md#更新-helixtex) 从 crates.io 引入，负责解析公式，`helixdraw-typeset` 排正文、公式、列表和表格，`helixdraw-ir` 保存数学字体与绘制列表，SVG 片段由 `helixdraw-render` 的 `src/svg/` 写出。
- `crates/helixlang-syntax/` 的 `src/syntax/` 处理 AST、宿主输入、指令解析、化学式与图元值，`src/table.rs` 读 TSV，`library/` 保存内置 HXS 库。公共表达式由 `helixexpr` 解析和求值，按 `docs/maintenance/README.md` 核对版本，宿主联测见 `docs/maintenance/helixexpr.md`。
- [HelixDraw](docs/maintenance/README.md#更新-helixdraw) 的 `helixdraw-ir` 定义绘制图元、样式、字体与几何数据，纵坐标向上，单位为逻辑像素。
- `crates/helixlang-figure/` 的 `src/ir/` 定义整图、名称与绑定。`src/geometry/` 放形状与锚点，`src/text/` 负责富文本并转出字体接口。
- HelixDraw 的 `helixdraw-geometry` 中，`src/geom/` 放路径几何，`src/path/` 放箭头尖与路径记号，`src/bounds.rs` 和 `src/scatter.rs` 量绘制范围。`src/palette.rs` 与 `src/units.rs` 负责颜色名与长度换算。
- HelixDraw 的 `helixdraw-render` 读取 `helixdraw-ir` 的 `Drawing`，写出 SVG、HTML、PDF、PNG 和终端字符。
- 各包的 `tests/` 每条能力一个文件，分组见[测试文件的分组](docs/maintenance/README.md#测试文件的分组)。根包 `tests/topics.rs` 与 `tests/tutorials.rs` 管文档里的图。
- `site/` 保存在线手册和画廊的页面源码。`tools/pages.py` 从 `docs/` 提取章节与带图示例，见[站点构建与核对](docs/maintenance/gallery.md#构建与核对)。
- `tools/`：出图与核对脚本（`preview.py`、`svg2png.py`、`svg2pdf.py`、`manual.py`，共用模块 `figures.py`、`shot.py`、`resvg.py`、`svgpdf.py`、`paper.py`）。

## 关键约定

### 图与文档绑定

- 规范、图形指南和数据案例的图名紧跟在对应的 `hxs` 块后。配对和编号规则见[添加示例](docs/maintenance/figures.md#添加示例)。
- 新增图例只写一行 `<!-- fig 名字 -->`，下一段直接写正文。手册与画廊由浏览器按需生成插图。
- `docs/tutorials/`、`docs/examples/` 和 `figures/` 的 `.png` 由 `tools/svg2png.py` 从同一 stem 的 `.hxs` 生成，不单独保存别的版本。
- 一个 PNG 只能有一个来源：默认走浏览器（读者所见）；`--engine resvg` 给没有桌面环境的机器，几何一致、字不一致，不要混着出。
- 预览用 `tools/svg2pdf.py`，页面尺寸随引擎变，脚本生成的 PDF 不作金样。默认走浏览器；`--engine krilla` 顺带页面尺寸精确、中文是 CID。
- 出图不是每轮必修课：改动真动了画面（几何、字宽、写出端、图里的字）才重出 PNG / PDF 核对，一两张说得清就够。

### 字体

- 正文的十二份字体子集由 HelixDraw 仓库的 `tools/make_font_subset.py` 重切，随 `helixdraw-ir` 发布，不要手改。
- 斜体那一对（Arimo / Tinos）是真斜体，且与 Arial / Times New Roman 逐字同宽：换掉它们等于换掉所有斜体字的宽度。
- 中文在斜体段里留在正体，这是有意的。

### 坐标与 IR

- 坐标是逻辑像素，y 向上。
- IR 扁平；渲染端与 SVG 写出端只认它。

### 对照参考

- 画一张与 `ref/` 对应的图之前，先把手册那一页渲出来看：`python tools/manual.py 147`。`.tex` 只说明写了什么，不说明画出来是什么样。
- 说"照手册画"要分清是照抄它那幅的构图，还是只按它的语义自己排。自己排的，在提交信息里写明偏离在哪、为什么。
- 一张图要教的那句话，得能在图里指出一处。指不出就是白画。
- 说某个语法点"没有图""没有测试""做不到"之前，先 grep `docs/spec/`、`docs/charts/`、`docs/topics/` 与各包的 `tests/`。凭印象的缺口不算缺口。
- 参考实现已经定死的形态不要自己发明：`+` 与 `++` 的差别、`curve` 的三条基准，手册写着（`pgfmanual-en-tikz-coordinates.tex:919`、`:945`），先看 `ref/` 再落笔。

## 开发工作流

### 加一种能力

1. 语法包的绘图指令进 `src/syntax/parse/grammar.rs`，图形构造函数和选项进 `src/syntax/parse/graphic/`（AST 形状在 `src/syntax/ast.rs`），语义进编译包的 `src/compile/`。新的图元进 `helixdraw-ir`，几何进 `helixdraw-geometry` 的 `src/geom/mod.rs`，写出进 `helixdraw-render`。
2. 按[测试范围](docs/maintenance/README.md#测试范围)在对应包里增加测试文件，覆盖正例、错例、一条真实图。
3. 相关用例通过后同步 `docs/HELIXLANG.md` 的语法与键表、`docs/spec/` 的规则和图例，以及受影响的 `docs/charts/` 图形指南和 `docs/topics/` 数据案例。
4. 改动动了画面才重出 PNG / PDF 核对。
5. 在最终内容上完成验收，收尾提交一次（见「Git 工作流」）。

### 修改 HXS 数据图与绘图库

- 编写或审核前读 [HXS 数据图与库函数的写法](docs/HXS-STYLE.md)和[绘图问题排查与经验](docs/LESSONS.md)。按涉及的操作核对 H01–H08。
- 修改数据遍历或系列组装时，说明行数、组数和面板数增加时重复哪些计算、保留哪些中间值。按[规模回归](docs/maintenance/hxs-libraries.md#数据图规模回归)补受影响的对照，核对原有绘制顺序、输出和诊断。
- 新发现的可复现问题补到排查经验，记录复现条件、改写和验证方法。

### 写文档

`docs/` 下的说明文按 `docs/WRITING.md` 写，动笔前读一遍。要点：

- 句子次序：是什么 → 怎么写 → 边界情况 → 图里哪一处对得上。
- 不写对偶加点评（"好处是…代价是…"）、比喻拟人（"网格就是尺子"、"一条路有尽头"）、加粗的短断言、成串的破折号、招呼读者的话（"剩下的你自己数格子"）。
- 正文写横坐标、纵坐标。**路径**是一条语句画出来的线（`(s, t)` 量它），**直线**是两点之间那条（`!t!` 量它），两者不互称"线"。
- 交稿前划掉"值得、其实、显然、干脆、说白了"。

## 测试约定

- 每条能力一个测试文件（`tests/<name>.rs` 或 `tests/<组名>/<name>.rs`），含正例、错例和一条真实图。分组文件在本组 `main.rs` 中登记，精确过滤时带上模块名。
- `tests/topics.rs` 编译 `docs/spec/*.md`、`docs/charts/*.md` 和 `docs/topics/*.md` 中带图的 `hxs` 块，按文章与图名核对画布尺寸和完整 SVG 的 SHA-256。
- `tests/tutorials.rs` 核对教程文章与同名源码、预览图的配对。图稿可以在 `docs/tutorials/` 或 `docs/examples/<图名>/`，两处只存一份。独立图稿另有同名 `.toml`。
- 原生写出端的金样在 `tests/golden/*.svg` 和 `tests/golden/pdf/*.pdf`：逐字节比，改基线时说明原因。
- 行尾一律 LF：`.gitattributes` 写死了 `eol=lf`。改 `docs/` 的 python 脚本用 `newline="\n"`，保持 Markdown 和清单的换行一致。
- `cargo test` 全绿才算完成。

## Git 工作流

- 有 `origin`（`github.com/wang-q/helixlang`），不 push；一轮收尾提交一次，不边做边提。
- 提交前 `git status` 过一遍：`target/`、`out/`、`shots/`、临时脚本不进提交，不相关的东西不混进同一个提交。
- 一条提交只做一件事；提交信息写成文件再 `git commit -F`，subject 后留一个空行；英文。
- 不重写历史；`ref/` 与 `.workbuddy/` 已忽略，不要 `-f` 加进来。

## 文档维护

- 同一件事只写一处：改了一句判据，去别处确认没有它的旧版本还在。改语法、报错口径、默认值、键表，`docs/HELIXLANG.md`、对应的 `docs/spec/` 分册与受影响的 `docs/charts/` 指南和 `docs/topics/` 案例同一批改。

| 要查的东西 | 文件 |
| --- | --- |
| 语法、语义、报错口径 | `docs/HELIXLANG.md`（冲突时以它为准） |
| 工作区依赖、数据流与源码分工 | `docs/ARCHITECTURE.md` |
| 为什么这样定、TikZ 里怎么做 | `docs/DESIGN.md` |
| Rust 调用和文档工具接入 | `docs/INTEGRATIONS.md` |
| 构建、发行、跨宿主与跨格式核对 | `docs/maintenance/README.md` |
| 读 TikZ 与 CeTZ 时记的几处对照 | `docs/design/`（笔记，不改规范） |
| 手册第 13–17 章逐例的账 | `docs/design/09-chapter-account.md` |
| 一篇文章配一张图 | `docs/tutorials/` |
| 独立图稿、预览图和标签 | `docs/examples/` |
| 分册规则与配套图例 | `docs/spec/README.md` |
| 按图形查画法与读数 | `docs/charts/README.md` |
| 数据分析案例与制表命令 | `docs/topics/README.md` |
| 图例配对、表格、预览与编号 | `docs/maintenance/figures.md` |
| 说明文怎么写 | `docs/WRITING.md` |

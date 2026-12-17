<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/masters/helixlang-horizontal-dark.svg">
    <img src="assets/logo/masters/helixlang-horizontal.svg" width="360" alt="HelixLang 标志：hx 图标旁边是 helixlang 字样，其中的 x 是两股交叉的线，一股从另一股下面穿过。">
  </picture>
</p>

<p align="center">
  <img src="assets/readme/hero.zh-CN.svg" width="100%" alt="HelixLang：用几行文字描述一张图，得到排好公式的 SVG，不用装 TeX。标题旁边是五行 .hxs 源码和它们画出的单位圆。">
</p>

<p align="center">
  <a href="https://github.com/wang-q/helixlang/actions/workflows/build.yml"><img src="https://github.com/wang-q/helixlang/actions/workflows/build.yml/badge.svg" alt="Build"></a>
  <a href="https://github.com/wang-q/helixlang/actions/workflows/publish.yml"><img src="https://github.com/wang-q/helixlang/actions/workflows/publish.yml/badge.svg" alt="Publish"></a>
  <a href="https://codecov.io/gh/wang-q/helixlang"><img src="https://codecov.io/gh/wang-q/helixlang/branch/main/graph/badge.svg" alt="codecov"></a>
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="docs/tutorials">教程</a> ·
  <a href="docs/topics">专题</a> ·
  <a href="docs/HELIXLANG.md">规范</a> ·
  <a href="docs/DESIGN.md">设计说明</a> ·
  <a href="docs/COMPATIBILITY.md">接口兼容</a> ·
  <a href="docs/INTEGRATIONS.md">集成配方</a>
</p>

HelixLang 是一门小的声明式作图语言。一份 `.hxs` 文件列出坐标、形状、文字和公式，`hxs` 把它编译成 SVG、HTML 或 PDF。公式经 [ratex](https://crates.io/crates/ratex-layout) 排版后写成路径，所以输出不依赖 TeX、KaTeX 或网页字体。

这个 crate 不认识任何应用。它没有窗口、没有 GPU，也没有应用层：几何、字宽和行的摆放都来自文件自己的 `let`，以及调用方传入的数据。

## 图例

下面每张图都是 [`docs/tutorials/`](docs/tutorials) 里的一份 `.hxs`，由 `tools/svg2png.py` 出成 PNG；`tests/tutorials.rs` 保证它们每一份都编得过。点图进入对应的教程。

<table>
  <tr>
    <td width="50%"><a href="docs/tutorials/01-a-unit-circle.md"><img src="docs/tutorials/01-a-unit-circle.png" alt="网格上的单位圆，30° 的正弦、余弦、正切用三种颜色画出，旁边一张卡片写着三条公式"></a></td>
    <td width="50%"><a href="docs/tutorials/02-a-petri-net.md"><img src="docs/tutorials/02-a-petri-net.png" alt="两张圆角底板上的 Petri 网，中间一条蛇形箭头，说明文字是 replacement of the capacity by two places"></a></td>
  </tr>
  <tr>
    <td><b>单位圆</b> · <code>let</code>、网格、扇形、公式</td>
    <td><b>Petri 网</b> · 节点、弯边、令牌、<code>wave=</code></td>
  </tr>
  <tr>
    <td><a href="docs/tutorials/03-euclids-elements.md"><img src="docs/tutorials/03-euclids-elements.png" alt="欧几里得命题 I：两个相交的圆上作等边三角形，旁边是命题原文"></a></td>
    <td><a href="docs/tutorials/03b-euclids-second.md"><img src="docs/tutorials/03b-euclids-second.png" alt="欧几里得命题 II：几个圆、延长线和带字母的点，旁边是完整的证明，关键词分色"></a></td>
  </tr>
  <tr>
    <td><b>欧几里得 I</b> · 两圆交点（<code>meet</code>）</td>
    <td><b>欧几里得 II</b> · 圆与一段线的交点、多色文字</td>
  </tr>
  <tr>
    <td colspan="2"><a href="docs/tutorials/04-diagrams-as-simple-graphs.md"><img src="docs/tutorials/04-diagrams-as-simple-graphs.png" alt="无符号数的语法图：圆角框与方框由折线箭头连起来"></a></td>
  </tr>
  <tr>
    <td colspan="2"><b>语法图</b> · 圆角框、折线、衬线与等宽两种字面</td>
  </tr>
</table>

## 先看一段

单位圆从两个数开始，后面的坐标都是用文件自己的 `let` 写成的 `$( … )` 算式。下面摘自[`01-a-unit-circle.hxs`](docs/tutorials/01-a-unit-circle.hxs)：

```text
let cx = 250;
let cy = 270;
let r = 130;
let deg = 30;
let c = $( cos($deg) );
let s = $( sin($deg) );
let px = $( $cx + $r * $c );            // 圆上 30° 那一点的横坐标
let py = $( $cy + $r * $s );

point ($cx, $cy) name=o;
point ($px, $py) name=p;
point ($px, $cy) name=f;
circle (o) r=$r stroke=text_secondary width=1.2;
line (o) (f) stroke=accent width=3 cap=round;      // 余弦
line (f) (p) stroke=miss width=3 cap=round;        // 正弦
math (526, 386) "\sin 30^\circ = \frac{1}{2}" size=18 color=miss anchor=base_west;
```

坐标是逻辑像素，纵坐标向上。`accent`、`miss`、`text_secondary` 是内置调色板里的颜色名。

## 工作方式

<p align="center">
  <img src="assets/readme/pipeline.zh-CN.svg" width="100%" alt=".hxs 文件经过 parse、calc、compile 变成一份扁平的 IR，再写成 SVG、HTML 或 PDF。compile 从字体的表里量字宽，公式交给 ratex 排版。tools/svg2png.py 与 tools/svg2pdf.py 把 SVG 转成 PNG 或 PDF。">
</p>

`parse` 读出语句，`calc` 把 `let` 与 `$( … )` 折成数，`compile` 解析样式、名字和锚点，得到一份扁平的 IR。SVG、HTML 与 PDF 写出端都只读这份 IR。字宽从字体自己的表里量；公式在编译时由ratex 排好，放置一个公式时它的宽度、上高与下深已经确定。

## 安装

当前版本：0.3.1。需要 Rust 1.97.1 或更新。

```console
$ cargo install helixlang     # `hxs` 命令
$ cargo add helixlang         # 添加为依赖
```

要在克隆目录里改它：

```console
$ cargo install --path .      # `hxs` 命令
```

命令行是默认的 `cli` 特性。只要库的构建用 `default-features = false` 关掉它，这时不链接 `clap`。

## 上手

```console
$ hxs figures/tree.hxs                 # 写出 figures/tree.svg
$ hxs figures/coverage.hxs --data figures/coverage.tsv   # 点来自一张表
$ hxs figures/tree.hxs -o out/tree.html -H
$ hxs figures/tree.hxs --svg-embed   # 嵌入字体并保留可选中的文字
$ hxs figures/tree.hxs --svg-outline # SVG 或 -H 的文字转路径，缺字时报错
$ hxs figures/tree.hxs --font face.ttf # 用另一种字体量字宽
$ hxs --help
```

`figures/` 里的例子是看每种能力最短的路。

## 学这门语言

- **[教程](docs/tutorials)** 按 TikZ 手册的顺序画了五篇 tutorial 里的四篇；第 3 章有两个命题，各占一项。每一项是同名的三个文件：讲解的 `.md`、它讲的 `.hxs`、一张 `.png` 预览。第五篇是带日历和渐变背景的思维导图，判过不画。[`docs/tutorials/README.md`](docs/tutorials/README.md) 是索引：每篇的状态、它要求的能力，以及第五篇不画的理由。
- **[专题](docs/topics)** 对应手册里属于参考而非叙述的几章：坐标、路径、箭头、节点。一个主题一页；每个例子是几行代码和它画出的图，图背后有网格，用来核对位置。图由上面的代码写进页面，两者对不上时 `tests/topics.rs` 报错。`tools/preview.py` 把一页的图并排摆出来。
- **[`docs/HELIXLANG.md`](docs/HELIXLANG.md)** 是语法与规则。
- **[`docs/DESIGN.md`](docs/DESIGN.md)** 记录规则背后的决定：一条规则为什么这样定，TikZ 是怎么做的。

教程以 TikZ 手册为对照写成。没学过 TikZ 的读者可以只看 `.hxs` 与 `.png`，跳过各篇末尾「和 TikZ 的关系」一节。

## 让 AI 助手作图

[仓库中的 `skills/helixlang/` 目录](https://github.com/wang-q/helixlang/tree/main/skills/helixlang) 是一份 Claude Code 的 skill：一个带 `SKILL.md` 的目录。请求里提到 HelixLang、`.hxs`，或者要用文字语言写一张图时，助手会加载它。它告诉助手怎样写 `.hxs`、编译、看结果、再改。

crates.io 发布包不包含 `skills/`。

从 [Releases](https://github.com/wang-q/helixlang/releases) 中选择带 `helixlang-skill.zip` 的版本下载。压缩包内含 `bin/hxswasm.wasm`，有 Node 22 或更新版本就能离线编译。截图另需 Chrome、Edge 或 Chromium。源码目录不含编译器，自己构建见[维护说明](https://github.com/wang-q/helixlang/blob/main/skills/helixlang/maintain/README.md)。

解压到用户的 `~/.claude/skills/` 或项目的 `.claude/skills/`。安装到用户目录时运行

```console
$ unzip helixlang-skill.zip -d ~/.claude/skills/
$ node ~/.claude/skills/helixlang/tools/selftest.mjs
```

Windows 上的用户目录是 `%USERPROFILE%\.claude\skills\`。自检报出 Node 版本，加载 wasm，编译全部模板，把带金样的逐字节比一遍，并说明有没有找到浏览器。

之后直接用自然语言提：「用 HelixLang 画一张投稿流程的流程图」「这份 `.hxs` 编不过」「fig.hxs 里的标签压到箭头了」。助手从最接近的模板起手，在你的文件旁边写出 `fig.hxs`，编译成 `fig.svg`，截图成 `fig.png`，按看到的问题修改，最后说明这几步里实际跑了哪几步。

这几个工具也可以手动在任意目录下调用：

```console
$ node ~/.claude/skills/helixlang/tools/render.mjs fig.hxs   # → fig.svg，出错时按 行:列 报诊断
$ node ~/.claude/skills/helixlang/tools/shot.mjs fig.hxs     # → fig.svg 与 2 倍的 fig.png
$ node ~/.claude/skills/helixlang/tools/lint.mjs fig.hxs     # 编译前的快速检查
```

skill 与 `hxs` 共用 SVG 写出端。运行 `node ~/.claude/skills/helixlang/tools/render.mjs fig.hxs --data samples.tsv` 时，图稿用 `$samples` 引用表。见[覆盖度图](docs/topics/data.md)和[分类树教程](docs/tutorials/nwr-common.md)。

<details>
<summary>skill 里有什么，以及怎样与 crate 保持同步</summary>

- `SKILL.md`：工作流程。挑模板、写、编译、读 SVG 里的数、看截图、如实报告。
- `templates/`：多数语句有短例子；没有独立短例子的语句由索引指向整图或规范段落。标为 `golden` 的例子带有来自 `docs/topics` 的同名 `.svg`，规范例子只检查能否编译。目录里还有教程，以及按门类整理的整图示例：柱状图、热图、流程图、状态机、甘特图、表格、通路图、树。
- `references/`：语法、诊断与改法、作图时实测出的坑、键表、调色板，以及 `docs/HELIXLANG.md` 的逐字副本，引用的行号在 skill 里都查得到。
- `tools/`：`render.mjs`、`shot.mjs`、`lint.mjs`、`selftest.mjs`。
- `maintain/`：从本仓库重新生成 skill，以及构建 wasm 的 crate。助手作图时用不到。

改了 `docs/`、语法或编译器之后，在仓库根目录下：

```console
$ python skills/helixlang/maintain/extract.py --check   # 看哪些漂移了
$ python skills/helixlang/maintain/extract.py           # 重新生成模板与参考表
$ rustup target add wasm32-unknown-unknown
$ python tools/package_wasm.py                         # 构建、核对并打包
```

压缩包写入 `target/wasm-dist/helixlang-skill.zip`。`cargo test` 不覆盖 skill。

</details>

## PNG

`hxs` 写 SVG、HTML 和 PDF，不写 PNG。PNG 是 SVG 的栅格化，做栅格化的是最终显示这张图的程序，实际上就是浏览器。所以 crate 里没有图像库，仓库也不为此加依赖：`tools/svg2png.py` 让无头的 Edge、Chrome 或 Chromium 按 2 倍渲染 SVG，把 PNG 写到你指定的位置。

```console
$ python tools/svg2png.py figures/tree.hxs        # → figures/tree.png，2 倍
$ python tools/svg2png.py figures/tree.svg -o out/tree.png
$ python tools/svg2png.py a.hxs b.svg -o out/ --scale 3
$ python tools/svg2png.py figures/tree.hxs --engine resvg   # 不用浏览器
```

PNG、PDF 两个导出脚本都会在渲染前拒绝重复输出路径，以及覆盖输入的目标。
每个导出文件只在渲染成功且结果非空时替换旧文件；导出失败保留旧文件。

脚本自己找浏览器（Windows 上找 Edge，其他系统找 Chrome 或 Chromium；装在别处的用 `--browser` 指定）。

<details>
<summary>手动调用，以及窗口尺寸为什么要对上</summary>

手动是一条命令（可执行文件在 Windows 上是 `msedge`，其他系统是 `google-chrome` 或 `chromium`）：

```console
$ msedge --headless=new --force-device-scale-factor=2 \
    --window-size=800,540 --screenshot=tree.png file:///…/tree.svg
```

窗口必须等于 SVG 的 `width` 和 `height`：浏览器把 SVG 当作文档排版，窗口宽了留出边距，窄了会裁掉。脚本从 SVG 里读尺寸，而不是让你填，原因也在这里。

</details>

<details>
<summary>resvg 引擎</summary>

`--engine resvg` 用 [resvg](https://github.com/linebender/resvg) 做同一件事：不要窗口，不要桌面，适合构建机。它出的图不比浏览器的好。两者的几何一致，填充、虚线、渐变、箭头的位置相差不到一个像素；文字不一致，因为 resvg 取 `font-family` 里找到的第一个字体，浏览器按 CSS 的规则选字体。同一台机器上差别是一个像素的抗锯齿，两台机器上可能是两种字体。所以 resvg 出的 PNG 用于逐像素测试，展示图仍走浏览器。

尺寸以整像素交给 resvg：脚本先把画布宽高乘以 `--scale`，再取最近整数（恰好在中间时取偶数），最小为一像素。319.6 单位宽、2 倍缩放时，传入的宽度为 639 px。浏览器这条路先把画布宽高截为整数 CSS 像素，再使用设备缩放倍数；成功信息显示请求的视口与缩放倍数。

resvg 一个字体都找不到时，照样写出图，只是缺了标签，退出码是 0，只在 stderr 上写 `No match for`；`tools/resvg.py` 把这一行当作失败，因为缺了标签的图表看上去仍是一张完整的图表。

</details>

## PDF

`hxs` 从 IR 直接写出一页 PDF，按页用到的字嵌入字体子集，文字可以选中和搜索：

```console
$ hxs figures/tree.hxs --pdf --pdf-title "Species tree" --pdf-author "Ada" --pdf-subject "Phylogeny"
$ hxs figures/tree.hxs --pdf                       # → figures/tree.pdf
$ hxs figures/tree.hxs -o out/tree.pdf
```

页面就是图的包围盒，没有页边距。一逻辑像素是 1/60 cm，640×400 的图得到约
302×189 pt 的页面。一张图一页，多个输入分别写成多个文件。

内置字体只含可打印 ASCII。汉字、度数符号等字符需要调用方提供含有这些字的字体；
缺字时写出端报出字符与码点。`--font` 选正体，`--bold-font` 与 `--italic-font`
分别选粗体和斜体，按对应文件量字并嵌入：

```console
$ hxs slides.hxs --pdf --font SourceHanSansSC-Normal.otf \
    --bold-font SourceHanSansSC-Medium.otf --italic-font LXGWWenKai-Regular.ttf
```

粗斜体使用传入的斜体文件；未传斜体时使用传入的粗体文件。`face=serif` 与
`face=mono` 仍用内置 ASCII 字面。SVG 写出端把传入字体的 family 放在字体栈前面，
浏览器需要装有对应字体才能按该文件显示；PDF 的字体随文件嵌入。

直接写 PDF 目前支持 TrueType `glyf` 轮廓与 CFF 轮廓。CFF2 或没有这两种轮廓的字体仍可用于量字和
SVG；PDF 写出时会报错。

已有 SVG 或专题卡片可以用 `tools/svg2pdf.py` 经浏览器打印：

```console
$ python tools/svg2pdf.py figures/tree.svg -o out/tree.pdf
$ python tools/svg2pdf.py docs/topics/coordinates.md -o out/cards/
```

这条路径按 CSS 像素换算，一个单位为 0.75 pt；640×400 的图得到 480×300 pt
的页面，与直接写出 PDF 的物理尺寸不同。

<details>
<summary>krilla 引擎</summary>

`--engine krilla` 不用浏览器写出页面，用于 CI 或容器。先构建一次，之后用法与其他引擎相同：

```console
$ cargo build --manifest-path tools/svg-pdf/Cargo.toml
$ python tools/svg2pdf.py figures/tree.hxs --engine krilla
```

这条路用的解析器与字体库和 resvg 相同，所以画出来就是 resvg 的那张图。它保留了打印对话框丢掉的两样东西。页面尺寸与图完全一致：190.99 单位是 143.24 pt，浏览器给出 143.04。中文以 CID 字体嵌入，可以选中，浏览器则把这些字写成 Type3 轮廓。机器上缺的字体会在 stderr 上报出名字，图不写出，与 resvg 出 PNG 时一样。

默认仍是浏览器，因为读者看到的是浏览器的结果。两条路都是矢量，都带字体，文件里都没有位图。逐像素测试仍用 PNG：两个页面在小数点后第二位上的差别不是这类测试要比的东西。

</details>

## 作为库使用

`hxs` 只是一个很薄的 `main`：整门语言是一次 crate 调用。

```rust
use helixlang::{compile, pdf::to_pdf, svg::to_svg};

let source = include_str!("../figures/tree.hxs");
let figure = compile(source).expect("the figure compiles");
let svg = to_svg(&figure);
let page = to_pdf(&figure).expect("the figure has a PDF");
```

有 `$变量` 要填，调 `compile_with(source, &vars)`；还要用自己的字体量字宽，调 `compile_with_font(source, &vars, &font)`。三个函数是一级套一级的：`compile` 就是 `compile_with(source, &Vars::new())`，`compile_with` 就是 `compile_with_font(…, Font::builtin())`，不用变量也不换字体的调用方不必提到它们。`compile` 返回 `Result<Figure, Vec<Diag>>`：要么是图，要么是编译停止前收集到的诊断。解析恢复不保证列出所有错误。

## 字体

字宽从字体文件的字节里量：`Font::from_bytes` 读 `head`（每 em 的单位数）、`hhea`（上高与下深）和 `cmap`/`hmtx`（步进）。没有预先生成的字宽表。不模拟 kerning：一段文字的宽度是步进之和，与做字形整形的渲染器可能有差异，差值取决于字体与文字内容。

内置字体是 `assets/fonts/NotoSansSC-ascii.ttf`，Noto Sans SC 的 95 个可打印 ASCII 字形子集（SIL OFL 1.1，见 `assets/fonts/OFL-Noto.txt`）。字体里没有的字按 1 em 估（ASCII 按 0.55 em），CJK 汉字本来就是这个宽度。

<details>
<summary>粗体、斜体与十二份子集</summary>

一共十二份子集，三个字族各四种字面；`tools/make_font_subset.py` 负责重切。粗体是同一字族的 700 字重。斜体是另一个字族，`Arimo-ascii-italic.ttf` 与 `Tinos-ascii-italic.ttf`，因为两个 CJK 字族都没有斜体，交给渲染器去合成，各家结果不同：浏览器把字倾斜，resvg 保持正体。Arimo 与 Tinos 跟 Arial Italic、Times New Roman Italic 逐字同宽，所以用这两份量出的斜体段，在装有那两种字体的地方画出来也是这个宽度；斜体段里的中文留在正体字族。许可证：`OFL-Arimo.txt`、`OFL-Tinos.txt`。

默认 SVG 保留可选中的文字。`--svg-embed` 在 SVG 或 HTML 中嵌入用到的每份 TTF 或 OTF，浏览器仍能搜索和选中文字。自定义字体也会整份写入，分发前需检查文件大小与字体授权。缺字或使用字体集合时报错。部分查看器会忽略内嵌字体。

`--svg-subset` 在写出 SVG 或 HTML 时按字重裁剪 TrueType 字体。它保留可选中的文字，不保留复杂整形表。带标签的 PDF 可写 `--pdf --pdf-alt "图的内容"`。

定稿后可用 `python tools/subset_svg.py out/tree.svg -o out/tree-small.svg` 按字面裁剪内嵌字体。工具使用 fontTools，输入为 `--svg-embed` 生成的 SVG 或 HTML。以后若要增加字符，从原稿重新导出。

`--svg-outline` 把文字转为路径，查看时无需安装字体，文字也无法再搜索或选中。等宽字用 Liberation Mono 2.1.5 的 ASCII 子集 Hxs Mono（`OFL-Liberation.txt`），与 PDF 的 Courier 同为每字 0.6 em，字形有别。

</details>

## 仓库里有什么

<details>
<summary>源码、例子、测试与工具</summary>

- `src/syntax/parse/mod.rs`：DSL 解析器；`src/syntax/ast.rs`：语句 AST 与共用小工具；`src/syntax/calc_syntax.rs`：`$( … )` 语法检查；`src/syntax/calc.rs`：算式求值；`src/syntax/vars/mod.rs`：`$name` 变量与句中替换；`src/compile/`：生成 IR；`src/render/svg/mod.rs`：SVG 与 HTML 写出端；`src/render/pdf/mod.rs`：直接从 IR 写 PDF。
- `src/text/math.rs`：经 ratex 排公式；`src/data/newick.rs` / `src/tree/mod.rs`：树与树的布局；`src/geometry/geom/mod.rs`：路径与箭头；`src/data/table.rs`：`--data` 背后的 TSV 读取。
- `figures/*.hxs`：示例（`coverage.hxs` 读 `coverage.tsv`）；`tests/golden/*.svg` 与 `tests/golden/pdf/*.pdf`：SVG 与 PDF 的逐字节基线，PDF 场景在 `tests/pdf.rs`。
- `tools/svg2png.py`：经无头浏览器把图出成 PNG；`tools/svg2pdf.py`：同一张图出成 PDF；`tools/preview.py`：把一页专题的图摆在一张纸上；`tools/manual.py`：渲染 TikZ 手册的一页作对照（它读 `ref/` 下的手册，本仓库不带）；`tools/figures.py`、`tools/shot.py`、`tools/resvg.py`、`tools/svgpdf.py` 与 `tools/paper.py` 是它们共用的模块；`tools/make_font_subset.py`：重切内置字体；`tools/svg-pdf/`：krilla 写出端，一个单独的 crate。
- `assets/readme/`：本页的横幅与流程图，以及英文版 [`README.md`](README.md) 用的同名图。
- `skills/helixlang/`：给 AI 助手用的 skill 与 wasm 编译器源码；见[让 AI 助手作图](#让-ai-助手作图)。

</details>

## 测试

```console
$ cargo test
$ python -m unittest discover -s tools -p "test_*.py"
```

`tests/golden/*.svg` 与 `tests/golden/pdf/*.pdf` 都逐字节比较。SVG 基线用 `hxs` 重出；PDF 基线来自 `tests/pdf.rs` 的固定图形源码。提交中说明有意改动的基线及原因。

## 许可证

MIT，见 [`LICENSE`](LICENSE)。附带的字体使用 SIL Open Font License 1.1，见 [`assets/fonts/`](assets/fonts)。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/masters/helixlang-horizontal-dark.svg">
    <img src="assets/logo/masters/helixlang-horizontal.svg" width="360" alt="HelixLang 标志：hx 图标旁边是 helixlang 字样，其中的 x 是两股交叉的线，一股从另一股下面穿过。">
  </picture>
</p>

<p align="center">
  <img src="assets/readme/hero.zh-CN.svg" width="100%" alt="HelixLang 生成带排版公式的 SVG。左边五行 HXS 画出圆与余弦、正弦、正切三段，右边是完整的单位圆示意图。">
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
  <a href="docs/FUNCTIONS.md">函数索引</a> ·
  <a href="docs/spec/README.md">规范</a> ·
  <a href="docs/DESIGN.md">设计说明</a> ·
  <a href="docs/COMPATIBILITY.md">接口兼容</a> ·
  <a href="docs/INTEGRATIONS.md">集成配方</a>
</p>

HelixLang 是一门小的声明式作图语言。一份 `.hxs` 文件列出坐标、形状、文字和公式，`hxs` 把它编译成 SVG、HTML、PDF 或 PNG。公式经 [ratex](https://crates.io/crates/ratex-layout) 排版后写成路径，所以输出不依赖 TeX、KaTeX 或网页字体。

这个 crate 不认识任何应用。它没有窗口、没有 GPU，也没有应用层：几何、字宽和行的摆放都来自文件自己的 `as` 绑定，以及调用方传入的数据。

## 图例

下面每张图都是 [`docs/tutorials/`](docs/tutorials) 里的一份 `.hxs`，由 `tools/svg2png.py` 出成 PNG；`tests/tutorials.rs` 保证它们每一份都编得过。点图进入对应的教程。

<table>
  <tr>
    <td width="50%"><a href="docs/tutorials/01-a-unit-circle.md"><img src="docs/tutorials/01-a-unit-circle.png" alt="网格上的单位圆，30° 的正弦、余弦、正切用三种颜色画出，旁边一张卡片写着三条公式"></a></td>
    <td width="50%"><a href="docs/tutorials/02-a-petri-net.md"><img src="docs/tutorials/02-a-petri-net.png" alt="两张圆角底板上的 Petri 网，中间一条蛇形箭头，说明文字是 replacement of the capacity by two places"></a></td>
  </tr>
  <tr>
    <td><b>单位圆</b> · <code>as</code>、网格、扇形、公式</td>
    <td><b>Petri 网</b> · 节点、弯边、令牌、<code>wave=[2.4,12]</code></td>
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

下例用圆心、半径和角度算出圆周上的点，改写自[`01-a-unit-circle.hxs`](docs/tutorials/01-a-unit-circle.hxs)：

```hxs
250 as @cx;
270 as @cy;
130 as @r;
30 | rad() as @theta;
@cx + @r * cos(@theta) as @px;            // 圆上 30° 那一点的横坐标
@cy + @r * sin(@theta) as @py;

draw point([@cx, @cy],"o");
draw point([@px, @py],"p");
draw point([@px, @cy],"f");
draw circle("o",@r, stroke="text_secondary", width=1.2);
draw line("o","f", stroke="accent", width=3, cap="round");      // 余弦
draw line("f","p", stroke="miss", width=3, cap="round");        // 正弦
draw math([526,386],q(\sin 30^\circ = \frac{1}{2}),
    size=18, color="miss", anchor="base_west");
```

`circle`、`line` 和 `math` 构造图元，`draw` 把图元画在当前页。
位置参数在前，命名参数在后。`width=3` 设置线宽，`cap="round"` 让路径两端呈圆形。
用 `with` 调整已有值的副本，用管道连接连续的操作。

绘图指令有四条。`draw` 绘制图元，`each` 重复执行语句块，`layer` 开始一层，`page` 应用纸张设置。
例如绘图前写 `page options(bbox=[[0,0],[240,140]]);`，就把纸张定为宽 240、高 140。
裁切、间距和纸张边界的例子见[组的范围与纸张设置](docs/spec/groups.md#组的范围与纸张设置)。

坐标是逻辑像素，纵坐标向上。`accent`、`miss`、`text_secondary` 是内置调色板里的颜色名。

## 工作方式

| 输入 | 解析与求值 | 编译 | 写出 |
| --- | --- | --- | --- |
| `.hxs` 与可选数据 | `parse` 与 HelixExpr → 语句 | `compile` → 扁平 IR | SVG、HTML、PDF、PNG 或终端字符 |

开发分支使用 [HelixExpr](https://github.com/wang-q/helixexpr) 的命名参数接口，关闭 `cli` 特性。
原生和 WebAssembly 构建暂时都需要同级目录 `../helixexpr` 包含提交 `2b16f9c`，
见[依赖与发行](docs/design/23-hxs-expressions.md#依赖与发行)。
完整的 HelixExpr 程序可以原样运行。文件末尾不带分号的表达式给出返回值，含绘图语句的文件也可以返回值。
Rust 程序可以通过 `helixlang::expr` 与图稿传递值和闭包。
`30 as @angle;` 绑定角度，后面的表达式用 `@angle` 读这个数。
`sin`、`cos` 和 `tan` 按弧度计算。度数先用 `rad` 换算，例如 `60 | rad() | cos()`。
`rotate` 选项和 `polar` 函数直接用度数。
一个点用两项数组表示，如 `[10,20]`。把点列传给 `line` 画一条路径，也可以用 `map` 把每个点变成图元。
极坐标写作 `polar(30,60)`，路径中点写作 `on_path("s",0.5)`。

```hxs
[[10,10],[40,30],[70,20]] as @curve;
draw line(@curve, name="profile", stroke="accent");
circle([0,0],3, fill="warm") as @dot;
draw @curve | map(p => @dot | with(at=@p)) | group();
draw "profile"
    | on_path(0.5)
    | offset([0,12])
    | text("50%", anchor="base");
```

`map` 在三个位置复用 `@dot`，`group` 将三个圆组合起来一次绘制。
要逐项执行语句块或为每个图元保留迭代序号时，用 `each`。
最后一条[管道](docs/HELIXLANG.md#绘图参数里的管道)取路径的弧长中点，向上移动 12 像素，
构造文字图元，再把文字的基线中点放在算出的位置。

用 `as` 绑定可以[复用的样式和图块](docs/spec/groups.md)。
用命名参数和管道设置位置、样式和标注，见[图元与命名参数](docs/spec/graphics.md)。

`compile` 解析样式、名字和锚点，写出端共用同一份 IR。
编译器从字体文件量取字宽，调用 ratex 排版公式。放置公式时，宽度、上高与下深已经确定。

## 安装

当前版本：0.3.2。本文示例使用开发中的 0.4 语法，发布前请从本地源码安装。需要 Rust 1.97.1 或更新。

```console
$ cargo install helixlang     # `hxs` 命令
$ cargo add helixlang         # 添加为依赖
```

安装开发版时，先按[依赖与发行](docs/design/23-hxs-expressions.md#依赖与发行)准备同级的 HelixExpr 源码，再从 HelixLang 根目录安装。

```console
$ cargo install --path .      # `hxs` 命令
```

命令行是默认的 `cli` 特性。只要库的构建用 `default-features = false` 关掉它，这时不链接 `clap`。

## 上手

```console
$ hxs figures/tree.hxs                 # 写出 figures/tree.svg
$ hxs figures/coverage.hxs --data figures/coverage.tsv   # 点来自一张表
$ hxs figures/tree.hxs -o out/tree.html
$ hxs figures/tree.hxs -o out/tree.png --scale 2
$ hxs figures/tree.hxs figures/cube.hxs -o out/   # 每个输入写一个文件
$ hxs figures/tree.hxs --svg-embed   # 嵌入字体并保留可选中的文字
$ hxs figures/tree.hxs --svg-outline # SVG 或 -H 的文字转路径，缺字时报错
$ hxs figures/tree.hxs --font face.ttf # 用另一种字体量字宽
$ hxs --help
```

若文件只写 `[10,20,30] as @radii; sum(@radii)`，`hxs` 输出 `60`，默认不生成 SVG。
同一程序可以同时写图和返回值。批次中有返回值时，[图形摘要](docs/spec/output.md#标准输出与文件)写到标准错误。
用 `-s` 将单个输入的 SVG 或 HTML 单独写到标准输出。

## 学这门语言

- 从[单位圆](docs/tutorials/01-a-unit-circle.md)开始画一张完整的图。每篇[教程](docs/tutorials/README.md)都附有 `.hxs` 源文件和 PNG 预览。
- 在[专题示例](docs/topics/README.md)中对照代码和图形，查看坐标、样式或数据列如何影响画面。
- 按主题查求值、坐标、绘图选项和布局，见[规范目录](docs/spec/README.md)。
- 查写法和默认值，见语言规范的[图形与指令](docs/HELIXLANG.md#22-语句)和[键表](docs/HELIXLANG.md#23-键)。
- 在其他项目中使用 HelixLang，见[接入示例](docs/INTEGRATIONS.md)和[兼容性说明](docs/COMPATIBILITY.md)。
- 查实现位置以及与 TikZ、CeTZ 的差异，见[设计依据](docs/DESIGN.md)。

## 让 AI 助手作图

[仓库中的 `skills/helixlang/` 目录](https://github.com/wang-q/helixlang/tree/main/skills/helixlang) 是一份 Claude Code 的 skill：一个带 `SKILL.md` 的目录。请求里提到 HelixLang、`.hxs`，或者要用文字语言写一张图时，助手会加载它。它告诉助手怎样写 `.hxs`、编译、看结果、再改。

`skills/` 中只有集成测试使用的 `.hxs` 模板随 crates.io 包分发。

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

skill 与 `hxs` 共用 SVG 写出端。运行 `node ~/.claude/skills/helixlang/tools/render.mjs fig.hxs --data samples.tsv` 时，图稿用 `@samples` 引用表。见[覆盖度图](docs/topics/data.md)和[分类树教程](docs/tutorials/nwr-common.md)。

<details>
<summary>skill 里有什么，以及怎样与 crate 保持同步</summary>

- `SKILL.md`：工作流程。挑模板、写、编译、读 SVG 里的数、看截图、如实报告。
- `templates/` 的索引按构造函数与指令指向短例子、整图或规范段落。标为 `golden` 的例子带有来自专题或规范分册的同名 `.svg`，标为 `spec` 的例子只检查能否编译。目录里还有教程，以及按门类整理的整图示例，包括柱状图、热图、流程图、状态机、甘特图、表格、通路图和树。
- `references/` 收录语法、诊断、作图时遇到的问题、键表、调色板和[规范分册](docs/spec/README.md)。键表中的行号对应包内的 `HELIXLANG.md`。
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

## 终端预览

```console
$ hxs figures/cube.hxs --terminal --cols 80 --rows 24
```

用 `-o cube.txt` 保存纯文本，或用 `-o cube.ansi` 保留颜色。[终端预览](docs/spec/output.md#终端预览)遇到公式或标签重叠时会报错。

## PNG

当前源码默认构建的 `hxs` 可直接绘制透明 PNG。
运行 `hxs figures/tree.hxs -o tree.png` 默认输出两倍图，`--scale 3` 输出三倍图。尺寸上限见[画框与单位](docs/spec/output.md#画框与单位)。
批量输出可用 `hxs figures/tree.hxs figures/cube.hxs --png -o out`。
已有 SVG 或需要浏览器预览时，沿用 `tools/svg2png.py`。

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

粗斜体使用传入的斜体文件；未传斜体时使用传入的粗体文件。`face="serif"` 与
`face="mono"` 仍用内置 ASCII 字面。SVG 写出端把传入字体的 family 放在字体栈前面，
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

`helixlang::execute("10 as @r; circle [0,0] r=@r; @r * 2")` 同时返回图形和 `Some(Value::Int(20))`。
用 `Execution` 的 `figure`、`result` 和 `bindings()` 分别读取图形、返回值和顶层绑定。末尾加分号后返回值为 `None`。
用 `execute_with_row(source, &vars, &headers, &row)` 传入表头与[当前行](docs/spec/programs.md#输入与宿主)。
`@0` 读取原行，`@1` 读取第一列。

`compile_with(source, &vars)` 读取调用方传入的变量。要指定字体，调用 `compile_with_font(source, &vars, &font)`。
`Var::Value` 可直接传入 `helixlang::expr::Value`。编译结果的 `bindings` 字段保存图稿的顶层绑定，
`figure.number("angle")` 读取其中的数值。编译失败时返回带行列号的诊断列表。

需要从图元定位到图稿时，用 `compile_with_source_map(source, &vars, &font)`。
返回值的 `origins()` 与顶层图元一一对应，记录源码行号和所在的最内层 `each` 序号。
绑定的组内各图元指向放置它们的 `draw`。使用 Rust 注册的图块时，`Library::compile_with_source_map`
保留定义行，另用 `usepic` 记录调用位置。裁切组和透明度组还包含各自的子图元来源。
调用 `svg::to_svg_with_source_map(mapped.figure(), mapped.origins())` 将这些位置写入 SVG。
普通 `svg::to_svg` 省略来源属性。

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

- `src/syntax/parse/`：指令解析与图元值；`src/syntax/ast.rs`：语句 AST 与共用小工具；`helixlang::expr` 重新导出公共表达式库，`src/syntax/vars/` 转换调用方输入。`src/compile/`：生成 IR；`src/render/svg/mod.rs`：SVG 与 HTML 写出端；`src/render/pdf/mod.rs`：直接从 IR 写 PDF；`src/render/png.rs` 与 `src/render/terminal.rs` 分别负责 PNG 和终端字符输出。
- `src/text/math.rs`：经 ratex 排公式；`src/data/newick.rs` / `src/tree/mod.rs`：树与树的布局；`src/geometry/geom/mod.rs`：路径与箭头；`src/data/table.rs`：`--data` 背后的 TSV 读取。
- `figures/*.hxs`：示例（`coverage.hxs` 读 `coverage.tsv`）；`tests/golden/*.svg` 与 `tests/golden/pdf/*.pdf`：SVG 与 PDF 的逐字节基线，PDF 场景在 `tests/pdf.rs`。
- `tools/svg2png.py`：经无头浏览器把图出成 PNG；`tools/svg2pdf.py`：同一张图出成 PDF；`tools/preview.py`：把一页专题的图摆在一张纸上；`tools/manual.py`：渲染 TikZ 手册的一页作对照（它读 `ref/` 下的手册，本仓库不带）；`tools/figures.py`、`tools/shot.py`、`tools/resvg.py`、`tools/svgpdf.py` 与 `tools/paper.py` 是它们共用的模块；`tools/make_font_subset.py`：重切内置字体；`tools/svg-pdf/`：krilla 写出端，一个单独的 crate。
- `assets/readme/`：本页的横幅，以及英文版 [`README.md`](README.md) 用的同名图。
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

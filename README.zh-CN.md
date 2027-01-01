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
  <a href="docs/examples">图稿集</a> ·
  <a href="docs/charts">图形与画法</a> ·
  <a href="docs/topics">数据分析案例</a> ·
  <a href="docs/FUNCTIONS.md">函数索引</a> ·
  <a href="docs/spec/README.md">规范</a> ·
  <a href="docs/DESIGN.md">设计说明</a> ·
  <a href="docs/INTEGRATIONS.md">集成配方</a>
</p>

HelixLang 在 [HelixExpr](https://github.com/wang-q/helixexpr) 上增加绘图函数和指令。
一份 `.hxs` 程序可以只计算、只作图，也可以同时返回值和图形。
命令行 `hxs` 和 Rust 库共用编译器，支持 SVG、HTML、PDF、PNG 和终端预览。
[HelixTeX](https://github.com/wang-q/helixtex) 解析公式，[HelixDraw](https://github.com/wang-q/helixdraw/tree/v0.1.0/crates/helixdraw-typeset) 负责正文、公式、列表和表格的排版。
`latex([0,0],q(Area $\pi r^2$))` 在同一条[图注](docs/spec/text.md#latex-片段)中混排正文和行内公式。
图注还可以包含表格和列表。

## 画一个圆并返回直径

将下面三行保存为 `first.hxs`。

```hxs
10 as @r;
draw [0,0] | circle(@r, fill="accent");
@r * 2
```

`as` 绑定半径。管道把圆心 `[0,0]` 传给 `circle` 的第一个参数，`draw` 把圆画出来。
末行表达式返回直径 `20`。给末行加上分号，图形不变，程序不再返回值。

## 从源码运行

当前版本：0.4.1。可用 `cargo install helixlang` 安装发布版。
**本页示例使用开发中的 0.4 语法。** 构建本分支需要 Rust 1.97.1 或更新版本。
在 HelixLang 仓库根目录运行以下命令。

```console
$ cargo install --locked --path .
$ hxs first.hxs
```

`hxs` 将直径为 20 的浅蓝色圆写到 `first.svg`，画框为 20 × 20，标准输出为 `20`。
也可以免安装运行 `cargo run --locked --bin hxs -- first.hxs`。
若文件只写 `[10,20,30] as @xs; sum(@xs)`，默认只输出 `60`，不生成 SVG。

## 复用点列并标出路径中点

```hxs
draw rect([0,0],[100,70], fill="bg");
[[10,10],[45,30],[85,20]] as @points;
draw line(@points, name="profile", stroke="accent");

circle([0,0],3, fill="warm") as @dot;
draw @points | map(p => @dot | with(at=@p)) | group();
draw "profile"
    | on_path(0.5)
    | offset([0,12])
    | text("50%", anchor="base");
```

第一条语句画深色背景。坐标用逻辑像素，纵坐标向上增大。点列既用来画折线，
也用来放置 `@dot` 的三个副本。最后一条管道按弧长取中点，向上移 12，再把文字的基线中点放在那里。

要生成一组值用 `map`，逐项执行一组指令用 `each`。
详见[图元与命名参数](docs/spec/graphics.md)、[坐标](docs/spec/coordinates.md)和[样式与组](docs/spec/groups.md)。

## 共用绘图函数

开发版 `hxs` 已内置 HXS 标准库。只复制可执行文件就能使用。将下面的图稿保存为 `main.hxs`，运行 `hxs main.hxs`。

```hxs
import("plot.hxs") as @plot;
draw @plot:geom:dot("accent",3) | with(at=[10,10]);
draw @plot:geom:barred("warm",6,2) | with(at=[30,10]);
```

一条导入就能使用[绘图标准库](docs/FUNCTIONS.md#绘图标准库)的全部函数。按用途取字段。
例如 `@plot:stat:boxplot(@values)` 计算须端和离群值，`@plot:geom:box` 用五个位置画箱体，离群值另画。
循环中反复调用的函数可以提前取出，例如在 `each` 前写 `@plot:position:jitter as @jitter;`。

[柱状图](docs/charts/bar.md#保留最短的柱)可把数据写进图稿。`@plot:data:rows(["id","x"],[["001",2],["002",3]]) as @rows;` 保留文本编号，系列用 `data=@rows` 取数。
[分组](docs/INTEGRATIONS.md#按样式分组)时，`@plot:data:split(@rows,@styles,"panel")` 按 `panel` 列匹配样式表的 `key`，按样式次序返回有数据的组，保留组内行序。

要用项目自己的函数，把 `p => circle(@p,3,fill="accent")` 保存为 `dot.hxs`，末尾不加分号。
在同一目录将 `main.hxs` 改成下面的写法。

```hxs
import("./dot.hxs") as @dot;
draw @dot([10,10]);
draw @dot([30,10]);
```

含 `/` 的路径相对于导入者所在的目录，不能越过项目根。与内置库同名的项目文件写成 `./plot.hxs`。
Rust 和 WASM 可直接从一份源码使用标准库，另用虚拟文件表提供项目文件。

## 导出图形

以下命令使用仓库中的图稿和数据。

```console
$ hxs figures/tree.hxs -o out/tree.html
$ hxs figures/splicing.hxs -o out/splicing.png --scale 2
$ hxs figures/splicing.hxs -o out/splicing.pdf
$ hxs figures/cube.hxs --terminal --cols 80 --rows 24
$ hxs figures/coverage.hxs --data figures/coverage.tsv -o out/coverage.svg
```

散点密集时，在一个系列上写 [`scatter(...,raster=2)`](docs/INTEGRATIONS.md#散点图的混合导出)，
或用 `--raster-scatter 2` 为整幅图设置默认倍率。导出 SVG、HTML 或 PDF 时，
选中的散点按两倍采样画成透明位图，坐标轴、图例样例和直线保留矢量轮廓。省略倍率时散点仍是矢量图形。

用 `-s` 把 SVG 或 HTML 写到标准输出。标签含中文时，导出 PNG、PDF 或文字转路径的 SVG
要用 `--font` 指定含相应字形的字体。另见[输出与字体](docs/spec/output.md)、
[浏览器预览](docs/INTEGRATIONS.md#从-svg-生成预览)和[表格输入](docs/spec/data.md#用覆盖度图核对点数组)。

## 图例

点击图片可查看分步讲解、独立示例和完整图稿。[在线手册](https://wang-q.github.io/helixlang/)可以按标题、图名和源码搜索。
从图例可进入[画廊](https://wang-q.github.io/helixlang/#gallery)对照源码与图形，或在[在线编译器](https://wang-q.github.io/helixlang/#play)中带着原表修改图稿。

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

## 查函数和选项

- [按功能查函数](docs/FUNCTIONS.md)，按名称查[选项和默认值](docs/HELIXLANG.md#23-键)。
- [语言规范与图例](docs/spec/README.md)、[图形与画法](docs/charts/README.md)、[数据分析案例](docs/topics/README.md)和[诊断](docs/spec/diagnostics.md)。
- [Rust 接入](docs/INTEGRATIONS.md#rust-调用入口)、[接口与版本](docs/INTEGRATIONS.md#接口与版本)和[变更记录](CHANGELOG.md)。
- [架构与源码分工](docs/ARCHITECTURE.md)和[构建与核对](docs/maintenance/README.md)。

## 作为 Rust 库使用

运行本分支的示例时，将当前仓库作为路径依赖。`execute` 同时取得图形和返回值，只取图形可用 `compile`。

```rust
let run = helixlang::execute("10 as @r; draw circle([0,0],@r); @r * 2").unwrap();
assert_eq!(run.result, Some(helixlang::expr::Value::Int(20)));
let svg = helixlang::svg::to_svg(&run.figure);
```

`run.bindings()` 提供顶层绑定。传入表头和当前行可用 [`execute_with_row`](docs/spec/programs.md#输入与宿主)。
只构建库时用 `default-features = false` 关闭命令行。位图和终端输出需启用 `png` 特性。

## 让 AI 助手作图

从含 `helixlang-skill.zip` 的 [Release](https://github.com/wang-q/helixlang/releases) 下载压缩包。
包内的 WebAssembly 编译器可在 Node.js 22 或更新版本上离线运行。截图另需 Chrome、Edge 或 Chromium。

```console
$ unzip helixlang-skill.zip -d ~/.claude/skills/
$ node ~/.claude/skills/helixlang/tools/selftest.mjs
```

渲染和传入表格的命令见[离线作图工具](docs/INTEGRATIONS.md#离线作图工具)。
使用开发版语法时，按[维护说明](https://github.com/wang-q/helixlang/blob/main/skills/helixlang/maintain/README.md)从本分支构建技能包。

## 许可证

代码采用 [MIT](LICENSE) 许可证。[内置字体](https://github.com/wang-q/helixdraw/tree/v0.1.0/crates/helixdraw-ir/assets/fonts)采用 SIL Open Font License 1.1。

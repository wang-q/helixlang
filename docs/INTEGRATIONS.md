# 集成配方

[在线编译](#在线编译)时可以随图稿载入[表格](#带表格的图稿)，也可以[从图元定位到源码](#从图元定位到源码)。
Rust 调用方可以[编译图稿](#rust-调用入口)，也可以[直接生成图元](#rust-调用方直接生成图元)。
已有数据时可直接传入[树节点](#直接绘制外部树)、[点列](#多系列点线图)和[位图](#位图与分页)。
在终端上看数据见[字符图](#按行列排布统计图)，生成 PNG 见[组合数据图层](#组合数据图层)。
命令行可以[批量导出](#命令行导出)、[从 SVG 生成预览](#从-svg-生成预览)，也可以使用[离线作图工具](#离线作图工具)。
图稿用 [`plot.hxs`](#绘图标准库的用法) 共用统计、几何和排版函数。
用命令行生成文档插图见 [Pandoc](#pandoc-html)、[Quarto](#quarto-html) 和 [GitHub Actions](#github-actions-批量生成)。
数据图求值超限或输出文件过大时，见[绘图问题排查与经验](LESSONS.md)。

## 接口与版本

版本约定覆盖 [.hxs 语言规范](HELIXLANG.md)、[命令行选项](#命令行导出)和
[`helixlang` 的公开接口](../src/lib.rs)，包括公开字段和枚举变体。
0.x 期间，破坏性变化提高次版本号。自 1.0 起，破坏性变化提高主版本号，兼容新增提高次版本号，兼容修复提高修订号。
[变更记录](../CHANGELOG.md)以最近一次发布为基准，列出用户可见的变化和需要改写的用法。
从 0.3.x 升级时，见[0.4 的图稿和 Rust 接口改动](../CHANGELOG.md#breaking-changes-for-04)。

脚本按退出状态和输出文件判断结果。帮助和诊断的措辞、SVG 和 PDF 的确切字节都可能变化。
Rust 调用方可直接读写 [`Figure` 和 `Item`](spec/ir.md#图形和图元)，跨版本存储时应自行约定格式。
画廊和技能包使用的 [WASM 适配器](../skills/helixlang/maintain/wasm/)随源码一起构建，内部的 C 接口、缓冲区协议和 JSON 字段没有独立版本保证。

## Rust 调用入口

- 已有 `.hxs` 字符串时，用 `compile` 得到 `Figure`。传入变量用 `compile_with`，
  同时指定字体用 `compile_with_font`。还要取得[程序返回值](spec/programs.md#取得结果)时用 `execute` 一组接口。
- 图元已排好位置时，用 `figure_of` 计算画框。调用方自行设置 `Style`，
  语言层的阴影、锯齿与虚线空档调整只在编译图稿时展开。
- 将同一份 `Figure` 传给 `svg::to_svg` 或 `pdf::to_pdf`。
  需要实际字形的写出端遇到[缺字](spec/output.md#字体与缺字)会报错。
  用 `Font::from_bytes` 读入含这些字的字体后，须用同一份字体重新排版。
  PNG、终端预览和局部位图需要 `png` 特性，默认构建已启用。

只写出已有图元时，可以单独依赖 [`helixdraw-render` 0.1.0](https://github.com/wang-q/helixdraw/tree/v0.1.0/crates/helixdraw-render)。
`helixdraw_render::ir` 与 `helixlang::ir` 转出同一组 [`helixdraw-ir` 图元](spec/ir.md#图形和图元)。
默认提供 SVG、HTML 和 PDF，启用 `png` 后还可写出 PNG 和预览终端字符。
已有整图时，`helixdraw_render::svg::to_svg(fig.drawing())` 与 `helixlang::svg::to_svg(&fig)` 产生相同的字符串。
直接构图时，用 `Drawing { items: &items, bounds, font }` 指定图元、画框和字体。
[批量圆点](../tests/writers/drawing.rs)可用 `helixlang::ir` 下的 `Markers::new`、`MarkerKind::Circles` 和 `Disks` 构造。
指定 `MarkerRaster` 时，向量写出端需要启用 `png`。修改图元后，导出时会重新检查[散点位图的累计像素数](spec/output.md#散点层的导出倍率)。
多页文档的 `helixdraw_render::pdf::PdfPage::new` 接受每页的视图，根包的同名构造函数仍接受 `&Figure`。

固定图例可缓存 `Figure`，重绘时复用。树或表格变化时重新编译，随输入重新计算位置。
指针、进度标记等频繁变化的内容可以在 Rust 中[直接生成图元](#rust-调用方直接生成图元)，复用其余布局。

优先用构造函数创建图元。改变 `Figure.items` 后，需重新计算 `Figure.bounds` 或保留调用方指定的固定画框。

### 读取求值工作量

`DEFAULT_WORK_LIMIT` 是目标平台的默认额度。原生端每份 1000 万单位，WASM 每份 100 万单位。宿主可以在调用时指定额度。下面的图稿只有一次普通求值，`abs` 和实参各扣一个单位。

```rust
use helixlang::{Font, Vars, WorkOptions, WorkProfile};

let mut report = WorkProfile::default();
let work = WorkOptions { limit: 2, profile: Some(&mut report) };
let result = work.execute("abs(7)", &Vars::new(), Font::builtin()).unwrap();
assert_eq!(result.result_text().unwrap().as_deref(), Some("7"));
assert_eq!(report.charged, 2);
```

文件项目调用 `work.compile_with_loader(entry, text, vars, font, resolve, read)`。不收集统计时给 `profile` 传 `None`。有导入时，库初始化、入口、绘图参数和闭包共用一份额度。没有导入时，独立求值各有一份，循环各轮分别计量。零额度会拒绝第一笔正数扣费。分段导出中间函数的独立额度与求值额度等大。

单份图稿调用 `execute_with_profile`，文件项目向 `compile_with_loader_and_profile` 的最后一个参数传入 `Some(&mut profile)`。两者每次调用都清空旧记录。先读取统计，再处理执行结果，就能保留出错前的扣费。

```rust
use helixlang::{Font, Vars, WorkProfile, execute_with_profile};

let mut profile = WorkProfile::default();
let result = execute_with_profile(
    "map([1,2,3], x => @x * 2)", &Vars::new(), Font::builtin(), &mut profile,
);
let assigned: u64 = profile.sites.values().map(|s| s.exclusive).sum();
assert_eq!(assigned + profile.unattributed, profile.charged);
assert!(result.is_ok());
```

`sites` 的键依次是源码名、行和列。单源码入口名为 `hxs`，项目文件用项目内的名字，标准库用 `std:data/rows.hxs` 等带 `std:` 前缀的名字。外部闭包即使与项目文件同名，也不能将其扣费归给该文件。字段含义见[求值工作量](spec/output.md#求值工作量)。

### 数值散点的图元

用 `table::read_columns` 读入[数值表](HELIXLANG.md#294-从-tsv-读表)，把
`Var::Columns("samples".into(), columns)` 放在顶层输入的 `samples` 键下。
数值表散点使用内置标记。未指定 `error` 或 `low`、`high` 时，同一系列中半径大于零的点合为一个 [`Item::Markers(batch)`](spec/ir.md#绘制次序和画框)。
整批共用一条来源，图例仍单独绘制。若所有点的半径都为零，省去这一批。

`batch.centers()` 返回按绘制顺序排列的中心切片，已包含外层变换。
需要轮廓时遍历 `batch.paths()`，普通轮廓得到 `Item::Path`，指定半径、填色、面积或连续颜色的圆点得到 `Item::Circle`。
重复坐标要逐次绘制，合并填充会改变半透明标记重叠处的颜色。
指定对称误差列或成对的绝对端点时，编译器仍按行交替放置误差线和标记。
数值轴有[视窗](spec/chart.md#只裁切数据的视窗)时，在 `Item::Clip` 的子项中找散点批次。批次保留视窗外的点。
SVG、PDF 与 PNG 写出时按标记的外沿检查它是否可能进入裁切区，见[百万行局部放大](maintenance/large-data-graphics.md#百万行局部放大)。

### 数值表的分箱

同一份输入可用 `bin_counts(@samples,"x",@xe)` 求一列的频数，或用 `bin_counts(@samples,"x",@xe,"y",@ye)` 求二维矩阵。
改用 `bin_sums(@samples,"x",@xe,"y",@ye,"w") as @b;`，一次得到 `@b:count` 和 `@b:sum`，可分别交给 `@plot:geom:tiles`。沿用 `@b:x_edges` 和 `@b:y_edges` 可让两幅图中的格子一一对应。
图稿和它导入的函数都能按名字读取本次登记的列。只登记允许整幅图使用的表。表达式里拿到的 `@samples` 是表名，不能对它逐行 `map`。
每次分箱最多读 100 万行，每行按参与统计的列数计[统计工作量](spec/chart.md#分箱与核密度)。同表再画散点，按散点系列另计行数。见[百万行实测](maintenance/large-data-graphics.md#从数值列直接分箱)。

### 数值表的面积图元

已在制表时算出上下界的数值表也用 `Var::Columns` 传入。若顶层键为 `samples`，系列写成 `area(data=@samples,x="x",low="lo",high="hi")`。需要先用[面积堆叠](#面积堆叠)累计时，传入普通数组，库函数不能把表名当作记录读取。

线性和阶梯连接的每一段生成一个闭合的 `Item::Line`。单调曲线段有三项或更多观测时生成 `Item::Path`，其中只有一个闭合子路径。两条边界的顶点方向相反。[百万行区间表](maintenance/data-graphics.md#百万行区间表)只生成一个表示面积的图元。前一百万个顶点沿上界从左到右，后一百万个顶点沿下界返回。

### 图稿输入与顶层绑定

把原文、`&Vars` 和 `&Font` 交给 [`parse::parse_with`](../crates/helixlang-syntax/src/syntax/parse/mod.rs) 可以取得带行号的 `Vec<Stmt>`。
没有外部变量且使用内置字体时可用 `parse::parse_subset`。两者都在解析时计算绑定与参数。
只对公共表达式求值时，依次使用 `helixlang::expr::parse`、`bind` 和 `eval`。绘图函数由图稿入口注册。

取图形和结果时，用 `execute`、`execute_with` 或 `execute_with_font`。传入表头和当前行时用
[`execute_with_row`](spec/programs.md#输入与宿主)。已有图块库用 `Library::execute`，
带来源的编译结果用 `SourceMappedFigure::execution()`。
`Execution::result` 中 `None` 表示没有返回值，`Some(expr::Value::Null)` 表示显式返回空值。
`has_drawing()` 判断源码是否含绘图语法，空数组上的 `each` 也算。
`label_overlaps()` 返回诊断切片，每张图表最多一条，给出[逐行标注重叠](spec/output.md#检查画框)的系列和行号。编译仍成功，可用同一次执行的图形检查位置。

`Var::Value` 可以直接传入[公共值](HELIXLANG.md#29-变量)。下例把整数 10 作为外部输入，
在图稿里将计算结果 12 绑定给 `r`。`bindings` 保留整数类型，`number` 把数值转成 `f64`。

```rust
use helixlang::{Var, Vars, compile_with, expr::Value};

let vars = Vars::from([("size".into(), Var::Value(Value::Int(10)))]);
let figure = compile_with("@size + 2 as @r; draw circle([0,0],@r);", &vars).unwrap();
assert_eq!(figure.bindings["r"], Value::Int(12));
assert_eq!(figure.number("r"), Some(12.0));
assert!(!figure.bindings.contains_key("size"));
```

绑定表只列出图稿引入的名字。读取大整数时直接用 `bindings`，避免转换成浮点数时丢失低位。

### 图块和语法树

`Library::register_pic` 在注册时求值。指定输入和字体用 `register_pic_with`。
`Library::compile_with_source_map` 分别保留图块定义与调用处的行号和循环序号。
[`SourceOrigin`](../crates/helixlang-engine/src/compile/source.rs) 的 `usepic: Option<PicCall>` 记录调用位置，
没有子项的普通图元可用 `SourceOrigin::leaf` 构造来源。
`draw usepic("jack",name="a",ports=["out"]);` 在实例里单独解析绘图名。
[两次放置同一图块](../crates/helixlang-engine/tests/ports.rs)时，`Figure::names` 只记录实例名及它们[公开的位置](spec/groups.md#公开图块内的位置)。
[按行列排版](spec/groups.md#按行列排版)平移图元后，来源仍指向原来的绘图语句。

给编辑器提供图稿位置时，调用 `compile_with_source_map(source, &vars, &font)`，
再把 `mapped.figure()` 和 `mapped.origins()` 传给 `svg::to_svg_with_source_map`。
普通 `svg::to_svg` 不写来源属性。组内子图元如何定位见[源码位置](spec/rendering.md#源码位置)。

`ast::Stmt::Meet` 的 `take` 为 `Option<ast::Take>`。`Direction(x,y)` 为局部方向，
`Index(n)` 为沿第一个对象从 1 起的序号。`None` 要求恰有一个交点。
`ast::Value::Array(expr::SharedList)` 保留数组元素的类型，[图表](spec/chart.md#数值精度)读取数值列时转为 `f64`。
标注的 `Keys` 用 `position` 与 `text` 分别保存位置与文字，直接标注数组仍转成 `Beside`。
独立模板用 `vars::interpolate` 显式格式化。`runs::parse` 接收已解码的文字，换行传实际换行符。

## 多文件图稿

只用[内置标准库](spec/programs.md#静态导入)时，`compile`、`execute`、`parse::parse_with` 及带来源或工作量报告的入口都能直接接收正文。下面这份图稿不需要文件表。

```rust
let fig = helixlang::compile(
    "import('plot.hxs') as @plot; draw @plot:geom:barred('accent',3,2);"
).unwrap();
assert_eq!(fig.items.len(), 2);
```

图稿仍可使用调用方传入的变量和字体。`execute_with_row` 保留表头和当前行，导入别名不能与表头重名。
用 `Library` 编译时，入口可以同时使用标准库和已注册的图块、坐标。`register_pic` 只接收语句序列，不能在图块中写 `import`。

导入项目文件时，Rust 调用方须提供文件表或加载器。例如下面的 `./dot.hxs` 指向同目录文件。文件表的键仍写 `dot.hxs`。
项目文件与内置库同名时，见[核对库的来源](LESSONS.md#改了图稿旁的库出图没有变化)。

`compile_files` 接收入口名、包含入口的 `BTreeMap<String, String>`、输入和字体。
文件表的顶层是项目根，两个名字归一到同一路径时建表失败。按需读取可用 `compile_with_loader`，
由宿主把项目路径解析为项目内的唯一名字，再按名字提供源码。磁盘宿主负责检查符号链接。内置库不经过这两个回调。
入口名、文件表的键和解析回调返回的名字都表示项目文件，即使名字恰好是 `plot.hxs`。这些位置都不能使用 `std:` 前缀。

```rust
use helixlang::{Font, Vars, compile_files};

let files = [
    ("main.hxs".into(), "import('./dot.hxs') as @dot; draw @dot([3,0]);".into()),
    ("dot.hxs".into(), "p => circle(@p,2)".into()),
].into();
let mapped = compile_files("main.hxs", &files, &Vars::new(), Font::builtin()).unwrap();
assert_eq!(mapped.figure().items.len(), 1);
```

`mapped.execution()` 同时保留返回值和图形，`mapped.origins()` 给出各项在入口中的来源。
若调用返回 `Err(errors)`，用 `errors[0].file` 选取源码，再用 `errors[0].diag` 取行列和消息。
换用单源码入口时，核对[诊断类型](HELIXLANG.md#6-错误与诊断)和[跨文件的错误位置](spec/diagnostics.md#跨文件的错误位置)。

WASM 的 `hxs_compile` 和 `hxs_compile_traced` 直接接受使用标准库的图稿。只需表格或变量时，数据中可省略 `entry` 和 `files`。
导入项目文件时，`hxs_compile_with_data` 和 `hxs_compile_traced_with_data` 仍用第一块缓冲区传入口正文。
第二块传下面的 JSON，`files` 只列库文件，不能重复入口。`tables` 和 `vars` 可同时传入。
项目诊断在 `line`、`col`、`msg` 外增加 `file`。调用方负责提供文件，WASM 不读取磁盘或网络。

```json
{"entry":"main.hxs","files":{"dot.hxs":"p => circle(@p,2)"}}
```

## 绘图标准库的用法

在文件开头写一次 `import("plot.hxs") as @plot;`。完整的[函数索引](FUNCTIONS.md#绘图标准库)按职责列出各组函数的参数和返回值。
本节按画图任务说明几组函数怎样合用。

| 要做的图 | 先算什么 | 再画什么 |
| --- | --- | --- |
| [两组信号](#按样式分组) | `data:split` 按样式表取组 | [点标记](#点标记)和各组折线，图例保留组序 |
| [有缺口的变宽折线](#连续段与变宽折线) | `data:runs` 取出连续有效段 | 每段用 `geom:trail`，末端文字用 `position:spread` 排开 |
| [多组密度](#分箱与分布) | `stat:kde` 估计密度，`stat:five` 取五个位置 | `geom:violin` 和 `geom:box` 共用一根轴 |
| [玫瑰图](#扇形与径向坐标) | 按等角分配类别，`scale:sector_radius` 换算累计读数 | `geom:rose` 画出各层，独立扇区也可用 `geom:sectors` |
| [流量图](#集合与流量) | `layout:sankey` 分配节点和端口 | 用 `geom:ribbon` 生成每条连接带的轮廓 |
| [多面板图](#分面与共用图例) | `facet:wrap` 按键分行，`scale:axis` 确定范围 | `facet:shared` 共用范围，`scale:legend` 画跨面板的图例 |

表中库函数名省略了 `@plot:`。例如 `data:split` 的完整写法是 `@plot:data:split(@rows,@styles,"key")`。
写成 `@plot:stat:five(@xs)` 取绘图库的五数摘要，写成 `stat:median(@xs)` 直接调用[公共统计函数](spec/programs.md#概率分布与样本统计)。
若表格已占用 `@plot`，导入时另取别名即可，例如 `import("plot.hxs") as @p;` 和 `@p:data:split(…)`。
一个函数在 `each` 里逐行调用时，[先在循环外绑定](LESSONS.md#逐点调用库函数时超限)。

### 点标记

下面两个函数都返回以局部原点为圆心的匿名组，长度用逻辑像素。
如需自定样式，可以把[函数定义](../crates/helixlang-syntax/library/geom/marks.hxs)复制到图稿目录，改用 `import("./marks.hxs") as @marks;`。
这份项目文件直接给出 `@marks:dot` 和 `@marks:barred`，另用 `@plot` 保留内置版本。

| 调用 | 参数 | 画出的内容 |
| --- | --- | --- |
| `@plot:geom:dot(ink,r)` | 填色、正半径 | 实心圆 |
| `@plot:geom:barred(ink,r,half)` | 填色、正半径、横线半长 | 实心圆上覆盖一条颜色为 `text` 的水平线段 |

横线端点的横坐标为 `-half` 和 `half`，纵坐标均为 0。通常传正数，负数会交换端点。
半长为零时，普通绘图按重合端点处理，[散点标记](spec/chart.md#自定义散点标记)在 `mark` 的第 2 项报错。
横线可以伸出圆外，图例会为描边留出空间。
填色无效时，诊断指向库中构造圆的填色参数，随后列出调用位置。

把下面两份入口保存到同一目录，运行 `hxs pair.hxs chart.hxs`。

`pair.hxs` 在两个位置使用不同的函数。

```hxs
import("plot.hxs") as @plot;
@plot:geom:dot("accent",3) as @a;
@plot:geom:barred("warm",6,2) as @b;
draw @a | with(at=[10,10]);
draw @b | with(at=[30,10]);
```

左圆半径为 3，右圆半径为 6。右圆中的横线从 (28,10) 到 (32,10)。这张图同时检查两个实例的颜色、尺寸和局部原点。

`chart.hxs` 在系列外构造一次标记。

```hxs
import("plot.hxs") as @plot;
@plot:geom:barred("accent",3,2) as @mark;
draw chart([0,0],[200,100])
    | scatter(x=[1,2],y=[3,5],mark=@mark,legend="A");
```

两个样本和图例共用同一份标记。普通放置用 `with(at=…)`，传给 `scatter` 的组保留局部原点。
把 `chart.hxs` 中的半长从 2 改为 14，横线变长，图例文字向右移，两个样本的圆心保持原位。

[分组统计](topics/groups.md#长表与样式表)把半径和横线半长固定为 3 和 2，用 `@symbol` 分别接收两种填色。若多幅图共用同一份样式表，可以把 `plot.hxs` 的导入、`@symbol` 和样式数组放进 `lib/styles.hxs`，以数组为末表达式。主图写 `import("lib/styles.hxs") as @styles;`。

### 按样式分组

`@plot:data:split(rows,styles,g)` 按样式表次序取组。前两项是记录数组，`g` 是数据表中分组列的名称。分组列和样式表的 `key` 都用文本，区分大小写，不把数字转换成文本。

将下面的入口保存为 `main.hxs`，把[六行样本](charts/shared.tsv)放在同一目录，运行 `hxs main.hxs --data shared.tsv`。

```hxs
import("plot.hxs") as @plot;
[
    [["key","bottom"],["ink","warm"]],
    [["key","top"],["ink","accent"]]
] as @styles;
@shared | @plot:data:split(@styles,"panel") as @parts;
map(@parts,p => {
    @p:style as @s;
    ["line",options(data=@p:rows,x="x",y="y",error="err",stroke=@s:ink,legend=@s:key)]
}) as @items;
draw concat(chart([0,0],[300,120]),[["items",@items]]);
```

第 6 行把 `@shared` 传给字段中的函数，等价于 `@plot:data:split(@shared,@styles,"panel")`。
结果按样式表次序排列，每项有两个字段。`style` 是完整的样式记录，`rows` 是该组全部原始记录，保留输入次序和重复行。样本表以 top 开头，图中仍先画 bottom，图例也按 bottom、top 排列。颜色和误差列在入口里指定。分组函数不换算单位，也不按横坐标重排。

样式表里没有观测的组跳过。即使没有观测，样式键也必须唯一，重复时 `zip_strict` 报告预期长度 1 和实际条数，诊断不含重复键名。数据里有未知组时，`row_by_key` 报告缺少的键。缺少分组字段或键值类型不符时，`group_by` 在取键处报错。空数据数组与合法样式表得到 `[]`，此时入口应先决定是否绘图。任一数组为 `null` 时返回 `null`。只有一行的组仍返回数组，是否连线由图稿决定。

多面板共用同一批行时可复用 `@parts`。数据量大时，分组结果和各系列选项都计入求值工作量。实测规模见[分组库验收](maintenance/hxs-libraries.md#分组库验收)。

下面三个绘图示例都导入 `plot.hxs`，数据写在图稿中。把每段单独保存为入口文件，例如把第一段保存为 `order.hxs`，在同一目录运行 `hxs order.hxs`。
样式里的 `key` 用来匹配数据。改颜色、换一种语言显示图例文字，都不改变行的归属。`@plot:data:split` 只要求样式含有 `key`，其余字段由图稿读取。

#### 单点组排在图例第一行

用 [`@plot:data:rows`](spec/data.md#在图稿中写表) 在图稿中写两张表。观测表的 `k` 对应样式表的 `key`。
样式表按 B、A、C 排列。B 只有一个点，A 有两个点，C 没有观测。
要让所有点覆盖折线，先为至少有两个样本的组准备折线，再为每个有观测的组准备散点。趋势线按横坐标、纵坐标排序，散点保留组内输入次序。
最后把两个数组[一次放入图表](HXS-STYLE.md#h01-先构造系列再放入新图表)。

```hxs
import("plot.hxs") as @plot;
@plot:data:rows(["t","k","z"],[
    [1,"B",5],
    [3,"A",4],
    [1,"A",2]
]) as @rows;
@plot:data:rows(["key","ink"],[
    ["B","warm"],
    ["A","accent"],
    ["C","text"]
]) as @styles;
@rows | @plot:data:split(@styles,"k") as @parts;
map(filter(@parts,p => count(@p:rows)>1),p =>
    ["line",options(data=sort_by(@p:rows,r => [@r:t,@r:z]),
        x="t",y="z",stroke=@p:style:ink,dash=[5,3])]) as @lines;
map(@parts,p => ["scatter",options(data=@p:rows,x="t",y="z",
    stroke=@p:style:ink,legend=@p:style:key)]) as @dots;
draw concat(chart([0,0],[200,120]),[["items",concat(@lines,@dots)]]);
```

系列依次为 A 线、B 点、A 点。只有散点给出 `legend`，所以图例的第一行是 B 的暖色圆，第二行是 A 的蓝色圆。
调换 `concat(@lines,@dots)` 的两个参数，虚线会画在散点上方，图例行序不变。反转输入行只会改变两个蓝点的绘制次序。

要让第二行同时解释虚线和圆，在两处 `stroke=@p:style:ink` 后分别加上 `,legend_key=["signal",@p:style:key]`。
散点仍给出文字和行序。[复合图例](spec/chart.md#复合图例)中，交换系列次序会改变 A 格内虚线和圆的覆盖关系。B 仍只有一个圆，C 不占行。

#### 两条同色路线与返回点

[路线与地点](spec/chart.md#不同表共用位置尺度)中的路线向左返回。若另一条路线的顶点穿插在表中，按 `route` 取组，各组保留原来的行进次序。
两条折线都用 `text` 色，另一个散点系列给出两个地点。

```hxs
import("plot.hxs") as @plot;
[
    [["route","A"],["east",1],["north",2]],
    [["route","B"],["east",1],["north",4]],
    [["route","A"],["east",4],["north",5]],
    [["route","B"],["east",3],["north",3]],
    [["route","A"],["east",2],["north",6]]
] as @rows;
@plot:data:split(@rows,[[["key","A"]],[["key","B"]]],"route") as @parts;
map(@parts,p => ["line",options(data=@p:rows,x="east",y="north",stroke="text")]) as @routes;
draw concat(chart([0,0],[250,150]),[["items",@routes]])
    | scatter(x=[0,5],y=[1,4],stroke="warm");
```

地点仍在 (0,0) 和 (250,90)。A 的末段从 (200,120) 返回 (100,150)，B 从 (50,90) 画到 (150,60)。按描边分组会把两个起点直接连起来。若给 A 的顶点按横坐标排序，返回的一段就会消失。

#### 同一位置的总体和分组均值

下例要求表非空且只有一个横坐标。菱形用全表均值 `(1 + 100 + 4) / 3 = 35`，两个圆用 A、B 的组均值 50.5 和 4。
如果从组均值恢复总体均值，要按样本数 2、1 加权。给两个组相同的权重会得到 27.25。

```hxs
import("plot.hxs") as @plot;
[
    [["t",1],["z",1],["k","A"]],
    [["t",1],["z",100],["k","A"]],
    [["t",1],["z",4],["k","B"]]
] as @rows;
[
    [["key","A"],["ink","accent"]],
    [["key","B"],["ink","warm"]]
] as @styles;
@plot:data:split(@rows,@styles,"k") as @parts;
(rs => sum(map(@rs,r => @r:z)) / count(@rs)) as @mean;
unique(map(@rows,r => @r:t)) as @xs;
["scatter",options(x=@xs,y=[@mean(@rows)],stroke="text",mark="Diamond",legend="All")] as @all;
map(@parts,p => ["scatter",options(x=@xs,y=[@mean(@p:rows)],
    stroke=@p:style:ink,legend=@p:style:key)]) as @dots;
chart([0,0],[200,200],x_axis=options(min=0,max=2),y_axis=options(min=0,max=100)) as @c;
draw concat(@c,[["items",concat([@all],@dots)]]);
```

三个样本的横坐标都是 100，菱形中心在纵坐标 70，两个圆心在 101 和 8。
将 B 的 `warm` 换成 `accent`，两个圆同色，仍有三个中心和三项图例。
删除 B 的观测后，总体与 A 的均值都是 50.5，两个样本重合，图例仍显示 All、A。

若只把 B 的横坐标改成 2，`@xs` 有两项，均值只有一项，图表会报列长不等。
多位置的表须先按位置划分参与统计的行。散点和均值各用一组观测的例子见[筛选与均值](spec/chart.md#只画一部分观测时用哪些行求均值)。

#### 两列文本不能直接用分隔符拼接

面板和组分别为 `("A-B","C")`、`("A","B-C")`。用短横线连接两列会得到两个相同的 `"A-B-C"`。
可以先按面板取行，再按面板内的组取行。以下程序只返回数据，末行不加分号。

```hxs
[
    [["panel","A-B"],["k","C"],["z",2]],
    [["panel","A"],["k","B-C"],["z",8]]
] as @rows;
group_by(@rows,r => @r:panel) as @panels;
flat_map(@panels,([panel,rows]) =>
    map(group_by(@rows,r => @r:k),([k,rs]) =>
        [@panel,@k,sum(map(@rs,r => @r:z))/count(@rs)]))
```

结果为 `[["A-B","C",2.0],["A","B-C",8.0]]`。反转输入后，两项只交换次序。
`group_by` 按键第一次出现的次序输出。要固定面板内的绘制次序，再按样式表调用 `@plot:data:split`。

### 连续段与变宽折线

数据整理、几何对象和位置调整分别处理连续的有效行、线条的宽度和文字的位置。
下例中每行给一个点或 `null`。第一段由 (0,0) 走到 (30,40)，第二段只在 (60,20) 画一个直径为 4 的圆。

```hxs
import("plot.hxs") as @plot;
@plot:data:runs([[0,0],[30,40],null,[60,20]],p => not is_null(@p)) as @parts;
@parts as [@a,@b];
draw @plot:geom:trail(@a,[2,6],"accent");
draw @plot:geom:trail(@b,[4],"warm");
@plot:position:spread([40,20,20],12,0,48)
```

- `@plot:data:runs(rows,valid)` 对每一行按顺序调用一次一元函数 `valid`，按[表达式的真假规则](spec/programs.md)判断是否保留。
  相邻的有效行组成一个非空数组，结果按原序排列。没有有效行时返回 `[]`，输入数组为 `null` 时返回 `null`。
  要保留零读数，明确检查 `not is_null(@v)`，直接用 `@v` 判断会丢掉零。是否[补连缺口](charts/line.md#每年第一季度留空)由图稿决定。
- `@plot:geom:trail(points,widths,ink)` 返回一个可绘制的匿名组。两个数组须等长。每个点是两个有限数值组成的数组，全宽须为有限的非负数。
  先按绘图坐标的法向放置两边，再用半宽作半径在接缝和两端补圆。相邻点重合时省去四边形，宽度为零时省去圆，两端都为零时整段不画。
  点和宽度都以组内坐标计，随组缩放。用不透明色时接缝和线身同色，半透明色在重叠处会加深。见[变宽折线](charts/line.md#两端的宽度)。
- `@plot:position:spread(ys,gap,lo,hi)` 返回与输入顺序相同的文字中心纵坐标。先按高度稳定排序，从下向上保证中心间距，再从上向下推回上界以内。
  各项须为有限数值，间距须为正，闭区间须能容纳相应数量的中心。空数组返回 `[]`，`ys` 为 `null` 时返回 `null`。
  相邻位置因舍入而重合时也报错。[显著性标注](#显著性与位点)中的 `@plot:position:labels(ys,lo,hi,gap)` 复用这个排列方法，间距参数在末尾。
  上例返回 `[44,20,32]`。只有[文字和引线](charts/line.md#两个年份分别排字)使用这些位置，折线仍使用原值。

### 面积堆叠

`@plot:position:stack_area` 将各组的读数逐列相加，返回与输入同序的选项数组。每项都含 `x`、`low` 和 `high`，可以直接交给 [`area`](spec/chart.md#面积与区间带)。

```hxs
import("plot.hxs") as @plot;
[0,1,2] as @x;
[options(x=@x,y=[2,3,1]),options(x=@x,y=[1,1,3])] as @layers;
@plot:position:stack_area(@layers) as [@a,@b];
draw chart([0,0],[180,80])
    | area(@a | with(fill="accent"))
    | area(@b | with(fill="warm"));
```

第一层的上界和第二层的下界同为 `[2,3,1]`，第二层的上界是 `[3,4,4]`。把 `@plot:position:stack_area` 换成 `@plot:position:normalize_area`，各列的累计值再除以该列的总数，分界变成 `[2/3,3/4,1/4]`，最上沿等于 1。要标成百分数，在图稿里把[两列端点都乘以 100](charts/area.md#从总数换算百分比)。

- 至少给一组，每组用 `options(x=…,y=…)` 提供等长的数值数组。`x` 至少有两项，严格递增，所有组的横坐标逐项相同。观测时刻不同时，先[对齐月份](charts/area.md#先对齐月份再相加)。
- 每项读数非负，横坐标、读数和各层累计值都须有限。`@plot:position:stack_area` 保留合计为零的列，`@plot:position:normalize_area` 要求每列合计大于零。将第二组改成 `[1,-1,3]`，诊断指向 `std:position/areas.hxs`，并列出出错的组和组内位置。
- 组的次序由传入的数组确定。选择颜色、[平移各组的端点](charts/area.md#让总量的中点等高)或[让每月的组序不同](charts/area.md#每个月重新排次序)都在图稿中完成。多个面板使用相同边界时，在绘图前调用一次库函数。

### 散点的位置与尺度

`@plot:position:jitter(i,half)` 按非负整数序号给出不超过半宽绝对值的偏移。半宽非负，序号相同的结果可重复。用原始序号可让子表保留原图的位置。`@plot:position:stack_points(keys,sign)` 按键的文字表示分组，在各组内依次编号，再还原输入顺序。`sign` 取 1 或 −1，第一项就从这个数开始。例子见[按同龄人数累计](charts/scatter.md#同龄人数向两侧累计)。

`@plot:scale:radius(v,limit,r)` 按面积换算单个数，零读数返回零半径。`@plot:scale:size_legend(values,limit,r,ink)` 横排样本和原数。量程须与[圆点系列](spec/chart.md#面积与连续颜色)一致。

`@plot:scale:color(v,domain,colors)` 按相邻颜色的位置插值，返回十六进制颜色。`@plot:scale:color_bar(domain,colors,width)` 在局部原点画水平色条。`domain` 只给两端时各色等距分布。逐色指定位置时，每段宽度与原值跨度成正比，两端读数写在色条下方，内部读数写在上方。相邻位置转成绘图坐标后重合时，色条报错，逐值取色仍可使用。见[不对称色标](charts/heatmap.md#零值在色条的十分之一处)。两个图例函数都返回组，用外层 `group` 放置，宽度要能放下相邻的文字。

### 数值轴与取点

`@plot:scale:axis(xs,log)` 从一列非空、有限的原始读数生成 `options(min=…,max=…,logarithmic=…)`，可直接传给 `x_axis` 或 `y_axis`。
`log=false` 取线性范围，`true` 要求全部为正并向外取十的整数次幂。单值按[数值轴](spec/chart.md#范围与刻度)扩展。对数上下限还要能写回原始单位，再取对数时仍在支持的指数范围内。
误差、置信带、柱的零线或堆叠后的端点要由调用者一并放入 `xs`。图表会检查系列是否都在给定范围内。

`@plot:scale:frame(a,b,x_axis,y_axis)` 接收绘图区两个对角点和两份数值轴选项。两轴都须有严格递增的 `min`、`max`。返回记录里的 `chart` 可继续加系列，也可[只画坐标轴](spec/chart.md#单独画轴与取点)。
`x(v)`、`y(v)` 和 `at(u,v)` 分别给出横坐标、纵坐标和点。输入为原始读数，超出 `min` 到 `max` 的闭区间时失败。横纵坐标都从较小的一端量起，交换两角不倒转轴向。
若指定 `window`，取点用同一[显示范围](spec/chart.md#只裁切数据的视窗)。原范围内的点可能落在绘图区外，另画的标注不会随数据系列裁切。
把图表和标注一起放入外层组时，两者都用组内位置。范围改变时重新调用 `@plot:scale:frame`，只改 `@f:chart` 的上下限不会改变已经绑定的取点函数。

```hxs
import("plot.hxs") as @plot;
[1,10,100] as @values;
@plot:scale:axis(@values,true) | with(ticks=@values,title="Dose") as @x;
@plot:scale:frame([10,20],[210,120],@x,options(min=-1,max=1)) as @f;
draw @f:chart | line(x=@values,y=[-1,0,1]);
draw circle(@f:at(10,0),4,fill="warm");
```

圆心在 (110, 70)，正对第二个顶点。两端的原值相差 99，十进制对数相差 2。[回归诊断图](charts/diagnostics.md)用同一方法定位残差短线，[生存曲线](charts/survival.md)把月份刻度、删失位置和人数表对齐。

### 分面与共用图例

只分配矩形时用 `@plot:facet:grid`，还需拆行时用 `@plot:facet:wrap`。
两角 `a`、`b` 限定所有绘图区的总范围。列数 `columns` 和面板数 `n` 是正整数。`gap` 是非负的横向、纵向间距 `[gx,gy]`。给刻度文字、题名、说明和图例留出的距离由图稿确定。

| 调用 | 返回值和次序 |
| --- | --- |
| `@plot:facet:grid(a,b,n,columns,gap)` | 从左上角开始，先向右再向下，给出 n 份记录。实际列数取 n 和 columns 中的较小者。末行不足时不拉宽余下的图 |
| `@plot:facet:wrap(rows,field,a,b,columns,gap)` | 用 `collect_by` 按字段取组，按键首次出现的次序各分一格，增加 `key` 和 `rows` 两项。组内保持行序，重复行保留 |
| `@plot:facet:shared(cell,x_axis,y_axis)` | 返回没有系列的图表。两轴都要给完整数值范围或固定类别数组，按格子位置设置 `inner`。要更改画笔时接 `with(style=…)` |
| `@plot:scale:legend(keys,styles,labels)` | 返回一个图元组。按样式表次序，为实际出现的每个文本键画一行。第一个样本的中心在局部原点，用 `with(at=[…])` 放置 |

面板的 `a`、`b` 分别为左下角和右上角。`row`、`col` 从零起算，`left` 表示第一列，`bottom` 表示本列最后一个实际面板。
例如五幅图排三列，序号从 1 起算时，第 3、4、5 幅显示横轴文字，第 1、4 幅显示纵轴文字。空表、缺少分面字段、间距用尽绘图区或坐标舍入后两角重合都会报错。
分面键须为非空白文本或有限数，数值 2 与文本 `"2"` 分开取组。

[四组散点](charts/panels.md#四条接近的回归线)给所有面板相同的范围。`@plot:facet:shared` 不读取别的面板的系列。
只共享一个方向时，直接给 `chart` 传该轴的选项，在另一轴上保留自动定轴。比较线性和对数变换时可用 [`@plot:facet:grid` 并排绘制同一批行](charts/panels.md#一千颗钻石的两种尺度)，两幅图分别给轴选项。

跨图的 `keys` 由实际绘制的系列汇集。样式记录沿用[`@plot:data:split`](#按样式分组)的唯一文本键 `key`，另给非空白的图例文字 `legend` 和绕原点绘制的图形 `sample`。
重复的观测键只列一行，两个不同的键允许使用相同文字。未知的键、重复的样式键和空图例报错。
`labels` 为带正字号 `size` 的文字样式。样本和文字[按两列排版](spec/groups.md#按行列排版)，相邻画框至少相隔 6 个逻辑像素。
文字原点距样本原点至少 16 个逻辑像素，相邻行原点至少相隔两倍字号。样本增大时，列间距和行距分别按画框扩展。
同一图表内多个系列合用一行时用 [legend_key](spec/chart.md#复合图例)。不同面板缺组时见[类别与图例](spec/chart.md#分面中的类别与图例)。

### 画幅和主题

`@plot:theme:paper(width,height,size)` 和 `@plot:theme:screen(width,height,size)` 接收画幅宽、高和正文字号，三者均为有限正数，单位为逻辑像素。两者返回相同字段。

| 字段 | 写法和作用 |
| --- | --- |
| `width`、`height`、`page`、`background` | `page @t:page;` 把画框定为从 (0,0) 到给出的宽高。`draw @t:background;` 画底色。若需按内容定画框，可以只用样式字段 |
| `bg`、`ink`、`accent`、`warm` | 底色、文字与轴颜色、第一和第二种系列颜色。纸张用白底，屏幕用调色板的 `bg` |
| `label`、`heading` | 正文和标题样式。纸张用 `serif`，屏幕用 `sans`，标题字号为正文的 1.25 倍 |
| `chart` | 包含正文字体、字号和颜色。轴宽为字号的 1/13，网格线宽为字号的 1/18。要显示网格，在相应轴上写 `grid=true` |
| `line`、`point` | 折线用 `accent`，宽为字号的 1/7。实心圆点用 `warm`，半径为字号的 1/4 |

每幅图显式取需要的字段。[两套主题](spec/chart.md#图表的字体和线宽)只改一行就能切换。同一图中可用 `line(style=@t:line,stroke=@t:warm,…)` 单独更换某条折线的颜色。
页面和绘图区分别指定。固定画框后，题名和右侧图例要留在画框内，否则导出时会被裁掉。

例如[钻石价格图](charts/panels.md#一千颗钻石的两种尺度)的画幅为 900 × 420，按[印刷尺寸](#局部栅格化与印刷尺寸)导出 PDF 为 150 × 70 毫米。字号 16 对应约 7.56 PDF 点。按 2 倍输出 PNG 得 1,800 × 840 像素，刻度和数据位置一起按比例放大。

### 分箱与分布

`@plot:stat:bin(xs,edges)` 和 `@plot:stat:bin_density(xs,edges)` 都返回含 `x`、`upper`、`y` 的选项组。前者的高度为[每箱频数](spec/chart.md#分箱与核密度)，后者将频数除以样本数与该箱宽度的乘积，要求样本非空且箱宽有限。画多组时把同一份边界传给各组。
这两个函数接收数组。整数箱界可保留超过双精度有效位的小差值。[数值表](#数值表的分箱)在读入时已转成 `f64`，需要保留大整数间的单位差时先减去共同起点。

把 [`bin_sums`](spec/chart.md#分箱与核密度) 返回的记录传给 `@plot:stat:bin_means(bins)`，得到求和列在各箱的均值。每箱除以行数，空箱返回 `null`，有行但和为零时返回零。结果与 `count` 同形。见[空箱和零权箱](charts/histogram.md#空箱和零权箱)。
若求和列是权重，以上均值就是每条记录的平均权重。要算另一个测量值的加权均值，按相同箱界分别对“测量值乘以权重”和权重求和，再用前者除以后者。权重和为零时没有加权均值。

把求和列当作权重时用 `@plot:stat:bin_weights(bins)`。原始权重须逐项非负，权重总和须为正且有限，箱宽须有限。结果的三个字段都与 `count` 同形。

| 字段 | 一维 | 二维 |
| --- | --- | --- |
| `share` | 各箱总量除以权重总和 | 各格总量除以整张表的权重总和 |
| `density` | 占比除以箱宽 | 占比除以格子的面积 |
| `cumulative` | 从第一箱到当前箱的总量占比 | 从左下角到当前格的矩形内所有格子的总量占比 |

先累计原始权重再归一化，最后一箱或右上角一格为 1。若权重相差悬殊，单格占比可能小到舍入为零，多个格子的累计占比仍可能大于零。计算密度时遇到这样的权重或极小的格子面积，先在对数中合并各项，再还原密度。

`@plot:geom:tiles(matrix,xe,ye)` 将矩阵和两列边界按行展开为 `x`、`upper`、`low`、`high`、`tone`。矩阵的列数比横向边界数少一，行数比纵向边界数少一。先用 `@plot:stat:smooth_grid(matrix)` 可在规则网格上平滑。横纵各一次，每个源格按 1∶2∶1 分给左邻、本格、右邻，边缘只在存在的格子间按比例分摊。单格不变。例子见[克拉数和价格](charts/heatmap.md#钻石价格与克拉数)。

`@plot:stat:kde(xs,grid,h)` 调用 [`gaussian_kde`](spec/chart.md#分箱与核密度)。`@plot:stat:quantile(xs,p)` 在排序后的下标 `(n-1) × p` 处插值，p 从 0 到 1。`@plot:stat:five(xs)` 在一次排序后取最小值、下四分位数、中位数、上四分位数和最大值。样本必须非空且有限。

`@plot:stat:boxplot(xs)` 返回 `five` 和 `outliers`。下围栏比下四分位数低 1.5 倍四分位距，上围栏比上四分位数高同样的距离。恰落在围栏上的值算在内。下须取围栏内最小值和下箱沿中较小的一项，上须取围栏内最大值和上箱沿中较大的一项。这两个须端替换 `five` 的首尾。`outliers` 保留围栏外的全部观测和重复项。

[每组四项](charts/boxes.md#每次实验只取四项)时，插值得到的箱沿可能超出围栏内全部观测。此时该侧的须长为零。大整数紧邻时，输出的分位数可能需要取整，离群判断先在相对位置上完成。要在图上保留分数部分，应在求分位数之前减去共同起点。

`@plot:geom:box(x,width,ys,ink)` 把五个不下降的位置画在横坐标 x 处，使用正的全宽。箱高为零时只画中位线和非退化的须。`@plot:geom:violin(x,ys,half,ink)` 在严格递增的每个纵坐标处向两侧各伸出对应的半宽。至少两个位置，宽度非负且不全为零。两者都用图稿单位。见[共用纵坐标的两层](charts/boxes.md#每条小提琴内叠加一个箱)。

### 扇形与径向坐标

`@plot:coord:slices(weights)` 从 90° 起按非负权重顺时针分一圈，返回每项的起止角。总量须有限且大于零。零权保留一对相同的角。`@plot:geom:pie(weights,colors,[a,b])` 按此顺序填色，半径须满足 0 ≤ a < b。单独画一段可用 `@plot:geom:sectors([start,end],[a,b],ink)`，返回图形数组。整圈或超过 359.5° 的区间拆成两个扇形。小于 0.5° 的非零区间以两端之间的短弦近似圆弧，外端点重合时报错。

`@plot:scale:sector_radius(v,limit,[a,b])` 返回可见环扇面积正比于 v 的外半径。`@plot:geom:rose(layers,colors,[a,b],limit)` 每层给各类别的数值，沿同一角度先累计，再换算内外边沿。首项居正上方，各层必须等长，不能有负值或超过上限。线性半径另用 `wedge` 指定，见[按长度累计](charts/pie.md#三组逐年累计长度)。

`@plot:coord:radar(values,domains,r)` 返回至少三个顶点。每个数对应一对递增的上下限，数值不能超界。正上方为首轴，沿顺时针排列。调用方写 `close=true` 闭合。`@plot:coord:radar_band(low,high)` 在同一组方向上分别连接两列非负半径，每项下界不超过上界。外圈闭合后反向走内圈，填色时保留孔。

`@plot:coord:tracks(values,limit,[a,b],span)` 从内向外等分环带。每项返回内半径、外半径、起角和终角。起角为 90°，顺时针转过 `span × value / limit` 度。上限为正，数值从 0 到上限，角跨度大于 0 且不超过 360°。完整的背景圈可用粗描边圆，部分进度用弧或环扇。见[同一圈上的累计](charts/radar.md#在同一个环带上累计年龄组)。

### 平行坐标与阶段

`@plot:coord:parallel(values,domains,spacing,height)` 从横坐标零起，每隔 spacing 放一根轴。
每轴给出底端和顶端的读数，两端不同，可以降序。轴数至少为二，各列数值必须落在对应量程内。间距和高度为正。
返回每轴一个点，缺测值 `null` 在原位保留。用 [`@plot:data:runs` 分段](charts/parallel.md#缺测留在原轴)后分别画线。

`@plot:layout:stage_bands(values,width,step)` 取至少两次非负计数，以最大值对应正宽度 width。
首条边的中点为原点，向下每隔正距离 step 取一条边。返回每对相邻边的四个顶点，从左上角沿顺时针排列。
全零列不能定宽。`@plot:stat:stage_rates(values)` 逐对用后项除以前项，前项为零返回 `null`。见[阶段转化率](charts/stages.md#从上一级求转化率)。

### 迷你图与交易图

`@plot:geom:bullet(ends,value,target,w,h,ink)` 返回左下角在原点的组。
背景分界从零开始，ends 只列严格递增的正上界。实绩与目标在零和末界之间，含两端。
`@plot:geom:spark(values,[lo,hi],w,h)` 把至少两个范围内的值等间距放在宽 w、高 h 的框中，返回折线顶点。
宽高为正，上限高于下限。见[多行指标](charts/micro.md#把趋势放在表格里)。

`@plot:scale:prices([open,high,low,close],[lo,hi],height)` 在递增的价格范围内把四价依次换到零与正高度 height 之间。
`@plot:geom:candle(ys,width,ink)` 接收换算后的四个位置，在横坐标零处画影线和指定全宽的实体，返回组。
两处都要求开收位于最低与最高之间。平盘保留横线，全日同价省略影线。日期间隔和成交量的数值范围由[图稿](charts/stocks.md)决定。

### 向量与标量场

`@plot:geom:vector_tip([x,y],[u,v],k)` 返回加上 k 倍分量的终点，k 为正。
`@plot:scale:feathers(speed)` 将非负节数就近取整到五节，正中间向上取，返回旗、长羽、短羽的数量。
`@plot:geom:barb(bearing,speed,length,ink)` 以正北为零，按顺时针的来向角画正长度的杆，返回以站点为原点的组。
它调用 `feathers` 分解风速，取整为零时画圈。[风羽图](charts/vectors.md#从来向和节数读风羽)最右侧为 65 节，
`@plot:scale:feathers(65)` 返回 `[1,1,1]`，杆上有一面旗、一根长羽和一根短羽。

`@plot:stat:contour_grid(rows,dx,dy)` 从原点向右、向上按两个正间距放置矩阵样本。至少两行两列，行长相同，读数有限。
横纵跨度都须有限。整数间距对应的末端坐标超出有符号 64 位整数范围时，该轴用浮点数计算坐标。
每格按左下到右上的对角线剖分，返回一组三角形，各顶点保留横坐标、纵坐标和原值。
`@plot:stat:isolines(mesh,h)` 返回低于 h 和其余部分之间的线段，单点接触不画。
`@plot:stat:isoband(mesh,lo,hi)` 返回下闭上开区间内的多边形，要求 lo 小于 hi。相邻多边形共边。上界处的平坦面归入下一档。
两种结果都按三角形给出，未合并为整条路径，适合[小网格](charts/contours.md)。

### 集合与流量

`@plot:stat:regions(sets)` 接收至少两个成员数组。缺测成员应先筛掉，传入 `null` 报错。按首次遇到成员的顺序列出非空区域。
每项为集合编号数组和该区域的成员数，编号从零开始。成员重复出现只算一次。见[交集矩阵](charts/sets.md#用点阵标出每根柱的成员归属)。

桑基图和和弦图用 `[起点,终点,流量]` 表示边，流量为有限正数。编号为零到 n−1 的整数。
至少两个节点，每个节点都要出现在边表中，不接受自环。两种布局都返回一对数组，第一项按节点编号排列，第二项按边表次序排列。见[流量图](charts/flows.md)。

- `@plot:layout:sankey(n,edges,width,height,gap)` 按最长前驱距离从左到右分列。同列从下往上按编号排列，间距 gap 非负。画幅宽高为正，扣除间距后各列都要有空间。拒绝有向环。节点为横坐标、下沿和上沿。边为起点横坐标、起点下沿、终点横坐标、终点下沿和带宽。
- `@plot:geom:ribbon(edge)` 用同一组横坐标分别取上下两条边，返回可闭合的轮廓。沿横向比例 t，纵向变化比例为 `t²(3−2t)`。在两端与水平方向相切。
- `@plot:layout:chord(n,edges,gap)` 从正上方顺时针排节点，gap 是相邻两项之间的非负角度，所有间隔之和小于 360°。每个节点给起止角，每条边依次给起点和终点各自的起止角。可以有往返流量。
- `@plot:geom:bridge(edge,r)` 按正半径 r 取两段圆弧，用以原点为控制点的二次曲线相连。和 `@plot:geom:ribbon` 一样，每段曲线等分为 24 段，交给 `line` 时写 `close=true`。

### 区间与成对标记

[森林图](charts/forest.md)的每行给出区间下界、估计值和上界。所有读数和位置都须有限。
`@plot:scale:interval([lo,mid,hi],[a,b],size,ratio)` 要求 a < b、a ≤ lo ≤ mid ≤ hi ≤ b，轴长 size 为正。
返回三个从 0 到 size 的位置。`ratio=false` 时按原值线性映射，`true` 时 a 必须大于零，先取对数再映射。参考值和刻度也要用同一变换。

下面三个函数返回以纵坐标 0 为基线的图元组。用 `group` 平移到对应行，或将整组旋转 90°。见[两次耗时](charts/paired.md)。

- `@plot:geom:interval([a,x,b],ink)` 按非递减次序接收三个位置，在两端画短竖线，在 x 处画点。三者相等只画点。
- `@plot:geom:pair(a,b,first,second)` 按给出的次序着色。即使 b 小于 a，第一种颜色也留在 a。位置相同时第二个圆较小，露出第一个圆的边缘。
- `@plot:geom:stem(a,b,ink)` 从基准 a 画到读数 b，只在 b 处画点。两者相等省略连接段。

### 离散点与密度层

`@plot:position:swarm(ys,diameter,half)` 与[抖动](#散点的位置与尺度)都返回横向偏移。
`ys` 是已经换算好的纵坐标数组。圆心最小间距 diameter 为正，偏移绝对值不超过非负半宽 half，三者都用逻辑像素。
按纵坐标稳定排序，依次试中线、右一列、左一列、右二列、左二列。相邻列相距一个 diameter。
同列上一个点与当前点的纵向距离至少为 diameter 时才复用该列。返回值按输入次序排列。空数组返回空数组，所有列都放不下时报错。
[蜂群图](charts/swarm.md)的半宽只约束圆心，分组间距还要计入半径和描边。

`@plot:stat:ridge_curve(xs,grid,h,scale)` 用[高斯核密度](spec/chart.md#分箱与核密度)求每个网格位置的密度，返回各对 `[位置,密度乘以 scale]`。
样本非空，网格至少两项且严格递增，带宽 h 和倍数 scale 均为有限正数。
`@plot:geom:ridge(points,ink)` 接收至少两个横坐标严格递增、高度非负的点。填色区两端垂直到基线，描边只沿上沿。
[山脊图](charts/ridges.md)按基线从高到低放置，后画的组可遮住前面的组。

### 显著性与位点

`@plot:data:p_score(p)` 返回 −log₁₀(p)，0 < p ≤ 1。
`@plot:data:effect_class(effect,p,cut,alpha)` 接收有限效应量、正的绝对值阈值和 0 < alpha ≤ 1 的概率阈值。
当 |effect| ≥ cut 且 p ≤ alpha 时返回效应量的符号 −1 或 1，其余返回 0。使用校正概率时先在制表步骤完成校正。

[火山图](charts/volcano.md)对左右两列分别调用 `@plot:position:labels(ys,lo,hi,gap)`。给出待标点的纵坐标、文字中心的下限和上限、正的最小中心间距。
按高度稳定排序后先自下向上推开，再从上限向下调整，返回与输入逐项配对的纵坐标。
同高保留输入次序。空列返回空数组。上下限颠倒、间距放不下或相邻中心因舍入而重合时报错。调用方根据字号选择间距，另给引线、刻度和标签留出横向空间。

[曼哈顿图](charts/manhattan.md)用 `@plot:layout:offsets(lengths,gap)` 求各组起点。至少一组，长度为正，间隔非负。第一组从 0 开始，此后每组从前一组末端加上间隔开始。
`@plot:layout:sites(groups,gap)` 的每组写成 `[长度,[[局部位置,p],…]]`。位置从 0 到组长，包含两端。
结果按组和组内行序展开为 `[累计位置,负常用对数,色号]`，色号从 0 开始交替取 0 和 1。空组仍占宽度和一个色号。超出范围、累计长度溢出或丢失正间隔时报错。
[百万位点](maintenance/large-data-graphics.md#百万位点)直接按这三列制表，交给同一条 `scatter`。

### 分位数与累计比例

`@plot:stat:qq(xs,quantile)` 接收非空有限样本和一个从概率返回有限数值的分位数函数。
按升序为每个样本给出 `[理论分位数,观测值]`。样本数 n 不超过 10 时 a 取 3/8，其余取 1/2。
第 i 项从 1 起算，概率为 (i−a)/(n+1−2a)。标准正态分布可写 `@plot:stat:qq(@xs,dist:normal_quantile)`。
均匀分布可传 `dist:uniform_quantile`，固定自由度的 t 分布可传 `p=>dist:t_quantile(@p,4)`。
指定正态分布的均值和标准差见[共用一份样本](charts/quantiles.md#直方图和-qq-图共用一份样本)。

`@plot:stat:normal_quantile(p)` 要求 0 < p < 1，检查通过后调用 `dist:normal_quantile(p)`。
直接调用公共函数时，0 和 1 分别得到 `-Inf` 和 `Inf`。若回调返回非有限值，`qq` 报告该项在有序样本中的位置。

`@plot:stat:ecdf(xs)` 从同样的输入中取不同观测值，升序返回 `[读数,小于等于该读数的样本比例]`。最小读数左侧为零，最大读数处达到 1。
[经验分布函数](charts/quantiles.md#在并列值处一次跳完)在相邻读数之间保持前值。绘图区两端的水平段由图稿补齐。

### 成对统计与共享尺度

计算相关矩阵和散点矩阵时，输入是按列组成的数组。至少两列，每列至少两个有限数值，列长相同。需要去掉缺失记录时，所有列一起去掉同一行。
`@plot:scale:columns(cols,size)` 将每列的最小值和最大值分别映射到 0 和正边长 size，常量列放在中线。
[散点矩阵](charts/matrix.md#每列共用一种尺度)中第 i 行第 j 列的横坐标来自第 j 列，纵坐标来自第 i 列。交换两列后每一对位置也交换。

`@plot:stat:cor(cols)` 返回按同一次序排列的 Pearson 相关系数方阵。每列先缩到单位区间，再减去均值并除以离差向量的长度。两列向量的内积限制在 −1 到 1。
任一列为常量时该项为 `null`，包括该列自身的对角项。见[零相关和没有定义](charts/matrix.md#区分零相关和没有定义)。

### 线性回归与诊断

`@plot:stat:linear(xs,ys)` 拟合含截距的一元最小二乘直线。两列等长、有限，至少三行，横坐标至少有两个不同值。先以首行作原点，再用相对读数求均值和离差，减少大坐标相减时的精度损失。
结果中的 `n`、`slope`、`intercept`、`sigma` 分别是样本数、斜率、截距和残差标准差。其余字段供预测与诊断使用，调用时传入完整结果。残差标准差 s 的平方等于残差平方和除以 n−2。

样本与预测网格可混用整数和浮点数。相近的大整数先求相对位置，残差在中心化坐标中计算，
求平方和前按最大残差的绝对值缩放。绝对拟合值和截距仍按浮点数返回。
如果原始读数已在读表时舍入成相同的值，需要在制表阶段减去公共原点。
检验方法见[换了单位或原点后读数改变](LESSONS.md#换了单位或原点后读数改变)。

`@plot:stat:linear_bands(model,grid,critical)` 在非空、有限、严格递增的横坐标上返回一行一项的预测。临界值为有限正数，用两侧点态区间时按各组自由度 n−2 取 t 分位数。
例如拟合结果绑定为 `@m` 时，双侧 95% 区间用 `dist:t_quantile(0.975,@m:n-2)`。
记 h 为 1/n 加上预测位置与横坐标均值之差的平方除以横坐标离差平方和。每项的 `x` 和 `fit` 是横坐标和拟合值。

| 端点字段 | 半宽 | 对应的量 |
| --- | --- | --- |
| `low`、`high` | critical × s × √h | 给定横坐标处的响应均值 |
| `lower`、`upper` | critical × s × √(1+h) | 同一横坐标处的一次独立新观测 |

[分组拟合](charts/regression.md#按组拟合)对各组分别调用一次 `@plot:stat:linear`。置信水平和样本量同时决定临界值。网格可以超出观测范围，外推时要另行判断线性关系是否仍适用。

`@plot:stat:diagnostics(model)` 按输入行序返回 `fit`、`residual`、`hat`、`standard` 和 `cook`。
原始残差 e 为观测值减去拟合值。杠杆值 h 在该行横坐标处求得，所有行之和为 2。内部标准化残差 r = e/(s√(1−h))，Cook 距离为 r²h/(2(1−h))。当 s 为零或 h 达到 1 时后两项为 `null`。见[回归诊断](charts/diagnostics.md)。

### 局部线性平滑

`@plot:stat:loess(xs,ys,grid,span)` 返回与网格逐项对应的纵坐标。样本和网格沿用[线性回归](#线性回归与诊断)的要求。
span 大于 0 且不超过 1。把 span 乘以样本数向下取整得到 k，至少为 3。在每个网格位置按横向距离排序，第 k 个距离给出半径。
距离除以半径得到 u。当 u 小于 1 时权重为 (1−u³)³，其余为零。以当前位置为原点、半径为单位拟合加权直线，取局部截距为预测值。
半径为零、正权重只覆盖一种横坐标或加权离差平方和为零时无法确定直线，报告错误。用[同一批点改变窗口](charts/loess.md#改变窗口大小)可以比较局部起伏。

### 二维密度与联合分布

`@plot:stat:kde2d(xs,ys,gx,gy,hx,hy)` 依次接收两列样本、两套网格和两个带宽。它把每个维度的三项排在一起，调用 [`gaussian_kde`](spec/chart.md#分箱与核密度)。矩阵行沿纵向递增，列沿横向递增。
[边缘直方图](charts/joint.md#沿用散点图的两根轴)用同一批观测分别调用 `bin_counts`。截断网格上密度之和受带宽和步长影响，不能作为观测频数。

### 六边形分箱

`@plot:stat:hexbin(points,r)` 接收有限坐标对和有限正外接半径，按首次出现的次序返回非空格的 `[中心横坐标,中心纵坐标,频数]`。空数组返回空数组。
原点在格心。纵向行距 1.5r，横向列距 √3r，相邻行错开半列。用 `@plot:geom:hexagon([x,y],r)` 取六个顶点，交给 `line` 时写 `close=true`。

[分箱](charts/hexbin.md)时令 s = y/(1.5r)，q = x/(√3r)−s/2，t = −q−s。三者分别按 `round` 舍入，再把绝对舍入误差最大的一项改成另两项之和的相反数。并列时依次优先修正 q、s、t。同一个边界点只计入一格。比较不同组时保持原点和半径相同。需要画面上的正六边形时，先把两轴都换算到逻辑像素。

### 雨云布局

`@plot:layout:raincloud(ys,grid,h,scale,diameter,half)` 接收已换算为逻辑像素的观测、网格与带宽。网格至少两项。正数 scale 将密度换算为半侧宽度，最后两项是[蜂群的最小间距和半宽](#离散点与密度层)。
`cloud` 给出纵轴左侧的半侧轮廓，`five` 是按内围栏取须端的五个位置，可直接交给[箱体](#分箱与分布)。`points` 按原序给出横向偏移和纵坐标，包含离群点。
[雨云图](charts/raincloud.md)把箱体和点分别向右移开。多组共用带宽与密度倍率时可直接比较轮廓宽度。

### 配对差与一致性界限

`@plot:stat:agreement(a,b)` 输入两列等长有限测量，至少两对。`points` 按行给出 `[两次测量的均值,A−B]`。`bias` 是差的均值，`low` 和 `high` 分别减去和加上 1.96 倍差值的样本标准差，分母取 n−1。差为常量时三个值重合。
[一致性图](charts/agreement.md)用模拟数据比较均差与随测量值变化的差异。重复测量的相关性或差值的异方差需要另行建模。

### 生存率与风险人数

`@plot:stat:km(data)` 处理从零时刻进入的单组右删失资料，每人一行 `[时间,状态]`。时间有限且非负，1 表示事件，0 表示删失。至少一行。各组分别计算，区间估计假设独立且非信息性删失。
结果按不同的 `time` 升序排列。设当时事件前的 `risk` 为 n，同刻 `events` 为 d，`censored` 为 c。将上一步的 `survival` 乘以 (n−d)/n，再从 n 扣除 d+c。初始生存率为 1。

`low`、`high` 为 95% 点态区间。整组用同一个标准正态临界值 z = `dist:normal_quantile(0.975)`。
生存率 S 在 0 与 1 之间时，用 Greenwood 累计项 G = Σ d/(n(n−d))，令 δ = z × √G/|ln S|。下界为 exp(ln S × exp(δ))，上界为 exp(ln S × exp(−δ))。S 为 1 时上下界均为 1，S 降至零时上下界均为 `null`。这时停止填色，曲线仍画到零。

- `@plot:geom:survival_steps(rows)` 将 `@plot:stat:km` 的结果转成从零时刻到末次随访的阶梯顶点。事件时刻向下跳，删失标记取跳跃后的高度。
- `@plot:stat:risk(rows,ticks)` 接收同一份结果和严格递增的非负有限时刻，返回各时刻刚开始时的人数。查询和随访同刻时先读出该时刻的风险人数，再扣除事件与删失。空查询返回空数组，末次随访后人数为零。随访时间须非负且有限，风险人数为正整数。见[共用查询月份](charts/survival.md#按相同月份列出两组人数)。

### 按样式表组装柱形系列

[两列计数](topics/groups.md#两列计数共用一条分类轴)已在同一行时，分别写两条 `bar` 即可。
下面把五行展开成十行，和宽表逐项对照。输入已经是长表时，直接将长表交给 `@plot:data:split`。
把入口保存为 `main.hxs` 后运行 `hxs main.hxs --data docs/topics/groups/groups.tsv`。

```hxs
import("plot.hxs") as @plot;
[
    [["key","neg"],["ink","accent"],["legend","Signal -1"]],
    [["key","pos"],["ink","warm"],["legend","Signal +1"]]
] as @styles;
flat_map(@groups,r => [
    [["kb",@r:kb],["k","neg"],["n",@r:nneg]],
    [["kb",@r:kb],["k","pos"],["n",@r:npos]]
]) as @rows;
@plot:data:split(@rows,@styles,"k") as @parts;
map(@parts,p => ["bar",options(data=@p:rows,x="kb",y="n",
    fill=@p:style:ink,legend=@p:style:legend)]) as @items;
chart([0,0],[400,160],x_axis=options(categorical=true),
    y_axis=options(min=0,max=1600,ticks=options(step=400))) as @c;
draw rect([-45,-33],[502,177],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

`@plot:data:split` 决定系列的次序，`bar` 依次读取各组第一次出现的类别，`items` 一次接到图表上。
样式键 `k` 控制分组。即使两项 `ink` 相同，组内记录、并排柱位和图例仍各自保留。
某组缺一项时，该类别在这条系列的位置空着。整组缺失时 `@plot:data:split` 跳过它，其余系列重新分配宽度。
[双城降雨](charts/bar.md#只突出一个城市)分别展示了只换填色和删去一组的结果。

两幅图都给 `chart` 加上 `stacked=true`，堆叠结果也相同。
要画[横向条形](spec/chart.md#分类纵轴与条形)，把系列改成 `x="n",y="kb"`，同时交换 `x_axis` 和 `y_axis` 的选项。
分组后取列失败时，错误中的行号从当前系列的第一行开始计。需要回查原表时，在展开和排序前另存源行号。

### 分组绘制数值表

多张[数值表](HELIXLANG.md#294-从-tsv-读表)共用样式时，可以让 `@plot:data:split` 只处理表名和组键。每张表对应一个散点系列。若每组只有一张表且已按绘制次序排列，直接对表名和样式做 `map` 即可。

将下面的入口保存为 `main.hxs`。三张 TSV 都有数值列 `x` 和 `y`。运行 `hxs main.hxs --columns left.tsv --columns middle.tsv --columns right.tsv --profile -o grid.png`。

```hxs
import("plot.hxs") as @plot;
[
    [["k","a"],["table",@left]],
    [["k","b"],["table",@middle]],
    [["k","a"],["table",@right]]
] as @parts;
[[["key","b"],["ink","warm"]],[["key","a"],["ink","accent"]]] as @styles;
@plot:data:split(@parts,@styles,"k") as @shown;
reduce(@shown,[],(items,p) => concat(@items,map(@p:rows,r =>
    ["scatter",options(data=@r:table,x="x",y="y",stroke=@p:style:ink)]
))) as @series;
draw concat(chart([0,0],[1000,1000],x_axis=options(min=0,max=999),
    y_axis=options(min=0,max=999)),[["items",@series]]);
```

样式表先列 b 组，图中先画 middle，再按 a 组内的输入次序画 left 和 right。同组的两张表共用颜色，重叠的点按系列次序覆盖。这里的 `@left` 等值是表名，HXS 不会逐行读取坐标。若原表用文本列区分组，需在制表时拆分，保留各表内的行序。

`--profile` 计入标准库初始化、三项分组和系列组装。读入数值列、绘制散点和编码 PNG 的成本另计。
即使三张表合计百万行，传给 `@plot:data:split` 的仍只有三项。直接给它传百万条记录时，求值工作量会随记录数增加。
两种输入的区别见[记录数组的开销](maintenance/large-data-graphics.md#记录数组的开销)和[百万点分组实测](maintenance/large-data-graphics.md#三张数值表共用两种样式)。

### 从一张混合长表绘制分组散点

[制表示例](../examples/grouped_grid.py)从标准输入逐行读取 UTF-8 TSV，首行可带 BOM。脚本按分表名写入临时目录，再调用上节的图稿。第一行依次为 `part`、`x`、`y`，各字段用制表符分隔。`part` 指定 left、middle 或 right，图稿再把这三张表分到 a、b 两组。每张表内保留输入次序和重复行，跨表覆盖次序由图稿决定。

在仓库根目录准备好上节的 `main.hxs`，确认能从 PATH 调用 `hxs`。已有长表时只需运行第二条命令。

```console
$ awk 'BEGIN {split("left middle right",a); print "part\tx\ty"; for(i=0;i<1000000;i++) print a[i%3+1] "\t" i%1000 "\t" int(i/1000)}' > long.tsv
$ python3 examples/grouped_grid.py main.hxs long.png < long.tsv
```

三种分表名都须出现。脚本要求每行恰有三个非空字段，坐标为有限十进制数，可带指数。未知分表名、非法坐标和非零数下溢为零时报告原表行号。上节图稿每张表只用一次，脚本在三张表合计超过百万行时停止拆表。计入表头，首条超限记录在原表第 1000002 行。若图稿重复引用某张表，编译器仍按引用次数累计行数。脚本退出时清理临时表。

用这张长表可以[对照预先拆表和临时拆表的结果](maintenance/large-data-graphics.md#三张数值表共用两种样式)，两份 PNG 应逐字节相同。

## Rust 调用方直接生成图元

[分组图样例](../examples/grouped.rs)只使用公开接口。它读取[同一张表](topics/groups/groups.tsv)，
在两个绘图区分别绘制平均 GC 含量和窗口数。运行以下命令可以生成 SVG 并与[分组统计图稿](topics/groups.md)比较。

```console
$ cargo run --quiet --no-default-features --example grouped > grouped.svg
$ cargo test --no-default-features --example grouped
```

使用 `compile_with` 时，`chart` 计算数据到坐标的映射，排列刻度和图例。直接生成 `Item` 时，
调用方决定这些位置，并显式指定描边颜色和线宽。`Style::default()` 的描边和填充都为空。
样例把标签中心的纵坐标减去 `字号 × Font::half()` 得到基线。两个面板共用横轴范围，刻度文字与题名只在下方显示。

按绘制顺序将图元传给 `figure_of`，即可沿用编译器的画框计算。使用自定义字体时改用
`figure_of_with`，排版时也要使用同一份字体。样例中的背景矩形将两幅图的总范围定为
542 × 358 个逻辑像素。测试比较两种方式的画框尺寸和完整 SVG 字节，并检查直接生成的图元能否写出 PDF。

### 绘制前测量标签与面板

排版前可用 `Face::width` 测量一段文字。`Face::Ui.width(&font, Cut::Plain, "GC", 12.0)`
用绘图时的字体量出标签 GC 的宽度，单位为逻辑像素。这里用常规体，字号为 12。

`bounds_of(&items, &font)` 接受已排版的图元切片，返回逻辑像素坐标下的轴对齐包围盒。
例如先用 `compile_with_font` 排好一个两行图例，再把 `&legend.items` 和 `&legend.font` 传给
`bounds_of`，即可在组合整张图前确定留白。只量其中一行时，传入该行各段对应的切片。
`Item::Text` 与 `Item::Math` 的 `pos` 保存各段的基线锚点。旋转时还需结合 `rotate` 和字盒中心定位。

手工构造 `Item::Math` 时，`parts` 从 `Vec<MathPart>` 改为 [`ir::MathLayout`](spec/ir.md#文字和公式)。
输入为 TeX 时，用 `let parts = math::prepare(latex, color, style)?.layout;` 取得列表，再用 `parts.metrics(size)` 计算字盒。
改字号时一同更新字盒和图稿边界。写出端可遍历 [`parts.projected(size)`](spec/ir.md#文字和公式)，
用 `ProjectedMathPart::Glyph` 的 `font` 和 `slot` 查轮廓，用 `ch` 取字符。
要保留独立的部件，用 `parts.pixels(size)`，匹配 `MathPart::Rule` 时处理 `dashed` 字段。
只取像素部件仍可调用 `math::typeset`。
单独写 SVG 片段用 `math::prepare` 返回值的 `fragment(size)`，已有列表可直接交给 `svg::formula_fragment`。
片段的 `view_box[0]` 可以是负值。嵌入时保留这个横坐标，排下一段时使用 `metrics.width`。

没有图元贡献范围时返回 `None`。行间的空行影响后续基线位置。缺字时预量沿用字体的估宽规则，
需要嵌入字体的写出端仍会检查字符覆盖。包围盒计入描边和箭头，忽略整幅图的 `bbox` 与 `trim`。

并排绘制两个面板时，每个 `Item::Clip` 只放本面板的数据图元，轴标题和共用图例放在两个容器之外。
裁切容器按裁切区域的几何范围计算，即使数据只覆盖其中一部分也保留整个面板。

### 读取 LaTeX 片段

`helixlang_syntax::tex::fragment::parse(input, mode)` 接收求值后的字符串。
`tex::Mode::Math` 从公式正文开始，`tex::Mode::Text` 从正文开始。返回的 `Fragment` 用 `source()` 保留原文，
用 `mode()` 记录初始模式，`parts()` 给出有序的正文、公式、字面分组、盒子、表格与列表。
`Part::Math { range, style, body }` 中的 `body` 已经是公式节点。用 `&fragment.source()[range.clone()]` 取回公式原文。
节点位置相对该公式计数，解析错误的位置相对整段输入计数，单位都是 UTF-8 字节。

读取 HXS 时，`math`、`latex` 和 `chem` 都产生 `ast::Formula`，其中的 `Arc` 持有整棵片段树。
见[语法测试](../crates/helixlang-syntax/tests/latex.rs)。根包的 `math::prepare` 和 `math::typeset` 仍接收公式字符串。
直接使用子包时，`helixlang_engine::math::prepare` 接收已解析的 `&[ParseNode]`。
已有排版节点的调用方可直接依赖 [`helixdraw-typeset` 0.1.0](maintenance/README.md#更新-helixdraw)。
向 `helixdraw_typeset::fragment::typeset` 传入内容和字体选项，
用 `Block::measure()` 读取字盒，`Block::into_row()` 取出相对首行基线的图元。见[排版测试](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-typeset/tests/fragment.rs)。

### 读取化学式与构造排版节点

`Stmt::Math` 的 `formula` 字段、`RowPiece::Math` 的第一项和 `ast::Value::Formula` 都使用
[`ast::Formula`](ARCHITECTURE.md#公式与化学式)。用 `formula.source()` 取回求值后的原文，
用 `formula.0.parts()` 遍历片段。旧的 `chem::parse` 和 `chem::equation` 接口已移除。

直接读取 `\ce` 的参数时，调用 `helixlang_syntax::tex::fragment::parse_argument("ce", "H2O")`，
或用 `ast::Formula::command("ce", "H2O")` 取得 HXS 使用的类型。输入也可以是一整条反应式。
`chem("H2O")` 和 `latex(q(\ce{H2O}))` 的 `source()` 分别是 `"H2O"` 和 `r"\ce{H2O}"`。
公式范围分别是 `0..3` 和 `4..7`，因此两者产生的 `Item::Math` 都在 `latex` 字段中保存 `"H2O"`。
需要保留调用方的写法时，从 HXS 绑定中取原字符串。宏展开后得到的是公式节点，没有单独的元素列表。

直接使用 `helixdraw_typeset::node` 的程序在构造节点时选定字面和形状。
`Node::Font` 接受 `Option<FontId>`，`None` 恢复默认数学字面。
`Node::XArrow` 的 `kind` 使用 `Arrow`，`Node::Lap` 的 `alignment` 使用 `Overlap`。
普通空格用 `Node::Space`，指定间距用 `Node::Kern`。`Measurement` 有 `Em`、`Ex`、`Mu` 和 `Pt` 四种取值，
例如 `Measurement::Mu(3.)` 表示 3 mu。将节点切片交给 `helixdraw_typeset::prepare` 可直接得到 `MathLayout`。

### 构造路径和安排图层

[几何接口](../tests/path_marks/construction.rs)使用逻辑像素。构造出的 `Subpath` 可以直接放入 `Item::Path`。

- `geom::circle_through` 从三点求圆心与半径，共线时报错。`geom::arc_through` 在第二点分段。
  `geom::bezier_through` 用两段弦长之比确定中间点的参数。
- `geom::hobby` 用单位张力和单位端点卷曲度插值，闭合时不重复首点。
  `geom::polygon` 和 `geom::star` 从给定角度逆时针排点，角度用度，星形另给内半径。
  `geom::merge_path` 用直线接起开放子路径，最后可选择闭合。
- `geom::viewport` 从数据范围和画框求出六个仿射系数，`geom::transform_path` 同时变换端点与控制点，
  描边宽度不变。`geom::project_plane` 用投影后的原点和两个基向量作正交投影。
  透视与遮挡由图稿的 [`project`](spec/projection.md) 处理。
- `geom::layered_figure` 以有符号整数为深度，按从小到大的顺序排图元。
  相同深度按原顺序合并为一层，使用内置字体。图稿内的排序见[图层内的次序](spec/painting.md#图层内的次序)。
  要合成一组矢量图元再调整不透明度，用 `Item::Opacity`。

## 直接绘制外部树

[图稿中的树](spec/tree.md)从 Newick 文本读入。已有树的调用方可以使用 `tree::draw_indexed`，
从根 ID 开始，按给定的子节点顺序遍历。回调借出标签和子节点切片，入枝长度用 `f64`。
下例中 `tree` 是 necom 的 `Tree`，`root` 是根 ID，`options` 是 `helixlang::tree::Options`。

```rust
let items = helixlang::tree::draw_indexed(root, |id| {
    let n = tree.node(id)?;
    Some((n.name().unwrap_or(""), n.length().unwrap_or(1.0), n.children()))
}, &options)?;
```

示例将缺失枝长按 1 处理，根枝长不参与计算。找不到节点、重复访问同一 ID、非根枝长为负或非有限、
累计距离溢出时返回错误。标签允许重复。布局复制标签、记录子节点下标并用集合检查 ID，无需重新构造 Newick。
常数时间查询时，遍历的预期时间和额外空间随节点数和标签总长度线性增长。
[外部树核对](maintenance/hosts.md#外部树与-newick)比较两种输入生成的图元。

## 多系列点线图

`chart::Chart` 借用点列和标签。横纵坐标范围须有限且递增，点须在范围内。
连线依次经过输入点，图例按系列输入顺序排列，各系列循环使用六种颜色。

```rust
use helixlang::chart::{Chart, Series};

let data = [(0., 1.), (1., 3.), (2., 2.)];
let chart = Chart {
    series: &[Series { label: "samples", points: &data, marker: 'o', connect: true }],
    x: [0., 2.],
    y: [0., 4.],
    titles: ["time", "value"],
};
let figure = chart.figure(320., 180.).unwrap();
let svg = helixlang::svg::to_svg(&figure);
let preview = chart.terminal(&Default::default()).unwrap();
```

320 和 180 是绘图区的宽高，单位为逻辑像素。刻度标签、标题和图例会扩大画框。
`terminal` 直接读取点列，标记须占一列。两种布局都保留范围端点，
内部刻度沿用[图表的步长选择规则](spec/chart.md#范围与刻度)，分别按字体宽度和终端列宽避让。
[点线图测试](../tests/chart_data/chart_api.rs)核对两种布局。
`figure` 为每个标记建立文字图元，内存用量见[百万点实测](maintenance/hosts.md#百万点的图元构造)。

## 按行列排布统计图

`terminal::render` 把已有的 `Figure` 放入字符网格，保留图中各元素的位置，见[终端预览](spec/output.md#终端预览)。
下面的 `helixlang::terminal` 接口直接从数据生成字符串。调用方给出统计结果、系列次序和显示范围。
数值轴按范围定位，内部刻度取 1、2、5 的十进制倍数，优先保留两端标签。字符格只在绘制时取整。

### 散点和折线

`scatter_chart` 和 `line_chart` 接收点迭代器、横纵坐标范围和 `Options`。
同一格中的不同点位可以叠加，ASCII 模式每格至多一个 `*`。
折线按输入顺序连接，非有限或越界的点报错。

[多系列图](#多系列点线图)用 `series_chart` 依次叠加各系列。
每组分别指定单列宽的标记、图例和是否连线。采样点所在格优先显示标记。
回归线由调用方提供采样点，方程可写入图例。标题和图例各占独立行。

### 箱线图和柱状图

`box_chart` 接收横坐标和五数摘要，依次为下须、下四分位数、中位数、上四分位数、上须。
箱体宽三列。多个分位数落在同一行时优先显示中位数。`category_boxes` 按输入顺序
为类别等分横轴，`grouped_boxes` 另接收离群点。离群点与箱体同格时保留箱体。

`category_bars` 从零线分别向上、向下画正负柱，纵轴范围须包含零。
`grouped_bars` 每类接收一至四个数，可以并排，也可以按正负分别堆叠。
高度不足一格的分段可能不可见。分类标签与柱子、箱体共用类别中心。

### 密度和分箱

`density(points, x, y, &options)` 逐个读取 `(f64, f64)`，每格一个分箱。
区间左闭右开，最后一格含上限。跳过范围外的点，非有限输入和无效范围报错。
80 列、24 行的 `u64` 计数数组占 15,360 字节，另需字符串和调用方输入的空间。

计数达到最密格的 5%、20%、40%、60%、80% 时，分别显示 `·░▒▓█` 或 ASCII 的 `.:+*#`。
低于 5% 的格显示为空白。要看稀少的点，可改用散点图。

`density_chart` 先给轴、刻度、密度图例和最高计数留位，再用剩余的格分箱。
改变行列数会改变分箱边界。已有固定计数时，[`binned_chart`](../src/render/terminal/charts.rs)
接收从左下角起逐行排列的计数和横向箱数。每个箱占一格或多格，格数不足时报错。

同一组点在两种终端尺寸中的布局见[六点对照](maintenance/hosts.md#与-tva-核对六个点)，
大批量输入的时间与内存见[十万与百万个点](maintenance/hosts.md#十万与百万个点)。

## 组合数据图层

Rust 调用方可以用 `table::read_points(text, "x", "y")` 按表头选择两列，得到按原行序排列的 `Vec<(f64, f64)>`。
选中的两列必须是数值列。其余列也按[TSV 规则](HELIXLANG.md#294-从-tsv-读表)校验。重复点按原次数保留。
[批量散点示例](../examples/scatter_tsv.rs)在双精度下将坐标映射到绘图区，再转成 `P` 交给 `Layer::Points`。

若图稿还要用表达式访问整张表，`table::read_value(text)` 直接返回表达式记录数组，可用 `Var::Value` 传入。
字段按键排序，与 `table::read(text)` 返回的记录转成表达式值时一致。需要原始表头次序时用后者的 `columns`。

用 `png::to_png(&fig, 2)?` 按两倍大小绘制全部图元，取得 PNG 字节。
倍率、像素上限和缺字时的处理见[输出规范](spec/output.md#画框与单位)。

`png::render` 从图稿读取画框和字体，只绘制给出的图层。下面先铺一幅两行两列的热图，
再画两个半透明散点，最后叠加原图的标签和坐标轴。

```rust
use helixlang::{Figure, P, Rgba, png::{Layer, render}};

fn plot(fig: &Figure) -> Result<Vec<u8>, String> {
    let cells = [20, 40, 90, 255, 40, 60, 120, 255,
                 80, 90, 150, 255, 120, 140, 180, 255];
    let points = [P::new(10.5, 15.), P::new(20., 25.)];
    render(fig, 2, &[
        Layer::Raster { bounds: fig.bounds, width: 2, height: 2, rgba: &cells },
        Layer::Points { centers: &points, radius: 2.,
            color: Rgba::with_alpha(1., 1., 1., 0.6), clip: Some(fig.bounds) },
        Layer::Items(&fig.items),
    ])
}
```

像素按从上到下、从左到右的顺序排列，每个像素占四字节，颜色通道未预乘透明度。
输入像素总数上限与输出相同。缩放使用最近邻采样。点坐标沿用纵坐标向上的逻辑像素，
每批共享半径和颜色，按输入顺序叠加。`clip` 只裁切这一批点。

[图层接口](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-render/src/raster/layers.rs)还可用 `png::Layer::Image` 放置已有位图，
用 `png::Layer::Group` 先合成一组图层再统一设置不透明度。
每嵌套一层透明组，多分配一幅同尺寸画布。图像的插值、翻转和裁切见[位图与分页](#位图与分页)。

### 散点图的混合导出

同一张图里的密集散点可以画成位图，参考线、单独标出的点和轴上的文字仍可放大。
把这段保存为 `cloud.hxs`。第一组有 4096 个点，第二组只有一个点。

```hxs
range(0,4096) as @rows;
map(@rows,i=>(@i*73%1001)/10) as @x;
map(@rows,i=>10+0.6*item(@x,@i)+((@i*@i+17*@i)%997)/50) as @y;
draw rect([-42,-30],[496,272],fill="bg",stroke="none");
draw chart([0,0],[480,260],x_axis=options(min=0,max=100),y_axis=options(min=0,max=100))
    | scatter(x=@x,y=@y,r=1.5,fill=alpha("#6abaff",0.35),stroke="none",raster=2)
    | line(x=[0,100],y=[20,80],stroke="text")
    | scatter(x=[60],y=[88],r=4,fill="warm",stroke="none");
```

```console
$ hxs cloud.hxs -o cloud.pdf
$ hxs cloud.hxs -o cloud.svg
$ hxs cloud.hxs --raster-scatter 3 -o both.pdf
```

前两条命令只把蓝色散点按两倍采样。白色直线在点的上方，右上方的橙色点保留圆形轮廓。
第三条命令把橙色点按三倍采样，蓝色散点已有 `raster=2`，仍用两倍。
需要逐点编辑时，去掉 `raster=2` 和命令行倍率。

已有数值表时，把第一组的 `x=@x,y=@y` 改为 `data=@samples,x="x",y="y"`，删去前三行，
运行 `hxs cloud.hxs --columns samples.tsv -o cloud.pdf`。两列读数须在图示的 0 至 100 之间。
实际文件尺寸随点的分布和透明度而变，见[百万点对照](maintenance/large-data-graphics.md#散点层的混合导出)。

Rust 调用方可以把同一个[默认倍率](spec/output.md#散点层的导出倍率)传给编译器。
`src` 是上面的图稿。使用本地库时改用 `CompileOptions::compile_with_loader`，
它和 `execute` 都通过 `work` 字段接受 [`WorkOptions`](#读取求值工作量)。

```rust
use helixlang::{CompileOptions, Font, Vars, pdf};
use std::num::NonZeroU32;

let options = CompileOptions {
    raster_scatter: NonZeroU32::new(3),
    ..Default::default()
};
let result = options.execute(src, &Vars::new(), Font::builtin()).unwrap();
let bytes = pdf::to_pdf(&result.figure).unwrap();
```

按绘制次序读取 `result.figure.items` 中两批[散点标记](#数值散点的图元)的 `raster_scale()`，
蓝色点返回 `Some(2)`，橙色点返回 `Some(3)`。写出 PDF 后仍能用 `centers()` 读取两批点在图上的位置。

### 局部栅格化与印刷尺寸

用 `png::rasterize` 把一组图层按指定区域和正整数倍率转成位图。
区域宽高乘以倍率后向上取整，位图按原区域放回。附加图层不参与自动画框，调用方须先确定画框。
例如把色块、像素矩阵或点集转成位图，保留背景、标签和坐标轴的矢量图元。
背景是第一个图元时，在位置 1 插入位图，标签和坐标轴会画在它上面。

运行 `cargo run --example hybrid`，在 `out/hybrid` 下比较碱基组成表的矢量版和混合版。
画框为 360 × 240 个逻辑像素，印刷 SVG 宽 60 毫米、高 40 毫米，PDF 页面为 170.079 × 113.386 点。
改变倍率只改变局部采样密度，见[尺寸与文件核对](maintenance/rendering.md#矢量图与局部位图)。

## 位图与分页

`png::Raster::from_rgba(bounds, width, height, rgba)` 接收从上到下排列的 RGBA8 行，保留原始行列数。
分类热图默认用最近邻采样。连续色带可调用 `.interpolate(true)`，PNG 使用双线性采样，
SVG 从 `pixelated` 改为 `auto`，PDF 为图像和透明蒙版设置 `Interpolate`。
[插值核对](maintenance/rendering.md#与-tikzdevice-核对位图)分别检查导出文件和查看器的显示结果。

`.place(degrees, flip_x, flip_y, clip)` 替换上一次放置参数。先沿指定方向翻转，
再绕图像中心逆时针旋转，最后按页面坐标的矩形裁切。PNG 用 `png::Layer::Image(&image)` 放置位图。
`svg::to_print_svg` 和 `pdf::to_pdf_with_rasters` 按[顶层图元下标](spec/output.md#页面与局部位图)插入位图。
把轴和标签放在图像之后，裁切不影响它们。`svg::to_print_svg_with_subsets` 可同时嵌入 PNG 和文字所需字形。

`svg::with_alt(svg::to_svg(&figure), "第三组有一个低于下围栏的观测")` 返回 `Result<String, String>`。第一项也可以是本库写出的 HTML、带字体的 SVG 或带源码位置的 SVG。说明写到[根元素](spec/output.md#整图替代文字)，同一份输出重复添加时会报错。

单页 PDF 用 `pdf::to_pdf`，返回 `Result<Vec<u8>, String>`。图稿编译失败时见[错误与诊断](HELIXLANG.md#6-错误与诊断)。
`pdf::to_pdf_with_metadata` 指定标题、作者和主题，`pdf::to_pdf_with_alt` 指定整图的替代文字。

用 `pdf::to_pdf_pages(&[&first, &second])` 按输入顺序合并两份 `Figure`。逐页插入位图或指定替代文字时，
用 `pdf::to_pdf_document`。下例把 `png::Raster` 类型的 `heatmap` 放在第二页的第一个图元之前，
标题用于整份文档。

```rust
use helixlang::pdf::{PdfMetadata, PdfPage, to_pdf_document};

let images = [(0, &heatmap)];
let mut pages = [PdfPage::new(&first), PdfPage::new(&second)];
pages[0].alt = Some("Cover");
pages[1].alt = Some("Heatmap");
pages[1].images = &images;
let metadata = PdfMetadata { title: Some("Data"), ..Default::default() };
let bytes = to_pdf_document(&pages, metadata)?;
```

`images` 字段需要 `png` 特性。两页的替代文字分别为 Cover 和 Heatmap。
单页带位图的文档也可用 `pdf::to_pdf_with_rasters_and_metadata`。
[分页测试](../tests/pdf_pages.rs)核对跨页字体、位图和替代文字。

## 命令行导出

下面的命令在仓库根目录使用[开发版 `hxs`](../README.zh-CN.md#从源码运行)。
多个输入共用一个输出目录。单个输入也可直接给出文件名，由扩展名决定格式。

```console
$ hxs figures/tree.hxs figures/cube.hxs -o out/svg/
$ hxs figures/splicing.hxs -o out/splicing.png --scale 2
$ hxs figures/splicing.hxs -o out/splicing.pdf --pdf-title "Splicing" --pdf-author "Ada" --pdf-subject "RNA" --pdf-alt "Exon skipping"
```

[剪接图](../figures/splicing.hxs)有深色背景，画框为 520 × 250。两倍 PNG 为 1040 × 500 像素。
直接写 PDF 时，60 个逻辑像素为一厘米，页面约为 245.67 × 118.11 点。
`--pdf-alt` 给整幅图加替代文字。若图稿只画了透明背景上的浅色文字，预览可用深色的 HTML 页面，
例如 `hxs figures/tree.hxs -o out/tree.html`。画框和物理单位见[输出规范](spec/output.md#画框与单位)。

### 选择和嵌入字体

内置正文字体覆盖可打印的 ASCII。导出含中文的图稿时，按所用的字形和字重提供字体文件。
例如将下面的路径换成本机字体，正体与粗体分别用于对应的文字段。

```console
$ hxs figures/bars.hxs -o out/bars.pdf --font SourceHanSansSC-Normal.otf --bold-font SourceHanSansSC-Medium.otf
```

在浏览器中保留可选择的文字时，用 `--svg-embed` 嵌入整份字体或 `--svg-subset` 只嵌入用到的字形。
分发前核对字体授权和体积。已有嵌入版 SVG 或 HTML 时，
[裁剪脚本](../tools/subset_svg.py)用 fontTools 按字面取子集。修改正文后要从图稿重新导出。

需要 WOFF2 时给脚本加 `--woff2`，需安装支持 Brotli 的 fontTools。
默认保留 TTF 或 OTF，改用 WOFF2 时按字面生成 `data:font/woff2;base64,` 资源。
遇到缺字、字体禁止裁剪或文字与字体声明不匹配，工具停止并报错。

```console
$ hxs figures/tree.hxs --svg-embed -o out/embedded.svg
$ python3 tools/subset_svg.py out/embedded.svg -o out/small.svg
$ hxs figures/tree.hxs --svg-subset -o out/subset.svg
```

目标查看器不读取内嵌字体时，可用 `--svg-outline` 把文字转成路径。此时不能逐字复制或搜索。
各模式的轮廓格式和缺字处理见[字体与缺字](spec/output.md#字体与缺字)。

## 从 SVG 生成预览

已有 SVG 或要从规范、图形指南和数据分析案例中逐张导出插图时，可以用 [PNG 脚本](../tools/svg2png.py)和 [PDF 脚本](../tools/svg2pdf.py)。
输入 Markdown 时先运行 `cargo build --locked --bin hxs`，脚本会用本机编译器按图名读取[图稿和配套表格](maintenance/figures.md#给图稿配表)。
两者也接受 `.hxs`，这时要先 `cargo build --locked`，脚本从 `target/debug` 或 `target/release` 读取本地编译器。

```console
$ hxs figures/splicing.hxs -o out/splicing.svg
$ python3 tools/svg2png.py out/splicing.svg -o out/preview.png --scale 2
$ python3 tools/svg2pdf.py out/splicing.svg -o out/preview.pdf
$ python3 tools/svg2pdf.py docs/spec/coordinates.md -o out/cards/
```

默认使用 Chrome、Edge 或 Chromium。`--browser` 指定的可执行文件优先。Linux 上的 PNG、PDF、整页预览和技能包截图工具先查找原生浏览器，再用 `flatpak info com.microsoft.Edge` 检查 Flatpak 版 Edge。也可以用 `--browser com.microsoft.Edge` 直接选它。

Flatpak 启动时额外获得当前输入文件的只读权限和本次临时目录的读写权限。临时配置随任务清理，无需修改全局权限。引用外部图片或字体的 SVG 仍需确认这些资源在沙箱中可读。

自动检测失败只说明工具没有找到支持的浏览器。Firefox 可以单独用无头模式截图，不能当作 Chrome 传给这些脚本。
两个脚本都会预先拒绝重复的输出路径
和覆盖输入的目标，单个文件渲染成功且非空后才替换旧文件。

- 截图时，`svg2png.py` 截去 SVG 宽高的小数部分，技能包的 `shot.mjs` 向上取整。两者都先确定窗口尺寸，再应用 `--scale`。
  手动截图的窗口大于画框时会留白，小于画框时会裁去一部分图形。
- 打印时，脚本按 CSS 像素设置页面，一个单位为 0.75 点。剪接图的目标页面为 390 × 187.5 点，
  浏览器可能对页面尺寸取整。需要与图稿中的厘米一致时，直接用 `hxs` 写 PDF。

### 不使用浏览器

PNG 可用 `resvg`，PDF 可用仓库中的 `svgpdf`。前者要在可执行文件搜索路径中，
后者先用下列命令构建。示例先将字形转为轮廓，使两种引擎都能在没有相应系统字体的机器上绘制。

```console
$ cargo build --locked --manifest-path tools/svg-pdf/Cargo.toml
$ hxs figures/splicing.hxs --svg-outline -o out/outlined.svg
$ python3 tools/svg2png.py out/outlined.svg --engine resvg -o out/preview-resvg.png
$ python3 tools/svg2pdf.py out/outlined.svg --engine krilla -o out/preview-krilla.pdf
```

`resvg` 的像素尺寸按画框宽高乘倍率后取最近整数，恰好在中间时取偶数，最小为 1。
例如宽 319.6、倍率 2 时取 639。`krilla` 按 SVG 尺寸直接设置页面。
保留文字的 SVG 由各引擎选取字体，字形可能不同。脚本遇到 `No match for` 会报告缺少的字族并终止该图的导出。
可安装相应字体，或按上例在导出 SVG 时生成轮廓。

## 在线编译

[在线手册](https://wang-q.github.io/helixlang/)、画廊和编辑器共用一个页面。点顶栏的「手册」回到刚才阅读的位置，
点左侧的 HelixLang 标志回到目录。目录可以查标题、正文、图名和源码。
点图下的「画廊」打开对应的卡片，点「在线编译」把图稿和所用的表格一起带进[编辑器](https://wang-q.github.io/helixlang/#play)。
在画廊中，点卡片上的小节标题可阅读手册说明，点筛选栏左侧带上箭头的篇名可回到主题列表。

切换到[图稿集](https://wang-q.github.io/helixlang/#gallery/examples)可以按标签找完整图稿。
例如同时选中 `biology` 和 `depth`，再输入 `DNA`，就能找到双螺旋。点预览打开图稿，查看源码或下载 HXS、SVG、PDF、PNG。
有配表时，下载「图稿包 ZIP」可以一并取得图稿用到的 TSV。

手册和画廊在图例接近可见区域时，用浏览器里的 WebAssembly 编译器绘图。
首次查看插图或打开编辑器时需要加载编译器，浏览目录和搜索无需加载。切换到编辑器后可以继续修改图稿。

在编辑器输入 `10 as @x; @x + 1`，预览区显示返回值 `11` 和类型 `int`。
末尾再写一个分号，预览区显示「无返回值」。同一份程序也可以画图，返回值显示在图形下方。

打开「实时」后，停止输入 200 毫秒就会编译。关闭后，状态栏用「未编译的改动」提示源码已改。
点「编译」或按 `Ctrl+Enter`（macOS 上也可按 `Cmd+Enter`）运行。浏览器记住「实时」的选择。

编译失败时，点诊断可以跳到出错的行和列。若已有预览，页面提示「这一版没通过，图停在上一版」。
「复制」和「下载」都取上一次成功生成的 SVG，不含返回值或源码追踪属性。下载的文件名为 `figure.svg`。
右上角的按钮切换深浅主题。浅色主题会调整手册图例的预览配色。图稿集的预览以及复制或下载的 SVG 保留图稿的原色。

### 带表格的图稿

1. 在手册里搜索 `monthly-pairs`，打开[比较同一个月的两项读数](charts/bar.md#比较同一个月的两项读数)。
   点图下的「在线编译」，或从画廊卡片点「编辑器」。两处都载入[双城降雨图稿](https://wang-q.github.io/helixlang/#play/bar-04)
   和表格，图稿用 `@rain` 取各月读数。
2. 把 `stacked=false` 改成 `stacked=true`。原来一月的两根柱并排，改后下段高 18.9，上段高 12.4，
   顶端在 31.3，见[比较接缝和顶端](charts/bar.md#比较接缝和顶端)。
   点「画廊 · monthly-pairs」查看原图，或点「手册说明」回到这一小节。
   再点顶栏的「在线编译」，编辑器里仍是改过的图稿和原表。刷新页面或载入另一幅图会丢失改动。
3. 在本机重画时，将编辑器中的源码保存为 `rain.hxs`，从手册图下下载
   [rain.tsv](charts/bar/rain.tsv)，放在同一目录。进入该目录运行下列命令。

```console
$ hxs rain.hxs --data rain.tsv -o rain.svg
```

`--data` 用表格的文件主名绑定 `@rain`。图稿导入的 `plot.hxs` 已内置在 `hxs` 中。
一次读入多张表时，重复使用 [`--data`](HELIXLANG.md#294-从-tsv-读表)，每张表须有不同的名字。

### 从图元定位到源码

在编辑器打开「源码追踪」，光标所在行画出的图元保持原色，其他图元变淡。
将鼠标停在图元上可以查看对应行，点击图元可以把光标移到该行。同一行生成的图元一起高亮。

`draw @dot;` 绘制已绑定的组。点击其中的图元会跳到这一条 `draw`，另起一行放置的同一组不受影响。
`draw group() { … }` 内的子语句各自保留行号。裁切容器里的图元也指向各自的语句。

画廊卡片默认按整幅图联动。鼠标移到代码上，图会高亮，移到图上，代码会高亮。点击可锁定。
点卡片上的「源码联动」后，可以按行查看对应的图元，或点图元定位到源码行。

### 地址与视图

顶栏切换视图，浏览器的前进和后退也可以在各视图间跳转。复制地址可以分享章节、图例或编辑器中的原始示例。
以柱状图的 `monthly-pairs` 为例，文章名为 `bar`，图号为 `bar-04`。

| 入口 | 站点根地址后的片段 | 打开的内容 |
| --- | --- | --- |
| [手册](https://wang-q.github.io/helixlang/) | 留空或 `#manual` | 查阅目录，搜索文章和图例 |
| [柱状图正文](charts/bar.md) | `#manual/charts/bar.md` | 阅读整篇文章，追加小节锚点可定位到相应标题 |
| [在线编译](https://wang-q.github.io/helixlang/#play) | `#play` | 编辑 `.hxs`，查看图形、返回值和诊断 |
| [带表格的图稿](https://wang-q.github.io/helixlang/#play/bar-04) | `#play/bar-04` | 在编辑器中载入双城降雨图和数据 |
| [画廊](https://wang-q.github.io/helixlang/#gallery) | `#gallery` | 从坐标页开始，对照图形和源码 |
| [图稿集](https://wang-q.github.io/helixlang/#gallery/examples) | `#gallery/examples` | 搜索标题、说明或标签，按多个标签筛选 |
| [DNA 双螺旋](https://wang-q.github.io/helixlang/#gallery/examples/dna-double-helix) | `#gallery/examples/dna-double-helix` | 查看成图和源码，下载图稿或[在线修改](https://wang-q.github.io/helixlang/#play/dna-double-helix) |
| [柱状图](https://wang-q.github.io/helixlang/#gallery/bar) | `#gallery/bar` | 柱状图与条形图这一篇的图例 |
| [全部图例](https://wang-q.github.io/helixlang/#gallery/all) | `#gallery/all` | 按手册中的篇目次序排列所有卡片 |
| [双城降雨图](https://wang-q.github.io/helixlang/#gallery/bar/bar-04) | `#gallery/bar/bar-04` | 在柱状图中框出对应的卡片 |
| [横评](https://wang-q.github.io/helixlang/#compare) | `#compare` | 对照直接写 SVG、用 TikZ 和用 HelixLang 画出的五类图 |
| [代码量](https://wang-q.github.io/helixlang/#size) | `#size` | 比较四份示例中 SVG 和 HelixLang 源码的行数与字符数 |

旧的 `gallery/` 地址会自动跳到站点首页，保留原来的片段。没有片段时打开在线编译。
`#<文章名>` 和 `#<文章名>/<图号>` 也能打开对应的画廊页和卡片。
手册图例来自[规范分册](spec/README.md)、[图形指南](charts/README.md)和[数据分析案例](topics/README.md)。
图号的编排见[更新页面和画廊](maintenance/figures.md#更新页面和画廊)，本机预览站点见[构建与核对](maintenance/gallery.md#构建与核对)。

## 离线作图工具

[技能包安装](../README.zh-CN.md#让-ai-助手作图)后，用户目录为 `~/.claude/skills/helixlang/`，
Windows 下为 `%USERPROFILE%\.claude\skills\helixlang\`。也可以解压到项目的 `.claude/skills/`。
发布包自带编译器，仓库里的源码目录需要[另行构建](maintenance/README.md#发布前核对)。
使用开发版图稿时，解压本分支生成的 `target/wasm-dist/helixlang-skill.zip`，以免编译器和语法版本不同。

以下命令使用[首页示例](../README.zh-CN.md#画一个圆并返回直径)和[覆盖度图](spec/data.md#用覆盖度图核对点数组)。

```console
$ node ~/.claude/skills/helixlang/tools/lint.mjs first.hxs
$ node ~/.claude/skills/helixlang/tools/render.mjs first.hxs
$ node ~/.claude/skills/helixlang/tools/shot.mjs first.hxs
$ node ~/.claude/skills/helixlang/tools/render.mjs figures/coverage.hxs --data figures/coverage.tsv -o out/coverage.svg
```

`lint.mjs` 做快速检查。`render.mjs` 调用 WebAssembly 编译器，诊断包含行列号。
`shot.mjs` 先编译再截图，默认每个逻辑像素取两个像素，浏览器可用 `--browser` 或 `HXS_BROWSER` 指定。
最后一条命令将 TSV 文件作为 `@coverage` 传入图稿。

## Pandoc HTML

让 Markdown 和生成的 SVG 放在同一目录。`report/index.md`：

```markdown
# Report

![Tree diagram](tree.svg)
```

生成图和 HTML：

```console
$ mkdir -p report
$ hxs figures/tree.hxs -o report/tree.svg
$ pandoc --standalone report/index.md -o report/index.html
```

`report/index.html` 与 `tree.svg` 相邻，图片链接可直接打开。需要 PDF 文件时，可由 `hxs` 直接写出：

```console
$ hxs figures/tree.hxs --pdf -o report/tree.pdf
```

## Quarto HTML

在 `report.qmd` 中引用输出目录里的 SVG：

```markdown
---
title: "Report"
format: html
---

![Tree diagram](report-assets/tree.svg)
```

先生成资源，再运行 Quarto：

```console
$ mkdir -p report-assets
$ hxs figures/tree.hxs -o report-assets/tree.svg
$ quarto render report.qmd
```

`.qmd` 里的相对路径按项目根目录解析。

## GitHub Actions 批量生成

工作流要使用能读懂图稿语法的编译器。0.3.x 的发布包无法编译使用 `as` 绑定的图稿。
下面的 `.github/workflows/render-figures.yml` 适用于包含 HelixLang 源码和图稿、通过 crates.io 引入 HelixExpr 的检出目录。
它按当前提交的锁文件编译 `hxs`，再分别处理普通图稿和带 TSV 的图稿。

```yaml
name: Render figures

on:
  push:
  pull_request:
  workflow_dispatch:

permissions:
  contents: read

jobs:
  render:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v7
      - uses: actions-rust-lang/setup-rust-toolchain@v2
      - name: Build hxs
        run: |
          cargo build --locked --release -p helixlang --bin hxs
          echo "$GITHUB_WORKSPACE/target/release" >> "$GITHUB_PATH"

      - name: Compile figures
        run: |
          hxs figures/tree.hxs figures/primer.hxs -o out/figures
          hxs figures/coverage.hxs --data figures/coverage.tsv -o out/figures

      - uses: actions/upload-artifact@v7
        with:
          name: figures
          path: out/figures/*.svg
```

只存图稿的仓库可以在安装步骤中使用与图稿版本匹配的预编译程序。
输入路径和 `--data` 表名沿用本地 `hxs` 的规则。任意一幅图编译失败时，命令以非零状态退出。
GitHub artifact 用于下载构建结果，不会自动提交或发布到站点。

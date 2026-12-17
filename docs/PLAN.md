# 下一步计划

> 本文记录 0.3.1 之后的方向与顺序，不承诺版本号或排期。语法与语义以 `HELIXLANG.md` 为准，能力的取舍按 `DESIGN.md` 的判据。参考项目固定在 `ref/`：TikZ/PGF 3.1.12、CeTZ 0.5.3、forest 2.1.5、manim 0.22.1。除收尾项以外，每项能力都要由真实图稿或调用案例触发，一次只做一项。
>
> [0.4.0 发布演练](#040-发布准备与后续工作)已完成，尚未发布。已完成的功能见[本轮验收](#本轮验收)，后续边界见[剩余工作](#剩余工作)。

## 现状

最近的版本标签是 `v0.3.1`。原计划八个方向的首批功能已接入。画廊现有 163 组图文。
本轮通过 1,706 项 Rust 测试、15 项 Python 测试和 10 项质量检查。七张新增专题图在原生端与 WASM 的 SVG 逐字节一致。
本轮新增的公开枚举分支是 `RowPiece::Break` 与 `Stmt::Boolean`。Rust 调用方需要更新穷举匹配。
三维投影、图块和计时树在进入 IR 前完成展开与布局，已有二维写出端继续共用。

主链路保持不变：`.hxs` 经 `vars` 展开、`parse` 成 `Stmt`、`compile` 成扁平 IR，再由 `svg` 与 `pdf` 两个写出端输出；HTML 是 SVG 的页面外壳。公开 API 在 0.3.1 多了一组源码位置接口：`compile_with_source_map`、`SourceMappedFigure`、`SourceOrigin` 与 `svg::to_svg_with_source_map`，供在线画廊的源码联动使用。

源码联动已推广到画廊全部卡片，裁切容器内逐图元保留语句行；wasm 入口提供带受限 JSON 数据包（TSV 表与变量）的编译函数，在线画廊与 `render.mjs --data` 都能编译带数据与变量的图；路径中间与任意位置的记号由 `mark=` 落地（`src/mark.rs`），`HELIXLANG.md` §2.3 与 `docs/design/03-lines-and-tips.md` 记了键表与取舍。

## 0.3.1 之后的审核与验收

以下四项来自对 `484841b` 的审核。前两项按 `HELIXLANG.md` §2.3 验收。

- [x] 箭头裁短曾让 100 像素路径上的 `100px` 记号越界。分别在起点、终点和两端加箭头，核对比例位置和绝对位置与无箭头时相同。
- [x] `shorten=start` 曾让路径穿过空心圆。圆心横坐标为 25、直径为 10 时，裁起点应保留从 30 开始的部分，裁终点应保留到 20 为止的部分。两个方向都检查 `reversed`。
- [x] WASM 数据接口曾把 `012` 读成 12。检查前导零、缺位的小数和指数均报错，合法的负数、小数与指数仍可用。
- [x] `SourceOrigin` 新增 `children` 并移除了 `Copy`。在 `CHANGELOG.md` 记录构造和取值的迁移写法，按 `COMPATIBILITY.md` 归入下个次版本，尚未发布。

## 0.4.0 发布准备与后续工作

- [x] 按 [Rust 调用方迁移说明](../CHANGELOG.md)编译运行独立示例，核对 `SourceOrigin` 的构造与借用、`Item::Math` 的 `rotate`、`RowPiece` 的局部键，以及 `Stmt` 和 `tree::Mode` 的穷举匹配。
- [x] 临时检出升到 0.4.0，核对主 crate、两个锁文件与 skill 模板索引的版本。crate 打包验证、站点打包和独立 skill 自检通过。方波、沿路径文字和弹簧三张示例图的原生与 WASM 输出逐字节相同，`pdfinfo` 能读回中文标题、作者和主题。

- [x] 加入区域运算与可变字体依赖后，在临时副本重做 0.4.0 版本替换与 crate 打包验证。独立 Rust 程序补上两个枚举分支后编译运行通过，两个锁文件与模板索引一致。

下载计数可能包含自动化获取，也没有覆盖画廊和离线 skill 的使用。后续工作按实际图稿与调用需求排序。

| 优先级 | 已验收的工作 | 验收依据 |
| --- | --- | --- |
| P0 | 发布时同步 wasm 锁文件与 skill 模板索引，修正两份 README 的 `--data` 说明 | 临时升版后核对两个锁文件和版本声明，打包 crate、站点与 skill，解压自检 |
| P0 | [覆盖度图](../figures/coverage.hxs)显示深度 235，旧图误显示纵坐标 248 | 换表核对峰值，图高减半后纵坐标为 154，读数不变 |
| P1 | [数据与折线](topics/data.md)用 `let … for` 换算 kb 和覆盖倍数，`points($xs, $ys)` 配对坐标 | 三参数写法保留，核对 SVG、PDF 与 wasm，画廊带表编译 |
| P1 | [分类树教程](tutorials/nwr-common.md)从 `nwr common` 的输出生成图稿 | 四个属和三个非根内部节点的名字都出现在 SVG 中，PDF 可写出 |
| P1 | [分类树与注释列](topics/tree.md)用 `tree name=t` 登记节点，按属名查 TSV | 注释表的首行 Danio 对应树的末叶，重复标签和已有点重名报错，表键重复仍取第一行 |

基因组区间、多系列统计和论文组合图等有图稿再写教程。按调用需要评估 `hnsm`、`intspan`、
`tva` 与 `anchr` 的集成，先验证文件交换，再决定是否需要库依赖。

## 本轮验收

| 方向 | 验收依据 |
| --- | --- |
| 多行混排与表格 | [两列混排](topics/nodes.md#两列混排)与 `tests/row.rs` 核对各行基线、公式深度、列宽、整块旋转和命名组外框。 |
| 时间树与标注 | [从根开始计时](topics/tree.md#从根开始计时)与 `tests/tree_time.rs` 核对时间刻度、折叠后的前向引用、支持度位置和水平枝样式。 |
| 区域布尔 | [两个圆的差集](topics/paths.md#两个圆的差集)与 `tests/boolean.rs` 覆盖四种运算、洞、独立绕数规则、共线、退化与相切。 |
| 自包含输出 | `--svg-subset` 直接裁剪 TrueType 字体。Firefox 读取的 Homo sapiens 宽度在裁剪前后均为 86.435 像素，“树”均为 12 像素。Poppler 读回 `--pdf-alt` 写入的中文替代文字，两份 PDF 渲染结果相同。 |
| 三维投影 | [透视下的立方体](topics/projection.md)与 `tests/projection.rs` 核对正交、透视、消失点、背面、近平面、图元顺序与源码行。独立金样为 `tests/golden/cube.svg`。 |
| 复用与扩展 | [复用路径记号](topics/nodes.md#复用路径记号)与 `tests/pic.rs` 核对定义、实例、变换与重名诊断。Rust 用 `Library` 传入图块与坐标表达式。 |

- [x] [从 SVG 取一条路径](topics/paths.md#从-svg-取一条路径)用项目图标的三条 `d` 数据分层叠画。`tests/svg_path.rs` 核对绝对与相对命令、隐式重复、闭合、反射控制点、椭圆弧、组变换、裁剪与行列诊断。输入范围见 [§4.3](HELIXLANG.md#43-svg-路径数据)。

- [x] [SVG 字体嵌入](HELIXLANG.md#41-元素与属性)与离线裁剪已完成。`tools/subset_svg.py` 用 fontTools 按字面收集字符，`tools/test_subset_svg.py` 核对映射、步进、禁止裁剪标志与输入保护。`tests/embed.rs` 与 `tests/cli.rs` 核对字面复用、裁切、缺字与命令行互斥。Firefox 在独立 SVG 与 HTML 中加载了全部十二个字面，能按字符选中文字。Base64 解码后与原文件逐字节一致。本机 librsvg 删除内嵌样式前后的像素相同，使用这类查看器时优先导出轮廓。

- [x] [SVG 文字轮廓](HELIXLANG.md#41-元素与属性)的[字面选择](design/05-text-and-data.md)与 PDF 共用。`tests/outline.rs` 核对十二种字面、PDF 字距、旋转、裁切、缺字与金样。本机用普通和空字体配置导出 `figures/tree.hxs`，轮廓 SVG 同为 47,914 字节，逐字节一致，默认 SVG 为 33,490 字节。尚未在第二台机器上复核。

- [x] [两条曲线之间的区间](topics/coordinates.md#两条曲线之间的区间)用 `meet` 取出两个交点。`tests/meet.rs` 覆盖三次段与直段、三次段与三次段、相切、近距不相交、共用端点、重合和旋转后的方向选择。

- [x] [折线、散点与误差线](topics/chart.md)共用线性轴与图例。`tests/chart.rs` 核对换表、单点、负数、非均匀采样、标签避让、分组变换、错误定位和 SVG、PDF 输出。

- [x] [句法树的节点框](topics/tree.md#句法树的节点框)核对 `mode=tidy` 的框间距与 `fit`。`tests/tree.rs` 覆盖长短子树交错、字号、隐去标签、前向引用、组变换与名字冲突。原有树金样保持不变。
- [x] [斜率与行内分式](topics/nodes.md#斜率与行内分式)核对 `row` 的逐段字号、颜色、字面和整行旋转。独立 `math` 支持旋转，SVG 与 PDF 使用同一盒心。测量、基线与旋转见 `tests/row.rs`。

- [x] [弹簧的伸长量](topics/paths.md#弹簧的伸长量)用 `decorate={coil segments=8 amplitude=12}` 保持圈数不变。`tests/decoration.rs` 核对单圈、回弯、余段、弧线、闭合接缝、箭头和采样上限。
- [x] [时钟二分频](topics/paths.md#时钟二分频)用 `decorate={square segments=8 amplitude=12}` 画方波。`tests/decoration.rs` 核对半周期换边、法向、余段、封口和两种输出。
- [x] [沿弧长重复图案](topics/paths.md#沿弧长重复图案)与[外显子跳跃图](../figures/splicing.hxs)用 `decorate=` 画锯齿与波形。`tests/decoration.rs` 核对法向、余段、闭合边、原路径取点、记号与采样上限，SVG 金样覆盖弯箭头。
- [x] [三种裁切区域](topics/paths.md#三种裁切区域)分别用圆弧、斜椭圆与带孔的复合路径裁切组内 `each` 画出的斜线。顶层与组内均检查各子路径的封口和填充规则。
- [x] [斜线上的两行字](topics/nodes.md#斜线上的两行字)核对多行多色文字的旋转、行距和描边外沿。另测 `outersep=auto` 在缩放和无描边时的锚点。
- [x] [分段函数](topics/nodes.md#分段函数)核对大括号和两行条件。矩阵、`cases`、`aligned` 共用 ratex 的分行布局，环境外的换行和未支持的环境仍报错。
- [x] [PDF 文档信息](design/14-pdf.md)可指定标题、作者和主题。`tests/pdf_metadata.rs` 用四叶树核对默认输出与部分字段，`tests/cli.rs` 核对中文标题和输出格式冲突。
- [x] [逐字沿路径排版](topics/nodes.md#逐字沿路径排版)用 `text (路径名, t) "…" along`。见 `tests/along.rs` 的字距、切向、法向偏移和越界检查。

## 参考与取舍

混排参考 PGF 的 `pgfmodulematrix.code.tex` 与 CeTZ 的 `src/draw/shapes.typ`。内容放在命名组中，用已有的 `fit` 量框。
树布局沿用原有 Newick 模块，计时树共用[线性轴](DESIGN.md#线性图表的刻度与系列)。曲线求交的容差见[坐标与几何](design/01-coordinates.md)。
图块、三维投影以及采用 CeTZ 的 kurbo 和 linesweeper 的理由见[设计记录](design/15-projection.md)。

### 字体文件大小

[离线裁剪](../tools/subset_svg.py)保留字体格式与名称表。WOFF2 的 Brotli 压缩由本机 Node.js 完成。下表为整个 SVG 的字节数，后两列仅为实验，Firefox 均能加载并选中文字。

| 图稿 | 整份嵌入 | Rust 裁剪 TTF | 离线裁剪 TTF | 裁剪后 WOFF | 裁剪后 WOFF2 |
| --- | ---: | ---: | ---: | ---: | ---: |
| `figures/tree.hxs`，普通文字共 28 个不同字符 | 182,611 | 41,759 | 49,155 | 43,556 | 41,457 |
| `text (0,0) "树";`，DroidSansFallbackFull.ttf | 5,378,234 | 3,074 | 3,342 | 2,447 | 1,584 |

Rust 写出端沿用 `subsetter`，按请求字重实例化，补回字符映射、名称与 OS/2 表。
需要 CFF 字体或复杂整形时保留整份字体或使用离线工具。PDF 单图标签的范围见[PDF 设计](design/14-pdf.md#整图替代文字)。

## 路径记号与数据组合图

- [路径记号](topics/nodes.md#让记号沿切向排列)用 `let … for` 等分弧长或用 `each` 指定弧长比例，`group` 与 `usepic` 沿切向放置。测试覆盖反向路径、嵌套变换、样式与前向引用。
- [基因区间与长度](topics/intervals.md)用 intspan 的 GFF3 样本导出 TSV，对照六条记录的位置、链方向与闭区间长度。

## 剩余工作

- 数据图表仍由调用方提供采样列。目前只验证了 intspan 样本经 TSV 单向导入。
- WOFF2 仍为离线实验。可变字体的其他轴、复杂整形、完整 PDF/UA 合规与多页归档没有纳入本次实现。
- 三维面按平均纵深绘制，交错面由调用方拆分。光照、曲面采样与凸包留在外部。
- 自定义图形用图块和命名组的矩形边界，记号用路径取点。自定义边界求交、动态坐标回调与运行时插件仍不开放。

## 不纳入近期计划

- 动画与时间轴。manim 的场景、动画与视频编码，TikZ 的 animations 库，CeTZ 的交互都依赖运行期或时间模型。HelixLang 的输出是一幅静态图的 IR，没有运行期；做动画会改变输出模型与语言定位，不放进现有路线。
- 通用自动布局。TikZ 的 graphdrawing（Lua，三万多行）、mindmap、automata、circuits 等属于程序式布局。现有定位是坐标由调用方或文件决定，树布局只作为 `tree` 这一类显式数据的专有算法；通用图布局不做。
- 完整 TikZ 兼容与 TeX 宏。`HELIXLANG.md` §1 与 §2.7 已定；参考项目只用来核对语义与取舍，不新增 TeX 解析或宏展开。
- 通用插件与库加载。固定键表、固定调色板与固定箭头表让诊断能报最近键名、输出能逐字节比对。若开放扩展，需要先定一套声明式接口与兼容规则，不在近期。
- 内置图片与完整 SVG 渲染。风格、渐变、文字仍由本语言的图元表达；外来 SVG 只考虑路径子集，外部图片与 `<use>` 不带入。
- 表达式的运行时求值。`let`、`$( … )`、`$变量` 与 `each` 在解析前折完，语言不引入条件、循环或函数；数据图表方向只收数据驱动的曲线，不先做函数表达式采样。

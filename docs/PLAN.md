# 下一步计划

> 本文记录 0.3.1 之后的方向与顺序，不承诺版本号或排期。语法与语义以 `HELIXLANG.md` 为准，能力的取舍按 `DESIGN.md` 的判据。参考项目固定在 `ref/`：TikZ/PGF 3.1.12、CeTZ 0.5.3、forest 2.1.5、manim 0.22.1。除收尾项以外，每项能力都要由真实图稿或调用案例触发，一次只做一项。
>
> 近期先复核 [0.4.0 发布准备](#040-发布准备与后续工作)。已完成的功能见[本轮验收](#本轮验收)，有新图稿时按[建议顺序](#建议顺序)选一项。

## 现状

最近的版本标签是 `v0.3.1`。截至 `e652c3a`，PDF 文档信息、逐字沿路径排版与方波装饰均已完成。
`cargo fmt --check` 和 `cargo clippy --all-targets` 通过，Rust 测试 1671 项、Python 工具测试 15 项通过。
画廊 155 组图文校验通过，skill 提取结果与规范一致，WASM 打包和独立安装自检通过。
本机未找到截图浏览器，方波示例用 librsvg 和 PDF 渲染结果核对。

主链路保持不变：`.hxs` 经 `vars` 展开、`parse` 成 `Stmt`、`compile` 成扁平 IR，再由 `svg` 与 `pdf` 两个写出端输出；HTML 是 SVG 的页面外壳。公开 API 在 0.3.1 多了一组源码位置接口：`compile_with_source_map`、`SourceMappedFigure`、`SourceOrigin` 与 `svg::to_svg_with_source_map`，供在线画廊的源码联动使用。

源码联动已推广到画廊全部卡片，裁切容器内逐图元保留语句行；wasm 入口提供带受限 JSON 数据包（TSV 表与变量）的编译函数，在线画廊与 `render.mjs --data` 都能编译带数据与变量的图；路径中间与任意位置的记号由 `mark=` 落地（`src/mark.rs`），`HELIXLANG.md` §2.3 与 `docs/design/03-lines-and-tips.md` 记了键表与取舍。

## 0.3.1 之后的审核与验收

以下四项来自对 `484841b` 的审核。前两项按 `HELIXLANG.md` §2.3 验收。

- [x] 箭头裁短曾让 100 像素路径上的 `100px` 记号越界。分别在起点、终点和两端加箭头，核对比例位置和绝对位置与无箭头时相同。
- [x] `shorten=start` 曾让路径穿过空心圆。圆心横坐标为 25、直径为 10 时，裁起点应保留从 30 开始的部分，裁终点应保留到 20 为止的部分。两个方向都检查 `reversed`。
- [x] WASM 数据接口曾把 `012` 读成 12。检查前导零、缺位的小数和指数均报错，合法的负数、小数与指数仍可用。
- [x] `SourceOrigin` 新增 `children` 并移除了 `Copy`。在 `CHANGELOG.md` 记录构造和取值的迁移写法，按 `COMPATIBILITY.md` 归入下个次版本，尚未发布。

## 0.4.0 发布准备与后续工作

0.4.0 已在临时检出中演练，尚未发布。以下两项按最终候选提交复核。

- [ ] 核对 [Rust 调用方迁移说明](../CHANGELOG.md)。用最小调用示例检查 `SourceOrigin` 的构造与借用、`Item::Math` 的 `rotate`、`RowPiece` 的局部键，以及 `Stmt` 新增的 `Chart`、`SvgPath` 和 `tree::Mode` 新增的 `Tidy` 分支。迁移后的示例应能编译。
- [ ] 在临时检出中重跑升版和打包演练。核对主 crate、WASM 锁文件与 skill 模板索引的版本，检查 crate、站点和独立 skill。用下方方波与沿路径文字示例比对原生和 WASM 的 SVG，用 `pdfinfo` 读回标题、作者和主题。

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

- [x] [从 SVG 取一条路径](topics/paths.md#从-svg-取一条路径)用项目图标的三条 `d` 数据分层叠画。`tests/svg_path.rs` 核对绝对与相对命令、隐式重复、闭合、反射控制点、椭圆弧、组变换、裁剪与行列诊断。输入范围见 [§4.3](HELIXLANG.md#43-svg-路径数据)。

- [x] [SVG 字体嵌入](HELIXLANG.md#41-元素与属性)与离线裁剪已完成。`tools/subset_svg.py` 用 fontTools 按字面收集字符，`tools/test_subset_svg.py` 核对映射、步进、禁止裁剪标志与输入保护。`tests/embed.rs` 与 `tests/cli.rs` 核对字面复用、裁切、缺字与命令行互斥。Firefox 在独立 SVG 与 HTML 中加载了全部十二个字面，能按字符选中文字。Base64 解码后与原文件逐字节一致。本机 librsvg 删除内嵌样式前后的像素相同，使用这类查看器时优先导出轮廓。

- [x] [SVG 文字轮廓](HELIXLANG.md#41-元素与属性)的[字面选择](design/05-text-and-data.md)与 PDF 共用。`tests/outline.rs` 核对十二种字面、PDF 字距、旋转、裁切、缺字与金样。本机用普通和空字体配置导出 `figures/tree.hxs`，轮廓 SVG 同为 47,914 字节，逐字节一致，默认 SVG 为 33,490 字节。尚未在第二台机器上复核。

- [x] [两条曲线之间的区间](topics/coordinates.md#两条曲线之间的区间)用 `meet` 取出两个交点。`tests/meet.rs` 覆盖三次段与直段、三次段与三次段、相切、近距不相交、共用端点、重合和旋转后的方向选择。

- [x] [折线、散点与误差线](topics/chart.md)共用线性轴与图例。`tests/chart.rs` 核对换表、单点、负数、非均匀采样、标签避让、分组变换、错误定位和 SVG、PDF 输出。

- [x] [句法树的节点框](topics/tree.md#句法树的节点框)核对 `mode=tidy` 的框间距与 `fit`。`tests/tree.rs` 覆盖长短子树交错、字号、隐去标签、前向引用、组变换与名字冲突。原有树金样保持不变。
- [x] [斜率与行内分式](topics/nodes.md#斜率与行内分式)核对 `row` 的逐段字号、颜色、字面和整行旋转。独立 `math` 支持旋转，SVG 与 PDF 使用同一盒心。测量、基线与旋转见 `tests/row.rs`。

- [x] [时钟二分频](topics/paths.md#时钟二分频)用 `decorate={square segments=8 amplitude=12}` 画方波。`tests/decoration.rs` 核对半周期换边、法向、余段、封口和两种输出。
- [x] [沿弧长重复图案](topics/paths.md#沿弧长重复图案)与[外显子跳跃图](../figures/splicing.hxs)用 `decorate=` 画锯齿与波形。`tests/decoration.rs` 核对法向、余段、闭合边、原路径取点、记号与采样上限，SVG 金样覆盖弯箭头。
- [x] [三种裁切区域](topics/paths.md#三种裁切区域)分别用圆弧、斜椭圆与带孔的复合路径裁切组内 `each` 画出的斜线。顶层与组内均检查各子路径的封口和填充规则。
- [x] [斜线上的两行字](topics/nodes.md#斜线上的两行字)核对多行多色文字的旋转、行距和描边外沿。另测 `outersep=auto` 在缩放和无描边时的锚点。
- [x] [分段函数](topics/nodes.md#分段函数)核对大括号和两行条件。矩阵、`cases`、`aligned` 共用 ratex 的分行布局，环境外的换行和未支持的环境仍报错。
- [x] [PDF 文档信息](design/14-pdf.md)可指定标题、作者和主题。`tests/pdf_metadata.rs` 用四叶树核对默认输出与部分字段，`tests/cli.rs` 核对中文标题和输出格式冲突。
- [x] [逐字沿路径排版](topics/nodes.md#逐字沿路径排版)用 `text (路径名, t) "…" along`。见 `tests/along.rs` 的字距、切向、法向偏移和越界检查。

## 中长期方向

下面的方向来自 `ref/` 四个参考项目里与 HelixLang 现有模型相容的部分。前提不变：图是数据不是程序；IR 保持扁平、y 向上；SVG、HTML、PDF 从同一份 IR 写出；不引入运行期求值。每条都写参考做法、实现步骤、优先级评估与触发条件，不写成同一批。

优先级分四档，只用于触发后的排序，不改变“一次只做一项”的约束：

- P0：已有明确缺口，无前置条件，改动局限，可直接收尾。
- P1：触发后最先做，改动局部，不新增依赖，能复用现有 IR 与写出端，参考实现有可以直接对照的算法或代码。
- P2：触发后做，需要跨模块改动、先定规范或改 IR，工作量与回归风险中等，通常可以拆出低风险的第一步。
- P3：长期或高成本，需要新依赖、改变语言模型，或等待罕见强需求。

每个方向下的子项可以分属不同档位。

### 1. 路径上的重复装饰与文字沿路径

现状：通用记号已由 `mark=` 落地（`src/mark.rs`，见 `HELIXLANG.md` §2.3 与 `docs/design/03-lines-and-tips.md`）；单条路径另有 `wave=`、`zigzag`、`brace` 与 `pinedge={snake}` 几种具名写法。按弧长重复的锯齿、正弦波与方波见 §2.3 的 `decorate=`。

参考做法：

- CeTZ 的 decorations 库把路径上的重复图案做成参数表：`ref/cetz-0.5.3/src/lib/decorations/path.typ` 有 zigzag、wave、coil、square，支持段数或段长、振幅函数或数组、起止比例、剩余段画线或留空。
- TikZ 有 `decorations.markings` 与 `text along path`，`ref/pgf_3.1.12.tds/pgf/pgfmanual-en-library-decorations.tex:641` 与 `:1362` 是这两处；实现是沿路径走的状态机，`ref/pgf_3.1.12.tds/tex/generic/pgf/modules/pgfmoduledecorations.code.tex:34`。

实现步骤：

真实图需要弹簧时，先对照 CeTZ 的 `path.typ:290` 和 PGF 的 `pgflibrarydecorations.pathmorphing.code.tex:214`。
比较单圈与多圈的控制点、回弯距离和两端接法，再决定 `decorate={coil …}` 的写法。
复用现有弧长取样和余段规则，用 `tests/decoration.rs` 核对单圈、弯曲路径、闭合接缝和采样上限。

### 2. 内容与节点模型

现状：`src/compile/content.rs` 统一文字与公式的盒子测量。`row` 负责单行混排，整行共享基线、间距与旋转角，逐段键见 `HELIXLANG.md` §2.5。IR 仍是扁平的文字与公式。

参考做法：

- CeTZ 的 `content` 把任意 Typst 内容当作可测量对象，`ref/cetz-0.5.3/src/draw/shapes.typ:1223` 一带有内容元素与 `std.measure`，内容可以作为形状、锚点、边框和布局的输入。
- TikZ 的 node 是排好的 TeX 盒子，宽高直接取 `\wd`、`\ht`、`\dp`，见 `ref/pgf_3.1.12.tds/tex/generic/pgf/modules/pgfmoduleshapes.code.tex:851-854`。
- forest 把节点内容与节点尺寸交给打包算法，`ref/forest-runtime_v2.1.5/forest.sty:3860-3935` 的 `calign`、`fit`、`parent anchor`、`child anchor`、`s sep` 等键围绕节点盒子工作；`ref/forest-runtime_v2.1.5/forest-lib-linguistics.sty` 是在同一套节点上做语言学标注。
- manim 用 `VGroup`、`Matrix`、`Table` 组织可测量对象，`ref/manim-0.22.1/manim/mobject/matrix.py`、`table.py` 是同一思路的程序版。

实现步骤：

1. 真实图需要多行混排或嵌套内容时，把行盒组成块，先验证换行点、行距、基线与旋转中心。
2. 表格与通用多段节点属于 P3。表格参考 manim 的 `table.py` 与 `matrix.py`，节点盒子先服务第 3 节的树与第 4 节的图例。

### 3. 树与层级数据的布局和标注

现状：`tree` 可按枝长、层级或节点框排布。带框节点提供形状锚点，无框节点保留枝端坐标。布局与间距见 `HELIXLANG.md` §2.6。

参考做法：

- forest 以节点盒子为单位做打包与对齐，`parent anchor` 与 `child anchor` 决定边落在哪个位置，`calign` 处理父节点与子树的居中关系，`s sep`、`l sep`、`fit` 与 `edge path` 控制间距和边；`ref/forest-runtime_v2.1.5/forest.sty:3860-3935` 是这些键的声明。`forest-lib-linguistics.sty` 与 `forest-lib-edges.sty` 在节点上做语言学标注与边装饰。
- CeTZ 的树布局在 Rust 的 `cetz-core` 里算，`ref/cetz-0.5.3/src/lib/tree.typ` 把节点尺寸送进 `cetz-core/src/layout.rs`，支持不同大小的节点，并给每个节点生成可查询的 anchor，例如 `0-1`。
- TikZ 的 `trees`、`mindmap` 与 `graphdrawing` 分属手工、极坐标摆放与 Lua 自动布局，`ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tikz-trees.tex` 等手册文件与 `ref/pgf_3.1.12.tds/tex/generic/pgf/graphdrawing/` 是三个不同层次。

实现步骤：

1. 有时间标定的系统发育图需要 `chronogram` 时，先定义时间坐标与刻度。
2. 折叠、支持度位置与逐枝样式按真实图稿分别补充。父子锚点与边的走法可对照 forest 的 `parent anchor`、`child anchor` 与 `edge path`。这些项均为 P3。

### 4. 数据图表与坐标系统

线性轴与系列已完成。语法见 [§2.13](HELIXLANG.md#213-数据图表)，刻度分档与参考源码见
[设计记录](DESIGN.md#线性图表的刻度与系列)。函数与参数曲线由调用方提供采样列，
有独立采样工具的使用场景时再评估。

### 5. 区域运算与曲线求交

曲线求交已完成。直段与三次段按 CeTZ 的直线方程求根，两条三次段按 PGF 的包围盒细分。
算法与容差见[坐标、名字与几何](design/01-coordinates.md#meet直段与三次段)。余下工作是区域布尔运算。

参考做法：

- CeTZ 提供四种区域布尔运算，`ref/cetz-0.5.3/src/draw/boolean.typ:10-16` 列出 `union`、`intersection`、`difference`、`xor`；实现放在 Rust 的 `cetz-core/src/path/boolean/` 与 `path/clip/`，依赖 `kurbo` 0.13 与 `linesweeper` 0.3，见 `ref/cetz-0.5.3/cetz-core/Cargo.toml`。每个操作数有自己的填充规则，输入子路径必须闭合。
- manim 用 Python 的 `pathops` 把 Skia 路径转进来做四种布尔，`ref/manim-0.22.1/manim/mobject/geometry/boolean_ops.py:1-20`。

实现步骤：

1. 区域布尔先做依赖决策。`cetz-core` 的路径模块约 2,700 行，其中 `path/clip/line.rs` 1,695 行，依赖 `kurbo` 0.13 与 `linesweeper` 0.3；把整段移植进来不现实，且违反不新增依赖的默认规则。先写一份依赖说明，比较引入这两个 crate 与只做外部预处理，得到同意才动 `Cargo.toml`。
2. 接入布尔运算。依赖获准后新增几何模块，把命名的闭合路径与填充规则转换成布尔引擎的输入，执行 `union`、`intersection`、`difference`、`xor`，再转回 `Item::Path` 与填充规则。开放路径、自交、空结果、退化边都要有诊断；多操作数的填充规则按 CeTZ `boolean.typ:10-16` 的口径逐操作数保存。
3. 语法与输出。先定操作数来源（现有命名形状还是 `paths` 路径）与语句形状；结果继续是普通路径图元，SVG 与 PDF 用同一填充规则写出。
4. 测试与文档。新增 `tests/boolean.rs` 或扩展 `tests/meet.rs`、`tests/clip.rs`，覆盖共线、重合、相切、零面积、洞与填充规则；`HELIXLANG.md` 与 `06-reference-and-open.md` 的待定项同批改。

优先级评估：

- 区域布尔属于 P3，需要新依赖或重写几何内核，成本与风险都高，只在真实图需要挖空、并集且同意依赖时启动。

触发条件：真实图需要挖空、并集或交集区域，且依赖方案已确定。验收包括退化情形（共线、重合、相切、零面积）、容差下的点数与顺序、两个写出端。

### 6. 输出自包含与归档

[离线裁剪](../tools/subset_svg.py)保留字体格式与名称表。WOFF2 的 Brotli 压缩由本机 Node.js 完成。下表为整个 SVG 的字节数，后两列仅为实验，Firefox 均能加载并选中文字。

| 图稿 | 当前整份嵌入 | 裁剪后 TTF | 裁剪后 WOFF | 裁剪后 WOFF2 |
| --- | ---: | ---: | ---: | ---: |
| `figures/tree.hxs`，普通文字共 28 个不同字符 | 182,611 | 49,155 | 43,556 | 41,457 |
| `text (0,0) "树";`，DroidSansFallbackFull.ttf | 5,378,234 | 3,342 | 2,447 | 1,584 |

树图裁剪后减少 133,456 字节，再换 WOFF2 减少 7,698 字节。先保留离线工具。只有调用方需要在 Rust 中一步完成时，再评估保留 `cmap` 的裁剪库、WOFF2 编码器与构建成本。PDF 使用的 `subsetter` 删除 `cmap`，不能直接复用。

PDF 已按页嵌入字体子集并带 `/ToUnicode`，见 `src/pdf.rs` 与 `docs/design/14-pdf.md`。

带标签的 PDF 需要结构树与标记内容，列为 P3，仅在明确归档要求下启动。仍按一张图一个文件输出，多页与页面组织不在本层处理。

### 7. 3D 投影层

现状：3D、透视与基向量写入都在 `HELIXLANG.md` §2.7 的明确不做里；`design/06-reference-and-open.md` 的“与两家参照的分歧：3D 与重活”解释了当前处理方式是调用方先投影成二维坐标再写 `.hxs`。

参考做法：

- CeTZ 把 4×4 矩阵、`ortho` 与 `perspective` 放在普通变换层里，`ref/cetz-0.5.3/src/draw/projection.typ` 有正交矩阵、透视视图矩阵、透视除法、按深度排序与背面剔除；文档在 `docs/api/draw-functions/projection/` 与 `docs/libraries/projections.md`。
- TikZ 有 `3d`、`perspective`、`views` 三个库，`ref/pgf_3.1.12.tds/tex/generic/pgf/frontendlayer/tikz/libraries/tikzlibrary3d.code.tex:39` 等把三维坐标投到二维 soft path。
- manim 有 `ThreeDScene`、`ref/manim-0.22.1/manim/mobject/three_d/three_dimensions.py` 的 `Surface`、`Sphere`、`Cube`、`Cone`、`Cylinder` 等，`polyhedra.py` 用 `ref/manim-0.22.1/manim/utils/qhull.py` 做凸包；`opengl/` 下是另一套 GPU 渲染。

实现步骤：

1. 先写规范与范围。决定三维坐标的写法与作用域（坐标三元组、三维块或相机键），明确只做正交与透视相机下的点、线、折线、填充多边形与简单多面体；不引入 z-buffer、光照与曲面细分，重叠面按画家算法排序并在深度交错时给诊断或要求调用方拆面。这一步产出 `docs/design/` 的设计记录与 `HELIXLANG.md` 草案，再改语法。
2. 投影数学模块。新建 `src/project.rs`，实现 4×4 矩阵、绕三轴旋转、正交矩阵、透视视图矩阵、透视除法与相机距离的自动求解；公式可直接对照 `ref/cetz-0.5.3/src/draw/projection.typ:12-42` 与 `:115-153` 的距离、近平面计算。内部用 f64 做矩阵与除法，最后窄化成 `P` 的 f32；单元测试覆盖已知旋转、正交投影与透视消失点。
3. 编译期投影。在三维块内先收集三维图元，变换到相机空间，做近平面裁剪、背面剔除与按深度排序（CeTZ 的 `_filter-cw-faces` 与 `_sort-by-distance` 是参照，注意 HelixLang y 向上，与 CeTZ 的屏幕方向相反），再把每个图元投到二维并生成现有 `Item::Line`、`Item::Path`、`Item::Text`。文字标签按投影点正对读者放置，不贴到三维表面。
4. 语法与编译接入。在 `src/parse.rs`、`src/ast.rs` 加三维坐标与块，在 `src/compile/` 加投影上下文；只在三维块内生效，现有二维文件语法与输出不变。`bounds` 由投影后的二维图元自动计算，源码映射沿用语句行。
5. 测试与文档。新增 `tests/projection.rs`，覆盖正交立方体、透视深度顺序、背面剔除、近平面裁剪、点线面与文本标签；`docs/topics` 加一页三维图；两个写出端不需要新代码，逐字节金样检验。
6. 曲面、网格与光照另开评估。manim 的 `three_dimensions.py` 与 `utils/qhull.py` 可作对象模型参考，但凸包与光照会带来依赖与渲染模型变化，不进入第一阶段。

优先级评估：

- P3。改动触及语法、AST、编译管线与语言边界，成本最高，现有项目明确把三维列为不做，只有在出现必须由 `.hxs` 直接表达且调用方投影难以维护的图时才启动。
- 参考实现中 CeTZ 的 `projection.typ` 是可直接对照的矩阵与排序代码，TikZ 的 `3d`、`perspective` 库提供语义；manim 的三维场景与动画模型不适合照搬。
- 与其他方向相比，它不带来对现有文字、树、图表的复用收益，排在最后。

触发条件：出现必须由 `.hxs` 直接表达的三维立体图，且调用方投影后无法维护或坐标数量过多。验收包括深度排序、背面剔除、相机参数与二维输出金样。

### 8. 输入、复用与扩展接口

现状：语言只读 SVG 路径数据，不嵌外部图片，也没有 `pic` 或宏式的复用语法。wasm 已提供带受限 JSON 数据包的 `hxs_compile_with_data` 与 `hxs_compile_traced_with_data`，在线画廊与 `render.mjs --data` 都能编译带 TSV 表与变量的图（格式见 `docs/gallery/README.md`）。箭头、形状、记号与坐标算子都在固定表里，`KEY_NAMES` 与 `src/tips.rs` 等不允许用户扩展。

参考做法：

- TikZ 有 `svg.path` 读路径 `d`、`pics` 复用一段图、`\pgfdeclarearrow` 与 `\pgfdeclareshape` 声明新箭头与形状，见 `ref/pgf_3.1.12.tds/pgf/pgfmanual-en-library-svg-path.tex`、`pgfmanual-en-tikz-pics.tex`。
- CeTZ 有 `svg-path` 命令（`ref/cetz-0.5.3/src/draw/shapes.typ:2252`）、`register-mark`（`ref/cetz-0.5.3/src/draw/styling.typ:65`）与 `register-coordinate-resolver`（`ref/cetz-0.5.3/src/draw/util.typ:45-57`），在 Typst 里直接注册函数。
- manim 有 `ref/manim-0.22.1/manim/mobject/svg/svg_mobject.py` 读 SVG。

复用与扩展的实现步骤：

1. `pic` 一类可复用图块需要参数与作用域，TikZ 的 `pics` 本质是 TeX 宏，CeTZ 复用靠 Typst 函数；HelixLang 没有运行期与函数，若未来要做，只考虑无函数、无递归的数据级命名块，并在规范里先定展开与作用域规则，当前不做。
2. 自定义形状、记号与坐标解析器在 TikZ 是 `\pgfdeclare...`，在 CeTZ 是 `register-mark`、`register-coordinate-resolver` 这类运行时注册。HelixLang 的固定表支撑“语法不认识就报错”与确定性输出；没有外部嵌入方的明确需求，不开放，先保持封闭。

优先级评估：

- 复用与扩展属于 P3，其中 `pic` 与开放注册表都与语言定位冲突，除非有明确嵌入方需求，不启动。

触发条件：真实案例要求复用小图块或自定义记号。验收时核对作用域、扩展表与诊断。

## 不纳入近期计划

- 动画与时间轴。manim 的场景、动画与视频编码，TikZ 的 animations 库，CeTZ 的交互都依赖运行期或时间模型。HelixLang 的输出是一幅静态图的 IR，没有运行期；做动画会改变输出模型与语言定位，不放进现有路线。
- 通用自动布局。TikZ 的 graphdrawing（Lua，三万多行）、mindmap、automata、circuits 等属于程序式布局。现有定位是坐标由调用方或文件决定，树布局只作为 `tree` 这一类显式数据的专有算法；通用图布局不做。
- 完整 TikZ 兼容与 TeX 宏。`HELIXLANG.md` §1 与 §2.7 已定；参考项目只用来核对语义与取舍，不新增 TeX 解析或宏展开。
- 通用插件与库加载。固定键表、固定调色板与固定箭头表让诊断能报最近键名、输出能逐字节比对。若开放扩展，需要先定一套声明式接口与兼容规则，不在近期。
- 内置图片与完整 SVG 渲染。风格、渐变、文字仍由本语言的图元表达；外来 SVG 只考虑路径子集，外部图片与 `<use>` 不带入。
- 表达式的运行时求值。`let`、`$( … )`、`$变量` 与 `each` 在解析前折完，语言不引入条件、循环或函数；数据图表方向只收数据驱动的曲线，不先做函数表达式采样。

## 建议顺序

| 优先级 | 方向与子项 | 进入条件 | 第一批交付 |
| --- | --- | --- | --- |
| P1 | 第 1 节的弹簧装饰 | 图稿需要带回弯的弹簧 | 对照 CeTZ 与 PGF，验证单圈和多圈几何 |
| P2 | 第 2 节的多行混排 | 一张图需要把多行文字与公式放在同一盒内 | 复用 `row` 测量，核对基线、行距与旋转中心 |
| P3 | 第 2、3 节的节点与树 | 图稿需要表格、时间标定、折叠或逐枝样式 | 选一张图，先核对现有节点盒与树布局能表达的部分 |
| P3 | 第 5 节的区域布尔 | 图稿需要生成新的并集、交集或差集边界 | 比较外部预处理与 CeTZ 的依赖方案，获准后再引入依赖 |
| P3 | 第 6 节的字体裁剪与 PDF 标签 | 调用方需要 Rust 一步裁剪，或有明确归档要求 | 分别评估保留 `cmap` 的裁剪方案与 PDF 结构树 |
| P3 | 第 8 节的图块与扩展 | 嵌入方有明确复用或注册需求 | 先核对作用域、确定性输出和诊断规则 |
| P3 | 第 7 节的 3D 投影 | 调用方预投影已难以维护，必须在 `.hxs` 表达三维图 | 对照 CeTZ 验证正交与透视投影、深度排序和背面剔除 |

这份文件里的候选能力不构成实施承诺。触发条件满足时，从对应条目开始写一条实现计划，先补规范、测试与真实图，再改代码；落地后把结果写进 `HELIXLANG.md`、`DESIGN.md` 与专题页，并从本文删掉对应条目。

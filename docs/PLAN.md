# 下一步计划

> 本文记录 0.3.1 之后的方向与顺序，不承诺版本号或排期。语法与语义以 `HELIXLANG.md` 为准，能力的取舍按 `DESIGN.md` 的判据。参考项目固定在 `ref/`：TikZ/PGF 3.1.12、CeTZ 0.5.3、forest 2.1.5、manim 0.22.1。除收尾项以外，每项能力都要由真实图稿或调用案例触发，一次只做一项。
>
> 实施状态（本轮）：近期收尾第 1 项（嵌套裁切来源映射、画廊全卡联动、文档与 skill 同步）、第 2 项（文档与元数据漂移）、第 3 项（wasm 数据接口与 JSON 数据包）与中长期第 1 节的通用记号（步骤 1–5，不含重复装饰与文字沿路径）已落地；其余方向仍待真实图稿触发。

## 现状

当前版本 0.3.1，工作区干净。`cargo fmt --check` 与 `cargo clippy --all-targets` 通过，`cargo test` 的 88 个 suite、1564 条测试全部通过，Python 工具测试 11 条通过，`docs/gallery/tools/gallery.py --check` 通过。`skills/helixlang/maintain/extract.py --check` 报告一个文件漂移。

主链路保持不变：`.hxs` 经 `vars` 展开、`parse` 成 `Stmt`、`compile` 成扁平 IR，再由 `svg` 与 `pdf` 两个写出端输出；HTML 是 SVG 的页面外壳。公开 API 在 0.3.1 多了一组源码位置接口：`compile_with_source_map`、`SourceMappedFigure`、`SourceOrigin` 与 `svg::to_svg_with_source_map`，供在线画廊的源码联动使用。

0.3.1 的源码联动仍是试点。编译器与 wasm 接口已经支持任意源文件的来源追踪，画廊只在 `coordinates-01` 一张卡上显示“源码联动”按钮；裁切容器内部仍只有一个来源行。其余语言能力处在维护状态，`HELIXLANG.md` §9 与 `design/06-reference-and-open.md` 的“还没有的”都写着触发条件，没有已确认的待办。

## 近期收尾

### 1. 源码联动

现状与代码对应如下。

- 编译器在 `src/compile/mod.rs:98-108` 的 `compile_with_source_map` 里为顶层 IR 图元记录 `(line, each_copy)`。`SourceOrigin` 与 `Figure.items` 同长度，`src/svg.rs:55-63` 的 `to_svg_with_source_map` 只在顶层图元外多写一层 `<g data-hxs-line …>`。
- 顶层 `clip` 在 `src/compile/mod.rs:1121-1134` 收束时先把 `item_sources` 截到 `at`，再把整个 `Item::Clip` 记成 `clip` 语句的行；`group clip=` 在 `src/compile/mod.rs:1219-1245` 做同一件事。裁切内的所有图元因此指向同一行。
- 画廊在 `docs/gallery/app.js:21` 写死 `TRACE_PILOT_ID = "coordinates-01"`，并在 `docs/gallery/app.js:253-255` 只为这张卡生成按钮。
- 这套 API 还没写进 `README.md` 的库接口一节。`README.md:394-401` 仍称 `compile`、`compile_with`、`compile_with_font` 是完整的梯子；`HELIXLANG.md` 也没有出现这组名字。

下一步按三件做完：

1. 让来源映射能表达裁切内部的图元。可选做法是把 `SourceOrigin` 改成带子项列表的结构，或在 `Item::Clip` 上另存子项来源；同时修改 `close_clips` 与 `group clip=` 的 `item_sources` 处理，让子项各自保留语句行，SVG 写出端把属性写到对应层。金样与普通 `to_svg` 的输出字节不变，只有 traced 输出变化。
2. 在 `tests/source_map.rs` 增加顶层 `clip`、`group clip=`、嵌套 `clip` 与阴影的用例，确认每层的来源行与 `each` 副本都能对上。
3. 移除画廊的试点限制，让任意卡片可以按需编译并缓存追踪 SVG；含裁切、阴影、`each` 的卡片逐个核对。之后在同一提交重建 `docs/gallery/hxswasm.wasm` 与 `skills/helixlang/bin/hxswasm.wasm`，跑 `node skills/helixlang/maintain/verify_golden.mjs` 与 `node skills/helixlang/tools/selftest.mjs`。

同时补齐文档：`README.md` 的库接口一节写清源码追踪的入口与额外开销，`docs/gallery/README.md` 更新试点的结果，`HELIXLANG.md` §3 或 §5 引用这组公开接口。

验收角度看三处：`tests/source_map.rs` 的全量通过；画廊里任意含裁切卡片点击图元与源码行可以互相定位；普通编译的 SVG 与现有金样逐字节相同。

### 2. 发布留下的文档与元数据漂移

这些是一批独立的小修，可以合成一个 `chore:` 提交。

| 位置 | 现状 | 修改 |
| --- | --- | --- |
| `skills/helixlang/templates/index.json:3` | `source_repo` 仍是 `v0.3.0`，`extract.py --check` 报漂移 | 从仓库根目录重跑 `python skills/helixlang/maintain/extract.py` |
| `docs/COMPATIBILITY.md:7` | 写“当前 crate 版本是 `0.3.0`” | 改成 `0.3.1`，以后发版同批改 |
| `docs/DESIGN.md:95` | 写 `shapes.rs` 1,862 行 | 实测 1,855 行，按当前文件重数 |
| `docs/design/14-pdf.md:213`、`:222` | 说 PDF 写出错误与缺字错误是中文 | `src/pdf.rs` 的用户可见错误已是英文，与 `AGENTS.md` 一致，改这份设计记录 |

### 3. 已有窄缺口

下面几条在代码里有明确的限制分支，文档也承认，等真实图稿触发，不单独开工：

- `clip` 区域不能含圆弧，`src/compile/bounds.rs:484-488` 报“clip boundaries do not follow arcs yet”；`arc` 因此不能作裁切区域。
- `paths` 块不能写 `name=`，`src/compile/shapes.rs:1772` 给出原因；命名路径因此不能直接作裁切区域。
- `each` 不能写进 `group`，`src/vars.rs:393` 报错。
- `outersep=auto` 未实现，`src/compile/text.rs:157` 报错。
- 多行或多色文字不能旋转，`src/compile/shapes.rs:1290` 报错。
- 公式只收矩阵环境，`src/math.rs:173` 拒绝其他环境；`README.md` 与 `HELIXLANG.md` §2.5 记载同一范围。

## 中长期方向

下面的方向来自 `ref/` 四个参考项目里与 HelixLang 现有模型相容的部分。前提不变：图是数据不是程序；IR 保持扁平、y 向上；SVG、HTML、PDF 从同一份 IR 写出；不引入运行期求值。每条都写参考做法、实现步骤、优先级评估与触发条件，不写成同一批。

优先级分四档，只用于触发后的排序，不改变“一次只做一项”的约束：

- P0：当前已有明确缺口，无前置条件，改动局限，直接收尾（近期收尾各条）。
- P1：触发后最先做，改动局部，不新增依赖，能复用现有 IR 与写出端，参考实现有可以直接对照的算法或代码。
- P2：触发后做，需要跨模块改动、先定规范或改 IR，工作量与回归风险中等，通常可以拆出低风险的第一步。
- P3：长期或高成本，需要新依赖、改变语言模型，或等待罕见强需求。

每个方向下的子项可以分属不同档位。

### 1. 路径上的记号与装饰

现状：一条路径只有两端的箭头尖，形状表在 `src/tips.rs`，尖记在 `src/ir.rs` 的 `Tip` 里；单条路径另有 `wave=`、`zigzag`、`brace` 与 `pinedge={snake}` 几种具名写法。路径中间的记号只能手写 `point`、`text` 或 `math`，用 `(路径名, t)` 定位；通用装饰状态机没有，`design/06-reference-and-open.md` 的“还没有的”也记着目前缺一张“任意形状挂在路径上的表”。

参考做法：

- CeTZ 把 mark 做成可注册的形状，可以挂在路径两端，也可以给任意位置与多个记号；`ref/cetz-0.5.3/src/mark.typ` 处理位置、偏移、缩短路径与变换，`ref/cetz-0.5.3/docs/basics/marks.mdx:104-147` 列出了 `pos`、`offset`、`shorten-to` 等参数。
- CeTZ 的 decorations 库把路径上的重复图案做成参数表：`ref/cetz-0.5.3/src/lib/decorations/path.typ` 有 zigzag、wave、coil、square，支持段数或段长、振幅函数或数组、起止比例、剩余段画线或留空。
- TikZ 有 `decorations.markings` 与 `text along path`，`ref/pgf_3.1.12.tds/pgf/pgfmanual-en-library-decorations.tex:641` 与 `:1362` 是这两处；实现是沿路径走的状态机，`ref/pgf_3.1.12.tds/tex/generic/pgf/modules/pgfmoduledecorations.code.tex:34`。

实现步骤：

1. 先写规范。在 `HELIXLANG.md` 定下通用记号的键与 IR 边界：位置用弧长或弧长比例，锚点用 `tip`、`base`、`center`，支持反向、翻转、倾斜、自身线宽与填充，以及路径按记号裁短。`arrow=` 与 `tips=` 继续走现有 `Style.heads` 路径，新记号另起键，避免一次重构 18 种尖与两端堆叠。
2. 抽出形状表。新建 `src/mark.rs`，或从 `src/tips.rs` 抽出共用的轮廓与锚点结构；每种记号保存局部坐标系里的轮廓命令与三个锚点，首批收入现有尖形状的等价轮廓以及圆、方块、短杠。`src/tips.rs` 的 `outline`、`placed`、`seats` 可作为坐标系与变换的对照，锚点变换参考 `ref/cetz-0.5.3/src/mark.typ:112-170`。
3. 补几何。`src/geom.rs` 已有 `length`、`at`、`sub_cubic`、`param_at`；新增按弧长截取 `[start, stop]` 的路径裁剪与沿路径取点、切向、法向的接口，处理闭合路径接缝、零长度和路径过短。路径缩短沿用编译期的箭头缩短入口，在把宿主路径送入 IR 前完成。
4. 接入编译。路径类语句（`line`、`curve`、`spline`、`bend`、`parabola`、`arc`）增加记号键，在 `src/compile/shapes.rs` 或新模块中计算位置并生成普通 `Item::Path`、`Item::Line` 或点标记，样式写在图元自己的 `Style` 上。这样 SVG 与 PDF 写出端不用加分支，`bounds` 自动把记号轮廓算进去，源码行沿用宿主语句。`paths` 多子路径先按子路径分别定位，不能统一时给明确诊断。
5. 测试与文档。新增 `tests/marks.rs`，覆盖直线、三次曲线、圆弧、闭合路径、极短路径、锚点、反向、多个记号与缩短；既有 `tests/tips.rs`、`tests/arrow.rs` 与金样保持不变；更新 `HELIXLANG.md` 键表与 `docs/topics` 的一页。
6. 第二步做重复装饰。`src/geom.rs` 增加按段沿路径取样与法向偏移；编译期接 `decorate=` 一类键，参数只收数与数组，不收函数（语言没有运行期）；支持 `segments`、`segment-length`、`start`、`stop` 与 `rest`，段数与起止换算参考 `ref/cetz-0.5.3/src/lib/decorations/path.typ:73-121`，逐段取样参考 `:178-200`。先实现真实图需要的 zigzag 与 wave，coil 与 square 随后按需补。
7. 文字沿路径放到第 2 节的内容模型之后。

优先级评估：

- 通用记号属于 P1。改动只涉及新模块、`geom` 与编译期展开，IR 与两个写出端不动，没有新依赖；参考 CeTZ 的锚点与变换实现可以直接对照，旧箭头回归面被隔开。
- 重复装饰属于 P2。它复用第一步的路径裁剪与取样，成本中等，触发频率低于带中间记号的路径，与通用记号分两次提交。
- 文字沿路径属于 P3，前置条件尚未满足。

触发条件：真实图里出现沿同一条路径重复的标记、多条带中间符号的曲线，或需要把一条曲线截到某个符号处。验收包括记号在直线、曲线、折线与闭合路径上的位置和朝向，SVG 与 PDF 的一致性，以及 `arrow=` 既有金样不变。

### 2. 内容与节点模型

现状：文字与公式是分开的语句，`row` 把同一行里几段文字与 `math "…"` 并排，但整行只有一个字号与默认颜色，不能旋转，也不能逐段设字号；多行或多色文字旋转会被 `src/compile/shapes.rs:1290` 拒绝；形状靠 `text=`、`textwidth=`、`size=`、`fit` 拼出盒子。语言没有通用“内容”对象，也就没有通用节点内容、表格或多部分节点。`HELIXLANG.md` §9 已把 `row` 的逐段键与转过的行列成待定项。

参考做法：

- CeTZ 的 `content` 把任意 Typst 内容当作可测量对象，`ref/cetz-0.5.3/src/draw/shapes.typ:1223` 一带有内容元素与 `std.measure`，内容可以作为形状、锚点、边框和布局的输入。
- TikZ 的 node 是排好的 TeX 盒子，宽高直接取 `\wd`、`\ht`、`\dp`，见 `ref/pgf_3.1.12.tds/tex/generic/pgf/modules/pgfmoduleshapes.code.tex:851-854`。
- forest 把节点内容与节点尺寸交给打包算法，`ref/forest-runtime_v2.1.5/forest.sty:3860-3935` 的 `calign`、`fit`、`parent anchor`、`child anchor`、`s sep` 等键围绕节点盒子工作；`ref/forest-runtime_v2.1.5/forest-lib-linguistics.sty` 是在同一套节点上做语言学标注。
- manim 用 `VGroup`、`Matrix`、`Table` 组织可测量对象，`ref/manim-0.22.1/manim/mobject/matrix.py`、`table.py` 是同一思路的程序版。

实现步骤：

1. 先定内容模型。把内容收敛成编译期的测量结构：一个块由若干行组成，一行由若干片组成，片可以是文字（可带自己的字号、颜色、字面与裁剪）、公式或嵌套片；测量结果包含宽、上高下深与基线。IR 仍保持扁平，不新增公开的 Group 图元，最终降为 `Item::Text` 与 `Item::Math`。若允许公式旋转，需要给 `Item::Math` 增加旋转字段，SVG 与 PDF 同批支持旋转公式。
2. 统一测量。把 `src/compile/shapes.rs` 的 `emit_text`、`emit_math`、`emit_row` 与 `src/compile/text.rs` 的行宽、`line_widths`、`turned_text`、`half_ex` 收敛到新模块；字宽继续用 `src/font.rs` 的 `Face::width`、`ascent`、`descent` 与 `src/math.rs` 的 `MathBox`。现有整像素取整、逐 run 去掉边缘空格、基线规则保持不变，否则既有图会移动。
3. 等价改造。先让 `text`、`math`、`row`、形状里的 `text=`/`math=` 与 `label` 通过同一套内容测量，输出与现有金样逐字节相同。这一步不改语法，作为后续改动前的回归基线。现有 `turned_text` 已经按共享中心旋转多段文字，但 `src/compile/shapes.rs:1285-1292` 仍拒绝多行或多色旋转，统一模型后再放开。
4. 扩语法。`row` 的每个片增加自己的键；`text` 支持行内公式或由新的内容语句表达混排；整块内容的旋转围绕块中心计算，每个文字 run 或公式位置按块中心旋转后交给写出端。先改 `HELIXLANG.md` 的片边界、间距、基线继承与诊断口径，再改 `src/parse.rs`、`src/ast.rs` 与编译。
5. 写出端。SVG 与 PDF 同时支持公式旋转与多片块；公式的 SVG 仍由 ratex 出片段，PDF 的旋转矩阵与字形原点按 `Item::Math` 的新字段计算。测试覆盖行内混排、逐片字号、旋转多行、旋转公式与两个写出端一致。
6. 表格与通用节点放在内容稳定之后。表格参考 manim 的 `ref/manim-0.22.1/manim/mobject/table.py` 与 `matrix.py`，输出仍降为路径与内容块；节点盒子先服务第 3 节的树与第 4 节的图例。

优先级评估：

- 内部统一测量属于 P2，风险可控，先把现有行为固定下来。
- 行内混排、逐片键与旋转多行属于 P2，触发后必须做，但改 IR、编译与两个写出端，回归面覆盖所有文字与公式图，宜等真实图稿出现再启动。
- 表格与通用多段节点属于 P3，依赖内容模型稳定，并与树、图表重叠，先不单独做。
- 参考实现只有模型可借，没有可移植代码；工作量主要在测量与两端一致性，不在算法。

触发条件：真实图里出现一行内混合文字与公式、表格、不同字号的行内片段，或者需要旋转多行文字。验收面是测量值、换行点、基线与两个写出端一致，现有教程与专题图逐字节不变。

### 3. 树与层级数据的布局和标注

现状：`tree` 解析 Newick 并固定布局，代码在 `src/newick.rs` 与 `src/tree.rs`，测试在 `tests/tree.rs`。树的节点不进形状表，不能作为坐标端点或 `fit` 成员；`HELIXLANG.md` §9 还列着 tidy-tree 与 chronogram 两种 `mode` 没有做。`design/06-reference-and-open.md` 的“还没有的”把“树把自己的节点交出来”列成等触发项。

参考做法：

- forest 以节点盒子为单位做打包与对齐，`parent anchor` 与 `child anchor` 决定边落在哪个位置，`calign` 处理父节点与子树的居中关系，`s sep`、`l sep`、`fit` 与 `edge path` 控制间距和边；`ref/forest-runtime_v2.1.5/forest.sty:3860-3935` 是这些键的声明。`forest-lib-linguistics.sty` 与 `forest-lib-edges.sty` 在节点上做语言学标注与边装饰。
- CeTZ 的树布局在 Rust 的 `cetz-core` 里算，`ref/cetz-0.5.3/src/lib/tree.typ` 把节点尺寸送进 `cetz-core/src/layout.rs`，支持不同大小的节点，并给每个节点生成可查询的 anchor，例如 `0-1`。
- TikZ 的 `trees`、`mindmap` 与 `graphdrawing` 分属手工、极坐标摆放与 Lua 自动布局，`ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tikz-trees.tex` 等手册文件与 `ref/pgf_3.1.12.tds/tex/generic/pgf/graphdrawing/` 是三个不同层次。

实现步骤：

1. 先定节点命名与查询方式。`src/compile/mod.rs` 的名字表分 `Place::Point` 与 `Place::Shape`，并有一次 collect pass 与 group 探测；`tree` 目前直接产出 `Line` 与 `Text`，没有可查询对象。规范要先决定节点名字的生成规则：Newick 自带标签可能重复或为空，可像 CeTZ 的 `0-1` 那样按父子序号给每个节点生成路径名，再与标签名字对照，并与现有名字冲突时给出诊断。
2. 改布局接口。把 `src/tree.rs::draw` 拆成布局与绘制两段，布局返回每个节点的坐标、盒子与父子关系，绘制再产出连线与标签。`src/compile/shapes.rs:1667-1750` 的 `emit_tree` 在编译期拿到节点表后，把节点登记为 `Place::Shape`（用于 `(节点)` 端点、`fit` 与检索）并沿用 `Xf` 做平移与旋转；现有 `phylogram` 与 `cladogram` 的输出保持逐字节不变。
3. 移植可变尺寸布局。`ref/cetz-0.5.3/cetz-core/src/layout.rs` 是自包含的 Rust 实现，采用 van der Ploeg（2014）的 non-layered tidy tree 线性算法，输入节点宽高与父子关系，维护左右轮廓、thread、prelim 与 modifier；文件约 448 行，除了与外部传参的 serde 编码外可直接改写成普通结构。先以现有标签宽度为节点宽高，新增 `mode=tidy`，与 `phylogram`、`cladogram` 分开；节点尺寸来自第 2 节内容盒子是后续增强。
4. 模式与标注。`tidy` 稳定后按真实案例增加 `chronogram`、折叠、支持度位置、边样式与节点框。forest 的 `calign`、`fit`、`parent anchor`、`child anchor`、`s sep`、`l sep`、`edge path`（`ref/forest-runtime_v2.1.5/forest.sty:3860-3935`）是对照键表，只实现 HelixLang 键表里说得清的语义，不引入 forest 的宏与选择器。
5. 测试与文档。`tests/tree.rs` 增加不等宽、不等高节点与节点坐标查询；现有树金样不变；更新 `HELIXLANG.md` §9 的待定项与专题页。

优先级评估：

- 节点进名字表属于 P2。工作量在命名规则、名字表与 collect pass 的两次布局，回归面限于 `tree` 与新名字；命名规则需要一次明确决定。
- `mode=tidy` 属于 P2。参考实现是可直接读的 Rust 代码，无新依赖；难点在把 tidy 的节点盒子模型与现有按枝长缩放横坐标的 `phylogram` 分开，并保持旧模式不变。
- 折叠、支持度位置、边样式与 `chronogram` 属于 P3，等真实图出现再逐项加。
- 相比其他方向，这条有最直接的 Rust 参考实现，适合在记号之后、需要可变节点尺寸的图出现时启动。

触发条件：真实系统发育图或语言学树需要指向单个节点、在每个节点上挂文字或框，或节点的尺寸不一致。验收包括名字的唯一性与冲突诊断、布局随节点尺寸变化的几何测试、SVG 与 PDF 两端。

### 4. 数据图表与坐标系统

现状：数据入口是 `hxs --data` 把 TSV 读成 `$表名`，`points()` 取点列，`grid` 画网格，`tree` 画树；`src/table.rs` 与 `vars` 负责读表与折值。没有坐标轴、刻度、图例、误差线或函数曲线对象，`plot` 按 `HELIXLANG.md` §2.7 明确不做。

参考做法：

- TikZ 的 datavisualization 把数据、坐标轴、刻度与样式分开描述，`ref/pgf_3.1.12.tds/pgf/pgfmanual-en-dv-main.tex:11` 是总入口，`pgfmanual-en-dv-axes.tex`、`pgfmanual-en-dv-visualizers.tex` 等是各部分；`plot` 与 `plotmarks` 负责函数与散点标记，`pgfmanual-en-tikz-plots.tex` 与 `tikzlibraryplotmarks.code.tex` 是源码入口。
- manim 的坐标系统是 `ref/manim-0.22.1/manim/mobject/graphing/coordinate_systems.py` 里的 `Axes`、`NumberPlane`、`PolarPlane`、`ComplexPlane`，函数曲线在 `functions.py` 的 `ParametricFunction`、`ImplicitFunction`，数轴在 `number_line.py`。
- CeTZ 在 0.3.0 把 plot 库移出核心，改由包外提供，`ref/cetz-0.5.3/CHANGES.md:149-150`、`:184-185` 有记录。这个取舍与 HelixLang 的“数据在调用方”一致。

实现步骤：

1. 先定语法与数据映射。现有数据入口是 `hxs --data` 把 TSV 读成 `$表名` 的 `Var::Records`，`points($表, x, y)` 产出单条折线，但调用方没有把数值列映射到画面坐标的函数；图表语句要直接收数据列与轴名，不能只画空轴让 `.hxs` 自己算。先写 `HELIXLANG.md` 草案，范围限定线性轴、折线、散点、误差线与图例，不含表达式求值。
2. 刻度算法。新建 `src/compile/chart.rs` 或 `axes.rs`，实现 nice-number 刻度（1、2、5 乘 10 的幂）、步长或期望刻度数、主次刻度、标签格式（小数位、科学计数法、前后缀），处理负值、零跨度、单点、非有限值与空表，并先写固定边界的单元测试。TikZ datavisualization 的 `pgfmanual-en-dv-axes.tex` 与 manim 的 `ref/manim-0.22.1/manim/mobject/graphing/number_line.py` 可作语义对照。
3. 映射与图元。给定画面里的矩形框，复用 `src/compile/grid.rs` 的局部坐标与 `Xf` 思路做局部到世界的变换；数据列在编译期映射成点列，输出 `Line`、`Rect`、`Path`、`Text`、`Math` 现有图元。轴、刻度、网格线与标签都走现有样式与字体测量，`bounds` 自动计算，不新增 IR 变体。
4. 系列与图例。系列保存值列、轴引用与样式，散点标记复用第 1 节的记号形状表，误差线由线与端帽组成；图例用第 2 节的内容盒子测量排布。数据缺失、列不存在、列长不一致给带行列的诊断。
5. 函数与参数曲线。只收调用方给出的采样列或点列；表达式的运行期求值仍不做，是否提供离线采样工具单独决定。
6. 测试与文档。新增 `tests/chart.rs` 覆盖刻度、映射、负值、非均匀间隔、单点、空表与行列错误；`docs/topics` 加一页随 TSV 变化的图，需要新教程时按三件套同批加。

优先级评估：

- P2。新语句独立于现有语法，回归面小；没有新依赖；刻度与映射需要自己实现，参考项目只有语义与 API 可借，没有可直接移植的 Rust 代码。
- 语法与值映射是主要设计成本，宜先在规范中定清 `chart`、`axes`、`series` 的形状，再拆成“轴刻度”与“系列图例”两步。
- 对技术图用户价值直接，触发后可以排在第 1、2 节之后。

触发条件：真实的技术图需要统一的坐标轴、刻度或图例，而且现在每次手写 `line` 与 `text` 的重复已经影响阅读。验收包括刻度定位、标签避让、SVG 与 PDF 输出，以及换一份 TSV 后图随数据变化。

### 5. 区域运算与曲线求交

现状：`meet` 只做圆与圆、圆与线、线与线，直线只按画出的那一段算，`src/compile/stroke.rs` 里有条目；三次曲线之间的交点按 `design/06-reference-and-open.md` 的说法还只能采样。裁切区域有两条几何限制：含圆弧的路径在 `src/compile/bounds.rs:484-488` 被拒，转过非直角倍数的椭圆在 `src/compile/bounds.rs:432-444` 被拒。

参考做法：

- CeTZ 提供四种区域布尔运算，`ref/cetz-0.5.3/src/draw/boolean.typ:10-16` 列出 `union`、`intersection`、`difference`、`xor`；实现放在 Rust 的 `cetz-core/src/path/boolean/` 与 `path/clip/`，依赖 `kurbo` 0.13 与 `linesweeper` 0.3，见 `ref/cetz-0.5.3/cetz-core/Cargo.toml`。每个操作数有自己的填充规则，输入子路径必须闭合。
- manim 用 Python 的 `pathops` 把 Skia 路径转进来做四种布尔，`ref/manim-0.22.1/manim/mobject/geometry/boolean_ops.py:1-20`。
- 曲线求交方面，CeTZ 的 `ref/cetz-0.5.3/src/intersection.typ` 有直线与三次贝塞尔，内部转到 `src/bezier.typ` 做数值求根。

实现步骤：

1. 先补裁切窄缺口。`src/compile/bounds.rs` 的 `region_of_path` 在遇到 `geom::Seg::Arc` 时直接拒绝，而 `src/geom.rs:787` 已有 `arc_cubics` 能把圆弧转成三次段；把裁切区域里的圆弧展开成 `Seg::Curve` 即可去掉限制。`region_of_shape` 里的旋转椭圆（`src/compile/bounds.rs:432-444`）同样可以改成由四段三次曲线组成的闭合路径。两部分都只动 `bounds.rs` 与裁切测试，SVG 与 PDF 的 clip path 已经接受三次段。
2. 曲线求交。`src/compile/stroke.rs` 的 `meet_at` 目前在 `:597-610` 明确拒绝含曲线的路径，先改 `src/geom.rs` 增加三次与直线、三次与三次的求交函数，再让 `meet` 接受曲线。算法用 f64 做三次贝塞尔细分或裁剪求根，返回参数与点，固定容差并用导数极值分段隔离；共线重叠、相切、端点重合与自交给明确诊断或去重。保留现有 `MAX_MEET_SEGMENT_PAIRS` 上限，参考 `ref/cetz-0.5.3/src/intersection.typ` 与 `src/bezier.typ` 的接口形态。
3. 区域布尔先做依赖决策。`cetz-core` 的路径模块约 2,700 行，其中 `path/clip/line.rs` 1,695 行，依赖 `kurbo` 0.13 与 `linesweeper` 0.3；把整段移植进来不现实，且违反不新增依赖的默认规则。先写一份依赖说明，比较引入这两个 crate 与只做外部预处理，得到同意才动 `Cargo.toml`。
4. 接入布尔运算。依赖获准后新增几何模块，把命名的闭合路径与填充规则转换成布尔引擎的输入，执行 `union`、`intersection`、`difference`、`xor`，再转回 `Item::Path` 与填充规则。开放路径、自交、空结果、退化边都要有诊断；多操作数的填充规则按 CeTZ `boolean.typ:10-16` 的口径逐操作数保存。
5. 语法与输出。先定操作数来源（现有命名形状还是 `paths` 路径）与语句形状；结果继续是普通路径图元，SVG 与 PDF 用同一填充规则写出。
6. 测试与文档。新增 `tests/boolean.rs` 或扩展 `tests/meet.rs`、`tests/clip.rs`，覆盖共线、重合、相切、零面积、洞与填充规则；`HELIXLANG.md` 与 `06-reference-and-open.md` 的待定项同批改。

优先级评估：

- 裁切圆弧与旋转椭圆属于 P2，改动局限、无新依赖，可在任意一次相关触发时先做。
- 曲线求交属于 P2，几何算法独立，无新依赖，参考实现可以说明求根与容差；触发频率低于记号与内容。
- 区域布尔属于 P3，需要新依赖或重写几何内核，成本与风险都高，只在真实图需要挖空、并集且同意依赖时启动。

触发条件：真实图需要挖空、并集、交集区域，或需要精确的曲线交点；单项触发时可以先做裁切补齐与曲线求交，不必等布尔。验收包括退化情形（共线、重合、相切、零面积）、容差下的点数与顺序、两个写出端。

### 6. 输出自包含与归档

现状：SVG 里的普通文字仍是 `<text>`，显示依赖查看端字体；PDF 已经把字体按页子集嵌入并带 `/ToUnicode`，见 `src/pdf.rs` 与 `docs/design/14-pdf.md`。PNG 不在 crate 内，由 `tools/svg2png.py` 调浏览器或 resvg 生成；PDF 由 `tools/svg2pdf.py` 与 `hxs --pdf` 两条路生成。

参考做法：

- TikZ/PGF 把不同驱动隔在 system 层，`ref/pgf_3.1.12.tds/tex/generic/pgf/systemlayer/` 下有 pdftex、dvips、dvisvgm 等驱动，文字与字体由 TeX 引擎输出。
- CeTZ 不加自己的导出器，`ref/cetz-0.5.3/src/canvas.typ:147-204` 把可绘制对象转成 Typst 元素，最终文件由 Typst 编译器导出。
- manim 通过 Cairo 或 OpenGL 渲染器出帧，再由编码器合成视频；这条与静态矢量图不同。

实现步骤：

1. 先定输出契约。默认 SVG 继续写 `<text>`，给库与命令行增加可选模式（例如 `SvgOptions { outline_text: true }` 与 `hxs --svg-outline`）；HTML 外壳沿用同一开关，PDF 本来已嵌入子集。更新 README 与 `COMPATIBILITY.md`，说明默认输出不变、轮廓模式不依赖系统字体，缺字时报错而不是回退。
2. 字形轮廓模块。新建 `src/outline.rs`，用已依赖的 `ttf-parser` 的轮廓接口（`OutlineBuilder` 与 `outline_glyph`）从 `Font` 的字节取出字形命令，按 `Face` 与 `Cut` 选字体，按 `unitsPerEm` 与字号缩放，处理 move、line、quad、cubic、close 与 y 轴翻转；字形前进宽度继续用 `font.rs` 的测量，保持与现有布局的整像素取整一致。缺字诊断沿用 `src/pdf.rs:326-330` 的口径。
3. 接入 SVG 写出端。在 `src/svg.rs` 的文字分支按开关把 run 转成路径，处理旋转、多色行的 `text_length` 前进与 `turned_text` 的局部偏移；公式已经由 ratex 输出路径（`Cargo.toml` 的 `ratex-svg` 带 `embed-fonts`），不需要改。新增轮廓模式的 SVG 金样与逐字位置测试，核对同一文字的 SVG 轮廓与 PDF 字形位置。
4. PDF 文档信息。`pdf-writer` 可以写 Info 字典，标题、作者、主题这类元数据成本低；带标签的无障碍 PDF 需要结构树与标记内容，成本大，另立一项，不与本方向捆绑。
5. 多页与页面组织仍不在这层：一张图一个输出文件。

优先级评估：

- SVG 文字轮廓属于 P2。改动集中在新增轮廓模块与 SVG 可选分支，默认路径不变，无新依赖；参考项目只提供驱动分层与导出器的做法（PGF `systemlayer/`、CeTZ 交给 Typst），轮廓提取需要自己写。触发条件明确，出版或归档需求出现时可直接做。
- PDF 元数据属于 P3 的小项，带标签的 PDF 属于 P3 大项，二者分开评估：元数据可以顺手做，无障碍标签只在明确归档要求下启动。

触发条件：出版、归档或跨机器像素比对要求 SVG 不依赖系统字体。验收包括同一台与另一台机器上的字体回退、字节稳定、文件大小与 PDF 字形嵌入结果一致。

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

现状：语言不读 SVG、不嵌外部图片，也没有 `pic` 或宏式的复用语法；`HELIXLANG.md` §9 把 SVG 读入端列成等真实外来 SVG 的待定项。wasm 入口固定传 `Vars::new()`，见 `skills/helixlang/maintain/wasm/src/lib.rs`，因此 `--data` 与调用方变量的图不能在在线画廊编译，`docs/gallery/README.md:135-137` 已说明这一点。箭头、形状、记号与坐标算子都在固定表里，`KEY_NAMES` 与 `src/tips.rs` 等不允许用户扩展。

参考做法：

- TikZ 有 `svg.path` 读路径 `d`、`pics` 复用一段图、`\pgfdeclarearrow` 与 `\pgfdeclareshape` 声明新箭头与形状，见 `ref/pgf_3.1.12.tds/pgf/pgfmanual-en-library-svg-path.tex`、`pgfmanual-en-tikz-pics.tex`。
- CeTZ 有 `svg-path` 命令（`ref/cetz-0.5.3/src/draw/shapes.typ:2252`）、`register-mark`（`ref/cetz-0.5.3/src/draw/styling.typ:65`）与 `register-coordinate-resolver`（`ref/cetz-0.5.3/src/draw/util.typ:45-57`），在 Typst 里直接注册函数。
- manim 有 `ref/manim-0.22.1/manim/mobject/svg/svg_mobject.py` 读 SVG。

这条分三个层次，彼此不依赖。

在线与嵌入数据的实现步骤：

1. 定 ABI 与数据形状。保留现有 `hxs_compile` 与 `hxs_compile_traced` 不变，在 `skills/helixlang/maintain/wasm/src/lib.rs` 增加带数据入口（可另出 `hxs_compile_with_data` 与对应 traced 版本）。数据编码成受限 JSON 或 TSV 包；为了不再引入依赖，可在 wasm 入口写一个最小的 JSON 解析器，或定义简单的文本表格式。解析结果填成 `Vars` 已有的 `Var::Num`、`Var::Texts`、`Var::Points`、`Var::Records` 等变体。
2. 接入 JS 与画廊。`docs/gallery/app.js` 的编译调用把卡片自带的数据一并传入；`docs/gallery/tools/gallery.py` 从同 stem 的 `.tsv` 或卡片元数据取出数据；`docs/gallery/README.md:135-137` 去掉“不能放会被替换的数字”的限制，并写清数据格式。
3. 验证与同步。`node skills/helixlang/tools/selftest.mjs` 增加带 `$表` 的卡片；用同一份图与 TSV 比较 wasm 输出与本地 `hxs --data` 输出，要求 SVG 逐字节相同；重建两处 wasm 并跑 `verify_golden.mjs`。

SVG 路径子集的实现步骤：

1. 解析器。新建 `src/svg_path.rs`，用既有的 Chumsky 或手写词法、语法解析路径 `d` 的命令串；支持绝对与相对、隐式重复、`M` 后隐式 `L`、`Z` 闭合。CeTZ 的 `ref/cetz-0.5.3/src/draw/shapes.typ:2275` 只收 `M/L/H/V/C/Q/Z`，HelixLang 先对齐这组，再按真实输入补 `S/T` 的反射控制点与 `A` 的端点参数化，`A` 转成 `geom::arc_cubics` 的输出，`Q` 按 CeTZ `bezier.quadratic-to-cubic` 的公式转三次。
2. 语句与编译。先写规范决定表面语法（例如独立语句还是路径键）与 `name=`、变换、样式的套用规则；编译期把解析结果映射成 `Subpath`、`Seg`，输出现有 `Item::Path`，不读 SVG 的样式、文字、渐变与 `<use>`。语法不认识的命令、参数个数不对、非有限数字都按行列报错。
3. 测试与文档。新增 `tests/svg_path.rs`，覆盖全部命令、相对坐标、多子路径、平滑反射、弧的扫向与半径缩放、错误诊断；加一张真实路径叠加图；更新 `HELIXLANG.md` 与 `06-reference-and-open.md`。

复用与扩展的实现步骤：

1. `pic` 一类可复用图块需要参数与作用域，TikZ 的 `pics` 本质是 TeX 宏，CeTZ 复用靠 Typst 函数；HelixLang 没有运行期与函数，若未来要做，只考虑无函数、无递归的数据级命名块，并在规范里先定展开与作用域规则，当前不做。
2. 自定义形状、记号与坐标解析器在 TikZ 是 `\pgfdeclare...`，在 CeTZ 是 `register-mark`、`register-coordinate-resolver` 这类运行时注册。HelixLang 的固定表支撑“语法不认识就报错”与确定性输出；没有外部嵌入方的明确需求，不开放，先保持封闭。

优先级评估：

- 在线与嵌入数据属于 P1。改动局限在 wasm 入口、画廊脚本与测试，不需要改核心编译，直接补上当前已记录的在线限制，可以与近期收尾同批做。
- SVG 路径子集属于 P2。独立解析器加现有路径 IR，无新依赖，回归面在新增语句与诊断；触发条件是外部路径导入案例。
- 复用与扩展属于 P3，其中 `pic` 与开放注册表都与语言定位冲突，除非有明确嵌入方需求，不启动。

触发条件：在线画廊需要编译带 `$变量` 或 `--data` 的图；或真实案例要求把已有 SVG 路径、小图块或自定义记号带进来。验收面分别对应 wasm ABI 与画廊回归、SVG 路径解析测试、扩展表与诊断。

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
| P0 | 源码联动的裁切来源、画廊推广、文档与 skill 漂移 | 无，直接收尾 | `tests/source_map.rs` 新用例、画廊按钮全量、`extract.py` 重跑、README 与兼容文档 |
| P1 | 第 8 节：在线与嵌入数据接口 | 画廊或嵌入方需要编译带 `$表` 与变量的图，可与 P0 同批 | 新 wasm 导出、最小数据解析、画廊数据传递、wasm 与本地输出逐字节对照 |
| P1 | 第 1 节：路径通用记号 | 真实图出现路径中间记号、多个记号或按记号裁短 | `src/mark.rs` 形状与锚点、`geom` 裁剪与取样、编译期展开为现有图元、`tests/marks.rs` |
| P2 | 第 1 节：路径重复装饰 | 真实图需要沿路径重复图案 | 路径取样与装饰键、先做 zigzag 与 wave |
| P2 | 第 2 节：内容模型统一测量与混排 | 真实图需要行内混排、逐片键或旋转多行 | 统一测量模块、逐片键、旋转公式的两端支持，现有图逐字节不变 |
| P2 | 第 3 节：树节点与可变尺寸布局 | 真实树图需要节点坐标、标注或不等宽节点 | 节点进名字表、移植 `layout.rs` 的 `mode=tidy`，旧模式金样不变 |
| P2 | 第 4 节：数据图表与坐标轴 | 真实技术图需要统一坐标轴、刻度、图例或散点 | `chart`/`axes` 规范、刻度算法、系列映射、图例与误差线 |
| P2 | 第 5 节：裁切圆弧/旋转椭圆与曲线求交 | 真实图需要弧作裁切区域或精确曲线交点 | `bounds.rs` 圆弧展开与旋转椭圆路径、三次求交与退化诊断 |
| P2 | 第 6 节：SVG 文字轮廓模式 | 出版或归档要求 SVG 不依赖系统字体 | `src/outline.rs`、可选 SVG 轮廓开关、跨字体与跨端测试 |
| P2 | 第 8 节：SVG 路径子集读入 | 真实案例要带入外部 SVG 路径 | `src/svg_path.rs` 解析器与语句、错误诊断 |
| P3 | 第 5 节：区域布尔 | 真实图需要挖空、并集区域且同意引入依赖 | 先写依赖说明，再接入 `kurbo`/`linesweeper` 或明确不做 |
| P3 | 第 7 节：3D 投影层 | 出现必须由 `.hxs` 直接表达的三维图 | 先写规范、`src/project.rs` 正交/透视投影、`tests/projection.rs` |
| P3 | 第 2、3、4、6、8 节的其余子项 | 各自触发并满足前置条件 | 表格与通用节点、`chronogram`/折叠、PDF 标签、`pic` 与扩展注册、文字沿路径 |

这份文件里的候选能力不构成实施承诺。触发条件满足时，从对应条目开始写一条实现计划，先补规范、测试与真实图，再改代码；落地后把结果写进 `HELIXLANG.md`、`DESIGN.md` 与专题页，并从本文删掉对应条目。

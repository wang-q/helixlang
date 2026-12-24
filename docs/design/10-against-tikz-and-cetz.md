# 与 TikZ、CeTZ 的逐项对照

这份对照记录 HelixLang 0.2.0 时的能力与代码量，文件路径和行号供回查。
当前语法见 [语言规范](../HELIXLANG.md)。后续增加的矩阵排版、沿路径逐字排版与图表分别见
§2.5、§2.3 与 §2.13。三维投影、图块复用与区域布尔见[设计笔记](15-projection.md)。

三边的版本：TikZ/PGF 3.1.12（`ref/pgf_3.1.12.tds`）、CeTZ 0.5.3（`ref/cetz-0.5.3`）、这里
0.2.0（当时的 `Cargo.toml`）。三边要的东西不同：TikZ 是 TeX 上的一套宏，写图就是写一段被 TeX 解释的
路径语言；CeTZ 是 Typst 的函数库，写图是写一串函数调用，返回值交给 `canvas`；这里是自己的
`.hxs` 语法，解析成 IR，再由 SVG、HTML 与 PDF 写出端输出。

引用口径：PGF 源码省去 `ref/pgf_3.1.12.tds/tex/generic/pgf/`，手册源码省去
`ref/pgf_3.1.12.tds/pgf/`；CeTZ 的路径写全。

## 1. 功能：三列

每格写「有没有、以什么形态有、证据在哪一行」。「部分」指只在窄的范围内有，后一格写范围。

### 1.1 坐标与代数

| 能力 | TikZ | CeTZ | 这里 |
| --- | --- | --- | --- |
| 绝对坐标 | `(x,y)`，另有 `xyz` 三维坐标（`pgfmanual-en-tikz-coordinates.tex:82`） | `(x,y)` 与 `(x,y,z)`（`ref/cetz-0.5.3/docs/basics/coordinate-systems.mdx:12`） | `(x, y)`（`HELIXLANG.md` §2.1） |
| 相对坐标 | `+` 与 `++`，后者更新保存点（`pgfmanual-en-tikz-coordinates.tex:915-1019`） | `rel`、`to`、`update`（`ref/cetz-0.5.3/docs/basics/coordinate-systems.mdx:52-66`） | `+` 与 `++`，保存点在一条路径内（`HELIXLANG.md` §2.1、`01-coordinates.md` 的「相对坐标在一条路径里」） |
| 极坐标 | `(30:2)`（`pgfmanual-en-tikz-coordinates.tex:82`） | `(angle, radius)`（`ref/cetz-0.5.3/docs/basics/coordinate-systems.mdx:91`） | 一套，负半径报错（`01-coordinates.md` 的「极坐标：只有一套」） |
| 直角折线 | `-\|`、`\|-`（`frontendlayer/tikz/tikz.code.tex:5419`） | `("a","\|-","b")`（`ref/cetz-0.5.3/docs/basics/coordinate-systems.mdx:257`） | `-\|`、`\|-`（`HELIXLANG.md` §2.1） |
| 坐标算式 | calc 库的 `($…$)` 与 `let … in`（`frontendlayer/tikz/libraries/tikzlibrarycalc.code.tex:20`、`:91`） | 没有坐标算式，用 Typst 自己算好再传 | HelixExpr 提供表达式与 `as` 绑定（`HELIXLANG.md` §2.9.1） |
| 插值与投影 | calc 的三种 `!` 修饰符：比例、长度、垂足（`pgfmanual-en-tikz-coordinates.tex:1156-1313`） | `(a, 0.5, b)`、`(project: …)`（`ref/cetz-0.5.3/docs/basics/coordinate-systems.mdx:300`、`:381`） | `!…!` 一个记号三种用法：比例、长度、垂足（`01-coordinates.md` 的「`!…!`」） |
| 形状锚点作坐标 | `(node.anchor)`（`frontendlayer/tikz/tikz.code.tex:5383`） | `"name.anchor"`（`ref/cetz-0.5.3/docs/basics/coordinate-systems.mdx:161`、`ref/cetz-0.5.3/docs/basics/anchors.mdx:9`） | `(名字.方位)`、`(名字.30)`、`(名字 below 42)`（`DESIGN.md`） |
| 两条线的交点 | `(intersection of a--b and c--d)`（`frontendlayer/tikz/tikz.code.tex:5474`） | 用 `line-line`、`line-cubic` 与 `path-path`（`ref/cetz-0.5.3/src/intersection.typ:16-149`） | `meet` 只算画出的部分，直段联立求解，三次段用求根或细分（`01-coordinates.md` 的「`meet`」） |
| 自定义坐标系 | 可以声明新的坐标系统（`pgfmanual-en-tikz-coordinates.tex:640`） | 可注册解析器，回调 `(ctx, coordinate) => coordinate`（`ref/cetz-0.5.3/src/draw/util.typ:45-57`） | 没有，算子在 parser 里（`06-reference-and-open.md` 的「坐标：解析期成点」） |

### 1.2 路径语法

| 能力 | TikZ | CeTZ | 这里 |
| --- | --- | --- | --- |
| 折线 | `--`（`frontendlayer/tikz/tikz.code.tex:3162`） | `line`（`ref/cetz-0.5.3/src/draw/shapes.typ:577`） | `line`（`HELIXLANG.md` §2.2） |
| 三次贝塞尔 | `.. controls (a) and (b) ..`（`basiclayer/pgfcorepathconstruct.code.tex:223`） | `bezier`、`catmull`、`hobby`（`ref/cetz-0.5.3/src/draw/shapes.typ:1725`、`:1906`） | `curve` 一段或几段三次（`HELIXLANG.md` §2.2） |
| 弧 | `arc`、`arcto`，长弧按 45° 拆段（`basiclayer/pgfcorepathconstruct.code.tex:289`、`:460`） | `arc` 与 `arc-through`，OPEN/CLOSE/PIE 三种模式（`ref/cetz-0.5.3/src/draw/shapes.typ:233`） | `arc` 与 `wedge`，跨度要求不足一圈（`HELIXLANG.md` §10.1） |
| 闭合 | `cycle`（`basiclayer/pgfcorepathconstruct.code.tex:204`） | `close`（`ref/cetz-0.5.3/src/draw/shapes.typ:577`） | `close`（`HELIXLANG.md` §2.2） |
| 圆角 | `rounded corners`，可只对部分角（`basiclayer/pgfcorepathconstruct.code.tex:22`） | `rect` 的 `radius` 字典（`ref/cetz-0.5.3/src/draw/shapes.typ:1527`） | `corner=` 一个数或一列数（`02-shapes.md` 的「一个角一个数」） |
| 网格 | `grid`（`pgfmanual-en-tikz-paths.tex:599`） | `grid`，`step` 可为字典或数组（`ref/cetz-0.5.3/src/draw/shapes.typ:902`） | `grid`，相位两种，末边不硬补（`01-coordinates.md` 的「`grid`」） |
| 函数曲线 | `plot`（`pgfmanual-en-tikz-paths.tex:866`）、`parabola`（`:691`）、`sin`/`cos`（`:788`） | 没有 plot 库，0.3.0 移除，改为包外（`ref/cetz-0.5.3/CHANGES.md:149-150`、`:184-185`） | `parabola`、`sin`/`cos`、`wave`、`spline`（`DESIGN.md` 各节） |
| SVG 路径语法 | 有库解析 SVG path 的 `d`（`frontendlayer/tikz/libraries/tikzlibrarysvg.path.code.tex:21`） | `svg-path` 命令（`ref/cetz-0.5.3/src/draw/shapes.typ:2252`） | `svg "M…";` 读取路径数据，见 `HELIXLANG.md` §4.3 |
| 路径布尔运算 | 没有通用布尔 | `boolean` 从两个 body 收集路径后做四种运算（`ref/cetz-0.5.3/src/draw/boolean.typ:10-16`、`:40-138`） | 没有 |
| 裁剪 | `\clip` 与 `scope`（`frontendlayer/tikz/tikz.code.tex:1957`） | `clip`，fill 与 stroke 分开处理（`ref/cetz-0.5.3/src/draw/clip.typ:9-120`） | `group() \| clip("窗")`（见[裁切组的范围](01-coordinates.md#裁切组的范围)） |
| 沿路径取点 | 装饰的 markings 能取 | `point-at`、`length`、`shorten-to`（`ref/cetz-0.5.3/src/path-util.typ:190-308`） | `geom` 的任意比例点与切线（`HELIXLANG.md` §3.1） |

### 1.3 形状与文字

| 能力 | TikZ | CeTZ | 这里 |
| --- | --- | --- | --- |
| 节点 | `node`，形状是排好的 TeX 盒子（`modules/pgfmoduleshapes.code.tex:13`） | `content`，任意 Typst 内容加 `frame`（`ref/cetz-0.5.3/src/draw/shapes.typ:1223`） | 形状语句带 `text=`（`HELIXLANG.md` §2.5） |
| 声明新形状 | `\pgfdeclareshape`，背景/前景路径与钩子（`modules/pgfmoduleshapes.code.tex:757`） | 没有形状声明，只有 draw 函数 | 没有（`HELIXLANG.md` §2.2 的语句表里没有它） |
| 锚点 | 三套 `savedanchor`/`anchor`/`anchorborder`（`modules/pgfmoduleshapes.code.tex:452`、`:512`） | 命名锚点、边界锚点、路径锚点（`ref/cetz-0.5.3/docs/basics/anchors.mdx:33-62`） | 方位、角度、外沿（`HELIXLANG.md` §2.2） |
| 形状由字撑开 | 宽高取排好的盒子（`modules/pgfmoduleshapes.code.tex:851-854`） | `std.measure`（`ref/cetz-0.5.3/src/draw/shapes.typ:1082`） | `02-shapes.md` 的「形状由字撑开」 |
| `fit` | fit 库（`frontendlayer/tikz/libraries/tikzlibraryfit.code.tex:22`） | `rect-around`（`ref/cetz-0.5.3/src/draw/shapes.typ:2168`） | `rect fit`、`circle fit`、`ellipse fit`（`HELIXLANG.md` §2.2） |
| 相对放置 | positioning 库（`frontendlayer/tikz/libraries/tikzlibrarypositioning.code.tex:13`） | 靠 `anchor:` 参数 | `(名字 below 60)`（`DESIGN.md`） |
| matrix | matrix 库（`frontendlayer/tikz/libraries/tikzlibrarymatrix.code.tex:15`） | 没有节点矩阵；`ref/cetz-0.5.3/src/matrix.typ:83` 只是变换用的矩阵乘法 | 没有 |
| chains | chains 库（`frontendlayer/tikz/libraries/tikzlibrarychains.code.tex:14`） | 没有 | 没有，换成一排坐标 |
| 树 | trees 库的 `child`（`frontendlayer/tikz/libraries/tikzlibrarytrees.code.tex:18`） | `tree` 库，布局在 WASM（`ref/cetz-0.5.3/src/lib/tree.typ:38`） | `tree` 与 Newick（`HELIXLANG.md` §2.6） |
| mindmap | mindmap 库（`frontendlayer/tikz/libraries/tikzlibrarymindmap.code.tex:99`） | 没有 | 没有 |
| 图与自动布局 | `\graph` 与 graphdrawing（Lua，`pgfmanual-en-gd-usage-tikz.tex:15`） | 没有 | 没有 |
| 多部分节点 | `\nodepart`（`modules/pgfmoduleshapes.code.tex:808`） | 没有 | 仅 `circle split` 两段，上段与下段分别写 `text=` / `lower=` 或 `math=` / `lowermath=`，下段可单独设样式；没有通用 `\nodepart`（`HELIXLANG.md` §2.5「拆开的圆」） |

### 1.4 箭头与 mark

| 能力 | TikZ | CeTZ | 这里 |
| --- | --- | --- | --- |
| 箭头尖 | 四个端（tip/back/line/visual），凸包由它们与线宽算（`basiclayer/pgfcorearrows.code.tex:64-84`） | 16 种 mark 与 14 个助记符（`ref/cetz-0.5.3/src/mark-shapes.typ:139-377`、`:386-401`） | 18 支形，各有自己的参数（`HELIXLANG.md` §10.2） |
| 声明新箭头 | `\pgfdeclarearrow`（`basiclayer/pgfcorearrows.code.tex:21-85`） | `register-mark`（`ref/cetz-0.5.3/src/draw/styling.typ:65`） | 没有，表在 `src/path/tips.rs` |
| 路径中间的记号 | markings，任意位置（`pgfmanual-en-library-decorations.tex:641`） | `pos`/`offset`（`ref/cetz-0.5.3/docs/basics/marks.mdx:104-114`） | 可另写 `point`、`text` 或 `math`，用 `(路径名, t)` 定位；没有沿路径自动重复标记的机制（`HELIXLANG.md` §2.4、§3.1） |
| 尖与线的接法 | 软路径末端裁短，空心尖另算（`frontendlayer/tikz/tikz.code.tex:1198-1199`、`basiclayer/pgfcorepathusage.code.tex:288`） | 按弧长放好后把路径截到那个 mark（`ref/cetz-0.5.3/src/mark.typ:243-337`） | 空心尖裁线、实心尖盖住（`HELIXLANG.md` §10.2） |
| 每个尖自己的尺寸 | 参数表与默认值（`basiclayer/pgfcorearrows.code.tex:149-163`） | `length`/`width`/`inset`/`scale`（`ref/cetz-0.5.3/docs/basics/marks.mdx:76-90`） | `Tip` 全是数（`src/ir/tips.rs` 的 `Tip`） |

### 1.5 样式与作用域

| 能力 | TikZ | CeTZ | 这里 |
| --- | --- | --- | --- |
| 键值 | `\pgfkeys`，默认路径 `/tikz`（`utilities/pgfkeys.code.tex:11`、`:340`） | 样式字典与函数参数 | 键表，未知键报错并给最近邻居（`HELIXLANG.md` §2.3） |
| 命名样式 | `.style` 给一组键起名（`pgfmanual-en-tikz-scopes.tex:198`） | 没有命名样式，只有 `set-style`（`ref/cetz-0.5.3/src/draw/styling.typ:7`） | `style(@edge)` 接收选项值（`HELIXLANG.md` §2.3） |
| 作用域 | TeX group 与 `\pgfscope`，组内改色结束就恢复（`basiclayer/pgfcorescopes.code.tex:48-65`） | `scope` 开一层字典，退出时只交回 nodes 与 shared-state（`ref/cetz-0.5.3/src/draw/grouping.typ:85-100`） | 表达式变量作用域（`HELIXLANG.md` §2.4） |
| 分层覆盖 | `every …` 钩子与 `\tikzset` | 三层字典，`function > element type > global`（`ref/cetz-0.5.3/docs/basics/styling.mdx:68`） | 图元、`style`、默认三层，次序固定（`06-reference-and-open.md` 的「样式」） |
| 颜色名 | `colorlet` / xcolor | palette 库（`ref/cetz-0.5.3/src/lib/palette.typ:24`） | `src/palette.rs`，单一来源 |
| 不透明度 | `fill opacity` 与 `stroke opacity` 分开（`basiclayer/pgfcoretransparency.code.tex:22`、`:36`） | `fill`/`stroke` 各自带 alpha | `opacity=` 乘进颜色的 alpha（`src/ir/style.rs`） |

### 1.6 组、层与命名

| 能力 | TikZ | CeTZ | 这里 |
| --- | --- | --- | --- |
| 组 | `scope`，取盒要另建 `local bounding box` 节点（`frontendlayer/tikz/tikz.code.tex:954`） | `group` 收成有名元素并算盒（`ref/cetz-0.5.3/src/draw/grouping.typ:266`） | `group`，同时答得出盒（`01-coordinates.md` 的「组也是一个形状」） |
| 命名 | `name=`，名字在一个 picture 里（`frontendlayer/tikz/tikz.code.tex:951`） | `ctx.nodes`，名字不能含 `.`（`ref/cetz-0.5.3/src/process.typ:48-61`） | 两张表，形状与路径各一（`HELIXLANG.md` §2.4） |
| 层 | PGF 层的 `pgfonlayer`（`basiclayer/pgfcorelayers.code.tex:77-79`） | `on-layer` 写 `z-index`，canvas 最后排序（`ref/cetz-0.5.3/src/draw/grouping.typ:560`） | `layer N`（`HELIXLANG.md` §2.11） |
| 背景 | backgrounds 库（`frontendlayer/tikz/libraries/tikzlibrarybackgrounds.code.tex:15`） | canvas 的 `background` 参数（`ref/cetz-0.5.3/src/canvas.typ:88`） | `layer` 与 `page`（`HELIXLANG.md` §2.2） |
| 不参与包围盒 | 没有对等写法 | `floating` 与 `hide`（`ref/cetz-0.5.3/src/draw/grouping.typ:34-78`） | 没有通用排除边界的标志；无 `dot` 的命名 `point` 本来就不画墨、不占纸 |

### 1.7 装饰、图案、渐变与阴影

| 能力 | TikZ | CeTZ | 这里 |
| --- | --- | --- | --- |
| 装饰器 | `\pgfdeclaredecoration` 加状态机，沿路径走（`modules/pgfmoduledecorations.code.tex:34`、`:69-90`） | decorations 库四种路径装饰与 brace（`ref/cetz-0.5.3/src/lib/decorations/path.typ:11-71`） | `zigzag`、`wave`、`brace` 三条具名，通用状态机没有（`DESIGN.md`） |
| 图案 | patterns 两类与 `patterns.meta`（`basiclayer/pgfcorepatterns.code.tex:55`） | 没有 | 五块瓦片挂在图的原点上（`04-ink.md` 的「图案」） |
| 渐变 | TikZ 预置 `axis`、`ball`、`radial` 三种 shading（`frontendlayer/tikz/tikz.code.tex:628-649`） | 用 Typst 的 gradient | 直坡用 `fill=上..下`，另有 `shading=radial` 与 `shading=ball`（`04-ink.md` 的「三种坡」） |
| 淡出与蒙版 | fadings，灰度图当透明度（`basiclayer/pgfcoretransparency.code.tex:108`） | 没有 | `fading=` 罩在这句的墨上（`04-ink.md` 的「淡出」） |
| 投影 | shadows 库（`frontendlayer/tikz/libraries/tikzlibraryshadows.code.tex:43`） | 没有 | 同一条路径的第二份（`04-ink.md` 的「影子」） |
| 文字沿路径 | `text along path`，逐字沿路径排版（`pgfmanual-en-library-decorations.tex:1362`） | 没有 | 可在 `(路径名, t)` 放一条 `text`，用 `sloped` 按该点切线转向；不逐字排满路径（`HELIXLANG.md` §2.2、§2.3） |

### 1.8 重复与数据

| 能力 | TikZ | CeTZ | 这里 |
| --- | --- | --- | --- |
| 循环 | `\foreach`（`pgfmanual-en-pgffor.tex:23`） | Typst 的 `for` | `each` 按数组迭代，允许嵌套（`HELIXLANG.md` §2.10.2） |
| 小图复用 | `pic`（`pgfmanual-en-tikz-pics.tex:11`） | 没有 | `as` 绑定组或函数，`usepic` 放置 Rust 注册的图块 |
| 数据图 | datavisualization 库（`pgfmanual-en-dv-main.tex:11`） | 没有 | `--data` 读 TSV，`map` 把行映射到点（`HELIXLANG.md` §2.9.4、§2.10.1） |
| 定点算术 | fpu 与 fixedpointarithmetic 库（`libraries/pgflibraryfpu.code.tex:47`） | Typst 的数 | 表达式用 `i64`、`f64` 求值，进入绘图位置时检查范围（`HELIXLANG.md` §2.9.1、§2.9.3） |

### 1.9 3D 与动画

| 能力 | TikZ | CeTZ | 这里 |
| --- | --- | --- | --- |
| 3D | 3d 与 perspective 库，把平面嵌进三维（`frontendlayer/tikz/libraries/tikzlibrary3d.code.tex:39`） | 4×4 矩阵、`ortho`/`perspective`、深度排序与剔除（`ref/cetz-0.5.3/src/draw/projection.typ:254`、`:355`） | 没有（`06-reference-and-open.md` 的「3D 与重活」） |
| 动画 | animations 库，system 层可出真动画或快照（`pgfmanual-en-tikz-animations.tex:245`、`systemlayer/pgfsysanimations.code.tex:11`） | 没有 | 没有 |

### 1.10 输出与扩展

| 能力 | TikZ | CeTZ | 这里 |
| --- | --- | --- | --- |
| 输出格式 | system 层把绘图请求交给具体驱动文件（`pgfmanual-en-pgfsys-overview.tex:18-32`） | 只出 Typst content，导出交编译器（`ref/cetz-0.5.3/src/canvas.typ:147-204`） | SVG、HTML、PDF、PNG 与终端字符输出（`src/render/`，见[命令行](../HELIXLANG.md#71-命令行-hxs)） |
| 尺寸 | 包围盒或页面 | 按内容自动伸缩（`ref/cetz-0.5.3/src/canvas.typ:106-123`） | 包围盒量墨，`bbox` 与 `trim` 覆盖（`HELIXLANG.md` §3） |
| 第三方扩展 | 62 个库（口径见 §3） | `cetz-core` 是预编译的 WASM（`ref/cetz-0.5.3/src/wasm.typ:8-11`） | 没有库机制，能力进正文（`HELIXLANG.md` §2.7） |
| 错误报告 | `\pgfutil@packageerror`，报错不带图内行列号（`utilities/pgfutil-common.tex:334`） | Typst 的报错 | 图源解析与编译诊断带源码行列号；文件读写和 PDF 写出错误另报（`HELIXLANG.md` §6、§7.1） |

## 2. 实现：一条流水线上的分工

逐处的取舍写在 `06-reference-and-open.md` 的「与两家参照的分歧」，那里按八处讲了两边各怎么做、这里为什么这么
切。这一节按流水线排一遍，补上证据行号；最后一段量三边的代码。

| 环节 | TikZ | CeTZ | 这里 |
| --- | --- | --- | --- |
| 输入 | TeX 字符流；catcode 让路径语法内嵌，`label` 里的 `:` 在解析时单独当 active 字符（`frontendlayer/tikz/tikz.code.tex:690-695`） | Typst 函数调用，`canvas` 收一个代码块，先求值成 element（`ref/cetz-0.5.3/manual.typ:105`） | `.hxs` 文本，`src/syntax/parse/grammar.rs` 的 Chumsky 文法把源码读成 `src/syntax/ast.rs` 的 `Stmt`（`HELIXLANG.md` §2） |
| 中间状态 | 寄存器加 `/tikz` 键表；scope 结束由 TeX group 恢复，线宽与颜色另行显式存取（`basiclayer/pgfcorescopes.code.tex:48-65`） | 一个 `ctx` 字典：`length`、`prev`、`style`、`transform`、`nodes`、`groups`、`marks`（`ref/cetz-0.5.3/src/canvas.typ:43-71`） | `resolve_spacing` 按组填入默认距离。`Compiler` 保存 `carry`、名字与图层，并把图元收集进 IR（`06-reference-and-open.md` 的「状态」） |
| 坐标求值 | 解析期算成寄存器里的点，`(a -\| b)` 与 `(a.north)` 都是语法的一部分 | 值是字典或数组，`_resolve-system` 按键名或类型分派，自定义解析器先跑（`ref/cetz-0.5.3/src/coordinate.typ:283`、`src/draw/util.typ:45`） | 绘图解析器处理坐标算子，HelixExpr 可给出数值或点数组（`06-reference-and-open.md` 的「坐标」） |
| 样式 | `pgfkeys` 键表，后写覆盖先写，`.style` 起名 | 三层字典逐键合并，`auto` 取父值，`none` 直接生效（`ref/cetz-0.5.3/src/styles.typ:203-220`、`:269-345`） | 编译期展开，次序固定（`06-reference-and-open.md` 的「样式」） |
| 元素与组 | `\draw` 立刻写进当前 picture，收不回来；要取盒另建节点 | draw 返回闭包，canvas 统一收集、按 `z-index` 排序后写出（`ref/cetz-0.5.3/src/canvas.typ:100-206`） | 先收集成 IR 再写出（`06-reference-and-open.md` 的「元素与组」） |
| 路径几何 | soft path 是待解释的 token 串，缓冲满就换缓冲，`\pgfusepath` 才交给驱动（`systemlayer/pgfsyssoftpath.code.tex:13-36`） | 路径是 `(origin, closed, segments)`，段只有直线与三次（`ref/cetz-0.5.3/src/path-util.typ:235-257`） | IR 是值，`geom` 统一解析路径几何（`HELIXLANG.md` §3.1） |
| 字体与排版 | node 是排好的 TeX 盒子，宽高取 `\wd`/`\ht`/`\dp`（`modules/pgfmoduleshapes.code.tex:851-854`） | 文字与公式走 `content`，`std.measure` 量尺寸（`ref/cetz-0.5.3/src/draw/shapes.typ:1074-1090`） | 从字体字节的 `head`/`hhea`/`cmap`/`hmtx` 量（`src/text/font.rs`） |
| 输出 | system 层收束到 `\pgfsys@`；驱动文件例有 pdftex、dvips、dvipdfmx、luatex、xetex、dvisvgm（`systemlayer/pgfsys-pdftex.def:16`、`pgfsys-xetex.def`、`pgfsys-dvisvgm.def`） | 写出 Typst 的 `curve` 与 `content`，导出由编译器做（`ref/cetz-0.5.3/src/canvas.typ:147-204`） | SVG / HTML 由 `src/render/svg/mod.rs` 写出，PDF 由 `src/render/pdf/mod.rs` 从同一份 IR 写出（`HELIXLANG.md` §4、§7.1） |
| 重活 | graphdrawing 的 212 个 Lua 文件做自动布局；箭头尖按参数缓存凸包 | 布尔、树布局、aabb、三次极值在 Rust 编成 WASM 的 `cetz-core`（`cetz-core/src/lib.rs:157-244`） | 编译期 Rust，没有解释器要喂（`06-reference-and-open.md` 的「3D 与重活」） |

三边的代码量，口径是非空行（空行不计，注释算），只数三家的源文件，手册、测试与工具不计。这里的数据于
2026-12-15 重数：

| | 文件 | 行 | 依赖 |
| --- | --- | --- | --- |
| TikZ/PGF | 417 个源码文件 | 约 12.98 万 | TeX 引擎本身 |
| CeTZ | `src/*.typ` 与 `cetz-core/src/*.rs` | 约 1.37 万（Typst 10141、Rust 3523） | Typst 0.15（`ref/cetz-0.5.3/typst.toml:4`） |
| 这里 | `src/**/*.rs` 31 个文件 | 31,621 | `clap`、`ttf-parser`、`pdf-writer`、`subsetter`、`ratex-*` |

TikZ 那 12.98 万里，`graphdrawing` 占 3.34 万，库占 3.14 万，`frontendlayer` 占 2.23 万；
TikZ 本体 `frontendlayer/tikz/tikz.code.tex` 是 5049 行。CeTZ 的 Typst 侧 10141 行里，
`draw/` 与 `lib/` 占大半；Rust 侧只做四类计算。当时统计的 31,621 行里，`src/compile/` 11,746 行
（`mod.rs` 1396 行）、`src/parse.rs` 约 3000 行、`src/ir.rs` 1886 行；测试另有 81 个文件、1390 条
`#[test]`（`src/` 里的测试不计在内）。

## 3. 数库的口径

TikZ 的库要按文件数口径数，手册里的 `\begin{tikzlibrary}` 是另一回事。`frontendlayer/tikz/
libraries/tikzlibrary*.code.tex` 有 59 个，PGF 自己的 `libraries/*.code.tex` 有 18 个，两边重名
13 个，合起来 64 个；`06-reference-and-open.md` 的「TikZ 的 62 个库去向」用的是去掉 deprecated 的 `snakes` 与
`profiler` 的口径。改这张表之前先把口径写在头顶，否则同一份清单会数出三个数。

CeTZ 没有库的注册机制：能力就是 `src/lib/*.typ` 里导出的函数（tree、angle、palette、
decorations），加上 `cetz-core` 那四类计算。

## 4. 读到哪一步

上面每一格都写了有没有与形态，有行可指标的标了行号；几处没能核到行的是：

- CeTZ 的 API 页是生成出来的组件，仓库里只有占位（`ref/cetz-0.5.3/docs/api/draw-functions/shapes/line.mdx`
  五行：导入、标题与一个 `<Line />`），参数细节取自 `.typ` 的 docstring，不是手册正文。
- TikZ 的 `.style` handler 与 `pgfkeys` 的键栈实现没有逐行读；scope 恢复的判断依据是
  `basiclayer/pgfcorescopes.code.tex:48-65` 那几行显式存取。
- graphdrawing 的 Lua 算法只读了入口（`pgfmanual-en-gd-overview.tex:183`），没有逐文件读。
- CeTZ 的 `ref/cetz-0.5.3/docs/advanced/context.mdx` 与 `ref/cetz-0.5.3/docs/advanced/draw-functions.mdx` 是
  0 字节，`ref/cetz-0.5.3/docs/internals/internals.md` 只有打算写。

要改哪一格，按表里的行号回到源码复核，不要按印象改。

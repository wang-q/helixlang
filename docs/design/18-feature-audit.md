# TikZ 与 CeTZ 功能审计

下表保留审计时的判定。后续实现见[Rust 绘图库接口](17-library.md#构造路径和安排图层)和[浮动组](../HELIXLANG.md#24-作用域与命名)。

基线为 `2dc97a2`。以[语言规范](../HELIXLANG.md)、`src/syntax/ast.rs` 的 33 个语句名和集成测试核对静态绘图能力。语句数不含预处理和 Rust 专用接口。下表的测试名省略 `tests/` 和 `.rs`。

## TikZ 的核心语义

[第 13–17 章逐例记录](09-chapter-account.md)按能否画出同图计数。复核该表，坐标 46/48、路径 39/55、路径操作 74/75、箭头 110/111、节点与边 115/128，合计 384/417。沿用历史判定，本次没有重新渲染全部手册例图。余下 33 例包含宏、跨页引用和没有图的语法示意，不能按 33 个待开发功能排期。其他库按用途抽查。

| 用途 | 已有能力与证据 | 差异对图稿的影响 |
| --- | --- | --- |
| 坐标与求交 | 相对坐标、极坐标、转角、投影、命名路径求交见 polar、turn、meet、geom | 不能注册坐标系。求交遵循本语言的选点规则 |
| 路径 | 连续三次曲线、圆角、正交折线、正弦段、抛物线、弧与扇形见 curve_chain、corner、orthogonal、sine、parabola、arc_from | `paths` 内各段分别起笔。不能用 TikZ 的路径钩子追加指令 |
| 填充与裁切 | 填充规则、复合面、组裁切和整页裁切见 paths_stmt、clip、page_clip | 整页裁切与分层限制见规范 §2.11。命名裁切区域与区域布尔可以复用几何 |
| 颜色与透明度 | 描边和填充各自可带 alpha。渐变、淡出、图案、阴影见 ink、shading、fading、pattern、shadow | 图案限五种。没有整组透明合成 |
| 箭头与装饰 | 多箭头、弯曲尖、沿路径记号、波浪、锯齿与花括号见 tips、bending、marks、wave、zigzag、brace | 形状和装饰取自固定表，不能载入用户代码 |
| 节点与连边 | 形状边界、相对定位、包围框、标注、引脚、环与边见 shape、fit、labels、loop、edges | 不能引用另一幅图或宿主页的节点。公式矩阵只排公式，节点网格需另给位置 |
| 作用域与复用 | 局部样式、命名组、图块与序列展开见 style、group_name、pic、each | `each` 在编译前展开，不能替代路径执行中的任意宏 |
| 数据与版面 | TSV、点列、图表、Newick 树与多面板见 data、point_columns、chart、tree、figure_layout | 数值缺失和采样由上游处理。统计变换及分面留给独立绘图库 |

PGF 3.1.12 的 `tex/generic/pgf/frontendlayer/tikz/tikz.code.tex` 第 189、243、594 行分别处理描边、填充与透明组。
用两个完全不透明的同色圆检验差异。在透明底上分别以 50% 不透明度绘制，交叠处的 alpha 为 0.75。先画完两圆再把整组设为 50%，交叠处仍为 0.5。把颜色逐项调淡无法表达后一种效果。

## CeTZ 公开绘图接口

按 `ref/cetz-0.5.3/src/draw.typ` 的导入清单核对 51 个名称。实现位于同目录的 `draw/*.typ`。
“已有”指能完成表中所述操作，“部分”指需要调用方计算或语义受限，“缺少”指没有直接操作，“范围外”指依赖宿主运行期或扩展机制。每行只判定共同用途，不保证参数逐个对应。

| 来源与接口 | 判定 | HelixLang 的做法与边界 |
| --- | --- | --- |
| grouping · `intersections` | 部分 | `meet` 取交点，见 meet |
| `group`、`scope` | 已有 | `group` 控制作用域，加名字可引用包围框，见 group_name |
| `anchor`、`copy-anchors`、`for-each-anchor` | 部分 | 可命名点和引用形状锚点。没有批量复制、枚举锚点的回调，见 anchors |
| `set-ctx`、`get-ctx` | 范围外 | 调用方传变量，图稿不读写 Typst 上下文 |
| `on-layer` | 部分 | CeTZ 可写数值深度。这里按顺序切分连续图元，后写的背景需提前排好 |
| `hide`、`floating` | 部分 | 可把构造路径的描边、填充都设为 none，或用 `bbox` 固定整图范围。无法独立指定任意组可见但不参与自动边界，见 bounds、frame |
| transformations · `rotate`、`translate`、`scale` | 部分 | 组支持旋转、平移、统一缩放。文字字号独立，见 rotate、shift |
| `set-transform`、`transform` | 部分 | 可嵌套组，不能直接传任意仿射矩阵 |
| `set-origin`、`move-to`、`set-viewport` | 部分 | 用组原点、命名点和显式起点。将数据范围映射到矩形需另算比例，`bbox` 只定画框 |
| styling · `set-style`、`fill`、`stroke` | 已有 | `style`、组样式与单项覆盖，见 style、ink |
| `register-mark` | 范围外 | 可重复放置图块，不能注册新记号类型 |
| shapes · `circle`、`arc`、`line`、`grid`、`rect` | 已有 | 同名基本图元，见 paths、grid、arc_from |
| `circle-through`、`arc-through` | 缺少 | CeTZ 从三个点求圆心。这里 `circle (A) through=B` 已知圆心 A，见 through。三点圆弧还需决定经过中间点的方向 |
| `mark`、`content` | 部分 | 路径记号、文本、公式和图块见 marks、wrap、math、pic。不能嵌入任意 Typst 内容 |
| `bezier`、`catmull` | 已有 | `curve` 接收三次控制点，`spline` 支持开放和闭合插值，见 curve_chain、spline |
| `bezier-through`、`hobby` | 缺少 | 指定经过点反求控制点和 Hobby 插值都需外算。Catmull–Rom 的切线规则不同 |
| `merge-path` | 缺少 | 连续曲线可用 `curve`，已有异类路径不能自动首尾相接。paths_stmt 验证子路径之间抬笔 |
| `compound-path` | 已有 | `paths` 统一填充多个子路径，见 paths_stmt |
| `polygon`、`n-star` | 部分 | 可给出闭合顶点列。正多边形与星形的顶点和对应锚点需自行计算 |
| `rect-around` | 部分 | `rect fit` 包围命名对象，见 fit。没有逐类过滤隐藏对象和记号的选项 |
| `svg-path` | 部分 | 读路径数据，范围见规范 §4.3 和 svg_path |
| boolean · `boolean`、clip · `clip` | 已有 | 区域运算与裁切见 boolean、clip。自定义边界限制见[投影与区域布尔](15-projection.md) |
| projection · `ortho`、`perspective` | 已有 | `project` 支持正交、透视与近平面裁剪，见 projection。仅特定两个无描边凸面可自动拆分交错区 |
| `on-xy`、`on-xz`、`on-zy` | 部分 | 固定一个坐标可放置三维点列，不能把任意二维语句块直接放到该平面 |
| util · `assert-version`、`register-coordinate-resolver` | 范围外 | 版本由构建环境管理，坐标解析器固定 |

## 输出验证

沿用 `tests/topics.rs` 的页面扫描和变量，在每页按图稿出现顺序从 1 编号。用 `compile_with` 编译后分别调用
`png::to_png`（倍率 1）、`pdf::to_pdf` 和 `svg::to_svg_with_options`（开启文字轮廓）。三种输出各有 158 幅成功，15 幅因默认字体缺汉字或度数符号而报错。三者失败集合相同。

| 专题 | 默认字体缺字的图稿序号 |
| --- | --- |
| coordinates | 4、23–26 |
| nodes | 8、14、18、21、33、36、40、41、45 |
| paths | 52 |

用 `Font::from_bytes` 读取本机 `/usr/share/fonts/truetype/arphic/uming.ttc`，以 `compile_with_font` 重新编译以上 15 幅，45 次写出均成功。原始 SVG 由 topics 测试逐字节核对，HTML 复用 SVG。此次额外实验只检查写出结果，未比较这 173 幅图的像素、字体替换后的版面或不同查看器的显示。

[PNG 实验](16-png.md)和[Rust 接口核对](17-library.md)另列密集图层、印刷尺寸与字体度量。混合 PDF 有一处接口限制。`src/render/pdf/mod.rs` 的 `to_pdf_with_rasters` 调用 `write_pdf` 时固定使用默认元数据和空替代文字。带热图的可访问报告无法通过该入口同时保留这两项。

## 如何安排后续工作

清理计划前的 `c78d651^` 列为待办的浏览器验证已保留在[计划](../PLAN.md)。本次未发现需要立即阻止普通静态图输出的问题。优先考虑能影响同一份图稿交付的接口组合与边界控制。三点构造、路径拼接、Hobby 曲线和透明组按实际图稿需求分别评估，不把参考库的全部差异列为兼容目标。

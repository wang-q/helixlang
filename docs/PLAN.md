# 下一步计划

[长期规划](ROADMAP.md)记录 HXS 绘图库、Rust 接口和项目分工的候选方案与验证方法。

## 公共表达式库

0.4.0 开发版使用 crates.io 发布的 [HelixExpr 0.2.2](maintenance/README.md#依赖与发行)。
现行语法和示例见[规范目录](spec/README.md)，接入过程见[跨宿主联测与测量](maintenance/helixexpr.md)。

- [x] 将原生和 WASM 构建切换到 HelixExpr 0.2.2，同步两份锁文件。
- [x] 按[发布前核对](maintenance/README.md#发布前核对)复查图稿、宿主接口和输出，在没有同级源码的目录里验证发布包。

## HXS 绘图库

- [x] 桌面程序和 WASM [嵌入标准库源码](DESIGN.md#库文件与静态导入)。[单文件发行验收](maintenance/hxs-libraries.md#内置标准库与单文件发行)核对同名项目文件、单源码调用、分组统计与解包运行。
- [x] [绘图标准库](FUNCTIONS.md#绘图标准库)用 `plot.hxs` 一个入口，按职责取函数。见[迁移与核对](maintenance/hxs-libraries.md#开发版图稿迁移)。
- [x] [点标记](INTEGRATIONS.md#点标记)提供 `geom:dot` 和 `geom:barred`，核对独立图稿、散点图例和分组统计，见[标记库验收](maintenance/hxs-libraries.md#标记库验收)。
- [x] 按[大规模数据绘图](maintenance/large-data-graphics.md#分阶段验收)分开验证输入、工作额度与输出。
- [x] 完成[编写规则](HXS-STYLE.md)与[规模回归](maintenance/hxs-libraries.md#数据图规模回归)，用共享范围案例核对取组。
- [x] 接入 HelixExpr 的计量接口，[按源码位置核对扣费](maintenance/hxs-libraries.md#按源码位置核对扣费)，核对独立额度、跨文件共享额度和初始化失败时的报告。
- [x] 用第二份真实数据复核[取组范围](maintenance/hxs-libraries.md#两份图稿的复用范围)。[单面板试稿](maintenance/hxs-libraries.md#单面板的系列选项)完成 8192 行、32 组的绘制，沿用 HXS。
- [x] [离线核对四条静态检查规则](maintenance/hxs-libraries.md#静态检查的离线核对)，保留人工审核和 `--profile`，暂不提供 `--lint`。
- [x] [复合图例验收](maintenance/data-graphics.md#复合图例的验收)完成。折线和散点用 [`legend_key`](spec/chart.md#复合图例)共用图例行。[四列单色图](topics/composition.md#用线型和点形区分四列)同时显示线型和点形，分组统计保留独立散点图例。
- [x] [面板与共享尺度](maintenance/data-graphics.md#共享范围的验收)核对三种共享关系，保留显式轴选项和按显示行求范围的试稿。
- [x] [统计与几何对照](maintenance/data-graphics.md#统计与几何的验收)核对箱计数、累计数、均值和位置范围。保留外部制表。
- [x] [`data:split`](INTEGRATIONS.md#按样式分组)按样式表取组，已按[交付判据](maintenance/data-graphics.md#分层图的跨宿主与跨格式验收)核对文件、图稿和[跨宿主输出](maintenance/hxs-libraries.md#分组库验收)。
- [x] [按键合并](maintenance/hxs-libraries.md#分组库验收)通过 1024 行、1024 组的逆序样式测试。整图另用 8192 行、32 组核对两种覆盖次序。
- [x] [分组数值散点](INTEGRATIONS.md#分组绘制数值表)逐点核对百万个中心。[混合长表示例](INTEGRATIONS.md#从一张混合长表绘制分组散点)在制表阶段拆分输入，核对 PNG、超限行号和临时文件清理。

[静态导入](spec/programs.md#静态导入)已接入 CLI、Rust 和 WASM。作用域、跨文件诊断、共享求值额度与跨宿主输出见[文件导入 P0 至 P5 验收](maintenance/hxs-libraries.md#实施顺序与验收)。

## 数据图与图元复用

[数据坐标与可复用图元](DESIGN.md#散点标记与图例)已完成。散点标记、长表与样式表、共享范围和跨系列标注见[数据图 P0 至 P3 验收](maintenance/data-graphics.md#最终验收)。后续实验见[分层图形验收](maintenance/data-graphics.md#分层图形验收)，扩展条件见[绘图库接口](ROADMAP.md#绘图库接口的复核条件)。

[柱状图](topics/bar.md)已核对 25 个参考例。横向条形用[分类纵轴](spec/chart.md#分类纵轴与条形)。图稿、换表和各格式输出见[柱状图验收](maintenance/data-graphics.md#柱状图验收)。

[折线图](topics/line.md)覆盖 [20 个参考例](design/19-layered-graphics.md#折线图逐例对照)和行序对照。
[插值](spec/chart.md#折线的插值)在分段与定轴后执行。有效段、端点宽度和排字见[连续段与变宽折线](INTEGRATIONS.md#连续段与变宽折线)，换表、取峰和导出见[折线图验收](maintenance/data-graphics.md#折线图验收)。

[面积图](topics/area.md)覆盖 [19 个参考例](design/19-layered-graphics.md#面积图逐例对照)，另有月份对齐的对照。
[面积系列](spec/chart.md#面积与区间带)负责填到零线或在两列端点之间填色。[面积堆叠](INTEGRATIONS.md#面积堆叠)计算同序累计与构成比。换表、区间相交和百万行导出见[面积图验收](maintenance/data-graphics.md#面积图验收)。

[散点与气泡](topics/scatter.md)、[热图与二维分箱](topics/heatmap.md)、[直方图与密度](topics/histogram.md#直方图与密度图)、[箱线与小提琴](topics/boxes.md#箱线图与小提琴图)、[饼图与玫瑰图](topics/pie.md)、[雷达与径向图](topics/radar.md)已核对 72 个参考例。见[逐例对照](design/19-layered-graphics.md#g2-原例与图稿)和[跨格式验收](maintenance/large-data-graphics.md#案例验收)。

[科研图案例](topics/README.md#按数据选图)从[区间标记](INTEGRATIONS.md#区间与成对标记)到[成对统计](INTEGRATIONS.md#成对统计与共享尺度)，共八组。见[表达式工作量与百万位点](maintenance/large-data-graphics.md#科研图的工作量)。

[统计拟合与诊断](INTEGRATIONS.md#线性回归与诊断)覆盖八组图，包含[联合密度](topics/joint.md)、[一致性界限](topics/agreement.md)和[右删失资料](topics/survival.md)。见[数值复核与资源计量](maintenance/large-data-graphics.md#统计拟合与诊断图的验收)。

[绘图库审核与组图验收](maintenance/plot-composition.md)覆盖数值轴取点、分面、跨图图例和纸张、屏幕两套主题。[四幅组图](topics/panels.md)分别核对拟合与尺度、柱高与半径、独立拟合和跨面板的标记。另有八幅原有图稿改用相同的轴和样式，见[组图中的范围和排版](DESIGN.md#组图中的范围和排版)。

## 大规模系统发育树

本轮暂缓，保留以下核对项目。

用 necom 的 Forest 和 SVG 输出核对叶序、枝长与注释。通过[外部树接口](INTEGRATIONS.md#直接绘制外部树)读取已有节点。NHX 由 necom 解释，保留其 TeX 出口。

- [ ] 按叶行分页或分块，沿用同一横向比例，核对跨页枝条连续、标签无遗漏或重复。用一万叶平衡树、梳状树与多分叉树验证。
- [ ] 十万叶概览可省略标签并局部栅格化，百万叶按子树折叠。记录耗时、峰值内存和输出尺寸。
- [ ] 对照 necom 的 `visual.rs` 核对 NHX 注释、节点标记、子树背景和叶注。对照 `svg.rs` 核对比例尺。
- [ ] 以同一批 Newick 输入运行 necom 和 Tectonic，区分生成 TeX、编译、查看成品三个阶段的限制。

## 推送与发布后验证

- [ ] 核对 Linux CI 的四种构建和像素检查。失败时查看 `render-failure` 附件。

- [ ] 下次推送后查看 Ubuntu 的浏览器报告，确认 Firefox 成功加载并选中两份字体，字宽差不超过 0.1 像素。

- [ ] 下次发布核对 Linux、macOS 和 Windows 的解包出图日志。

## 供 tva 和 necom 调用的绘图能力

[三个项目的分工](ROADMAP.md#三个项目的分工)列出各自已有的能力和拟验证的方向。
HelixLang 负责通用绘图与文件输出，调用入口见 [Rust 调用入口](INTEGRATIONS.md#rust-调用入口)。
保留 tva 的终端绘图和 necom 的现有输出。暂不实现 R 图形设备，出图无需安装 R、TeX 或 Cairo。

终端的[六点对照](maintenance/hosts.md#与-tva-核对六个点)和[大批量散点实测](maintenance/hosts.md#十万与百万个点)分别核对布局与资源用量。
混合位图和多页文档见[位图与分页](INTEGRATIONS.md#位图与分页)。
插值、翻转和裁切的核对方法见[与 tikzDevice 核对位图](maintenance/rendering.md#与-tikzdevice-核对位图)。

## 现有边界

- 数据图表可以读取调用方的采样列，也可以用数组表达式在图稿中生成列。兄弟项目沿用 TSV 或 Newick 传入，尚未建立 Rust 库依赖。窗口缺行可按起点间距断开。数值列中混入空单元格或缺失值标识仍会报错。
- WOFF2 由离线工具生成。可变字体的其他轴、复杂整形、完整 PDF/UA 合规与多页归档没有纳入本次实现。
- 带描边或多于两个面的交错场景仍需自行拆分。光照、曲面采样与凸包留在外部。
- 自定义边界不处理含 `sin`、`cos` 的折线。任意闭合路径的通用方位锚点、动态坐标回调与运行时插件仍不开放。

## 需要实际图稿再决定的接口

- 从树节点连接到公式时，`math` 本身没有具名锚点。若出现这种图稿，先明确公式名的作用域和需要的锚点。
- `rect`、`circle` 和 `ellipse` 有[方位锚点](spec/nodes.md#锚点)。要让 `on_path` 接受形状名，
  还需确定周长比例从哪里起算、沿哪一方向增加，以及与同名路径如何区分。

## 不纳入近期计划

- 动画与时间轴。manim 的场景、动画与视频编码，TikZ 的 animations 库，CeTZ 的交互都依赖运行期或时间模型。HelixLang 的输出是一幅静态图的 IR，没有运行期；做动画会改变输出模型与语言定位，不放进现有路线。
- 通用自动布局。TikZ 的 graphdrawing（Lua，三万多行）、mindmap、automata、circuits 等属于程序式布局。现有定位是坐标由调用方或文件决定，树布局只作为 `tree` 这一类显式数据的专有算法；通用图布局不做。
- 完整 TikZ 兼容与 TeX 宏。[参考实现](DESIGN.md#与-tikz-的对应关系)用来核对语义与取舍，图稿沿用[现行语法边界](HELIXLANG.md#27-语法边界)。
- 通用插件与动态加载外部库。固定键表、固定调色板与固定箭头表让诊断能报最近键名、输出能逐字节比对。若开放扩展，需要先定一套声明式接口与兼容规则，不在近期。
- 内置图片与完整 SVG 渲染。外来 SVG 只读取[路径数据](spec/paths.md#svg-路径数据)，调用方处理标签、样式和外部资源。
  完整导入还要确定支持哪些元素和样式，以及如何处理外部图片与 `<use>`。
- 渲染端的表达式求值。图稿编译时完成计算和语句展开。HelixExpr 的条件选择和 Lambda 在表达式内求值。图表接收采样后的列，采样位置由调用方或图稿中的数组显式给出。

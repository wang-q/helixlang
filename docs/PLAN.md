# 下一步计划

[长期规划](ROADMAP.md)记录 HXS 绘图库、Rust 接口和项目分工的候选方案与验证方法。

## 公共表达式库

0.4.0 开发版从[同级仓库](design/23-hxs-expressions.md#依赖与发行)读取带命名参数接口的 HelixExpr。图稿用 `as` 绑定变量，`each` 显式遍历数组。
[接入记录](design/23-hxs-expressions.md)列出依赖版本、联测与构建方法。
[完整程序兼容](design/25-programs.md)记录返回值、混合作图和原文对照测试的实施步骤。
[绘图扩展](design/26-expression-extensions.md)记录嵌入接口的用法和联调结果。
[变量、数组和数据表](design/24-hxs-data.md)说明逐行取点和多列等长检查。
[数组坐标](design/27-array-coordinates.md)说明点、路径步进和标注的位置。
[图形表达式](design/29-drawing-values.md)用带命名参数的构造函数和管道生成图元，`draw` 读取一个图元值。
[样式和图块](design/30-reuse.md)用 `as` 绑定选项值和组。生成一列图元可用 `map` 与 `group`，逐项执行语句块用 `each`。
[绘图指令](design/31-directives.md)只有 `draw`、`each`、`layer`、`page`。组上的 `clip` 限定裁切范围，`spacing` 设置默认间距。
[更新依赖](design/23-hxs-expressions.md#更新依赖)时同步原生和 WASM 两份锁文件。
发布前按[接入记录](design/23-hxs-expressions.md#实施与验收顺序)复查图稿、宿主接口和输出。

## 终端字符绘图原型

- [ ] 按[终端后端设计](design/21-terminal.md)对照 tva 实际输出复核点线图、箱线图和二维分箱，记录十万和百万散点的绘制耗时与峰值内存。


## 大规模系统发育树

用 necom 的 Forest 和 SVG 输出核对叶序、枝长与注释。通过[外部树接口](design/17-library.md#直接绘制外部树)读取已有节点。NHX 由 necom 解释，保留其 TeX 出口。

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
HelixLang 负责通用绘图与文件输出，调用入口见 [Rust 接口核对](design/17-library.md)。
保留 tva 的终端绘图和 necom 的现有输出。暂不实现 R 图形设备，出图无需安装 R、TeX 或 Cairo。

[tikzDevice](https://github.com/daqana/tikzDevice) 的 `src/tikzDevice.c` 将绘制路径、裁切、文字度量、
位图和换页分成独立操作。以这些操作核对覆盖范围。HelixLang 已有路径、填充规则、裁切组、文字、公式与
SVG、HTML、PDF 和 PNG 输出。保留现有 `chart` 语义，Rust 调用示例见 `examples/grouped.rs` 和 `examples/hybrid.rs`。

混合位图与多页文档的调用方式见 [Rust 接口核对](design/17-library.md#位图与分页)。

## 现有边界

- 数据图表可以读取调用方的采样列，也可以用数组表达式在图稿中生成列。兄弟项目沿用 TSV 或 Newick 传入，尚未建立 Rust 库依赖。窗口缺行可按起点间距断开。数值列中混入空单元格或缺失值标识仍会报错。
- WOFF2 由离线工具生成。可变字体的其他轴、复杂整形、完整 PDF/UA 合规与多页归档没有纳入本次实现。
- 带描边或多于两个面的交错场景仍需自行拆分。光照、曲面采样与凸包留在外部。
- 自定义边界不处理含 `sin`、`cos` 的折线。任意闭合路径的通用方位锚点、动态坐标回调与运行时插件仍不开放。

## 不纳入近期计划

- 动画与时间轴。manim 的场景、动画与视频编码，TikZ 的 animations 库，CeTZ 的交互都依赖运行期或时间模型。HelixLang 的输出是一幅静态图的 IR，没有运行期；做动画会改变输出模型与语言定位，不放进现有路线。
- 通用自动布局。TikZ 的 graphdrawing（Lua，三万多行）、mindmap、automata、circuits 等属于程序式布局。现有定位是坐标由调用方或文件决定，树布局只作为 `tree` 这一类显式数据的专有算法；通用图布局不做。
- 完整 TikZ 兼容与 TeX 宏。`HELIXLANG.md` §1 与 §2.7 已定；参考项目只用来核对语义与取舍，不新增 TeX 解析或宏展开。
- 通用插件与库加载。固定键表、固定调色板与固定箭头表让诊断能报最近键名、输出能逐字节比对。若开放扩展，需要先定一套声明式接口与兼容规则，不在近期。
- 内置图片与完整 SVG 渲染。风格、渐变、文字仍由本语言的图元表达；外来 SVG 只考虑路径子集，外部图片与 `<use>` 不带入。
- 渲染端的表达式求值。图稿编译时完成计算和语句展开。HelixExpr 的条件选择和 Lambda 在表达式内求值。图表接收采样后的列，采样位置由调用方或图稿中的数组显式给出。

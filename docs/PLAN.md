# 下一步计划

日常构建见[维护说明](maintenance/README.md)，工作流的结果见[推送与发布后核对](maintenance/README.md#推送与发布后核对)。
跨项目实验与范围见[长期规划](ROADMAP.md)。

## 接入 HelixDraw

HelixDraw 从 HelixLang `ba2885de` 提取了四个包。HelixLang 按[依赖关系](ARCHITECTURE.md#工作区依赖)
逐个接入 crates.io 上的子包，每次替换一个工作区成员。已接入 [HelixDraw 0.1.0](maintenance/README.md#更新-helixdraw)
的图元、几何和排版包。`helixlang::ir`、`helixlang::geom`、`helixlang::tips` 和 `helixlang::math` 的公开路径不变。

HXS 语法、表达式求值、图稿编译和来源位置留在 HelixLang。
从 HelixTeX 的解析结果到排版节点的转换仍在 `helixlang-engine/src/math/` 的
[`tex.rs`](../crates/helixlang-engine/src/math/tex.rs) 和 [`fragment.rs`](../crates/helixlang-engine/src/math/fragment.rs)。

单独检查图元、几何、排版和写出端的测试已迁入 HelixDraw。
需要 HXS、HelixTeX 原文、`Figure` 或命令行的检查留在[宿主测试](maintenance/README.md#按能力查测试)。

- [x] 图元。原生和 WASM 锁定同一份 `helixdraw-ir`。从锁定的包读取字体和许可，正文子集的生成脚本随字体在 HelixDraw 维护。
- [x] 几何。原生和 WASM 共用 `helixdraw-geometry` 的路径、箭头和图元边界算法。
  技能包的[配色表](../skills/helixlang/references/palette.md)从锁定的包生成，逐色核对 SVG 填色。
- [x] 排版。`helixlang-engine` 将解析结果交给 `helixdraw-typeset`。原生和 WASM 共用正文、公式、列表和表格的排版。
  [编译包测试](../crates/helixlang-engine/src/math/tests.rs)核对运算符两侧的显式间距，[片段测试](../tests/writers/fragments.rs)核对字盒和基线。
- [ ] 写出。用 `helixdraw-render` 替换 `helixlang-render`，核对 `png` 特性、各格式的写出接口和分发许可。

每步先比较提取以来两边的修复和测试。切换后更新原生和 WASM 的 `Cargo.lock`，
移除对应的本地实现与 `release.toml` 中的版本替换规则。用[特性检查](../tools/check_features.py)核对依赖来源和分层。

在没有相邻仓库的目录做[完整核对](maintenance/README.md#完整核对)和[解包检查](maintenance/README.md#发布前核对)。
用 WASM 重绘手册插图并核对[金样](../tests/golden/topics.tsv)。对[示例图](examples/README.md)逐字节比较切换前后的
SVG、HTML、PDF 和 PNG。终端的纯文本和彩色模式下，比较基因组大小图的输出和其余六张图的公式诊断。

### 积分号右下标

- [ ] 在 HelixDraw 修复积分号右下标的斜体修正，发布后再[更新依赖](maintenance/README.md#更新-helixdraw)。

用 `draw math([0,0],q(\int_0^1),size=20);` 复现。相对公式基线左端，`9fc797a6` 中下标 `0` 的横坐标为 11.1112，
`helixdraw-typeset` 0.1.0 中为 20.0002，与上标 `1` 对齐，向右偏移约 8.89 个逻辑像素。两次画框尺寸相同。
独立公式写成 `\int\nolimits_0^1` 也会偏移。改为 `\int\limits_0^1` 或设 `inline=true` 时，两个数字的横坐标都与原来相同。

[运算符排版](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-typeset/src/engine/operators.rs)用 `RaiseBox` 将积分号沿纵向居中后，
[上下标排版](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-typeset/src/engine/scripts.rs)没有取得字形的斜体修正量。

复测时从 `Item::Math` 的 `parts.pixels(size)` 读取两个 `MathPart::Glyph` 的横坐标。
检查独立公式的右下标向左收回一个斜体修正量，上标位置不变。再核对上下限和行内公式的位置。
用 [ex-compass.hxs](../skills/helixlang/templates/ex-compass.hxs) 中字号 13 的定积分和
[ex-stress-07-formulas.hxs](../skills/helixlang/templates/ex-stress-07-formulas.hxs) 中字号 20 的反常积分复测整图。

## 公式与图注

先用已发布的 HelixTeX 0.1.2 移除兼容代码，核对公式中的中文。新增命令先用开发版联测。
沿用[片段的分工](ARCHITECTURE.md#latex-片段)。只有 `helixlang-syntax` 直接调用 HelixTeX。
`math` 省去公式定界符，`chem("H2O")` 是 `latex(q(\ce{H2O}))` 的简写。数字和单位也从 `math`、`latex` 输入，
不增设 HXS 函数，也不在本仓库展开宏包。

### 先接入已发布的片段接口

HelixLang `b97e2600` 的原生和 WASM 锁文件都选用 0.1.0。在临时副本中换成 0.1.2，
用 `helixtex_next` 直接调用片段接口，工作区测试通过。另行启用的 [7 项测试](../tests/writers/latex.rs)也全部通过。

- [ ] 按[更新 HelixTeX](maintenance/README.md#更新-helixtex)把最低依赖版本和两份锁文件同步到 0.1.2。
  删除 `crates/helixlang-syntax/src/tex/` 下的 `compat.rs`、`compat/` 及相关的 `helixtex_next` 配置。
  用 `tools/check_features.py` 核对依赖来源和直接调用方。
- [ ] 将 7 项测试纳入默认运行。核对 `array` 的列宽、横线和短行，公式内 `\mbox` 的字号、字面及嵌套公式，
  再用中文图注中的错误命令检查 HXS 行列位置。同步[语言规范](HELIXLANG.md#公式内容与错误)和[文字分册](spec/text.md#公式命令)。
- [ ] 让 `tools/math_notices.py` 从锁定的注册表包读取宏包源文件和许可。调整语法包的许可字段与 `tools/check_packages.py`，
  解包核对桌面包和技能包中的 `MATH-LICENSES.txt`。清理 README、维护说明和设计记录中指向兼容目录的链接。

### 公式里的中文

联测 0.1.2 时，给图稿传入含有「对照组」三个字的字体，`text("对照组")` 能导出 PDF 和 PNG。
改用 `math(q(\mbox{对照组}))` 后，两个写出端都找不到 `CJK-Regular`。原生 SVG 从本机字体取得轮廓，WASM 则保留 `<text>`。

- [ ] 用这两种写法核对[字体与缺字](spec/output.md#字体与缺字)。公式缺少中文字形时，优先取图稿指定的正文字体，
  量宽、画框和写出共用同一字形。原生与 WASM 都只用内置字体时，公式缺字应在生成 IR 前给出相同的诊断。
  开发版另用 `\text{对照组}` 复测。

### 用开发版核对新写法

分别用 0.1.2 和[临时路径覆盖](design/21-latex-fragments.md#跨仓库核对)接入的 HelixTeX `8bf38d6` 构建 WASM，
两次都通过了现有 432 幅图的比对。开发版有两项原生测试失败，原因是测试仍预期 `\text` 报错。

- [ ] 先在 `helixdraw-typeset` 核对围框节点。用 HelixTeX 开发版联测 `\boxed{x}` 时，SVG 与 `x` 相同，PNG 报空路径。
  Tectonic 用 10 pt 的 `article` 和 `amsmath` 测得加框后宽度增加 6.8 pt，上高和下深各增加 3.4 pt。
  用已有 IR 矩形画四边，再用 `\boxed{\frac{1}{2}}^2` 检查上标和自动画框。编译包遇到未实现的围框类型应报错。
- [ ] 在 `helixlang-engine` 转换节点时保留文字组的作用域。`\mathbf{a\text{b}c}` 目前三个字母都加粗，只有 `a` 和 `c` 应加粗。
  对照 `p_{\text{adj}}` 和 `p_{\mbox{adj}}`，只让前者的文字随下标缩小。接入新版时改用 `\textstyle \textcolor{red}{x}` 检查完整命令名和错误位置。
- [ ] 用现有数组排版核对 `gathered` 的逐行居中和 `alignedat` 的列对。后者与 `aligned` 对照，列对之间应无额外间距。
  补齐短行和多余的 `&` 两种用例。
- [ ] 用 `\qty{37}{\degreeCelsius}` 作轴标，用 `\ce{H2O}` 和量值同排作图注。开发版文档中的 25 条数字和单位示例都能解析，
  其中 `\ang{-1;2;3.4}` 的角分、角秒缺少字形。核对 `U+02B9`、`U+02BA` 的宽度与轮廓，确保 SVG、PDF 和 PNG 都能画出。
  用 `latex(q(对照 $\unit{\doesnotexist}$))` 核对原生与 WASM 的诊断都指向 `\doesnotexist`。

每组先补[图稿对照](../tests/writers/fragments.rs)，在相同数学样式下比较 `math` 和带定界符的 `latex`。
清空 IR 中的公式原文后，SVG、HTML、PDF 和 PNG 应保持不变，终端仍明确报告不支持公式。
等相应接口发布后，再用注册表包复测新图和原有图，核对随包分发的宏包源文件和许可，更新两份锁文件和支持范围。

## 需要实际图稿再决定的接口

- 从树节点连接到公式时，`math` 本身没有具名锚点。若出现这种图稿，先明确公式名的作用域和需要的锚点。
- `rect`、`circle` 和 `ellipse` 有[方位锚点](spec/nodes.md#锚点)。要让 `on_path` 接受形状名，
  还需确定周长比例从哪里起算、沿哪一方向增加，以及与同名路径如何区分。

## 大规模系统发育树

本轮暂缓，保留以下核对项目。

用 necom 的 Forest 和 SVG 输出核对叶序、枝长与注释。通过[外部树接口](INTEGRATIONS.md#直接绘制外部树)读取已有节点。NHX 由 necom 解释，保留其 TeX 出口。

- [ ] 按叶行分页或分块，沿用同一横向比例，核对跨页枝条连续、标签无遗漏或重复。用一万叶平衡树、梳状树与多分叉树验证。
- [ ] 十万叶概览可省略标签并局部栅格化，百万叶按子树折叠。记录耗时、峰值内存和输出尺寸。
- [ ] 对照 necom 的 `visual.rs` 核对 NHX 注释、节点标记、子树背景和叶注。对照 `svg.rs` 核对比例尺。
- [ ] 以同一批 Newick 输入运行 necom 和 Tectonic，区分生成 TeX、编译、查看成品三个阶段的限制。

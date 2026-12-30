# 23 公式排版包的依赖边界

本文记录当时的实现。公式写出和字体的现行分工见[第 24 篇](24-formula-ir.md)。

[第 22 篇](22-native-math.md)记录了从 RaTeX 迁出时的选择。HelixTeX 独立发布后，
需要重新确定三件事。谁解释 TeX 节点，谁保存排好的公式，各写出端依据哪一份数据绘制。

## 结论

保留五个包。engine 依赖 math 和 syntax，math 和 syntax 互不依赖。
engine 负责把 TeX 解析树转换为排版节点，math 只接收节点。直接构造的下标和分式也能用同一套排版算法，
无需引入 HelixTeX。把转换移入 math 会让只用节点的调用方也编译解析器。

本轮在现有包内合并颜色和字体访问，增加[一次排版、多次取用](#单条公式的接口)的入口。
[整图对照](#整图怎样取得排版结果)发现，按源码查找会把两个无源码的公式混淆，按下标查找会在图元重排后取错。
公开的 `Figure` 和 `Item::Math` 保持原样，整图 SVG 仍按当前原文排版。

采用一个包边界前，先检查职责、依赖方向和公开接口，再验证输出和错误行为。
构建时间只在满足这些条件的候选方案之间比较。[方案 C](#四份副本)能减少单独编译 math 的依赖，
但点、颜色、公式专用部件和 Base64 没有共同的维护边界，暂不放入同一个新包。

## 判断边界的依据

用具体变更检查每个包需要知道哪些细节。若同一条规则在两个位置都要修改，先找出规则的维护者。
仅仅有两个类型包含相同字段，还要看单位、精度和约束是否相同。

| 变更 | 应由谁解释 | 其他部分需要知道什么 |
| --- | --- | --- |
| 增加一个已有符号的 TeX 别名 | HelixTeX 识别名称，转换入口选取字符与字形变体 | 排版接收已解析的字形，HXS 与写出端不判断命令名 |
| 改分式横线的位置 | math 决定公式内部几何 | engine 取得更新的尺寸，写出端照绘制顺序使用横线位置 |
| 修改标签锚点或旋转 | engine 结合图稿布局放置公式，figure 提供图元和坐标约定 | math 只给出相对于基线的局部布局 |
| 调整 SVG 数字格式或缺字回退 | SVG 写出端 | 排版不需要知道 XML 转义、系统字体搜索和位图编码 |
| 让化学式直接产生上下标 | 化学式编译代码构造排版输入 | math 能接受无 TeX 源码的节点，写出端不要求再提供 TeX |

最后两行是目标。当时的 [SVG 实现](../../crates/helixlang-render/src/svg/formula.rs)仍负责缺字回退，
[`chem` 的现有实现](22-native-math.md)仍生成公式字符串。将来即使能直接构造排版节点，
只要整图 SVG 还依赖 TeX 原文，化学式就无法在所有输出格式上绕过 TeX。
因此应当先验证无原文的公式能否写出，再决定要不要移动解析入口。

### 这些重叠应怎样处理

- 排版和图元共用 [Rgba](../../crates/helixlang-ir/src/style.rs)，四个通道都用单精度。
  各格式保留自己的透明度写法和舍入规则。
- [DisplayItem](../../crates/helixlang-ir/src/formula.rs) 和 [MathPart](../../crates/helixlang-ir/src/math.rs)
  都有字形、横线、矩形和路径，但坐标方向、原点和数值精度不同。应先确定哪份数据足以生成全部输出，
  再决定哪种表示只作为兼容接口。下文的[双精度对照](#从同一次排版生成两种结果)检验了其中一条转换方向。
- [排版节点](../../crates/helixlang-math/src/node.rs)已解析字形变体，可以直接构造。
  [转换入口](../../crates/helixlang-engine/src/math.rs)还要消除解析控制节点并处理别名。
  合并两棵树以前，至少要证明不需要源码的调用方仍能构造分式和上下标，也不会把解析专用节点交给布局算法。
- [通用路径](../../crates/helixlang-ir/src/geometry.rs)的 `Seg` 只有直线段和三次曲线段。
  公式轮廓还有二次曲线、移笔和闭合指令。统一路径前要说明轮廓分段和闭合信息在哪里保存，
  并核对转换后的坐标精度。类型名称相似不足以决定合并。

### 四个方案各自解决什么

| 方案 | 职责变化 | 仍需解决的问题 |
| --- | --- | --- |
| A | engine 负责连接两套独立接口，math 可直接排节点 | engine 了解符号变体，math 仍负责 SVG，且依赖完整的 figure |
| B | TeX 适配集中在 math，engine 无需理解解析树 | 仅用节点的调用方也引入解析器，math 同时管适配、布局和 SVG |
| C | figure 和 math 可以分别使用共享类型 | 试拆的 core 混合了基础值、公式输出协议和编码工具，转换和 SVG 职责未变 |
| D | 同时移动 TeX 适配并隔离 figure | 同时引入 B 的解析依赖和 C 的公共接口，仍未解决输出数据的归属 |

A 是继续实验的起点。B 有独立的设计理由，新增 TeX 字形变体时，可以在排版包内完成适配和字形选择，
不让图稿编译器了解这些细节。若先把 SVG 写出职责移出 math，再检查剩下的 TeX 适配与布局是否总要一起修改。
C 和 D 的共享包也要重划范围。比如 SVG 位图回退移走后，math 对 Base64 的需求便不再成立。
用当前的导入清单决定长期接口，可能把临时需要的辅助函数固定在公共包里。

## 验证问题

1. 把 TeX 树到排版节点的转换移入公式包，编译包可以只调用公式入口。
   检查公式包是否多编了解析器，以及修改转换后哪些测试程序要重建。
2. 公式包只需要图元包的一小部分。试将这部分移到无依赖的基础包，图元包从原路径转出。
   如果普通图形变化不再引起公式包重编，还要检查整库构建和 HXS 语法包是否同样受益。
3. 同一条公式的绘制部件和 SVG 片段可以从同一次排版产生。比较直接复用公开部件与保留内部精度的结果。
   以尺寸、部件顺序、片段正文和错误位置为判据，另查调用方修改图元时的约定。

各方案先独立试，再组合验证。记录编译范围、冷构建和已有产物下的重编译。
测试通过只说明样例兼容。若把依赖从一个包移到另一个包，需同时列出新增的成本。

## 现有的依赖和调用

基线为 `6fb69990`，解析器为 crates.io 的 `helixtex 0.1.0`。下文省略包名前缀 `helixlang-`，
根包仍写作 `helixlang`。表中只列 Helix 系列的普通直接依赖。每行从使用方读到它依赖的包，
同一行的包没有先后顺序。

| 使用方 | 直接依赖 | 这条依赖用在哪里 |
| --- | --- | --- |
| [figure](../../crates/helixlang-figure/src/ir/mod.rs) | helixexpr | `Figure.bindings` 保存表达式值，包还转出 `expr` |
| [syntax](../../crates/helixlang-syntax/src/lib.rs) | figure、helixexpr | 解析 HXS 时使用字体、路径、标记、颜色和表达式 |
| [math](../../crates/helixlang-math/src/lib.rs) | figure | 输入样式和颜色，返回尺寸和绘制部件，另用 Base64 编码位图 |
| [engine](../../crates/helixlang-engine/src/math.rs) | figure、syntax、math、helixexpr、helixtex | 编译图稿，解析 TeX 并将其转换成排版节点 |
| [helixlang](../../src/lib.rs) | engine、figure、helixexpr | 转出公开接口，按图元写出各种格式 |

单看一条 `draw math`，[编译入口](../../crates/helixlang-engine/src/compile/emit/math.rs)先取得公式的尺寸和部件，
再把它们和源码放进 [`Item::Math`](../../crates/helixlang-ir/src/item.rs)。
调用时由 engine 进入 math。构建时先有 math，engine 才能使用它。syntax 与 math 互不依赖，
这只说明两者可以分别构建。HXS 语法处理和公式排版在编译过程中承担不同工作。

## 四份副本

每份都从同一个提交导出。两个变量分别是 TeX 转换代码的位置和共享类型的位置。
表中 `core` 仅指试验副本里无依赖的 `helixlang-core`。

| 方案 | 解析和转换 | math 的普通直接依赖 | engine 直接依赖 helixtex |
| --- | --- | --- | --- |
| A 现状 | engine | figure、ttf-parser | 是 |
| B 只移动转换 | math | figure、ttf-parser、helixtex | 否 |
| C 只抽出共享类型 | engine | core、ttf-parser | 是 |
| D 两处都改 | math | core、ttf-parser、helixtex | 否 |

B 和 D 将 [math.rs](../../crates/helixlang-engine/src/math.rs) 的非测试部分移到 math 的 `tex` 模块。
字符串入口调用包内接收 `&[Node]` 的入口。engine 的 `math` 模块只转出这些函数和类型，原有接口测试留在 engine。
转换仍要解析符号别名、选择字形变体并拒绝残留的解析控制节点。换了文件以后，构造第二棵树的工作量没有减少。
[直接构造分式](../../crates/helixlang-math/src/tests.rs)仍可绕开字符串解析，但编译 B 和 D 的 math 都会构建 HelixTeX。

C 和 D 将 [P](../../crates/helixlang-ir/src/geometry.rs)、[Rgba、mix 和 Anchor](../../crates/helixlang-ir/src/style.rs)、
[公式图元及其方法](../../crates/helixlang-ir/src/math.rs)和 [Base64](../../crates/helixlang-render/src/svg/base64.rs)
移到 core。figure 和 math 都依赖 core，figure 保留原路径的转出。字体、普通路径、形状、`Item` 和 `Figure` 留在 figure。
为让原来的调用跨包通过，副本将 `P::is_finite` 和 `MathPart::geometry_is_finite` 改为公开方法。
Base64 是 [SVG 位图回退](../../crates/helixlang-render/src/svg/formula.rs)用到的最后一处辅助函数。若将来移走 SVG 写出逻辑，
需重新检查它的归属。这里只试构建边界，未给第六个包配置发布流程。

### 依赖图和重新编译的范围

在各副本分别将 `PKG` 设为下表列名对应的完整包名。按包名与版本去重，包含入口包、普通依赖和构建依赖。

```sh
cargo tree --locked --offline -p "$PKG" --edges normal,build --no-dedupe --prefix none --format '{p}' | sort -u | wc -l
```

| 方案 | math | syntax | engine | helixlang |
| --- | ---: | ---: | ---: | ---: |
| A | 38 | 38 | 53 | 97 |
| B | 39 | 38 | 53 | 97 |
| C | 3 | 39 | 54 | 98 |
| D | 4 | 39 | 54 | 98 |

C 和 D 切断了 math 经 figure 到 HelixExpr 的依赖。完整应用仍需要图元和表达式，新增的 core 也要构建。
syntax 仍通过 figure 调用字体、几何和标记代码。只移动点和颜色无法移除这些调用。

先用下列命令生成各包的库测试程序。连续运行到没有新的编译产物，再分别给下表的一个文件追加一行注释，
每次换一个编号，测三次后还原文件并重建。统计 Cargo 的 `compiler-artifact` 消息中
`fresh=false` 且 `profile.test=true` 的本项目目标，排除普通库和第三方包。这里没有运行集成测试。

```sh
cargo test --locked --offline --workspace --lib --no-run --message-format json
```

| 修改位置 | A | B | C | D |
| --- | ---: | ---: | ---: | ---: |
| figure 的 `palette.rs` | 5 | 5 | 4 | 4 |
| math 的 `spacing.rs` | 3 | 3 | 3 | 3 |
| TeX 转换所在文件 | 2 | 3 | 2 | 3 |

改调色板时，C 和 D 都省去 math 的重建。改数学间距时四份都重建 math、engine 和根包。
将转换移到 math 后，改转换也会重建这三个包。若转换留在 engine，只重建 engine 和根包。
注释改动测的是 Cargo 判定失效的范围，无法代表修改公开类型后的编译时间。

### 冷构建

Linux x86_64，Rust 1.100.1。每次用新的空目录作为 `CARGO_TARGET_DIR`，依赖源码已在本地，
不清操作系统的文件缓存。串行执行各轮，单次命令允许 8 个构建任务。记录从启动 Cargo 到进程退出的秒数。
单包按 ABCD、DCBA、CADB 的顺序各跑三次，整库只比较 A 和 D，顺序为 AD、DA、AD。

```sh
CARGO_TARGET_DIR="$(mktemp -d)" cargo test --locked --offline --lib --no-run -j 8 -p helixlang-math
CARGO_TARGET_DIR="$(mktemp -d)" cargo test --locked --offline --lib --no-run -j 8 --workspace
```

| 构建范围 | 方案 | 三次耗时（秒） | 中位数（秒） |
| --- | --- | --- | ---: |
| math | A | 6.969、7.009、6.976 | 6.976 |
| math | B | 6.852、7.006、6.912 | 6.912 |
| math | C | 1.916、1.895、1.845 | 1.895 |
| math | D | 1.876、1.857、1.865 | 1.865 |
| 工作区全部库测试程序 | A | 12.086、12.406、12.390 | 12.390 |
| 工作区全部库测试程序 | D | 12.519、12.104、12.284 | 12.284 |

C 相对 A 的单包中位数减少约 73%。B 与 A、D 与 C 的单包耗时范围相交，
单独移动转换没有显示出稳定的提速。整库两组读数也相交。这里没有计入集成测试的链接时间和测试执行时间，
也没有测量日常热构建能节省多少秒。

### 副本验收

在仓库外用 `git archive 6fb69990` 导出副本，避免独立 WASM 清单向上找到另一个工作区。
修改副本的依赖和成员后分别更新根目录和 WASM 的锁文件，保持外部依赖版本不变。
以下命令使用本地已下载的依赖，最后两条在 C 和 D 上执行。

```sh
cargo test --locked --offline --workspace
cargo build --locked --offline --manifest-path skills/helixlang/maintain/wasm/Cargo.toml --target wasm32-unknown-unknown --target-dir target
node skills/helixlang/maintain/verify_golden.mjs --wasm target/wasm32-unknown-unknown/debug/hxswasm.wasm
```

B、C、D 的原生工作区测试各通过 2,761 项，忽略 11 项。C、D 的调试版 WASM 各匹配 429/429 张手册金样。
这些副本只验证源码和输出，未验证新包在注册表中的发布顺序、第三方调用方的全部用法或正式版 WASM 的体积。

## 从同一次排版生成两种结果

另取一份 A，保持两条原入口作为对照。将 `typeset` 中遍历绘制列表的部分提成接受
`&DisplayList` 和字号的函数。试验入口只调用一次 `formula`、`box_of` 和 `to_display_list`，
然后把同一份列表分别传给部件转换和 [`svg::fragment`](../../crates/helixlang-render/src/svg/formula.rs)。
保留两个原入口各自的上升量算法。部件使用列表高度，SVG 使用根盒高度。
[展平过程](../../crates/helixlang-math/src/to_display.rs)会为某些接近零高度的盒子扩展可见范围。

输入取自 [HelixTeX v0.1.0 的共同测试清单](https://github.com/wang-q/helixtex/blob/v0.1.0/tests/grammar/shared.tsv)。
逐行取第三列，按原测试将 `␀`、`␊`、`␉` 分别还原为空串、换行和制表符。
每条用两种样式、两个字号和 `Rgba::with_alpha(0.1, 0.23, 0.77, 0.41)`。
成功时比较 `Typeset` 的完整调试文本、SVG 正文、四项视口值和上升量。失败时分别比对两个入口的完整错误字符串。

第二次对照只替换 SVG 内置字形轮廓使用的三个数，横坐标取 `at.x`，纵坐标取
`metrics.ascent - at.y`，字号取 `MathPart::Glyph.size`。字面和字符仍按原列表选择。
横线、矩形、其他路径与缺字回退路径的实现不变。表中最后一列按整条公式的 SVG 正文是否变化计数。

| 字号 | 样式 | 成功 | 拒绝 | 共用双精度列表后有差异 | 用公开部件还原字形后有差异 |
| ---: | --- | ---: | ---: | ---: | ---: |
| 12.5 | 行内 | 472 | 273 | 0 | 151 |
| 12.5 | 展示 | 472 | 273 | 0 | 154 |
| 18 | 行内 | 472 | 273 | 0 | 184 |
| 18 | 展示 | 472 | 273 | 0 | 185 |

四组共 1,888 次成功和 1,092 次拒绝。只替换字形参数就有 674 份 SVG 正文变化。
[第 22 篇的精度对照](22-native-math.md#字体和-svg-的试换)记录了具体的末位差异。
两次实验所用语料不同。这里比较文本，没有把这些变化解释为同等数量的可见像素差异。

同时要两种结果时，可以只排一次。把这个做法用于整张图还缺一步。
[SVG 写出端](../../crates/helixlang-render/src/svg/mod.rs)读取当前的公式原文、颜色、样式和字号，
[PDF](../../crates/helixlang-render/src/pdf/text.rs) 与 [PNG 的光栅化模块](../../crates/helixlang-render/src/raster/mod.rs) 读取部件。
[现有测试](../../tests/svg.rs)会在编译后修改原文，或者给公式和部件设置不同颜色。
若直接保存首次生成的 SVG，修改后的原文和颜色会被忽略，单独生成 PDF 时也会多做一次 SVG 序列化。
本实验没有在图元上加缓存，也没有测量保留两份绘制数据的内存开销。

## 单条公式的接口

从 `512130ab` 继续试验。[字符串入口](../../crates/helixlang-engine/src/math.rs)接收原文，
[节点入口](../../crates/helixlang-math/src/lib.rs)接收已经确定字形变体的节点。
两者的 `prepare` 都返回 `Prepared`，其中只有双精度绘制列表和根盒的基线。
颜色和样式在排版时确定，字号在取用时指定。只要一种结果时仍可直接用原来的 `typeset` 或 `fragment`。

```rust
use helixlang::{MathStyle, Rgba, math};

let ink = Rgba::rgb(0., 0., 0.);
let formula = math::prepare(r"\frac{1}{2}", ink, MathStyle::Display)?;
let parts = formula.typeset(18.);
let svg = formula.fragment(18.);
```

[部件转换](../../crates/helixlang-ir/src/formula.rs)以列表高度为基线，纵坐标向上。
[SVG 片段](../../crates/helixlang-render/src/svg/formula.rs)保留根盒上升量，纵坐标向下。
例如把 `x` 的高度和深度都压成零，根盒的上升量为零，可见字形仍有高度。
[零高度回归测试](../../tests/svg.rs)分别检查这两个量。

[字体表](../../crates/helixlang-ir/src/math_font.rs)将字面、文件名和内嵌字节放在一起维护。
列表保存 `FontId`，输出公开的字形部件时才生成字面字符串。
SVG 和 PNG 按字面共用首次解析的内嵌字体。PDF 借用文件字节交给 `Font::from_bytes`，
后者仍为自己持有的字体复制一次。外部调用方仍可通过 `font_bytes` 取得独立副本。

按上文四组参数复测 2,980 次，另在一张图里放入旋转 23 度的分式和带上花括号的加法式。
比较部件调试文本、片段、两入口的错误和整图 SVG、PDF、两倍 PNG，合计 9,201,375 字节逐字节相同。

## 整图怎样取得排版结果

在副本里把直接构造的节点放在前后两条普通公式之间。用相同内容的 TeX 生成对照图，
只替换中间图元的源码、尺寸和部件。SVG 试验入口在绘制中间图元时从 `Prepared` 取片段。
PDF 和 PNG 照常使用部件。取行内和展示两种样式、12.5 和 18 两个字号、左中右三个锚点、
0 度和 23 度两种旋转，透明度为 0.41。每种内容各有 24 组。

| 中间图元 | SVG | PDF、PNG |
| --- | --- | --- |
| 直接构造下标的 `H_2O` | 24 组相同 | 24 组文件相同 |
| `\left(\frac{\hat{x}}{b}\right)` | 24 组相同 | 24 组文件相同 |
| 汉字“汉”和表情“🙂” | 48 组相同 | 48 组缺少 `CJK-Regular` 的错误相同 |

第一种试法用原文、颜色和样式匹配已排好的公式。改回非空原文后可重新解析，但同色同样式的
`a` 和 `b` 都用空串表示无原文时，实测写出两次 `a`，没有 `b`。
第二种试法给写出端传入只读的 `(&Item, &Prepared)` 对，按图元引用匹配。
96 组对照仍相同，两个无原文的公式也各出现一次。交换图元后用旧下标重新配对会画错，
让排版结果跟随图元交换才恢复一致。这两种试验入口都没有加入公开 API。

另取一张只含 `\frac{x_i^2}{\sqrt{b}}+\alpha` 的图，在解析、节点排版和片段生成入口计数。
试验组单独准备同一条公式、取部件，复用对照图的放置参数和部件。表中各行独立计数。

| 操作 | 解析次数 | 排版次数 | 生成 SVG 片段次数 |
| --- | ---: | ---: | ---: |
| 现有编译入口再写 PDF | 1 | 1 | 0 |
| 接着写 SVG 和 PNG | 1 | 1 | 1 |
| 试验组准备公式、取部件再写 PDF | 1 | 1 | 0 |
| 接着复用排版写 SVG 和 PNG | 0 | 0 | 1 |

在本机按 `size_of_val` 加上绘制列表和路径指令向量的容量乘以元素大小，估算保留布局的额外空间。
745 条输入各取两种样式，944 份成功结果共 810,304 字节，中位数 312 字节，最大 23,664 字节。
这里不计分配器开销、索引、源码和已有的图元部件。字号不影响保留的列表。

在 release 模式下，每轮把 745 条输入以展示样式、18 像素跑八遍，交替执行两种调用顺序。
去掉首轮后七轮的中位数，分别调用两次原入口为 128.36 毫秒，复用一次排版为 115.73 毫秒。
拒绝的输入在前一组检查两次，在后一组检查一次。这组读数只代表同时要求两种结果的调用。

## 兼容边界

[整图测试](../../tests/svg.rs)在编译后改变原文、字号、样式、整体颜色或部件颜色。
改原文、样式或整体颜色要重新准备公式。只改字号可以复用列表，但原图元仍保留调用方指定的锚点和尺寸。
直接往公开枚举里加必填字段会使现有构造表达式无法编译。按空串或图元下标另存一份结果也无法保证对应关系。

化学式改用直接节点时，应让无源码的公式在构造时就持有自己的排版结果，移动和复制时一同带走。
若采用新图元变体，还要单独检查外部调用方穷举匹配的兼容性，以及分组、裁剪和源映射。
当时 `chem` 仍生成 TeX。SVG 的缺字回退也留在 math，单独使用公式片段的调用方不必引入整图写出端。

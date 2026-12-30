# 23 公式排版包的依赖边界

[第 22 篇](22-native-math.md)记录了从 RaTeX 迁出时的选择。本篇检查 HelixTeX 独立发布后，
改一次公式、改一次普通图形分别需要重编哪些包。先保留现有的字符串入口和直接传节点的入口。

## 结论

如果先解决单独开发公式时的编译开销，优先试行[方案 C](#四份副本)。它把 math 的构建范围从 38 个包缩到 3 个，
保留 engine 到 math 的依赖方向。整库构建没有测出同样的收益。若日常始终运行整个工作区的测试，
目前的测量不足以支持单为提速就多发布一个包。

TeX 转换放在哪个包、SVG 能否复用排版结果是两个独立问题。先保留转换位置。
若需要让外部调用方单独依赖 math 就能输入 TeX，再采用 D。SVG 可以共用双精度绘制列表，
直接从现有图元恢复字形位置会改变片段正文。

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
再把它们和源码放进 [`Item::Math`](../../crates/helixlang-figure/src/ir/item.rs)。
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

C 和 D 将 [P](../../crates/helixlang-figure/src/ir/geometry.rs)、[Rgba、mix 和 Anchor](../../crates/helixlang-figure/src/ir/style.rs)、
[公式图元及其方法](../../crates/helixlang-figure/src/ir/math.rs)和 [Base64](../../crates/helixlang-figure/src/base64.rs)
移到 core。figure 和 math 都依赖 core，figure 保留原路径的转出。字体、普通路径、形状、`Item` 和 `Figure` 留在 figure。
为让原来的调用跨包通过，副本将 `P::is_finite` 和 `MathPart::geometry_is_finite` 改为公开方法。
Base64 是 [SVG 位图回退](../../crates/helixlang-math/src/svg.rs)用到的最后一处辅助函数。若将来移走 SVG 写出逻辑，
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
然后把同一份列表分别传给部件转换和 [`svg::fragment`](../../crates/helixlang-math/src/svg.rs)。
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
[SVG 写出端](../../src/render/svg/mod.rs)读取当前的公式原文、颜色、样式和字号，
[PDF](../../src/render/pdf/text.rs) 与 [PNG](../../src/render/png.rs) 读取部件。
[现有测试](../../tests/svg.rs)会在编译后修改原文，或者给公式和部件设置不同颜色。
若直接保存首次生成的 SVG，修改后的原文和颜色会被忽略，单独生成 PDF 时也会多做一次 SVG 序列化。
本实验没有在图元上加缓存，也没有测量保留两份绘制数据的内存开销。

## 落地顺序和验收条件

1. 若采用 C，先保留 figure 的公开路径和 `Item::Math` 的字段。把新包加入默认测试范围，
   更新[依赖检查](../../tools/check_features.py)、[解包检查](../../tools/check_packages.py)、两份锁文件和[发布配置](../../release.toml)。
   确认 math 的普通依赖只剩共享包和 ttf-parser，调色板改动不再重建 math。
   检查新增公开方法是否必要，避免把 SVG 辅助函数变成长期公开接口。
2. 单独处理公式入口。保留 [Node](../../crates/helixlang-math/src/node.rs) 接收已解析字形的能力，
   供[化学式后续改造](22-native-math.md)使用。若采用 D，原字符串入口的类型、错误字节位置、
   命令检查和排版输出都要通过现有测试。不要通过把 `ParseNode` 当成唯一输入来省去转换。
3. 单独处理 SVG。先用同一列表生成部件和片段做对照，再决定如何跨越编译和写出的时间间隔。
   在保留[图元修改约定](../HELIXLANG.md#公式内容与错误)的前提下，分别核对原文、颜色、字号和样式变化，
   测量只写 PDF、只写 SVG 和多次写出时的排版次数及内存占用。只有这几组都核对后才考虑改变图元存储。
   不用重录金样消除精度差异。

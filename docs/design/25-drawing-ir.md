# 25 绘制图元和整图的边界

[第 24 篇](24-formula-ir.md)让写出端从图元读取公式。公式排版包仍依赖整图，构建时会带上
HelixExpr、形状锚点和路径量算。本轮检查只构造绘制指令需要哪些类型。

## 候选方案

| 方案 | 判断方法 |
| --- | --- |
| 整个 `ir` 目录移入新包 | 检查 `Figure` 中的绑定、形状、字体和散点模板能否脱离原包 |
| 以 `Item` 为界 | 只依赖绘制包的程序应能构造图元、遍历分组、读取公式并检查几何 |
| 只拆公式和颜色 | 对照第 23 篇的方案 C，检查普通文字、路径和公式能否由同一个包描述 |

采用第二种方案试拆。整图保留在 figure，名称对应的 `Place` 可查形状锚点，
`Figure.bindings` 可取求值结果。图元按原有顺序放入 `Figure.items`，跨包时不转换或复制。

## 验收

1. 在副本中直接移动目录，检查编译错误，再按依赖分配类型。
2. 单独测试绘制指令和公式排版。两者的依赖树都不应出现 figure、HelixExpr、HelixTeX 和写出端。
3. 核对文字、箭头、散点与公式，检查原有导出路径和图元类型能否直接复用。
4. 核对工作区、各格式金样、WASM 和打包后的测试，检查字体与许可只随所属包分发。

## 试拆结果

以 `558027d3` 为对照，在副本中将 `helixlang-figure/src/ir` 原样移作新包源码。
编译器报告 9 处引用错误，涉及正文字体、数学字体、形状、散点轮廓、默认箭头尺寸和表达式值。
按下表划分后，副本通过工作区编译。第 23 篇只拆公式和颜色的做法仍需借助 figure 才能表示一个普通图元。

| 内容 | 所属包与依据 |
| --- | --- |
| [绘制图元](../../crates/helixlang-ir/src/item.rs) | ir 定义 `Item`、坐标、样式、绘制命令和嵌套组。字形和轮廓可以直接读取 |
| [整图](../../crates/helixlang-figure/src/ir/mod.rs) | figure 用 `Vec<Item>` 保存绘制次序。名称与表达式绑定供编译器和宿主查询 |
| [字体](../../crates/helixlang-ir/src/font.rs) | `Face` 的度量方法和 `Cut` 的选字方法需要 `Font`。类型、度量、内置字节和许可一起移动，原来的方法调用不变 |
| [散点](../../crates/helixlang-ir/src/marker.rs) | figure 按名称和选项生成局部轮廓。ir 保存轮廓、局部坐标轴和各点位置，按需展开图元 |
| [箭头](../../crates/helixlang-ir/src/tips.rs) | 默认箭头的尺寸属于 `Tip::head`。沿路径定位、缩短路径与计算切线留在 figure |

## 依赖和验证

表中只列工作区包之间的直接依赖。箭头尖和普通图形的路径计算仍由整图包提供。
根包与编译包经 figure 转出绘制类型。两处转出与 ir 使用相同的 Rust 类型。

| 包 | 直接依赖 |
| --- | --- |
| helixlang-ir | 无 |
| helixlang-figure | ir |
| helixlang-math | ir |
| helixlang-syntax | figure |
| helixlang-engine | figure、math、syntax |
| helixlang | engine、figure |

`cargo tree --locked -p helixlang-math` 只有 math、ir 和 ttf-parser。
[依赖检查](../../tools/check_features.py)同时检查原生和 WASM 构建，并拒绝 math 或 ir 引入 HelixExpr。
[图元测试](../../crates/helixlang-ir/tests/drawing.rs)独立检查透明组中公式的坐标、非有限值与散点通道。
[跨包测试](../../crates/helixlang-figure/tests/drawing.rs)核对图元数组移入整图前后首地址相同。

整图的 `bindings` 仍使用 HelixExpr。只依赖 ir 可以构造图元，调用现有整图写出接口仍需 `Figure`。
另设一个通用整图类型会重复存放画布和分层数据，本轮保留现有接口。

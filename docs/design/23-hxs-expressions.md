# HXS 接入 HelixExpr 与变量迁移

本文记录生产接入方案。当前图稿仍按[语言规范](../HELIXLANG.md#29-变量)编译。下文标为
`text` 的新图稿是切换后的验收输入，`helixexpr` 代码块可单独交给 `hxe -E` 求值。

## 已定范围

切换后，图稿只用 HelixExpr 的 `表达式 as @名字` 绑定变量。删除 HXS 的
`let 名字 = 表达式;`，不保留别名、自动回退或双语法开关。定长数组解构同样使用 `as`。
`@名字` 读取绑定，`@行:字段` 读取关联列表的键。变量和字段的拼写遵循
[公共文法](https://github.com/wang-q/helixexpr/blob/v0.1.1/docs/spec/syntax.md)。

这项决定适用于图稿变量。形状的 `name=`、路径名、样式定义和键值对中的等号继续由绘图语法解释。
调用方传入的变量、TSV 表和内置字体度量是输入，图稿可以直接读取它们。
Lambda 形参、循环迭代项和图块形参有各自的来源，不另加一条赋值语句。

数组按值传递，绘图重复改用[显式遍历](24-hxs-migration.md#一个数组画几次)。生产接入还需验证绘图语句之间的作用域、旧图稿的数值迁移和发行方式。
涉及现有写法的变化集中在一次有迁移说明的版本发布中。

## 从单位圆迁移

[单位圆图稿](../tutorials/01-a-unit-circle.hxs)用半径、圆心和角度计算圆上的点。现行写法节选如下。

```text
let cx = 250;
let cy = 270;
let r = 130;
let deg = 30;
let c = $( cos($deg) );
let s = $( sin($deg) );
let px = $( $cx + $r * $c );
let py = $( $cy + $r * $s );
```

迁移后可把两个分量一次绑定给两个名字。在图稿里读取这两个值时，坐标外层的逗号分开横坐标与纵坐标。

```text
250 as @cx;
270 as @cy;
130 as @r;
30 as @deg;
[@cx + @r * sin_deg(90 - @deg), @cy + @r * sin_deg(@deg)] as [@px,@py];
circle (@cx, @cy) r=@r;
circle (@px, @py) r=3 fill=accent;
```

将两条 `circle` 换成末尾不带分号的 `[@px,@py]`，用 v0.1.1 的 `hxe -E` 求得
`362.583302491977` 和 `335`。第二个圆的圆心应在大圆右上方，比大圆圆心高 65 个逻辑像素。
v0.1.1 有 `sin_deg`，没有 `cos_deg`。这里用余角的正弦表示余弦，浮点舍入可能与原式不同。
迁移整张图时还要检查切线端点，不能把原来按度计算的 `tan` 原样交给按弧度计算的同名函数。

## 绑定、结果和可见范围

按[公共绑定规则](https://github.com/wang-q/helixexpr/blob/v0.1.1/docs/spec/evaluation.md)，
先在旧环境计算左侧，再引入新名字。`as` 返回左侧的值，分号丢弃本条结果，已引入的名字仍可供后文使用。

```helixexpr
10 as @x;
@x + 2 as @x;
{ 3 as @x; @x * 2 } as @y;
[@x,@y]
```

结果为 `[12,6]`。第二条读取第一个 `x`，块内的 `x` 只在花括号内可见。
若第一条就写 `@x + 2 as @x;` 且没有输入 `x`，应在左侧引用处报未知名字。

```helixexpr
10 as @x;
(n => @n + @x) as @f;
20 as @x;
@f(1)
```

结果为 11。闭包保留定义时的绑定。把每次引用替换成最后一次出现的同名文本会得到错误结果 21。

建议按下表确定 HXS 的边界。公共表达式内部的分组、实参、分支、管道和短路规则均沿用公共库。

| 位置 | 名字可见到哪里 | 验收输入或结果 |
| --- | --- | --- |
| 图稿顶层 | 从绑定处到本次编译结束 | 两条绘图语句之间重新绑定，前一图元的位置保持不变 |
| 坐标分量、样式值、布局参数 | 每个嵌入位置单独求值，内部名字留在该位置 | 横坐标 `{ 2 as @t; @t + 1 }` 得 3，纵坐标不能读取块内的 `t` |
| 绘图组 | 可读外层，组内新增名字到组末结束 | 组内遮蔽半径，出组后仍读外层半径 |
| `each` 和图块实例 | 每轮迭代或每次调用各有局部环境 | 调换两个实例的顺序，再连续编译两次，局部值不串用 |
| 外部输入 | 同名局部绑定可遮蔽，不改调用方传入的数据 | 输入 `x=4`，执行 `@x + 1 as @x;` 后图稿读 5，下次编译仍从 4 开始 |

例如，下面两条绘图语句分别使用 10 和 30。第二次绑定需要在第一条绘图语句之后生效。

```text
10 as @x;
circle (@x, 0) r=2;
@x + 20 as @x;
circle (@x, 0) r=2;
```

顶层绑定要跨绘图语句保存。每行各调用一次独立程序的 `eval` 会丢失前一行的局部名字。
先用上例、闭包和解构验证跨语句的环境传递。若现有接口无法保留这些值，应在公共库补足宿主接口，
避免在 HXS 重写绑定优先级或闭包捕获。

## 解析与诊断

1. 在语句起点区分绘图语句和公共表达式。绑定可从数字、文本、数组、块、调用或管道开始。
   不能用搜索 ` as ` 或按行拆分来判断。绑定目标和分组由公共解析器识别。
2. 在坐标、样式和布局位置读取完整表达式。识别字符串、注释和成对括号后再判定外层分隔符。
   `draw (0,0) -- ++(max(10, @x), sqrt(36));` 中路径操作和坐标间的逗号归 HXS，调用里的逗号归表达式。
   测试中还要保留 `[shift=(10,0)]`、路径插值 `!0.5!` 和表达式比较 `!=`。
3. 逐个位置记录原文件与 UTF-8 字节范围。把表达式内的错误范围映回原图稿，再生成行列号。
   展开 `each` 或图块时保留定义处和调用处。用含中文和换行的输入核对首错，不能只比较错误文本。
4. 公共库完成绑定与求值，HXS 再检查绘图位置要求的类型、单位、有限性和范围。
   顶层 `2 as @x;` 可以没有程序结果。坐标必须有值，`null`、数组和没有结果要分别诊断。
   `{ 2; }` 按公共块规则得到 `null`，与独立程序 `2;` 没有结果的情况分开测试。

| 输入 | 应检查的行为 |
| --- | --- |
| `let r = 10;` | 切换后在旧关键字处报错，提示改写为 `10 as @r;` |
| `10 as r;` | 公共解析器报告缺少合法绑定目标 |
| `[1] as [@x,@y];` | 解构长度不符，不能给缺项补零 |
| `{ [["x",2]] as @row; @row:x } as @v;` | 内层分号留在块内，外层绑定得到 2 |
| `circle ([1,2],0) r=1;` | 数组求值成功，横坐标类型检查失败 |
| `circle (0,0) r=@missing;` | 指向未绑定的引用，保留原图稿位置 |

## 旧图稿与宿主接口

旧语法的逐项替换见[语法对照及旧图稿迁移](24-hxs-migration.md)。先按表达式、绘图参数、
文字和公式区分引用位置。全局替换 `$` 会误改文字、数学公式和插值。

删除图稿 `let` 不等于可以直接删除公开 Rust 接口。切换前单列 `calc`、`calc_syntax`、
`vars`、`substitute_lets_with` 和 `compile_with` 的调用方，记录保留、替换或移除的路径。
检查 CLI、WASM、技能包、编辑器语法、教程和站点示例。按[兼容约定](../COMPATIBILITY.md)提高
0.x 次版本号，在变更记录中给出可运行的迁移前后图稿。

## 依赖与发行

2026 年 12 月 23 日发布的 [HelixExpr v0.1.1](https://github.com/wang-q/helixexpr/releases/tag/v0.1.1)
对应 `6b37971`。其 [README](https://github.com/wang-q/helixexpr/blob/v0.1.1/README.md)
指定从 GitHub 标签分发，清单设置 `publish = false`。HelixLang 要继续通过 crates.io 发行。
生产包随附 [MIT 许可](../../vendor/helixexpr/LICENSE)和固定版本的源码。单独的 Git 依赖无法通过
现有的 `cargo package --locked -p helixlang` 检查，要求使用者在同级目录检出另一个仓库也无法独立安装。

`vendor/helixexpr/src` 作为 `helixlang::expr` 模块编译。原工作区的表达式依赖移到根包。
`crates/helix-expr` 仅供上游测试和文档示例使用，它从根包重新导出同一份实现。
`crates/expr-check` 检查绘图宿主。常规构建和测试均不读取同级仓库。

### 同步上游

在同级的 `helixexpr` 仓库中准备目标标签，核对标签指向的完整提交号。
更新 [同步脚本](../../tools/sync_helixexpr.py) 的 `REV` 与测试包版本。先检查新版本的许可和依赖，
再从 HelixLang 根目录执行以下命令。

```console
python3 tools/sync_helixexpr.py --write
cargo fmt --all
python3 tools/sync_helixexpr.py
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo package --locked -p helixlang
```

脚本从指定提交的 Git 归档读取文件，忽略上游工作区的未提交改动。源码中的 crate 路径改为模块路径，
文档测试与函数表的引用改到随包位置。公共文法、求值代码和测试预期沿用上游版本。
不带 `--write` 时只比对文件。上游删去的文件由维护者核对后移除。
依赖发生变化时还要在 WASM 子包更新锁文件，再做[构建组合检查](../../tools/check_features.py)。

### 切换前基线

在 Linux x86_64、rustc 1.100.1 上从 `dae0aec` 的 Git 归档解包，使用空的目标目录，
依次执行下列命令。第一次构建原生程序用时 105.48 秒，文件大小为 15,779,952 字节。
随后构建 WASM 用时 148.76 秒，文件大小为 7,863,603 字节。两次使用同一目标目录，
构建时间包含编译依赖，只用于同机对照。

```console
cargo build --offline --locked --release -p helixlang
cargo build --offline --locked --release --manifest-path skills/helixlang/maintain/wasm/Cargo.toml --target wasm32-unknown-unknown
cargo test --offline --locked -p expr-check
cargo test --offline --locked -p helixlang --test golden --test topics --test tutorials --test pdf
```

## 实施与验收顺序

1. 固定基线。在独立目录复跑 `cargo test --locked -p expr-check`，记录实际依赖来源。
   保存当前教程和专题图的编译结果、SVG 与 PDF 金样、原生构建时间及 WASM 大小。
2. 先写绑定测试。覆盖上文正反例、闭包、解构、图稿输入和作用域。核对表达式独立执行、
   嵌入执行及优化前后的类型、值和首错范围。新增测试必须经过真实图稿入口。
3. 接入解析和求值。先验证语句间绑定和坐标，再覆盖样式、布局、循环、图块及数据表。
   与[切换判据](22-expressions.md#何时可以切换)逐项对照。保留旧版基线供比较，不在运行时尝试两种语法。
4. 迁移仓库图稿和生成器。核对单位圆的圆心、覆盖度折线的点序与峰值、重复图块的名字隔离。
   用 `HXS_FILL=1 cargo test --test topics` 重出专题图，逐项解释差异后再更新金样。
5. 同批切换手册、CLI 示例与生产入口。移除旧 `let` 分支和重复求值代码，确认公开接口迁移清单。
   运行 `cargo fmt`、`cargo clippy --all-targets`、`cargo test --workspace --locked`，复测首次解析、
   重复求值、原生构建和 WASM 体积。按选定发行路径在干净目录验证打包和下游安装。

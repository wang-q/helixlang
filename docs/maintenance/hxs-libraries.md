# HXS 绘图库的实验与验收

文件返回值的取舍见[库文件与静态导入](../DESIGN.md#库文件与静态导入)。下面的基线在 HelixLang `0739274`、锁定的 HelixExpr 0.1.5 和 Linux 上复核。Rust 示例只调用公开接口，库和调用方的文件由示例程序读取。这版基线没有 `import`。当前的[静态导入](../spec/programs.md#静态导入)见下文的验收记录。

## 单文件对照

将下面的程序保存为 `out/pure.hxs`。在仓库根目录构建 `cargo build --locked --bin hxs`，分别用 `target/debug/hxs out/pure.hxs` 和 HelixExpr 0.1.5 的 `hxe out/pure.hxs` 运行。

```hxs
{
    3 as @r;
    (x => @x * @r) as @scale;
    (x => @scale(@x) + 1) as @next;
    [["scale",@scale],["next",@next]]
} as @lib;
10 as @r;
[@lib:scale(4), @lib:next(4)]
```

HXS 显示 `[12,13]`，hxe 按制表符分隔输出 12 和 13。外层重新绑定的 10 没有改变 `@scale` 捕获的 3。把第一项调用改写成 `(@lib:scale)(4)`，或先用 `@lib:scale as @f;` 取出函数再调用 `@f(4)`。三种写法均得到 12 和 13。

## 双实例与散点图例

在仓库的 `out/` 下新建一个空目录，以下文件都放在该目录，命令也在该目录运行。相对路径 `../..` 指向仓库根目录。这个临时 Rust 程序用于分开观察求值和传值，不随仓库发布。

`Cargo.toml` 使用本地 HelixLang。

```toml
[package]
name = "lambda-probe"
version = "0.0.0"
edition = "2024"

[dependencies]
helixlang = { path = "../.." }

[[bin]]
name = "lambda-probe"
path = "probe.rs"
```

`symbols.hxs` 返回一个接收两个参数的匿名函数。它创建局部函数并返回记录。第二个字段里的函数会再调用第一个函数。

```hxs
(color,radius) => {
    (p => circle(@p,@radius,fill=@color)) as @dot;
    (p => group([@dot(@p)])) as @badge;
    [["dot",@dot],["badge",@badge]]
}
```

`main.hxs` 在创建两个实例后重新绑定半径，先画第一个实例。

```hxs
@symbols("accent",3) as @small;
@symbols("warm",6) as @large;
99 as @radius;
draw @small:badge([10,10]);
draw @large:dot([30,10]);
```

`chart.hxs` 把同一份库的组值交给散点系列。这里需要一个已经构造好的匿名组。

```hxs
@symbols("accent",3) as @small;
@small:badge([0,0]) as @mark;
draw chart([0,0],[200,100])
    | scatter(x=[1,2],y=[3,5],mark=@mark,legend="A");
```

`probe.rs` 取出库的返回值后释放原始字符串，再编译两份图稿。每次都把同一份库源码包进局部块作为对照。实际导入实现不能用文本拼接代替独立作用域。

```rust
use helixlang::{Var, Vars, compile, compile_with, execute, svg};
use std::fs;

fn main() {
    let source = fs::read_to_string("symbols.hxs").unwrap();
    let result = execute(&source).unwrap();
    assert!(!result.has_drawing());
    let value = result.result.unwrap();
    drop(source);
    let vars = Vars::from([("symbols".into(), Var::Value(value))]);
    for name in ["main", "chart"] {
        let main = fs::read_to_string(format!("{name}.hxs")).unwrap();
        let fig = compile_with(&main, &vars).unwrap();
        let actual = svg::to_svg(&fig);
        let lib = fs::read_to_string("symbols.hxs").unwrap();
        let inline = format!("{{\n{lib}\n}} as @symbols;\n{main}");
        assert_eq!(actual, svg::to_svg(&compile(&inline).unwrap()));
        fs::write(format!("{name}.svg"), actual).unwrap();
        println!("{name}: {} items", fig.items.len());
    }
}
```

```sh
cp ../../Cargo.lock .
cargo run --offline --quiet
```

离线运行前先在仓库根目录完成构建。首次运行时 Cargo 在临时目录的锁文件中登记示例包。两份图稿与各自的单文件对照均逐字节相同。

| 图稿 | IR 项 | 独立核对的位置和外观 |
| --- | ---: | --- |
| `main.hxs` | 2 | 逻辑坐标 (10,10) 处是半径 3 的 `accent` 圆，(30,10) 处是半径 6 的 `warm` 圆。SVG 画框 29 × 12 |
| `chart.hxs` | 28 | 两个样本中心为 (0,0)、(200,100)，图例圆心为 (226,90.4)，三个圆的半径都是 3。图例纵坐标使用内置字体 |

对照时再把两份图稿的构造参数 3 保持不变，只把库里的圆半径改成 `@radius + 1`。复测时首图得到 4 和 7，次图的两个样本及图例都是 4。

## 现有接口的边界

[执行结果](../../src/compile/mod.rs)的 `result` 保存完整的表达式值。`bindings()` 还会暴露没有放进返回值的顶层名字，不能直接充当导出表。用 [Var::Value](../../src/syntax/vars/value.rs) 把结果放入另一份程序的输入，避免显示文本和表格转换丢失函数。下表各行独立运行，库结果以 `lib` 为名传入。

| 库源码 | 调用方 | 在 0.1.5 上的结果 |
| --- | --- | --- |
| `1 as @x;` | 取 `result` | `None`，没有返回值 |
| `null` | `@lib` | `Some(Null)` |
| `[["f",x => @x]]` | `@lib:g(1)` | 1:7 报 `Type`，缺字段后尝试调用空值 |
| `[["f",x => @x],["f",x => @x+1]]` | `@lib:f(1)` | 取第一个字段，结果为 1 |
| `x => @x` | `@lib(x=1)` | 1:6 报 `Syntax`，函数值不接受这种命名参数 |
| `x => int(@x)` | 第一行留空，第二行写 `@lib("bad")` | 2:1 报 `Error in external function (Type)`，没有库文件位置 |

HelixExpr 0.1.5 的 `src/function.rs` 中，`Function::capture` 保存定义程序和捕获帧。`Function::invoke` 接受当前求值状态和宿主回调。HelixLang 的 [Plan::run](../../src/syntax/parse/eval.rs) 在调用时提供图元函数和字体环境。`Drawing::expression_fault` 用源码身份区分本地帧和外部帧。即使两个文件长度相同，也不能用库的字节偏移去截取主文件。现有[外部函数回归](../../tests/expressions.rs)仍适用于没有提供源码的宿主函数。

## P1 内存中的库文件

[加载原型和回归测试](../../src/syntax/parse/libraries.rs)只在测试构建中启用。每次传入文件名和一份源码，使用独立的词法作用域、内置字体及 HXS 构造函数。调用方只收到最后一个表达式的值，加载时没有调用方的表格和局部变量。用下列命令复核。

```sh
cargo test --locked --lib parse::libraries
```

| 输入 | 实测结果 |
| --- | --- |
| 空文件、只有注释的文件、以分号结尾的绑定 | 报错位置为文件末尾。`1 as @宽;` 的位置为 1:9。显式 `null` 正常返回 |
| 第一行计算 `int('bad')`，第二行写绘图指令，第三行返回 42 | 先报告第二行的指令。`draw`、`each`、`page`、`layer` 均被拒绝，空循环也一样。匿名函数 `draw => @draw` 合法 |
| 两份库各返回 `dot`，私有半径分别为 3 和 6 | 入口把同名半径设为 99，按 A、B、A 的次序传入 2 得到 6、12、6。调用方不能直接访问库内辅助函数 |
| 库读取入口的 `@rows` | 绑定失败。改为返回 `rows => sum(@rows)`，显式传入 2 和 4 后得到 6 |
| 直接返回圆、返回参数化符号库 | 圆由入口绘制。用上文两份图稿调用同一份库，分别得到 2 和 28 项，SVG 与单文件版本逐字节相同 |

直接调用 `execute` 再检查 `has_drawing()` 会先求值第一行，在上述错例里先报类型错误。原型只按表达式程序解析完整源码，确认有结果表达式后才绑定、求值。这里复用现有的表达式宿主，普通图稿仍按原先的规则解析。库初始化时已经能保留文件名和字符行列。入口稍后调用返回的闭包时，能否还原函数体的位置取决于调用方是否保留定义文件，见 [P2 跨文件诊断](#p2-跨文件诊断)。

## 来源与工作量

这一组实验先把同一个数值表达式执行两次，再比较三种调用边界。把下列代码保存为同一临时目录的 `work.rs`，在上面的 `Cargo.toml` 末尾另加一个 `[[bin]]`，设 `name = "work"`、`path = "work.rs"`。运行 `cargo run --offline --quiet --bin work`。

```rust
use helixlang::{Var, Vars, execute, execute_with};

fn main() {
    let body = r#"len(fmt("%(:600000)",0))"#;
    let combined = format!("{body} as @a; @a + {body}");
    let error = execute(&combined).unwrap_err();
    assert!(error[0].msg.contains("Limit"));
    let a = execute(body).unwrap().result.unwrap();
    let vars = Vars::from([("a".into(), Var::Value(a))]);
    let split = execute_with(&format!("@a + {body}"), &vars).unwrap();
    assert_eq!(split.result, execute("1200000").unwrap().result);
    let f = execute(&format!("x => {body}")).unwrap().result.unwrap();
    let vars = Vars::from([("f".into(), Var::Value(f))]);
    let once = execute_with("@f(0)", &vars).unwrap();
    assert_eq!(once.result, execute("600000").unwrap().result);
    let error = execute_with("@f(0)+@f(1)", &vars).unwrap_err();
    assert!(error[0].msg.contains("Limit"));
}
```

| 求值方式 | 实测结果 |
| --- | --- |
| 在同一个程序里计算两次 | 第二处 `fmt` 在 1:42 报 `Limit` |
| 先独立求值一次，把整数结果传给另一个程序再算一次 | 返回 1200000 |
| 把函数传入另一个程序，在该程序中调用两次 | 一次返回 600000，第二次在 1:7 报外部函数 `Limit` |

## P2 跨文件诊断

运行 `cargo test --lib libraries`。[内存原型](../../src/syntax/parse/libraries.rs)给每份源码保留独立的来源标识和行索引。求值失败后，先按标识找到定义文件，用该文件的源码解释错误字节范围。再按调用帧从内向外查各自的行索引。列号从 1 起，按字符计。文件名相同的两个标识仍可指向不同的源码。

| 用例 | 实测位置 |
| --- | --- |
| `core.hxs` 第二行写 `宽 => int(@宽)`，由 `wrap.hxs` 包装。入口在 `1 as @长; map(` 后换行，第二项传入 `'bad'` | `core.hxs:2:6` 的 `int`，经 `wrap.hxs:2:3` 回到 `main.hxs:1:10` 的 `map`，第 2 项 |
| 来源表保留包装库，入口直接调用原函数 | 调用帧中没有 `wrap.hxs` |
| 换成另一次求值返回的同名外部函数，未登记其源码 | 保留入口第 1 行第 10 列和外部函数错误 |
| 入口调用 `@make(42)`，库将参数传给圆的填色选项 | `mark.hxs:2:3` 的 `fill`，调用处为 `main.hxs:1:1` |

这些测试由 Rust 传入函数和来源表。正式导入的回归另见 [tests/imports.rs](../../tests/imports.rs)。

## P2 联合预算复现

[独立用例](../../tests/expr_work.rs)只依赖 HelixExpr。运行 `cargo test --locked --test expr_work`，也可把该文件单独放进 HelixExpr 的 `tests/` 目录运行同一命令。

在 0.1.5 中，两个程序先后调用 `eval_detailed`，各自格式化 600000 个字符，合计返回 1200000。将两次计算分别写成函数，传给同一个程序执行 `@a(0) + @b(0)`，第二次调用在第 9 列触发 `LimitReason::Work`。这组对照保留现有独立求值的行为。把文件包装成函数会增加调用层次，也覆盖不了入口中分段执行的绘图语句。

HelixExpr 0.1.6 提供 `WorkBudget::default()`。将同一份可变额度传给 `eval_detailed_in`、`eval_bindings_in` 和 `eval_segments_in`，可以分别取值、取可见绑定和分段执行。局部绑定、来源和调用栈仍按次建立。失败前已消耗的工作量保留，中间闭包的导出另计一份共享额度。在 HelixExpr 运行 `cargo test --locked --test hosts work_budget` 可核对这三种入口。

运行 `cargo test --locked --test imports shared_work`。测试用 `compile_files` 提供一个名为 `lib.hxs` 的库，正文是 `len(fmt("%(:600000)",0))`。库初始化后，入口继续使用同一份额度。下例验证两次计算的总量。

```hxs
import('lib.hxs') as @a;
@a as @宽; draw circle([0,0],1); len(fmt("%(:600000)",0))
```

入口沿用 HXS 的分段规则，保留声明和中文绑定在原文中的位置。第二段在第 2 行的 `fmt` 处报 `Limit`。把同一计算分别放进纯表达式入口、圆的半径、`each` 的输入和循环体中的绑定，也在该调用处超限。将库正文换成 `1`，这些入口都成功。

单文件的 `each` 仍按[现行规则](../spec/programs.md)逐轮计费。多文件入口在两轮中分别计算一次上述半径，第二轮超限。另一个用例从库中取得带填色参数的圆构造函数，核对调用后得到的绘图语句与内联闭包一致。

## P3 到 P5 实测

运行 `cargo test --locked --test imports` 和 `cargo test --locked --test cli project_`。
共享依赖的读取回调只出现一次。库初始化消耗 600000 个字符的工作量，重复初始化会超限。
两个调用分别返回 600001 和 600002。文件数、深度、源码总字节和单个循环的展开数都核对上限及超出一项。
CLI 另测根目录外的符号链接、输出的硬链接和旧图保留。

[双实例与散点图例](#双实例与散点图例)的两份入口加上 `import("lib.hxs") as @symbols;` 后，
原半径和加一后的 SVG 分别与单文件版本逐字节相同。[分组统计](../topics/groups.md)的回归从同一段源码
取出 `symbol.hxs` 和 `styles.hxs`，由样式库导入标记，主图导入样式并接收 TSV。
只有颜色和半径时，两个位置参数已经够用。分组样式还要按字段读取键、颜色、标记和图例文字，
保留记录便于分开使用这些字段。这两组图不需要扩充函数参数语法。

运行 `python3 tools/package_wasm.py` 复核打包的 Worker。CLI、Rust 和 WASM 都给入口传入
一行横坐标为 3 的表，库中半径先取 2 再取 4，分别与相同的内联圆对照。
库改为第二行调用 `int('bad')` 后，诊断指向 `dot.hxs:2:3`，错误类别为 `Type`，
调用点为 `main.hxs:3:6`。浏览器由调用方传文件表，画廊没有增加目录选择器。

## 标记库验收

运行 `cargo test --locked --test marks_library`。[回归测试](../../tests/marks_library.rs)直接读入[库源码](../../library/marks.hxs)，
核对公开字段、私有绑定、错误位置和展开上限。两份[入口图稿](../INTEGRATIONS.md#标记库)与独立写出的内联图逐字节比较。
只改横线颜色再恢复，普通放置、散点和图例须随之变化。分组统计另用原始行序和倒序表格各比一次。

桌面包中的 `library/marks.hxs` 由[发行检查](../../tools/check_release.py)解包后和仓库源码逐字节比较，再在临时目录用包内 CLI 出图。
`python3 tools/package_wasm.py` 把同一文件放进站点的 `library/` 和技能包的 `helixlang/library/`，
检查解包内容，用 [Worker 测试](../../tools/test_gallery.mjs)核对两个标记和分组统计的 SVG。
单独加载 WASM 时，宿主仍须提供文件表。

在 `chart.hxs` 中只改 `barred` 的第三个参数。下表读取 SVG 中图例圆心、横线端点和文字起点的横坐标。两个样本中心始终为 (0,0) 和 (200,100)。

| 横线半长 | 图例圆心 | 横线两端 | 文字起点 | SVG 的 `width` |
| ---: | ---: | --- | ---: | ---: |
| 2 | 226 | 224 到 228 | 242 | 271.317 |
| 8 | 226 | 218 到 234 | 242 | 271.317 |
| 14 | 230.5 | 216.5 到 244.5 | 251 | 280.317 |

按[图例布局公式](../maintenance/data-graphics.md#图例布局)，默认左右各留 10。半长为 14、线宽为 1 时，两侧各需 14.5，图例圆心向右移 4.5，文字向右移 9。这一组可以检查图例列是否把描边也计入宽度。

另把标记换成 `@marks:dot("accent",3)`，再与 `mark="Circle",stroke="accent"` 对照。两图均为 28 项，样本和图例中心相同。前者写出半径 3 的圆，后者在本例中写出从圆心向右伸出 4 的路径。两者不能只按图元数量判定等价。把 `dot` 调用换成 `group([circle([0,0],3,fill="accent")])` 后，SVG 逐字节相同。

## 实施顺序与验收

| 阶段 | 要做的事 | 通过条件 |
| --- | --- | --- |
| P0 现有接口 | 单文件、两个独立程序、参数化库、错例和工作量对照 | 已完成上述原生基线。仅证明 Rust 可以传值 |
| P1 库边界 | 用内存中的具名源码试加载器。先测试只返回函数、返回记录和显式空值，再测试无结果和绘图指令 | [原型已通过](#p1-内存中的库文件)。不改现有单文件行为。两个库都有 `dot` 时可分别调用，调用方同名变量不影响捕获值，私有绑定不可见 |
| P2 来源与工作量 | [跨文件诊断](#p2-跨文件诊断)已通过。[联合预算](#p2-联合预算复现)已用正式版 0.1.6 通过内存原型测试 | 分文件初始化不能多得到一次预算。含中文和多行调用的错误能指出定义与调用位置，未提供源码的外部函数保留原诊断 |
| P3 静态导入 | 按[静态导入规则](../spec/programs.md#静态导入)接入 HXS，先传虚拟文件，再接 CLI | 下表正例、错例都通过。库中不能悄悄执行绘图，失败时已有输出不变 |
| P4 绘图库试用 | 用两份独立图稿调用同一份符号库，再将[分组统计](../topics/groups.md)的标记和样式分开 | 改符号只改一处，样本和图例同步变化。比较参数列表和选项记录的写法，再决定是否扩充函数机制 |
| P5 跨宿主 | CLI 读目录，Rust 与 WASM 传同名源码集合。主图另传数据表 | 三端的 SVG 逐字节相同，诊断核对文件、行列与错误类别。改库重编不复用旧值 |

### 依赖与错误矩阵

| 输入 | 预期 |
| --- | --- |
| 主文件分别导入 A、B，两者都导入 C | C 在一次编译中只初始化一次，用读取计数和共享工作量分别核对。调用 C 返回的函数两次应执行两次 |
| 以 `./lib/a.hxs`、`lib/../lib/a.hxs` 两个名字导入 | 同一份文件，同一份结果。相同导入别名报重复绑定 |
| A 导入自身，或 A、B、C 首尾相接 | 在闭环的导入处失败，列出从入口到重复文件的路径 |
| 缺文件、路径越界、符号链接指向根目录外、虚拟文件重名 | 指出引用文件和目标。虚拟文件集合自身冲突时指出两个输入名 |
| 路径来自变量，导入写在未选分支中，普通语句后才导入 | 在导入位置拒绝，不能等分支运行时再读文件 |
| 库直接读取主文件的 `@rows`，或入口直接读取库内的 `@make` | 拒绝未绑定的名字。把 `@rows` 传给库返回的函数后可用 |
| 库只构造 `circle`，或在空循环中写 `draw` | 前者可以返回图元值，后者按指令拒绝，不能只检查最终 IR 项数 |
| 入口经 A 取得 B 的函数，再由 `map` 第 2 项触发错误 | 报 B 的定义位置、入口调用处和回调序号。导入关系与实际调用分别记录 |
| 文件数、源码总量、依赖深度或图元展开超限 | 每项分别测边界及多一项。不得靠重新进入求值器重置计数 |

每阶段先写对应回归。通过后再把实际语法写入语言手册，更新 CLI、Rust 和浏览器接入说明。独立 Rust 对照程序只在实验目录生成。仓库测试按[维护指南](README.md#发布前核对)运行。

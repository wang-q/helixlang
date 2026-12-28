# HXS 绘图库的实验与验收

文件返回值的取舍见[库文件与静态导入](../DESIGN.md#库文件与静态导入)。下面的基线在 HelixLang `0739274`、锁定的 HelixExpr 0.1.5 和 Linux 上复核。Rust 示例只调用公开接口，库和调用方的文件由示例程序读取。这版基线没有 `import`。当前的[静态导入](../spec/programs.md#静态导入)见[单文件发行](#内置标准库与单文件发行)、[开发版图稿迁移](#开发版图稿迁移)和[循环取函数](#循环取函数)。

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

这一组实验按 HelixExpr 0.2.1 的文本计数规则复测。先把同一个数值表达式执行两次，再比较三种调用边界。把下列代码保存为同一临时目录的 `work.rs`，在上面的 `Cargo.toml` 末尾另加一个 `[[bin]]`，设 `name = "work"`、`path = "work.rs"`。运行 `cargo run --offline --quiet --bin work`。

```rust
use helixlang::{Var, Vars, execute, execute_with};

fn main() {
    let body = r#"str:len(fmt("%(:600000)",0))"#;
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
| 在同一个程序里计算两次 | 第二处 `fmt` 在 1:50 报 `Limit` |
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

运行 `cargo test --locked --test imports shared_work`。测试用 `compile_files` 提供一个名为 `lib.hxs` 的库，正文是 `str:len(fmt("%(:600000)",0))`。库初始化后，入口继续使用同一份额度。下例验证两次计算的总量。

```hxs
import('./lib.hxs') as @a;
@a as @宽; draw circle([0,0],1); str:len(fmt("%(:600000)",0))
```

入口沿用 HXS 的分段规则，保留声明和中文绑定在原文中的位置。第二段在第 2 行的 `fmt` 处报 `Limit`。把同一计算分别放进纯表达式入口、圆的半径、`each` 的输入和循环体中的绑定，也在该调用处超限。将库正文换成 `1`，这些入口都成功。

无导入时 `each` 仍按[现行规则](../spec/programs.md)逐轮计费。带导入的入口在两轮中分别计算一次上述半径，第二轮超限。另一个用例从库中取得带填色参数的圆构造函数，核对调用后得到的绘图语句与内联闭包一致。

## P3 到 P5 实测

运行 `cargo test --locked --test imports` 和 `cargo test --locked --test cli project_`。
共享依赖的读取回调只出现一次。库初始化消耗 600000 个字符的工作量，重复初始化会超限。
两个调用分别返回 600001 和 600002。文件数、深度、源码总字节和单个循环的展开数都核对上限及超出一项。
CLI 另测根目录外的符号链接、输出的硬链接和旧图保留。

[双实例与散点图例](#双实例与散点图例)的两份入口加上 `import("./lib.hxs") as @symbols;` 后，
原半径和加一后的 SVG 分别与单文件版本逐字节相同。[分组统计](../topics/groups.md)的回归从同一段源码
取出 `symbol.hxs` 和 `styles.hxs`，由样式库导入标记，主图导入样式并接收 TSV。
只有颜色和半径时，两个位置参数已经够用。分组样式还要按字段读取键、颜色、标记和图例文字，
保留记录便于分开使用这些字段。这两组图不需要扩充函数参数语法。

运行 `python3 tools/package_wasm.py` 复核打包的 Worker。CLI、Rust 和 WASM 都给入口传入
一行横坐标为 3 的表，库中半径先取 2 再取 4，分别与相同的内联圆对照。
库改为第二行调用 `int('bad')` 后，诊断指向 `dot.hxs:2:3`，错误类别为 `Type`，
调用点为 `main.hxs:3:6`。浏览器由调用方传文件表，画廊没有增加目录选择器。

## 内置标准库与单文件发行

`library/` 中的 HXS 文件是编译输入。桌面程序和 WASM 均从[嵌入表](../../src/syntax/parse/imports.rs)读取标准库。
在仓库根目录运行以下命令。桌面示例用 Linux 或 macOS 的本机构建，三平台的正式打包命令见[发行流程](../../.github/workflows/publish.yml)。

```console
$ cargo test --locked --test standard_library --test imports --test marks_library --test groups_library --test table_library --test lines_library
$ cargo build --locked --release --bin hxs
$ tar -czf target/hxs-local.tar.gz -C target/release hxs
$ python3 tools/check_release.py target/hxs-local.tar.gz
$ python3 tools/package_wasm.py
```

- [导入测试](../../tests/standard_library.rs)分别从二进制和项目目录载入 `plot.hxs` 及依赖，对照函数结果和图稿。再让项目文件和内置入口同名。宿主只应收到项目文件的解析与读取请求。删除同名项目文件后，带 `./` 的声明仍应报错。
- [桌面检查](../../tools/check_release.py)要求归档里只有 `hxs` 或 `hxs.exe`。脚本在临时目录编译一份图稿。入口用 `data:rows` 建一行表，从 `data:split` 返回的样式中取出半径 3，交给 `geom:dot` 画左侧的圆。右侧圆的半径为 6，横线从 (28,10) 到 (32,10)。`data:runs` 去掉末尾空项后由 `geom:trail` 画变宽线段，检查轮廓的前两个顶点和全图四个圆。`position:stack_area` 对三项读数求累计端点，检查上沿依次经过 (60,30)、(100,60) 和 (140,30)。脚本另查树图 PNG 的格式和尺寸。
- [Cargo 源码包](README.md#发布前核对)须保留 `library/plot.hxs` 和各子目录中的 HXS 源码。解包后重新编译并运行测试。
- [WASM 检查](../../tools/test_gallery.mjs)在站点和解开的技能包中用同一份图稿核对 SVG、绘图来源与诊断。普通图稿只给正文和数据。项目相对路径另给 `entry` 和 `files`。

最初在加载器的 `match` 分支中直接写 `include_str!`，本机 Linux 优化构建中每份库源码都出现两次。
改用 `static LIBRARIES` 后，在 `e4b3f71` 的本机优化构建、Linux 发行构建和 WASM 中逐字节查找，每份源码各出现一次。
统一入口后，24 份源码共 51,324 字节。在 Linux x86_64 的优化构建和 WASM 中复查，每份仍各出现一次。
复查文件体积时可在构建后运行下面的程序。出现次数随编译和链接方式而变，发行验收以解包后的运行结果为准。

```python
from pathlib import Path

for target in ("target/release/hxs", "target/wasm-dist/hxswasm.wasm"):
    binary = Path(target).read_bytes()
    for source in sorted(Path("library").rglob("*.hxs")):
        print(target, source.relative_to("library"), binary.count(source.read_bytes()))
```

运行时的初始化次数另查[工作量报告](../spec/output.md#求值工作量)。将 `import("plot.hxs") as @a; import("plot.hxs") as @b; 1` 保存为 `init.hxs`，运行 `hxs init.hxs --profile`。
两个别名指向同一份库。内置入口和 23 份依赖中，各处初始化表达式的 `visits` 都为 1。删去一条导入后，`charged` 仍为 12,097。只保留末尾的 `1` 时，扣费为 1，报告中没有 `std:` 项。
若把最后的 `1` 改为 `draw @a:geom:dot("warm",2); draw @b:geom:dot("cold",3);`，函数体中的表达式会执行两次。

取[分组统计](../topics/groups.md#长表与样式表)的第一份图稿保存为 `panels.hxs`，执行 `hxs panels.hxs --data docs/topics/groups.tsv --profile`。
再把 `library/` 的内容连同各子目录复制到图稿旁，只把导入名改为 `./plot.hxs`。两次都将五行输入展开为十行，取出两组，每个面板各有两条折线和两组散点。

| 入口 | `budgets` | `charged` | SVG |
| --- | ---: | ---: | --- |
| `9f9dfe6` 的内联图稿 | 7 | 12,540 | 122 项，14,157 字节 |
| `5293cf20` 的分组和标记库 | 1 | 7,259 | 与内联图逐字节相同 |
| 导入 `./plot.hxs` 项目副本 | 1 | 20,310 | 与内联图逐字节相同 |
| 导入 `plot.hxs` 内置库 | 1 | 20,310 | 与内联图逐字节相同 |

只有后两行可以直接比较库的来源。第一行还改变了系列的组装方式和分组次数，第二行只初始化图稿指定的几份库。
把样式表倒排后，图例的 `Signal +1` 排到 `Signal -1` 之前。

## 开发版图稿迁移

`5293cf20` 的 31 个内置库名在 0.4 开发期间统一为 `plot.hxs`。旧名未随 0.3 系列发行，现行编译器对它们报未知标准库。
对每个图稿或项目库，保留原有相对路径导入，将表中涉及的无路径导入合为一行 `import("plot.hxs") as @plot;`。
下表左侧为原文件名，右侧给出旧字段和新路径。调用时在新路径前加 `@plot:`，保留原参数、管道和结果的解构方式。
例如原来从 `areas.hxs` 取的 `@a:stack(@series)` 改成 `@plot:position:stack_area(@series)`。
从 `points.hxs` 取的同名函数改成 `@plot:position:stack_points(@keys,@sign)`。若图稿已有 `@plot`，导入时另取别名。

| 原文件 | 原字段 → 新路径 |
| --- | --- |
| `agreement.hxs` | `limits` → `stat:agreement` |
| `areas.hxs` | `stack` → `position:stack_area`，`normalize` → `position:normalize_area` |
| `bins.hxs` | `histogram` → `stat:bin`，`density` → `stat:bin_density`，`tiles` → `geom:tiles`，`smooth` → `stat:smooth_grid` |
| `contours.hxs` | `grid` → `stat:contour_grid`，`isolines` → `stat:isolines`，`band` → `stat:isoband` |
| `distributions.hxs` | `kde2d` → `stat:kde2d`，`kde` → `stat:kde`，`five` → `stat:five`，`quantile` → `stat:quantile`，`boxplot` → `stat:boxplot`，`box` → `geom:box`，`violin` → `geom:violin` |
| `flows.hxs` | `sankey` → `layout:sankey`，`chord` → `layout:chord`，`ribbon` → `geom:ribbon`，`bridge` → `geom:bridge` |
| `groups.hxs` | `split` → `data:split` |
| `hexbin.hxs` | `bins` → `stat:hexbin`，`polygon` → `geom:hexagon` |
| `lines.hxs` | `runs` → `data:runs`，`trail` → `geom:trail`，`spread` → `position:spread` |
| `marks.hxs` | `dot` → `geom:dot`，`barred` → `geom:barred` |
| `matrix.hxs` | `cor` → `stat:cor`，`scale` → `scale:columns` |
| `micro.hxs` | `spark` → `geom:spark`，`bullet` → `geom:bullet` |
| `panels.hxs` | `grid` → `facet:grid`，`facet` → `facet:wrap`，`shared` → `facet:shared`，`legend` → `scale:legend` |
| `parallel.hxs` | `points` → `coord:parallel` |
| `points.hxs` | `jitter` → `position:jitter`，`stack` → `position:stack_points`，`swarm` → `position:swarm` |
| `quantiles.hxs` | `normal` → `stat:normal_quantile`，`qq` → `stat:qq`，`ecdf` → `stat:ecdf` |
| `radial.hxs` | `radar` → `coord:radar`，`band` → `coord:radar_band`，`tracks` → `coord:tracks` |
| `raincloud.hxs` | `layout` → `layout:raincloud` |
| `ranges.hxs` | `positions` → `scale:interval`，`interval` → `geom:interval`，`pair` → `geom:pair`，`stem` → `geom:stem` |
| `regression.hxs` | `fit` → `stat:linear`，`bands` → `stat:linear_bands`，`diagnostics` → `stat:diagnostics`，`loess` → `stat:loess` |
| `ridges.hxs` | `curve` → `stat:ridge_curve`，`ridge` → `geom:ridge` |
| `scales.hxs` | `radius` → `scale:radius`，`color` → `scale:color`，`sizes` → `scale:size_legend`，`bar` → `scale:color_bar`，`axis` → `scale:axis`，`frame` → `scale:frame` |
| `sectors.hxs` | `slices` → `coord:slices`，`pie` → `geom:pie`，`rose` → `geom:rose`，`radius` → `scale:sector_radius`，`pieces` → `geom:sectors` |
| `sets.hxs` | `regions` → `stat:regions` |
| `signals.hxs` | `score` → `data:p_score`，`class` → `data:effect_class`，`labels` → `position:labels`，`offsets` → `layout:offsets`，`sites` → `layout:sites` |
| `stages.hxs` | `bands` → `layout:stage_bands`，`rates` → `stat:stage_rates` |
| `stocks.hxs` | `prices` → `scale:prices`，`candle` → `geom:candle` |
| `survival.hxs` | `km` → `stat:km`，`risk` → `stat:risk`，`steps` → `geom:survival_steps` |
| `table.hxs` | `rows` → `data:rows` |
| `themes.hxs` | `paper` → `theme:paper`，`screen` → `theme:screen` |
| `vectors.hxs` | `tip` → `geom:vector_tip`，`feathers` → `scale:feathers`，`barb` → `geom:barb` |

按职责找函数时查[函数表](../FUNCTIONS.md#绘图标准库)，按图种查[用法](../INTEGRATIONS.md#绘图标准库的用法)或[数据案例](../topics/README.md)。
[接口测试](../../tests/standard_library.rs)核对九组中的 88 个字段、每个函数的参数个数和未知库名的诊断。
迁移时用旧版和现行版各自的图稿、同一份数据和内置字体逐图对照。
219 幅数据案例中 144 幅含内置导入，原来 116 幅各导入一份，20 幅各两份，8 幅各三份。另有 5 幅规范插图。
这 149 幅图稿现在各导入一次，均通过 100 万单位的求值上限，SVG 与原图逐字节相同。
在 Firefox 161 和 Edge 149 中分别用打包后的画廊工作线程核对 411 幅带来源的图，再核对这 149 幅图的普通输出。
两个浏览器都能同时使用内置的 `plot.hxs` 和同名项目文件。运行下节的 1,024 点例子时，先用直接取字段的写法触发超限，
在同一工作线程中换成循环外绑定的写法，均得到 1,024 个圆。

## 循环取函数

在 Linux x86_64、HelixExpr 0.2.2 和优化构建下，用[逐点示例](../LESSONS.md#逐点调用库函数时超限)比较四种写法。
依次替换 `range` 的上界。用 `--profile` 读取总扣费，每一行的四份 SVG 逐字节相同。
第一列调用方式用 `5293cf20` 的 `import("points.hxs") as @p;`。其余三列都导入 `plot.hxs`，
后两列分别在 `each` 外绑定 `@plot:position as @position;` 和 `@plot:position:jitter as @jitter;`。

| 点数 | `@p:jitter` | `@plot:position:jitter` | `@position:jitter` | `@jitter` |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 389 | 13,180 | 13,262 | 13,182 |
| 256 | 38,894 | 288,835 | 66,812 | 42,762 |
| 1,024 | 154,862 | 1,119,043 | 228,092 | 131,850 |
| 4,096 | 618,734 | 4,439,875 | 873,212 | 488,202 |

HelixExpr 的 `imports.rs` 在 `Plan::initialize` 初始化依赖。`eval.rs` 的 `load_inputs_from` 在每次求值时按外部值的结构计量。
因此初始化费用只付一次，反复从 `@plot` 取字段的费用却会随点数增加。
1,024 个点时，后三列的 `unattributed` 依次为 958,540、86,002 和 4,082。循环外只绑定一次函数就能在网页额度内画完。
另外 `function.rs` 的 `Frame::invoke` 会对局部槽位和定义环境计量。合并实现文件后要同时检查这一项。
例如[位点布局](../../library/layout/groups.hxs)在进入逐行计算前取出 `p_score`，
[回归测试](../../tests/manhattan.rs)用 8,192 个位点核对结果和额度。

用[净度分区散点图](../topics/pie.md#在净度分区内错开)单独检查定义文件的大小。图中有 2,000 个点，每个点各为角度和半径调用一次 `jitter`。
复制 `library/` 的内容，用 `./plot.hxs` 导入项目副本。将 `position/` 下 `points`、`areas`、`labels` 三份源码的函数定义放进同一个文件，
在文件末尾用 `concat` 按上述顺序合并原来的三份返回值。将 `plot.hxs` 中 `position` 的值和 `layout/groups.hxs` 中 `@dots` 的来源改成这个文件。
保持图稿中 `@jitter` 的绑定不变。三个文件分开时扣费 668,091，合并后为 908,135。
单看两处 `jitter` 调用，`exclusive` 合计从 170,000 升到 410,000，每次多 60。交换三段定义的顺序，六种排列的扣费和 SVG 分别相同。

统计所有含导入的数据案例，迁移前后 `charged` 的中位数分别为 17,103 和 31,853。
最高的一幅都是[透明度表示频数](../topics/heatmap.md#两组频数分别映射透明度)，从 949,784 增至 962,547。
没有使用库的图稿不支付这次初始化。上述实测用于复查开销，调用契约见[静态导入](../spec/programs.md#静态导入)。

## 标记库验收

运行 `cargo test --locked --test marks_library`。[回归测试](../../tests/marks_library.rs)从内置入口取得点标记，
核对公开字段、私有绑定、错误位置和展开上限。两份[入口图稿](../INTEGRATIONS.md#点标记)与独立写出的内联图逐字节比较。
将[库源码](../../library/geom/marks.hxs)作为项目副本导入，只改横线颜色再恢复，普通放置、散点和图例须随之变化。分组统计另用原始行序和倒序表格各比一次。

在 `chart.hxs` 中只改 `barred` 的第三个参数。下表读取 SVG 中图例圆心、横线端点和文字起点的横坐标。两个样本中心始终为 (0,0) 和 (200,100)。

| 横线半长 | 图例圆心 | 横线两端 | 文字起点 | SVG 的 `width` |
| ---: | ---: | --- | ---: | ---: |
| 2 | 226 | 224 到 228 | 242 | 271.317 |
| 8 | 226 | 218 到 234 | 242 | 271.317 |
| 14 | 230.5 | 216.5 到 244.5 | 251 | 280.317 |

按[图例布局公式](../maintenance/data-graphics.md#图例布局)，默认左右各留 10。半长为 14、线宽为 1 时，两侧各需 14.5，图例圆心向右移 4.5，文字向右移 9。这一组可以检查图例列是否把描边也计入宽度。

另把标记换成 `@plot:geom:dot("accent",3)`，再与 `mark="Circle",stroke="accent"` 对照。两图均为 28 项，样本和图例中心相同。前者写出半径 3 的圆，后者在本例中写出从圆心向右伸出 4 的路径。两者不能只按图元数量判定等价。把 `dot` 调用换成 `group([circle([0,0],3,fill="accent")])` 后，SVG 逐字节相同。

## 分组库验收

[入口示例](../INTEGRATIONS.md#按样式分组)用 `shared.tsv` 画两组带误差的折线。`cargo test --test groups_library --test grouped_series` 从文档读取入口，用 Rust 文件表和空目录中的 CLI 编译，与分别指定两组数据的图稿对照。再用 `groups.tsv` 和 `composition.tsv` 核对样式顺序及其反序。缺键、键类型混用和未使用的重复样式键在库内检查。未知颜色和非法标记指向入口的选项，缺列、负误差和对数轴上的非正端点指向入口的 `draw`。

用[单面板试稿](large-data-graphics.md#单面板一次求值)的 8192 行、32 组输入，保留 `batch.hxs` 和 `series_rows.hxs`，在入口首行加 `import("plot.hxs") as @plot;`，将 `@batch:split` 换成 `@plot:data:split`。用发行构建的 `hxs --profile` 读取求值工作量，分别与同一绘制次序的试稿比对 SVG。

| 绘制次序 | 试稿 | `data:split` | SVG 对照 |
| --- | ---: | ---: | --- |
| 按组 | 792248 | 460138 | 逐字节相同 |
| 按层 | 792195 | 460085 | 逐字节相同 |

两种次序各生成 8314 个图元。`split` 先检查样式键唯一，再把每个键的样式和该键的全部数据行放在一起。第三次 `group_by` 的输入先列样式，再列数据组。它按键首次出现的次序返回结果，因此前面各项沿用样式顺序。若结果比样式多，第一项多出的键就是数据中首个没有样式的键，交给 `row_by_key` 报错。其余情况下，只有样式的项跳过，同时有样式和数据的项按这个次序解包。

单独测取组时，`rows.tsv` 的两列为 k、v。令 i 从 0 到 1023，k 为 K 后接 i 除以组数的余数，v 为 i。`styles.tsv` 只有 key 列，从最大编号倒排到 K0。入口用 `import("plot.hxs") as @plot;` 和 `count(@plot:data:split(@rows,@styles,"k"))`，两张表均用 `--data` 传入，读取 `--profile` 的 charged。

| 组数 | bc15b2b 逐组查找 | 按键合并 |
| ---: | ---: | ---: |
| 2 | 21859 | 34829 |
| 32 | 32196 | 39279 |
| 128 | 136522 | 50263 |
| 256 | 480570 | 65095 |
| 512 | 超限 | 93439 |
| 1024 | 超限 | 149659 |

这组入口不构造系列。分组后的行仍占内存，表中数值不能推算百万行的峰值内存。

[单文件发行检查](#内置标准库与单文件发行)用分组结果中的半径调用 `geom:dot`。站点和技能包另核对缺少样式键的诊断。

## 表格库验收

运行 `cargo test --locked --test table_library --test bars --test grouped_series`。
[`data:rows`](../../library/data/rows.hxs)用 `group_by` 检查列名是否为文本，按首次出现的次序取出各组，每组须能解构成 `[@unique_column]`。
重名时诊断指向这一处解构，给出组序号。列名通过检查后，`zip_strict` 将每行与表头配对。长行和短行的诊断都给出列数和本行项数，外层 `map` 给出从 1 开始的行号。

[字母频率](../topics/bar.md#保留最短的柱)从图稿和 `letters.tsv` 分别取得 26 行。两次编译的 SVG 均为 12,378 字节，逐字节相同。
[单点组](../INTEGRATIONS.md#单点组排在图例第一行)分别建立观测表和样式表。把观测行倒排后，A 组的散点按相反次序绘制，图例第一项仍为 B。

将以下代码保存为 `rows.hxs`，把 4096 依次换成 0、64、512 和 4096，运行 `target/release/hxs rows.hxs --profile`。
在 Linux x86_64、HelixLang 0.4.0 开发版和 HelixExpr 0.2.2 上，四次的 `charged` 分别为 13148、14684、25436 和 111452。
这些数包含构造输入数组和取行数的工作量。回归只检查结果和行数增加时的增长幅度。

```hxs
import("plot.hxs") as @plot;
count(@plot:data:rows(["i","v"],map(range(0,4096),i=>[@i,@i*2])))
```

每次调用只检查一次表头。N 行、C 列时，输入行数组和新记录数组在转换时同时存在，输出共 N×C 个键值对。
多组或多面板共用同一张表时，把 `rows` 的结果绑定在取组或逐面板绘制之前。内嵌数组和记录都占求值额度，大批数值散点沿用[数值表](large-data-graphics.md#四个散点系列共用图例)。

## 折线库验收

运行 `cargo test --locked --test lines_library --test lines`。函数签名和用法见[连续段与变宽折线](../INTEGRATIONS.md#连续段与变宽折线)。
[库测试](../../tests/lines_library.rs)把 `import("plot.hxs")` 与 `import("./lines.hxs")` 放在同一份图稿中。
前一份库从二进制程序取得，后一份只返回一个判定函数。把这个函数传给前一份库，得到两段观测，与直接给出的两段逐字节比较 SVG。

| 调用 | 核对方法 |
| --- | --- |
| `runs` | 在 100 行上用 `abs(@r)>49` 判定。`WorkProfile` 中 `abs` 所在位置执行 100 次。改为 `[1,2,"bad",4]` 时诊断保留第 3 行。首尾空值和连续空值都不产生空段 |
| `trail` | 从 (0,0) 到 (3,4) 的宽度由 2 变到 6，端点圆的半径分别为 1 和 3。交换端点和对应宽度后四个顶点的位置不变。长度不等时 `zip_strict` 拒绝输入。第二个宽度为负时指出 `std:geom/paths.hxs` 的 `nonnegative_width`、第 2 项和入口调用处 |
| `spread` | 四项高度都是 35，取间距 10 和范围 [0,40]，从上界推回得到 `[10,20,30,40]`。区间不足、间距非正或坐标非有限数时拒绝输入。交换顺序后检查输出仍与原记录配对 |

[画廊回归](../../tools/test_gallery.mjs)从集成说明取出同一份图稿，复核变宽线段的轮廓、排字结果和负宽度的调用位置。
另查折线插值时遇到重复横坐标的行号。真实输入、分组与组装的工作量见[折线图验收](data-graphics.md#折线图验收)。

## 面积库验收

运行 `cargo test --locked --test areas_library --test areas`。函数的输入与输出见[面积堆叠](../INTEGRATIONS.md#面积堆叠)。[库测试](../../tests/areas_library.rs)从项目的 `./areas.hxs` 读取两组数值，从 `plot.hxs` 取得内置函数，核对 SVG 和直接填写端点的版本一致。

- 三组共用横坐标 `[0,2,5]`。`position:stack_area` 求得的顶边是 `[10,4,3]`。第二组在位置 2 的读数为零，`position:normalize_area` 后它的两端都是 1/4。第一组在位置 5 的高度为零，第二组上沿在 2/3。
- 改动一组的中间位置，保持各列长度不变，库仍须报错。单独检查倒序、重复、缺项、负量、非有限数、累计溢出和总数为零。
- [画廊回归](../../tools/test_gallery.mjs)从集成说明读取同一份图稿，比较单文件与项目入口。把第二组第二项改为负值，诊断指向 `std:position/areas.hxs`，含 `map` 第 2 项、`scan` 第 2 项和入口第 4 行。
- 16 组各有 1,024 个位置，完整出图后逐项复算 16,384 个累计比例。分组数、长度和面板数的对照见[面积图验收](data-graphics.md#面积图验收)。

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

## 数据图规模回归

修改[数据图与库函数](../HXS-STYLE.md)时，在仓库根目录核对分组、数值表、库文件和[混合长表示例](../INTEGRATIONS.md#从一张混合长表绘制分组散点)。

```console
$ cargo test --locked --test grouped_series --test groups_library --test table_library --test columns
$ python3 tools/test_grouped_grid.py
```

Python 测试构建当前仓库的 `hxs`，从 UTF-8 管道读取小样，比较分组图和显式系列的 PNG。另用超过百万行的输入检查首条超限记录的原表行号。拆表失败和编译失败都要清理临时表。

修改批量散点、坐标变换、累计行数检查、图例或 PNG 写出时，另跑三项默认跳过的测试。第一条命令逐点核对单表网格并写出 PNG，还用[四个关联系列](large-data-graphics.md#四个散点系列共用图例)检查批量标记、图例样本及各自来源。第二条命令逐点核对三张表的组间次序和组内次序，再增加一行检查总量限制。

```console
$ cargo test --locked --release --test columns numeric_grid -- --ignored
$ cargo test --locked --release --test groups_library grouped_grid -- --ignored
```

[分组测试](../../tests/grouped_series.rs)提取 H01–H08 的全部程序和 H06 的输入，逐对比较返回值和 SVG。H08 另将轨迹按横坐标重排，检查比较能发现最后一段的方向变化。分组对照直接读取[逐条追加](large-data-graphics.md#分组系列试稿)和[一次组装](large-data-graphics.md#阶段-e-的结果)的试稿，以及[按样式分组](../INTEGRATIONS.md#按样式分组)的示例。修改标题或移动代码块时同步检查测试的提取位置。

### 从试稿到公共库

先从两份真实图稿中找出相同的输入约定。用原来的局部函数作独立对照，换列名、样式和组数后，检查新函数是否仍依赖第一份图稿的常量。
[点标记](../INTEGRATIONS.md#点标记)只构造局部形状，[按样式分组](../INTEGRATIONS.md#按样式分组)只校验键和取组。折线怎样连接、是否画单点组的折线、哪个系列给图例，都由图稿选择。

| 所在位置 | 输入 | 结果 | 不应暗中改变的值 |
| --- | --- | --- | --- |
| 图稿入口 | TSV、宿主变量、面板位置 | 要展示的行、标题、面板矩形 | 原表的单位、列名、组的含义 |
| 应用里的转换函数 | 一行或一组业务记录 | 长表、派生列、明确的误差或箱界 | 其他面板的数据和样式 |
| `split` | 长表、有序样式表、组列名 | 有数据的组及其行 | 颜色、图例文字、外部表、系列绘制次序 |
| 系列组装 | 某组的行、选列和样式 | 按绘制次序排列的系列 | 之前构造的图表值、其他组的选项 |
| 图表编译 | 已求值的系列、轴选项、字体、绘图区 | 位置范围、刻度、图例与扁平图元 | 业务分类、统计口径 |
| 写出端 | 已定位的图元 | SVG、PDF、PNG 或终端表示 | 分组、数据位置和图例次序 |

增加[绘图函数](../DESIGN.md#绘图标准库的分工)时，先用独立调用和真实图稿核对参数、返回值、边界与错误位置。将函数加入相应源码，用 [`plot.hxs`](../../library/plot.hxs) 的末表达式选择公开的组和字段。同步[函数表](../FUNCTIONS.md#绘图标准库)和[接口测试](../../tests/standard_library.rs)。
若另建文件，在[嵌入表](../../src/syntax/parse/imports.rs)的 `LIBRARIES` 中用 `bundled!` 登记一次路径。内置文件彼此使用[相对路径](../spec/programs.md#静态导入)，只从嵌入表读取。各平台共用这张表。
按[单文件发行检查](#内置标准库与单文件发行)重建源码包、桌面程序和 WASM。用同一份入口在不提供库文件的条件下核对[各宿主的结果和诊断](data-graphics.md#分层图的跨宿主与跨格式验收)。

若函数只处理行和样式，先在 HXS 里验证。通用表运算超限时，单独提取输入、期望值和扣费记录，再查 HelixExpr。
逐次追加图表值时，先查[系列组装](large-data-graphics.md#隔离追加分组与写出)。图例若依赖所有系列的画框和字宽，由[图表编译](data-graphics.md#布局和来源)统一定位。
另设一套 HXS 图层记录再解释，会重复已有的系列选项检查，错误也可能离开原来的调用位置。

### 修改绘图库时的验收方法

每轮只改变行数、组数、每个面板的系列数或面板数中的一项。固定轴范围、画幅、样式和行序。先只返回组数，再依次构造系列选项、组装图表和绘制，记录首次失败的步骤。若只在打开矢量文件时变慢，另测输出字节数和查看器内存。

小样逐字节比较 SVG。大样核对全部顶点或圆心、系列和图例次序以及错误来源。图像相同时用[工作量报告](#按源码位置核对扣费)检查重复计算。探索时遇到的超限位置可能随实现改变。只有明确规定的上限才要求越界时始终报错。

复测[独立进程基线](large-data-graphics.md#可重复的基线)时，记录提交、工具链、HelixExpr 版本、构建模式、输入生成命令、像素尺寸和输出字节数。同机重复运行，分别报告耗时和峰值常驻内存的中位数及运行次数。更新基线时列出原值、新值和原因，区分计量规则变化与图稿变化。

### 何时增加 Rust 批量操作

[单面板试稿](#单面板的系列选项)在附上数据前先完成样式，8192 行、32 组在两种覆盖次序下均能画完。[按样式分组](#分组库验收)用 HXS 按键合并样式与数据组。两项均保留 HXS 实现。

若两份真实长表在同一操作上耗尽额度，先比较一次组装、共享分组和预处理输入。评估新操作时须备齐以下证据。

- 有可重放的输入和目标规模，能排除其他阶段的开销。若在构造系列选项时失败，单独加速分组还不能解决该用例。
- 写清输入输出、排序稳定性、重复键、缺组、空组、错误来源和资源计量。检查返回的大数组是否又会完整计入求值。
- 与最佳 HXS 写法比较相同规模的工作量、峰值内存和输出。若已有数值表可以直接表达，先复用现有入口。
- 保留小样等价测试和大样规模测试。新增公开操作前决定它属于通用表达式、绘图宿主还是制表工具，并记录选择理由。

若 HXS 已满足目标，记录适用规模并结束该项。不得为通过测试提高默认额度、遗漏数据或改变覆盖次序。

### 分组与组装

下表记录 HelixLang `d84abff` 的绘图实现和 HelixExpr 0.1.6。常规回归要求下列成功样本继续完成，探索样本只记录实测边界。

| 输入和变化量 | 常规回归 | 探索结果 |
| --- | --- | --- |
| H01 每系列 8 点，单面板 | 一次组装 2、8、32、128、256 个系列，逐顶点检查。前四档与逐个追加的 SVG 相同 | 逐个追加 256 个系列在第 209 次进入 `line` 时超限 |
| 1024 行长表，每组两个系列 | 2、8、32、128 组，按组和按层分别核对顶点、标记和图例 | 原来的逐组筛选在 64 组时只返回组数也会超限，见[分组实验](large-data-graphics.md#隔离追加分组与写出) |
| 32 组，每组两个系列 | 1024、2048、4096 行，两种覆盖次序均完成 | 8192 行仍得到 32 组，构造系列选项时在第 23 组的 `with` 超限 |
| 1024 行、8 组，每面板 16 个系列 | 1、2、4 个面板，复用与重算的 SVG 相同，逐点检查面板偏移 | 两种写法均完成，扣费差见[位置统计](#按源码位置核对扣费) |
| 1024 行、32 组，单面板 | 31 个单点组和一个 993 行组，保留全部散点和 32 项图例，只有一条数据折线 | 单点组不补线 |

复核组装边界时，把 H01 两段程序分别保存成图稿，只将生成组数的 `range(0,2)` 换成 `range(0,256)`。逐个追加会反复带回之前的系列，一次组装只在最后返回完整图表。常规测试要求一次组装成功，不要求旧程序永久失败。

复核行数边界时，沿用[两种覆盖次序](large-data-graphics.md#两种覆盖次序)的文件。第 i 行从 0 开始，三列依次为 i、文本 K 后接 i 除以 32 的余数、i 除以 7 的余数。按 K0 至 K31 排列样式，依次使用 `accent`、`Circle` 和带编号的图例。依次截断图稿，返回 `count(@parts)`、`count(@sets)` 和组装后图表的 `count(@c:items)`。前三档分别得到 32、32、64。最后一档在绘制前就已失败。

### 两份图稿的复用范围

[分组统计](../topics/groups.md)把两列统计量整理成长表。折线和点共用同一组数据，两个面板各自选择纵坐标。试稿按组键稳定排序一次，切片后按样式表顺序取回各组。构造系列时仍会排序，返回的选项保留各组记录。复用分组没有消除这部分成本。

[共享范围](../topics/shared.md)的六行记录按 `panel` 分组。测试保留原图的范围、误差线和标注，只把两次筛选换成同一个 `split` 调用。样式键依次为 top、absent、bottom，中间的空组跳过，结果与原图逐字节相同。它检验了面板顺序和误差列的保留。只有两个组时，两次筛选已能完成任务，未据此修改原图。

共享范围表的两组各有三行。[碱基组成表](#单面板的系列选项)另有四组，列名和样式也不同。C 只有一次观测，改为先画所有折线时，折线按 T、A、G 绘制，散点和图例仍按 T、C、A、G 排列。
[同色路线](../INTEGRATIONS.md#两条同色路线与返回点)还要求保留返回的顶点。三种图稿都能共用 `split`。固定排序、线宽和单点策略的 `series_rows` 保留为[试稿](large-data-graphics.md#最后附上数据行)。

用[分组统计的长表](../topics/groups.md#长表与样式表)逐项检查复用范围。最后一项只筛选展开后的行，保留完整样式表。

| 改动 | 应跟着变化 | 应保持原样 |
| --- | --- | --- |
| 把圆的半径从 3 改为 6 | 两个面板的圆和图例中的圆，必要时图例画框 | 样本中心、折线顶点和刻度 |
| 调换原表的行序 | 读表时的行号 | 按横坐标和当前纵坐标排好后的图 |
| 调换样式表的两行 | 组的绘制先后和图例先后，重叠处可见的颜色 | 每个键对应的颜色、标记和标签 |
| 改一个窗口的条数，仍在给定范围内 | 下面板的一点及相邻线段 | 上面板、两面板的横轴和图例 |
| 只给折线加虚线 | 图中折线，以及采用复合图例时的线样 | 每个散点内部的短横线 |
| 在长表中只保留负组 | 两个面板只画负组，图例只剩一项 | 负组的含义、颜色和标记 |

### 数值散点与 PNG

[数值表测试](../../tests/columns.rs)固定两轴范围为 0 到 999，在 1000×1000 的绘图区逐点核对网格顺序和圆心，并将 1 倍 PNG 的宽高与整幅图外框向上取整后的尺寸比较。靠近边缘的标记可能扩大外框，固定绘图区不能保证文件像素尺寸相同。

另用 Linux、Rust 1.100.1、上述同版绘图实现和 release CLI 独立测量。将[基线图稿](large-data-graphics.md#可重复的基线)保存为 `out/scale/single.hxs`。这里沿用自动轴范围和 CLI 默认 2 倍输出。每档启动三次独立进程，耗时和峰值常驻内存各取中位数，包含读表、编译和 PNG 写出。数值用于同机复测，不作 CI 阈值。

```sh
cargo build --locked --release --bin hxs
mkdir -p out/scale/p1
for n in 10000 100000 1000000; do
    awk -v n="$n" 'BEGIN {
        print "x\ty"
        for (i=0;i<n;i++) print i%1000 "\t" int(i/1000)
    }' >out/scale/p1/samples.tsv
    for i in 1 2 3; do
        /usr/bin/time -f '%e %M' target/release/hxs out/scale/single.hxs \
            --columns out/scale/p1/samples.tsv -o "out/scale/p1/$n.png"
    done
    wc -c "out/scale/p1/$n.png"
    file "out/scale/p1/$n.png"
done
```

| 行数 | 耗时（秒） | 峰值（KiB） | 像素尺寸 | PNG 字节数 |
| ---: | ---: | ---: | --- | ---: |
| 10,000 | 0.11 | 33,864 | 2038×2053 | 32,041 |
| 100,000 | 0.40 | 43,632 | 2049×2053 | 77,407 |
| 1,000,000 | 3.51 | 64,672 | 2061×2053 | 31,053 |

三档均为 23 个图元。PNG 压缩后的大小无法用来判断是否漏点，点数和位置由上面的网格测试核对。

### 按源码位置核对扣费

[项目入口](../../src/syntax/parse/imports.rs)共享额度，[普通求值](../../src/syntax/parse/eval.rs)逐次汇总独立额度。核对开启和关闭报告时的图形、返回值和退出状态。初始化失败、跨文件调用和超限时都要保留首错和调用链，读取统计时不重复执行输入。

HelixExpr 0.2.1 的 [`--profile` 报告](../spec/output.md#求值工作量)可以比较图形相同的两种写法。将 [H01](../HXS-STYLE.md#h01-先构造系列再放入新图表) 的两段图稿分别保存为 `out/scale/append.hxs` 和 `out/scale/batch.hxs`。只替换第一行的系列数，每条折线仍有八个点。

```sh
cargo build --locked --bin hxs
for n in 32 128 256; do
    for mode in append batch; do
        stem="out/scale/$mode-$n"
        sed "1s/range(0,2)/range(0,$n)/" "out/scale/$mode.hxs" >"$stem.hxs"
        target/debug/hxs "$stem.hxs" --profile -o "$stem.svg"
    done
done
```

| 系列数 | 逐个追加的总扣费 | 其中 `line` 的自身扣费 | 一次组装的总扣费 |
| ---: | ---: | ---: | ---: |
| 32 | 27,739 | 24,880 | 5,463 |
| 128 | 387,307 | 376,000 | 21,687 |
| 256 | 1,006,845（失败前） | 985,402 | 43,319 |

逐个追加 256 个系列时，第二行第 54 列的 `line` 进入了 209 次，最后一次超限。第一行和第二行的额度独立计算。表中总扣费含两次求值，不能用它直接推算最后一次求值还剩多少额度。

[分组测试](../../tests/grouped_series.rs)核对一次组装时每系列平均扣费向上取整后不随系列数增加而上升，位置数不随循环次数增加。对 1024 行、8 组、4 个面板，复用系列时扣费 273,916，重复分组和构造时为 658,657。两幅 SVG 相同。两种写法使用同一份库，各自从初始化到最后一幅图共用一份额度。

按上面的行数边界实验生成 8192 行、32 组，求 `count(@sets)` 时加上 `--profile`。第 23 组在 `with(mark=...)` 超限。此前已扣 997,314，其中 130,151 未归入位置。`options`、设置标记的 `with` 和设置图例的 `with` 分别扣除 92,936、89,094 和 89,412。三项均取自身扣费。试将显示图例时的两次 `with` 合成一次，超限推迟到第 29 组，仍未生成全部系列。下面保留这份试稿作对照。

[命令行测试](../../tests/cli.rs)核对正常结果、循环、跨文件调用和初始化失败的输出。两次各生成 60 万个数的绘图参数在独立额度下成功，共享额度时第二次失败。开启统计不改变这个边界。[宿主测试](../../tests/expr_host/drawing.rs)另核对外部闭包与项目文件同名时的归属，以及复用报告时清除旧数据。

### 单面板的系列选项

HelixExpr 0.1.7。按[行数边界实验](#分组与组装)生成 32 组，图例为 Item0 至 Item31。保存[阶段 F 的文件](large-data-graphics.md#阶段-f-单面板的记录数组)，在文件所在目录执行以下命令。按层绘制时把 `by_group` 换成 `by_layer`。峰值内存取不带报告的三个独立 release 进程的中位数。

```console
$ hxs single.hxs --data rows.tsv --data styles.tsv -o single.svg --profile
$ /usr/bin/time -f %M hxs single.hxs --data rows.tsv --data styles.tsv -o single.svg
```

从[阶段 E 入口](large-data-graphics.md#两种覆盖次序)逐步改写。先导入 `series_rows` 替换 `@batch:series`，保留两个绑定。再将构造 `@sets` 的表达式直接传给绘图函数。最后将 `@batch:split` 的结果直接传给 `@series_rows`。

| 写法 | 4096 行按组扣费 | 8192 行按组扣费 | 8192 行按层扣费 | 8192 行峰值 KiB（按组 / 按层） |
| --- | ---: | ---: | ---: | ---: |
| 阶段 E | 734,883 | 第 23 组超限 | 第 23 组超限 | 未测 |
| 最后附上记录 | 542,133 | 装入系列时超限 | 装入系列时超限 | 未测 |
| 只绑定分组 | 474,602 | 922,858 | 922,805 | 26,380 / 26,224 |
| 单面板一次求值 | 408,244 | 792,244 | 792,191 | 26,424 / 26,420 |

固定覆盖次序，4096 行的四份 SVG 逐字节相同。8192 行的两份成功输出也逐字节相同，各有 8314 个图元、1,707,567 字节。最后一步减少了扣费，峰值内存接近。装入系列失败前已扣 791,418，尚未计入被拒绝的那次请求，不能拿它当完整绘制的费用。

[分组统计](large-data-graphics.md#共用一次分组)保留双面板共用的分组，只替换系列构造函数，扣费从 8724 降至 7700。[碱基组成](large-data-graphics.md#各位置占比最高的碱基)保留逐行取最大值的步骤，同样替换后从 6185 降至 5413。两份输入各自正读、倒读，均与各自独立对照的 SVG 逐字节相同。前者对照原案例，后者对照直接列出各组坐标的图稿。

[分组测试](../../tests/grouped_series.rs)还单独检查轨迹保序和错误列名。常规回归检查新写法在指定规模完成、较小样本的输出等价和扣费下降，不固定扣费绝对值。该结果限于上述记录结构和图稿。

## 静态检查的离线核对

本轮暂不提供 `--lint`。重新评估时，每条规则都要给出可定位的源码范围、重复计算的原因和保持语义的改写。用跨文件调用、形参遮蔽和面板内独立排序检查误报与漏报。在 `a4ea2f5` 上检查 73 个受版本控制的 HXS 文件和 32 份 Markdown 中的 HXS 代码块。教程与技能模板按文件分别计数。新加的排序和反例放在本节，单独验证，不计入原样本。

### 重放与计数

在上述提交的仓库根目录执行下列命令，得到 209 行供人工检查。对照上下文，排除注释、字符串和循环的输入表达式。回调跨行时读到对应的右括号，`each` 只看花括号里的循环体。命令只定位候选行，不解析作用域。

```sh
git ls-files '*.hxs' 'docs/spec/*.md' 'docs/topics/*.md' 'docs/design/19-*.md' 'docs/design/20-*.md' docs/HXS-STYLE.md |
while read -r file; do
    awk 'FNR == 1 { code = FILENAME ~ /[.]hxs$/ }
         /^```/ && FILENAME ~ /[.]md$/ { code = $0 == "```hxs" }
         code && /(^|[^@:[:alnum:]_])(reduce|filter|sort_by|sort|options|range)[[:space:]]*[(]/ { print FILENAME, FNR, $0 }' "$file"
done
```

先模拟只看回调正文的规则，遇到自定义函数调用就停。再沿调用核对实参、形参和返回值。追加按 `reduce` 调用处计，其余按被重复执行的操作计。一个函数被两个面板调用时，函数内的同一处筛选只记一次。列入“符合”的是有重复开销的写法，小表也计入，不能据此断言超限。

| 初筛条件 | 符合 | 误报 | 漏报 | 核对位置 |
| --- | ---: | ---: | ---: | --- |
| `reduce` 回调直接把累加器传给 `line` 或 `scatter` | 3 | 0 | 5 | H01 第 11 行和第 19 篇第 321、325 行直接追加。第 19 篇第 225、259、262 行调用 `@series:add`，分组统计第 75、78 行调用 `@add` |
| 循环体内直接调用 `filter` | 2 | 0 | 2 | H02 第 28 行和第 19 篇第 296 行每组扫描整表。另两处在第 19 篇第 197 行、分组统计第 64 行的函数体内 |
| 循环体内直接调用 `sort_by` 或 `sort` | 0 | 2 | 0 | 第 20 篇第 363、478 行各排当前组的 `@p:rows`。原样本中未发现可以直接共用的循环内排序 |
| 循环体内直接调用 `range` 或 `options` | 5 | 5 | 0 | H01 第 10、11、17、18 行和 H05 第 86 行的内层 `range` 可共用。H01 第 18 行、H05 第 86、94 行及第 20 篇第 364、479 行的 `options` 依赖当前组 |

表中行号只对应 `a4ea2f5`。现行的[编写规范](../HXS-STYLE.md)和[分组统计](../topics/groups.md)仍按标题查找。原第 19、20 篇的程序分别见[逐条追加](large-data-graphics.md#分组系列试稿)和[一次组装](large-data-graphics.md#阶段-e-的结果)。例如 H05 第 86 行有两次调用，横坐标可共用，纵坐标仍随组变化。教程中顶层的样式和 `each range(...)` 中生成循环输入的调用都不计。此表只覆盖列出的函数名和人工核对过的调用路径。

H01、H02、H05 各有一对原程序和改写。下面补充排序对照及四种容易误判的程序。执行 `cargo test --test grouped_series` 验证返回值、绘制结果和排序扣费。要查看次数，把各段单独保存为 `check.hxs`，运行 `hxs check.hxs --profile`。

### 重复排序

两个面板使用相同的数据和排序键。把数组绑定与排序写在同一份图稿里，分别运行下面两段程序。

```hxs
[3,1,2] as @rows;
map([1,2],panel => sort_by(@rows,v => @v))
```

### 共用排序结果

两个面板均得到 1、2、3。这里面板一定存在，提前排序不会改变空输入时的报错行为。

```hxs
[3,1,2] as @rows;
sort_by(@rows,v => @v) as @ordered;
map([1,2],panel => @ordered)
```

### 不能直接移出的计算

```hxs
[3,1,2] as @rows;
2 as @n;
[
    reduce(@rows,0,(a,v) => @a+@v),
    map([[1,2],[3]],part => filter(@part,v => @v>1)),
    map([1,-1],direction => sort_by(@rows,v => @direction*@v)),
    map([1,3],n => range(0,@n))
]
```

第一项只累加标量，结果为 6。第二项分别在两个分片中筛出 2 和 3。第三项按升序、降序各排一次。第四项的形参 `n` 遮蔽外层的 2，生成的数组长度分别为 1 和 3。若把 `range(0,@n)` 移到回调外，两组长度都会变成 2。

HelixExpr 0.1.7 下，前两段的排序调用从两次减为一次，总扣费从 45 降至 33。第三段的排序也执行两次，但第二次必须保留。仅凭调用次数或输入变量名无法判断是否能共用结果。

若要重新评估公开提示，先验证能否跟踪局部和导入函数中的累加器、区分形参与外层绑定，并检查空输入时提前求值是否引入错误。提示还需保留原来的图层次序和已有系列。现阶段用 `--profile` 找到重复执行的位置，再按编写规范检查。

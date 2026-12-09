# HelixLang 第三轮：让样张读得到数据

> 状态：**已定并落地（2026-12-09，§8 的三条按建议定）**。第二轮的五项在 `PLAN2.md` §7。
> 这一轮不加语法体系，只做两件事：给 `hxs` 一个读表的口子，让 `figures/` 里出现第一张由
> 数据长出来的图。判据沿用 `PLAN.md` §1，完成定义沿用它的 §4 并消掉 `PLAN2.md` §7 那条例外。
>
> 参照：`ref/pgf_3.1.12.tds/pgf/` 下的 TikZ 3.1.12 源码与手册。

## 0. 结论

| # | 缺口 | 结论 | 优先级 |
| --- | --- | --- | --- |
| 1 | `figures/` 里没有一处**数据** | **做** `hxs --data a.tsv`：一张表绑成一条 `Var::Records` | P0（M） |
| 2 | 两列拼不成一条线 | **做** `points( $表, x, y )`：与 `count` / `sort` / `item` 同族，产出一条 `Polyline` | P0（S） |
| 3 | 第一张数据图 | **做** `figures/coverage.hxs` + `figures/coverage.tsv`：一张覆盖度剖面 | P0（S） |
| 4 | 图自己读文件（`data "a.tsv";`） | **不做**：库还是 `compile_with(source, vars)`，读文件是 CLI 的事 | — |
| 5 | CSV 的引号、逗号、转义 | **不做**：TSV；字段里没有 tab，也就不需要引号规则 | — |
| 6 | 缺值（空单元格） | **数值列里的空报错**，不补 0、不静默把整列退成文本 | — |
| 7 | 数据尺度（对数轴、单位换算、`0..3.0` → 像素） | **不做**：表里存画布像素；映射归调用方（`PLAN2.md` §3.4） | — |
| 8 | 一张图读多张表 | **做**：`--data` 可重复，表名取文件名 | P1（S） |

这一轮的产出**不是产品 API**，是**样张与测试的入口**。下游应用仍然用 `compile_with`
把数据交成 `Vars`；`--data` 只是让 `.hxs` 文件在仓库里能被 `hxs` 一条命令编译，从而让
"一列数据"这件事在 `figures/` 里看得见、锁得住。

## 1. 盘点：语言会说的，样张一句没说

### 1.1 五张图各自证明了什么（四张样张 + 教程那张）

| 样张 | 坐标代数 | 形状锚点 | `corner` | 序列 | 数据 | 公式 | 网格 | 树 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `tree.hxs` | 有 | 无 | 无 | 无 | 无 | 无 | 无 | 有 |
| `primer.hxs` | 无 | 无 | 有 | 无 | 无 | 有 | 无 | 无 |
| `bars.hxs` | 有 | 无 | 无 | 无 | 无 | 无 | 有 | 无 |
| `callout.hxs` | 有 | 有 | 有 | 无 | 无 | 无 | 无 | 无 |
| `unit-circle.hxs` | 有 | 无 | 有 | 无 | 无 | 有 | 无（手写） | 无 |

**"序列"与"数据"两列是空的**，一格都没有。

### 1.2 数一数：`$` 出现 33 次，没有一次是数据

`figures/` 与 `tutorial/` 里 `$` 一共 28 次（`bars.hxs` 16、`unit-circle.hxs` 12），
`let` 一共 12 条。它们全是**版面算术**：`$( $base + 42 * $unit )`、`$( $cx + $r * $c )`。
没有一处前缀是调用方交进来的——`hxs` 命令行根本不给绑变量的口子，`Vars::new()` 永远是空的。

这不是漏写，是**没有入口**。语言的能力（`Var` 的十一种、`for` 复制、`count` / `sort` /
`item`、`width()`）在仓库里只有两个消费者：`tests/` 里的 Rust，和看不见的下游。
README 说 "`figures/*.hxs` 是看每个特性最快的方式"——这句话目前对"数据"这一块是假的。

### 1.3 那张图其实已经存在，只是跑在测试里

`tests/data.rs` 有四分之三周期的正弦，41 个采样点，轴、刻度、折线全从同一列数长出来。
它顶上的注释把原因写在第一段：

> 这一份没有 `.hxs` 样本，`hxs` 也不绑数据（§3.4 的例外）

`PLAN2.md` §7 把这记成完成定义的一条例外，并且写了触发条件：**第一张"数据一改就要重出"
的图**。那张图现在就在 `tests/data.rs` 里，只是它不能以 `.hxs` 的形态存在——这正是这一轮
要拆掉的东西。

### 1.4 为什么不在文件里写 `data "a.tsv";`

这是最容易想到的做法，也是**唯一必须拒绝**的做法。图是数据不是程序，一层意思是"没有运行期"，
另一层是 `compile(source)` 是**纯函数**：同样的字节进，同样的 IR 出。让 `compile` 读文件，
这个签名就得带上"工作目录"或一个文件回调，`tests/golden.rs` 的逐字节比对也就不再只依赖源码。

读表是**调用方**的事。`hxs` 是一个调用方，下游应用是另一个，两者做的事一样：把表变成
`Vars`，再交给 `compile_with`。库一行都不用改。

## 2. 判据

沿用 `PLAN.md` §1 六条，补一条只对这一轮有效的：

7. **入口也要有验收**。`--data` 没有 IR、没有 SVG，它的验收只能是"同一份源码 + 不同的表，
   出不同的图"与"表坏了就报在那一行、那一列"。这条替代不了第 1 条（有图在用），所以
   §3.3 那张样张是交付物的一部分，不是附加题。

## 3. 逐项

### 3.1 `--data`：一张表绑成一条记录列

**格式。** TSV，第一行是表头，tab 分隔：

```text
pos	depth
0	0
7.5	12.4
15	15.1
…
```

- 空行跳过；`#` 开头的行整行跳过（`#` 与注释同一条规则，图里的注释也是 `//`，这里不另立
  一个字符）。行号仍是文件里的行号，诊断指在作者看的那一行。
- 表头的每个名字必须匹配 `[A-Za-z_][A-Za-z0-9_]*`，因为它要变成 `$表:字段` 里的字段。
  不合法的名字报错并给出列号（第几列、叫什么），**不自动改名**——自动改名会让
  `$t:head_gap` 与 `head.gap` 的对应关系变成一个猜谜。
- 每一行的字段数必须等于表头，少了多了都报错，带行号与两边的数。末尾多一个 tab 就是多一个
  字段（Excel 导出偶尔带一个），报错时看得见，比悄悄吞掉好。

**类型按整列判，不按格判。** 一列里每一格都能读成 `f64`，这一列是数值列；否则是文本列。
判定在**整列**上做，因此：

- 数值列里出现一格空（`n/a`、`--`、空串），报“`depth` 这一列不是一种东西：第 2 行起是数，
  这一格是 `n/a`；一列要么都是数，要么都是字”。三个出口：补一个数、整列都写成字、删掉那一行。
  **不补 0**（补 0 会把一条缺口画成一次跌破），也**不悄悄把整列退成文本**（退了之后
  `$( $t:depth * 2 )` 会在另一处报一个看不懂的错，而错误已经离原因二十行远了）。
- 文本列的判定是"不是每一格都能读成 `f64`"，所以 `L01`、`1e-3`、`NA` 都落进文本列；
  `1e-3` 在数值列里是 `0.001`，在文本列里是那三个字符——判定的结果是整列的，图里看到的是
  一致的。
- 表里一列都没有（只有表头）报错："这张表只有表头"。

**绑定。** 一张表绑成 `Var::Records`，每行一条 `Record`，字段名就是列名，字段值是
`Var::Num` 或 `Var::Text`。于是 §2.10 那套逐行引用原样生效：

```text
rect ($bar_x, 60) ($( $bar_x + 28 ), $t:depth) fill=track;
```

**为什么不绑成 `Nums` 一列一列。** 一行里的几个量属于同一个数据点，这是 §2.10 定下的；绑成
平行序列，等于让每一个引用点自己保证"两列对齐"，错开一行图照样画得出来。

**表名取文件名。** `coverage.tsv` → `$coverage`。文件名去掉扩展名后不是一个合法标识符
（数字开头、带 `-` 或中文），**整张表都不收**：图里写不出 `$2x`，也写不出
`$coverage-2024`（那读作减法），把文件名改成图能说的词，比让编译器替它改一个名字好。
不改名、也不加开关——一个只在出错时才有用的键，等它真被需要再说。

**可重复。** `--data a.tsv --data b.tsv` 绑两张表；两张表算出同一个名字（`a.tsv` 与
`a.txt`）报错，不覆盖。

**没有 `--data` 时逐字节不变。** 四张老样张的 golden 一个字节都不动，这是 §3.4 的断言之一。

### 3.2 `points( 表, x, y )`：两列拼成一条线

`line` 要的是**一串点**（`Var::Polyline`），而 `--data` 给的是**一条记录列**。中间这一步
不能靠引用语法补：`line $t:pos` 是"一个数"，`line $t` 是"一条记录，写 `$名字:字段`"。
所以补一个说法：

```text
let curve = points( $coverage, pos, depth );
line $curve stroke=accent width=2;
```

- 两个字段名是**裸词**，不是变量：它们指的是列，不是值。写成 `$pos` 会让读者以为有一个叫
  `pos` 的数。
- 产出一条 `Var::Polyline`，一行的第 `i` 个点是 `(第 i 行的 x, 第 i 行的 y)`，行序就是表
  的行序（`sort` 之后的行序也照这个走）。
- 两列都必须是数值列；文本列报"`$t` 的 `name` 是一列字，画不成坐标"。
- 字段名错时报错并列出这张表有哪些字段，与 `$t:字段` 同一条话术。
- 与 `count` / `sort` / `item` 同族：**占满右端**，不带 `for`，也不许写成 `points( … ) + 1`。
- 落在 `vars.rs` 的 `let` 求值里，与 `sort` / `item` 挨着：这几个是"一列的说法"，不是
  算式函数。

**为什么不做成 `line ( $t:pos, $t:depth )`。** 那会把"一行一个点"和"一条线"混在一起：
`(…)` 是一个坐标位，里面放不下一列。要一列进一个坐标位，只能是 `Polyline`，而 `Polyline`
只能从"一列点"来——`points()` 就是这个转换，只做一次，写在一处。

### 3.3 第一张数据图：`figures/coverage.hxs`

一张测序覆盖度剖面：x 是位置（0–6.0 kb，画成 80–600 px），y 是深度（0–300×，画成 60–300 px），
两个峰，一条阈值线。数据 60 行，写在 `figures/coverage.tsv` 里——**这 60 行正是这张图的理由**：
它们不能写在 `.hxs` 里，写进去图就不是图了。

草稿（这是 §3.3 的验收目标，不是示意）：

```text
layer 0;
rect (0, 0) (640, 360) fill=bg;

style lattice = stroke=border width=1 dash=2,4;
grid (80, 60) (600, 300) step=(40, 40) style=lattice;

layer 1;
// 一条折线：整张表按行序接起来
let curve = points( $coverage, pos, depth );
line $curve stroke=accent width=2 cap=round;

layer 2;
// 最高的那一行：排序之后取最后一行，位置与读数都从它来
let n = count( $coverage );
let by_depth = sort( $coverage, depth );
let peak = item( $by_depth, $n - 1 );
point ($peak:pos, $peak:depth) name=peak dot fill=warm;
text ($peak:pos, $( $peak:depth + 14 )) $peak:depth decimals=1 anchor=c size=11 color=warm;

// 阈值：一条虚线，标注写在右端
line (80, 120) (600, 120) stroke=warm width=1 dash=4,4;
text (600, 128) "目标 100×" anchor=e size=11 color=warm;

// 轴：刻度只在两端，中间交给网格
text (80, 44) "0" anchor=c size=11 color=text_dim;
text (600, 44) "6.0 kb" anchor=c size=11 color=text_dim;
text (72, 60) "0" anchor=e size=11 color=text_dim;
text (72, 300) "300×" anchor=e size=11 color=text_dim;
text (80, 330) "覆盖度" size=18 color=text;
```

这张图用上四样在 `figures/` 里**一次都没出现过**的东西：`--data`、`points()`、`count()`、
`sort()` / `item()`。它没有用上任何新语法（除 `points`），所以它同时是一张"语言已经够用"
的证据。

**它不证明的东西，要说清。** 它不证明"图会算尺度"：`pos` / `depth` 两列存的就是画布像素，
`0..6.0 kb` 到 `80..600 px` 的映射在生成 tsv 时做完（`PLAN2.md` §3.4 已定：采样与映射在
调用方）。把 `depth` 写成 0–300 的原始值、让图里乘 0.8，也能写（`$( $t:depth * 0.8 )`），
但 `points()` 收的是两列，不是两个算式——这不是缺口，是"映射归调用方"的同一条规则。

### 3.4 测试与 golden

- `tests/golden.rs` 现在五张图各自一条测试，外加两条集合断言：`figures/*.hxs` 与
  `golden/*.svg` 一一对应；`.tsv` 不算样张。第五张那个测试自己读
  `figures/coverage.tsv`、调 `table::read`、把那一列记录放进 `Vars` 再 `compile_with`——
  与 `hxs --data` 走同一条路。**不能靠"同名 tsv 自动加载"**——那是 §1.4 拒绝的隐式。
- `tests/cli.rs` 加五条错误：表找不到、字段数不齐、数值列里有空、表名不合法、两张表同名。
  每条断言落在 `file:line:col` 的形状上，与现有诊断一致。
- 一条"数据是活的"的测试：同一份 `coverage.hxs`，把 `coverage.tsv` 的一个数改掉，**只有**
  那条折线（和挂在峰值上的那个点、那句字）动，其余图元逐字节相同。这条测试同时锁住"没有
  隐式缩放"：改一个数不牵动别处。
- 库层不测 `--data`：`--data` 是 `bin/hxs.rs` 的事，它做的事就是"tsv → `Vars`"，可以在
  `bin` 的单元测试里测，与 `destination()` 那几条同处。

### 3.5 错误的形状（一句话一条）

| 情形 | 报什么（`figures/a.tsv` 是例子里的表） |
| --- | --- |
| 表找不到 | `figures/nope.tsv: No such file or directory (os error 2)` |
| 空表 | `figures/a.tsv:1:1: 这张表是空的` |
| 只有表头 | `figures/a.tsv:1:1: 这张表只有表头，没有一行数据` |
| 字段数不齐 | `figures/a.tsv:2:1: 这一行有 3 个字段，表头是 2 列（pos、depth）` |
| 数值列里有空 | `figures/a.tsv:3:3: `depth` 这一列不是一种东西：第 2 行起是数，这一格是空的；一列要么都是数，要么都是字` |
| 表名不合法 | `figures/2x.tsv: 文件名 `2x` 不是标识符（表名要字母或 `_` 开头），图里写 `$表:字段`` |
| 两张表同名 | `figures/a.txt: 表名 `a` 前面已经用过（一张图里一个名字只能是一张表）` |
| `points` 的列不是数 | `figures/a.hxs:3:13: `$t` 的 `name` 是一列字，画不成坐标` |
| `points` 的字段不存在 | `figures/a.hxs:3:13: `$t` 没有 `depht` 这一项（有：depth, name, pos）` |

## 4. 顺序

1. **tsv → `Var::Records`**（纯函数，落在 `bin/hxs.rs` 或一个新的 `src/table.rs`，六条错误
   一起写）。先测，因为它不依赖 CLI 的其它部分。
2. **`--data` 接线**：可重复、表名、与 `--font` 并列。`compile_with_font(&src, &vars, &font)`。
3. **`points()`**：`vars.rs` 的 `let` 求值，与 `sort` / `item` 挨着；`calc.rs` 大概不用动。
4. **样张 + golden**：`figures/coverage.tsv` 与 `coverage.hxs`，注册进 `tests/golden.rs`。
5. **文档**：`HELIXLANG.md` §2.9 加"一张表"、§2.10.1 加 `points`；README 的 Quick start 加
   一条；`PLAN2.md` §7 的例外与 `tests/data.rs` 顶上那句注释一起改掉。

## 5. TikZ 对照：`plot file` 与"表"之间的距离

TikZ 核心没有"读一张表"这回事，最接近的是 `\draw plot file{…}`，读的是 gnuplot 写出来的
两列坐标文件（`pgfmanual-en-tikz-plots.tex:265-271`，`plot x*sin(x)` 先写
`\meta{prefix}\meta{id}.table`，再"as if you had said `plot file{…table}`"）。同一节的
`plot[id=…] function{…}` 更直接：它调外部程序 gnuplot，把表达式算成表
（`:273-290` 明说要 `--shell-escape` 与装 gnuplot）。

三处差别，每一处都是有意不抄：

- **谁算数。** TikZ 把"表达式"交给 gnuplot（外部程序），我们不做表达式——`points()` 只把
  已经存在的两列接起来。这条与 §2.9.1 拒绝 `plot (\x, {sin(\x)})` 是同一条。
- **表里有什么。** gnuplot 的 `.table` 是两列坐标、没有表头、没有类型、没有多列；我们是
  带表头的多列表，因为一张覆盖度表要同时给位置、深度、以及可能的标签——那也是 `Records`
  存在的理由（§2.10）。
- **什么时候读。** TikZ 在排版时读文件（TeX 的 IO）；我们在**编译之前**读，读的结果是
  `Vars`，之后 `compile_with` 仍是纯函数。这一条是 `PLAN.md` §1 第 3 条的延长线。

`\addplot table` 是 pgfplots 的，不在 `ref/pgf_3.1.12.tds` 里，不引。

## 6. 核对记录

- `ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tikz-plots.tex:265-271`：`plot file` 的路径、`.table`
  后缀、"read as if you had said `plot file{…}`"。
- 同文件 `:273-290`：`plot function` 要 gnuplot 与 `--shell-escape`。
- 同文件 `:394-407`：`raw gnuplot`，把一整段脚本递出去——我们连这条路都不开。
- 本仓库：`src/vars.rs` 的 `Var` 十一种（`:135-165`）；`src/calc.rs:47` 的"对一句话那一侧
  的答法"（`width()` 收一句话）；`tests/data.rs` 顶上的例外；`tests/golden.rs` 的四张图；
  `PLAN2.md` §3.4 与 §7。

## 7. 完成定义

沿用 `PLAN.md` §4 七条，然后：

- **`PLAN2.md` §7 的例外删掉，不续期。** `Var::Polyline` 从此有 `.hxs` 样本
  （`figures/coverage.hxs`），验收不再落在 `tests/` 里。删的是例外本身，规则（"曲线由数据来，
  采样在调用方"）留在原处。
- **四张老 golden 逐字节不变。** 没有 `--data` 的编译路径一个字节都不许动；这条比"新图对"
  更能证明入口没有污染核心。
- §3.5 的九条错误各有一条测试；`cargo test`、`cargo fmt --check`、`cargo clippy --all-targets`
  干净。

## 8. 三条已定（按建议）

1. **格式：TSV。** 文本列里逗号太常见（"第 1,024 位"、千分位、中文句读），CSV 于是必须带
   引号规则与转义，那是 RFC 4180 的一整套；TSV 里 tab 几乎不会出现，一列就是一段字节。
   代价写在这里：Excel 默认存 CSV，要另存一次；表读不动的那些话术（"这一行只有 1 个字段"）
   顺带提一句"CSV 请另存为 TSV"。
2. **表名：文件名去掉扩展名。** `coverage.tsv` → `$coverage`；不是标识符就整张表都不收，
   不加 `--name`。理由：第一张表不撞；一个只在出错时才有用的键，不如等它真被需要。若哪天
   真需要，`--data name=coverage:figures/coverage.tsv` 这种 `名字=路径` 的写法也可以，但那
   要多一条命令行解析规则，现在不写。
3. **数值列里的空：报错。** 不补 0（会把"这里没有数据"画成"这里掉到 0"，读者看不出区别），
   也不整列退成文本（错误会跑到二十行之外）。报错最吵，但也只有报错能让作者决定那一个缺口
   该怎么画（断线？跳过去？画成 `gap` 色？——那是调用方的决定，不是表的）。

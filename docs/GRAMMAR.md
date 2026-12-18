# 语法结构图

本文说明 `.hxs` 输入如何经过变量展开、算式求值与语句解析，供维护解析器时查阅。
语法和语义的规范以 [`HELIXLANG.md`](HELIXLANG.md) 为准；这里描述当前实现，不另立一套规则。

解析器是 `src/syntax/parse/mod.rs` 的 `parse_subset`，用 Chumsky 文法把展开后的源码读成
`src/syntax/ast.rs` 里的 `Stmt`。算式语法由 `src/syntax/calc_syntax.rs` 检查，`src/syntax/calc.rs` 负责求值。
`src/syntax/vars/` 在语句解析前查找和替换变量、展开 `each`。

## 输入经过的阶段

```text
.hxs 源码
  → vars：绑定变量、展开 let 与 each、记录源行列映射
  → calc_syntax / calc：检查算式语法并求值
  → parse：语句与块变成 ast::Stmt
  → compile：按语义解释键、名字、坐标和样式
  → IR
```

`let`、变量和算式先在 `vars` 中处理，所以解析器收到的通常已是具体数值与已展开的语句。
`math "…"` 与 `tree "…"` 的字符串内容分别交给公式排版器和 Newick 解析器，不由解析器拆开。

## 词法与语句

文法的终结符是普通字符序列，不另走一套分词表。空白分隔记号，`//` 到行尾是注释，双引号
字符串保持为一个整体；字符串内的标点不参与外层语法。数字超出有限 `f32` 绘图范围时报错；
`|` 只能组成 `-|` 或 `|-`，`#` 只用于颜色，不是注释符。

文件由语句组成。普通语句以分号结束，块语句以右花括号结束，语句可以跨行或同行连写；多余的分号
（空语句）忽略。`paths` 块至少需要一条路径，空块报专门的错误。
语句名见 `src/syntax/ast.rs` 的 `STATEMENTS`，各语句的写法见 `HELIXLANG.md` §2.2。
语句名与 `Stmt` 变体不一一对应。`chart`、`boolean`、`svg` 分别生成 `Stmt::Chart`、
`Stmt::Boolean`、`Stmt::SvgPath`。`project` 把三维几何投影后展开为二维语句。
`each` 在解析前由 `vars` 展开。

主要块语句：

| 块 | 块体 | 解析结果 |
| --- | --- | --- |
| `pic 名字 { … }` | 文件开头的图块定义 | 登记到解析器的图块表，`usepic` 展开为 `Stmt::Group` |
| `group … { … }` | 通用语句 | 一个带嵌套语句的 `Stmt::Group` |
| `paths … { … }` | 可并成一条复合路径的形状语句 | 一个 `Stmt::Paths` |
| `edges … { … }` | 终点与该臂的键 | 展开为多条路径语句 |
| `row … { … }` | 字符串格与 `math "…"` 格 | 一个 `Stmt::Row` |

`edges` 接受坐标或 `+` / `++` 相对端点，合并共享键与每臂键后展开成 `line` 或 `bend`。
`row` 块只收文字格与 `math "…"` 格，按源顺序构成 `RowPiece`，换行记为 `RowPiece::Break`。`text` / `math` 收字符串
或数值标签，数值格式（`decimals`、`fixed`、`pad`、`prefix`、`format`）与数字词共用
`ast::printed_number`。

## 坐标、步进与键值

坐标由括号包围，先写一个坐标原子，再按从左到右的顺序写坐标算子：

```text
coord       := "(" coord-atom coord-op* ")"
coord-atom  := pair | polar | name | anchor | relative-placement | projection
coord-op    := across | down | advance-step | non-advance-step | interpolation
```

原子与算子的参数约束见 `HELIXLANG.md` §2.1–2.2。坐标内的括号属于坐标语法；数值计算要写
`$(…)`，不能把任意算术直接写入坐标。`line` 支持直线、`sin`、`cos`、`-|` 与 `|-` 步进，
每步只允许一种走法。

键通常以空格分开，写作 `key` 或 `key=value`；逗号不是键分隔符。值可以是数字、裸词（含
`text@0.3` 透明度后缀）、文字、颜色字面量、数对、三项以上的数值列表、范围或旁注形式，
也可以递归包含 `{键=值}` 键组与 `[键=值]` 标注选项。`text` 与 `math` 不接受 `opacity=`，
透明度写在颜色值上。同一解析阶段出现重复键时保留第一项，后来的值不覆盖它；具体哪些键
接受哪类值由编译阶段校验。

## 算式与外部文本

`$(…)` 是 `vars` 阶段识别的算式边界。`calc_syntax::located` 解析算式，保留各项在源码中的字节位置。
`calc::evaluate_tree` 直接在这棵树上求值。遇到求值错误，`vars` 把字节位置换成字符列。
`let` 的数值算式也走这条路径。公开的 `calc_syntax::parse` 从同一棵树生成不带位置的 `Expr`。

引号字符串在外层是一个整体。公式字符串交给 ratex；树字符串交给 Newick 解析器；普通文字
保持字符串，之后由编译阶段的文本与标注处理解释其内部标记。这些子语言各有自己的边界与错误来源。

## 错误与恢复

解析与编译阶段的诊断都是英文。语句边界上的未知词报告 `Unknown statement`，给出几个可用语句名，
编辑距离不超过 2 时另给最近的一个；其他语法错误报告
`Invalid syntax here: expected … but found …`；输入在语句或块中间结束时提示检查未完成语句或
未闭合块。Chumsky 恢复时记录的错误同样作为解析失败返回，不返回部分语法树。

语句错误在分号或块边界恢复，随后继续解析；`edges` 的每臂和 `row` 的每格在各自分号处恢复。
因此解析器可以一次报告多条诊断，但结构错误可能改变后续分隔符的归属，不保证列出全部错误。
未闭合块在输入结束处报告，缺少分号定位到遇到的块边界。

诊断使用原文行号与字符列。`vars` 展开会改变文本长度和行数，因此通过行表与逐列来源映射
把解析器报告的位置映回输入文件。覆盖范围包括标量文本、不同长度的运行列、记录字段按列
展开与按键选行、折叠算式、`pick` / `mix` 生成值、中文前置行，以及 `each` 的多份长短值、
多字节字符、多行替换值和循环后的语句；同一行里列宽变化的展开语句与普通语句前后相接时
也映回原文。

## 测试

生产入口 `compile` 只走 `parse`，没有第二套解析器。`tests/parse.rs` 在
`figures/`、教程、skill 模板、主题页代码块和 `HELIXLANG.md` 的 `hxs` 示例上检查展开后的源码
能被解析并编译，并覆盖诊断列映射、重复键首项规则与错误恢复位置。`src/syntax/parse/tests.rs` 的单元
测试覆盖各语句分支、坐标链、键值边界与恢复行为；`src/syntax/calc_syntax.rs` 与 `tests/calc.rs` 覆盖
算式语法。

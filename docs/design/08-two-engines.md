# 两个引擎的分歧：CeTZ 与 TikZ

行号按 `3b19d2b` 的工作树记；参考项目是 TikZ 3.1.12（`ref/pgf_3.1.12.tds/`）与 CeTZ 0.5.3（`ref/cetz-0.5.3/`）。

同一类图，TikZ 写成一段路径语法，CeTZ 写成一串函数调用。这一篇比较两边在入口、状态、坐标、样式、元素、几何、文字与输出上的做法，再说明 CeTZ 为什么取这些做法，最后列出我们取哪几条。

## 1 入口

TikZ 的入口是 `tikzpicture` 环境，里面是一段由 TikZ 自己解析的路径语言：

```tex
\begin{tikzpicture}
  \draw (0,0) -- (1,0) -- (1,1) -- cycle;
\end{tikzpicture}
```

`--`、`..`、`node`、`foreach` 都是宏；一条语句里同时写路径、样式与节点。

CeTZ 的入口是 `canvas({...})`，里面是一串函数：

```typ
#cetz.canvas({
  import cetz.draw: *
  line((0, 0), (1, 0))
  line((1, 0), (1, 1))
})
```

`canvas` 收一个代码块，Typst 先求值，得到一组 element，再交给 canvas 处理（`manual.typ:155`）。draw 函数在 canvas 内导入，因为 `line` 这类名字会盖住 Typst 自带的函数（`manual.typ:105`）。

TikZ 能把 `--` 写成语法，是因为它跑在 TeX 上，可以用 catcode 与宏把字符流重新解释。Typst 没有这一层，包只能提供函数，不能新增语法。CeTZ 的函数式接口不是审美选择，是宿主允许的入口。

我们有自己的 parser，语法不必受宿主限制；文件里也就没有宿主语言那样的循环、条件与函数值。

### 1.1 写法对照

| 要画的东西 | TikZ | CeTZ |
| --- | --- | --- |
| 折线 | `\draw (0,0) -- (1,0) -- (1,1);` | `line((0,0), (1,0), (1,1))` |
| 闭合 | 末尾写 `-- cycle` | `line((0,0), (1,0), (1,1), close: true)` |
| 三次曲线 | `\draw (0,0) .. controls (.5,-1) and (1.5,1) .. (2,0);` | `bezier((0,0), (2,0), (.5,-1), (1.5,1))` |
| 圆 | `\draw (0,0) circle (1);` | `circle((0,0), radius: 1)` |
| 过两点的圆 | 半径要先算，再写 `circle [radius=…]` | `circle((0,0), (1,0))` |
| 三点圆 | 没有直接写法 | `circle-through((0,0), (1,0), (0,1))` |
| 矩形 | `\draw (0,0) rectangle (1,1);` | `rect((0,0), (1,1))` |
| 文字 | `\node at (0,0) {A};` | `content((0,0), [A])` |
| 极坐标 | `(30:1)` | `(angle: 30deg, radius: 1)` |
| 相对坐标 | `++(1,0)` 或 `+(1,0)` | `(rel: (1,0))` |
| 锚点 | `(a.north)` | `"a.north"` |
| 两点之间 | `($(a)!0.5!(b)$)` | `(a, 0.5, b)` |
| 垂足 | `($(a)!(p)!(b)$)` | `(p, "_|_", a, b)` |
| 箭头 | `\draw[->] (0,0) -- (1,0);` | `line((0,0), (1,0), mark: (end: ">"))` |
| 样式 | `\draw[red, thick] …;` | `line(…, stroke: (paint: red, thickness: 1pt))`，或先 `set-style(stroke: red)` |
| 循环 | `\foreach \x in {0,1,2} { … }` | `for x in range(3) { … }` |
| 交点 | `name intersections={of=a and b, by=i}` | `intersections("i", { … })`，点叫 `"i.0"` |
| 装饰 | `[decorate, decoration={snake}]` | `cetz.decorations.wave(line(…), amplitude: .25)` |
| 定宽文字 | `\node[text width=3cm, align=left] {…};` | `content((0,0), box(width: 3cm)[…])` |
| 命名组 | `\begin{scope}[local bounding box=g] … \end{scope}` 后写 `(g.north)` | `group(name: "g", { … })` 后写 `"g.north"` |
| 3D | `\usetikzlibrary{3d}`，再用 `canvas is … plane` | `ortho({ … })`，坐标直接写 `(x, y, z)` |

### 1.2 这些写法说明了什么

第一处：TikZ 的句子以分号结尾，分号之前可以同时有路径、样式与节点；CeTZ 的一句就是一个函数调用，样式是命名参数，节点另起一个函数。TikZ 的 `--`、`..`、`rectangle` 是路径语法里的动词，CeTZ 的 `line`、`bezier`、`rect` 是三个函数名。

第二处：TikZ 把坐标与选项分开，方括号里是选项，括号里是坐标；CeTZ 把两者放进同一个实参表，位置参数是坐标，命名参数是样式（`line((0,0), (1,0), stroke: red)`）。因此 TikZ 能给一条路径整体加选项，CeTZ 的选项按元素给，路径上的每个点没有单独的选项。

第三处：TikZ 的循环、计算与样式定义都在 TikZ 的语法里（`\foreach`、`$…$`、`foo/.style`）；CeTZ 把这些交回 Typst（`for`、表达式、字典变量与 `..` 展开）。CeTZ 的图里可以夹任意 Typst 代码，TikZ 的图里只能写 TikZ 认得的语法。

第四处：坐标的写法反映求值时机。TikZ 的 `($(a)!0.5!(b)$)` 在解析时算成寄存器里的点；CeTZ 的 `(a, 0.5, b)` 是一个数组，交给 `_resolve-system` 判成插值。TikZ 的 `(a -| b)` 是语法的一部分；CeTZ 的 `(a, "|-", b)` 是数组里的一个字符串，`_resolve-system` 看见它才走正交那条路。

第五处：加新东西的位置不同。TikZ 加一个形状要 `\pgfdeclareshape`，加一种路径动作要改 parser 或加一个 key；CeTZ 加一个图元就是加一个函数，函数里解析坐标、往 ctx 里写路径，样式与锚点另立两张表。前者的语法由 `.code.tex` 定义，后者的“语法”由函数的参数表定义。

## 2 状态

TikZ 的状态放在寄存器与全局键表里：当前变换、线宽、颜色、键值都能由 `\tikzset` 或 scope 改写，TeX group 结束时恢复。坐标在解析时算成寄存器里的点。

CeTZ 的状态是一个字典 `ctx`：`length`、`transform`（4×4 矩阵）、`prev`、`nodes`、`groups`、`style`、`shared-state`（`src/canvas.typ:44`）。文档把 `length`、`transform`、`background`、`debug`、`shared-state` 列为稳定字段，其余算内部（`docs/advanced/custom-types.mdx`）。每个 element 是 `ctx => ...` 的函数；`scope` 在 ctx 上开一层，退出时只把 nodes 与 shared-state 交回外层，样式与变换留在里面（`src/draw/grouping.typ:93`）。文档把 `scope` 与 `group` 的差别写在一处：scope 泄漏元素与锚点，group 自己成为一个有名字的元素（`src/draw/grouping.typ:80`）。

Typst 的函数之间没有隐式的绘图上下文，跨元素的量只能由调用方显式传下去。CeTZ 把整份上下文收进一个字典，`scope` 在它上面开一层。这样写，每个 draw 函数都要接 ctx，组合靠函数值与数组；作用域因此可以嵌套，也不必在退出时恢复任何全局表。

## 3 坐标

TikZ 的坐标在解析期变成点：`(30:1)` 读成极坐标，`(a.north)` 查节点锚点，`($(a)+(1,0)$)` 交给 calc 库算。表达式与坐标写在同一条语法里。

CeTZ 的坐标是值：字典 `(angle: 30deg, radius: 1)` 或数组 `(1, 2)`。`_resolve-system` 按键集判断是哪个系统，再分派给对应的解析函数（`src/coordinate.typ:283`）。用户可以注册自己的解析器，坐标按注册的逆序穿过这些函数，最后落到默认系统（`src/draw/util.typ:27`）。文档对这一层的说明只有一句：坐标“take the form of dictionaries”，系统“inferred from element types”（`docs/basics/coordinate-systems.mdx:8`）。

Typst 先求值实参再调用函数，能传的只有值；字典带“系统名加参数”，是可扩展的形状。TikZ 若把坐标也做成值，就要放弃中缀写法；CeTZ 没有中缀可放弃。

我们的算子在 parser 里，`(a -| b)`、`!t!`、`+(dx,dy)` 是语法的一部分。用户自定义坐标在声明式文件里没有对应物：`let` 只给数，不给新的坐标系统。

## 4 样式

TikZ 的样式是键：`\tikzset{...}` 写进全局键表，scope 内有效，后写的覆盖先写的。

CeTZ 的样式是字典，三层合并：函数实参、元素类型、全局；字典逐键合并，`auto` 取父层的值（`docs/basics/styling.mdx:52`、`:68`）。`set-style` 的作用范围与 Typst 的 set rule 相同，文档直接说它“like a Typst `set` rule”（`docs/basics/styling.mdx:38`）。

CeTZ 借的是 Typst 用户已经会的模型：set 一条规则，后面的元素继承，实参覆盖。字典合并让 `stroke: (paint: blue)` 只改一个字段，不把线宽一起抹掉。TikZ 能给一组键起名（`foo/.style`），CeTZ 没有命名样式；复用靠 Typst 的字典变量与 `..` 展开。

我们的 style 语句在编译期展开，合并次序固定（语句、style、默认），没有运行时继承。两者相同的是逐键合并的直觉，不同的是我们不做作用域链上的查找。

## 5 元素与组

TikZ 的 `\draw` 立刻把路径写进当前 picture；scope 只改键与变换，画下去的东西收不回来。要围住一段，得用 `local bounding box` 另建一个节点。

CeTZ 的 draw 函数返回 element，canvas 统一收集，按 `z-index` 排序后写出（`src/canvas.typ:109`）。`scope` 泄漏元素，`group` 把元素收进一个命名元素并算包围盒（`src/draw/grouping.typ:266`）；`hide`、`floating`、`on-layer` 改的是元素参与的方式。

元素是值，才能被收集、重排、隐藏；TikZ 的路径写完就进了盒子，取不回来。CeTZ 的组因此能带锚点、能被 `intersections` 引用，TikZ 要另起一个节点才行。

我们的 IR 也是先收集后写出，组在变换之外还答得出自己的一个盒子（`group name=`）。

## 6 几何

TikZ 的路径是 soft path，一串待解释的 token；decoration 是状态机，沿路径长度走；arrow tip 是宏，每个 tip 记 tip end、back end、line end、visual end 四个位置（`pgfcorearrows.code.tex:74`），缩短在 `\pgf@prepare@end@of@path` 里做。

CeTZ 的路径是 `(origin, closed, segments)` 的数组，段只有直线与三次两种；`path-util` 能取长度、按比例取点、截断。mark 是形状数据，可以挂在路径两端，也可以当 draw 函数单独画（`docs/basics/marks.mdx:8`）；装饰按等长切段替换。

值模型让同一段路径能被反复量、被 mark 缩短、被交点采样；mark 与路径解耦，多个 mark、每个 mark 单独样式、空心记号都不必另立语法。

我们的 IR 已经是值；mark 还没有数据表，箭头仍是写出端画的三角（01）。

## 7 文字

TikZ 的 node 里是 TeX 排出来的盒子，`text width` 相当于一个定宽 minipage（`pgfmanual-en-tikz-shapes.tex:923`），断行、对齐、连字符都归 TeX。

CeTZ 的 `content` 里是 Typst content；canvas 用 `std.measure` 量它的宽高（`src/canvas.typ:198`），再按中心放到画布上。断行与字体归 Typst。

宿主已经有排版引擎，CeTZ 不再写一份；我们既没有 TeX 也没有 Typst 的排版器，自带字宽表（`DESIGN.md` 的「字宽从字体字节量」），折行由作者写下的 `textwidth=` 定。

## 8 输出与尺寸

TikZ 在 system layer 上把 dvips、dvipdfm、pdftex 的差异包起来（`pgfmanual-en-introduction.tex:49`），图的大小由包围盒或页面给。

CeTZ 直接写出 Typst 的 `curve` 与 `content`（`src/canvas.typ:191`），导出交给 Typst；canvas 没有 width 与 height，按内容包围盒伸缩（`manual.typ:159`）。

Typst 已有 PDF、PNG、SVG 的导出器，CeTZ 再写 driver 是重复；自动尺寸省掉 TikZ 的 `\useasboundingbox`。我们写 SVG，所以标签白名单、坐标契约与字号都要自己守（[HELIXLANG.md](../HELIXLANG.md) §4）。

## 9 3D 与重活

TikZ 的 3D 靠 3d 库与投影宏，画出来仍是 2D 的 soft path。

CeTZ 把 4×4 矩阵放在 ctx 里；`ortho` 与 `perspective` 是普通变换，另有 `cull-face` 与 `sorted`（`src/draw/projection.typ:254`）。树布局、路径布尔、裁剪填充放在 Rust 与 WASM 的 `cetz-core` 里，用 kurbo 与 linesweeper（`cetz-core/Cargo.toml`）。

变换统一，3D 不必另立一套 API；布尔运算在 Typst 里写不动，只能把重活交给 WASM。

我们是编译期的 Rust，重活不需要 WASM；3D 若要做，矩阵进 IR 比另起语句自然。

## 10 为什么是这些选择

把上面的差别归到一处：TikZ 与 PGF 的目标是一套可移植的 TeX 绘图语言，CeTZ 的目标是 Typst 里的一个绘图库。

TikZ 的三层（system、basic、frontend）是为驱动可移植（`pgfmanual-en-introduction.tex:49`），路径语法是为了写得短（`:91`），node 用 TeX 盒子是为了直接拿到排版。它按语言来设计，才有 `\draw ... ;`、`foreach`、键库与 decoration 状态机。

CeTZ 的文档把目标写得很短：API 受 TikZ 与 Processing 影响（`README.md:3`），“similar to Processing but with relative coordinates and anchors from TikZ”，画布会自动伸缩，“up is positive”（`docs/overview.md:8`）。教程明说自己是 TikZ 那篇 Karl 教程的平行版（`docs/tutorials/karl.mdx:5`），Karl 从 TikZ 换到 Typst。

除此之外，文档没有架构说明：`docs/internals/internals.md` 说“plan to detail how CeTZ actually works and explain the ideas”，正文还没写；`docs/advanced/context.mdx` 是空的。下面几条是从 Typst 的结构推出来的，不是原话：

- Typst 没有宏展开与 catcode，包不能新增语法，只能提供函数；`canvas({...})` 与 draw 函数是这个限制下的形状。
- Typst 的函数之间不共享隐式绘图状态，跨元素的量只能靠值传递；ctx 字典与 `scope` 的复制语义由此而来。
- Typst 的 content 可测量，画布可以按内容伸缩；TikZ 的 picture 要用户给包围盒。
- Typst 自带导出器，包不必碰 PDF 操作符；TikZ 的 system layer 是 driver 抽象。
- Typst 解释器慢，重活放到 WASM；TikZ 全靠 TeX，慢但没有外部依赖。

这些选择让 CeTZ 可组合、可扩展、少隐式状态；它不提供 TeX 的排版、统一的键空间与驱动级控制。

## 11 我们取哪几条

| 机制 | 取不取 | 理由 |
| --- | --- | --- |
| 画布按内容伸缩 | 不取 | 页面尺寸由调用方给，图不反过来定页面 |
| 坐标解析器链 | 取一半 | 用户坐标可以做成一层名字表；声明式文件里不注册函数 |
| 样式逐键合并 | 已有 | 合并次序固定；可借 `auto` 的继承语义 |
| mark 数据表 | 取 | 01 已提；与路径解耦，多记号与空心记号才自然 |
| 交点采样 | 不取 | 解析解更准，02 已实现 |
| 元素先收集后写出 | 已有 | IR 扁平，写出端统一处理 |
| 3D 矩阵 | 暂不取 | 没有图要用；要加时矩阵进 IR |
| WASM 核心 | 不需要 | 编译期 Rust，没有解释器 |

## 12 收尾

两条路线的分界不在语法，在“图是什么”：TikZ 的图是排进 TeX 盒子的内容，CeTZ 的图是 Typst 值的数组，HelixLang 的图是编译出的 IR。语法像谁，取决于把哪一层当图。

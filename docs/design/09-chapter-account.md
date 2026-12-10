# 手册 13–15 章：逐例的账

状态：记录。这一篇是判「下一项做什么」的依据，不是提议；做法与三张表在
[`docs/topics/`](../topics/)，判过的取舍在 [`DESIGN.md`](../DESIGN.md) 的「刻意不跟 TikZ 的
地方」与「还没有的」。

## 数法

按 `codeexample` 逐个数的：第 13 章 50 个（其中 2 个在手册源码里被整段注释掉了，实际 48）、
第 14 章 55 个、第 15 章 75 个，合计 178。判据是「同一张图能不能画出来」，不是「同一种
写法」：`canvas cs:` 的长名、`x=` / `y=`、单位算术这些，这里用另一种写法，图画得一样。

| 章 | 例 | 同图能画 | 不在语言里 |
| --- | --- | --- | --- |
| 13 Specifying Coordinates | 48 | 36 | 12 |
| 14 Syntax for Path Specifications | 55 | 30 | 25 |
| 15 Actions on Paths | 75 | 40 | 35 |

「同图能画」那一列随能力涨：`parabola` 后 14 章涨 3，`sin` / `cos` 后涨 2，`turn`（同一句内）
后 13 章涨 1，`group clip=` 后 15 章涨 1，坐标自己的 `[shift=]` 后 13 章涨 1，形状自己的
`rotate=` 后 13 章涨 1（§13.5 末尾那张综合图），跨语句的 `turn` 后 13 章涨 2（§13.8 的 `bend` 与 `plot` 两例），
命名线宽与命名虚线后 15 章涨 14。13、14 章
那两列是按小节粗核的，复议时会有一两例的出入；15 章逐个点过。

## 不在语言里的

按小节分。

- **13 章**：`xyz cs` 与 `x=` / `y=` 当基底（4）、单位算术 `(2cm,-5mm+2pt)`（1）、
  barycentric（1）、`(名字.tangent cs:…)`（1）、自定义坐标系（1）、`name intersections`
  的通用版（1）、`[turn]` 接在弧后面与写在 `controls` 里的两例（2）、`[relative]` 作用域（2）。
- **14 章**：一条语句里的 move-to（2）、路径中途改选项与作用域（3）、`insert path` 与
  `append after command`（2）、一条语句两段曲线（1）、圆角只给一个角或给在圆上（3）、
  `svg`（1）、`every to` / `to path=`（4）、`foreach`（1）、`let` 的路径语法（4）、
  属性动画（1）、`\pgfextra`（2）、soft path（1）。
- **15 章**：`dash expand off`（1）、`double equal sign distance`（3）、`tips` 与箭头形状
  （2）、pattern（3）、`shading=radial`（1）、`use as bounding box` 与 `trim left`（6）、
  页面级的 clip 与 fading（2）、`preaction` / `postaction`（6）、`decorate` 与阴影（2）、
  `plot[smooth cycle]` 的双线（1）、`path picture`（2）、默认 `shade` 的灰渐变（2）、
  PGF 的颜色混色 `red!20`（2）、一条语句里线段加圆（1）。

这些不是「同一样东西的另一种写法」：`clip`、`path picture`、`preaction` 是另外的输出
模型；`pattern` 要 SVG 的 `<pattern>`；`shading=radial` 要第二种 paint server；
`use as bounding box` 是图与页的关系，不是图里的一条语句；`dash expand off` 要
decorations 重排图案。

## `turn` 那一组的五例

三例能画。第一例（§13「Rotational Relative Coordinates」）在同一条 `line` 里：`turn` 读前
两点的方向，所以 `(0,0) -- (1,1) -- ([turn]-45:1cm) -- ([turn]-30:1cm)` 是一句 `line`。
`bend` 与 `plot` 那两例接的是上一句画完的路径：`line` 的第一个点写 `turn`，编译器从上一笔的
末端与切向起笔，那一段也画出来。做法与边界在 `DESIGN.md` 的「`turn` 跨语句」，图在
`topics/coordinates.md` 的「拐过来的下一步」。

另外两例各缺一样别的东西：弧那一例在两条弧之间接 `turn`，而这里的 `arc` 要写圆心与起止角，
不从当前点起笔；`controls` 那一例把 `turn` 写进 `curve` 的控制点，这里 `turn` 只写在 `line`
的坐标位置。

## 页号

手册页号按 3.1.12 起算：第 13 章 147–152 页，第 14 章 153–171 页
（`pgfmanual-en-tikz-paths.tex`），第 15 章 172–189 页（`pgfmanual-en-tikz-actions.tex`），
第 16 章 190–222 页（`pgfmanual-en-tikz-arrows.tex`），第 17 章 223–261 页
（`pgfmanual-en-tikz-shapes.tex`）。第 17 章还没数过。

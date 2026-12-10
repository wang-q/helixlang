# 组的名字

状态：已落地。语法见 [HELIXLANG.md](../HELIXLANG.md) §2.2 的 `group` 一行与 §2.4 的「组也
可以有名字」，做法与三处偏离在本文末的「落地」一节；下面「提议」记的是落地之前的想法。
测试在 `tests/group_name.rs`。

## 现在

`group` 做三件事：`at=` 平移、`rotate=` 转、`scale=` 缩，再加一段 body（[HELIXLANG.md](../HELIXLANG.md):128）。它没有名字，也没有方位。要围住一组图元并从外面引用，现在写一个不描边的 `rect fit …`（[HELIXLANG.md](../HELIXLANG.md):254），于是多一个图元，框上的名字也只是那个矩形的。

## 参考实现

CeTZ 的 `group(name: "panel")` 只对需要边界的组算子元素的包围盒（`src/draw/grouping.typ:281`），包围盒的四角连成一条闭合路径供边界锚用（`:310`），九个方位与角度都从这个盒算；组可以套组，名字写成 `"panel.row.north"`（`:328`）。它还带 `copy-anchors` 与 `for-each-anchor`。

TikZ 的对应物是 scope 的 `local bounding box=panel`：scope 结束时把这一段的包围盒做成一个节点，之后 `(panel.north)` 就是那个盒子的边，scope 本身不画东西（`tikz.code.tex:954`）。

## 提议

```hxs
group name=panel at=(120, 80) rotate=0 {
  rect ...
  text ...
}
```

`name=` 让组在名字表里有一个形状：包围盒是子图元的并集，九个方位与角度锚都按 `Shape` 的规则算（`src/ir.rs:595`）。组本身不画、不占图层、不出现在 `items` 里，只出现在 `names` 里。

嵌套不必一次做完：内层组照旧匿名，外层组有名字就够围住整块。等真需要 `panel.row.north` 时，再让名字按 `.` 分段。

## 边界

- 空组：没有图元，包围盒为零，报错“组里没有东西”。这与“名字必须有形状”一致。
- 转过的组：包围盒在组自己的坐标系里算，再随组变换到世界；`Shape` 的 `u`、`v` 存世界向量，转过也成立（`src/ir.rs:528`）。`panel.north` 是组自己的上，与坐标算子在组里跟着转一致。
- 缩过的组：`u`、`v` 跟着缩，`border` 与 `anchor` 不用改。
- 组里再写 `group`：可以，外层算包围盒时把内层的图元一起算进去。
- 与 `layer` 同用：`layer` 仍只在顶层；组里的图元落在同一层。
- 名字冲突：与点、路径、形状同一张表，重名报错（[HELIXLANG.md](../HELIXLANG.md):396）。
- `Figure.bounds` 不因组而变：组没有墨迹。

## 实现

编译期分两遍：先收集名字，再写出图元。组在第一遍里递归收集子图元的边界，第二遍把组的形状放进名字表。

边界在组自己的坐标系里算，拿到的是中心与两个半轴；再乘组变换得到世界的 `center`、`u`、`v`。子图元的坐标已经带各自语句的变换，直接取并集即可。

## 测试

`tests/group_name.rs`：正例（一组图元、转 30°、缩 0.5、嵌套）、错例（空组、重名、`name=` 给到不画东西的语句）、一张真图（给 02 的 Petri 网加一个围住两处库所的框，从框上拉一条箭头）。

## 改动范围

语法多一个键，解析器的 `group` 分支多一个名字；编译多一段边界计算；`ir` 的 `Shape` 不用改。文档加一行键表、一段 §2.4。

## 落地

照提议做的部分：`name=` 是组上的一个键，进了 `declare` 的名单，所以重名报在原处（`src/compile.rs`）；
名字进的是形状表，`Place::Shape` 与盒子同一种，九个方位、四条中线、角度全由现成的
`Shape` 答；组不添图元，`Figure.bounds` 不动。三处与提议不同：

- **盒子照纸面算，不在组自己的坐标系里算。** 提议要"组自己的上"，那需要把一组已经转过、
  缩过的图元反变换回局部，或者把整组画第二遍求并集。PGF 的 `local bounding box` 收的是
  画布坐标（`pgfmoduleshapes.code.tex:1147`），节点带单位变换，所以 `(panel.north)` 是纸上
  的上边。转过的组里要"组自己的上"，组里画的那个形状答得出来。
- **量墨，用 `item_bounds` 的并集。** 线宽、字盒、贝塞尔采样都已经在里面；另算一套几何，
  框与它围的东西会差半个线宽。
- **名字在写出那一遍才进表。** 提议是"第一遍收边界、第二遍放名字"；落地时在 `emit` 的
  `group` 分支里画完图元，`items[start..]` 正好是组里的全部，取完边界就 `names.insert`。
  这样不必把整组画进临时表，诊断不会报两遍，组的变换也不算两次。代价有两样：`(panel.north)`
  不能写在组上面（TikZ 的 `local bounding box` 也是出了作用域才用得上），以及提议里的
  "`name=` 给到不画东西的语句"这条错例落到了"组里没有能围的东西"上。

`tests/group_name.rs` 十条：两个框的并集、组不添图元、转过 30° 按纸面量、`scale=2` 与
`at=`、内层组进外层盒子（内层有名时各算各的）、`rect fit` 与 `line (panel.north)` 都从盒子
上取、重名、空组、只有零墨的点、`name=` 给了数。

09 的账一例不动：13–17 章里没有围着 scope 取包围盒的例子（`local bounding box` 在
`pgfmanual-en-base-nodes.tex:723`，不在那五章），「Fitting Nodes to a Set of Coordinates」那
两例缺的是树不暴露名字，不是组的盒子。

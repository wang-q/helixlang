# 路径连接与箭头

端点的位置由路径决定，描边的末端还要给箭头留出距离。先算路径怎样接到边界，
再按每支箭头的轮廓计算描边的回退量。图例见[路径](../topics/paths.md)和[箭头](../topics/arrows.md)，
PGF 的声明与手册页号见[箭头与链尾](12-pgf-check.md#箭头与链尾)。

## 连接线与边界

连接两个形状时，端点写形状名，见[裁到形状边界](02-shapes.md#路径裁到形状边界)。
要把端点移到一条指定的闭合路径上，用 `startborder` 和 `endborder`。
CeTZ 的 `element-line-intersection` 在全图坐标系求交，取最靠近线段另一端的交点
（`src/draw/shapes.typ`）。HXS 也用这个判据，求交与 [`meet`](01-coordinates.md#圆直线段和曲线求交)共用算法。

两端都从原始线段出发求交。直角折线取端点到拐点的一段，`curve` 取端点到相邻控制点的一段，
`spline` 取端点到相邻插值点的一段。端点定下来以后再生成曲线。
[闭合路径之间的连接线](../topics/nodes.md#闭合路径之间的连接线)两端可以用
`on_path("link",0)` 和 `on_path("link",1)` 取回。

## 线与尖

### 三次曲线的接缝

`curve` 的前四个坐标依次为起点、两个控制点和终点。之后每增加两个控制点和一个终点，
就从上一段的终点接出一段三次曲线。

```hxs
draw curve([0,0],[10,20],[20,20],[30,0],[40,20],[50,20],[60,0],
    width=5, cap="butt", join=["miter",10]);
```

`[30,0]` 是两段共用的顶点。描边在这里按 `join` 接合，只有两端按 `cap` 收尾。
[曲线链](../../tests/curve_chain.rs)把两段保存在 `Item::Path` 的同一条子路径里，
SVG 在同一条 `d` 中连续写两个 `C`。单段曲线可以直接用 `Item::Curve`。
手册第 156 页的 10 pt 粗线在接缝处连续（`pgfmanual-en-tikz-paths.tex:331–332`）。
分两次绘制或拆成两条子路径时，共点处会各封一次，外侧留下缺口。

每段的第一个相对控制点从本段起点量，第二个从本段终点量，终点从本段起点量
（`pgfmanual-en-tikz-coordinates.tex:945`）。只有整条路径最外面的两端参与裁边。

### 端头与折角

`cap="butt"` 停在端点。`"rect"` 和 `"round"` 各伸出半个线宽，分别画方头和半圆。
PGF 的 `rect` 写成 SVG 的 `square`，默认都是 `butt`（`pgfmanual-en-tikz-actions.tex:276`）。

`join` 控制描边外沿，初值 `"miter"`，还可以选 `"round"` 或 `"bevel"`（同文件第 294–296 行）。
`draw rect([0,0], size=40, join="round");` 只把描边外角画圆。
`draw rect([0,0], size=40, corner=8);` 改变了[路径本身](02-shapes.md#圆角的内缩量)，填充也随之改变。

斜接尖端到顶点的距离是半线宽的 `1/sin(半角)` 倍。倍数超过上限时改用削平的折角。
TikZ 的上限初值是 10，SVG 初值是 4，所以 SVG 写出端明确指定 `stroke-miterlimit`
（`systemlayer/pgfsys-dvisvgm.def:30`）。`join=["miter",25]` 可以把上限改到 25，
最小为 1。另两种折角不接受上限。

### 默认那一支

`arrow="end"` 和 `arrow="-{Triangle}"` 都画三角形，尺寸的来源不同。
下面三条直线的线宽都是 1，箭头说明写在 `arrow` 的字符串里。

```hxs
draw line([0,24],[80,24], arrow="end");
draw line([0,12],[80,12], arrow="-{Triangle}");
draw line([0,0],[80,0], arrow="-{Stealth[angle=60:10]}");
```

- 默认箭头用 [`head_len`](../../src/geometry/geom/mod.rs) 算长 `6 + 2w`，w 为路径线宽。
  宽为长度的 0.84 倍，顶角 `2·atan(0.42)` 约 45.6°。第一支长 8，宽 6.72。
- `Triangle` 取 PGF 的 `angle=60:2.7pt 3.6`（`pgflibraryarrows.meta.code.tex:1593`），
  第二支长约 8.05，宽约 9.29。单改 `length` 时，它的宽仍由原来的角度参数决定。
- `angle=60:10` 给出顶角和侧边长。第三支长约 8.66，宽 10。

[角度与尺寸测试](../../tests/tips.rs)按半角计算。侧边长为 d、顶角为 θ 时，
`长 = d·cos(θ/2)`，`宽 = 2d·sin(θ/2)`。`angle'=θ` 保持长度，取 `宽 = 2·长·tan(θ/2)`
（`pgfcorearrows.code.tex:568–585`）。

### 宽度怎样随长度变化

PGF 的 `width` 给出宽度，`width'` 可以含长度的倍数（`pgfmanual-en-tikz-arrows.tex:418–458`）。
[默认尺寸](../../src/path/tips.rs)用 `width_of` 保存这个倍数。改 `length` 时按倍数重算，
同一次又给了 `width` 或 `width'` 则用指定值。以下 pt 都按[项目的长度单位](../DESIGN.md#长度单位与箭头尺寸)换算。

- `Stealth` 和 `Latex` 的长度为 `3 pt + 4.5w`，宽为长度的 0.75 倍。
  `Kite` 的长度为 `3.6 pt + 5.4w`，宽为长度的一半（`pgflibraryarrows.meta.code.tex:812,1034`）。
- `Circle` 的宽等于长度。`Hooks` 的声明是 `width' = +0pt 4 -1`，
  再扣除构造弧线时的半个线宽和一个线宽（同文件第 249–250 行），轮廓宽为长度的 4 倍。
- `Bar` 与 `Bracket` 都取自 `Tee Barb`，宽为 `3 pt + 4w`（第 443、1596–1597 行）。
  线宽 1 时两支都宽约 10.33。`Bracket` 长 `0.75 pt + w`，约 2.58，内缩量等于长度。
- `Triangle`、`Bar`、`Bracket`、`to` 和五支链尾的 `width_of` 为零。改变长度时宽度保持原值。

### 每支尖自己的线端

PGF 分别登记 `tip end`、`back end` 和 `line end`（`pgfcorearrows.code.tex:62–85`）。
[`Tip::lead` 与 `Tip::shorten`](../../src/ir/tips.rs)分别计算箭头笔画在轮廓顶点前伸出多远，
以及路径从原端点总共退回多少。上例前两支箭头都指到横坐标 80，描边分别停在 78.81 和 79.13。
CeTZ 也把轮廓放置与路径裁短分开，
用 `distance + mark.length − offset` 定位，再用 `shorten-to` 切开路径（`src/mark.typ:321–322`）。

设箭头长 L、宽 B、内缩量 i、自身笔宽 p，路径线宽 w。凹口的斜接量记作
`y = p·√(1 + 4(i/B)²) / 2`。总回退量是前伸量加上下面各项，负的附加量按零计。
行号出自 `pgflibraryarrows.meta.code.tex`。

- 实心三角形等填充箭头要盖住描边的端头。轮廓从尖端向后逐渐变宽，
  取 `min(w·L/B, L)`，使方头尽早藏入轮廓。回退过深时，弯曲路径上重建尖端位置的误差会变大。
- 空心 `Stealth` 和 `Triangle` 取 `L − i − y + p/4`（第 975 行），`Kite` 取 `L − y`
  （第 1112–1114 行），`Latex` 和 `Circle` 取 `L − p/2`（第 842–847、1230–1232 行）。
- `Bar` 和 `Bracket` 的前伸量为 `p/2`，再退 `p/4`（第 462 行）。
  `Hooks` 的前伸量也是 `p/2`，另取圆钩沿轴线伸出的距离，双钩再减 `p/4`
  （第 265–289 行）。小于 90° 的圆钩只伸出 `L·sin(弧角)`。
- `to` 和两种 `Rightarrow` 的圆折角伸出 `p/2`。改成斜接后，前伸量由端点附近的斜率决定。
  `Implies` 直接取自己的 `tipend`，无需再加一段。

### 叠放与停靠

一端最多叠四支尖。数组按从外到内的顺序保存。`.` 选择描边停靠位置，
起点和终点各自记录一次。不写时停在最外一支。

```hxs
draw line([0,12],[120,12], arrow="-{Stealth[] . Stealth[]}");
draw line([0,0],[120,0], width=4, arrow="-{Round Cap[] . Fast Round[] Fast Round[]}");
```

终点一侧最后写的尖在最外面。第一行让线停在靠内的 `Stealth`。
[`shortening`](../../src/path/tips.rs)累加外侧各支的 `length + lead + sep`，
再加停靠那支的 `shorten`。若停在整叠后面，只累加前一项。
PGF 的计算见 `pgfcorearrows.code.tex:792–824`。

名称后的点可能被读成名字的一部分。`Stealth[] . Stealth[]` 用方括号分隔，
单字符的 `>` 则可以紧接 `.`。一端出现两个停靠点时报错，点本身的选项不参与绘制
（`pgfmanual-en-tikz-arrows.tex:1420–1429,1537–1569`）。

### 链尾

`Butt Cap`、`Round Cap` 和 `Triangle Cap` 默认宽 w，主体长 `w/2`。
`Fast Round` 与 `Fast Triangle` 默认宽 w，长 w，其中包含半个线宽的凹口。
五支的初值见 `pgflibraryarrows.meta.code.tex:1286,1335,1377,1423,1453`。

普通三支在主体后面另留 `0.75 × 链尾宽度`，盖住描边的端帽（第 1308、1348、1399 行）。
摆放时 [`footprint`](../../src/path/tips.rs) 计入这段，线端回退量则为 `L + w/2`。
两种 `Fast` 的回退量就是 L，凹口由两个半椭圆构成（第 1466–1488 行）。
`sep` 默认都为零。手册第 220 页的[三支链尾](../topics/arrows.md#链尾)对应上例第二行，
在默认尺寸下分别占 1.25、1 和 1 个线宽。

PGF 的 `cap angle` 从顶角 θ 反算长度 `w / (2·tan(θ/2))`（第 1361–1373 行）。
线宽 4、顶角 90° 时，箭头说明里可写 `Triangle Cap[length=2]`。

### 老式倒钩与两个名称

小写 `to` 是 PGF 基础层的 `\pgfarrowsdeclare{to}{to}`（`pgfcorearrows.code.tex:1143–1169`）。
大写 `To` 指 `Computer Modern Rightarrow`（`pgflibraryarrows.meta.code.tex:1598`，手册第 217 页）。
`Straight Barb` 在库里是另一支由两条直线组成的尖（第 129–135 行），HXS 不接受这个名称。

`to` 用两段三次曲线，笔宽 `p = 0.8w`，默认端帽和折角均为圆形。
记 `t = 0.28 pt + 0.3w`，一侧从 `(−3.75t,4t)` 出发，经过控制点
`(−3.5t,2.5t)` 和 `(−0.75t,0.25t)` 到 `(0,0)`。另一侧关于横轴对称。

PGF 给出的两端位置为 `−0.84 pt − 1.3w` 和 `0.21 pt + 0.625w`。
两端距离 `1.05 pt + 1.925w` 减去两端各半个笔宽，得到轮廓长 `3.75t`。
轮廓宽为 `8t`，墨迹还要加一个笔宽。线宽为 1 时，墨迹约长 4.14、宽 7.92。
默认线端相对轮廓顶点再退 `0.75t`，加上前伸的半个笔宽，合计 `0.21 pt + 0.625w`。
HXS 还允许用 `length` 和 `width` 单独缩放轮廓。

### 两支画出来的箭头

`Classical TikZ Rightarrow` 与 `Computer Modern Rightarrow` 各用两段三次曲线描出轮廓。
两者的长度参数都计入端帽。下面的数取自 `pgflibraryarrows.meta.code.tex:529–610,663–750`。

| 箭头 | 含端帽长 D | 宽 | 笔宽 p | 前伸量以外再退 |
| --- | --- | --- | --- | --- |
| `Classical TikZ Rightarrow` | `1.05 pt + 1.925w` | `1.9237D` | `0.8w` | `0.6p` |
| `Computer Modern Rightarrow` | `1.6 pt + 2.2w` | `2.096774D` | `w` | `0.5p` |

[轮廓坐标](../../src/path/tips.rs)使用减去一个笔宽的长度。按 `length` 修改尺寸时先加回笔宽，
在 D 上计算宽度与缩放，最后减去笔宽。圆折角前伸 `p/2`。改为斜接时，
设轮廓长为 L，宽度扣除笔宽后为 B，前伸量为 `p·√(1 + (k·L/B)²) / 2`。
k 取自尖端相邻控制点的偏距比，两支分别为 6.4 和 7.0312。

PGF 把两支的视觉前端与后端记在同一处（第 561、698 行），`flex` 因此不额外转动它们。
`bend` 仍可弯曲轮廓。手册第 200 页用 2 mm 线宽比较平头、圆头、斜接和圆折角，
见[六幅图](../topics/arrows.md#两支画出来的箭头)与[尺寸测试](../../tests/right_arrows.rs)。

### 尖填什么色

可填充的箭头默认取自己的笔色，未另设笔色时取路径的描边色。箭头说明里的 `open` 或
`fill=none` 只留轮廓，`fill=pgffillcolor` 取路径的填充色
（`pgfmanual-en-tikz-arrows.tex:775–788,811–832,846–855`）。

例如 `draw line([0,0],[80,40], stroke="#ff0000", fill="#ff8080", arrow="-{Stealth[fill=pgffillcolor]}");`
画出红线和粉色箭头。删掉箭头说明里的 `[fill=pgffillcolor]`，箭头也变红。
[箭头用色测试](../../tests/tips.rs)检查 `TipFill::Ink`、`Open` 和 `Path`。
要取路径填充色时，路径未填充就取描边色，渐变填充无法给出单一颜色，编译时报错。
只画箭头的条件见[零长路径与可见性](#零长路径与可见性)。

### 曲线端上的尖

曲线末端要分别决定怎样摆放箭头、怎样裁短描边。箭头的局部横轴指向尖端。
下面两支箭头的长度相同，第一支整体转向，第二支轮廓也随曲线弯曲。

```hxs
draw arc([0,0], r=36, angle=[0,90], arrow="-{Stealth[length=16,flex]}");
draw arc([70,0], r=36, angle=[0,90], arrow="-{Stealth[length=16,bend]}");
```

[摆放算法](../../src/path/tips.rs)用端点附近三个点的外接圆估计带符号曲率 κ。
PGF 的定义见 `pgfmanual-en-tikz-arrows.tex:995–1312`。

- 默认让箭头轴沿切线。`flex` 在此基础上转动 `κ × 视觉长度 × 系数 / 2` 弧度，
  取端点与视觉后沿所成弦的方向。系数 0 保持切线方向，1 取弦方向。
  `Stealth` 的视觉长度为 `length − inset`（`pgflibraryarrows.meta.code.tex:994`）。
- `flex'` 改用整支的占用长度，计入前伸量和链尾的后伸部分。
- `bend` 先沿曲率圆量局部横坐标，再沿法向移过局部纵坐标。PGF 的正交映射沿原曲线量
  （`pgflibrarycurvilinear.code.tex:284–299`、`pgfcorearrows.code.tex:169–172`）。
  曲率为零时，三种摆法给出相同的直线箭头，见[弯曲测试](../../tests/bending.rs)。

[裁短三次曲线](../../tests/quick.rs)默认沿曲线截取，用 de Casteljau 分割保留原曲线的一段。
显式写 `quick` 时，端点沿切线退回，两个控制点留在原处。手册正文提到挪动第二个控制点
（`pgfmanual-en-tikz-arrows.tex:1093–1095`），第 203 页单尖和叠尖两图量出的控制点都仍在
`(0,−0.5)` 与 `(0,0)`，端点在 0.366 cm，和 `pgfcorepathusage.code.tex:369–451` 的处理一致。
直线和圆弧显式写 `quick` 时与省略它的结果相同。

每一端只裁一次。同端有一支指定 `flex`、`flex'` 或 `bend` 时，其余按切线摆放的尖改用
`flex`，该端沿曲线裁短（`pgfmanual-en-tikz-arrows.tex:1453–1460`）。起点与终点分别决定。

### 零长路径与可见性

所有点都重合的开口路径没有切向。`geom::arrow_ends` 把起点和终点放在同一处，方向都取向上
（`pgfmanual-en-tikz-arrows.tex:188–193`）。首尾重合但中途走过一段的路径仍有长度。
闭合路径没有端点，指定箭头会报错。

[`Style::heads_drawn`](../../src/ir/style.rs)同时用于裁短与写出。`tips=true` 在零长开口路径上也画尖，
`tips="proper"` 要求长度大于零，`tips=false` 和 `tips="never"` 关闭箭头并保留描边长度。
`stroke="none"` 单独关掉描边，仍可画尖。PGF 的对应分支为 `\pgf@up@draw@arrows@only`
（`pgfcorepathusage.code.tex:136–141,186`）。见[可见性测试](../../tests/tips_when.rs)。

### 双线和等号的尖

`double` 把同一路径描两次。设两侧各宽 w，中间的芯宽 c。第一遍填充并描出宽 `2w + c`
的外线，第二遍只用指定颜色描宽 c 的芯。TikZ 的 `double distance` 默认 0.6 pt，
HXS 省略芯宽时取 w。`centers` 指定两条线的中心距 `w + c`，须大于 w，
且不能再指定芯宽（`pgfmanual-en-tikz-actions.tex:515–563`）。

```hxs
draw line([0,0],[100,0], width=2, double="bg", centers=6, arrow="-{Implies[]}");
```

上例外线宽 8，芯宽 4。`Implies` 用两次描边的宽度确定轮廓单位 `a = (外线宽 + 芯宽) / 4`
和 `b = (外线宽 − 芯宽) / 2`，本例为 3 和 2。PGF 的两段三次曲线先向右平移 `0.06a`
（`pgflibraryarrows.meta.code.tex:757–790`），以下坐标均以 a 为单位。

- 从 `(−1.34,2.65)` 经控制点 `(−0.69,1.25)`、`(1.06,0.05)` 到 `(2.06,0)`。
- 从交点经控制点 `(1.06,−0.05)`、`(−0.69,−1.25)` 到 `(−1.34,−2.65)`。

线端从给定端点后退 `2.06a + 0.5b`。上例线端在横坐标 92.82，交点在 99。
[手册第 178 页的实测](../../tests/implies.rs)中，普通字号那一行的外线宽 2.33075 pt，
芯宽 1.53375 pt，线端和交点的横坐标为 177.795 和 179.785，差约 `2.06a = 1.9902 pt`。

TikZ 的 `double equal sign distance` 取中心距 `0.45ex`（`tikz.code.tex:233`）。
手册三行的中心距分别为 4.8074、1.9323、0.9662 pt。内置正文的 x 高为 0.543 em，
字号 12 和 21 时换算为 2.93 和 5.13 个像素，可以直接写进 `centers`。
单线时芯宽为零，`a = w/4`。HXS 还允许用 `Implies[length=…]` 缩放轮廓与 `tipend`，
PGF 的声明按线宽定尺寸。

## 路径上的记号

端点箭头随描边裁短。`mark` 按弧长选择位置，可以在同一条路径上追加多次。

```hxs
draw line([0,0],[80,0], arrow="end") | mark("50%:circle");
```

圆形记号在 `[40,0]`，箭头在原路径的末端。
[记号轮廓](../../src/path/mark.rs)沿局部横轴前进，`tip`、`base`、`center`
指定哪个锚点落在路径上，参照 CeTZ 的 `src/mark.typ:112–170`。
编译器将记号展开为普通的 `Item::Path`，排在宿主路径之后，边界计入画框。

[记号测试](../../tests/marks.rs)分别核对弧长比例、百分数和绝对距离。
`shorten` 可把开口路径的端点裁到记号内侧，不能与端点箭头同时裁短。
多个子路径可以按比例各放一个记号，没有统一的绝对距离或裁短端点。
[按弧长重复图案](../HELIXLANG.md#按弧长重复图案)先改变路径再放记号，
取样区间参考 CeTZ 的 `src/lib/decorations/path.typ:73–121`。

沿路径重复放置一组图元时，用[图块](../spec/groups.md#沿路径放置)指定起点、终点和步长。
PGF 的对应写法是 `between positions … and … step …`（`pgflibrarydecorations.markings.code.tex`）。

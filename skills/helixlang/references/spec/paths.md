# 路径、端点、交点与区域

[规范目录](README.md) · [坐标与步进](coordinates.md) · [路径函数](FUNCTIONS.md#画路径与连线) · [箭头与路径记号](arrows.md)

一条路径有起点和书写方向。开放路径有两个端点。`close=true` 把末点接回首点，接缝按拐角处理。
在末尾再写一遍起点只使两端重合，仍然按两个端点处理。分两条 `draw` 绘制时，各自填充、描边和处理端头。

## 参考点和端点

[相对步进](coordinates.md#坐标与路径)在当前局部坐标系中量位移。`relative` 保留参考点，`advance` 更新参考点。
起点是形状名时，步进从形状中心量。参考点只在当前路径中有效。

- `line` 和 `spline` 从第二个点起接受相对步进。`bend`、`parabola` 和 `brace` 的终点从起点量。
- `curve` 每段有两个控制点和一个终点。第一个控制点从本段起点量，第二个从本段终点量，终点从本段起点量。
  例如第二个控制点写 `polar(30,70) | relative()`，就从终点沿 30° 方向量 70。
- 圆心、矩形的角、文字位置和普通路径的起点没有步进基准。`line` 开头接续上一笔时用 [`turn`](#接续上一笔)。

开放路径的端点给出形状名时，按路径方向裁到形状边界。直段朝相邻点，三次曲线朝相邻控制点，`bend` 按两端各自的方向。
中间点和闭合路径上的点保留原位置。显式指定锚点时也保留该位置。
把名字绑定给变量仍按名字裁边，先对名字做坐标运算则按[运算结果](coordinates.md#位置与使用方式)取点。

`name` 登记的是已经裁边、磨角和生成蛇形的路径。沿路径取点、求交和接续下一笔时，使用添加 `decorate`、`zigzag`、为箭头缩短描边和绘制阴影之前的几何。
`on_path("p",t)` 沿书写方向按[弧长](HELIXLANG.md#31-路径层统一解释路径几何)取点，比例 `t` 在 0 到 1 之间，含两端。
闭合路径的周长包含收口段，0 和 1 取同一点。闭合路径不能启用箭头。

## 折线的走法

`line` 在相邻点间默认画直线。每一步可以指定一种走法，同一条路径可混用多种走法。

- `hv` 先横后竖，拐点取终点的横坐标和起点的纵坐标。`vh` 先竖后横，拐点取起点的横坐标和终点的纵坐标。
  直角按画布的两个轴确定，组的旋转不改变先横后竖的次序。若 b 在 r 的右上方，`line("r",hv("b"))` 从 r 的东边出发，到 b 的南边结束。
- `sine` 和 `cosine` 各用一段三次贝塞尔曲线近似四分之一周期。把起点和终点分别记为 `[0,0]` 和 `[1,1]`，
  `sine` 的控制点是 `[0.326,0.512]`、`[0.638,1]`，`cosine` 的是 `[0.362,0]`、`[0.674,0.488]`。
  横、纵分量分别按两点之差缩放，再加起点。`sine` 接 `cosine` 时两段在接点的切向都水平。

这些走法不能与 `wave` 或正的 `corner` 同用。`corner=0` 和项数正确的全零列表保留尖角。

### 圆角

`corner` 指定从顶点沿两条邻边各退回的距离 `d`，按画布上的逻辑像素量，组缩放不改变它。
给定顶点 V 和两个切点 A、B，三次曲线从 A 到 B。两个控制点分别为 `A + κ(V − A)` 和 `B + κ(V − B)`，
其中 `κ ≈ 0.5522847`。直角处近似半径为 `d` 的四分之一圆，其他角度仍与两边相切。

一个数作用于全部拐角。数组按顶点顺序逐个指定，开口折线不计两端，闭合折线从首点计起。
四个点的开口折线需要两项，闭合后需要四项。第一处磨角时，闭合路径从切点起笔。
矩形只接受一个数。内缩量为负、项数不符，或同一直段两端的内缩量之和超过段长，均报错。
端头仍按 `cap` 处理，箭头沿路径端点的切向放置。

```hxs
draw line([0,0],[20,0],[20,20],[40,20],[40,0], corner=[6,0,4]);
```

从左到右，第一处拐角沿两边各退 6，第二处 `[20,20]` 保留尖角，第三处各退 4。

## 曲线

### 控制点和过点

`curve` 的前四个坐标构成第一段三次贝塞尔曲线。其后每三个坐标构成一段，沿用上一段终点作起点。
同一条路径的接缝按 `join` 处理。只有最外两端裁边，控制点保持原位。

```hxs
draw curve([0,0],[10,20],[20,20],[30,0],[40,20],[50,20],[60,0],
    width=5, cap="butt", join=["miter",10]);
```

两段在 `[30,0]` 相接。这里按 `miter` 连接，`butt` 只作用于 `[0,0]` 和 `[60,0]`
两个端点。斜接上限见[端头与折角](painting.md#端头与折角)。

`spline` 经过给出的各点。默认先把两端的形状名朝相邻点裁到边界，再按裁过的点求控制点。
从点 Pᵢ 到 Pᵢ₊₁ 的一段用下列两个控制点。

- `C₁ = Pᵢ + (Pᵢ₊₁ − Pᵢ₋₁) / 6`
- `C₂ = Pᵢ₊₁ − (Pᵢ₊₂ − Pᵢ) / 6`

开口路径的首点兼作前一个邻点，末点兼作后一个。只给两点时，曲线落在两点之间的直线段上。
闭合时首尾互为邻点，末点到首点也画一段曲线。相邻点重合、闭合时重复首点、设置 `corner` 或 `wave` 都会报错。
`via` 选择的其他插值方式和限制见[插值和路径拼接](HELIXLANG.md#插值和路径拼接)。

```hxs
draw spline([16, 18],[60, 82],[120, 20],[180, 78], width=2, stroke="text", name="profile");
draw "profile" | on_path(0.5) | text("轮廓", sloped=true);   // t 按总弧长走，字顺着那一点的切向
```

四个点给出三段曲线，文字放在整条路径的弧长中点。改成 `close=true` 后共有四段。

### 抛物线和弯边

`parabola` 的顶点默认在起点。`apex` 直接指定顶点。也可以用 `aspect` 沿两端连成的弦取点，再沿本组纵轴增加 `height`。
只给 `height` 时从弦中点量。两种指定方式不能合用。
顶点两侧各用一段二次曲线，在顶点水平相接，再升为三次曲线。顶点与一个端点重合时只保留另一侧。

`bend` 的两个端点是同一形状时，`angle=[105,75]` 给出从横轴量起的两个方向。
路径从形状边界出发，绕回同一形状。两个控制点沿各自方向伸出，长度仍受 `looseness` 和 `mindist` 约束。
两角相同使两个落点重合时报错。重合的两个位置只有一端写作形状名时，不能构成这种环。

### 括号的方向

`brace` 从起点沿直线向终点量，在 `aspect` 指定的比例处伸出括号尖。
`amplitude` 为正时伸向行进方向的左侧，为负时伸向右侧。

```hxs
draw brace([0,0],[100,0], amplitude=-8, aspect=0.35);
draw text([35,-22],"0123", face="mono");
```

括号从左向右，尖端在 `[35,-8]`。把 `-8` 改为 `8`，尖端移到 `[35,8]`，横坐标不变。

## 接续上一笔

`turn([10,4])` 沿到达方向走 10，再向左走 4。`polar(-45,60) | turn()` 相对到达方向顺时针转 45° 后走 60。
同一条 `line` 内需要先有两个点。第一项就是 `turn` 时，补入上一笔末端作为起点。
例如 `draw line(turn([60,0]));` 顺着上一笔继续画 60。这种写法不能再指定 `corner`。

`curve` 的第一段可以用上一笔的收尾方向，后续各段用前一段末控制点指向终点的方向。
同一段的两个控制点和终点共用这个方向。`curve` 的起点和 `bend` 的两端不接受 `turn`。

`arc` 省略圆心时，起点为上一笔末端。用本组坐标表示起点 P，起角为 a，圆心为 `P − r·(cos a, sin a)`，角度按度数计算。
圆弧末端的切向可以供下一笔使用。半径和跨度的限制见[圆弧与扇区](HELIXLANG.md#101-跨度不足一圈arc--wedge)。

```hxs
draw arc([0,0], r=20, angle=[0,90]);
draw line(turn([30,0]));
draw arc(r=20, angle=[90,180]);
```

第一条弧在 `[0,20]` 处向左结束，直线从这里画到 `[-30,20]`。
下一条弧从直线末端开始，沿起角 90° 反向退回半径 20，得到圆心 `[-30,0]`。

- 在旋转或缩放的组中，先把上一笔末端和方向换算到本组坐标系。组的旋转只计一次。
- 只登记位置的 `point`、`meet`、`layer` 和 `page` 保留上一笔的末端。
- 闭合路径、形状、网格、树、文字、公式、文字行和带 `dot=true` 的点不留下可接续的末端。裁切组的内外也不能相互接续。
  此时接续的 `turn` 和省略圆心的 `arc` 都报错，不再向前寻找其他路径。

## 一组边

`edges` 从同一起点向一列终点连边。每项可以直接给出终点，或用 `arm` 指定这条边的选项。
有 `angle` 的一臂按 `bend` 绘制，其余按 `line` 绘制。下例后面三条单独绘制的边与前面的一组边重合。

```hxs
draw point([60, 100],"e1");
draw point([180, 160],"c1");
draw point([180, 40],"w1");
draw point([270, 100],"s");
options(stroke="text") as @edge;
draw edges("e1",[arm("c1", arrow="end"),arm("w1", angle=45, arrow="start"),arm("s", angle=-45, arrow="end")],
    style=@edge);

// 与下面三条等价
draw line("e1","c1", style=@edge, arrow="end");
draw bend("e1","w1", angle=45, style=@edge, arrow="start");
draw bend("e1","s", angle=-45, style=@edge, arrow="end");
```

各臂自己的选项优先于共用选项。`name` 只写在单独的臂上，后面可以用 `on_path` 取点。
`advance` 与 `relative` 都从公共起点量，不改变下一臂的起点。

## 求交与选点

`meet` 读取两个命名对象，在位置表中登记一个交点，图中不增加笔画。名为 `x` 的形状和路径同时存在时，`meet` 无法确定用哪一个，报名字歧义。
以下两个圆相交于两点，`take="above"` 选择本组坐标系中纵坐标较大的一个。

```hxs
draw point([148, 118],"A");
draw point([226, 133],"B");
draw circle("A", through="B", name="D");
draw circle("B", through="A", name="E");
draw meet("D","E", take="above", name="C");   // 上面那个交点
```

只有一个交点时可以省去 `take`。有多个交点时，必须指定 `above`、`below`、`left`、`right` 或两个轴的方向组合。
方向随当前组变换，取该方向上投影最大的点。没有交点或所选方向上有多个并列的最远点时报错。

```hxs
draw circle([0,0],20, name="a");
draw circle([24,0],20, name="b");
draw meet("a","b", take="above", name="c");
draw circle("c",2, fill="warm");
```

两个圆的半径都是 20，圆心相距 24。两交点都在横坐标 12 处，纵坐标分别是 16 和 −16。
小圆标出 `[12,16]`。若改用 `take="right"`，两个点的横坐标相等，无法选出唯一的交点。

### 圆与直段

一个圆可以与另一个圆或由直线段组成的路径求交。只取线段内的根，包括端点。
下面的路径从 D 起，经过 B 并向前延伸，只有右侧交点在线段上。

```hxs
draw point([20, 50],"D");
draw point([50, 50],"B");
draw point([50, 90],"C");
draw line("D",lerp("D","B",3.75), name="ray");   // 从 D 朝 B 走 3.75 倍
draw circle("B", through="C", name="H");        // 心 B，过 C
draw meet("H","ray", name="G");              // One intersection, so take is optional.
```

### 两条路径

闭合折线计入收口边。两个直段平行或共线时跳过这一对。其余情况只取同时落在两段上的点。
两条路径的候选段合计最多比较 1,000,000 对，超出时报错。下例取两条中线的交点，第三条中线经过该点。

```hxs
draw line([30, 25],[210, 25],[140, 155], close=true, name="tri");
draw line([140, 155],[120, 25], name="cm");
draw line([210, 25],[85, 90], name="bn");
draw meet("cm","bn", name="g");              // 两条中线交于重心
draw line([30, 25],"g", stroke="text_dim", dash=[3,3]);   // 从第三个顶点连到重心
```

任一条路径都可以包含三次贝塞尔段。相切点算一次，邻段共用的端点也算一次。横、纵坐标之差的绝对值都小于 0.001 像素的交点合并。
下例两条曲线交于两点，`take="left"` 选横坐标较小的交点。

```hxs
draw curve([30,30],[110,150],[190,150],[270,30], name="a", stroke="accent");
draw curve([30,120],[110,0],[190,0],[270,120], name="b", stroke="warm");
draw meet("a","b", take="left", name="l");
draw circle("l",4, fill="text");
```

三次段与另一段重合，无法取出孤立交点时报错。两个三次段求交时，每对最多检查 65,536 对子段，细分深度最多 128 层。
达到上限仍不能判定时报错。圆与三次段、含圆弧段的路径、点与盒子均不支持求交。

## 复合路径

`paths` 接受图元数组或绘图块。各子路径分别起笔，默认不连接。所有子路径共用一次填充和一次描边。
数组中的矩形与圆在交叠处只填一次。

```hxs
draw paths([rect([0,0],[60,40]),circle([60,40],20)], fill="warm");
```

改用绘图块也可以把两个轮廓放在同一条路径里。下面的阴影按整个面绘制。

```hxs
draw paths(fill="accent", shadow=true) { draw rect([0, 0],[60, 120]); draw circle([60, 120],30); };
```

允许的子路径为 `line`、`curve`、`spline`、`bend`、`parabola`、`brace`、`arc`、`rect`、`circle`、`ellipse` 和 `svg`。
嵌套 `paths` 的各段并入外层。展开后必须有子路径，用 [`sides` 构造正多边形](HELIXLANG.md#正多边形与路径变换)时除外。

- 子路径保留各自的几何选项，如 `size`、`corner`、`rotate` 和 `wave`。颜色、线宽、虚线等样式只写在外层。
- `close` 只关闭它所在的子路径。`fillrule` 对所有子路径一起计算。按书写顺序拼接开放子路径用 [`merge=true`](HELIXLANG.md#插值和路径拼接)。
- `paths` 可以按比例[放置记号](arrows.md#路径上的记号)，不能启用端点箭头或 `zigzag`。`dashexpand` 要求只有一支连续的子路径。
- `name` 登记区域，必须在使用它之前绘制。可以用作[裁切窗口](groups.md#裁切的范围)，不能交给 `on_path` 或 `meet`。
  路径顶点和 [`anchors`](projection.md#坐标平面与路径锚点) 中的局部点使用同一套坐标变换。

## 区域布尔

`boolean(运算名, 第一个区域名, 第二个区域名, …)` 用两个区域的内部决定结果。
运算名和区域名均为非空文本，可以由表达式给出。绑定先于使用，区域名按[绘图名](HELIXLANG.md#位置路径与区域)查找。

- 命名形状和闭合路径的几何位置可以预先确定时，允许前向引用。
  依赖 `ink` 的形状、`paths`、`svg` 和其他 `boolean` 生成的区域要先绘制。
  裸点不围成区域。位置名和路径名相同时无法确定用哪一个，报错。
- 两个输入取各自在画面上的轮廓，已经计入所在组的变换。描边宽度不参与运算。
  每条子路径都要闭合。只把末点写成起点，或只给开放路径指定填色，都不能代替 `close=true`。
- 两个输入各按自己的 `fillrule` 判断内外。`nonzero` 取绕数非零的部分，
  `evenodd` 取绕数为奇数的部分。例如两层同向的嵌套矩形，内层在前一种规则下仍属内部，在后一种规则下形成孔。
- 零长度边、自交轮廓和零面积轮廓报错。结果必须有面积。
  相切或只共用一段边的区域求交、同一区域和自身求差时都报[空结果](diagnostics.md#区域与投影)。

### 同一对正方形

```hxs
draw boolean("xor","a","b", fill="accent");
options(stroke="none", fill="none") as @hidden;
draw rect([0,0],[10,10], name="a", style=@hidden);
draw rect([5,0],[15,10], name="b", style=@hidden);
```

两个正方形边长均为 10，第二个向右移了 5。第一行可以直接使用两个名字，
因为后面两个 `rect` 的位置和尺寸都能预先确定。它们只提供轮廓，不另画边框或底色。

| 运算名 | 保留的部分 | 本例的横坐标范围 | 面积 |
| --- | --- | --- | --- |
| `"union"` | 至少在一个区域内 | 0 到 15 | 150 |
| `"intersection"` | 同时在两个区域内 | 5 到 10 | 50 |
| `"difference"` | 在第一个区域内且在第二个区域外 | 0 到 5 | 50 |
| `"xor"` | 只在一个区域内 | 0 到 5 和 10 到 15 | 100 |

上例画出两个分开的矩形。将 `"xor"` 换成 `"difference"` 只留下左边的矩形。
再交换 `"a"` 和 `"b"` 就只留下右边的矩形。

### 用结果裁切

```hxs
options(stroke="none", fill="none") as @hidden;
draw circle([60,60],50, name="outer", style=@hidden);
draw circle([60,60],24, name="inner", style=@hidden);
["outer","inner"] as [@a,@b];
draw boolean("difference",@a,@b, name="ring", stroke="warm", width=2);
draw group(clip="ring") {
    draw rect([0,36],[120,84], fill="accent");
}
```

结果是一条或多条闭合子路径，按本次 `boolean` 的选项描边和填充。
写上 `name` 可以供后续运算使用，也可用作[裁切窗口](groups.md#裁切的范围)。
上例先从半径 50 的圆中扣去半径 24 的圆，再用这个环裁切矩形。
在纵坐标 60 处，矩形只在横坐标 10 到 36 和 84 到 110 的两段内可见。

## 核对方法

[步进与切向](https://github.com/wang-q/helixlang/blob/main/tests/turn.rs)、[省略圆心](https://github.com/wang-q/helixlang/blob/main/tests/arc_from.rs)和[圆角](https://github.com/wang-q/helixlang/blob/main/tests/corner.rs)核对端点与路径段。
[三次曲线](https://github.com/wang-q/helixlang/blob/main/tests/curve_chain.rs)、[过点曲线](https://github.com/wang-q/helixlang/blob/main/tests/spline.rs)、[抛物线](https://github.com/wang-q/helixlang/blob/main/tests/parabola.rs)和[正弦与余弦](https://github.com/wang-q/helixlang/blob/main/tests/sine.rs)核对控制点。
[求交](https://github.com/wang-q/helixlang/blob/main/tests/meet.rs)和[复合路径](https://github.com/wang-q/helixlang/blob/main/tests/paths_stmt.rs)另查交点合并、收口边和不支持的组合。
[区域测试](https://github.com/wang-q/helixlang/blob/main/tests/boolean.rs)检查四种运算、填充规则、空结果和区域名的求值。几何容差见[区域布尔的实现](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md#区域布尔)。

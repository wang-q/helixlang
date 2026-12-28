# 03b · 从给定点作一条等长线段

[教程目录](README.md) · [完整图稿](03b-euclids-second.hxs) · [下一篇：语法图](04-diagrams-as-simple-graphs.md)

给定点 A 和线段 BC，从 A 出发作一条等长的线段 AL。图中蓝色的 BC 竖直向上，
红色的 AL 斜向左下方。用两个圆的半径可以证明两段等长。

![过 C 和 G 的圆以 B 为心，过 G 和 L 的圆以 D 为心，红色的 AL 与蓝色的 BC 等长](03b-euclids-second.png)

## 独立示例

先把 AB 水平放置，绕 A 将 B 逆时针转 60° 得到等边三角形的顶点 D。
两条灰色路径分别从 D 经过 A、B，延长到原长的三倍。

```hxs
draw rect([-140,-125],[200,225], fill="bg");
draw point([0,0],"A");
draw point([60,0],"B");
draw point([60,90],"C");
draw point(lerp("A","B",1,60),"D");
draw line("D",lerp("D","A",3), name="ray_a", stroke="text_dim");
draw line("D",lerp("D","B",3), name="ray_b", stroke="text_dim");
draw circle("B", through="C", name="H", stroke="text_dim");
draw meet("H","ray_b", name="G");
draw circle("D", through="G", name="K", stroke="text_dim");
draw meet("K","ray_a", name="L");
draw line("B","C", stroke="accent", width=3);
draw line("A","L", stroke="miss", width=3);
```

在这个例子中，`DA = DB = 60`，`BG = BC = 90`。所以 `DG = 150`。
第二个圆给出 `DL = DG`，扣掉 DA 后就得到 `AL = 90`。

## 用两个圆作出 D

完整图稿给出 `A = [220,232]`、`B = [290,246]`、`C = [290,372]`。
这次用[命题 I](03-euclids-elements.md)的方法作 D。两个辅助圆都不描边，
仍能用名字求交。成图中可见的两个圆是后面用来确定 G 和 L 的圆。

```hxs
draw circle("A", through="B", stroke="none", name="around_a");
draw circle("B", through="A", stroke="none", name="around_b");
draw meet("around_a","around_b", take="above", name="D");
```

## 从 D 经过 A 和 B 延长

`lerp("D","A",3.75)` 取 `D + 3.75 × (A − D)`。从 D 到 A 走一个 DA，
再沿同一方向走 2.75 个 DA 到达 E。另一条路径经过 B 到达 F。

```hxs
draw line("D",lerp("D","A",3.75), name="ray_a", style=@help);
draw line("D",lerp("D","B",3.75), name="ray_b", style=@help);
```

`"ray_a"` 和 `"ray_b"` 登记的是有限长的线段。[圆与直段求交](../spec/paths.md#圆与直段)时
只计入落在线段上的点，包含两端。延长倍率决定线段能否到达交点。

## 依次确定 G 和 L

以 B 为圆心画经过 C 的圆 H。`DB = AB ≈ 71.39`，小于半径 `BC = 126`，
所以 D 在圆内。从 D 经过 B 到 F，路径只穿出圆周一次，可以省去 `take`。

```hxs
draw circle("B", through="C", name="H", style=@help);
draw meet("H","ray_b", name="G");
```

以 D 为圆心画经过 G 的圆 K。路径 DE 从圆心出发，在 A 的外侧与圆周相交于 L。

```hxs
draw circle("D", through="G", name="K", style=@help);
draw meet("K","ray_a", name="L");
```

半径 `DL = DG = DB + BG`，又有 `DA = DB`。从 DL 中减去 DA，剩下的就是 `AL = BG = BC`。
图中两段都长 126，作图时只用了经过的点。

和命题 I 一样，用 `each` 在给定点和作出的交点上画圆点。这里增加了 D、G、L。
E 和 F 标出两条延长线的末端，只写字母。

```hxs
each ["A","B","C","D","G","L"] as @p {
  draw circle(@p,4.2, style=@dot);
}
```

## 延长到哪里才够

要让 E、F 都越过交点，倍率须大于 `DG / DA`。把上面的长度代入，
得到 `1 + BC / AB = 1 + 126 / √(70² + 14²) ≈ 2.765045`。
按两位小数写，`2.76` 够不到交点，`2.77` 就够了。

两个端点的字母用路径比例 1 定位。改变倍率时，E 和 F 随路径终点移动。
H 和 K 则从各自圆周的西北锚点向左、向上各移 6。

```hxs
draw "H" | anchor("north_west") | offset([-6, 6]) | math("H", size=17, anchor="center");
draw "K" | anchor("north_west") | offset([-6, 6]) | math("K", size=17, anchor="center");
draw "ray_a" | on_path(1) | math("E", size=17, anchor="east");
draw "ray_b" | on_path(1) | math("F", size=17, anchor="west");
```

## 改动图稿

- 把两处 `3.75` 改成 `3.2`。E 和 F 离 D 更近，G、L 和两条彩色线段的位置不变。
- 把 C 移到 `[290,330]`。BC 和 AL 都缩短为 84。此时 D 仍在圆 H 内。
  再把 C 移到 `[290,300]`，BC 小于 DB，圆 H 与线段 DF 有两个交点。
  给求 G 的 `meet` 加 `take="below"`，选经过 B 之后的那个交点。

## 与 TikZ 的对应关系

本图对应 `pgfmanual-en-tutorial-Euclid.tex` 的第一卷命题 II。原稿用
`$(D)!3.75!(A)$` 延长 DA，对应 `lerp("D","A",3.75)`。
原稿在 BF 上求交，这里以整段 DF 求交。给定坐标使 D 落在圆 H 内，两种写法得到同一个 G。
独立示例用旋转构造等边三角形，完整图稿保留尺规作图的两次画圆。

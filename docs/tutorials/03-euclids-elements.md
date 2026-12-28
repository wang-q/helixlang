# 03 · 在给定线段上作等边三角形

[教程目录](README.md) · [完整图稿](03-euclids-elements.hxs) · [下一篇：作等长线段](03b-euclids-second.md)

给定蓝色线段 AB，以 A、B 为圆心各画一个经过对方的圆。取上方的交点 C，连接 AC 和 BC。
C 在第一个圆上，所以 AC 与 AB 等长。C 也在第二个圆上，所以 BC 与 AB 等长。

![两个辅助圆的上交点 C 和蓝色底边 AB 构成等边三角形](03-euclids-elements.png)

## 独立示例

这里把 AB 水平放置。只给出 A、B 的坐标，两圆半径和第三个顶点由它们确定。

```hxs
draw rect([-100,-100],[180,100], fill="bg");
draw point([0,0],"A");
draw point([80,0],"B");
draw circle("A", through="B", name="D", stroke="text_dim");
draw circle("B", through="A", name="E", stroke="text_dim");
draw meet("D","E", take="above", name="C");
draw line("A","B", stroke="accent", width=2);
draw line("A","C","B", stroke="miss", width=2);
```

两个圆的交点都在 AB 的垂直平分线上。它们的横坐标都是 40，纵坐标分别约为 69.28 和 −69.28。
`take="above"` 选纵坐标较大的一个。改用 `take="right"` 会因横坐标相同而报错。

## 先给定两个端点

完整图稿将 B 放在 A 的右上方。两点的横坐标相差 78，纵坐标相差 15，
所以 `AB = √(78² + 15²) ≈ 79.43`。

```hxs
draw point([148, 118],"A");
draw point([226, 133],"B");
```

## 用经过的点定半径

[`through`](../spec/nodes.md#用圆心和经过的点定圆) 给出圆周上的点。
第一个圆以 A 为圆心，半径取 A 到 B 的距离。第二个圆交换两点的位置，半径相同。

```hxs
draw circle("A", through="B", name="D", style=@help);
draw circle("B", through="A", name="E", style=@help);
```

`"D"` 和 `"E"` 是这两个圆的名字。后面的 `meet` 用它们求交，
放字母时还可以从同一个名字取圆周上的锚点。

## 选择上方交点，把填色放在下层

[`meet`](../spec/paths.md#求交与选点) 将选中的交点登记为 `"C"`。本图中 C 约为 `[174.01,193.05]`。
从 A 经过 C 到 B，再用 `close=true` 连回 A，得到三角形的填充区域。

```hxs
draw meet("D","E", take="above", name="C");
draw line("A","C","B", close=true, fill=alpha("warm",0.34), stroke="none");
```

这两句在完整图稿的第 0 层，早于第 1 层中两个圆的定义。图形名可以向后引用。
填色先画，圆周和三条边后画。蓝色底边单独画一次，两条红边共用一条经过 C 的折线路径。
改变圆周的颜色和线宽不会改变交点。

## 让点名和圆名跟随图形

画完三条边后，`each` 依次取出两个给定点和一个交点的名字，在各顶点画半径为 4.2 的圆点。

```hxs
each ["A","B","C"] as @p {
  draw circle(@p,4.2, style=@dot);
}
```

`math` 直接接收公式内容，单个字母写成 `math("A", …)`。
A 的字母从点本身向左下方移，D 的字母从圆的最左端向左下方移。
第四条管道先用 `anchor("west")` 取圆周上的点，最后的 `anchor="base_east"`
把公式基线的右端对准算出的位置。

```hxs
draw "A" | offset([-9, -5]) | math("A", size=17, style=@in_word, anchor="base_east");
draw "B" | offset([9, -5]) | math("B", size=17, style=@in_word, anchor="base_west");
draw "C" | offset([0, 10]) | math("C", size=17, style=@out_word, anchor="base");
draw "D" | anchor("west") | offset([-8, -5]) | math("D", size=17, style=@plain_word,
    anchor="base_east");
```

右侧说明把已知的线段和所求的三角形分别标为蓝色和橙色。外层 `cut=italic` 作用于整句，
内层的 `color` 只改一段文字的颜色，见[行内标记](../spec/text.md#正文行内标记与字宽)。

```hxs
draw text([400, 284],"[To construct an [equilateral triangle]{color=warm} on a given [finite straight line]{color=accent}.]{cut=italic}", size=16,
    color="text_secondary");
```

## 改动图稿

- 将 B 的坐标改为 `[244,104]`。AB 向右下方倾斜，两个圆的半径变为约 97.02。
  C 和两个圆名随之移动，三条边仍然等长。
- 保留原坐标，将 `take="above"` 改为 `take="below"`。三角形翻到 AB 的另一侧，
  两个圆和蓝色底边仍在原处。把 C 的标注位移改成 `[0,-22]`，字母就落到三角形外。

## 与 TikZ 的对应关系

本图对应 `pgfmanual-en-tutorial-Euclid.tex` 的第一卷命题 I。原图用 `circle through` 指定经过的点，
再用 `name path` 和 `name intersections` 取交点。这里用 `name` 登记圆，用 `take` 指明交点方向。
原稿的基准位移按每厘米 60 个逻辑像素换算是 `[75,15]`，图中把横向扰动固定为 3。
原稿的背景层对应第 0 层。右侧文字逐行定位，形状内的段落另见[按列宽折行](../spec/text.md#形状内的换行与对齐)。

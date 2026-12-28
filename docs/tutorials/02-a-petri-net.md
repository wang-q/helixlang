# 02 · 用两个库所表示容量

[教程目录](README.md) · [完整图稿](02-a-petri-net.hxs) · [下一篇：作等边三角形](03-euclids-elements.md)

左图的圆是库所，方块是变迁，圆里的白点是令牌。中间的库所 s 最多容纳三个令牌。
右图把它拆成两个库所，左边记录已用的数量，右边记录剩余的容量。图中左边为空，右边有三个白点。

![左图标出容量上限，右图用两个红色库所记录已用和剩余的容量](02-a-petri-net.png)

## 独立示例

先画左上角的两个库所和一个变迁。路径以方块 `"e1"` 为起点，弯边的箭头在方块一端，
水平边的箭头在圆 `"c1"` 一端。沿箭头读，方向是 `w1 → e1 → c1`。

```hxs
draw rect([10,0],[160,160], fill="bg");
options(stroke="accent", width=1.4) as @place;
draw circle([120,120],18, name="w1", style=@place);
draw "w1" | beside("below",60) | circle(18, name="c1", style=@place);
draw "c1" | beside("left",60) | rect(size=[24,24], name="e1");
draw edges("e1",[
    arm("w1", angle=45, arrow="start"),
    arm("c1", arrow="end")
]);
draw circle("w1",5.6, fill="accent");
```

## 从边界量到下一个中心

完整图稿将第一个圆放在 `[180,420]`。从它的下边界向下量 60，得到第二个圆的圆心。

```hxs
draw circle([180, 420],18, style=@place, name="w1");
draw "w1" | beside("below",60) | circle(18, style=@place, name="c1");
```

圆心相距 `18 + 60 = 78`，两圆之间空出 `60 − 18 = 42`。
从 `"c1"` 左边界向左量同样的距离，方块中心落在 `[102,342]`。方块边长 24，空隙宽 `60 − 12 = 48`。

```hxs
draw "c1" | beside("left",60) | rect(size=[24, 24], style=@transition, name="e1");
```

[`beside`](../spec/coordinates.md#从边界量起的距离) 也接受显式锚点。若把第一个圆的半径增至 30，
第二个圆就下移 12。要保持圆心相距 78，改用 `"w1" | anchor("center") | beside("below",78)`。

## 从同一变迁连出三条边

`edges` 给出共同起点。每个 `arm` 指定一条边的终点，可以单独指定弯曲角度和箭头。
省去 `angle` 的第一条边沿水平方向连接两个边界。

```hxs
draw edges("e1",[
    arm("c1", arrow="end"),
    arm("w1", angle=45, arrow="start"),
    arm("s", angle=-45, arrow="end")
], style=@edge);
```

从方块中心到上方圆心的方向为 45°。`angle=45` 使路径从方块上边界竖直出发，
水平到达圆的左边界。朝下的一臂用 `angle=-45`。两条弯边的端点都按[路径的方向](../spec/paths.md#参考点和端点)裁到边界。

右上角变迁 `"l1"` 到 `"w1"` 的弯边起名为 `"post1"`。`on_path(0.5)` 沿弧长取中点，
再向右、向上各移 9，放置数字 2 的基线中点。下方的数字向右、向下各移 9。

```hxs
draw edges("l1",[
    arm("c1", arrow="start"),
    arm("s", angle=45, arrow="start"),
    arm("w1", angle=-45, arrow="end", name="post1")
], style=@edge);
draw "post1" | on_path(0.5) | offset([9, 9]) | math("2", size=17, style=@note, anchor="base");
```

## 平移整张网，再拆开中间的库所

`offset(@shift)` 在原来的中心上加位移。右图的两个红圆共用一个基准点，
从 `"c1b"` 下边界向下量 60，再向左、向右各移 30。

```hxs
[360, 0] as @shift;
draw "w1" | offset(@shift) | circle(18, style=@place, name="w1b");
draw "c1" | offset(@shift) | circle(18, style=@place, name="c1b");
draw "c1b" | beside("below",60) | offset([-30, 0]) | circle(18, style=@red_place, name="s1");
draw "c1b" | beside("below",60) | offset([30, 0]) | circle(18, style=@red_place, name="s2");
```

原先指向 `"s"` 的边现在指向 `"s1"`，再从 `"s2"` 向变迁连一条反向边。
每放入一个令牌，剩余容量减一。反向操作则把令牌从 `"s1"` 移回 `"s2"`。

## 按库所和位移放置令牌

两张网最上方和最下方的库所各有一个令牌。`each` 依次取出四个名字，`circle` 用对应的圆心放置白点。

```hxs
each ["w1","w2","w1b","w2b"] as @p {
  draw circle(@p,5.6, style=@token);
}
```

`"s2"` 的三个令牌共用一个库所。这次 `each` 取出的是相对圆心的位移，三个白点摆成三角形。
下方两点相距 13.6，顶点比它们高 12。

```hxs
each [[0, 7.8], [-6.8, -4.2], [6.8, -4.2]] as @delta {
  draw "s2" | offset(@delta) | circle(5.6, style=@token);
}
```

## 围住两组节点，连接两个背景框

第 1 层的矩形引用第 2 层的六个外侧形状。[`fit=true`](../spec/nodes.md#用点和形状定框)
把它们的外沿都算进来，`pad=6` 再向四边各加 6。中间的红圆已经落在框内。

```hxs
draw rect(["w1","w2","e1","e2","l1","l2"], fit=true, pad=6, corner=8, name="r1", style=@panel);
draw rect(["w1b","w2b","e1b","e2b","l1b","l2b"], fit=true, pad=6, corner=8, name="r2",
    style=@panel);
```

中间的波形从左框 `"r1"` 的右边缘连到右框 `"r2"` 的左边缘。两处的横坐标分别为 276 和 444。
`wave=[2.4,12]` 给出振幅和波长，放箭头前正好排下 `(444 − 276) / 12 = 14` 个周期。
`arrow="end"` 使箭头朝右，尖端落在 `"r2"` 的左边缘。最后一个周期在[箭头底边](../spec/arrows.md#描边如何裁短)处收拢。
文字取两个框中心的中点，上移 8 后对齐文字块的下边缘。两个 `\n` 把说明分成三行。

```hxs
draw line("r1","r2", wave=[2.4,12], stroke="text", width=1.4, arrow="end");
draw "r1" | lerp("r2",0.5) | offset([0,8])
    | text("replacement of\nthe [capacity]{color=miss}\nby [two places]{color=miss}",
        size=18, anchor="south");
```

## 改动图稿

- 把单个令牌的库所列表改成 `["w1","w2","w1b","w2b","s1","s"]`，再从位移列表删去 `[0, 7.8]` 和随后的逗号。
  右图从 `"s2"` 移一颗令牌到 `"s1"`，左图在 `"s"` 增加一颗。两张网都表示已用一个、剩余两个。
- 把 `wave=[2.4,12]` 改为 `wave=[6,24]`。放箭头前的周期数减到七个，波峰变高，箭头仍朝右。
  `wave` 只用于两点间的直线路径。折线和曲线可用 `decorate=options(wave=true, amplitude=3, segments=10)`
  [沿弧长重复图案](../spec/paths.md#沿弧长重复图案)。

## 与 TikZ 的对应关系

`pgfmanual-en-tutorial-nodes.tex` 中的 `on grid` 按中心距定位。图中按每厘米 60 个逻辑像素换算，
`node distance=1.3cm` 对应圆心相距 78，`xshift=6cm` 对应水平位移 360。
`pre` 和 `post` 分别对应 `arrow="start"` 和 `arrow="end"`。`bend left`、`bend right`
分别取正角、负角。原图的 `fit` 和背景层在这里分别由矩形的 `fit=true` 和 `layer` 指定。
手册第 50 页在两框之间的箭头前后各留了空隙。这里把端点接到框的边界，便于核对 `fit` 得到的宽度。

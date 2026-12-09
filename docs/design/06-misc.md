# 零碎的三件

状态：记录。三件都等具体的图，不在这一轮动手。

## 三点圆

`circle (A) through=B` 已经能画“以 A 为心、过 B”的圆。欧几里得的作图里还有另一种：给三个点，画过这三点的圆。现在要自己解外心，或者用两条 `meet` 拼。

CeTZ 有 `circle-through(a, b, c)`（`src/draw/shapes.typ:150`）；TikZ 的核心没有，`through` 库只收一个点。

写法：

```hxs
circle through (A) (B) (C) name=o;
```

圆心由两条中垂线定：令 `d = 2·(ax·(by−cy) + bx·(cy−ay) + cx·(ay−by))`，外心是

```text
ux = ((ax²+ay²)·(by−cy) + (bx²+by²)·(cy−ay) + (cx²+cy²)·(ay−by)) / d
uy = ((ax²+ay²)·(cx−bx) + (bx²+by²)·(ax−cx) + (cx²+cy²)·(bx−ax)) / d
```

`|d|` 小于一个按坐标尺度定的阈值时三点共线，报错并给出三个点。两点重合也落在这个条件里。半径取外心到第一点的距离。

`name=` 给的是这个圆，方位与角度锚照 `circle` 的规则；`through` 后面必须是三个坐标，第二、第三个不能是键。

触发条件：第一张要用“过三个已有点作圆”的图，03b 的下一个命题就会用到。

## 裁剪

`clip` 把后面画的东西裁进一条路径。TikZ 的 `\clip` 在当前 scope 内生效，scope 套 scope 时两个区域取交；CeTZ 的 `clip` 用布尔运算把区域算出来（`src/draw/clip.typ:52`），填充与描边各出一次。

我们现在没有裁剪，页面的边界由调用方的 `size` 定（[DESIGN.md](../DESIGN.md):490）。第一张非裁不可的图在第五章教程里，那张要十二个局部放大（[DESIGN.md](../DESIGN.md):523）。

形状先记在这里：

```hxs
clip (panel) {
  ...
}
```

`(panel)` 是一条有名字的路径或形状；body 是若干语句。效果是 body 的图元只画在路径里面。嵌套的 `clip` 自然取交，因为 SVG 的 `<clipPath>` 可以套。文字与公式也在被裁之列，它们同样是图元。

调用方给的页面尺寸不变；被裁掉的部分仍然算进 `Figure.bounds`，与 TikZ 的包围盒一致。要“只按裁剪区算边界”，另加一个键，先不做。

## 装饰的端点

`wave=` 现在按整条弦生成一个 `sin²` 波形，两端振幅为零，波长与幅度都从键来（[HELIXLANG.md](../HELIXLANG.md):336）。它只收两点、开口、不闭合的 `line`，也不与 `corner=` 同用。

TikZ 的 decoration 是沿路径走的状态机，`pre length`、`post length` 留出直线段，`amplitude` 在端点收拢；CeTZ 的 path effect 把整条路径换成装饰后的折线，`rest` 决定用直线还是留空。

如果以后要 `coil=` 或 `zigzag=`，按段长采样就够了：每段算出起点、终点与法向，法向从切向转 90°，两端各用半个波长把振幅从零拉到满。不要在 `geom` 里加状态机；一条路径一次算完，与 `wave` 现在的做法一致。

触发条件：第一张需要线圈或锯齿的图。

## 结论

三件都不改这一轮的语法。三点圆最接近能动手，裁剪等第五章，装饰等第一张线圈图。

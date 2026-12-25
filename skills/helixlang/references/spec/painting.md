# 描边、合成与画框

[规范目录](README.md) · [选项与默认值](HELIXLANG.md#23-键) · [组与纸张](groups.md) · [中间表示](HELIXLANG.md#3-ir)

## 默认描边和填充

普通路径和形状没有指定 `stroke`、`fill`、`pattern`、`style`、`text` 或 `math` 时，补 `stroke="text"`。
网格、树枝和复合路径也使用默认描边。`paths` 的子路径共用外层样式。
先确定是否需要补描边，再应用不透明度。

- `draw circle([0,0],20);` 只描边。加 `width=2` 后，默认描边宽度改为 2。
- `fill="warm"` 只填色。还要描边时显式指定 `stroke`。`fill="none"` 也会阻止补描边。
- `rect([0,0], text="A")` 只显示字母 A。文字、公式和文字行用 `color` 设置字色。
- `point` 默认只登记位置。`dot=true` 画半径为 2 的圆点，默认填 `"text"`。
  指定 `dot=true` 后必须有颜色可供绘制。只写 `stroke="none"` 或只写 `fill="none"` 均会取消默认填色，因而报错。

`stroke="none"` 不取消已经指定的箭头。箭头有自己的轮廓和颜色，见[弧与箭头](HELIXLANG.md#10-弧与箭头规则与结构)。

## 自动画框

画框是画布坐标系中的轴对齐矩形。默认取绘制范围的并集。公式、文字、标注、路径记号、阴影和箭头都参与测量。

- 描边沿路径两侧各计半个线宽。双线按外圈总宽度计算，单侧增加一个线宽加一半间隙。只有填充时按路径本身计。
  箭头的轮廓和自身笔宽单独计入。没有描边、填充及其他绘制内容的普通形状不扩大画框。
- 文字按排好的字盒测量。圆点按半径 2 测量。只登记位置的点和交点不扩大画框。
- 颜色的透明通道为零或 `opacity=0` 时仍计算几何范围。图元坐标、所需弧长、绘制边界、画框及宽高必须有限，
  即使已经用 `bbox` 固定画框也要检查。
- `group(floating=true)` 保留图元、名字和绘制顺序。离开组后，外层组、后续 `"ink"` 和整幅图的自动画框都跳过这组。
  组自身的名字仍按组内内容定位。整幅图都没有参与测量的内容时，默认画框退化到原点。

### 读取当前画框

`"ink"` 表示执行当前绘图语句之前的画框。直接写名字取中心，`anchor("ink","north")` 取上边中点，
其余锚点与矩形相同。`fit` 使用四个角。`"ink"` 是保留名，不能给点、形状或路径命名，也不能用 `on_path` 取点。

先写 `anchor("ink","north") as @p;`，再把 `@p` 用在几条语句中，每条都读取自己开始前的画框。
例如画出半径 20、线宽 1 的圆后，画框的宽高均为 41。以画框的两个对角画线宽为 1 的矩形，宽高变为 42。

尚无可读取的画框时使用 `"ink"` 报错。依赖当前画框定位置的形状须在画完后才能按名引用。
[设置 `bbox`](groups.md#纸张设置) 后，读取的画框固定。裁纸用的 `left` 和 `right` 不移动它的锚点。

### 裁切窗口

裁切组按窗口的几何范围参与测量。窗口只露出少量内容、甚至窗口自身没有填充或描边时，仍计入整个窗口。
以下两圆等大，圆心距离等于半径。第二个圆仅在第一个圆内的部分可见。

```hxs
draw circle([0, 0],56.9, name="c");
draw group([circle([56.9, 0],56.9, fill="accent")], clip="c");
```

给第一个圆加 `stroke="none"` 后，圆周不再描边。裁切窗口的宽高仍是 113.8。
原图元与窗口的关系见[裁切的范围](groups.md#裁切的范围)。

在裁切组内读取 `"ink"` 时，取入组前的画框与最外层窗口范围的并集。更深的窗口和内部图元不再扩大这个范围。
离开最外层窗口后，后续图元继续参与自动测量。要排除窗口本身，把 `floating=true` 写在裁切组上。

## 透明组合成

单个图元的不透明度作用于该图元。`group(opacity=0.5)` 先按顺序合成组内图元，再对合成结果应用一次 0.5 的不透明度。
透明组可以嵌套。SVG 和 PDF 保留组内矢量图元，PNG 将组内容先画到单独的透明画布上。

在透明背景上画两个同色圆。两个圆分别用 0.5 的不透明度，交叠处为 `0.5 + (1 − 0.5) × 0.5 = 0.75`。
把两个不透明的圆画进不透明度为 0.5 的组，交叠处与两侧的不透明度都是 0.5。

## 图层内的次序

[`layer`](HELIXLANG.md#211-图层) 划分图层。只有顶层组能指定 `depth`，包括顶层的裁切组。
深度只在本层生效，较小的先画。省略时为 0，正零和负零视为相同。深度相同的图元按源码顺序绘制。

位置引用、路径接续与 `"ink"` 的测量都按源码顺序进行。各层重排时，图元和[来源](HELIXLANG.md#55-源码位置)一起移动。
例如在一层的最后写 `draw group(depth=-1) { … }`，组内仍能取得此前图元的画框，绘制时却排在深度为零的图元下方。

## 核对方法

[默认用色](https://github.com/wang-q/helixlang/blob/main/tests/ink.rs)、[圆点](https://github.com/wang-q/helixlang/blob/main/tests/point_ink.rs)、[箭头](https://github.com/wang-q/helixlang/blob/main/tests/tip_ink.rs)和[画框](https://github.com/wang-q/helixlang/blob/main/tests/bounds.rs)核对各项的绘制范围。
[当前画框](https://github.com/wang-q/helixlang/blob/main/tests/current_box.rs)、[裁切](https://github.com/wang-q/helixlang/blob/main/tests/clip_bounds.rs)和[浮动组](https://github.com/wang-q/helixlang/blob/main/tests/floating.rs)核对进出组时的范围。
[透明组](https://github.com/wang-q/helixlang/blob/main/tests/opacity.rs)比较交叠区的像素。[图层与来源](https://github.com/wang-q/helixlang/blob/main/tests/path_maps.rs)比较排序后的图元与行号。

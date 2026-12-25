# Topics

每个示例用一段 `hxs` 代码和紧随其后的图说明一条规则。完整图稿的分步讲解见[教程](../tutorials/README.md)。

| 作图任务 | 专题 |
| --- | --- |
| 确定位置与方向 | [坐标与路径取点](../spec/coordinates.md) · [三维投影](../spec/projection.md#透视下的立方体) |
| 画线和连接节点 | [路径、填充与裁切](../spec/paths.md) · [箭头与路径记号](../spec/arrows.md) · [节点与锚点](../spec/nodes.md) |
| 从表格画曲线 | [数据与折线](../spec/data.md#用覆盖度图核对点数组) · [预测值、实测值与误差](../spec/chart.md#表与列) · [缺行窗口](gaps.md) |
| 比较分布与组成 | [箱线图](boxes.md) · [直方图与累计计数](histogram.md) · [分组统计与共用图例](groups.md) · [堆叠图与热图](composition.md) |
| 对齐基因组坐标 | [基因区间与长度](intervals.md) · [共线区块](synt.md) · [窗口与 GC 含量](windows.md) |
| 标注分类关系 | [分类树与注释列](../spec/tree.md#按属名对齐) |

## 预览与导出

在仓库根目录运行以下命令。`preview.py` 把示例并排放在同一页，便于检查位置与留白。
`svg2png.py` 按示例分别生成两倍尺寸的 PNG，`svg2pdf.py` 生成页面与图形等大的 PDF。

```console
$ python tools/preview.py --page coordinates
$ python tools/preview.py --page arrows
$ python tools/preview.py --only foot,turned --cols 2
$ python tools/svg2png.py docs/spec/coordinates.md -o out/cards/
$ python tools/svg2pdf.py figures/tree.hxs
```

用 `hxs --pdf` 从 IR 直接写出 PDF 时，内置字体只覆盖可打印 ASCII。
图中有汉字或 `°` 等字符时，用 `--font` 指定覆盖这些字符的字体。
粗体与斜体分别用 `--bold-font` 和 `--italic-font` 指定。

## 添加示例

按[写作约定](../WRITING.md)说明一条规则，再用三到六行代码标出可以核对的位置。
在代码下方成对写入 `fig` 和 `/fig` 注释，首次生成时两行之间留空。
画廊按各页的示例顺序编号。把新图放在本页已有图例之后，可保留原有的画廊和编辑器链接。
下例中的 SVG 仅表示插入位置，本页只检查代码能否编译。

````text
```hxs
draw point([60, 60],"p", dot=true);
```

<!-- fig absolute -->
<svg …>…</svg>
<!-- /fig -->
````

通常先用 `draw rect([0,0],[@w,@h], fill="bg");` 画背景。有负纵坐标时将背景下移并增加高度。
[路径](../spec/paths.md)中有两处例外。演示 `bbox` 时先指定画框，再画背景。
演示 `anchor("ink",…)` 时省略背景，否则背景也会计入已绘制的范围。

## 更新页面和画廊

新增专题时在上表登记。专题页中的每段 `hxs` 都要配图。规范分册可以同时包含带图和不带图的示例，
例如[箭头与路径记号](../spec/arrows.md)。其中带图的示例也进入预览和画廊，按文件名和图的顺序编号。
修改图稿后按顺序运行以下命令。

```console
$ HXS_FILL=1 cargo test --test topics -- --nocapture
$ cargo test --test topics
```

第一条命令只写回发生变化的 SVG。第二条命令重新编译每个示例，逐字节核对页面里的 SVG。
画廊数据在打包时自动生成。只改说明文字时可跳过第一条命令。

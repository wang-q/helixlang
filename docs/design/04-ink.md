# 描边、填充与画框

默认用色和测量范围见[描边、合成与画框](../spec/painting.md)。[路径示例](../topics/paths.md)展示描边、渐变、图案与阴影对画面的影响。

## 墨

### 描边算进图的尺寸

默认画框包含描边。描边以路径为中线，向两侧各延伸半个线宽。路径端点有箭头时，
画框还需包含箭头的轮廓。

例如[同一路径的多次绘制](06-reference-and-open.md#同一路径的多次绘制)中，蓝色描边在矩形四边各向外延伸 12 像素。
画框的宽高均为 144 像素，转换到 SVG 的纵轴方向后，`viewBox` 为 `-12 -132 144 144`。

PGF 在计算包围盒时为描边预留 `0.5\pgflinewidth`（`basiclayer/pgfcorepathusage.code.tex:121–127`）。
双线的总宽度为两倍线宽加中间间隙，向外扩展的距离为线宽加一半间隙
（`frontendlayer/tikz/tikz.code.tex:204–213`）。HelixLang 在 `Style::edge` 中计算描边范围，
组的包围盒也包含这部分宽度。

- 仅填充的形状按路径边界计算。既无描边也无填充的普通形状不占画框。
- `min` 给出尺寸下限，`fit` 用已知边界确定尺寸。`fit` 围住具名形状的边界，边界与路径的间隔由
  `outersep` 指定。外框自身的描边另计。
- `point([0,0],"p", dot=true)` 的圆点按半径 2 计算，无需另加半个线宽。

### 图元与自动画框

PGF 构造路径时用 `\pgf@protocolsizes` 将顶点计入画框，使用路径时再补半个线宽
（`pgfcorepathconstruct.code.tex:127–144`、`pgfcorepathusage.code.tex:116–127`）。
TikZ 中一条没有描边的路径也能扩大画框，`overlay` 可以排除它（`tikz.code.tex:1087–1090`）。

HelixLang 按描边、填充、影子与文字量边界，箭头另计。`draw rect([0,0],[40,40], stroke="none");`
没有描边和填充，不占画框。若用这个矩形作裁切窗口，整个窗口的几何范围都计入画框，
即使只画了其中一角，见[裁切组测试](../../tests/clip_bounds.rs)。

`opacity=0` 仍保留图元的几何范围。要画出图元并让它不扩大外层画框，用 `group(floating=true)`。
组内名字仍可引用。要排除裁切窗口本身，把 `floating` 写在裁切组上。
CeTZ 分开处理 `hide` 与 `floating`（`src/draw/grouping.typ:34–78`），
这里用[浮动组测试](../../tests/floating.rs)核对组内外的测量范围。

### 透明组的交叠处

TikZ 的描边、填充和透明组分别由 `tikz.code.tex:189`、`:243`、`:594` 处理。
在透明背景上画两个同色的圆，每个圆的不透明度取 0.5，交叠处的不透明度为
`0.5 + (1 − 0.5) × 0.5 = 0.75`。把两个不透明的圆放进 `group(opacity=0.5)`，
先合成再应用一次不透明度，交叠处和两侧都是 0.5。图见[透明组中的过点曲线](../topics/paths.md#透明组中的过点曲线)。

[写出测试](../../tests/opacity.rs)用两个相交的矩形核对同一条规则。
SVG 保留带 `opacity` 的组，PDF 使用透明组并保留矢量路径，PNG 比较交叠区与单个矩形内的像素。

### 层内的绘制顺序

PGF 的 `pgfonlayer` 把内容放入指定图层（`pgfcorelayers.code.tex:77–79`）。
CeTZ 的 `on-layer` 设置排序用的深度（`src/draw/grouping.typ:560`）。
这里用 `layer` 分层，顶层组的 `depth` 只在所在层内生效。
[将数据点映射到画框](../topics/paths.md#将数据点映射到画框)中，最后写的折线因深度为 −1 而画在标记下方。

编译器按源码顺序解析名字、测量画框，再由 `sort_depths` 逐层排序，图元和来源位置一起移动。
同深度保留原顺序。浮点全序会把负零排在正零前面，`src/compile/emit/groups.rs` 登记深度时统一两种零。
[分层测试](../../tests/path_maps.rs)检查跨层顺序，[负零回归测试](../../tests/audit_regressions.rs)检查第一个图元的来源行号。

### 尖是独一份的墨

关掉描边后，箭头仍能单独绘制。手册第 179 页有两条弯曲连线，一条只画尖，
另一条同时画尖和描边（`pgfmanual-en-tikz-actions.tex:626–641`）。
`stroke="none"` 时，箭头没有另给颜色就用默认墨，见[箭头的可见性](03-lines-and-tips.md#零长路径与可见性)。

箭头可以伸到缩短后的描边以外。[`arrow_bounds`](../../src/compile/layout/bounds.rs)
和 [SVG 写出端](../../src/render/svg/mod.rs)都用 `tips::seats` 定位置、
`tips::placed` 算轮廓。三次曲线落在控制点的凸包内，量控制点的范围可以包含整个轮廓。
用笔描出的箭头还需各向外增加半个笔宽。

### 图的框由作者定

`page` 把[纸张设置](../spec/groups.md#纸张设置)应用于整份图稿。
`bbox` 固定画框，`left` 和 `right` 分别指定纸张的左右边界。
手册的 `use as bounding box`、`trim left` 和 `trim right` 分别对应这三项
（`tikz.code.tex:1959`、`pgfmanual-en-tikz-actions.tex:1088,1141`）。

PGF 在 `\pgfusepath` 中先量路径，再停止计数（`pgfcorepathusage.code.tex:78,116–127`）。
因此带 `bbox` 的 `page` 也把给定的两个角与先前的图元合在一起量，不额外增加线宽。
后续图元照常绘制，不能再扩大画框。PGF 在离开作用域或执行 `\pgfresetboundingbox` 后可重新计数，
HXS 只允许在顶层设置一次 `bbox`。

`left` 和 `right` 各取最后一次给出的横坐标。它们只改变输出页面的范围，原图元保留在 IR 中。
若左边界到达或超过右边界，[纸张测试](../../tests/frame.rs)要求编译报错。
[纸比墨小](../topics/paths.md#纸比墨小)中，直线两端都延伸到纸外，画面只显示纸内的部分。

### 此刻的框

TikZ 的 `current bounding box` 从 `\pgf@picminx` 等变量读取画框
（`pgfmoduleshapes.code.tex:1116–1123`）。HXS 的 `"ink"` 取当前画框的中心，
十五个锚点与矩形共用一张表。每次 `draw` 在绘制前读取这个范围。

```hxs
draw circle([0,0],20);
draw rect(anchor("ink","south_west"),anchor("ink","north_east"), stroke="warm");
```

圆的半径为 20，线宽为 1。两个角都取自只画了圆的时刻，矩形宽高各为 41。
矩形也有 1 像素宽的描边，画完以后图宽和图高都是 42。
[框住画过的东西](../topics/paths.md#框住画过的东西)又画一个圆和第二道框，
把后画的圆放在对角处，能同时看见两道框的四条边。

编译器按实际取到的名字判断是否要量画框，名字可以由表达式算出，也可来自调用方。
`"ink"` 是保留名，不能给图形使用。依赖它定尺寸的形状和[组](01-coordinates.md#组也是一个形状)一样，
画完才能按名字引用。[当前画框测试](../../tests/current_box.rs)检查以下读取次序。

- 两次读取之间只量新增的图元。执行 `bbox` 后返回固定范围，`left` 和 `right` 不移动锚点。
- 在[裁切组](../../tests/clip_bounds.rs)内，裁切前的图元和最外层窗口共同确定范围。
  更深的窗口和内部图元不再扩大它。
- 退出裁切组或透明组时，组内图元合成一项。退出浮动组时，外层测量跳过组内图元。
  即使图元数没有变，也要清除组内测量的缓存。

PGF 另设 `current path bounding box`，读 `\pgf@pathminx` 等变量，只量正在构造的路径
（`pgfmoduleshapes.code.tex:1126–1133`）。手册第 13–17 章的绘图例子使用的是整图的框。
路径自身的范围在[影子](#影子)和[裁切窗口](01-coordinates.md#裁切组的范围)中由编译器计算。
相关定义见 `pgfmanual-en-base-nodes.tex:672–675`、`pgfmanual-en-tikz-actions.tex:866–872,1060–1061`。

### 默认墨

TikZ 的 `\draw`、`\fill` 和 `\filldraw` 分别给 `\path` 打开描边、填充或两者
（`tikz.code.tex:1951–1957,2387`）。`draw=none` 关闭描边，当前颜色仍可供其他操作使用
（同文件第 519–531 行）。PGF 复位时的线宽是 0.4 pt（`pgfcorelayers.code.tex:108`）。
CeTZ 从 `styles.default` 取默认值，起始为无填充、黑色 1 pt 描边
（`src/styles.typ:3`、`src/canvas.typ:51`、`src/draw/shapes.typ:77`）。

HXS 的 `draw` 可以绘制各种图元，[默认墨](../../src/compile/style/mod.rs)取决于图元的种类
以及图稿已经指定的选项。

```hxs
draw circle([0,0],20);
draw circle([50,0],20, fill="warm");
draw rect([100,0], text="A");
```

第一个圆默认用 `"text"` 描边。第二个圆只填色。第三个矩形按文字定框，只显示字母 A。
[选项检查](../../src/compile/style/keys.rs)先记录是否出现 `stroke`、`fill`、`pattern`、
`style`、`text` 或 `math`，都没有时才补默认墨。这样 `fill="none"` 也能明确取消默认描边。
设置不透明度的步骤在补默认墨之后，见[用色测试](../../tests/ink.rs)。
早期核对的 178 条路径与形状语句里，59 条只指定填充，每条都已有用色或文字设置。

`point` 只有指定 `dot=true` 才画圆点，默认填 `"text"`。
[只登记位置的点](../../tests/point_ink.rs)不能带可见的填充或描边。
PGF 的 `coordinate` 没有背景路径，`\coordinate[fill=red]` 不会画出红点
（`pgfmanual-en-tikz-shapes.tex:415–421`、`pgfmoduleshapes.code.tex:80–84,841–875`）。
CeTZ 的 `anchor` 只接收名字与位置（`src/draw/grouping.typ:392`）。

## 描边的宽度与虚线

[线型与双线](../spec/painting.md#线型与双线)规定初相位、描边宽度和中心间距。

七种[线宽](../topics/paths.md#线宽)从 0.1 pt 到 1.6 pt，
十三种[线型](../topics/paths.md#虚线)包括实线和十二种虚线
（`tikz.code.tex:1577–1601`）。`width="thick"` 对应 0.8 pt，约为 1.687 个像素。
`dash="dashed"` 的短划与空档各长 3 pt，约为 6.326 个像素。
`dash="dotted"` 用线宽作点长，因此要先确定线宽。双线的[中心距](03-lines-and-tips.md#双线和等号的尖)也依赖线宽。

### 虚线的空档

`dashexpand=true` 保持每条短划的长度，把余量分给空档，避免最后一划只画出一截。
箭头会缩短描边，[计算空档](../../src/compile/path/decorate.rs)时取裁短前的路径长度。

```hxs
draw line([0,0],[200,0], dash=[20,10], dashexpand=true);
```

[虚线空档的计算](../spec/painting.md#自动调整虚线空档)按 PGF 的 `dash expand off` 取整
（`tikz.code.tex:154–186`、`pgfmanual-en-tikz-actions.tex:364–378`）。
上例的新相位为 20，参与计算的长度为 220，完整周期数为 7，空档约为 11.43。路径长度改为 190 时，参与计算的长度为 210，
空档仍为 10。此算法只接受一对短划与空档。[虚线测试](../../tests/dash_expand.rs)还核对
手册中长 26、24、22、20 pt 的四条线，端点处各缩短 0.3 pt 不改变空档。
## 填充、淡出与阴影

各选项的优先级、渐变色标和适用范围见[填充与图案](../spec/painting.md#填充与图案)。

### 三种渐变

`fill` 给出颜色，`shading` 决定颜色在形状内如何分布，`fading` 决定整个图元在各处的不透明度。

```hxs
draw rect([0,0],[80,40], fill=["warm","accent"], shading=["axis",45], fading="east");
```

上例的色带从矩形左上角到右下角，越靠右越透明。删掉 `fading`，两种颜色仍在原位。
[渐变图例](../topics/paths.md#渐变)与[写出测试](../../tests/shading.rs)分别比较三种铺法。

- `axis` 在 SVG 的单位方框内沿 `(sin θ, cos θ)` 方向取轴线，经过框心。
  轴长为 `|sin θ| + |cos θ|`。0° 从上到下，90° 从左到右，45° 从一个角到对角。
  [轴线计算](../../tests/shade.rs)后再按框的宽高拉伸，长方形的对角线与纸面的夹角可以小于 45°。
  TikZ 的 `shading angle` 也只旋转渐变（`pgfmanual-en-tikz-actions.tex:988`）。
- `radial` 把第一种颜色放在框心，第二种放在内接椭圆的边上。
  PGF 将 0 bp 和 25 bp 分别对应到框心和边中点，SVG 用 `r="0.5"`。
- `ball` 取一种颜色与白、黑混合，生成位于 0、0.18、0.36、0.5 和 1 的五个停点，最外圈为黑色。
  高光向左上各偏 10 bp，SVG 用 `r="1"`、`fx="0.3"` 和 `fy="0.3"`。

前两种默认从灰到白，`ball` 默认用蓝色。指定两端颜色时不能用 `"none"` 代替其中一端。
手册第 183 页三个面板的像素测量见[填充与阴影](12-pgf-check.md#填充与阴影)。

### 淡出的范围

TikZ 的 `path fading` 作用于图元的全部墨迹（`tikz.code.tex:2247–2261`）。
SVG 给整个图元加 `<mask>`，填充、描边、图案和箭头共用这层蒙版。
蒙版以墨迹的范围为准，描边会在两侧各增加半个线宽。
PDF 的处理见[蒙版与透明组](14-pdf.md#蒙版与透明组)。

`north`、`south`、`east`、`west` 指定逐渐消失的方向。
PGF 的线性蒙版从 0 bp 到 100 bp，两端各有 25 bp 的平坦区。图元的两边分别落在
25 bp 与 75 bp 处，所以可见范围内从完全显示到透明呈线性变化，中点保留一半
（`pgflibraryfadings.code.tex:18–38`、`pgfcoretransparency.code.tex:176–206,219–252`）。

`fading=["south",45]` 先转方向，再按画框的宽高拉伸。
手册第 189 页的矩阵系数 `0.6037 1.00615 −0.6037 1.00615` 对应
`diag(宽/50, 高/50) · R(45°)`。[淡出测试](../../tests/fading.rs)分别检查正方形和长方形。

径向蒙版按内接椭圆计算。SVG 把单位圆平移到框心，沿两轴分别放大到半宽和半高。
`circle with fuzzy edge 15 percent` 从 `21.25/25 = 0.85` 倍半径处开始淡出。
10% 和 20% 两种分别从 0.9 和 0.8 处开始。`fuzzy ring 15 percent` 在 0.85 与 1 处透明，
在 `23.125/25 = 0.925` 处最实。手册第 188 页的按钮用这道窄环表现边缘高光。
径向蒙版不接受旋转角度。

### 图案与底色

`fill` 和 `pattern` 都指定同一个面的填充方式。同一层后写的生效，图元自己的选项优先于
[样式](../spec/groups.md#样式提供默认选项)。要保留底色，再叠一层图案，可以对相同的几何绘制两次。

```hxs
draw rect([0,0],[60,40], fill="warm");
draw rect([0,0],[60,40], pattern=["dots","text"]);
```

第二层只有圆点，点间露出第一层的暖色。TikZ 也分两次绘制
（`pgfmanual-en-tikz-actions.tex:713–751`）。下表列出手册第 13–17 章用到的五种图案，
行号出自 `pgflibrarypatterns.code.tex`。

| 图案 | 重复间隔 | 一个单元的内容 | 行号 |
| --- | --- | --- | --- |
| `dots` | 3 pt | 格点上半径 0.5 pt 的圆 | 72–76 |
| `fivepointed-stars` | 3 mm | 半径 1 mm，星心距左下角两边各 1 mm，依次连接 18°、162°、306°、90°、234° 的顶点 | 90–100 |
| `bricks` | 4 mm | 两排砖，横缝在 1 mm 与 3 mm，竖缝错开半块 | 121–138 |
| `horizontal-lines-light-blue` | 100 pt × 4 pt | 淡蓝横带从 0 到 2.5 pt、从 2 到 4.5 pt | 201–217 |
| `crosshatch-dots-light-steel-blue` | 8 pt | 钢青底上的两对浅色和深色圆点 | 246–262 |

前三种默认用正文颜色，可以在数组第二项给颜色。后两种自带底色，另给颜色时报错。
`opacity` 作用于整个单元。箭头说明中的 `fill=pgffillcolor` 取图案的墨色，
自带底色时取 `Tile::backdrop` 给出的颜色，见[图案测试](../../tests/pattern.rs)。

PGF 的图案边界可以超出重复间隔。圆点从 −1 pt 到 1 pt，砖缝伸到 5 mm。
[SVG 写出端](../../src/render/svg/mod.rs)要把超出单元的部分补在另一边。
圆点和砖在四角各写一份，横带只在上下重复，五角星和钢青底的圆点各写一份。

`patternUnits="userSpaceOnUse"` 把起点固定在画布原点。HXS 在写出前已经把组内几何换算为画布坐标，
旋转组时图案的方向保持不变。TikZ 的图案可以随坐标变换一起旋转。
SVG 纵轴向下，单元内的纵坐标用单元高度减去原值。早期浏览器核对中，给整个单元套负缩放会得到空白填充。

### 填充规则

`fillrule="nonzero"` 按方向累加绕数，`fillrule="evenodd"` 只看穿越次数的奇偶。
同方向的两层边界之间两者都填充，内层以内前者继续填充，后者留下孔洞。
默认取前者，对应 `pgfmanual-en-tikz-actions.tex:762,804,818–822`。

```hxs
draw paths([rect([0,0],[80,60]),circle([40,30],18)],
    fill="accent", fillrule="evenodd", shadow=true);
```

矩形和圆组成[一条复合路径](01-coordinates.md#一条路径几段子路径)。
圆内留空，阴影副本也沿用同一个填充规则。
[自交的五角星](../topics/paths.md#填充)用一条子路径就可以比较两种规则。

### 影子

PGF 的 `circular drop shadow` 在画原路径前先画一份放大、平移、边缘逐渐透明的副本
（`tikzlibraryshadows.code.tex:13–28,69–81`）。[HXS 的副本](../../src/compile/path/decorate.rs)
取已经生成的轮廓，所以锯齿圆的影子也有锯齿。开口路径取它围成的面。
[圆弧测试](../../tests/shadow.rs)用四分之一圆区分弧的包围盒中心和圆心，放大以包围盒中心为准。

默认放大 1.1 倍，也可以直接写 `shadow=1.05`。副本向右和向下各移 0.3 个 x 高，
按内置正文面和字号 12 计算，约为 1.95 个像素。副本只填灰色，半径 85% 以内保持原色，
随后线性淡出，到边缘完全透明（`pgflibraryfadings.code.tex:44–47`）。第 189 页星形的实测
停点约为 0.86 与 0.96，两端的偏差都小于半个像素，计算采用声明值 0.85 和 1。

原形状的 `opacity` 不改变副本的颜色。PGF 先执行 `preaction`，之后才应用路径的不透明度
（`tikz.code.tex:248,2230,2286`）。要让两者一起变淡，可以对[整个组](#透明组的交叠处)设不透明度。
副本参与自动画框，也会扩大后续读取的 `"ink"`。

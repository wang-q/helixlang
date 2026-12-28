# 箭头与路径记号

[规范目录](README.md) · [箭头样式](HELIXLANG.md#箭头样式) · [记号选项](HELIXLANG.md#路径上的记号) · [路径几何](paths.md) · [描边与填充](painting.md)

`arrow` 在路径的起点、终点或两端放置箭头。`mark` 沿弧长选取位置，在路径上叠加一个形状。
两者都从裁短前的路径取位置。命名路径上的 `on_path` 仍能取到原端点。

[形状](#形状与简写) · [端点](#端点和可见性) · [尺寸](#尺寸计算) · [裁短](#描边如何裁短) · [用色](#笔色与填充) · [曲线](#曲线上的方向) · [叠放](#叠放与停靠) · [链尾](#链尾) · [记号](#路径上的记号)

## 默认箭头与具名箭头

`arrow="start"`、`arrow="end"` 和 `arrow="both"` 分别在起点、终点和两端画默认三角形。
`tip` 构造一支具名箭头，交给路径的 `arrow` 参数。形状名写在第一个位置，后面的命名参数只设置这一支箭头。
例如 `tip("Stealth", angle=60, side=10)` 的顶角为 60°，两条侧边各长 10 个逻辑像素。

```hxs
draw line([0,24],[80,24], arrow="end");
draw line([0,12],[80,12], arrow=tip("Triangle"));
draw line([0,0],[80,0], arrow=tip("Stealth", angle=60, side=10));
```

三条直线都宽 1，终点横坐标都是 80。由上到下比较箭头的宽度和描边停下的位置。

- `"end"` 使用默认三角形。长 8，宽 6.72，描边停在横坐标 78.81 附近。
- `tip("Triangle")` 选用顶角为 60° 的三角形。长约 8.05，宽约 9.29，描边停在 79.13 附近。
- 第三支 `Stealth` 的后沿有凹口。沿轴的长度约为 8.66，宽 10，描边也停在 79.13 附近。

## 形状与简写

下图每行在终点画一支箭头。第一行的 `to` 是倒钩，第六行的 `Bar` 是横杠，第七行的 `Circle` 是圆。
`Space` 只占位置，见[同一端的多个箭头](#同一端的多个箭头)。

```hxs
draw rect([0, 0],[300, 240], fill="bg");
draw text([14, 219],"to", anchor="west", color="text_dim");
draw line([120, 218],[282, 218], arrow=tip("to"), stroke="accent");
draw text([14, 195],"Stealth", anchor="west", color="text_dim");
draw line([120, 194],[282, 194], arrow=tip("Stealth"), stroke="accent");
draw text([14, 171],"Latex", anchor="west", color="text_dim");
draw line([120, 170],[282, 170], arrow=tip("Latex"), stroke="accent");
draw text([14, 147],"Triangle", anchor="west", color="text_dim");
draw line([120, 146],[282, 146], arrow=tip("Triangle"), stroke="accent");
draw text([14, 123],"Kite", anchor="west", color="text_dim");
draw line([120, 122],[282, 122], arrow=tip("Kite"), stroke="accent");
draw text([14, 99],"Bar", anchor="west", color="text_dim");
draw line([120, 98],[282, 98], arrow=tip("Bar"), stroke="accent");
draw text([14, 75],"Circle", anchor="west", color="text_dim");
draw line([120, 74],[282, 74], arrow=tip("Circle"), stroke="accent");
draw text([14, 51],"Bracket", anchor="west", color="text_dim");
draw line([120, 50],[282, 50], arrow=tip("Bracket"), stroke="accent");
draw text([14, 27],"Hooks", anchor="west", color="text_dim");
draw line([120, 26],[282, 26], arrow=tip("Hooks"), stroke="accent");
```

<!-- fig ten-kinds -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -240 300 240" width="300" height="240">
<rect x="0" y="-240" width="300" height="240" rx="0" fill="#04060a"/>
<text x="14" y="-214.2" textLength="11.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">to</text>
<path d="M 120 -218 L 280.93 -218" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 278.26 -221.56 C 278.48 -220.23  280.93 -218.22  281.6 -218 C 280.93 -217.78  278.48 -215.77  278.26 -214.44" fill="none" stroke="#73d9ff" stroke-width="0.8" stroke-linecap="round" stroke-linejoin="round"/>
<text x="14" y="-190.2" textLength="37.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Stealth</text>
<path d="M 120 -194 L 280.67 -194" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 282 -194 L 271.17 -198.06 L 274.69 -194 L 271.17 -189.94 Z" fill="#73d9ff"/>
<text x="14" y="-166.2" textLength="28.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Latex</text>
<path d="M 120 -170 L 280.67 -170" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 271.17 -174.06 C 276.05 -172.52  278.75 -170.81  282 -170 C 278.75 -169.19  276.05 -167.48  271.17 -165.94 Z" fill="#73d9ff"/>
<text x="14" y="-142.2" textLength="43.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Triangle</text>
<path d="M 120 -146 L 281.13 -146" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 282 -146 L 273.95 -150.65 L 273.95 -141.35 Z" fill="#73d9ff"/>
<text x="14" y="-118.2" textLength="20.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Kite</text>
<path d="M 120 -122 L 280 -122" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 282 -122 L 272.26 -125.25 L 269.01 -122 L 272.26 -118.75 Z" fill="#73d9ff"/>
<text x="14" y="-94.2" textLength="18.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Bar</text>
<path d="M 120 -98 L 281.25 -98" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 281.5 -103.16 L 281.5 -92.84" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="14" y="-70.2" textLength="29.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Circle</text>
<path d="M 120 -74 L 281 -74" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 282 -74 C 282 -76.28  280.16 -78.12  277.88 -78.12 C 275.61 -78.12  273.76 -76.28  273.76 -74 C 273.76 -71.72  275.61 -69.88  277.88 -69.88 C 280.16 -69.88  282 -71.72  282 -74 Z" fill="#73d9ff"/>
<text x="14" y="-46.2" textLength="40.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Bracket</text>
<path d="M 120 -50 L 281.25 -50" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 281.5 -55.16 L 278.92 -55.16 M 278.92 -44.84 L 281.5 -44.84 M 281.5 -55.16 L 281.5 -44.84" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="14" y="-22.2" textLength="33.72" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Hooks</text>
<path d="M 120 -26 L 279.42 -26" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 279.17 -30.66 C 280.46 -30.66  281.5 -29.62  281.5 -28.33 C 281.5 -27.04  280.46 -26  279.17 -26 C 280.46 -26  281.5 -24.96  281.5 -23.67 C 281.5 -22.38  280.46 -21.34  279.17 -21.34" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

`Stealth` 和 `Latex` 也可写成 `stealth` 和 `latex`。
`To` 是 `Computer Modern Rightarrow` 的简写，区分大小写。含空格的名称保留空格。
全部名称见[箭头样式](HELIXLANG.md#箭头样式)。未知名称如 `Straight Barb` 报错。
不支持 TikZ 的 `/.tip` 定义和 `>=` 设置。

### 两种描线箭头

`Classical TikZ Rightarrow` 和 `Computer Modern Rightarrow` 都用两段三次曲线描出箭头。
前两行的路径线宽都是 6。第一行的 `Classical TikZ Rightarrow` 笔宽为 4.8，
第二行的 `Computer Modern Rightarrow` 笔宽为 6，两翼张得较开。

```hxs
draw rect([0, 0],[320, 290], fill="bg");
draw text([14, 265],"Classical", anchor="west", color="text_dim");
draw line([132, 264],[268, 264], width=6, arrow=tip("Classical TikZ Rightarrow"), stroke="accent");
draw text([14, 220],"Computer Modern", anchor="west", color="text_dim");
draw line([132, 219],[268, 219], width=6, arrow=tip("Computer Modern Rightarrow"), stroke="accent");
draw text([14, 155],"a thick line", anchor="west", color="text_dim");
draw line([132, 154],[268, 154], width=10, arrow=tip("Computer Modern Rightarrow"),
    stroke="accent");
draw text([14, 75],"sharp", anchor="west", color="text_dim");
draw line([132, 74],[268, 74], width=10, stroke="accent",
    arrow=tip("Computer Modern Rightarrow", cap="butt", join="miter"));
```

<!-- fig two-paint -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -290 320 290" width="320" height="290">
<rect x="0" y="-290" width="320" height="290" rx="0" fill="#04060a"/>
<text x="14" y="-260.2" textLength="45.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Classical</text>
<path d="M 132 -264 L 262.72 -264" fill="none" stroke="#73d9ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 256.64 -274.84 C 257.23 -270.77  263.81 -264.68  265.6 -264 C 263.81 -263.32  257.23 -257.23  256.64 -253.16" fill="none" stroke="#73d9ff" stroke-width="4.8" stroke-linecap="round" stroke-linejoin="round"/>
<text x="14" y="-215.2" textLength="97" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Computer Modern</text>
<path d="M 132 -219 L 262 -219" fill="none" stroke="#73d9ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 254.43 -233.38 C 256.36 -224.75  260.66 -220.68  265 -219 C 260.66 -217.32  256.36 -213.25  254.43 -204.62" fill="none" stroke="#73d9ff" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>
<text x="14" y="-150.2" textLength="56.72" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">a thick line</text>
<path d="M 132 -154 L 258 -154" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 247.63 -175.6 C 250.43 -162.64  256.69 -156.52  263 -154 C 256.69 -151.48  250.43 -145.36  247.63 -132.4" fill="none" stroke="#73d9ff" stroke-width="10" stroke-linecap="round" stroke-linejoin="round"/>
<text x="14" y="-70.2" textLength="29.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">sharp</text>
<path d="M 132 -74 L 249.53 -74" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 239.15 -95.6 C 241.96 -82.64  248.22 -76.52  254.53 -74 C 248.22 -71.48  241.96 -65.36  239.15 -52.4" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

第三行把线宽增到 10，箭头的长度、宽度和笔宽随之增大。第四行的 `cap="butt"` 把圆端帽换成平端帽，
`join="miter"` 把圆折角换成斜接。两个参数可以分别指定。

## 端点和可见性

起点的箭头朝路径起始切向的反方向，终点的箭头朝末端切向。下图前两行分别在终点画 `to` 和 `Stealth`。
`at` 默认为 `"end"`，第三行用 `at="start"` 把 `Stealth` 移到起点。
第四行在 `arrow` 中给出两支箭头，起点画 `Stealth`，终点画 `Latex`。两端用同一支箭头时写 `at="both"`。

```hxs
draw rect([0, 0],[240, 140], fill="bg");
draw line([30, 108],[210, 108], arrow=tip("to"), stroke="text", width=2);
draw line([30, 76],[210, 76], arrow=tip("Stealth"), stroke="text", width=2);
draw line([30, 44],[210, 44], arrow=tip("Stealth", at="start"), stroke="text", width=2);
draw line([30, 12],[210, 12], stroke="text", width=2,
    arrow=[tip("Stealth", at="start"), tip("Latex")]);
```

<!-- fig two-ends -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -140 240 140" width="240" height="140">
<rect x="0" y="-140" width="240" height="140" rx="0" fill="#04060a"/>
<path d="M 30 -108 L 208.31 -108" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 204.74 -112.76 C 205.03 -110.98  208.31 -108.3  209.2 -108 C 208.31 -107.7  205.03 -105.02  204.74 -103.24" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 30 -76 L 207.33 -76" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 210 -76 L 194.67 -81.75 L 199.65 -76 L 194.67 -70.25 Z" fill="#f2f7ff"/>
<path d="M 32.67 -44 L 210 -44" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30 -44 L 45.33 -38.25 L 40.35 -44 L 45.33 -49.75 Z" fill="#f2f7ff"/>
<path d="M 32.67 -12 L 207.33 -12" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 194.67 -17.75 C 201.57 -15.56  205.4 -13.15  210 -12 C 205.4 -10.85  201.57 -8.44  194.67 -6.25 Z" fill="#f2f7ff"/>
<path d="M 30 -12 L 45.33 -6.25 L 40.35 -12 L 45.33 -17.75 Z" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

`tip` 返回的规格可以用 `as` 绑定。`with` 修改副本，原规格保留在绑定中。

```hxs
tip("Stealth") as @head;
draw line([0,40],[100,40], arrow=@head);
draw line([0,20],[100,20], arrow=[tip("to", at="start"), @head]);
draw line([0,0],[100,0], arrow=@head | with(length=8, fill="none"));
```

第一行只在终点画 `Stealth`，第二行还在起点画向左的 `to`。第三行的 `Stealth` 长 8，只描轮廓。
`draw` 只接收图元，不能单独绘制 `@head`。只画箭头时在路径上设置 [`stroke="none"`](#只画箭头)。

先合并样式，再检查路径能否带箭头。`arrow="none"` 取消继承的箭头。
闭合路径没有箭头端点。`arc` 可以带箭头，启用填充时由弦闭合，不能再启用箭头。
填充弓形用 `arc`，填充扇形用 `wedge`，见[弦闭合规则](paths.md#弓形与扇区的填充)。
`tips` 控制绘制，不能解除这些限制。

- 开路径长度为正时，即使首尾坐标相同，也分别取两端的方向。
  `bend` 连接同一个具名形状时按[自环](paths.md#自环)计算。
- 长度为零时，两端的默认方向都是 `(0,1)`。`arrow=tip("to", at="both")` 的两个箭头重合，朝上。描边无须裁短。
- `tips=true` 按指定样式绘制。`tips="proper"` 只在路径长度为正时绘制。
  `tips="never"` 或 `tips=false` 隐藏全部箭头。隐藏时不为箭头裁短路径。

## 尺寸计算

设 `w` 为路径的线宽，`W` 为整条描边的宽度。单线的 `W = w`，[双线](painting.md#线型与双线)的 `W = 2w + 芯宽`。
双线没有指定芯宽和中心距时，芯宽取 `w`。同一份箭头规格交给多条路径时，每条路径分别计算 `w` 和 `W`。
表中 `pt` 是[长度常数](HELIXLANG.md#21-总体形状)，约为 2.1088 个逻辑像素。图稿里用数值表示长度。

### 默认尺寸

下表的 `L` 表示同一行的长度。形如 `0.75L` 的宽度随 `length` 重算，直接用 `w` 或常数给出的宽度保持原值。

| 箭头 | 长度 | 宽度 | 后沿内缩 |
| --- | --- | --- | --- |
| 默认三角形 | `6 + 2w` | `0.84L` | 0 |
| `Triangle` | `√3/2 × (2.7pt + 3.6w)` | `2.7pt + 3.6w` | 0 |
| `Stealth` | `3pt + 4.5w` | `0.75L` | `0.325L` |
| `Latex` | `3pt + 4.5w` | `0.75L` | 0 |
| `Kite` | `3.6pt + 5.4w` | `0.5L` | `0.25L` |
| `Circle` | 约 `2.39365pt + 3.191538w` | `L` | 0 |
| `Bar` | 0 | `3pt + 4w` | 0 |
| `Bracket` | `0.75pt + w` | `3pt + 4w` | `L` |
| `Hooks` | `0.75pt + 0.75w` | `4L` | 0 |
| `to` | `3.75t` | `8t` | 0 |
| `Computer Modern Rightarrow` | `1.6pt + 2.2w` | `2.096774L` | 0 |
| `Classical TikZ Rightarrow` | `1.05pt + 1.925w` | `1.9237L` | 0 |

`to` 的 `t = 0.28pt + 0.3w`，笔宽为 `0.8w`。两种 `Rightarrow` 的长度包括端帽，笔宽分别为 `w` 和 `0.8w`。
这三种默认使用圆端帽和圆折角。可填充的箭头默认不另描边，空心箭头省略笔宽时沿用路径线宽。

### 指定尺寸

尺寸可以用表达式计算。`length=2*@n` 在构造箭头时读取 `@n`。要让长度随路径线宽变化，可写 `length=[0,3]`，
表示描边总宽度的 3 倍。数组有两项或三项，`[a,b]` 和 `[a,b,0]` 等价。

- `length`、`side`、`width`、`inset`、`line_width` 和 `sep` 可直接给出逻辑像素数。
  写成 `[a,b,c]` 时取 `a + b × (c × w + (1 − c) × W)`。例如 `w = 2`、`W = 8` 时，`length=[0,3,0.5]` 算出 15。
- `width_ratio`、`inset_ratio` 和 `line_ratio` 取箭头轴向长度 `L` 的倍数。
  `width_ratio=0.5` 让宽度等于长度的一半。写成 `[a,b,c]` 时取 `a + b × L + c × W`。
  宽度、内缩量和笔宽各选一种写法，例如 `width` 与 `width_ratio` 不能同时给出。

命名参数的次序不影响结果。尺寸按以下次序计算。

1. `length` 指定轴向长度。给出 `angle=θ, side=d` 时取 `L = d × cos(θ/2)` 和 `宽 = 2d × sin(θ/2)`。
   `side` 要和 `angle` 一起写，不能同时给 `length`。顶角大于 0° 且小于 180°。
2. 写了 `angle` 并省略 `side` 时，保留给定或默认的轴向长度，取 `宽 = 2L × tan(θ/2)`。
   指定顶角后不能再给 `width` 或 `width_ratio`。省略顶角和宽度时沿用默认比例或固定宽度。
3. 按所得长度算内缩量和笔宽。长度、宽度和笔宽不能为负。
4. `scale` 给出正的缩放倍数。`scale=[2,1]` 将长度和内缩量加倍，宽度保持不变。
   `scale=2` 将两个方向都放大到两倍。笔宽和 `sep` 保持不变。
5. 两种 `Rightarrow` 从缩放后的长度中扣除笔宽，得到轮廓曲线的轴向长度，最小为零。
   例如 `tip("To", length=30, line_width=4, scale=[2,1])` 总长 60，轮廓曲线沿轴占 56。

下图四条直线的线宽都是 2。第一支 `Stealth` 默认长约 15.33，宽约 11.49。
第二支把长度设为 16，宽度按默认比例变为 12。第三支保留原长，把宽度改为长度的 1.2 倍。
第四支的长和宽都是第一支的两倍。

```hxs
draw rect([0, 0],[300, 160], fill="bg");
draw line([150, 132],[282, 132], arrow=tip("Stealth"), stroke="accent", width=2);
draw line([150, 100],[282, 100], arrow=tip("Stealth", length=16), stroke="accent", width=2);
draw line([150, 68],[282, 68], arrow=tip("Stealth", width_ratio=1.2), stroke="accent", width=2);
draw line([150, 36],[282, 36], arrow=tip("Stealth", scale=2), stroke="accent", width=2);
```

<!-- fig sizes -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -160 300 160" width="300" height="160">
<rect x="0" y="-160" width="300" height="160" rx="0" fill="#04060a"/>
<path d="M 150 -132 L 279.33 -132" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 282 -132 L 266.67 -137.75 L 271.65 -132 L 266.67 -126.25 Z" fill="#73d9ff"/>
<path d="M 150 -100 L 279.33 -100" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 282 -100 L 266 -106 L 271.2 -100 L 266 -94 Z" fill="#73d9ff"/>
<path d="M 150 -68 L 280.33 -68" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 282 -68 L 266.67 -77.2 L 271.65 -68 L 266.67 -58.8 Z" fill="#73d9ff"/>
<path d="M 150 -36 L 279.33 -36" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 282 -36 L 251.35 -47.49 L 261.31 -36 L 251.35 -24.51 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

## 描边如何裁短

先确定箭头轮廓的位置，再确定描边终止的位置。带笔宽的倒钩和横杠要为尖端前伸的笔画留出距离。
实心三角形把描边退到轮廓足以盖住线宽处。空心箭头还要避免描边穿过空白部分。
各形状的回退量见[箭头轮廓与线端的计算](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md#箭头轮廓与线端)。

对长度为正的路径，每端最多裁去该端可用长度的 99.9%，两端之和不能超过路径全长，超出时报错。
折线可逐段向内裁，可用长度是全长。沿曲线裁短时，取端点所在段的弧长。显式用 `mode="quick"` 沿切线退回时，取全长。
折线沿切线退回时，取该端第一段非零直段的方向。退过相邻顶点后，箭头仍沿原切线朝外。

两点间的 `wave=[振幅,波长]` 默认沿弦裁短，箭头前的描边收拢到弦上。两端沿弦退回的距离之和须小于弦长。
加大振幅只会增加弧长。弦长不够时，可以缩短箭头或拉开两个端点。
`on_path` 和 `mark` 的位置仍按裁短前的波形计算，见 [Petri 网](https://github.com/wang-q/helixlang/blob/main/docs/tutorials/02-a-petri-net.md#围住两组节点连接两个背景框)。

下图三条虚线的终点横坐标都是 210。第一支 `Stealth` 用实心填充，描边裁到约 207.33。
第二支只描轮廓，描边裁到约 200.48。第三支把空心箭头加长到 24，描边进一步裁到约 194.62。

```hxs
draw rect([0, 0],[240, 150], fill="bg");
draw line([30, 112],[210, 112], dash=[4,3], arrow=tip("Stealth"), stroke="warm", width=2);
draw line([30, 76],[210, 76], dash=[4,3], arrow=tip("Stealth", fill="none"), stroke="warm", width=2);
draw line([30, 40],[210, 40], dash=[4,3], arrow=tip("Stealth", fill="none", length=24), stroke="warm",
    width=2);
```

<!-- fig open-line -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -150 240 150" width="240" height="150">
<rect x="0" y="-150" width="240" height="150" rx="0" fill="#04060a"/>
<path d="M 30 -112 L 207.33 -112" fill="none" stroke="#ffb861" stroke-width="2" stroke-dasharray="4 3" stroke-miterlimit="10"/>
<path d="M 210 -112 L 194.67 -117.75 L 199.65 -112 L 194.67 -106.25 Z" fill="#ffb861"/>
<path d="M 30 -76 L 200.48 -76" fill="none" stroke="#ffb861" stroke-width="2" stroke-dasharray="4 3" stroke-miterlimit="10"/>
<path d="M 210 -76 L 194.67 -81.75 L 199.65 -76 L 194.67 -70.25 Z" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30 -40 L 194.62 -40" fill="none" stroke="#ffb861" stroke-width="2" stroke-dasharray="4 3" stroke-miterlimit="10"/>
<path d="M 210 -40 L 186 -49 L 193.8 -40 L 186 -31 Z" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 笔色与填充

箭头的笔色优先取 `tip` 的 `stroke`，省略时沿用路径描边色。若路径设了 `stroke="none"`，
箭头笔色默认取调色板的 `text`，见[只画箭头](#只画箭头)。
`tip` 的 `stroke` 和 `fill` 接受[颜色表达式](painting.md)。路径的 `opacity` 乘到箭头的笔色和填充色上。
例如箭头设 `fill=alpha("accent",0.6)`，路径设 `opacity=0.5`，箭头填充的不透明度为 0.3。

可填充的箭头默认用笔色填充，等同于 `fill="stroke"`。`fill="none"` 只留轮廓。
`fill="path"` 取路径的纯色填充、淡出底色或图案用色。路径未填充时取箭头笔色，多色渐变和球面渐变报错。
`to`、`Bar`、`Bracket`、`Hooks`、`Implies` 和两种 `Rightarrow` 只描线，改颜色用 `stroke`。

两条折线都用 `accent` 描边、`warm` 填充。上方箭头取笔色，呈蓝色。
下方箭头写了 `fill="path"`，与三角形区域同为橙色。两支箭头都只填色，轮廓没有描边。

```hxs
draw rect([0, 0],[300, 190], fill="bg");
draw line([40, 140],[140, 180],[240, 140], stroke="accent", fill="warm", width=2,
    arrow=tip("Stealth", length=26, width_ratio=1.2));
draw line([40, 50],[140, 90],[240, 50], stroke="accent", fill="warm", width=2,
    arrow=tip("Stealth", length=26, width_ratio=1.2, fill="path"));
```

<!-- fig tip-fill -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -190 300 190" width="300" height="190">
<rect x="0" y="-190" width="300" height="190" rx="0" fill="#04060a"/>
<path d="M 40 -140 L 140 -180 L 238.45 -140.62" fill="#ffb861" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 240 -140 L 221.65 -164.14 L 223.71 -146.52 L 210.07 -135.17 Z" fill="#73d9ff"/>
<path d="M 40 -50 L 140 -90 L 238.45 -50.62" fill="#ffb861" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 240 -50 L 221.65 -74.14 L 223.71 -56.52 L 210.07 -45.17 Z" fill="#ffb861"/>
</svg>
<!-- /fig -->

## 同一端的多个箭头

`arrow` 可以接收非空的箭头规格数组。起点和终点分别按数组中的顺序从外向内排，第一支最靠近原端点。
每端最多放四支箭头，`at="both"` 在两端各占一支。`tip("Space", length=8, sep=0)` 留出 8 个逻辑像素，不画轮廓。

下图前两行分别在终点画两支、三支 `to`。第三行的 `Latex` 在最外侧，`Stealth` 在内侧。
第四行的 `Stealth` 在最外侧，横杠在内侧。描边可以[停在其中一支](#叠放与停靠)。

```hxs
draw rect([0, 0],[300, 160], fill="bg");
tip("to") as @barb;
draw line([150, 132],[282, 132], arrow=[@barb,@barb], stroke="accent", width=2);
draw line([150, 100],[282, 100], arrow=[@barb,@barb,@barb], stroke="accent", width=2);
draw line([150, 68],[282, 68], arrow=[tip("Latex"),tip("Stealth")], stroke="accent", width=2);
draw line([150, 36],[282, 36], arrow=[tip("Stealth"),tip("Bar")], stroke="accent", width=2);
```

<!-- fig stacked -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -160 300 160" width="300" height="160">
<rect x="0" y="-160" width="300" height="160" rx="0" fill="#04060a"/>
<path d="M 150 -132 L 280.31 -132" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 276.74 -136.76 C 277.03 -134.98  280.31 -132.3  281.2 -132 C 280.31 -131.7  277.03 -129.02  276.74 -127.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 269.02 -136.76 C 269.31 -134.98  272.59 -132.3  273.48 -132 C 272.59 -131.7  269.31 -129.02  269.02 -127.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 150 -100 L 280.31 -100" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 276.74 -104.76 C 277.03 -102.98  280.31 -100.3  281.2 -100 C 280.31 -99.7  277.03 -97.02  276.74 -95.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 269.02 -104.76 C 269.31 -102.98  272.59 -100.3  273.48 -100 C 272.59 -99.7  269.31 -97.02  269.02 -95.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 261.3 -104.76 C 261.59 -102.98  264.87 -100.3  265.76 -100 C 264.87 -99.7  261.59 -97.02  261.3 -95.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 150 -68 L 279.33 -68" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 266.67 -73.75 C 273.57 -71.56  277.4 -69.15  282 -68 C 277.4 -66.85  273.57 -64.44  266.67 -62.25 Z" fill="#73d9ff"/>
<path d="M 264.22 -68 L 248.89 -73.75 L 253.87 -68 L 248.89 -62.25 Z" fill="#73d9ff"/>
<path d="M 150 -36 L 279.33 -36" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 282 -36 L 266.67 -41.75 L 271.65 -36 L 266.67 -30.25 Z" fill="#73d9ff"/>
<path d="M 263.22 -43.16 L 263.22 -28.84" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 转向与半边

`reversed=true` 反转这一支箭头。沿箭头指向看，`harpoon=true` 只画左半边，
再给 `swap=true` 只画右半边。`slant` 使轮廓倾斜。`Hooks` 的 `arc` 指定每支钩的弧角。

图中第一支箭头朝左。第二、三支的完整宽度都设为 14，分别画出上半边和下半边。
第四支的 `slant=0.4` 使上方的后角比下方的后角更靠右。

```hxs
draw rect([0, 0],[240, 160], fill="bg");
draw line([30, 132],[210, 132], arrow=tip("Stealth", reversed=true), stroke="accent", width=2);
tip("Triangle", harpoon=true, width=14) as @half;
draw line([30, 100],[210, 100], arrow=@half, stroke="accent", width=2);
draw line([30, 68],[210, 68], arrow=@half | with(swap=true), stroke="accent", width=2);
draw line([30, 36],[210, 36], arrow=tip("Stealth", slant=0.4), stroke="accent", width=2);
```

<!-- fig turned -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -160 240 160" width="240" height="160">
<rect x="0" y="-160" width="240" height="160" rx="0" fill="#04060a"/>
<path d="M 30 -132 L 207.33 -132" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 210 -132 L 225.33 -137.75 L 220.35 -132 L 225.33 -126.25 Z" fill="#73d9ff"/>
<path d="M 30 -100 L 208.4 -100" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 210 -100 L 198.83 -107 L 198.83 -100 Z" fill="#73d9ff"/>
<path d="M 30 -68 L 208.4 -68" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 210 -68 L 198.83 -61 L 198.83 -68 Z" fill="#73d9ff"/>
<path d="M 30 -36 L 207.33 -36" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 210 -36 L 196.97 -41.75 L 199.65 -36 L 192.37 -30.25 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

## 曲线上的方向

每端分别决定怎样放置箭头、怎样裁短路径。默认让箭头轴沿端点切线，沿原曲线裁短。

下图左边的三次曲线从 `[16,24]` 到 `[104,24]`，最后一个控制点 `[104,130]` 在终点正上方。
右边的半圆从左向右沿顺时针方向绘制。两条路径的弦都水平，终点切线都竖直，箭头都朝下。

```hxs
draw rect([0, 0],[240, 150], fill="bg");
draw curve([16, 24],[16, 130],[104, 130],[104, 24], arrow=tip("Stealth"), stroke="text", width=2);
draw arc([176, 66], r=42, angle=[180,0], arrow=tip("Stealth"), stroke="accent", width=2);
```

<!-- fig on-curve -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -150 240 150" width="240" height="150">
<rect x="0" y="-150" width="240" height="150" rx="0" fill="#04060a"/>
<path d="M 16 -24 C 16 -129.1, 102.51 -129.99, 103.98 -26.69" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 104 -24.02 L 109.75 -39.34 L 104 -34.36 L 98.26 -39.35 Z" fill="#f2f7ff"/>
<path d="M 134 -66 A 42 42 0 0 1 217.92 -68.66" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 218 -66 L 223.75 -81.33 L 218 -76.35 L 212.25 -81.33 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

- `mode="flex"` 让整支箭头转向。设端点附近的有符号曲率为 `κ`，转角为 `κ × 视觉长度 × factor / 2` 弧度。
  视觉长度取长度减去内缩量，最小为零。两种 `Rightarrow` 的视觉长度为零，`"flex"` 不额外转动它们。
- `mode="flex_full"` 用箭头占用的全长代替视觉长度。两种转向方式都能给 `factor`，省略时取 1，
  取 0 时沿切线，允许超出 0 到 1 的范围。
- `mode="bend"` 按端点附近的曲率弯曲箭头轮廓。

同一端只要有一支指定 `"flex"`、`"flex_full"` 或 `"bend"`，该端其余按切线摆放的箭头都改用
`mode="flex", factor=1`，沿原曲线裁短。

```hxs
draw arc([0,0], r=36, angle=[0,90], arrow=tip("Stealth", length=16, mode="flex"));
draw arc([70,0], r=36, angle=[0,90], arrow=tip("Stealth", length=16, mode="bend"));
```

两条圆弧的半径都是 36，箭头长都是 16。左边的箭头整体转动，两翼仍是直边。
右边的箭头随圆弧弯曲，两翼也弯曲。

### 沿切线退回

显式写 `mode="quick"` 时沿切线移回端点，控制点留在原处。此时可以越过端点所在段。
圆弧的端点始终沿圆移动。

灰色曲线画出原路径。上方蓝色曲线指定了 `mode="quick"`，靠近终点时与灰色曲线分开。
下方沿原曲线裁短，蓝色描边覆盖了对应的灰色部分。

```hxs
draw rect([0, 0],[300, 200], fill="bg");
draw curve([28, 132],[128, 132],[128, 172],[228, 172], stroke="text_dim", width=6);
draw curve([28, 132],[128, 132],[128, 172],[228, 172], stroke="accent", width=6,
    arrow=tip("Stealth", length=48, fill="none", mode="quick"));
draw curve([28, 20],[128, 20],[128, 60],[228, 60], stroke="text_dim", width=6);
draw curve([28, 20],[128, 20],[128, 60],[228, 60], stroke="accent", width=6,
    arrow=tip("Stealth", length=48, fill="none"));
```

<!-- fig quick-cut -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -200 300 200" width="300" height="200">
<rect x="0" y="-200" width="300" height="200" rx="0" fill="#04060a"/>
<path d="M 28 -132 C 128 -132, 128 -172, 228 -172" fill="none" stroke="#808ca6" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 28 -132 C 128 -132, 128 -172, 198.07 -172" fill="none" stroke="#73d9ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 228 -172 L 180 -190 L 195.6 -172 L 180 -154 Z" fill="none" stroke="#73d9ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 28 -20 C 128 -20, 128 -60, 228 -60" fill="none" stroke="#808ca6" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 28 -20 C 116.89 -20, 126.77 -51.61, 198.11 -58.63" fill="none" stroke="#73d9ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 228 -59.77 L 180.4 -78.8 L 195.61 -60.47 L 179.62 -42.81 Z" fill="none" stroke="#73d9ff" stroke-width="6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 叠放与停靠

按[两端各自的次序](#同一端的多个箭头)从外向内排。每支箭头占用自身长度、轮廓前伸量和链尾的后伸部分，
再按这支箭头的 `sep` 留出到下一支的间距。除链尾外，默认间距约为 `0.87975pt + 0.3w`。

`stop` 选择描边停靠的位置，箭头的数目和位置保持不变。每端最多指定一次。
省略时描边伸到最外一支。`stop="tip"` 让描边停在指定的箭头内。
`stop="base"` 只用在最内一支，描边停在整组箭头的内侧，计入最后一支的 `sep`。

下图三行两端各有三支 `to`。第一行描边两端都伸到最外一支。第二行起点停在中间一支，
终点停在最内一支。第三行终点的三支箭头都在描边之外。

```hxs
draw rect([0, 0],[300, 132], fill="bg");
tip("to", at="start") as @start;
tip("to") as @end;
tip("to", at="both") as @both;
options(stroke="accent", width=2) as @pen;
draw line([40,104],[260,104], style=@pen, arrow=[@both, @both, @both]);
draw line([40,72],[260,72], style=@pen,
    arrow=[@start, @start | with(stop="tip"), @start,
           @end, @end, @end | with(stop="tip")]);
draw line([40,40],[260,40], style=@pen,
    arrow=[@both, @both, @start, @end | with(stop="base")]);
```

<!-- fig line-end -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -132 300 132" width="300" height="132">
<rect x="0" y="-132" width="300" height="132" rx="0" fill="#04060a"/>
<path d="M 41.69 -104 L 258.31 -104" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 254.74 -108.76 C 255.03 -106.98  258.31 -104.3  259.2 -104 C 258.31 -103.7  255.03 -101.02  254.74 -99.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 247.02 -108.76 C 247.31 -106.98  250.59 -104.3  251.48 -104 C 250.59 -103.7  247.31 -101.02  247.02 -99.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 239.3 -108.76 C 239.59 -106.98  242.87 -104.3  243.76 -104 C 242.87 -103.7  239.59 -101.02  239.3 -99.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 45.26 -99.24 C 44.97 -101.02  41.69 -103.7  40.8 -104 C 41.69 -104.3  44.97 -106.98  45.26 -108.76" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 52.98 -99.24 C 52.69 -101.02  49.41 -103.7  48.52 -104 C 49.41 -104.3  52.69 -106.98  52.98 -108.76" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 60.7 -99.24 C 60.41 -101.02  57.13 -103.7  56.24 -104 C 57.13 -104.3  60.41 -106.98  60.7 -108.76" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 49.41 -72 L 242.87 -72" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 254.74 -76.76 C 255.03 -74.98  258.31 -72.3  259.2 -72 C 258.31 -71.7  255.03 -69.02  254.74 -67.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 247.02 -76.76 C 247.31 -74.98  250.59 -72.3  251.48 -72 C 250.59 -71.7  247.31 -69.02  247.02 -67.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 239.3 -76.76 C 239.59 -74.98  242.87 -72.3  243.76 -72 C 242.87 -71.7  239.59 -69.02  239.3 -67.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 45.26 -67.24 C 44.97 -69.02  41.69 -71.7  40.8 -72 C 41.69 -72.3  44.97 -74.98  45.26 -76.76" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 52.98 -67.24 C 52.69 -69.02  49.41 -71.7  48.52 -72 C 49.41 -72.3  52.69 -74.98  52.98 -76.76" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 60.7 -67.24 C 60.41 -69.02  57.13 -71.7  56.24 -72 C 57.13 -72.3  60.41 -74.98  60.7 -76.76" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 41.69 -40 L 236.84 -40" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 254.74 -44.76 C 255.03 -42.98  258.31 -40.3  259.2 -40 C 258.31 -39.7  255.03 -37.02  254.74 -35.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 247.02 -44.76 C 247.31 -42.98  250.59 -40.3  251.48 -40 C 250.59 -39.7  247.31 -37.02  247.02 -35.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 239.3 -44.76 C 239.59 -42.98  242.87 -40.3  243.76 -40 C 242.87 -39.7  239.59 -37.02  239.3 -35.24" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 45.26 -35.24 C 44.97 -37.02  41.69 -39.7  40.8 -40 C 41.69 -40.3  44.97 -42.98  45.26 -44.76" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 52.98 -35.24 C 52.69 -37.02  49.41 -39.7  48.52 -40 C 49.41 -40.3  52.69 -42.98  52.98 -44.76" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 60.7 -35.24 C 60.41 -37.02  57.13 -39.7  56.24 -40 C 57.13 -40.3  60.41 -42.98  60.7 -44.76" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
<!-- /fig -->

### 在内侧箭头处停靠

```hxs
draw line([0,12],[120,12], arrow=[tip("Stealth"), tip("Stealth", stop="tip")]);
draw line([0,0],[120,0], width=4, arrow=[tip("Fast Round"), tip("Fast Round"), tip("Round Cap", stop="tip")]);
```

第一行把描边停在内侧的 `Stealth`，描边末端的横坐标约为 105.69。
第二行把描边停在 `Round Cap`，末端的横坐标为 108，外侧还排着两支 `Fast Round`。

### 停靠位置的计算

把直线的横坐标范围改为 0 到 100，线宽取 1。第三行在终点显式指定描边停在最外一支。

```hxs
tip("to", at="start") as @start;
tip("to") as @end;
tip("to", at="both") as @both;
draw line([0,60],[100,60], arrow=[@both, @both, @both]);
draw line([0,40],[100,40],
    arrow=[@start, @start | with(stop="tip"), @start,
           @end, @end, @end | with(stop="tip")]);
draw line([0,20],[100,20], arrow=[@start, @start, @start, @end | with(stop="tip")]);
draw line([0,0],[100,0], arrow=[@both, @both, @start, @end | with(stop="base")]);
```

- 第一行两端都停在最外一支，描边的横坐标范围约为 1.07 到 98.93。
- 第二行起点停在中间一支，终点停在最内一支，描边约从 6.96 到 87.14。
- 第三行终点只有一支箭头，`stop="tip"` 与默认位置相同，描边仍到 98.93。
- 第四行终点的 `stop="base"` 让描边停在三支箭头的内侧，只到 82.32。

## 链尾和双线箭头

### 链尾

```hxs
draw line([0, 24],[100, 24], width=10, cap="round", arrow=tip("Butt Cap"));
draw line([0, 0],[100, 0], width=10, arrow=[tip("Fast Round"), tip("Round Cap", stop="tip")]);
```

五种链尾默认都宽 `w`，间隔为零。`Butt Cap`、`Round Cap` 和 `Triangle Cap` 的主体长 `0.5w`，
后面另留链尾宽度的 0.75 倍以覆盖端帽。`Fast Round` 和 `Fast Triangle` 长 `w`，后沿内缩 `0.5w`。
第一条直线左端保留圆端帽，右端由 `Butt Cap` 收平。第二条直线在圆头外还接一支 `Fast Round`。

图中前三行分别用平头、半椭圆和三角形覆盖右端的端帽。
后两行把 `stop="tip"` 写在最内一支，描边停在这一支，外侧再接两个圆头或两个三角形。

```hxs
draw rect([0, 0],[300, 210], fill="bg");
draw text([14, 193],"Butt Cap", anchor="west", color="text_dim");
draw line([120, 192],[250, 192], width=10, cap="round", arrow=tip("Butt Cap"), stroke="accent");
draw text([14, 158],"Round Cap", anchor="west", color="text_dim");
draw line([120, 157],[250, 157], width=10, arrow=tip("Round Cap"), stroke="accent");
draw text([14, 123],"Triangle Cap", anchor="west", color="text_dim");
draw line([120, 122],[250, 122], width=10, arrow=tip("Triangle Cap"), stroke="accent");
draw text([14, 88],"Fast Round", anchor="west", color="text_dim");
tip("Fast Round") as @round;
draw line([120, 87],[250, 87], width=10, stroke="accent",
    arrow=[@round, @round, tip("Round Cap", stop="tip")]);
draw text([14, 53],"Fast Triangle", anchor="west", color="text_dim");
tip("Fast Triangle") as @triangle;
draw line([120, 52],[250, 52], width=10, stroke="accent",
    arrow=[@triangle, @triangle, tip("Triangle Cap", stop="tip")]);
```

<!-- fig caps -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -210 300 210" width="300" height="210">
<rect x="0" y="-210" width="300" height="210" rx="0" fill="#04060a"/>
<text x="14" y="-188.2" textLength="46.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Butt Cap</text>
<path d="M 120 -192 L 240 -192" fill="none" stroke="#73d9ff" stroke-width="10" stroke-linecap="round" stroke-miterlimit="10"/>
<path d="M 237.5 -197 L 250 -197 L 250 -187 L 237.5 -187 Z" fill="#73d9ff"/>
<text x="14" y="-153.2" textLength="58.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Round Cap</text>
<path d="M 120 -157 L 240 -157" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 237.5 -162 L 245 -162 C 247.76 -162  250 -159.76  250 -157 C 250 -154.24  247.76 -152  245 -152 L 237.5 -152 Z" fill="#73d9ff"/>
<text x="14" y="-118.2" textLength="66.65" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Triangle Cap</text>
<path d="M 120 -122 L 240 -122" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 237.5 -127 L 245 -127 L 250 -122 L 245 -117 L 237.5 -117 Z" fill="#73d9ff"/>
<text x="14" y="-83.2" textLength="59.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Fast Round</text>
<path d="M 120 -87 L 220 -87" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 240 -92 L 245 -92 C 247.76 -92  250 -89.76  250 -87 C 250 -84.24  247.76 -82  245 -82 L 240 -82 C 242.76 -82  245 -84.24  245 -87 C 245 -89.76  242.76 -92  240 -92 Z" fill="#73d9ff"/>
<path d="M 230 -92 L 235 -92 C 237.76 -92  240 -89.76  240 -87 C 240 -84.24  237.76 -82  235 -82 L 230 -82 C 232.76 -82  235 -84.24  235 -87 C 235 -89.76  232.76 -92  230 -92 Z" fill="#73d9ff"/>
<path d="M 217.5 -92 L 225 -92 C 227.76 -92  230 -89.76  230 -87 C 230 -84.24  227.76 -82  225 -82 L 217.5 -82 Z" fill="#73d9ff"/>
<text x="14" y="-48.2" textLength="67.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Fast Triangle</text>
<path d="M 120 -52 L 220 -52" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 240 -57 L 245 -57 L 250 -52 L 245 -47 L 240 -47 L 245 -52 Z" fill="#73d9ff"/>
<path d="M 230 -57 L 235 -57 L 240 -52 L 235 -47 L 230 -47 L 235 -52 Z" fill="#73d9ff"/>
<path d="M 217.5 -57 L 225 -57 L 230 -52 L 225 -47 L 217.5 -47 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

### 双线箭头

```hxs
draw line([0, 0],[100, 0], width="thin", double="bg", centers=4.09, arrow=tip("Implies"));
```

`Implies` 用两段三次曲线连接双线的两条描边。设芯宽为 `c`，单线取 `c = 0`。令 `a = (W + c) / 4`、`b = (W − c) / 2`。
箭头长 `1.34a`、宽 `5.3a`，笔宽为 `w`。描边从终点退回 `2.06a + 0.5b`，两条曲线的交点比描边末端向前 `2.06a`。
改变长度时，回退量按长度同比例改变。

```hxs
draw line([0,0],[100,0], width=2, double="bg", centers=6, arrow=tip("Implies"));
```

两条边线各宽 2，中心距为 6，芯宽为 4，外线宽为 8。代入 `a = 3`、`b = 2`，
描边末端的横坐标为 `100 − 2.06 × 3 − 0.5 × 2 = 92.82`，两段曲线交于 `[99,0]`。

下图两条双线的中心距 `centers` 都约为线宽的 4.85 倍。第二行把线宽从 `"thin"` 改为 `"very-thick"`，
中心距从 4.09 增到 12.28，箭头也按比例增大。要让双线与等号的两横对齐，可把 `0.45ex` 换算成逻辑像素。
例如内置正文字号为 21 时，写 `centers=5.13`，见[双线箭头的计算](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md#双线箭头与等号)。

```hxs
draw rect([0, 0],[300, 104], fill="bg");
draw text([14, 84],"thin", anchor="west", color="text_dim");
draw line([80, 80],[232, 80], width="thin", double="bg", centers=4.09, arrow=tip("Implies"),
    stroke="accent");
draw text([14, 38],"very thick", anchor="west", color="text_dim");
draw line([80, 34],[232, 34], width="very-thick", double="bg", centers=12.28,
    arrow=tip("Implies"), stroke="accent");
```

<!-- fig implies -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -104 300 104" width="300" height="104">
<rect x="0" y="-104" width="300" height="104" rx="0" fill="#04060a"/>
<text x="14" y="-79.2" textLength="20.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">thin</text>
<path d="M 80 -80 L 227.37 -80" fill="none" stroke="#73d9ff" stroke-width="4.93" stroke-miterlimit="10"/>
<path d="M 80 -80 L 227.37 -80" fill="none" stroke="#04060a" stroke-width="3.25" stroke-miterlimit="10"/>
<path d="M 224.63 -85.42 C 225.95 -82.56  229.53 -80.1  231.58 -80 C 229.53 -79.9  225.95 -77.44  224.63 -74.58" fill="none" stroke="#73d9ff" stroke-width="0.84" stroke-linecap="round" stroke-linejoin="round"/>
<text x="14" y="-33.2" textLength="49.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">very thick</text>
<path d="M 80 -34 L 218.09 -34" fill="none" stroke="#73d9ff" stroke-width="14.81" stroke-miterlimit="10"/>
<path d="M 80 -34 L 218.09 -34" fill="none" stroke="#04060a" stroke-width="9.75" stroke-miterlimit="10"/>
<path d="M 209.86 -50.27 C 213.85 -41.67  224.59 -34.31  230.73 -34 C 224.59 -33.69  213.85 -26.33  209.86 -17.73" fill="none" stroke="#73d9ff" stroke-width="2.53" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
<!-- /fig -->

## 只画箭头

`stroke="none"` 隐藏路径描边，仍按路径的端点和方向绘制箭头。
下图两段弯边的终点都在横坐标 240 处。上方的空心 `Latex` 沿用蓝色描边。
下方只画箭头，笔色取 `text`，笔宽取默认值 1。给 `tip` 加上 `stroke="accent"` 可以让两支箭头同色。

```hxs
draw rect([0, 0],[300, 170], fill="bg");
tip("Latex", fill="none", length=24, mode="bend") as @head;
draw bend([40, 120],[240, 120], angle=30, stroke="accent", width=2, arrow=@head);
draw bend([40, 50],[240, 50], angle=30, stroke="none", arrow=@head);
```

<!-- fig tips-only -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -170 300 170" width="300" height="170">
<rect x="0" y="-170" width="300" height="170" rx="0" fill="#04060a"/>
<path d="M 40 -120 C 100.98 -155.21, 159.19 -158.75, 219.61 -130.64" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 222.47 -139.23 L 225.51 -136.37 L 228.14 -133.64 L 230.43 -131.04 L 232.49 -128.58 L 234.39 -126.25 L 236.22 -124.04 L 238.05 -121.94 L 239.97 -119.94 L 237.29 -120.62 L 234.57 -121.1 L 231.77 -121.44 L 228.85 -121.7 L 225.75 -121.93 L 222.43 -122.17 L 218.84 -122.48 L 214.94 -122.88 L 215.88 -124.92 L 216.82 -126.97 L 217.76 -129.01 L 218.7 -131.06 L 219.64 -133.1 L 220.59 -135.14 L 221.53 -137.19 L 222.47 -139.23" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 40 -50 C 100.83 -85.12, 158.9 -88.74, 219.16 -60.85" fill="none"/>
<path d="M 222.47 -69.23 L 225.51 -66.37 L 228.14 -63.64 L 230.44 -61.04 L 232.49 -58.58 L 234.39 -56.24 L 236.22 -54.03 L 238.05 -51.93 L 239.96 -49.94 L 237.29 -50.61 L 234.57 -51.09 L 231.77 -51.44 L 228.84 -51.7 L 225.74 -51.93 L 222.43 -52.17 L 218.84 -52.48 L 214.94 -52.88 L 215.88 -54.92 L 216.82 -56.97 L 217.76 -59.01 L 218.7 -61.06 L 219.64 -63.1 L 220.59 -65.14 L 221.53 -67.19 L 222.47 -69.23" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 路径上的记号

`mark("circle", at=0.5)` 表示在弧长中点放一枚圆形记号。把规格传给路径的 `mark` 参数。
形状、尺寸和其他选项见[记号参数](HELIXLANG.md#路径上的记号)。

```hxs
draw line([0,0],[80,0], arrow="end", mark=mark("circle", at=0.5));
```

记号画在路径上方，轮廓计入画框。放置时先取得有方向、长度为正的路径。
如有[路径装饰](HELIXLANG.md#按弧长重复图案)，先生成装饰后的路径。按裁短前的弧长测量，所以圆心在 `[40,0]`，
即使终点的箭头使描边缩短，圆心也不动。

- 每个记号的局部横轴沿路径切向，纵轴朝左。`anchor="center"` 把中心放在指定位置，
  `"tip"` 和 `"base"` 分别对齐前端和后端。`reversed=true` 改变前进方向，`flip=true` 沿局部横轴镜像。
- `bar` 和 `to` 默认只描边，其余形状默认只填充。默认颜色取路径描边色，路径没有描边时取 `text`。
  `line_width` 指定笔宽，也给实心形状增加描边。`stroke="none"` 关闭描边。
  路径的 `opacity` 同时乘到记号的描边色和填充色上。例如 `fill=alpha("warm",0.6)`
  的记号放在 `opacity=0.5` 的路径上，填充不透明度为 0.3。
- 路径有多条子路径时，`at` 在每条正长度子路径上量一次，跳过零长子路径。
  `distance` 和裁短都要求只有一条子路径。

### 在多个位置放置记号

`mark` 可以接收数组。下例用 `map` 生成三道短杠，在横坐标 25、50、75 处各放一道。

```hxs
mark("bar", at=0.5, width=12, stroke="accent") as @tick;
[0.25,0.5,0.75] | map(t => @tick | with(at=@t)) as @ticks;
draw line([0,0],[100,0], mark=@ticks);
```

每次 `with` 都返回一枚新记号。`@tick:at` 仍为 0.5。各记号按数组次序叠放，位置相同时后面的覆盖前面的。
路径上的 `with(mark=@ticks)` 替换整组记号，`with(mark=[])` 清空记号。
[路径图例](paths.md#路径上的记号)中，圆、短杠和 `Stealth` 共用一条路径。

### 裁到记号内侧

```hxs
mark("circle", distance=80, shorten="end") as @stop;
draw line([0,0],[100,0], name="s", mark=@stop);
draw on_path("s",1) | circle(2, fill="accent");
```

记号中心位于横坐标 80，直径为 8。`shorten="end"` 将描边裁到横坐标 76。
`on_path` 仍取得原终点 `[100,0]`，最后一行在该处画出浅蓝色的圆。

以记号沿路径方向的中心位置和半长计算裁短距离。`shorten="start"` 保留中心加半长之后的部分，
`shorten="end"` 保留中心减半长之前的部分。空心记号也按这个范围裁短。
一枚记号只能裁一端，每端只能由一枚记号裁短，裁后必须仍有路径可画。
闭合路径和启用箭头的路径不能用记号裁短。省略 `shorten` 或写 `shorten="none"` 可以保留箭头。

## 箭头的轮廓与定位

[箭头样式](HELIXLANG.md#箭头样式)确定两端的 `ir::Heads`，每支 `ir::Tip` 记录形状、尺寸、线宽、颜色与放置方式。
`geom::head_len` 和 `geom::ARROW_HEAD_HALF` 只给[默认三角形](#默认箭头与具名箭头)的比例。
`TipFill::Path` 保留取用路径填充色的要求，写出时按[笔色与填充](#笔色与填充)求色。

[`tips::outline`](https://github.com/wang-q/helixlang/blob/main/src/path/tips.rs) 在局部坐标系内给出轮廓，原点在箭头前端，横轴指向路径外，纵轴朝左。
[`Tip::lead`](https://github.com/wang-q/helixlang/blob/main/src/ir/tips.rs) 量出笔画在轮廓顶点前伸出的距离，`Tip::shorten` 给出描边从原端点退回的总距离。
每端只裁一次，再按[叠放与停靠](#叠放与停靠)和[曲线上的方向](#曲线上的方向)放置各支箭头。
SVG、PDF 与 PNG 复用 `tips::seats` 和 `tips::placed` 得到的几何数据。

## 核对方法

[箭头规格](https://github.com/wang-q/helixlang/blob/main/tests/tip_values.rs)核对表达式、复制、叠放和线宽变化。
[箭头样式](https://github.com/wang-q/helixlang/blob/main/tests/tips.rs)和[两种描线箭头](https://github.com/wang-q/helixlang/blob/main/tests/right_arrows.rs)核对尺寸、用色与停靠位置。
[可见性](https://github.com/wang-q/helixlang/blob/main/tests/tips_when.rs)和[曲线上的箭头](https://github.com/wang-q/helixlang/blob/main/tests/bending.rs)核对零长路径、方向和裁短。
[记号规格](https://github.com/wang-q/helixlang/blob/main/tests/mark_values.rs)核对绑定、数组、样式覆盖与参数诊断。
[记号几何](https://github.com/wang-q/helixlang/blob/main/tests/marks.rs)核对锚点、绝对距离与子路径。

[文档测试](https://github.com/wang-q/helixlang/blob/main/tests/parse.rs)运行本页图稿，核对宽度和端点。[插图测试](https://github.com/wang-q/helixlang/blob/main/tests/topics.rs)逐字节核对代码下方的 SVG。
图例的[预览](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/figures.md#预览与导出)和[更新](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/figures.md#更新页面和画廊)与其他分册相同。与 TikZ 手册第 16 章的对照见[箭头与链尾](https://github.com/wang-q/helixlang/blob/main/docs/design/12-pgf-check.md#箭头与链尾)。

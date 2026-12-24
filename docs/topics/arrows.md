# 箭头

一条开路径的两端各可以挂一串尖。尖是一个形加几个尺寸；`arrow` 收的是 TikZ 那段箭头样式，
两段之间有一个 `-`，左边管起点、右边管终点。这一页对着手册第 16 章 Arrows（190–222 页）看，
按小节顺序收语言里有的那部分：十支形、两支画出来的箭头、哪一端、尺寸、尖把线停住、
实心的尖填什么色、叠起来、转向与半边、曲线上的尖、写了 `quick` 的线、线停在哪一支、链尾、
等号的尖、只有尖。
样式文本的语法在 [`../HELIXLANG.md`](../HELIXLANG.md) §2.3「箭头样式」。

每张 SVG 图都由它上面的那段代码生成，`tests/topics.rs` 核对两者是否一致。规则见
[`README.md`](README.md)。

## 十支形

一段样式里写的是尖的名字。名字后面可以跟方括号里的选项，尖与尖之间用空格分开。下面九行
自上而下是 `to`、`Stealth`、`Latex`、`Triangle`、`Kite`、`Bar`、`Circle`、`Bracket`、`Hooks`；
第十支 `_` 什么都不画，只留它那一份间隔，见「叠起来」。

```hxs
draw rect([0, 0],[300, 240]) | fill("bg");
draw text([14, 219],"to") | anchor("west") | color("text_dim");
draw line([120, 218],[282, 218]) | arrow("-to") | stroke("accent");
draw text([14, 195],"Stealth") | anchor("west") | color("text_dim");
draw line([120, 194],[282, 194]) | arrow("-Stealth") | stroke("accent");
draw text([14, 171],"Latex") | anchor("west") | color("text_dim");
draw line([120, 170],[282, 170]) | arrow("-Latex") | stroke("accent");
draw text([14, 147],"Triangle") | anchor("west") | color("text_dim");
draw line([120, 146],[282, 146]) | arrow("-Triangle") | stroke("accent");
draw text([14, 123],"Kite") | anchor("west") | color("text_dim");
draw line([120, 122],[282, 122]) | arrow("-Kite") | stroke("accent");
draw text([14, 99],"Bar") | anchor("west") | color("text_dim");
draw line([120, 98],[282, 98]) | arrow("-Bar") | stroke("accent");
draw text([14, 75],"Circle") | anchor("west") | color("text_dim");
draw line([120, 74],[282, 74]) | arrow("-Circle") | stroke("accent");
draw text([14, 51],"Bracket") | anchor("west") | color("text_dim");
draw line([120, 50],[282, 50]) | arrow("-Bracket") | stroke("accent");
draw text([14, 27],"Hooks") | anchor("west") | color("text_dim");
draw line([120, 26],[282, 26]) | arrow("-Hooks") | stroke("accent");
```

<!-- fig ten-kinds -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -240 300 240" width="300" height="240">
<rect x="0" y="-240" width="300" height="240" rx="0" fill="#04060a"/>
<text x="14" y="-214.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">to</text>
<path d="M 120 -218 L 280.93 -218" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 278.26 -221.56 C 278.48 -220.23  280.93 -218.22  281.6 -218 C 280.93 -217.78  278.48 -215.77  278.26 -214.44" fill="none" stroke="#73d9ff" stroke-width="0.8" stroke-linecap="round" stroke-linejoin="round"/>
<text x="14" y="-190.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Stealth</text>
<path d="M 120 -194 L 280.67 -194" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 282 -194 L 271.17 -198.06 L 274.69 -194 L 271.17 -189.94 Z" fill="#73d9ff"/>
<text x="14" y="-166.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Latex</text>
<path d="M 120 -170 L 280.67 -170" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 271.17 -174.06 C 276.05 -172.52  278.75 -170.81  282 -170 C 278.75 -169.19  276.05 -167.48  271.17 -165.94 Z" fill="#73d9ff"/>
<text x="14" y="-142.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Triangle</text>
<path d="M 120 -146 L 281.13 -146" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 282 -146 L 273.95 -150.65 L 273.95 -141.35 Z" fill="#73d9ff"/>
<text x="14" y="-118.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Kite</text>
<path d="M 120 -122 L 280 -122" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 282 -122 L 272.26 -125.25 L 269.01 -122 L 272.26 -118.75 Z" fill="#73d9ff"/>
<text x="14" y="-94.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Bar</text>
<path d="M 120 -98 L 281.25 -98" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 281.5 -103.16 L 281.5 -92.84" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="14" y="-70.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Circle</text>
<path d="M 120 -74 L 281 -74" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 282 -74 C 282 -76.28  280.16 -78.12  277.88 -78.12 C 275.61 -78.12  273.76 -76.28  273.76 -74 C 273.76 -71.72  275.61 -69.88  277.88 -69.88 C 280.16 -69.88  282 -71.72  282 -74 Z" fill="#73d9ff"/>
<text x="14" y="-46.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Bracket</text>
<path d="M 120 -50 L 281.25 -50" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 281.5 -55.16 L 278.92 -55.16 M 278.92 -44.84 L 281.5 -44.84 M 281.5 -55.16 L 281.5 -44.84" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="14" y="-22.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Hooks</text>
<path d="M 120 -26 L 279.42 -26" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 279.17 -30.66 C 280.46 -30.66  281.5 -29.62  281.5 -28.33 C 281.5 -27.04  280.46 -26  279.17 -26 C 280.46 -26  281.5 -24.96  281.5 -23.67 C 281.5 -22.38  280.46 -21.34  279.17 -21.34" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

`>` 与 `|` 是 `to` 与 `Bar` 的单字符写法，`o` 是 `Circle` 的；`<` 也是 `to`，尖的坐标系
本来就朝路外，所以同一支形在起点读出来就朝后，写在止段是倒过来的那一支。`To` 在装了
`arrows.meta` 的 TikZ 里是 `Computer Modern Rightarrow` 的简写，这里照办；小写的 `latex` 与
`stealth` 也收，画的是同一支。`Straight Barb` 与库里另外几支这里没有画，写它们会报不认识。
名字里的空格照写。

第十一支 `Implies` 的尺寸不在这张表里：它从坐下那一笔的两次描边量，见「等号的尖」。

## 两支画出来的箭头

`Computer Modern Rightarrow` 与 `Classical TikZ Rightarrow` 不是一块面，是两条三次曲线用一笔
自己的线描出来的：从一个后角起笔，到端点合成尖，再回到另一个后角。两支的骨架一样，差别在两段
的控制点：前两行里旧的那支贴着线走一段才张开翼，新的那支一离开线就张开。

```hxs
draw rect([0, 0],[320, 290]) | fill("bg");
draw text([14, 265],"Classical") | anchor("west") | color("text_dim");
draw line([132, 264],[268, 264]) | width(6) | arrow("-{Classical TikZ Rightarrow}") | stroke("accent");
draw text([14, 220],"Computer Modern") | anchor("west") | color("text_dim");
draw line([132, 219],[268, 219]) | width(6) | arrow("-{Computer Modern Rightarrow}") | stroke("accent");
draw text([14, 155],"a thick line") | anchor("west") | color("text_dim");
draw line([132, 154],[268, 154]) | width(10) | arrow("-{Computer Modern Rightarrow}")
    | stroke("accent");
draw text([14, 75],"sharp") | anchor("west") | color("text_dim");
draw line([132, 74],[268, 74]) | width(10) | arrow("-{Computer Modern Rightarrow[sharp]}")
    | stroke("accent");
```

<!-- fig two-paint -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -290 320 290" width="320" height="290">
<rect x="0" y="-290" width="320" height="290" rx="0" fill="#04060a"/>
<text x="14" y="-260.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Classical</text>
<path d="M 132 -264 L 262.72 -264" fill="none" stroke="#73d9ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 256.64 -274.84 C 257.23 -270.77  263.81 -264.68  265.6 -264 C 263.81 -263.32  257.23 -257.23  256.64 -253.16" fill="none" stroke="#73d9ff" stroke-width="4.8" stroke-linecap="round" stroke-linejoin="round"/>
<text x="14" y="-215.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Computer Modern</text>
<path d="M 132 -219 L 262 -219" fill="none" stroke="#73d9ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 254.43 -233.38 C 256.36 -224.75  260.66 -220.68  265 -219 C 260.66 -217.32  256.36 -213.25  254.43 -204.62" fill="none" stroke="#73d9ff" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>
<text x="14" y="-150.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">a thick line</text>
<path d="M 132 -154 L 258 -154" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 247.63 -175.6 C 250.43 -162.64  256.69 -156.52  263 -154 C 256.69 -151.48  250.43 -145.36  247.63 -132.4" fill="none" stroke="#73d9ff" stroke-width="10" stroke-linecap="round" stroke-linejoin="round"/>
<text x="14" y="-70.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">sharp</text>
<path d="M 132 -74 L 249.53 -74" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 239.15 -95.6 C 241.96 -82.64  248.22 -76.52  254.53 -74 C 248.22 -71.48  241.96 -65.36  239.15 -52.4" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两支的尺寸全从线宽来，数目见 [`../HELIXLANG.md`](../HELIXLANG.md) §2.3「两支画出来的箭头」。
这里只看宽度：它按库里那个 `length` 折算，两端各含半个笔宽，写下的 `length=` 也照这个数算，
所以后写 `length=` 会把宽度一起改，只有写下的 `width=` 拦得住。第三行把线加粗
到 10，笔也跟着到 10，翼的墨压到线的两边；与第二行比，整支的长与宽都跟着线宽一起长，只有笔
占线宽的比例不变。

末一行写了 `sharp`：两端变平头，折角换成斜接，末段那一对控制点给出一个尖，伸出写下的端点之外。
换成 `round` 与 `line join=round` 就缩回圆头，第二行那支就是圆折角。单独设置时，`line cap=` 收 `butt` / `round`，`line join=` 收 `miter` / `round`。

这两支天生是空心的，`open` 与 `fill=` 没有可改的地方；要换颜色，用 `color=` 或一个裸的颜色名
（§2.3「箭头样式」的选项表）。弯的路径上它们不转：库把视觉端点记在尖端上，`flex` 没有弦可量，
写与不写是同一张画，手册第 205 页那一例的正文也这么说。

## 哪一端

`-` 左边那段管起点，右边那段管终点；只写一段时，那一段管哪一端由 `-` 在哪边决定，空的那一边
没有尖。四个词是同一件事的简写，用的却是默认那一支头：`arrow("end")` 是终点一支三角，
`arrow("start")` 只挂起点，`arrow("both")` 两端都挂，`arrow("none")` 两端都不挂。写成样式时，`>` 画的
另一支形（两支弧线合成的倒钩 `to`），与 `end` 的那支不是同一支。

下面四行自上而下是 `->`、`-Stealth`、`Stealth-` 与 `Stealth-Latex`。

```hxs
draw rect([0, 0],[240, 140]) | fill("bg");
draw line([30, 108],[210, 108]) | arrow("->") | stroke("text") | width(2);
draw line([30, 76],[210, 76]) | arrow("-Stealth") | stroke("text") | width(2);
draw line([30, 44],[210, 44]) | arrow("Stealth-") | stroke("text") | width(2);
draw line([30, 12],[210, 12]) | arrow("Stealth-Latex") | stroke("text") | width(2);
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

两端各写一支时互不相干：两支尖都朝路外，起点那支朝身后、终点那支朝前。`reversed` 翻的是
这一端自己的轴，所以同一个键在起点与终点画出的朝向相反。

## 尺寸

每支形有一套默认尺寸：沿轴多长、横向多宽、后沿往回收多少。`length=` 改长度，宽按这支自己的
`width'` 跟着走；`width=` 是一个宽度，一个数是像素，它拦得住 `length=`。`width'=` 把宽写成
长度的几倍，`inset'=` 管后沿，也是长度的几倍。`scale=` 在其它选项都算完之后乘上去，线宽不乘。
`line width=` 按路径线宽与双线外宽量尖自己的笔宽；`line width'=` 还可以按尖长量，二者都不随 `scale=` 缩放。

下面四行自上而下是默认的一支、`Stealth[length=16]`、`Stealth[width'=0 1.2]` 与
`Stealth[scale=2]`。

```hxs
draw rect([0, 0],[300, 160]) | fill("bg");
draw line([150, 132],[282, 132]) | arrow("-Stealth") | stroke("accent") | width(2);
draw line([150, 100],[282, 100]) | arrow("-{Stealth[length=16]}") | stroke("accent") | width(2);
draw line([150, 68],[282, 68]) | arrow("-{Stealth[width'=0 1.2]}") | stroke("accent") | width(2);
draw line([150, 36],[282, 36]) | arrow("-{Stealth[scale=2]}") | stroke("accent") | width(2);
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

一支尖的长度写 `length=0 3 .5` 这样三个数时，第二个是线宽的几倍、第三个是外线宽占多少；
双线（`double`）上才分得出差别。`angle=角度:长度` 一次给长与宽，`angle'=角度` 只改宽。

## 尖把线停住

画得出墨的尖都把线裁短，裁多少由尖自己定：`to` 停在它的点后面
`0.75t`（`t = 0.28pt + 0.3 × 线宽`），`Stealth` 一族停在凹口前面（凹口后头那一段斜接
也算在内），`Latex` 停在它的后沿，`Hooks` 停在两只弧相交那一点前面四分之一线宽。实心的尖
停在自己的轮廓刚好比线宽的那一处：侧边从点往后张开，线宽在那之后就被包住。不裁的话，方
的端头正落在尖的点上，那里轮廓宽为零，尖看着是平的。`to` 的墨比它的点往外多出半个笔
（`0.4` 个线宽），`Bar`、`Bracket`、`Hooks` 多出半个线宽，所以这几支的点落在端点里面，
墨的外沿落在端点上。几支叠在一起时，线穿到最外那一支，停在它后面；里头的尖是线穿过去的，
每一支都按它的长加上墨前沿那一段算。改这一处写 `.`，见「线停在哪一支」。

折线会逐段向内裁剪；沿曲线裁剪时，每一端只裁端点所在的曲线段，裁剪长度超过这段时编译会报错。`quick` 沿切线移动端点，可以越过端点段。两端合计超过整条路径时，编译会报错。

下面三行是虚线的 `Stealth`、`Stealth[open]` 与 `Stealth[open, length=24]`；线头停在哪儿，
断口看得出来。

```hxs
draw rect([0, 0],[240, 150]) | fill("bg");
draw line([30, 112],[210, 112]) | dash([4,3]) | arrow("-Stealth") | stroke("warm") | width(2);
draw line([30, 76],[210, 76]) | dash([4,3]) | arrow("-{Stealth[open]}") | stroke("warm") | width(2);
draw line([30, 40],[210, 40]) | dash([4,3]) | arrow("-{Stealth[open, length=24]}") | stroke("warm")
    | width(2);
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

裁的量沿端点处的切线量，所以曲线上的线头也停在切线方向上，不按弦。空心的尖没有自己的笔时
用这条线的线宽画，所以 `Stealth[open]` 的轮廓粗细跟着 `width` 走。

## 实心的尖填什么色

实心的尖先描一圈轮廓，再把轮廓填满；填的颜色有三处来源。不写 `fill=` 时是笔色，也就是这条
路径的 `stroke`；`open` 不填；`fill=pgffillcolor` 取路径自己的填充色。

下面两行是同一条路径，`stroke("accent") | fill("warm")`。上一行的尖没写 `fill=`，填的是笔色；下一
行写了 `fill=pgffillcolor`，尖里是路径的橙色，只剩描边那一圈蓝。两支尖都比默认宽
（`width'=0 1.2`），不然填的那一小块在这个尺寸下看不出来。

```hxs
draw rect([0, 0],[300, 190]) | fill("bg");
draw line([40, 140],[140, 180],[240, 140]) | stroke("accent") | fill("warm") | width(2)
    | arrow("-{Stealth[length=26, width'=0 1.2]}");
draw line([40, 50],[140, 90],[240, 50]) | stroke("accent") | fill("warm") | width(2)
    | arrow("-{Stealth[length=26, width'=0 1.2, fill=pgffillcolor]}");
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

路径自己没写 `fill` 时，`pgffillcolor` 退到笔色，与尖里不写 `fill=` 画出来一样。路径填的是渐变
时报错：一个尖只有一种颜色，渐变每一处都不同。

## 叠起来

一端最多四个尖。`->>` 是两个 `to`，尖与尖之间空 `sep`；写 `_` 的那一支自己不画，只把间隔
撑开。

```hxs
draw rect([0, 0],[300, 160]) | fill("bg");
draw line([150, 132],[282, 132]) | arrow("->>") | stroke("accent") | width(2);
draw line([150, 100],[282, 100]) | arrow("->>>") | stroke("accent") | width(2);
draw line([150, 68],[282, 68]) | arrow("-{Stealth[] Latex[]}") | stroke("accent") | width(2);
draw line([150, 36],[282, 36]) | arrow("-{Bar[] Stealth[]}") | stroke("accent") | width(2);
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

起止两段的次序是相反的：起那段第一个写的最靠外，止那段最后一个写的最靠外。所以
`Stealth-Latex` 与 `Latex-Stealth` 画出来一样，而 `-{Stealth[] Latex[]}` 与
`-{Latex[] Stealth[]}` 是两支不同的叠法：前者的 `Latex` 在外，后者的 `Latex` 在里。

## 转向与半边

`reversed` 把尖倒过来，两端各自翻各自的方向。`harpoon` 只留一半，`left` 是它的另一个写法，
`right` 是 `harpoon` 加 `swap`。`slant=` 把形往一边推，是斜体那个方向；`arc=` 改 `Hooks`
两只弧各自的张角。

下面四行自上而下是 `Stealth[reversed]`、`Triangle[harpoon]`、`Triangle[harpoon, swap]` 与
`Stealth[slant=0.4]`；半支的三角比整支窄，两行把 `width=` 写宽了一点。

```hxs
draw rect([0, 0],[240, 160]) | fill("bg");
draw line([30, 132],[210, 132]) | arrow("-{Stealth[reversed]}") | stroke("accent") | width(2);
draw line([30, 100],[210, 100]) | arrow("-{Triangle[harpoon, width=14]}") | stroke("accent") | width(2);
draw line([30, 68],[210, 68]) | arrow("-{Triangle[harpoon, swap, width=14]}") | stroke("accent")
    | width(2);
draw line([30, 36],[210, 36]) | arrow("-{Stealth[slant=0.4]}") | stroke("accent") | width(2);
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

圆弧有起点与终点，可以启用箭头。启用箭头时同一句写 `fill` 会报错，圆弧的填充边界由弧和两端之间的弦组成，收口后没有箭头端点。`arrow("none")` 只是关闭箭头，可与填充同写。填充弓形用 `arc(@p) | r(30) | from(0) | to(90) | fill("warm")`，填充扇形用 `wedge`。两个方向的扇形都按[跨度的绝对值](../HELIXLANG.md#101-跨度不足一圈arc--wedge)检查。

## 曲线上的尖

尖按端点处的切线摆，曲线的切线与弦不是一回事：一条从 `[16, 24]` 到 `[104, 24]` 的 `curve`，
两个控制点各在自己那一端的正上方，两端切线因此是竖直的，和弦差 90°，尖就竖直朝下；一段
半圆的两个端点同样竖直，弦也是水平的。

```hxs
draw rect([0, 0],[240, 150]) | fill("bg");
draw curve([16, 24],[16, 130],[104, 130],[104, 24]) | arrow("-Stealth") | stroke("text") | width(2);
draw arc([176, 66]) | r(42) | from(180) | to(0) | arrow("-Stealth") | stroke("accent") | width(2);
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

尖按端点切线摆这件事，TikZ 叫 `quick`，摆法上也是这里的默认。线从哪里停是另一件事：不写
`quick`，线沿曲线切，留下来的还是原来那条；写了才照 TikZ 的廉价做法。另两种摆法让尖跟着弯
走：`flex` 把尖转一个角，转到它的后沿落在曲线上；`bend` 不转尖，把整支轮廓贴着曲线弯过去。
一端里只要有一支写了 `flex` 或 `bend`，同端其它 `quick` 会按 `flex=1` 处理；起点与终点分别判断。

`flex` 转的角度是它后沿底下那段弧转过的一半。半径 120 的四分之一弧上配一支默认大小的尖，
只差六度，这就是上面那张图里两支尖看不出分别的原因。手册那几张图把尖写到 1cm，是为了让
这一点差别看得见。

`flex=` 与 `flex'=` 的系数不限制在 `0` 到 `1`；范围外按比例继续外推。

## 写了 `quick` 的线

`quick` 换掉的是线。端点沿切线退回去，两个控制点留在原处，尖端前那一段因此弯得更急，整条线
不再是原来那条。下面两行是同一条 `curve`，灰线是不挂尖的原样：上一行写了 `quick`，蓝线比
灰线早一步到顶，收住的那一截里灰线露在尖的开口中；下一行不写，线沿曲线切，蓝线与灰线一路
重合，开口里看不到灰。

```hxs
draw rect([0, 0],[300, 200]) | fill("bg");
draw curve([28, 132],[128, 132],[128, 172],[228, 172]) | stroke("text_dim") | width(6);
draw curve([28, 132],[128, 132],[128, 172],[228, 172]) | stroke("accent") | width(6)
    | arrow("-{Stealth[length=48,open,quick]}");
draw curve([28, 20],[128, 20],[128, 60],[228, 60]) | stroke("text_dim") | width(6);
draw curve([28, 20],[128, 20],[128, 60],[228, 60]) | stroke("accent") | width(6)
    | arrow("-{Stealth[length=48,open]}");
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

## 线停在哪一支

线默认穿到最外那一支，停在它的后沿，所以 `<<<` 的三支都被线穿过。`.` 指名线停在哪一支：
起那段看 `.` 后头第一支，止段看前头最后一支，两者都是靠路径内侧的那一支。写在外头的尖照画，
只是线不再经过它们。`.` 落在序列的内端（止段写 `.>>>`）时，线停在所有尖的后面，与不写一样。

下面三行是 `<<<->>>`、`<.<<->.>>` 与 `<<<-.>>>`：第二行起段停在中间那一支上，第三行止段停在
所有尖的后面。

```hxs
draw rect([0, 0],[300, 132]) | fill("bg");
draw line([40, 104],[260, 104]) | arrow("<<<->>>") | stroke("accent") | width(2);
draw line([40, 72],[260, 72]) | arrow("<.<<->.>>") | stroke("accent") | width(2);
draw line([40, 40],[260, 40]) | arrow("<<<-.>>>") | stroke("accent") | width(2);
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

## 链尾

链尾是厚度等于线宽的一类尖：`Butt Cap`、`Round Cap`、`Triangle Cap`，与两个"快速"版本
`Fast Round`、`Fast Triangle`。厚取这条路径的 `width`，长是半个线宽，`Fast` 两支再加半个
线宽的 `inset`。

`Butt Cap` 把平头盖在线的末端。线自己的端帽由 `cap` 给，取 `round` 时描边探出半个线宽；
`-Butt Cap` 把这一截盖掉，末端是平的。`Round Cap` 是一个半椭圆，`Triangle Cap` 是一个三角。

`Fast Round` 与 `Fast Triangle` 的后沿凹进 `inset`，写在别的链尾后面：`-{Round Cap[] . Fast
Round[] Fast Round[]}` 是一个圆头后面接两个圆凸，与该链尾相接（`sep` 是 0）。

图里五行自上而下是 `-Butt Cap`（线端取 `cap("round")`）、`-Round Cap`、`-Triangle Cap`，与
手册第 220 页那两条 `Fast` 链。

```hxs
draw rect([0, 0],[300, 210]) | fill("bg");
draw text([14, 193],"Butt Cap") | anchor("west") | color("text_dim");
draw line([120, 192],[250, 192]) | width(10) | cap("round") | arrow("-Butt Cap") | stroke("accent");
draw text([14, 158],"Round Cap") | anchor("west") | color("text_dim");
draw line([120, 157],[250, 157]) | width(10) | arrow("-Round Cap") | stroke("accent");
draw text([14, 123],"Triangle Cap") | anchor("west") | color("text_dim");
draw line([120, 122],[250, 122]) | width(10) | arrow("-Triangle Cap") | stroke("accent");
draw text([14, 88],"Fast Round") | anchor("west") | color("text_dim");
draw line([120, 87],[250, 87]) | width(10) | arrow("-{Round Cap[] . Fast Round[] Fast Round[]}")
    | stroke("accent");
draw text([14, 53],"Fast Triangle") | anchor("west") | color("text_dim");
draw line([120, 52],[250, 52]) | width(10)
    | arrow("-{Triangle Cap[] . Fast Triangle[] Fast Triangle[]}") | stroke("accent");
```

<!-- fig caps -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -210 300 210" width="300" height="210">
<rect x="0" y="-210" width="300" height="210" rx="0" fill="#04060a"/>
<text x="14" y="-188.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Butt Cap</text>
<path d="M 120 -192 L 240 -192" fill="none" stroke="#73d9ff" stroke-width="10" stroke-linecap="round" stroke-miterlimit="10"/>
<path d="M 237.5 -197 L 250 -197 L 250 -187 L 237.5 -187 Z" fill="#73d9ff"/>
<text x="14" y="-153.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Round Cap</text>
<path d="M 120 -157 L 240 -157" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 237.5 -162 L 245 -162 C 247.76 -162  250 -159.76  250 -157 C 250 -154.24  247.76 -152  245 -152 L 237.5 -152 Z" fill="#73d9ff"/>
<text x="14" y="-118.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Triangle Cap</text>
<path d="M 120 -122 L 240 -122" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 237.5 -127 L 245 -127 L 250 -122 L 245 -117 L 237.5 -117 Z" fill="#73d9ff"/>
<text x="14" y="-83.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Fast Round</text>
<path d="M 120 -87 L 220 -87" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 240 -92 L 245 -92 C 247.76 -92  250 -89.76  250 -87 C 250 -84.24  247.76 -82  245 -82 L 240 -82 C 242.76 -82  245 -84.24  245 -87 C 245 -89.76  242.76 -92  240 -92 Z" fill="#73d9ff"/>
<path d="M 230 -92 L 235 -92 C 237.76 -92  240 -89.76  240 -87 C 240 -84.24  237.76 -82  235 -82 L 230 -82 C 232.76 -82  235 -84.24  235 -87 C 235 -89.76  232.76 -92  230 -92 Z" fill="#73d9ff"/>
<path d="M 217.5 -92 L 225 -92 C 227.76 -92  230 -89.76  230 -87 C 230 -84.24  227.76 -82  225 -82 L 217.5 -82 Z" fill="#73d9ff"/>
<text x="14" y="-48.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Fast Triangle</text>
<path d="M 120 -52 L 220 -52" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 240 -57 L 245 -57 L 250 -52 L 245 -47 L 240 -47 L 245 -52 Z" fill="#73d9ff"/>
<path d="M 230 -57 L 235 -57 L 240 -52 L 235 -47 L 230 -47 L 235 -52 Z" fill="#73d9ff"/>
<path d="M 217.5 -57 L 225 -57 L 230 -52 L 225 -47 L 217.5 -47 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

## 等号的尖

`Implies` 是一支画出来的尖，两条三次曲线交在一点。它的尺寸不是自己的：坐着的那一笔在双线上
描两遍，外线宽 `2 × width + core`、内线宽 `core`，取两者四分之一的平均 `a = (外 + 内) / 4`，
交点上下各 `2.65a`，笔宽是这条路径的 `width`。线加粗、芯加厚，尖跟着长大，不用另给尺寸。

TikZ 把这支尖的尖端记在写下的端点之前 `2.06a + .5b`，其中 `b = (外 − 内) / 2`。线停在那里，
交点因此落在线端之外 `2.06a`、写下的端点之前 `.5b`，两条弧的后端落在线端之前 `1.34a`。
空心尖按自己记下的线端裁；这一支也裁，交点仍在线端之外。

手册第 178 页那三行用它模仿等号：一个 `=` 与一个 `\implies` 排成公式，右边接一条 `3ex` 长的
双线。等号两条横线的距离是 `0.45ex`，写成 `centers` 时要按这一句的字号换成数——这里 `ex` 是
字号的 0.543 倍，字号 21 时 `centers(5.13)`。

单线上也画得出来，只是少了一次内描边，`a` 落到线宽的四分之一，比双线上小一半。手册因此说这支
尖只在双线上讲得通（`pgfmanual-en-tikz-arrows.tex:2155`）。

图里两行是同一条 `-{Implies[]}`，上细下粗，两条线的中心距各按等号的比例跟着变（`4.85 ×
width`）。

```hxs
draw rect([0, 0],[300, 104]) | fill("bg");
draw text([14, 84],"thin") | anchor("west") | color("text_dim");
draw line([80, 80],[232, 80]) | width("thin") | double("bg") | centers(4.09) | arrow("-{Implies[]}")
    | stroke("accent");
draw text([14, 38],"very thick") | anchor("west") | color("text_dim");
draw line([80, 34],[232, 34]) | width("very-thick") | double("bg") | centers(12.28)
    | arrow("-{Implies[]}") | stroke("accent");
```

<!-- fig implies -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -104 300 104" width="300" height="104">
<rect x="0" y="-104" width="300" height="104" rx="0" fill="#04060a"/>
<text x="14" y="-79.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">thin</text>
<path d="M 80 -80 L 227.37 -80" fill="none" stroke="#73d9ff" stroke-width="4.93" stroke-miterlimit="10"/>
<path d="M 80 -80 L 227.37 -80" fill="none" stroke="#04060a" stroke-width="3.25" stroke-miterlimit="10"/>
<path d="M 224.63 -85.42 C 225.95 -82.56  229.53 -80.1  231.58 -80 C 229.53 -79.9  225.95 -77.44  224.63 -74.58" fill="none" stroke="#73d9ff" stroke-width="0.84" stroke-linecap="round" stroke-linejoin="round"/>
<text x="14" y="-33.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">very thick</text>
<path d="M 80 -34 L 218.09 -34" fill="none" stroke="#73d9ff" stroke-width="14.81" stroke-miterlimit="10"/>
<path d="M 80 -34 L 218.09 -34" fill="none" stroke="#04060a" stroke-width="9.75" stroke-miterlimit="10"/>
<path d="M 209.86 -50.27 C 213.85 -41.67  224.59 -34.31  230.73 -34 C 224.59 -33.69  213.85 -26.33  209.86 -17.73" fill="none" stroke="#73d9ff" stroke-width="2.53" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
<!-- /fig -->

## 只有尖

尖是它自己的一份墨，不是描边上的一层皮：`stroke("none")` 拿走的是线，尖照画。手册第 179 页那
两张就是这件事——同一段弯，一张写了 `\draw`，一张只写 `\path[tips, …]`，后一张的图上只剩
一枚空心三角。

下面两行同一段弧、同一支尖。上一行画了线，下一行没有线：尖落在同一个地方，纸也只量落墨的
那一份，下一张的纸就是那枚尖。

```hxs
draw rect([0, 0],[300, 170]) | fill("bg");
draw bend([40, 120],[240, 120]) | angle(30) | stroke("accent") | width(2)
    | arrow("-{Latex[open, length=24, bend]}");
draw bend([40, 50],[240, 50]) | angle(30) | stroke("none") | arrow("-{Latex[open, length=24, bend]}");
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

空心尖的线端收在尖的背后，所以画了线的那一行，线停在尖左边一点；不画线的那一行没有线可
停，尖自己仍落在弧的末端上。下一行没有笔色可取，尖用的是整张图的默认墨（这里是白）；要它
跟上面那枚一个色，就在尖的方括号里写 `color=accent`。

## 不认的

`foo /.tip` 这种给尖起名字的写法、`>=`。缺的是另一种几何或
另一层名字，不是这一段样式的写法。

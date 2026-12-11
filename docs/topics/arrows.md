# 箭头

一条开路径的两端各可以挂一串尖。尖是一个形加几个尺寸；`arrow=` 收的是 TikZ 那段箭头样式，
两段之间有一个 `-`，左边管起点、右边管终点。这一页对着手册第 16 章 Arrows（190–222 页）看，
按小节顺序收语言里有的那部分：十支形、两支画出来的箭头、哪一端、尺寸从哪来、空心的尖把线停在
哪儿、怎么叠、线停在叠起来的哪一支、链尾、等号的尖、在曲线上朝哪边、只有尖没有线的时候。
样式文本的语法在 [`../HELIXLANG.md`](../HELIXLANG.md) §3.1「箭头样式」。

每张 SVG 图都由它上面的那段代码生成，`tests/topics.rs` 核对两者是否一致。规则见
[`README.md`](README.md)。

## 十支形

一段样式里写的是尖的名字。名字后面可以跟方括号里的选项，尖与尖之间用空格分开。下面九行
自上而下是 `to`、`Stealth`、`Latex`、`Triangle`、`Kite`、`Bar`、`Circle`、`Bracket`、`Hooks`；
第十支 `_` 什么都不画，只留它那一份间隔，见「叠起来」。

```hxs
rect (0, 0) (300, 240) fill=bg;
text (14, 219) "to" anchor=west color=text_dim;
line (120, 218) (282, 218) arrow="-to" stroke=accent;
text (14, 195) "Stealth" anchor=west color=text_dim;
line (120, 194) (282, 194) arrow="-Stealth" stroke=accent;
text (14, 171) "Latex" anchor=west color=text_dim;
line (120, 170) (282, 170) arrow="-Latex" stroke=accent;
text (14, 147) "Triangle" anchor=west color=text_dim;
line (120, 146) (282, 146) arrow="-Triangle" stroke=accent;
text (14, 123) "Kite" anchor=west color=text_dim;
line (120, 122) (282, 122) arrow="-Kite" stroke=accent;
text (14, 99) "Bar" anchor=west color=text_dim;
line (120, 98) (282, 98) arrow="-Bar" stroke=accent;
text (14, 75) "Circle" anchor=west color=text_dim;
line (120, 74) (282, 74) arrow="-Circle" stroke=accent;
text (14, 51) "Bracket" anchor=west color=text_dim;
line (120, 50) (282, 50) arrow="-Bracket" stroke=accent;
text (14, 27) "Hooks" anchor=west color=text_dim;
line (120, 26) (282, 26) arrow="-Hooks" stroke=accent;
```

<!-- fig ten-kinds -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -240 300 240" width="300" height="240">
<rect x="0" y="-240" width="300" height="240" rx="0" fill="#04060a"/>
<text x="14" y="-214.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">to</text>
<path d="M 120 -218 L 277.59 -218" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 268.79 -219.2 L 278.09 -218 L 268.79 -216.8" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="14" y="-190.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Stealth</text>
<path d="M 120 -194 L 282 -194" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 282 -194 L 273.5 -197.19 L 276.26 -194 L 273.5 -190.81 Z" fill="#73d9ff"/>
<text x="14" y="-166.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Latex</text>
<path d="M 120 -170 L 282 -170" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 271.8 -173.37 C 276.39 -172.09  278.94 -170.67  282 -170 C 278.94 -169.33  276.39 -167.91  271.8 -166.63 Z" fill="#73d9ff"/>
<text x="14" y="-142.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Triangle</text>
<path d="M 120 -146 L 282 -146" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 282 -146 L 274 -149.36 L 274 -142.64 Z" fill="#73d9ff"/>
<text x="14" y="-118.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Kite</text>
<path d="M 120 -122 L 282 -122" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 282 -122 L 274.35 -124.55 L 271.8 -122 L 274.35 -119.45 Z" fill="#73d9ff"/>
<text x="14" y="-94.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Bar</text>
<path d="M 120 -98 L 281.25 -98" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 281.5 -100 L 281.5 -96" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="14" y="-70.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Circle</text>
<path d="M 120 -74 L 282 -74" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 282 -74 C 282 -75.22  281.02 -76.2  279.8 -76.2 C 278.58 -76.2  277.6 -75.22  277.6 -74 C 277.6 -72.78  278.58 -71.8  279.8 -71.8 C 281.02 -71.8  282 -72.78  282 -74 Z" fill="#73d9ff"/>
<text x="14" y="-46.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Bracket</text>
<path d="M 120 -50 L 281.25 -50" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 281.5 -51.8 L 275.5 -51.8 M 275.5 -48.2 L 281.5 -48.2 M 281.5 -51.8 L 281.5 -48.2" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="14" y="-22.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">Hooks</text>
<path d="M 120 -26 L 273.75 -26" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 281.5 -26 C 281.5 -28.21  279.71 -30  277.5 -30 C 275.29 -30  273.5 -28.21  273.5 -26" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

`>` 与 `|` 是 `to` 与 `Bar` 的单字符写法，`o` 是 `Circle` 的；`<` 也是 `to`，尖的坐标系
朝路外，所以同一支形在起点读出来就朝后，写在止段是倒过来的那一支。`Straight Barb` 是 `to` 的
另一个名字，`latex`、`stealth` 是小写的旧名，指同一支。名字里的空格照写。

第十一支 `Implies` 的尺寸不在这张表里：它从坐下那一笔的两次描边量，见「等号的尖」。

## 两支画出来的箭头

`Computer Modern Rightarrow` 与 `Classical TikZ Rightarrow` 不是一块面，是两条三次曲线用一笔
自己的线描出来的：从一个后角起笔，到端点合成尖，再回到另一个后角。两支的骨架一样，差别在两段
的控制点：前两行里旧的那支贴着线走一段才张开翼，新的那支一离开线就张开。

```hxs
rect (0, 0) (320, 290) fill=bg;
text (14, 265) "Classical" anchor=west color=text_dim;
line (132, 264) (268, 264) width=6 arrow="-{Classical TikZ Rightarrow}" stroke=accent;
text (14, 220) "Computer Modern" anchor=west color=text_dim;
line (132, 219) (268, 219) width=6 arrow="-{Computer Modern Rightarrow}" stroke=accent;
text (14, 155) "a thick line" anchor=west color=text_dim;
line (132, 154) (268, 154) width=10 arrow="-{Computer Modern Rightarrow}" stroke=accent;
text (14, 75) "sharp" anchor=west color=text_dim;
line (132, 74) (268, 74) width=10 arrow="-{Computer Modern Rightarrow[sharp]}" stroke=accent;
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

两支的尺寸全从线宽来：笔宽是这条路径的线宽的 `width`（`Classical` 是 `0.8 × width`），`length`
是 `1.6pt` 加 `2.2` 个线宽（`Classical` 是 `1.05pt` 加 `1.925`），宽度按 `2.096774` 倍算
（`Classical` 是 `1.9237`）——乘的是库里那个 `length`，两端各含半个笔宽，写下的 `length=`
也照这个数算，所以后写 `length=` 会把宽度一起改，只有写下的 `width=` 拦得住。第三行把线加粗
到 10，笔也跟着到 10，翼的墨压到线的两边；与第二行比，整支的长与宽都跟着线宽一起长，只有笔
占线宽的比例不变。

末一行写了 `sharp`：两端变平头，折角换成斜接，末段那一对控制点给出一个尖，伸出写下的端点之外。
换成 `round` 与 `line join=round` 就缩回圆头，第二行那支就是圆折角。

这两支天生是空心的，`open` 与 `fill=` 没有可改的地方；要换颜色，用 `color=` 或一个裸的颜色名
（§3.1「箭头样式」的选项表）。弯的路径上它们不转：库把视觉端点记在尖端上，`flex` 没有弦可量，
写与不写是同一张画，手册第 205 页那一例的正文也这么说。

## 哪一端

`-` 左边那段管起点，右边那段管终点；只写一段时，那一段管哪一端由 `-` 在哪边决定，空的那一边
没有尖。四个词是同一件事的简写，用的却是默认的 `Triangle`：`arrow=end` 是终点一支三角，
`arrow=start` 只挂起点，`arrow=both` 两端都挂。写成样式时，`>` 画的另一支形（两道斜线的
`to`），与 `end` 的那支不是同一支。

下面四行自上而下是 `->`、`-Stealth`、`Stealth-` 与 `Stealth-Latex`。

```hxs
rect (0, 0) (240, 140) fill=bg;
line (30, 108) (210, 108) arrow="->" stroke=text width=2;
line (30, 76) (210, 76) arrow="-Stealth" stroke=text width=2;
line (30, 44) (210, 44) arrow="Stealth-" stroke=text width=2;
line (30, 12) (210, 12) arrow="Stealth-Latex" stroke=text width=2;
```

<!-- fig two-ends -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -140 240 140" width="240" height="140">
<rect x="0" y="-140" width="240" height="140" rx="0" fill="#04060a"/>
<path d="M 30 -108 L 203.37 -108" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 191.07 -110.4 L 204.37 -108 L 191.07 -105.6" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30 -76 L 210 -76" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 210 -76 L 197 -80.88 L 201.23 -76 L 197 -71.12 Z" fill="#f2f7ff"/>
<path d="M 30 -44 L 210 -44" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30 -44 L 43 -39.12 L 38.78 -44 L 43 -48.88 Z" fill="#f2f7ff"/>
<path d="M 30 -12 L 210 -12" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 194.4 -17.15 C 201.42 -15.19  205.32 -13.03  210 -12 C 205.32 -10.97  201.42 -8.81  194.4 -6.85 Z" fill="#f2f7ff"/>
<path d="M 30 -12 L 43 -7.12 L 38.78 -12 L 43 -16.88 Z" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

两端各写一支时互不相干：两支尖都朝路外，起点那支朝身后、终点那支朝前。`reversed` 翻的是
这一端自己的轴，所以同一个键在起点与终点画出的朝向相反。

## 尺寸

每支形有一套默认尺寸：沿轴多长、横向多宽、后沿往回收多少。`length=` 与 `width=` 改前两个，
一个数是像素；`width'=` 把宽写成长度的几倍，`inset'=` 管后沿，也是长度的几倍。`scale=` 在
其它选项都算完之后乘上去，线宽不乘。

下面四行自上而下是默认的一支、`Stealth[length=16]`、`Stealth[width'=0 1.2]` 与
`Stealth[scale=2]`。

```hxs
rect (0, 0) (300, 160) fill=bg;
line (150, 132) (282, 132) arrow="-Stealth" stroke=accent width=2;
line (150, 100) (282, 100) arrow="-{Stealth[length=16]}" stroke=accent width=2;
line (150, 68) (282, 68) arrow="-{Stealth[width'=0 1.2]}" stroke=accent width=2;
line (150, 36) (282, 36) arrow="-{Stealth[scale=2]}" stroke=accent width=2;
```

<!-- fig sizes -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -160 300 160" width="300" height="160">
<rect x="0" y="-160" width="300" height="160" rx="0" fill="#04060a"/>
<path d="M 150 -132 L 282 -132" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 282 -132 L 269 -136.88 L 273.23 -132 L 269 -127.12 Z" fill="#73d9ff"/>
<path d="M 150 -100 L 282 -100" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 282 -100 L 266 -104.88 L 271.2 -100 L 266 -95.12 Z" fill="#73d9ff"/>
<path d="M 150 -68 L 282 -68" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 282 -68 L 269 -75.8 L 273.23 -68 L 269 -60.2 Z" fill="#73d9ff"/>
<path d="M 150 -36 L 282 -36" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 282 -36 L 256 -45.75 L 264.45 -36 L 256 -26.25 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

一支尖的长度写 `length=0 3 .5` 这样三个数时，第二个是线宽的几倍、第三个是外线宽占多少；
双线（`double=`）上才分得出差别。`angle=角度:长度` 一次给长与宽，`angle'=角度` 只改宽。

## 空心的尖把线停住

实心的尖盖住线头，路径一个数也不动。空心的尖把线裁短，裁多少由尖自己定：`to` 停在它 V 的
点后面半个线宽，`Stealth` 一族停在凹口前面（凹口后头那一段斜接也算在内），`Latex` 停在它的后
沿，`Hooks` 留四分之一线宽。`to`、`Bar`、`Bracket`、`Hooks` 的墨还比它们的点往外多出半条线
宽，所以这几支的点落在端点里面，墨的外沿落在端点上。几支叠在一起时，线穿到最外那一支，停在
它后面；里头的尖是线穿过去的，每一支都按它的长加上墨前沿那一段算。改这一处写 `.`，见「线停
在哪一支」。

下面三行是虚线的 `Stealth`、`Stealth[open]` 与 `Stealth[open, length=24]`；线头停在哪儿，
断口看得出来。

```hxs
rect (0, 0) (240, 150) fill=bg;
line (30, 112) (210, 112) dash=4,3 arrow="-Stealth" stroke=warm width=2;
line (30, 76) (210, 76) dash=4,3 arrow="-{Stealth[open]}" stroke=warm width=2;
line (30, 40) (210, 40) dash=4,3 arrow="-{Stealth[open, length=24]}" stroke=warm width=2;
```

<!-- fig open-line -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -150 240 150" width="240" height="150">
<rect x="0" y="-150" width="240" height="150" rx="0" fill="#04060a"/>
<path d="M 30 -112 L 210 -112" fill="none" stroke="#ffb861" stroke-width="2" stroke-dasharray="4 3" stroke-miterlimit="10"/>
<path d="M 210 -112 L 197 -116.88 L 201.23 -112 L 197 -107.12 Z" fill="#ffb861"/>
<path d="M 30 -76 L 202.05 -76" fill="none" stroke="#ffb861" stroke-width="2" stroke-dasharray="4 3" stroke-miterlimit="10"/>
<path d="M 210 -76 L 197 -80.88 L 201.23 -76 L 197 -71.12 Z" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30 -40 L 195.19 -40" fill="none" stroke="#ffb861" stroke-width="2" stroke-dasharray="4 3" stroke-miterlimit="10"/>
<path d="M 210 -40 L 186 -44.88 L 193.8 -40 L 186 -35.12 Z" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

裁的量沿端点处的切线量，所以曲线上的线头也停在切线方向上，不按弦。空心的尖没有自己的笔时
用这条线的线宽画，所以 `Stealth[open]` 的轮廓粗细跟着 `width=` 走。

## 实心的尖填什么色

实心的尖先描一圈轮廓，再把轮廓填满；填的颜色有三处来源。不写 `fill=` 时是笔色，也就是这条
路径的 `stroke=`；`open` 不填；`fill=pgffillcolor` 取路径自己的填充色。

下面两行是同一条路径，`stroke=accent fill=warm`。上一行的尖没写 `fill=`，填的是笔色；下一
行写了 `fill=pgffillcolor`，尖里是路径的橙色，只剩描边那一圈蓝。两支尖都比默认宽
（`width'=0 1.2`），不然填的那一小块在这个尺寸下看不出来。

```hxs
rect (0, 0) (300, 190) fill=bg;
line (40, 140) (140, 180) (240, 140) stroke=accent fill=warm width=2 arrow="-{Stealth[length=26, width'=0 1.2]}";
line (40, 50) (140, 90) (240, 50) stroke=accent fill=warm width=2 arrow="-{Stealth[length=26, width'=0 1.2, fill=pgffillcolor]}";
```

<!-- fig tip-fill -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -190 300 190" width="300" height="190">
<rect x="0" y="-190" width="300" height="190" rx="0" fill="#04060a"/>
<path d="M 40 -140 L 140 -180 L 240 -140" fill="#ffb861" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 240 -140 L 221.65 -164.14 L 223.71 -146.52 L 210.07 -135.17 Z" fill="#73d9ff"/>
<path d="M 40 -50 L 140 -90 L 240 -50" fill="#ffb861" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 240 -50 L 221.65 -74.14 L 223.71 -56.52 L 210.07 -45.17 Z" fill="#ffb861"/>
</svg>
<!-- /fig -->

路径自己没写 `fill=` 时，`pgffillcolor` 退到笔色，与不写 `fill=` 画出来一样。路径填的是渐变
时报错：一个尖只有一种颜色，渐变每一处都不同。

## 叠起来

一端最多四个尖。`->>` 是两个 `to`，尖与尖之间空 `sep`；写 `_` 的那一支自己不画，只把间隔
撑开。

```hxs
rect (0, 0) (300, 160) fill=bg;
line (150, 132) (282, 132) arrow="->>" stroke=accent width=2;
line (150, 100) (282, 100) arrow="->>>" stroke=accent width=2;
line (150, 68) (282, 68) arrow="-{Stealth[] Latex[]}" stroke=accent width=2;
line (150, 36) (282, 36) arrow="-{Bar[] Stealth[]}" stroke=accent width=2;
```

<!-- fig stacked -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -160 300 160" width="300" height="160">
<rect x="0" y="-160" width="300" height="160" rx="0" fill="#04060a"/>
<path d="M 150 -132 L 275.37 -132" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 263.07 -134.4 L 276.37 -132 L 263.07 -129.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 242.36 -134.4 L 255.66 -132 L 242.36 -129.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 150 -100 L 275.37 -100" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 263.07 -102.4 L 276.37 -100 L 263.07 -97.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 242.36 -102.4 L 255.66 -100 L 242.36 -97.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 221.66 -102.4 L 234.96 -100 L 221.66 -97.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 150 -68 L 282 -68" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 266.4 -73.15 C 273.42 -71.19  277.32 -69.03  282 -68 C 277.32 -66.97  273.42 -64.81  266.4 -62.85 Z" fill="#73d9ff"/>
<path d="M 264.63 -68 L 251.63 -72.88 L 255.85 -68 L 251.63 -63.12 Z" fill="#73d9ff"/>
<path d="M 150 -36 L 269 -36" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 282 -36 L 269 -40.88 L 273.23 -36 L 269 -31.12 Z" fill="#73d9ff"/>
<path d="M 266.23 -40 L 266.23 -32" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

起止两段的次序是相反的：起那段第一个写的最靠外，止那段最后一个写的最靠外。所以
`Stealth-Latex` 与 `Latex-Stealth` 画出来一样，而 `-{Stealth[] Latex[]}` 与
`-{Latex[] Stealth[]}` 是两支不同的叠法——前者的 `Stealth` 在外，后者在里。

## 转向与半边

`reversed` 把尖倒过来，两端各自翻各自的方向。`harpoon` 只留一半，`left` 是它的另一个写法，
`right` 是 `harpoon` 加 `swap`。`slant=` 把形往一边推，是斜体那个方向。

下面四行自上而下是 `Stealth[reversed]`、`Triangle[harpoon]`、`Triangle[harpoon, swap]` 与
`Stealth[slant=0.4]`；半支的三角比整支窄，两行把 `width=` 写宽了一点。

```hxs
rect (0, 0) (240, 160) fill=bg;
line (30, 132) (210, 132) arrow="-{Stealth[reversed]}" stroke=accent width=2;
line (30, 100) (210, 100) arrow="-{Triangle[harpoon, width=14]}" stroke=accent width=2;
line (30, 68) (210, 68) arrow="-{Triangle[harpoon, swap, width=14]}" stroke=accent width=2;
line (30, 36) (210, 36) arrow="-{Stealth[slant=0.4]}" stroke=accent width=2;
```

<!-- fig turned -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -160 240 160" width="240" height="160">
<rect x="0" y="-160" width="240" height="160" rx="0" fill="#04060a"/>
<path d="M 30 -132 L 210 -132" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 210 -132 L 223 -136.88 L 218.77 -132 L 223 -127.12 Z" fill="#73d9ff"/>
<path d="M 30 -100 L 210 -100" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 210 -100 L 200 -107 L 200 -100 Z" fill="#73d9ff"/>
<path d="M 30 -68 L 210 -68" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 210 -68 L 200 -61 L 200 -68 Z" fill="#73d9ff"/>
<path d="M 30 -36 L 210 -36" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 210 -36 L 198.95 -40.88 L 201.23 -36 L 195.05 -31.12 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

## 曲线上的尖

尖按端点处的切线摆，曲线的切线与弦不是一回事：一条从 `(16, 24)` 到 `(104, 24)` 的 `curve`，
两个控制点各在自己那一端的正上方，两端切线因此是竖直的，和弦差 90°，尖就竖直朝下；一段
半圆的两个端点同样竖直，弦也是水平的。

```hxs
rect (0, 0) (240, 150) fill=bg;
curve (16, 24) (16, 130) (104, 130) (104, 24) arrow="-Stealth" stroke=text width=2;
arc center=(176, 66) r=42 from=180 to=0 arrow="-Stealth" stroke=accent width=2;
```

<!-- fig on-curve -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -150 240 150" width="240" height="150">
<rect x="0" y="-150" width="240" height="150" rx="0" fill="#04060a"/>
<path d="M 16 -24 C 16 -130, 104 -130, 104 -24" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 104 -24 L 108.88 -37 L 104 -32.78 L 99.12 -37 Z" fill="#f2f7ff"/>
<path d="M 134 -66 A 42 42 0 0 1 218 -66" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 218 -66 L 222.88 -79 L 218 -74.78 L 213.12 -79 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

尖按端点切线摆这件事，TikZ 叫 `quick`，摆法上也是这里的默认。线从哪里停是另一件事：不写
`quick`，线沿曲线切，留下来的还是原来那条；写了才照 TikZ 的廉价做法。另两种摆法让尖跟着弯
走：`flex` 把尖转一个角，转到它的后沿落在曲线上；`bend` 不转尖，把整支轮廓贴着曲线弯过去。

`flex` 转的角度是它后沿底下那段弧转过的一半。半径 120 的四分之一弧上配一支默认大小的尖，
只差六度，这就是上面那张图里两支尖看不出分别的原因。手册那几张图把尖写到 1cm，是为了让
这一点差别看得见。

## 写了 `quick` 的线

`quick` 换掉的是线。端点沿切线退回去，两个控制点留在原处，尖端前那一段因此弯得更急，整条线
不再是原来那条。下面两行是同一条 `curve`，灰线是不挂尖的原样：上一行写了 `quick`，蓝线比
灰线早一步到顶，收住的那一截里灰线露在尖的开口中；下一行不写，线沿曲线切，蓝线与灰线一路
重合，开口里看不到灰。

```hxs
rect (0, 0) (300, 200) fill=bg;
curve (28, 132) (128, 132) (128, 172) (228, 172) stroke=text_dim width=6;
curve (28, 132) (128, 132) (128, 172) (228, 172) stroke=accent width=6 arrow="-{Stealth[length=72,open,quick]}";
curve (28, 20) (128, 20) (128, 60) (228, 60) stroke=text_dim width=6;
curve (28, 20) (128, 20) (128, 60) (228, 60) stroke=accent width=6 arrow="-{Stealth[length=72,open]}";
```

<!-- fig quick-cut -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -200 300 200" width="300" height="200">
<rect x="0" y="-200" width="300" height="200" rx="0" fill="#04060a"/>
<path d="M 28 -132 C 128 -132, 128 -172, 228 -172" fill="none" stroke="#808ca6" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 28 -132 C 128 -132, 128 -172, 184.64 -172" fill="none" stroke="#73d9ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 228 -172 L 156 -183.62 L 179.4 -172 L 156 -160.38 Z" fill="none" stroke="#73d9ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 28 -20 C 128 -20, 128 -60, 228 -60" fill="none" stroke="#808ca6" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 28 -20 C 111.05 -20, 125.13 -47.59, 184.79 -56.94" fill="none" stroke="#73d9ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 228.01 -59.33 L 156.61 -74.19 L 179.46 -61.52 L 155.56 -50.97 Z" fill="none" stroke="#73d9ff" stroke-width="6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 线停在哪一支

线默认穿到最外那一支，停在它的后沿，所以 `<<<` 的三支都被线穿过。`.` 指名线停在哪一支：
起那段看 `.` 后头第一支，止段看前头最后一支，两者都是靠路径内侧的那一支。写在外头的尖照画，
只是线不再经过它们。`.` 落在序列的内端（止段写 `.>>>`）时，线停在所有尖的后面，与不写一样。

下面三行是 `<<<->>>`、`<.<<->.>>` 与 `<<<-.>>>`：第二行起段停在中间那一支上，第三行止段停在
所有尖的后面。

```hxs
rect (0, 0) (300, 132) fill=bg;
line (40, 104) (260, 104) arrow="<<<->>>" stroke=accent width=2;
line (40, 72) (260, 72) arrow="<.<<->.>>" stroke=accent width=2;
line (40, 40) (260, 40) arrow="<<<-.>>>" stroke=accent width=2;
```

<!-- fig line-end -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -132 300 132" width="300" height="132">
<rect x="0" y="-132" width="300" height="132" rx="0" fill="#04060a"/>
<path d="M 46.63 -104 L 253.37 -104" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 241.07 -106.4 L 254.37 -104 L 241.07 -101.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 220.36 -106.4 L 233.66 -104 L 220.36 -101.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 199.66 -106.4 L 212.96 -104 L 199.66 -101.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 58.93 -101.6 L 45.63 -104 L 58.93 -106.4" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 79.64 -101.6 L 66.34 -104 L 79.64 -106.4" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 100.34 -101.6 L 87.04 -104 L 100.34 -106.4" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 67.34 -72 L 211.96 -72" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 241.07 -74.4 L 254.37 -72 L 241.07 -69.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 220.36 -74.4 L 233.66 -72 L 220.36 -69.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 199.66 -74.4 L 212.96 -72 L 199.66 -69.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 58.93 -69.6 L 45.63 -72 L 58.93 -74.4" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 79.64 -69.6 L 66.34 -72 L 79.64 -74.4" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 100.34 -69.6 L 87.04 -72 L 100.34 -74.4" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 46.63 -40 L 197.89 -40" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 241.07 -42.4 L 254.37 -40 L 241.07 -37.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 220.36 -42.4 L 233.66 -40 L 220.36 -37.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 199.66 -42.4 L 212.96 -40 L 199.66 -37.6" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 58.93 -37.6 L 45.63 -40 L 58.93 -42.4" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 79.64 -37.6 L 66.34 -40 L 79.64 -42.4" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 100.34 -37.6 L 87.04 -40 L 100.34 -42.4" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 链尾

链尾是厚度等于线宽的一类尖：`Butt Cap`、`Round Cap`、`Triangle Cap`，与两个"快速"版本
`Fast Round`、`Fast Triangle`。厚取这条路径的 `width`，长是半个线宽，`Fast` 两支再加半个
线宽的 `inset`。

`Butt Cap` 把平头盖在线的末端。线自己的端帽由 `cap=` 给，取 `round` 时描边探出半个线宽；
`-Butt Cap` 把这一截盖掉，末端是平的。`Round Cap` 是一个半椭圆，`Triangle Cap` 是一个三角。

`Fast Round` 与 `Fast Triangle` 的后沿凹进 `inset`，写在别的链尾后面：`-{Round Cap[] . Fast
Round[] Fast Round[]}` 是一个圆头后面接两个圆凸，与该链尾相接（`sep` 是 0）。

图里五行自上而下是 `-Butt Cap`（线端取 `cap=round`）、`-Round Cap`、`-Triangle Cap`，与
手册第 220 页那两条 `Fast` 链。

```hxs
rect (0, 0) (300, 210) fill=bg;
text (14, 193) "Butt Cap" anchor=west color=text_dim;
line (120, 192) (250, 192) width=10 cap=round arrow="-Butt Cap" stroke=accent;
text (14, 158) "Round Cap" anchor=west color=text_dim;
line (120, 157) (250, 157) width=10 arrow="-Round Cap" stroke=accent;
text (14, 123) "Triangle Cap" anchor=west color=text_dim;
line (120, 122) (250, 122) width=10 arrow="-Triangle Cap" stroke=accent;
text (14, 88) "Fast Round" anchor=west color=text_dim;
line (120, 87) (250, 87) width=10 arrow="-{Round Cap[] . Fast Round[] Fast Round[]}" stroke=accent;
text (14, 53) "Fast Triangle" anchor=west color=text_dim;
line (120, 52) (250, 52) width=10 arrow="-{Triangle Cap[] . Fast Triangle[] Fast Triangle[]}" stroke=accent;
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
双线。等号两条横线的距离是 `0.45ex`，写成 `centers=` 时要按这一句的字号换成数——这里 `ex` 是
字号的 0.543 倍，字号 21 时 `centers=5.13`。

单线上也画得出来，只是少了一次内描边，`a` 落到线宽的四分之一，比双线上小一半。手册因此说这支
尖只在双线上讲得通（`pgfmanual-en-tikz-arrows.tex:2155`）。

图里两行是同一条 `-{Implies[]}`，上细下粗，两条线的中心距各按等号的比例跟着变（`4.85 ×
width`）。

```hxs
rect (0, 0) (300, 104) fill=bg;
text (14, 84) "thin" anchor=west color=text_dim;
line (80, 80) (232, 80) width=thin double=bg centers=4.09 arrow="-{Implies[]}" stroke=accent;
text (14, 38) "very thick" anchor=west color=text_dim;
line (80, 34) (232, 34) width=very-thick double=bg centers=12.28 arrow="-{Implies[]}" stroke=accent;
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

尖是它自己的一份墨，不是描边上的一层皮：`stroke=none` 拿走的是线，尖照画。手册第 179 页那
两张就是这件事——同一段弯，一张写了 `\draw`，一张只写 `\path[tips, …]`，后一张的图上只剩
一枚空心三角。

下面两行同一段弧、同一支尖。上一行画了线，下一行没有线：尖落在同一个地方，纸也只量落墨的
那一份，下一张的纸就是那枚尖。

```hxs
rect (0, 0) (300, 170) fill=bg;
bend (40, 120) (240, 120) angle=30 stroke=accent width=2 arrow="-{Latex[open, length=24, bend]}";
bend (40, 50) (240, 50) angle=30 stroke=none arrow="-{Latex[open, length=24, bend]}";
```

<!-- fig tips-only -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -170 300 170" width="300" height="170">
<rect x="0" y="-170" width="300" height="170" rx="0" fill="#04060a"/>
<path d="M 40 -120 C 100.98 -155.21, 159.19 -158.75, 219.61 -130.64" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 220.86 -135.73 L 224.08 -133.4 L 226.91 -131.19 L 229.43 -129.09 L 231.71 -127.11 L 233.83 -125.22 L 235.87 -123.41 L 237.89 -121.66 L 239.97 -119.94 L 237.45 -120.9 L 234.92 -121.72 L 232.33 -122.47 L 229.63 -123.17 L 226.75 -123.88 L 223.65 -124.63 L 220.27 -125.45 L 216.55 -126.38 L 217.09 -127.55 L 217.63 -128.72 L 218.17 -129.89 L 218.7 -131.06 L 219.24 -132.23 L 219.78 -133.39 L 220.32 -134.56 L 220.86 -135.73" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 40 -50 C 100.83 -85.12, 158.9 -88.74, 219.16 -60.85" fill="none"/>
<path d="M 220.11 -64.11 L 223.42 -62.02 L 226.35 -60.05 L 228.97 -58.19 L 231.35 -56.42 L 233.57 -54.74 L 235.7 -53.11 L 237.81 -51.52 L 239.96 -49.94 L 237.52 -51.03 L 235.09 -52.01 L 232.59 -52.94 L 229.99 -53.85 L 227.21 -54.78 L 224.21 -55.76 L 220.93 -56.83 L 217.3 -58 L 217.65 -58.76 L 218 -59.53 L 218.35 -60.29 L 218.7 -61.06 L 219.06 -61.82 L 219.41 -62.59 L 219.76 -63.35 L 220.11 -64.11" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

空心尖的线端收在尖的背后，所以画了线的那一行，线停在尖左边一点；不画线的那一行没有线可
停，尖自己仍落在弧的末端上。下一行没有笔色可取，尖用的是整张图的默认墨（这里是白）；要它
跟上面那枚一个色，就在尖的方括号里写 `color=accent`。

## 不认的

`foo /.tip` 这种给尖起名字的写法、`>=` 与 `Computer Modern Rightarrow`。缺的是另一种几何或
另一层名字，不是这一段样式的写法。

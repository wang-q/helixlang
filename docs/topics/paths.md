# 路径

一条路径是若干段直线与曲线。这一页对着手册第 14 章（路径怎么写）与第 15 章（对路径做什么）
看，按小节顺序往下补：第 14 章写到网格，第 15 章写到描边、箭头与填充。每段一句规则、三四行
代码、一张图。

每张 SVG 图都由它上面的那段代码生成，`tests/topics.rs` 核对两者是否一致。规则见
[`README.md`](README.md)。

## 一条路径

手册的一句路径可以在中间另起一段，这门语言把这个写法收成 `paths`（见下面「一个面」）。
不写它就是一条连续的路径，断开的地方另写一句。

### 一句一段

`draw line([30,25],[190,25]);` 是一段。两句画两条，各自从自己的第一个点起笔。手册 155 页那条
`(0,0) --(2,0) (0,1) --(2,1)` 写在一个分号里，`(0,1)` 就是第二段的起笔；这里的分号结束
第一条路径，第二条从 `[30, 60]` 另起。一条 `line` 可以连着写很多点，它们首尾相接，属于
同一条路径。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([30, 25],[190, 25]) | width(2) | stroke("text");
draw line([30, 60],[190, 60]) | width(2) | stroke("text");
```

<!-- fig one-statement -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 30 -25 L 190 -25" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30 -60 L 190 -60" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 接不接

一条语句里的拐点是连着的。两条边共用一个顶点，描边时外侧按 miter 补成尖角，宽度 10 时
看得出来。两条语句只是碰巧共点：各自以平头收尾，顶点外侧留着缺口，内侧多出一块，约半个
线宽。手册 155 页用 10pt 画这件事，这里同样 10。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([18, 18],[70, 70]) | width(10) | stroke("text");
draw line([70, 70],[122, 18]) | width(10) | stroke("text");
draw line([148, 18],[192, 70],[236, 18]) | width(10) | stroke("text");
```

<!-- fig join -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 241 90" width="241" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 18 -18 L 70 -70" fill="none" stroke="#f2f7ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 70 -70 L 122 -18" fill="none" stroke="#f2f7ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 148 -18 L 192 -70 L 236 -18" fill="none" stroke="#f2f7ff" stroke-width="10" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

`cap` 只管两端：端头按它收口，拐角照旧按 miter 补尖。TikZ 的 `line cap` 与 `line join`
是两个键，这里也是两个，端头与折角各自在「描边」里有一节。

### 一个面

`paths` 括号里每句画一段，句与句之间抬笔，整条路径只填一次。手册第 188 页那条路径是一个
矩形加一个圆，填一次之后两支子路径相交的那一片只有一层墨。

```hxs
draw rect([0, 0],[270, 100]) | fill("bg");
draw paths() | fill(alpha("text",0.3)) { draw rect([20, 20],[100, 80]); draw circle([100, 50],30); };
draw rect([150, 20],[230, 80]) | fill(alpha("text",0.3));
draw circle([230, 50],30) | fill(alpha("text",0.3));
```

<!-- fig one-face -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -100 270 100" width="270" height="100">
<rect x="0" y="-100" width="270" height="100" rx="0" fill="#04060a"/>
<path d="M 20 -20 L 100 -20 L 100 -80 L 20 -80 ZM 130 -50 C 130 -66.57, 116.57 -80, 100 -80 C 83.43 -80, 70 -66.57, 70 -50 C 70 -33.43, 83.43 -20, 100 -20 C 116.57 -20, 130 -33.43, 130 -50 Z" fill="#f2f7ff4d"/>
<rect x="150" y="-80" width="80" height="60" rx="0" fill="#f2f7ff4d"/>
<circle cx="230" cy="-50" r="30" fill="#f2f7ff4d"/>
</svg>
<!-- /fig -->

左边一句 `paths`，相交处与别处一样深。右边分两句填，圆的左半压在矩形上，那里填了两遍。
左图的圆也可以写成 `each [[100,50]] as @p { draw circle(@p,30); }`。把数组换成 `[]` 后还剩矩形。
若把矩形和圆都放进空循环，`paths` 里缺少子路径，编译时报错。纸的大小是几段的并集，`shadow` 给整条路径垫一份副本。

`close` 只关它自己那一句，`fillrule` 按整条路径算绕数。支持的形状和样式见[语句表](../HELIXLANG.md#22-语句)。

### 挂几条

`edges` 的第一个参数是起点，第二个参数是一组终点。`draw edges("b",["a","c",arm("d") | angle(-30)]) | width(1.6);` 从 b 出发画三条臂。
`width(1.6)` 用于所有臂。用 `arm` 给某一臂单独设置 `arrow`、`angle` 或 `name`，同名选项以臂上的为准。
带 `angle` 的臂画成 `bend`，其余臂画成 `line`。各臂都裁到形状边界，命名后可以用 `on_path("名字",@t)` 取点。
手册把这件事写成挂在主路径末尾的 `edge`（257 页），起点是主路径的最后一个坐标。

```hxs
draw rect([0, 0],[240, 170]) | fill("bg");
draw rect([120, 85]) | text("b") | name("b") | stroke("text_dim");
draw rect([40, 42]) | text("a") | name("a") | stroke("text_dim");
draw rect([200, 42]) | text("c") | name("c") | stroke("text_dim");
draw rect([196, 142]) | text("d") | name("d") | stroke("text_dim");
draw edges("b",[arm("a") | arrow("end"),arm("c") | arrow("end"),arm("d") | angle(-30) | arrow("start")])
    | width(1.6);
```

<!-- fig edges -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -170 240 170" width="240" height="170">
<rect x="0" y="-170" width="240" height="170" rx="0" fill="#04060a"/>
<rect x="113.44" y="-95.2" width="13.12" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-80.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">b</text>
<rect x="33.78" y="-52.2" width="12.43" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="40" y="-37.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">a</text>
<rect x="194.05" y="-52.2" width="11.9" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="-37.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">c</text>
<rect x="189.43" y="-152.2" width="13.14" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="196" y="-137.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">d</text>
<path d="M 113.44 -81.48 L 47.89 -46.24" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 46.22 -45.34 L 56.15 -46.29 L 52.49 -53.1 Z" fill="#f2f7ff"/>
<path d="M 126.56 -81.48 L 192.37 -46.1" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 194.05 -45.2 L 187.77 -52.96 L 184.12 -46.15 Z" fill="#f2f7ff"/>
<path d="M 128.45 -85.98 C 158.49 -89.26, 178.85 -104.04, 191.64 -131.8" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 126.56 -85.79 L 136.07 -82.78 L 135.37 -90.48 Z" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

图里三条臂共一个起点，箭头两条在 `a`、`c`，那条带 `angle` 的箭头在 `b` 这一端，弧向弦的
右下侧鼓出去。

### 收口

`close` 说两件事：把最后一段接回起点，并说起点那里是一个拐角。只把坐标写回起点，接回的
是两条线的端点，起点外侧的角缺一块；`close` 补的正是那一块。手册 155 页
`(current subpath start)` 那一例讲的就是前者，它明确写着这不等于 `--cycle`。TikZ 给那个
起点起了一个名字，这里不写名字：起点就是语句里第一个坐标。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([34, 14],[96, 14],[96, 76],[34, 76],[34, 14]) | width(10) | stroke("text");
draw line([144, 14],[206, 14],[206, 76],[144, 76]) | width(10) | stroke("text") | close();
```

<!-- fig close -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 34 -14 L 96 -14 L 96 -76 L 34 -76 L 34 -14" fill="none" stroke="#f2f7ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 144 -14 L 206 -14 L 206 -76 L 144 -76 Z" fill="none" stroke="#f2f7ff" stroke-width="10" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

`close()` 把 `line` 中最后一个点接回起点。要给闭合路径换线宽，可以接着写 `| width(2)`。

### 四个点

`curve` 从数组的第一个点画到第四个点。第二个点控制出发的方向，第三个点控制到达的方向。
手册写作 `.. controls (c) and (d) ..`，`and` 后面那一点不写时 `d` 与 `c` 相同。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
[[20,16],[80,80],[160,80],[220,16]] as @points;
draw line(@points) | stroke("text_dim") | dash([4,4]);
draw curve(@points) | width(6) | stroke("text");
```

<!-- fig controls -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 20 -16 L 80 -80 L 160 -80 L 220 -16" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 20 -16 C 80 -80, 160 -80, 220 -16" fill="none" stroke="#f2f7ff" stroke-width="6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

虚线是两个控制点的折线。一次三次只鼓起一处；要两处鼓起，接着写下一段，见「接成一条」。

### 接成一条

`curve` 写完一段的起点、两个控制点和终点后，每多写两个控制点和一个终点就多一段三次。
每段从上一段的终点起笔，整条是一条路径：接缝按 `line_join` 补角，不按平头收口。相对坐标按
TikZ 的三条基准，各从本段的起点与终点量。

```hxs
draw rect([0, 0],[300, 90]) | fill("bg");
draw line([16, 18],[76, 78],[240, 18],[300, 18],[300, 78],[240, 78]) | stroke("text_dim") | width(1);
draw curve([16, 18],[76, 78],[76, 78],[240, 18],[300, 18],[300, 78],[240, 78]) | width(21.09)
    | stroke("text");
```

<!-- fig curve-chain -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 300.5 90" width="300.5" height="90">
<rect x="0" y="-90" width="300" height="90" rx="0" fill="#04060a"/>
<path d="M 16 -18 L 76 -78 L 240 -18 L 300 -18 L 300 -78 L 240 -78" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 16 -18 C 76 -78, 76 -78, 240 -18 C 300 -18, 300 -78, 240 -78" fill="none" stroke="#f2f7ff" stroke-width="21.09" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

手册 156 页那条粗线走两段三次，中间接点连续，两端是平头。写成两句 `curve` 时，两句各以
平头收尾，接缝处会豁一道口子；接成一条就没有。灰线连着各段的控制点，与「四个点」那张
一样只作对照。

### 过点曲线

`spline` 经过点数组里的每个点。相邻两点之间是一段三次贝塞尔，控制点由邻点算出。
这里用同一组点画折线和过点曲线。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
[[24,16],[76,74],[132,22],[200,66]] as @points;
draw line(@points) | stroke("text_dim") | dash([4,4]);
draw spline(@points) | width(5) | stroke("text");
```

<!-- fig spline -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 24 -16 L 76 -74 L 132 -22 L 200 -66" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 24 -16 C 32.67 -25.67, 58 -73, 76 -74 C 94 -75, 111.33 -23.33, 132 -22 C 152.67 -20.67, 188.67 -58.67, 200 -66" fill="none" stroke="#f2f7ff" stroke-width="5" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

虚线是四个点接出来的折线，曲线穿过同样的四个点。首点朝第二个点出去，末点从倒数第二个点
进来；中间那些接头只有一个切向，所以折线在 `[76, 74]` 与 `[132, 22]` 上的两个尖，到了曲线
上成了两处转弯。

控制点是邻点连线的六分之一。两个点时就落在弦上，画的是一条直线；要点在哪儿就写在哪儿，
坐标可以照 `line` 那样写 `advance` 或 `relative`。`corner` 磨的是两条直边的夹角，`wave` 沿直弦撒，两样都报错。
端点是形状名时裁到边界，裁的方向朝相邻的那个点。

### 绕一圈

末点要接回首点时，`close` 多画一段：那一段是曲线，不是收口用的直线。圈上的控制点隔着缝取
邻点，首点的"前一个"是末点、末点的"后一个"是首点，缝上因此只有一个切向。左边那条没写
`close`，末点停在第四点上，缝里那一段空着；右边多写一个词，四点围成一圈。

```hxs
draw rect([0, 0],[240, 140]) | fill("bg");
draw spline([62, 104],[96, 70],[62, 36],[28, 70]) | width(5) | stroke("text_dim") | dash([4,4]);
draw point([62, 104],"a") | dot();
draw point([96, 70],"b") | dot();
draw point([62, 36],"c") | dot();
draw point([28, 70],"d") | dot();
draw spline([178, 104],[212, 70],[178, 36],[144, 70]) | close() | width(5) | stroke("text");
draw point([178, 104],"e") | dot();
draw point([212, 70],"f") | dot();
draw point([178, 36],"g") | dot();
draw point([144, 70],"h") | dot();
```

<!-- fig spline-ring -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -140 240 140" width="240" height="140">
<rect x="0" y="-140" width="240" height="140" rx="0" fill="#04060a"/>
<path d="M 62 -104 C 67.67 -98.33, 96 -81.33, 96 -70 C 96 -58.67, 73.33 -36, 62 -36 C 50.67 -36, 33.67 -64.33, 28 -70" fill="none" stroke="#808ca6" stroke-width="5" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<circle cx="62" cy="-104" r="2" fill="#f2f7ff"/>
<circle cx="96" cy="-70" r="2" fill="#f2f7ff"/>
<circle cx="62" cy="-36" r="2" fill="#f2f7ff"/>
<circle cx="28" cy="-70" r="2" fill="#f2f7ff"/>
<path d="M 178 -104 C 189.33 -104, 212 -81.33, 212 -70 C 212 -58.67, 189.33 -36, 178 -36 C 166.67 -36, 144 -58.67, 144 -70 C 144 -81.33, 166.67 -104, 178 -104 Z" fill="none" stroke="#f2f7ff" stroke-width="5" stroke-miterlimit="10"/>
<circle cx="178" cy="-104" r="2" fill="#f2f7ff"/>
<circle cx="212" cy="-70" r="2" fill="#f2f7ff"/>
<circle cx="178" cy="-36" r="2" fill="#f2f7ff"/>
<circle cx="144" cy="-70" r="2" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

闭合的曲线没有端点，启用箭头时报 "has no endpoints to draw an arrow"，与闭合的 `line`、`circle` 同一条；`arrow("none")` 仍可取消继承值。首尾两点
写在一处再 `close` 也报错，缝上没有东西可画。名字照旧能走一圈，`t = 1` 落在起点上。

### 矩形

手册的 `rectangle (1,1)` 是路径算子：括号里是另一个角，它与当前点围成这一圈，画完当前点
落到那儿，同一条路径可以接着走。这里 `rect` 是一条语句，两个角给出同一个盒子，`size` 配
`anchor` 是它的另一种写法；语句自带墨（§2.3），写完就结束。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw rect([14, 14],[104, 76]) | fill("track") | stroke("text_dim");
draw rect([177, 45]) | size([90, 62]) | fill("track") | stroke("text_dim");
```

<!-- fig rect -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<rect x="14" y="-76" width="90" height="62" rx="0" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<rect x="132" y="-76" width="90" height="62" rx="0" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

上面两个盒子一样大。左边两个角，右边一个角加一对边长；`size` 不带 `anchor` 时盒子落在
那个点的正中，宽与高是盒子的全宽全高。

### 圆角

手册的 `rounded corners` 是写在路径中间的开关，管它之后的拐角，`sharp corners` 又关掉，
所以同一条折线可以一半圆一半尖。这里 `corner` 是语句上的键：写一个数，全部顶角都用它；
写一列数，一个角一个数，按路径经过的次序。

两边的数说的是同一件事：内缩量，顶点沿两条边各退这么多（手册 `:395` 写作 inset，
`\pgfsetcornersarced` 也记这个值），不是弧的半径。只有 90° 的顶角上两者相等；别的角度补出来
的是两端切于线段、控制点朝顶点的贝塞尔，不是圆弧（`pgfcorepathprocessing.code.tex:396-416`）。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([24, 20],[72, 68],[120, 20]) | width(6) | stroke("text");
draw line([136, 20],[184, 68],[232, 20]) | corner(16) | width(6) | stroke("text");
```

<!-- fig rounded -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 24 -20 L 72 -68 L 120 -20" fill="none" stroke="#f2f7ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 136 -20 L 172.69 -56.69 C 178.93 -62.93, 189.07 -62.93, 195.31 -56.69 L 232 -20" fill="none" stroke="#f2f7ff" stroke-width="6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两边是同一个 90° 顶角。右边写了 `corner(16)`：顶点沿两条边各退 16，两个切点之间补一段
四分之一圆，半径也是 16。

一个角一个数：手册 386 页那条 `[rounded corners=10pt] -- (1,1) -- (2,1) [sharp corners]
-- (2,0) [rounded corners=5pt] -- cycle` 把开关挪了两次，四个角依次是 5、10、10 尖。这里把
这三个数按线宽放大成 10、20、20，末尾添一个 0 给那个尖角。也可用数组写成 `corner([10,20,20,0])`。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([15, 10],[60, 70],[105, 70],[105, 10]) | close() | corner(20) | width(6) | stroke("text");
draw line([135, 10],[180, 70],[225, 70],[225, 10]) | close() | corner([10, 20, 20, 0]) | width(6)
    | stroke("text");
```

<!-- fig corners -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 27 -26 L 48 -54 C 54.63 -62.84, 68.95 -70, 80 -70 L 85 -70 C 96.05 -70, 105 -61.05, 105 -50 L 105 -30 C 105 -18.95, 96.05 -10, 85 -10 L 35 -10 C 23.95 -10, 20.37 -17.16, 27 -26 Z" fill="none" stroke="#f2f7ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 141 -18 L 168 -54 C 174.63 -62.84, 188.95 -70, 200 -70 L 205 -70 C 216.05 -70, 225 -61.05, 225 -50 L 225 -10 L 145 -10 C 139.48 -10, 137.69 -13.58, 141 -18 Z" fill="none" stroke="#f2f7ff" stroke-width="6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两个形状是同一组四个点，左边 `corner(20)` 四角一样，右边连着 10、20、20、0。最后一个角是
尖的：底边与右边在 `[225, 10]` 直接相交，没有补那一段曲线。开口的折线两端不是角，四个点只要
两个数；个数对不上是错误，不按前几个数画。

### 圆与椭圆

手册的 `circle` 把圆心放在当前点，半径从括号里的一个数或 `radius=` 读：旧写法 `circle
(1cm)` 与新写法 `circle[radius=1cm]` 说同一个半径，`at=` 能把圆心挪到别处。这里
`draw circle([40,40],30);` 以 `[40,40]` 为圆心，半径是 30，也可以写成 `draw circle([40,40]) | r(30);`。
`ellipse(@p) | size([@w,@h])` 的两支半轴是宽与高的一半（§2.5）。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw circle([60, 45],32) | fill("track") | stroke("text_dim");
draw ellipse([172, 45]) | size([104, 58]) | fill("track") | stroke("text_dim");
```

<!-- fig round -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<circle cx="60" cy="-45" r="32" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<ellipse cx="172" cy="-45" rx="52" ry="29" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两个形状都从中心量起：`r(32)` 的圆宽高各 64，`size([104, 58])` 的椭圆两支半轴是 52 与 29。

### 弧

`arc([40,40]) | r(30) | from(0) | to(90)` 依次给出圆心、半径、起角和终角。
`to` 比 `from` 大就走逆时针，小就走顺时针，差是多少就走多少，不往一圈上折。手册写作
`arc (0:90:2cm)` 或 `arc[start angle=0, end angle=90]`，方向由同一条规则定
（`pgfcorepathconstruct.code.tex:276`）；手册的起点是当前点，圆心由起点与起角反推，这里把
圆心直接写出来。省略圆心时写 `arc()`，从上一笔的末端起笔；前面没有上一笔就报错。手册 160
页的两条弧都写 `delta angle=-90`。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw arc([72, 45]) | r(34) | from(0) | to(90) | width(5) | stroke("accent") | arrow("end");
draw arc([176, 45]) | r(34) | from(0) | to(-90) | width(5) | stroke("hot") | arrow("end");
```

<!-- fig arc -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 106 -45 A 34 34 0 0 0 77.92 -78.48" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 72 -79 L 88 -72.28 L 88 -85.72 Z" fill="#73d9ff"/>
<path d="M 210 -45 A 34 34 0 0 1 181.92 -11.52" fill="none" stroke="#f2944d" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 176 -11 L 192 -4.28 L 192 -17.72 Z" fill="#f2944d"/>
</svg>
<!-- /fig -->

两条弧都从 0° 起笔。左边终在 90°，逆时针；右边终在 −90°，顺时针，箭头落在下方。
`350 → 10` 是顺时针 340°，要跨 0° 的那 20°，把终点写成 `370`。两角相差一整圈或更多画不
出来：一条 `A` 表达不了整圈，用 `circle`。

### 网格

`grid` 的两个角定框，`step` 定格子的边长，一个数或一对数。横向步长 40、纵向步长 60 写成 `step([40,60])`。线落在步长的整数倍处：
相位挂在语句自己的原点上，和 TikZ 的 `\pgfpathgrid` 一样
（`pgfmanual-en-tikz-paths.tex:669`）。框的角不是步长的整数倍时，那一边就没有线。
网格只画开放线段，不接受 `fill`、`pattern`、`shading`、`shadeangle` 或 `fillrule`；要底色另画一个形状。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw grid([15, 15],[225, 75],30) | stroke("text_dim");
draw rect([15, 15],[225, 75]) | stroke("accent");
```

<!-- fig grid-origin -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 30 -15 L 30 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -15 L 60 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -15 L 90 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -15 L 120 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -15 L 150 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -15 L 180 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -15 L 210 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 15 -30 L 225 -30" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 15 -60 L 225 -60" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<rect x="15" y="-75" width="210" height="60" rx="0" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

竖线落在 30、60、…、210，横线落在 30 与 60，框却在 15、225 与 15、75：四条边上都
没有线。青色的 `rect` 把框描出来，缺口是这条规则的样子。

`phase("corner")` 从两角的最小值起量，同一个框就有边线：

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw grid([15, 15],[225, 75],30) | phase("corner") | stroke("text_dim");
```

<!-- fig grid -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 15 -15 L 15 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 45 -15 L 45 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 75 -15 L 75 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 105 -15 L 105 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 135 -15 L 135 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 165 -15 L 165 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 195 -15 L 195 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 225 -15 L 225 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 15 -15 L 225 -15" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 15 -45 L 225 -45" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 15 -75 L 225 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

竖线八条，横线三条，下边与左边各压着一条。跨度 210 与 60 都是 30 的整数倍，上边与右边
也才有线；框不齐的时候那两条仍要自己描。数据框要四边齐的时候用这个挂法。

一句 `grid` 发若干条线，IR 里没有"网格"这种东西：每条都是 `Item::Line`，各自带这句的
墨。一组线没有单一的路径，`name` 因此写不上去。

`step` 的一项写 0，那一向就不画。手册把两向分开写成 `xstep=` 与 `ystep=`，`ystep=0` 就是
后一种（`pgfmanual-en-tikz-paths.tex:656`）；两向都为 0 就没有线可画，负数的步长也报错。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw grid([15, 15],[110, 75],[40, 0]) | phase("corner") | stroke("text_dim");
draw grid([130, 15],[225, 75],[0, 30]) | phase("corner") | stroke("text_dim");
```

<!-- fig grid-one-way -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 15 -15 L 15 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 55 -15 L 55 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 95 -15 L 95 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130 -15 L 225 -15" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130 -45 L 225 -45" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130 -75 L 225 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

左边三竖，右边三横。框还是 `[15, 15]` 与 `[110, 75]` 那一对角，只是另一向的步长是 0。

### 转弯

`bend` 的两端各有自己的方向。`out` 说起点沿哪个角出去，`in` 说终点那个控制点落在哪一侧，
两个角都从弦量，正数朝行进方向的左边；不写 `in` 时它取 `180 − out`，那就是 `angle` 的对称
弓形。TikZ 把这两个角也叫 `out` 与 `in`，只是默认按绝对角量，加 `relative` 才从弦量
（`tikzlibrarytopaths.code.tex:55`）；这里没有那个开关，一律从弦量。

`in` 换到另一侧，同一对端点就从弓形变成 S 形。`looseness` 只乘控制点离端点的距离：那个
`0.3915` 的系数让 `out` 与 `in` 相差 90° 时正好是一段四分之一圆
（`pgfmanual-en-library-edges.tex:186`）。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([20, 45],[220, 45]) | stroke("text_dim") | width(1) | dash([4,4]);
draw bend([20, 45],[220, 45]) | angle(45) | stroke("text") | width(2);
draw bend([20, 45],[220, 45]) | out(45) | in(-135) | stroke("accent") | width(2);
```

<!-- fig bend -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 20 -45 L 220 -45" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 20 -45 C 75.37 -100.37, 164.63 -100.37, 220 -45" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 20 -45 C 75.37 -100.37, 164.63 10.37, 220 -45" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两条曲线共用一条 200 长的弦。上面那条 `angle(45)` 两端各偏 45°，是对称的弓形；下面那条只把
`in` 换成 `−135`，控制点落到弦的下方，曲线先抬、再落、到最后又抬起来收在端点上。

两端的松紧还可以分开。`outloose` 只乘起点那一臂，`inloose` 只乘终点那一臂，`looseness`
是两端共同的起点值（TikZ 的 `out looseness` / `in looseness`，`pgfmanual-en-library-edges.tex:190`
与 `:194`）。`mindist` 是下限：乘完松紧之后若还不够远，就抬到这个数（TikZ 的 `min distance`，
`:198`；乘法在前、下限在后，`tikzlibrarytopaths.code.tex:204-221`），所以松紧调得很小也仍有
一段看得见的弯。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([16, 32],[90, 32]) | stroke("text_dim") | dash([4,4]);
draw bend([16, 32],[90, 32]) | angle(45) | outloose(2.2) | inloose(0.2) | stroke("accent") | width(2);
draw line([130, 32],[224, 32]) | stroke("text_dim") | dash([4,4]);
draw bend([130, 32],[224, 32]) | angle(45) | looseness(0.12) | stroke("text_dim") | width(2);
draw bend([130, 32],[224, 32]) | angle(45) | looseness(0.12) | mindist(22) | stroke("warm") | width(2);
```

<!-- fig bend-loose -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 16 -32 L 90 -32" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 16 -32 C 61.07 -77.07, 85.9 -36.1, 90 -32" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 130 -32 L 224 -32" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 130 -32 C 133.12 -35.12, 220.88 -35.12, 224 -32" fill="none" stroke="#808ca6" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 130 -32 C 145.56 -47.56, 208.44 -47.56, 224 -32" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

左边那条两臂不一样长：起点那臂 2.2 倍，沿 45° 走出去很远才转弯，左半段因此舒展；终点那臂
只有 0.2 倍，一出门就收进来，右半段陡得多，顶点也就不在正中间。右边两条都是 `looseness(0.12)`，
弦 94 长，臂只有 4.4，灰那条几乎就是直线；`mindist(22)` 把两臂抬到 22，同样两个角度就画出
一段弧。

### 绕回自己

两端写同一个形状，`bend` 画的是一条从边界出去、再落回边界的路径。弦没有长度，`out` 与
`in` 于是不从弦量，改从横轴量：两端各是形状边界上朝那个角的一点，两个控制点沿同样的
两个角伸出去。TikZ 的 `loop` 算的是同一件事，同一个节点写成 `(q.105)` 与 `(q.75)`
（`tikzlibrarytopaths.code.tex:373`）；它的样式另写了松紧 8 与最短 5mm（`:364-370`），控制点
到端点的距离因此是两点之间那条弦的 8 × 0.3915 倍。

```hxs
draw rect([0, 0],[240, 150]) | fill("bg");
draw circle([120, 75],26) | width(1.6) | name("q");
draw bend("q","q") | out(105) | in(75) | looseness(8) | arrow("end") | width(2);
draw bend("q","q") | out(285) | in(255) | looseness(8) | arrow("end") | width(2);
```

<!-- fig loop -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -150 240 150" width="240" height="150">
<rect x="0" y="-150" width="240" height="150" rx="0" fill="#04060a"/>
<circle cx="120" cy="-75" r="26" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 113.27 -100.11 C 102.57 -140.04, 136.29 -140.81, 127.31 -102.43" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 126.73 -100.12 L 133.4 -108.67 L 125.29 -110.87 Z" fill="#f2f7ff"/>
<path d="M 126.73 -49.89 C 137.43 -9.96, 103.71 -9.19, 112.69 -47.57" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 113.27 -49.88 L 106.6 -41.33 L 114.71 -39.13 Z" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

上面那个环从圆的 105° 出去、75° 回来，两个角都是纸上的角，与两点之间的方向无关；下面那个把
两个角换到 285° 与 255°，环挂在另一侧。两个角写成同一个数时两端落在同一处，那句话没有环可画，
报错。

### 抛物线

`parabola` 是一条 `y = x²`：顶点上切线水平，两边各自是一段抛物线。TikZ 的 `parabola` 也把
顶点放在旧的当前点上，被调用的语句因此从上一个点出发
（`pgfmanual-en-tikz-paths.tex:693-705`）。

顶点有三种说法：

- 不写：顶点就是起点。曲线从起点水平出发，一路弯到终点。
- `height`：顶点在弦上方这么高。只写它时落点是弦的中点，这就是 TikZ 的
  `parabola height`（`:762`），它等于 `bendpos(0.5)` 再加一个向上的偏移。
- `apex`：直接给顶点坐标。

`bendpos` 改那个落点：0 在起点，1 在终点（TikZ 的 `bend pos`，`:739`）。它与 `height`
一起用，`apex` 与它们两个只能写一种：前一个说的是一个点，后两个说的是弦上的一个比例。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([16, 20],[76, 56]) | stroke("text_dim") | dash([4,4]);
draw parabola([16, 20],[76, 56]) | stroke("text") | width(2);
draw line([96, 20],[156, 20]) | stroke("text_dim") | dash([4,4]);
draw parabola([96, 20],[156, 20]) | height(42) | stroke("accent") | width(2);
draw line([176, 20],[236, 56]) | stroke("text_dim") | dash([4,4]);
draw parabola([176, 20],[236, 56]) | apex([200, 70]) | stroke("warm") | width(2);
```

<!-- fig parabola-bend -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 16 -20 L 76 -56" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 16 -20 C 36 -20, 56 -32, 76 -56" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 96 -20 L 156 -20" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 96 -20 C 106 -48, 116 -62, 126 -62 C 136 -62, 146 -48, 156 -20" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 176 -20 L 236 -56" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 176 -20 C 184 -53.33, 192 -70, 200 -70 C 212 -70, 224 -65.33, 236 -56" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

虚线是弦。左边那条没写顶点，顶点因此落在起点，曲线从那里水平地出去；中间一条 `height(42)`，
顶点在弦中点上方，两边一样长短；右边一条 `apex` 把顶点放到 (200, 70)，偏在左边，两半因此
一陡一缓。

`bendpos` 让顶点沿着弦走。顶点走到端点上时，抛物线只剩一半，另一半是竖直的收口——手册
`parabola cycle` 那一格（终点绕回起点）画出来的也是这个形状。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([20, 24],[90, 24]) | stroke("text_dim") | dash([4,4]);
draw parabola([20, 24],[90, 24]) | height(40) | stroke("text") | width(2);
draw line([100, 24],[170, 24]) | stroke("text_dim") | dash([4,4]);
draw parabola([100, 24],[170, 24]) | bendpos(0.25) | height(40) | stroke("accent") | width(2);
draw line([176, 24],[230, 24]) | stroke("text_dim") | dash([4,4]);
draw parabola([176, 24],[230, 24]) | bendpos(1) | height(40) | stroke("warm") | width(2);
```

<!-- fig parabola-place -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 20 -24 L 90 -24" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 20 -24 C 31.67 -50.67, 43.33 -64, 55 -64 C 66.67 -64, 78.33 -50.67, 90 -24" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 100 -24 L 170 -24" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 100 -24 C 105.83 -50.67, 111.67 -64, 117.5 -64 C 135 -64, 152.5 -50.67, 170 -24" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 176 -24 L 230 -24" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 176 -24 C 194 -50.67, 212 -64, 230 -64 C 230 -64, 230 -50.67, 230 -24" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

三条弦一样高，`height` 都是 40。左边 `bendpos` 默认中点，顶点在正中；中间 `bendpos(0.25)`
把顶点挪到四分之一处；右边 `bendpos(1)`，顶点在终点正上方，曲线从终点竖直落回来。

两半各是一段二次弧。这里把它写成三阶的形状交给渲染器，曲线过的是抛物线上的点，不是一串
折线凑出来的；`on_path("名字",t)` 取点、`arrow` 挂箭头都照常能用，因为一条 `parabola` 就是一条
路径。`apex` 给的点若不与两端在同一条抛物线上，两半仍是两条抛物线，在接缝处水平相接：
TikZ 对同一个情形只说“结果不是一条抛物线”（`:728`），没有替作者检查。

### 正弦与余弦

`line(@a,sine(@b),cosine(@c))` 从 a 到 b 画四分之一周期的正弦，再从 b 到 c 画四分之一周期的余弦。
`sine` 对应正弦在 `[0, π/2]` 上的部分（`pgfmanual-en-tikz-paths.tex:793-805`），`cosine` 对应余弦的同一段（`:807-819`）。
每一段曲线都缩放到相邻两点之间。

表达式中的 `sin` 和 `cos` 是三角函数。`draw line([0,0],cos(0) | range(3));` 中，`cos(0)` 得到 1，`range` 得到 `[1,2]`。
下图右侧的 `cosine([216,70])` 让路径沿余弦曲线走到终点。函数名与左括号之间可以留空格。
`draw line([0,0],'x' | len() | range(3));` 也到 `[1,2]`，这一次 1 来自文本的长度。

两者的差别在两头：

- `sine` 从最陡处出发，到终点时切线水平。
- `cosine` 从水平处出发，到终点时切线最陡。

虚线是弦。左边一条 `sine`，起头比弦陡；右边一条 `cosine`，平着出去，越走越陡。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([16, 20],[96, 70]) | stroke("text_dim") | dash([4,4]);
draw line([16, 20],sine([96, 70])) | stroke("text") | width(2);
draw line([136, 20],[216, 70]) | stroke("text_dim") | dash([4,4]);
draw line([136, 20],cosine([216, 70])) | stroke("accent") | width(2);
```

<!-- fig sine-steps -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 16 -20 L 96 -70" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 16 -20 C 42.08 -45.6, 67.04 -70, 96 -70" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 136 -20 L 216 -70" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 136 -20 C 164.96 -20, 189.92 -44.4, 216 -70" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

把 `sine` 与 `cosine` 交替写，得到整条正弦：`sine` 落在峰或谷上（它的终点水平），下一段 `cosine`
从那里平着出发。第二张图上两周期就是这么拼的，每个峰与谷都圆，过零点没有折角——因为它
是一条路径，不是几条各自起笔的线，所以 `dash` 一路排下去、`name` 与 `arrow` 也照常。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([1, 45],[239, 45]) | stroke("text_dim") | width(1);
draw line([10, 45],sine([65, 70]),cosine([120, 45]),sine([175, 20]),cosine([230, 45])) | stroke("warm")
    | width(2);
```

<!-- fig sine-wave -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 1 -45 L 239 -45" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 10 -45 C 27.93 -57.8, 45.09 -70, 65 -70 C 84.91 -70, 102.07 -57.8, 120 -45 C 137.93 -32.2, 155.09 -20, 175 -20 C 194.91 -20, 212.07 -32.2, 230 -45" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

接的顺序不能反。`sine` 与 `cosine` 在接缝处都朝目标走，但一个是"从最陡到水平"、一个是"从水平
到最陡"：接反了，前一段还在往上、后一段已经在往下，接缝处就出一个角。

正弦不是多项式，三次贝塞尔没有精确的写法。这里用的是 PGF 的两个系数（`.326`、`.512`、
`.638`，`basiclayer/pgfcorepathconstruct.code.tex:1339-1341`），与 TikZ 画的曲线重合；离精确
的四分之一正弦，在参数中点处差不到宽度的百分之二。抛物线有精确的二次弧，正弦没有，这是
两件事的分别。

一段只能指定一种走法。写 `sine(cosine([1,1]))` 或 `sine(hv([1,1]))` 都会报错。
`wave` 沿直线撒、`corner` 磨两条直边的夹角，都与 `sine` / `cosine` 说不到一起，写在同一句里
会报错。`corner(0)` 或全零列表不磨角，可以与 `sine` / `cosine` 同写。

### 直角拐弯

`vh` 与 `hv` 也接收这一段的终点。`line(@a,vh(@b))` 先竖后横，`line(@a,hv(@b))` 先横后竖
（`pgfmanual-en-tikz-paths.tex:278-305`）。拐点由两端算出来，`vh` 取起点的横坐标与终点的
纵坐标，`hv` 反过来，所以只写两个端就够了。

虚线是两点之间的弦。左边先竖后横，右边先横后竖。

```hxs
draw rect([0, 0],[240, 100]) | fill("bg");
draw line([16, 20],[96, 76]) | stroke("text_dim") | dash([4,4]);
draw line([16, 20],vh([96, 76])) | stroke("text") | width(2);
draw line([144, 20],[224, 76]) | stroke("text_dim") | dash([4,4]);
draw line([144, 20],hv([224, 76])) | stroke("accent") | width(2);
```

<!-- fig turn-directions -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -100 240 100" width="240" height="100">
<rect x="0" y="-100" width="240" height="100" rx="0" fill="#04060a"/>
<path d="M 16 -20 L 96 -76" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 16 -20 L 16 -76 L 96 -76" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 144 -20 L 224 -76" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 144 -20 L 224 -20 L 224 -76" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

几步连着写就是横竖相间的一条折线，每个拐点都自己算，不用把角写出来。拐过的线仍是一条
路径，`dash`、`name`、`arrow` 照常。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([16, 16],hv([66, 70]),hv([116, 16]),hv([166, 70]),hv([216, 16])) | stroke("warm") | width(2);
```

<!-- fig turn-stair -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 16 -16 L 66 -16 L 66 -70 L 116 -70 L 116 -16 L 166 -16 L 166 -70 L 216 -70 L 216 -16" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

拐点还决定线从形状的哪一侧进出。从形状出发时，先走的那条边就是它出去的那一侧；停在形状
上时，进来的那一条决定落在哪一侧——`"r" hv …` 从东边出去，`… hv "b"` 落在 b 的南边。

拐点用的是纸上的横与竖，不是组的横与竖：组转过 90°，`hv` 仍是先横后竖，因为在 TikZ 里这
两个操作拿的是画布坐标（`tikz.code.tex:2881-2905`）。

### 区间括号

`brace` 在两点之间画一个区间括号：两端各是一个四分之一弯，中间平走，半路折出一个尖。尖比
弦高 `amp`（默认 10），`aspect` 说尖落在弦的几分之几处（默认一半），`mirror` 把尖翻到
另一侧。TikZ 的 `brace` 是一个 decoration（`pgfmanual-en-library-decorations.tex:423`），
这里是一条语句：它画的就是这条路径，不往上面撒别的东西。

几何与 PGF 的 `brace` 装饰同一套（`pgflibrarydecorations.pathreplacing.code.tex:140-176`）：
四条曲线、两段直线，两个肩各 `amp` 宽。弦短到放不下两个 `amp` 时，两个肩缩到各自那段长度的
一半，括号因此变扁，不会对折起来。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([20, 32],[110, 32]) | stroke("text_dim") | dash([4,4]);
draw brace([20, 32],[110, 32]) | amp(18) | stroke("accent") | width(1.6);
draw line([130, 32],[220, 32]) | stroke("text_dim") | dash([4,4]);
draw brace([130, 32],[220, 32]) | amp(18) | aspect(0.35) | stroke("warm") | width(1.6);
```

<!-- fig brace -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 20 -32 L 110 -32" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 20 -32 C 22.7 -37.4, 29 -41, 38 -41 L 47 -41 C 56 -41, 62.3 -44.6, 65 -50 C 67.7 -44.6, 74 -41, 83 -41 L 92 -41 C 101 -41, 107.3 -37.4, 110 -32" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 130 -32 L 220 -32" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 130 -32 C 132.36 -37.4, 137.88 -41, 145.75 -41 L 145.75 -41 C 153.62 -41, 159.14 -44.6, 161.5 -50 C 164.2 -44.6, 170.5 -41, 179.5 -41 L 202 -41 C 211 -41, 217.3 -37.4, 220 -32" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两条虚线是弦，两个括号的 `amp` 都是 18。左边尖在正中，是默认的 `aspect(0.5)`；右边
`aspect(0.35)`，尖往前挪了，括号的两半因此一长一短。尖朝行进方向的左边，`mirror` 让它朝
另一边。

### 锯齿

`zigzag` 把一条路径换成沿它走的一圈锯齿。齿距 10pt、齿尖离路径上下各 2.5pt，这两个数是
PGF 给一切装饰的初值（`pgfmoduledecorations.code.tex:41-42`）。TikZ 那边要写三样：`decorate`、
`decoration=zigzag`，还要加载 `decorations.pathmorphing`（`pgfmanual-en-tikz-actions.tex:1432-1440`）；
这里在路径后接 `| zigzag()`。

换的是路径本身，不是另画一层，所以描边、填充与箭头都落在齿上。下面两个矩形同角同尺寸，第二
个多写一个 `zigzag`。手册第 189 页那张画的也是这样两遍。

```hxs
draw rect([0, 0],[180, 120]) | stroke("text_dim") | width(1);
draw rect([0, 0],[180, 120]) | zigzag() | stroke("warm") | width(1.6);
```

<!-- fig zigzag -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-6.07 -126.07 192.14 132.14" width="192.1438" height="132.1438">
<rect x="0" y="-120" width="180" height="120" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 5.27 -5.27 L 15.82 5.27 L 26.36 -5.27 L 36.9 5.27 L 47.45 -5.27 L 57.99 5.27 L 68.53 -5.27 L 79.08 5.27 L 89.62 -5.27 L 100.17 5.27 L 110.71 -5.27 L 121.25 5.27 L 131.8 -5.27 L 142.34 5.27 L 152.88 -5.27 L 163.43 5.27 L 173.97 -5.27 L 185.27 -4.52 L 174.73 -15.06 L 185.27 -25.6 L 174.73 -36.15 L 185.27 -46.69 L 174.73 -57.24 L 185.27 -67.78 L 174.73 -78.32 L 185.27 -88.87 L 174.73 -99.41 L 185.27 -109.95 L 179.5 -114.73 L 168.96 -125.27 L 158.41 -114.73 L 147.87 -125.27 L 137.33 -114.73 L 126.78 -125.27 L 116.24 -114.73 L 105.7 -125.27 L 95.15 -114.73 L 84.61 -125.27 L 74.06 -114.73 L 63.52 -125.27 L 52.98 -114.73 L 42.43 -125.27 L 31.89 -114.73 L 21.34 -125.27 L 10.8 -114.73 L 0.26 -125.27 L 5.27 -109.71 L -5.27 -99.17 L 5.27 -88.63 L -5.27 -78.08 L 5.27 -67.54 L -5.27 -56.99 L 5.27 -46.45 L -5.27 -35.91 L 5.27 -25.36 L -5.27 -14.82 L 0 -9.55 L 0 -0 Z" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

齿从四分之一段处起，偏到行进方向的左边，此后每半段换一边。剩不足半段时回到路径上，直接
走到端点，所以末段可能是一小截直线。齿跨过拐角时按它所在那一段的切向偏，横竖两条边相接的
地方斜着切过去一格，图的右下角就是这一处。长度为零的路径照原样留着。

## 描边

手册第 15 章问的是路径画好之后拿它做什么：线宽、颜色、虚线、箭头、端头、拐角、填充。
这里每个语句自带墨，这些是语句上的键（§2.3），不写在路径中间。卡片依次是：墨是什么颜色、
线有多粗、端头怎么收、接头连成什么样、尖能伸多长、虚线怎么排、一条线怎么画成两层、箭头
落在哪。

### 颜色

`stroke` 和 `fill` 可用调色板名、`"#rrggbb"`、`"#rrggbbaa"` 或四项颜色数组（§2.3）。
`alpha("accent",0.5)` 把 `accent` 的不透明度设为一半，底下的颜色透出来。
`opacity` 同时作用于描边和填充。图元、组和 `alpha` 的不透明度都取 0 到 1，含两端。
若 `@a` 可能越界，写 `opacity(@a | clamp(0,1))`。直接传入越界值会报错。
手册的 `red!50` 把红色与等量的白色混合，
对应 `mix("#ff0000","#ffffff",0.5)`（§2.9.3）。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw rect([14, 20],[62, 70]) | fill("accent");
draw rect([70, 20],[118, 70]) | fill(alpha("accent",0.5));
draw rect([126, 20],[174, 70]) | fill("accent") | stroke("text") | width(2);
draw rect([182, 20],[230, 70]) | fill("accent") | stroke("text") | width(2) | opacity(0.5);
```

<!-- fig ink -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<rect x="14" y="-70" width="48" height="50" rx="0" fill="#73d9ff"/>
<rect x="70" y="-70" width="48" height="50" rx="0" fill="#73d9ff80"/>
<rect x="126" y="-70" width="48" height="50" rx="0" fill="#73d9ff" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<rect x="182" y="-70" width="48" height="50" rx="0" fill="#73d9ff80" stroke="#f2f7ff80" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

前两个只有填充：第一个是满的，第二个压到一半。后两个都带描边，第四个的 `opacity(0.5)`
让白边与青面一起淡，边框跟着变成灰的；只写 `stroke(alpha("text",0.5))` 则只淡边框，面仍是满的。

### 线宽

`width` 是描边的粗细，缺省 1。描边以路径为中线，两边各摊半个线宽：盒子边上压一条 8 宽
的墨，盒子外沿比坐标多出 4，里面的面也退进 4。TikZ 的 `line width` 初始 0.4pt
（`pgfmanual-en-tikz-actions.tex:200`）。

它另有七个名字，从 `ultra-thin` 到 `ultra-thick`，每个是一个固定的数（`tikz.code.tex:1577`
起）：0.1、0.2、0.4、0.6、0.8、1.2、1.6pt。`width("thick")` 用 0.8pt，换算成逻辑像素为
`width(1.6870072)`。两种写法输出相同的 SVG。TikZ 把这些名字写成裸词（`\draw[thick]`），
这里把名字作为字符串交给 `width`，多词的名字用连字符分隔，如 `width("ultra-thick")`。

线宽是绝对长度，`scale` 只乘坐标与几何，不乘墨，所以同一个 8 宽的边套在多大的盒子上都
一样粗。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw rect([40, 18],[200, 72]) | fill("track") | stroke("text") | width(8);
draw rect([40, 18],[200, 72]) | stroke("text_dim") | width(1) | dash([4,4]);
```

<!-- fig width -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<rect x="40" y="-72" width="160" height="54" rx="0" fill="#73d9ff29" stroke="#f2f7ff" stroke-width="8" stroke-miterlimit="10"/>
<rect x="40" y="-72" width="160" height="54" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

那条虚线就是路径本身，画在墨的中间：往外 4 是外沿，往里 4 是面开始的地方。

七个名字排在一起，最细的 0.1pt 与最粗的 1.6pt 相差十六倍。

```hxs
draw rect([0, 0],[240, 96]) | fill("bg");
draw line([14, 88],[110, 88]) | width("ultra-thin") | stroke("text");
draw line([14, 76],[110, 76]) | width("very-thin") | stroke("text");
draw line([14, 64],[110, 64]) | width("thin") | stroke("text");
draw line([14, 52],[110, 52]) | width("semithick") | stroke("text");
draw line([14, 40],[110, 40]) | width("thick") | stroke("text");
draw line([14, 28],[110, 28]) | width("very-thick") | stroke("text");
draw line([14, 16],[110, 16]) | width("ultra-thick") | stroke("text");
draw text([118, 91],"ultra-thin") | size(8);
draw text([118, 79],"very-thin") | size(8);
draw text([118, 67],"thin") | size(8);
draw text([118, 55],"semithick") | size(8);
draw text([118, 43],"thick") | size(8);
draw text([118, 31],"very-thick") | size(8);
draw text([118, 19],"ultra-thick") | size(8);
```

<!-- fig widths -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -99 240 99" width="240" height="99">
<rect x="0" y="-96" width="240" height="96" rx="0" fill="#04060a"/>
<path d="M 14 -88 L 110 -88" fill="none" stroke="#f2f7ff" stroke-width="0.21" stroke-miterlimit="10"/>
<path d="M 14 -76 L 110 -76" fill="none" stroke="#f2f7ff" stroke-width="0.42" stroke-miterlimit="10"/>
<path d="M 14 -64 L 110 -64" fill="none" stroke="#f2f7ff" stroke-width="0.84" stroke-miterlimit="10"/>
<path d="M 14 -52 L 110 -52" fill="none" stroke="#f2f7ff" stroke-width="1.27" stroke-miterlimit="10"/>
<path d="M 14 -40 L 110 -40" fill="none" stroke="#f2f7ff" stroke-width="1.69" stroke-miterlimit="10"/>
<path d="M 14 -28 L 110 -28" fill="none" stroke="#f2f7ff" stroke-width="2.53" stroke-miterlimit="10"/>
<path d="M 14 -16 L 110 -16" fill="none" stroke="#f2f7ff" stroke-width="3.37" stroke-miterlimit="10"/>
<text x="118" y="-91" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">ultra-thin</text>
<text x="118" y="-79" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">very-thin</text>
<text x="118" y="-67" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">thin</text>
<text x="118" y="-55" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">semithick</text>
<text x="118" y="-43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">thick</text>
<text x="118" y="-31" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">very-thick</text>
<text x="118" y="-19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">ultra-thick</text>
</svg>
<!-- /fig -->

七条线一样长，标签一样大，唯一的差别是 `width`。

### 端头

`cap` 管一条描边的两个端点，三个值。`butt` 停在端点上；`rect` 与 `round` 各探出半个
线宽，一个切方角，一个收半圆。TikZ 的三个词一样（`pgfmanual-en-tikz-actions.tex:276`），
不写是 `butt`。闭合的路径没有端点，`line(@points) | close()`、`rect`、`circle`、`ellipse` 上写它
也不变样。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([80, 4],[80, 78]) | stroke("text_dim");
draw line([160, 4],[160, 78]) | stroke("text_dim");
draw line([80, 66],[160, 66]) | width(18) | cap("round") | stroke("text");
draw line([80, 40],[160, 40]) | width(18) | stroke("text");
draw line([80, 14],[160, 14]) | width(18) | cap("rect") | stroke("text");
```

<!-- fig caps -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 80 -4 L 80 -78" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 160 -4 L 160 -78" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -66 L 160 -66" fill="none" stroke="#f2f7ff" stroke-width="18" stroke-linecap="round" stroke-miterlimit="10"/>
<path d="M 80 -40 L 160 -40" fill="none" stroke="#f2f7ff" stroke-width="18" stroke-miterlimit="10"/>
<path d="M 80 -14 L 160 -14" fill="none" stroke="#f2f7ff" stroke-width="18" stroke-linecap="square" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

三条线一样长、一样粗，两个端点都在那两条细竖线上。中间那条 `butt` 正好停在线上；上下
两条各越过它 9（半个线宽），差别只在末端是方角还是半圆。手册 175 页的 `line cap` 图是
同一件事：`(0,1) -- +(1,0)` 配 `line width=10pt`，三条上下排开，路径本身用一条 1pt 的白线
画在条子上；这里的记号是两条细竖线，画在条子底下，只从空隙里露出来。

### 接头

一条语句里的拐角由 `line_join` 定，三个值。`miter` 把两条边的外沿延长到相交，尖角因此伸到
顶点之外；`round` 在顶点放一个半径半个线宽的圆；`bevel` 在两个外角之间切一刀。不写是
`miter`，与 TikZ 的 `line join` 的初始值相同（`pgfmanual-en-tikz-actions.tex:294`）。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([15, 13],[45, 66],[75, 13]) | width(16) | line_join("round") | stroke("text");
draw line([90, 13],[120, 66],[150, 13]) | width(16) | line_join("bevel") | stroke("text");
draw line([165, 13],[195, 66],[225, 13]) | width(16) | stroke("text");
```

<!-- fig joints -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 15 -13 L 45 -66 L 75 -13" fill="none" stroke="#f2f7ff" stroke-width="16" stroke-linejoin="round"/>
<path d="M 90 -13 L 120 -66 L 150 -13" fill="none" stroke="#f2f7ff" stroke-width="16" stroke-linejoin="bevel"/>
<path d="M 165 -13 L 195 -66 L 225 -13" fill="none" stroke="#f2f7ff" stroke-width="16" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

三条 V 形都是 60 宽，相隔 75（1.25 厘米），线宽 16。手册 175 页那张 `line join` 的图是同一个
形状：`(0,0) -- ++(.5,1) -- ++(.5,-1)` 配 `line width=10pt`，三条底端挤在一起；这里的线宽取
到刚好让它们相接。右边 miter 那条在顶点比另两条多伸出 8 像素。

`corner` 与 `line_join` 都落在拐角上，改的不是同一处。`corner` 把顶点沿两条边各退一段，换掉
的是路径本身，填色与描边都走那条新路径；`line_join` 不动路径，只改描边的外沿。两个键也能落在
`rect` 上：`corner(8)` 是盒子的角变成弧，`line_join("round")` 是方盒子描边时外侧的角磨圆。

### 尖角

`miter` 的尖伸多远只看角度，不看线宽：顶点到尖的距离是半个线宽除以半角的正弦，倍数就是
`1 / sin(半角)`。倍数越过了上限就退成 `bevel`，尖被一条直线切掉。上限是 `miterlimit`，
TikZ 的 `miter limit`，初始值 10（`pgfmanual-en-tikz-actions.tex:307`）；SVG 的默认是 4，
所以每条 miter 描边都把这个数写出来。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([50, 5.2],[150, 16.6],[50, 28]) | width(4) | stroke("text");
draw line([50, 40],[150, 47.2],[50, 54.4]) | width(4) | stroke("text");
draw line([50, 66.4],[150, 73.6],[50, 80.8]) | width(4) | stroke("text") | miterlimit(25);
```

<!-- fig miter -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 50 -5.2 L 150 -16.6 L 50 -28" fill="none" stroke="#f2f7ff" stroke-width="4" stroke-miterlimit="10"/>
<path d="M 50 -40 L 150 -47.2 L 50 -54.4" fill="none" stroke="#f2f7ff" stroke-width="4" stroke-miterlimit="10"/>
<path d="M 50 -66.4 L 150 -73.6 L 50 -80.8" fill="none" stroke="#f2f7ff" stroke-width="4" stroke-miterlimit="25"/>
</svg>
<!-- /fig -->

三条折线一样粗，都从左边折回来，半角依次是 6.5°、4.1°、4.1°。第一条的倍数 8.8，在 10 之内，
尖留着，伸出顶点右边 18；第二条的倍数 14，越过 10，那一截切平，末端是一条短竖线；第三条与
第二条同形，上限调到 25，尖又长出来，伸出 28。

那个 8.8 倍的尖，浏览器按自己的默认会切平（PGF 的 SVG 后端也为这个原因把上限写出来，
`systemlayer/pgfsys-dvisvgm.def:30`）。手册 175 页那半张图是两条一样的浅 V，一条按默认上限、一条 `miter limit=25`；这里把三种情形排成一列：
8.8 留着、14 切平、14 调上限之后又留住。

### 虚线

`dash` 取一串长度，画一段、空一段，交替着沿整条路径重复到尽头。TikZ 写成
`dash pattern=on 20pt off 10pt`（`pgfmanual-en-tikz-actions.tex:326`）；"on" 与 "off" 说的
是位置——第一个、第三个是画的，第二个、第四个是不画的——所以这里只写数，`dash([20,10])` 就是
那一条。多于一对也行，`dash([20,10,4,10,6,10])` 是三段画、三段空。`dash("solid")` 关掉。

它另有十二个名字（`tikz.code.tex:1584` 起）：`dotted` 与 `dashed` 各三档疏密，`dash-dot` 是
一划一点，`dash-dot-dot` 是一划两点。名字给出的是长度：`dash("dashed")` 与
`dash([6.32626,6.32626])` 是同一条虚线。

那几个带点的图案拿线宽当点长——`dotted` 是 `on \pgflinewidth off 2pt`——所以 `width` 先读，
`dash` 后读，同一条语句里换个线宽，点就跟着变大。

`dashphase` 把图案的起点往路径里挪，TikZ 的 `dash phase`（`:340`）。挪 10 之后，开头那段
短划只剩 10；挪 20 正好挪进空档，线从一段空开始。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([20, 66],[220, 66]) | dash([20,10]) | width(3) | stroke("text");
draw line([20, 45],[220, 45]) | dash([20,10]) | dashphase(10) | width(3) | stroke("text");
draw line([20, 24],[220, 24]) | dash([20,10]) | dashphase(20) | width(3) | stroke("text");
```

<!-- fig phase -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 20 -66 L 220 -66" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 10" stroke-miterlimit="10"/>
<path d="M 20 -45 L 220 -45" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 10" stroke-dashoffset="10" stroke-miterlimit="10"/>
<path d="M 20 -24 L 220 -24" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 10" stroke-dashoffset="20" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

三条都是 200 长、图案 30，相位依次是 0、10、20。第一条从短划的头开始，第二条开头只剩半段，
第三条开头是那 10 的空档。

图案不按端点伸缩：200 长的线配 30 的图案，六整段之后剩 20，最后那段短划在路径的尽头被切短。
`dashexpand` 改这一处，短划保持写下的长度，空档分掉剩下的长度。TikZ 的 `dash expand off`
（`pgfmanual-en-tikz-actions.tex:364`）。

图案同时挪了一段画：不写 `dashphase` 时，路径从一段空档起，末尾也落在一段空档里。它只对
一段画、一段空的图案有效，`dash([20,10,4,10])` 报错。

```hxs
draw rect([0, 0],[240, 96]) | fill("bg");
draw line([20, 76],[215, 76]) | dash([20,10]) | width(3) | stroke("text_dim");
draw line([20, 58],[215, 58]) | dash([20,10]) | dashexpand() | width(3) | stroke("text");
draw line([20, 34],[205, 34]) | dash([20,10]) | width(3) | stroke("text_dim");
draw line([20, 16],[205, 16]) | dash([20,10]) | dashexpand() | width(3) | stroke("text");
```

<!-- fig expand -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -96 240 96" width="240" height="96">
<rect x="0" y="-96" width="240" height="96" rx="0" fill="#04060a"/>
<path d="M 20 -76 L 215 -76" fill="none" stroke="#808ca6" stroke-width="3" stroke-dasharray="20 10" stroke-miterlimit="10"/>
<path d="M 20 -58 L 215 -58" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 10.71" stroke-dashoffset="20" stroke-miterlimit="10"/>
<path d="M 20 -34 L 205 -34" fill="none" stroke="#808ca6" stroke-width="3" stroke-dasharray="20 10" stroke-miterlimit="10"/>
<path d="M 20 -16 L 205 -16" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 14.17" stroke-dashoffset="20" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

上面一对是 195 长，下面一对是 185 长。不写 `dashexpand` 的两条，末段短划被路径的尽头切到
15 与 5；写了的每段都是 20，空档各是 10.71 与 14.17。

一条语句是一条路径，图案沿整条走。折线在拐角处不停表，转角落在哪一段就画哪一段，那一段
跟着弯过去。要让图案在角上正好接上，只能挑一个与路径长相配的图案，或者把角写成两句。

端头取圆时短划变成点：`dash([0.5,8])` 配 `cap("round")`，线宽 4 就是直径 4 的点，隔 8 一个。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([20, 78],[220, 78]) | dash([20,10]) | width(3) | stroke("text");
draw line([20, 48],[116, 20],[212, 48]) | dash([20,10]) | width(3) | stroke("text");
draw line([20, 10],[220, 10]) | dash([0.5,8]) | width(4) | cap("round") | stroke("text");
```

<!-- fig dash -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 20 -78 L 220 -78" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 10" stroke-miterlimit="10"/>
<path d="M 20 -48 L 116 -20 L 212 -48" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 10" stroke-miterlimit="10"/>
<path d="M 20 -10 L 220 -10" fill="none" stroke="#f2f7ff" stroke-width="4" stroke-dasharray="0.5 8" stroke-linecap="round" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

十二个名字与 `solid` 排成一列，都是 2 宽的线、都长 110，点的疏密、划的长短、点划的间隔各不
相同。

```hxs
draw rect([0, 0],[240, 196]) | fill("bg");
draw line([10, 186],[120, 186]) | dash("solid") | width(2) | stroke("text");
draw line([10, 171],[120, 171]) | dash("dotted") | width(2) | stroke("text");
draw line([10, 156],[120, 156]) | dash("densely-dotted") | width(2) | stroke("text");
draw line([10, 141],[120, 141]) | dash("loosely-dotted") | width(2) | stroke("text");
draw line([10, 126],[120, 126]) | dash("dashed") | width(2) | stroke("text");
draw line([10, 111],[120, 111]) | dash("densely-dashed") | width(2) | stroke("text");
draw line([10, 96],[120, 96]) | dash("loosely-dashed") | width(2) | stroke("text");
draw line([10, 81],[120, 81]) | dash("dash-dot") | width(2) | stroke("text");
draw line([10, 66],[120, 66]) | dash("densely-dash-dot") | width(2) | stroke("text");
draw line([10, 51],[120, 51]) | dash("loosely-dash-dot") | width(2) | stroke("text");
draw line([10, 36],[120, 36]) | dash("dash-dot-dot") | width(2) | stroke("text");
draw line([10, 21],[120, 21]) | dash("densely-dash-dot-dot") | width(2) | stroke("text");
draw line([10, 6],[120, 6]) | dash("loosely-dash-dot-dot") | width(2) | stroke("text");
draw text([128, 189],"solid") | size(8);
draw text([128, 174],"dotted") | size(8);
draw text([128, 159],"densely-dotted") | size(8);
draw text([128, 144],"loosely-dotted") | size(8);
draw text([128, 129],"dashed") | size(8);
draw text([128, 114],"densely-dashed") | size(8);
draw text([128, 99],"loosely-dashed") | size(8);
draw text([128, 84],"dash-dot") | size(8);
draw text([128, 69],"densely-dash-dot") | size(8);
draw text([128, 54],"loosely-dash-dot") | size(8);
draw text([128, 39],"dash-dot-dot") | size(8);
draw text([128, 24],"densely-dash-dot-dot") | size(8);
draw text([128, 9],"loosely-dash-dot-dot") | size(8);
```

<!-- fig dashes -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -197 240 197" width="240" height="197">
<rect x="0" y="-196" width="240" height="196" rx="0" fill="#04060a"/>
<path d="M 10 -186 L 120 -186" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 10 -171 L 120 -171" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="2 4.22" stroke-miterlimit="10"/>
<path d="M 10 -156 L 120 -156" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="2 2.11" stroke-miterlimit="10"/>
<path d="M 10 -141 L 120 -141" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="2 8.44" stroke-miterlimit="10"/>
<path d="M 10 -126 L 120 -126" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 6.33" stroke-miterlimit="10"/>
<path d="M 10 -111 L 120 -111" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 4.22" stroke-miterlimit="10"/>
<path d="M 10 -96 L 120 -96" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 12.65" stroke-miterlimit="10"/>
<path d="M 10 -81 L 120 -81" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 4.22 2 4.22" stroke-miterlimit="10"/>
<path d="M 10 -66 L 120 -66" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 2.11 2 2.11" stroke-miterlimit="10"/>
<path d="M 10 -51 L 120 -51" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 8.44 2 8.44" stroke-miterlimit="10"/>
<path d="M 10 -36 L 120 -36" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 4.22 2 4.22 2 4.22" stroke-miterlimit="10"/>
<path d="M 10 -21 L 120 -21" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 2.11 2 2.11 2 2.11" stroke-miterlimit="10"/>
<path d="M 10 -6 L 120 -6" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 8.44 2 8.44 2 8.44" stroke-miterlimit="10"/>
<text x="128" y="-189" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">solid</text>
<text x="128" y="-174" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">dotted</text>
<text x="128" y="-159" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">densely-dotted</text>
<text x="128" y="-144" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">loosely-dotted</text>
<text x="128" y="-129" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">dashed</text>
<text x="128" y="-114" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">densely-dashed</text>
<text x="128" y="-99" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">loosely-dashed</text>
<text x="128" y="-84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">dash-dot</text>
<text x="128" y="-69" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">densely-dash-dot</text>
<text x="128" y="-54" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">loosely-dash-dot</text>
<text x="128" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">dash-dot-dot</text>
<text x="128" y="-24" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">densely-dash-dot-dot</text>
<text x="128" y="-9" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">loosely-dash-dot-dot</text>
</svg>
<!-- /fig -->

上面一条与中间那条都是 200 长，图案都是 30。上面那条末端落在短划的尽头，中间那条的两段
各 100，拐角落在第三段短划的中间，所以那一段是弯的。下面一条的短划只有 0.5，圆端头把两端
各补出 2，一个个点之间空 8。

### 双线

`double` 给这条描边一个芯，`stroke` 是边框。路径画两遍：先按三倍线宽描一遍 `stroke`，
再用 `double` 的颜色在中间描一遍原线宽，剩下的是边框、芯、边框各一个线宽。芯取背景色
是两条平行线；边框取背景色、芯取字色是一条带边的线，它压在别的线上时，别的线会在它两侧
断开一段。

写 `double("none")` 会关闭双线，保留单道 `stroke`。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw circle([57, 45],32) | width(3) | double("bg") | stroke("text");
draw line([120, 78],[230, 18]) | width(2) | stroke("text_dim");
draw line([120, 18],[230, 78]) | width(3) | double("text") | stroke("bg");
```

<!-- fig doubled -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<circle cx="57" cy="-45" r="32" fill="none" stroke="#f2f7ff" stroke-width="9" stroke-miterlimit="10"/>
<circle cx="57" cy="-45" r="32" fill="none" stroke="#04060a" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 120 -78 L 230 -18" fill="none" stroke="#808ca6" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 120 -18 L 230 -78" fill="none" stroke="#04060a" stroke-width="9" stroke-miterlimit="10"/>
<path d="M 120 -18 L 230 -78" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

左边那个圆是一句：外圈与内圈之间那道空就是芯。右边两条对角线在中间相交，亮的从暗的
上面过去，暗的那条在它两侧断开，那是 `stroke("bg")` 的边框。手册 178 页用两幅图讲同一件事：
一个闭合的平滑路径（两层轮廓）与一对交叉线（红芯白边）。那里的芯宽归 `double distance`，
TikZ 初值是 0.6pt；这里用 `core` 写芯宽，省略时取 `width`，见下一节。

### 芯宽

`core` 说第二遍描多宽，也就是芯的宽度。第一遍按 `2 × width + core` 描，两边各留一个
`width` 作边框。不写 `core` 时它等于 `width`，芯与边框各占一个线宽，整条三倍宽。芯比线宽
细时边框显得厚；芯比线宽粗时，中间是一条宽带，两旁只剩两道细线。TikZ 把这个数叫 `double
distance`（`pgfmanual-en-tikz-actions.tex:552`），它数的也是第二遍的厚度，不是两条线之间的
空当，PGF 初值是 0.6pt。这里省略 `core` 时取 `width`，不采用 PGF 的初值。

下面三条是同一条四分之一弧，线宽与芯宽依次是 4 与 4、4 与 1、1 与 12。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw arc([46, 30]) | r(32) | from(180) | to(90) | width(4) | double("bg") | stroke("text");
draw arc([120, 30]) | r(32) | from(180) | to(90) | width(4) | double("bg") | core(1) | stroke("text");
draw arc([194, 30]) | r(32) | from(180) | to(90) | width(1) | double("bg") | core(12) | stroke("text");
```

<!-- fig core -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 14 -30 A 32 32 0 0 1 46 -62" fill="none" stroke="#f2f7ff" stroke-width="12" stroke-miterlimit="10"/>
<path d="M 14 -30 A 32 32 0 0 1 46 -62" fill="none" stroke="#04060a" stroke-width="4" stroke-miterlimit="10"/>
<path d="M 88 -30 A 32 32 0 0 1 120 -62" fill="none" stroke="#f2f7ff" stroke-width="9" stroke-miterlimit="10"/>
<path d="M 88 -30 A 32 32 0 0 1 120 -62" fill="none" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 162 -30 A 32 32 0 0 1 194 -62" fill="none" stroke="#f2f7ff" stroke-width="14" stroke-miterlimit="10"/>
<path d="M 162 -30 A 32 32 0 0 1 194 -62" fill="none" stroke="#04060a" stroke-width="12" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

三条弧的半径都是 32，起止角都是 180 到 90，整条宽度依次是 12、9、14，都是 `2 × 线宽 + 芯`。
第二条的芯只有 1，两道 4 宽的边框之间只隔 1；第三条线宽 1、芯 12，芯比边框宽，两条细线之间
是一道 12 宽的带。

同一个厚度还可以量另一处：两条线的中心之间。`centers` 数的是这个距离，减掉线宽才是芯
（TikZ 的 `double distance between line centers`，`pgfmanual-en-tikz-actions.tex:563`）。
手册拿一个固定的中心距配五种线宽，看芯怎么跟着细；这里两列各三条，左列芯固定 10、线宽从
1 到 3，中心距跟着从 11 变到 13；右列中心距固定 12，芯跟着从 11 细到 9。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([16, 15],[100, 15]) | width(1) | double("track") | core(10) | stroke("text");
draw line([16, 45],[100, 45]) | width(3) | double("track") | core(10) | stroke("text");
draw line([16, 75],[100, 75]) | width(5) | double("track") | core(10) | stroke("text");
draw line([140, 15],[224, 15]) | width(1) | double("track") | centers(12) | stroke("text");
draw line([140, 45],[224, 45]) | width(3) | double("track") | centers(12) | stroke("text");
draw line([140, 75],[224, 75]) | width(5) | double("track") | centers(12) | stroke("text");
```

<!-- fig core-centers -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 16 -15 L 100 -15" fill="none" stroke="#f2f7ff" stroke-width="12" stroke-miterlimit="10"/>
<path d="M 16 -15 L 100 -15" fill="none" stroke="#73d9ff29" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 16 -45 L 100 -45" fill="none" stroke="#f2f7ff" stroke-width="16" stroke-miterlimit="10"/>
<path d="M 16 -45 L 100 -45" fill="none" stroke="#73d9ff29" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 16 -75 L 100 -75" fill="none" stroke="#f2f7ff" stroke-width="20" stroke-miterlimit="10"/>
<path d="M 16 -75 L 100 -75" fill="none" stroke="#73d9ff29" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 140 -15 L 224 -15" fill="none" stroke="#f2f7ff" stroke-width="13" stroke-miterlimit="10"/>
<path d="M 140 -15 L 224 -15" fill="none" stroke="#73d9ff29" stroke-width="11" stroke-miterlimit="10"/>
<path d="M 140 -45 L 224 -45" fill="none" stroke="#f2f7ff" stroke-width="15" stroke-miterlimit="10"/>
<path d="M 140 -45 L 224 -45" fill="none" stroke="#73d9ff29" stroke-width="9" stroke-miterlimit="10"/>
<path d="M 140 -75 L 224 -75" fill="none" stroke="#f2f7ff" stroke-width="17" stroke-miterlimit="10"/>
<path d="M 140 -75 L 224 -75" fill="none" stroke="#73d9ff29" stroke-width="7" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两列都是同一支墨：白边框，浅青色的芯。左列那道青带一样宽——芯是 10；白边越来越粗，整条
越来越宽，两道白边的中心也越离越远，从 11 到 15。右列两道白边的中心始终隔 12，白边一粗，
芯就只剩 `12 − 线宽`，青带从 11 窄到 7。写 `core` 定芯宽，写 `centers` 定两道白边的
中心之间多宽；两个一起写是矛盾，报错。

### 箭头

`arrow` 取 `start` / `end` / `both`，不写不画。箭头落在端点处那条切线上：`bend` 的两端
各离弦一个 `angle`，末端的箭头因此斜着落，不跟弦平行。尖长是 `6 + 2 × 线宽`，粗线配大尖。

尖是一块单独的填色，`dash` 管不到它：虚线配箭头，尖仍是实心的。TikZ 的箭头归另一章
（§16）；这里十八种形与 `length=` / `open` / `bend` 那一套选项在 `arrows.md`。

`\path[tips]`（`pgfmanual-en-tikz-actions.tex:636`）只画尖、不画线：这里写 `stroke("none")` 再
写 `arrow`，线不画、尖照画（`arrows.md` 的「只有尖」）。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw bend([30, 52],[200, 52]) | angle(34) | arrow("end") | stroke("text") | width(2);
draw line([30, 18],[200, 18]) | dash([8,6]) | arrow("both") | stroke("text") | width(2);
```

<!-- fig arrow -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 30 -52 C 84.52 -88.77, 143.4 -89.21, 198.02 -53.32" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 200 -52 L 194.06 -61.08 L 189.36 -54.11 Z" fill="#f2f7ff"/>
<path d="M 32.38 -18 L 197.62 -18" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="8 6" stroke-miterlimit="10"/>
<path d="M 200 -18 L 190 -22.2 L 190 -13.8 Z" fill="#f2f7ff"/>
<path d="M 30 -18 L 40 -13.8 L 40 -22.2 Z" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

上面一条是 `bend`，线宽 2，尖长 10，末端切线离弦 34°。下面一条是虚线，两端的箭头都是实心
的，最后一个空档落在尖的后面。

## 填充

手册第 15 章的 `\fill` 与 `\filldraw` 在这里是语句上的两个键：`fill` 铺面，`stroke` 描边，
两个都写就是 `\filldraw`，两个都不写落到 §2.3 的默认墨。铺面铺到哪里为止，由下面这张卡说。

### 渐变

`fill(["warm","accent"])` 让颜色从上沿的 `warm` 过渡到下沿的 `accent`。`shadeangle` 转的是这层
过渡，不看形状（TikZ 的 `shading angle` 也这么写，`pgfmanual-en-tikz-actions.tex:988`）：
零度是上到下，`90` 是左到右，`45` 从左上角走到右下角。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw rect([16, 15],[116, 75]) | fill(["accent","track"]) | stroke("text_dim");
draw rect([136, 15],[236, 75]) | fill(["accent","track"]) | shadeangle(90) | stroke("text_dim");
```

<!-- fig shade-angle -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<defs>
<linearGradient id="shade0" x1="0.5" y1="0" x2="0.5" y2="1"><stop offset="0" stop-color="#73d9ff"/><stop offset="1" stop-color="#73d9ff29"/></linearGradient>
<linearGradient id="shade1" x1="0" y1="0.5" x2="1" y2="0.5"><stop offset="0" stop-color="#73d9ff"/><stop offset="1" stop-color="#73d9ff29"/></linearGradient>
</defs>
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<rect x="16" y="-75" width="100" height="60" rx="0" fill="url(#shade0)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<rect x="136" y="-75" width="100" height="60" rx="0" fill="url(#shade1)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两个面一样大，都是 `accent` 到 `track`。左边从上到下，右边从左到右：转 90° 之后第一个色
落在左沿，第二个落在右沿。角度是按形状自己的框算的，宽高不等的框上斜着的渐变会被拉伸；
TikZ 也把渐变铺满外接矩形，两边的变形一样。

### 三种坡

`shading` 说这层坡怎么铺。`axis` 从上沿走到下沿，就是上面那条两色渐变，这个名只是把它说
出来；`radial` 从框心走到框边，第一个色在框心、第二个在框边；`ball` 拿一个颜色调出五个停
点，灯在框心偏左上那一处，往外经过它自己、七成黑、半黑，到最外是纯黑。前两个要 `fill(["warm","accent"])`
的两端，球只要一个色。不写 `fill` 时三个名字各用 PGF 的起手色（灰到白、灰到白、蓝）。显式写 `fill("none")` 会与 `shading` 冲突并报错；要让面空着，就去掉 `shading`。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw rect([16, 15],[86, 75]) | shading("axis") | fill(["text_dim","neutral"]) | stroke("text_dim");
draw rect([96, 15],[166, 75]) | shading("radial") | fill(["accent","bg"]) | stroke("text_dim");
draw circle([206, 45],30) | shading("ball") | fill("accent") | stroke("text_dim");
```

<!-- fig shading -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<defs>
<linearGradient id="shade0" x1="0.5" y1="0" x2="0.5" y2="1"><stop offset="0" stop-color="#808ca6"/><stop offset="1" stop-color="#131821"/></linearGradient>
<radialGradient id="radial0" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="#73d9ff"/><stop offset="1" stop-color="#04060a"/></radialGradient>
<radialGradient id="radial1" cx="0.5" cy="0.5" r="1" fx="0.3" fy="0.3"><stop offset="0" stop-color="#eaf9ff"/><stop offset="0.18" stop-color="#96e2ff"/><stop offset="0.36" stop-color="#5098b3"/><stop offset="0.5" stop-color="#396c80"/><stop offset="1" stop-color="#000000"/></radialGradient>
</defs>
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<rect x="16" y="-75" width="70" height="60" rx="0" fill="url(#shade0)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<rect x="96" y="-75" width="70" height="60" rx="0" fill="url(#radial0)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="206" cy="-45" r="30" fill="url(#radial1)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

左边那块与上面那张卡的左块是同一个面，只是把"灰到白"换成了两个别的色；中间那块的亮在框心，
球的亮在左上角，越靠边越暗——两处宽高都不等的地方，径向的圆被拉成椭圆（`../design/04-ink.md` 的「三种坡」）。

### 图案

一个面也可以是一块瓦片铺满。`pattern` 写瓦片的名字，这里收了五种：`dots`（3pt 见方一颗
点）、`fivepointed-stars`（3mm 见方一颗五角星）、`bricks`（4mm 见方两排砖），以及自带底色的
`horizontal-lines-light-blue` 与 `crosshatch-dots-light-steel-blue`。前三种瓦片本身不带底色，
画的只有它自己的墨，墨色由 `patterncolor` 给；不写就是默认墨。手册的 `pattern color`
也是同一个键（`pgfmanual-en-tikz-actions.tex:735`）。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw circle([56, 45],32) | pattern("dots") | patterncolor("warm") | stroke("text_dim");
draw rect([112, 15],[236, 75]) | fill("track") | stroke("none");
draw rect([112, 15],[236, 75]) | pattern("bricks") | stroke("text_dim");
```

<!-- fig pattern -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<defs>
<pattern id="pat0" patternUnits="userSpaceOnUse" x="0" y="0" width="6.33" height="6.33"><circle cx="0" cy="6.33" r="1.05" fill="#ffb861"/><circle cx="6.33" cy="6.33" r="1.05" fill="#ffb861"/><circle cx="0" cy="0" r="1.05" fill="#ffb861"/><circle cx="6.33" cy="0" r="1.05" fill="#ffb861"/></pattern>
<pattern id="pat1" patternUnits="userSpaceOnUse" x="0" y="0" width="24" height="24"><path transform="translate(0 0)" d="M 0 18 L 24 18M 0 6 L 24 6M 6 24 L 6 18M 18 18 L 18 6M 6 6 L 6 0" fill="none" stroke="#f2f7ff" stroke-width="1.69"/><path transform="translate(24 0)" d="M 0 18 L 24 18M 0 6 L 24 6M 6 24 L 6 18M 18 18 L 18 6M 6 6 L 6 0" fill="none" stroke="#f2f7ff" stroke-width="1.69"/><path transform="translate(0 24)" d="M 0 18 L 24 18M 0 6 L 24 6M 6 24 L 6 18M 18 18 L 18 6M 6 6 L 6 0" fill="none" stroke="#f2f7ff" stroke-width="1.69"/><path transform="translate(24 24)" d="M 0 18 L 24 18M 0 6 L 24 6M 6 24 L 6 18M 18 18 L 18 6M 6 6 L 6 0" fill="none" stroke="#f2f7ff" stroke-width="1.69"/></pattern>
</defs>
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<circle cx="56" cy="-45" r="32" fill="url(#pat0)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<rect x="112" y="-75" width="124" height="60" rx="0" fill="#73d9ff29"/>
<rect x="112" y="-75" width="124" height="60" rx="0" fill="url(#pat1)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

左边的圆铺的是点，颜色换成 `warm`。右边是两个同尺寸的框：先平涂一层 `track`，再把砖铺在
上面。同一个图元的 `fill` 与 `pattern` 以后写的为准。要让底色和图案同时可见，就把这个框画两次，
与手册 180 页先 `\fill[red]` 再 `\pattern[...]` 的做法相同。

瓦片挂在整张图的原点上，一组里写 `rotate` 转不动它。这一点与 TikZ 不同，TikZ 把图案跟
路径一起转（`../design/04-ink.md` 的「图案」）。别的名字报错并列出这五种。图案库里另有十五种（九种
只给形状，另六种自带底色，收下的是后一族里的两块），这两章的例子里没用到其余的。

### 数圈

一条闭合的路径可以自己穿过自己。`fillrule("nonzero")` 数方向：顺时针一圈与逆时针一圈互相
抵消，抵消不掉的地方算里面，五角星的正中于是也填上。`fillrule("evenodd")` 只数穿过几次：
奇数次在里面，偶数次在外面，第 2、4…层一律空着，五角星的正中就露出来。不写是 `nonzero`，
SVG 与 TikZ 的默认都是它；TikZ 切到另一个的键叫 `even odd rule`
（`pgfmanual-en-tikz-actions.tex:804`）。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw line([58, 79],[38, 17.5],[90.3, 55.5],[25.7, 55.5],[78, 17.5]) | fill("accent");
draw line([182, 79],[162, 17.5],[214.3, 55.5],[149.7, 55.5],[202, 17.5]) | fill("accent")
    | fillrule("evenodd");
```

<!-- fig winding -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 58 -79 L 38 -17.5 L 90.3 -55.5 L 25.7 -55.5 L 78 -17.5" fill="#73d9ff"/>
<path d="M 182 -79 L 162 -17.5 L 214.3 -55.5 L 149.7 -55.5 L 202 -17.5" fill="#73d9ff" fill-rule="evenodd"/>
</svg>
<!-- /fig -->

两个星都从顶点起笔、隔一个顶点连下去，一笔画完五条边。左边中心是实的，右边空了一个小
五边形。填充自己把路径收口，`close` 只管描边的拐角，所以这两句都没写它。手册 179 页用
这个规则钻洞：一条路径里一个矩形套一个圆，奇偶规则让圆里空出来——那句现在写得出，
`draw paths([rect(@a,@b),circle(@p,20)]) | fillrule("evenodd");`（「一个面」）。这里的卡拿自穿的五角星演示
同一个规则，两种数法在一根闭合的路径上就分得开。

### 淡出

`fading` 让这一句自己的墨沿着一个方向淡掉，TikZ 的 `path fading`：`fading("south")` 是往下
淡，上沿全实、下沿全无、正中一半。方向有四个：`south`、`north`、`east`、`west`，读的是
fadings 库那四支坡（`libraries/pgflibraryfadings.code.tex:18-38`）。`fadingangle` 把整条坡
绕框心转过去，与 `rotate` 一样逆时针量；不写 `fading` 只写角度报错，没有坡可转。

坡铺在这一句的框上，框量的是**墨**：写了描边就往外各算半个线宽，与 PGF 给描过的路径铺
淡出时算的是同一个框（`pgfcoretransparency.code.tex:215-240`）。淡的是整句的墨，填充与描边
一起，右边那张的边框在右下角也跟着没了。填色与淡出是两件事，可以各写一句：手册 189 页
那个形状就是三层，渐变加白描边、白面淡出、半透明的蓝淡出，同一组坐标写三句 `paths`。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw rect([16, 15],[116, 75]) | fill("warm") | fading("south") | stroke("text_dim");
draw rect([136, 15],[236, 75]) | fill("warm") | fading("south") | fadingangle(45) | stroke("text_dim");
```

<!-- fig fading -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<defs>
<linearGradient id="mask0g" gradientUnits="userSpaceOnUse" x1="66" y1="-75.5" x2="66" y2="-14.5"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></linearGradient>
<mask id="mask0" maskUnits="userSpaceOnUse" x="-35" y="-126" width="202" height="162"><rect x="-35" y="-126" width="202" height="162" fill="url(#mask0g)"/></mask>
<linearGradient id="mask1g" gradientUnits="userSpaceOnUse" x1="150.29" y1="-66.57" x2="221.71" y2="-23.43"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></linearGradient>
<mask id="mask1" maskUnits="userSpaceOnUse" x="85" y="-126" width="202" height="162"><rect x="85" y="-126" width="202" height="162" fill="url(#mask1g)"/></mask>
</defs>
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<g mask="url(#mask0)">
<rect x="16" y="-75" width="100" height="60" rx="0" fill="#ffb861" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</g>
<g mask="url(#mask1)">
<rect x="136" y="-75" width="100" height="60" rx="0" fill="#ffb861" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</g>
</svg>
<!-- /fig -->

两张都是同一个色，左边往下淡，右边转 45° 之后往右下淡：最亮的一角在左上，最暗的一角在
右下。两个键各说一件，写在前在后都一样。

径向的几支淡出照库里的名字写，名字里有空格、末尾是数，所以放在引号里：`circle with fuzzy
edge 20 percent` 是中间实、到边上淡成没有，`fuzzy ring 15 percent` 只在边上留一道窄环。
径向淡出的等色线是包围盒内的同心椭圆。图中的框较宽，椭圆的长轴沿水平方向。
上一张图中旋转 45° 的线性渐变也随框的宽高比拉伸。手册第 188 页的按钮叠用了四层渐变。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw rect([16, 20],[156, 70]) | fill("warm") | fading("circle with fuzzy edge 20 percent");
draw circle([200, 45],30) | fill("warm") | fading("fuzzy ring 15 percent");
```

<!-- fig fading-radial -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<defs>
<radialGradient id="mask0g" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1" gradientTransform="translate(86 -45) scale(70 25)"><stop offset="0" stop-color="#ffffff"/><stop offset="0.8" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></radialGradient>
<mask id="mask0" maskUnits="userSpaceOnUse" x="-54" y="-140" width="280" height="190"><rect x="-54" y="-140" width="280" height="190" fill="url(#mask0g)"/></mask>
<radialGradient id="mask1g" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1" gradientTransform="translate(200 -45) scale(30 30)"><stop offset="0" stop-color="#000000"/><stop offset="0.85" stop-color="#000000"/><stop offset="0.93" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></radialGradient>
<mask id="mask1" maskUnits="userSpaceOnUse" x="140" y="-105" width="120" height="120"><rect x="140" y="-105" width="120" height="120" fill="url(#mask1g)"/></mask>
</defs>
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<g mask="url(#mask0)">
<rect x="16" y="-70" width="140" height="50" rx="0" fill="#ffb861"/>
</g>
<g mask="url(#mask1)">
<circle cx="200" cy="-45" r="30" fill="#ffb861"/>
</g>
</svg>
<!-- /fig -->

### 裁掉溢出的部分

`draw group() | clip("窗") { … }` 里的东西只显示在 `窗` 围出的面里，面外那部分不显示；写出文件仍保留图元与裁切区域。`窗` 是一个起
了名字的形状或路径，名字指向画面上已有的东西，所以那句形状自己的墨照常画——不想要就写
`stroke("none") | fill("none")`，成了一个看不见的窗口。TikZ 的 `\clip` 是写进状态的一句路径，作用到
同一作用域内的后续语句。这里 `group() | clip("窗")` 的边界是组末尾，顶层 `clip "名字";` 的边界是文件
末尾，见「窗从这一句往下」。两种写法都生成包含区域与子图元的 `Item::Clip`，设计依据见
[`裁切说在两个语句之间的边界上`](../design/01-coordinates.md#裁切说在两个语句之间的边界上)。

形状名与路径名可以同名，但 `clip` 只用名字选择窗口；名字同时在两张表里时会报歧义，给其中一个
对象换名。

椭圆转过任意角度都可以用作窗口。圆弧的两端以直线相接，窗口只包含弧与弦之间的部分。

组内读取 `ink` 时，尺寸包含组前的墨与当前最外层裁切区域的几何，组内溢出的图元不扩大它。
退出裁切组后，组外新增的墨继续计入 `ink`。

图中的斜线与圆都画得比窗口大得多：线从画布外面穿进来，圆心正好在窗口的右上角上。裁过之后
只剩窗口里那一块，圆的四分之一落在角上。

```hxs
draw rect([0, 0],[240, 160]) | fill("bg");
draw grid([0, 0],[240, 160],20) | stroke("border");
draw rect([24, 24],[216, 136]) | stroke("none") | fill("none") | name("window");
draw group() | clip("window") {
  draw line([-40, 200],[280, -40]) | stroke("accent") | width(10);
  draw line([-40, 120],[280, -120]) | stroke("accent") | width(4);
  draw circle([216, 136],80) | fill("warm");
}
draw rect([24, 24],[216, 136]) | stroke("text_dim");
```

<!-- fig clip -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -160.5 241 161" width="241" height="161">
<defs>
<clipPath id="clip1">
<path d="M 24 -24 L 216 -24 L 216 -136 L 24 -136 Z" fill="none"/>
</clipPath>
</defs>
<rect x="0" y="-160" width="240" height="160" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -0 L 20 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -0 L 40 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 140 -0 L 140 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220 -0 L 220 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 240 -20" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 240 -40" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 240 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 240 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -140 L 240 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -160 L 240 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="24" y="-136" width="192" height="112" rx="0" fill="none"/>
<g clip-path="url(#clip1)">
<path d="M -40 -200 L 280 40" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M -40 -120 L 280 120" fill="none" stroke="#73d9ff" stroke-width="4" stroke-miterlimit="10"/>
<circle cx="216" cy="-136" r="80" fill="#ffb861"/>
</g>
<rect x="24" y="-136" width="192" height="112" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

窗口那圈细线是另外画的一条 `rect`：`clip` 只借形状的框，不画它，所以看不见的那句与看得
见的那句各写各的。

### 窗从这一句往下

`clip "洞";` 说这一句**下面**的语句只显示在 `洞` 围出的面里，上面画过的不动。`洞` 与
`group() | clip("洞")` 收的是同一张表里的名字：形状给出它的几何，路径给出它的段。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],20) | stroke("border");
draw line([0, 164],[240, 164]) | stroke("text") | width(3);
draw circle([120, 84],58) | stroke("accent") | width(1.7) | name("hole");
clip "hole";
draw line([-20, 84],[260, 84]) | stroke("accent") | width(10);
draw rect([-20, 16],[260, 52]) | fill("warm");
```

<!-- fig page-clip -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1.5 -180.5 243 181" width="243" height="181">
<defs>
<clipPath id="clip1">
<circle cx="120" cy="-84" r="58" fill="none"/>
</clipPath>
</defs>
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -0 L 20 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -0 L 40 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 140 -0 L 140 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220 -0 L 220 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 240 -20" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 240 -40" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 240 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 240 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -140 L 240 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -160 L 240 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -164 L 240 -164" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-miterlimit="10"/>
<circle cx="120" cy="-84" r="58" fill="none" stroke="#73d9ff" stroke-width="1.7" stroke-miterlimit="10"/>
<g clip-path="url(#clip1)">
<path d="M -20 -84 L 260 -84" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<rect x="-20" y="-52" width="280" height="36" rx="0" fill="#ffb861"/>
</g>
</svg>
<!-- /fig -->

上面那条横线整条都在，它在 `clip` 之前。下面的粗线与暖色那块只留下圆里的一段，两头的端点停在
圆上，圆外那截不进文件。

纸的大小由窗定，不由露出来那块定：这里圆是画出来的，它的墨本来就在纸里；把圆那一句写成
`stroke("none") | fill("none")`，窗看不见了，纸仍是圆的大小。手册 187 页那一例就是这样量的，窗 2cm
见方，看得见的只有 1cm 宽的一弯。

### 形状自己当窗

TikZ 用 `path picture` 说"拿一条路径当裁剪面，在里面画一张画"：先填，再把路径临时装成裁剪
路径，画完那段代码，最后描边（182 页）。这里拆成两句：形状自己那一句管填与描边，要画的东西
放进 `draw group() | clip("形状") { … }`。

```hxs
draw rect([0, 0],[240, 150]) | fill("bg");
draw grid([0, 0],[240, 150],30) | stroke("border");
draw circle([70, 75],54) | fill(alpha("accent",0.14)) | stroke("accent") | width(1.7) | name("c");
draw group() | clip("c") {
  draw line([16, 21],[124, 129]) | stroke("text") | width(1.6);
  draw line([124, 21],[16, 129]) | stroke("text") | width(1.6);
}
draw line([150, 21],[226, 129],[226, 21]) | fill(["warm","bg"]) | stroke("warm") | width(1.7)
    | name("t");
draw group() | clip("t") {
  draw line([150, 21],[226, 129]) | stroke("text") | width(1.6);
  draw line([226, 21],[150, 129]) | stroke("text") | width(1.6);
}
```

<!-- fig picture-window -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -150.5 241 151" width="241" height="151">
<defs>
<clipPath id="clip1">
<circle cx="70" cy="-75" r="54" fill="none"/>
</clipPath>
<linearGradient id="shade0" x1="0.5" y1="0" x2="0.5" y2="1"><stop offset="0" stop-color="#ffb861"/><stop offset="1" stop-color="#04060a"/></linearGradient>
<clipPath id="clip2">
<path d="M 150 -21 L 226 -129 L 226 -21 Z" fill="none"/>
</clipPath>
</defs>
<rect x="0" y="-150" width="240" height="150" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="70" cy="-75" r="54" fill="#73d9ff24" stroke="#73d9ff" stroke-width="1.7" stroke-miterlimit="10"/>
<g clip-path="url(#clip1)">
<path d="M 16 -21 L 124 -129" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 124 -21 L 16 -129" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
</g>
<path d="M 150 -21 L 226 -129 L 226 -21" fill="url(#shade0)" stroke="#ffb861" stroke-width="1.7" stroke-miterlimit="10"/>
<g clip-path="url(#clip2)">
<path d="M 150 -21 L 226 -129" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 226 -21 L 150 -129" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
</g>
</svg>
<!-- /fig -->

圆里那两条斜线画的是圆的框的对角线，从框的西南到东北、东南到西北，各比直径长；裁过之后
停在圆周上。三角形按同一个画法量它自己的框（宽 76、高 108），两条对角线里一条正落在斜边
上，与描边重合，另一条从右下那个角穿到斜边上。手册这一节三例，两例这样画得出；第三例往
形状里放的是一张外部图片（`\includegraphics`），这门语言没有图片。

次序不同：TikZ 把描边留到那张画之后（`pgfmanual-en-tikz-actions.tex:844-850`），这里描边与
填充同在一句，组里的线因此压在描边靠里的那半道上，颜色相同时看不出来。

### 纸比墨小

图的大小平时由墨决定：一条线画到哪里，纸就到哪里（§5.2）。`bbox [[0, 0],[240, 140]];` 把纸写下
来：这一句之后的语句照画，只是不再量，伸出纸的那一截落在纸外，看不见。`trim options() | left(0);` 与
`trim options() | right(240);` 再把纸的左右两边切到某个横坐标上，切掉的部分同样照画。两句都不画东西。

图里的线从纸外穿进来，两端停在纸边上；右下「纸外的字」写在纸的边界之外，只露出头两个字。`bbox` 写在第一条语句上，底纸那句因此排在它后面，它后面每条图元都不进尺寸；写在后面时，
前面已经画过的仍然算（PGF 只往后关这个开关，`../design/04-ink.md` 的「图的框由作者定」）。

```hxs
bbox [[0, 0],[240, 140]];
draw rect([0, 0],[240, 140]) | fill("bg") | stroke("none");
draw grid([0, 0],[240, 140],20) | stroke("border");
draw line([-40, 30],[280, 110]) | stroke("accent") | width(8);
draw circle([120, 70],30) | fill("warm");
draw text([216, 20],"纸外的字") | anchor("west") | color("text");
```

<!-- fig page -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -140 240 140" width="240" height="140">
<rect x="0" y="-140" width="240" height="140" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -0 L 20 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -0 L 40 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 140 -0 L 140 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220 -0 L 220 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 240 -20" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 240 -40" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 240 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 240 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -140 L 240 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -40 -30 L 280 -110" fill="none" stroke="#73d9ff" stroke-width="8" stroke-miterlimit="10"/>
<circle cx="120" cy="-70" r="30" fill="#ffb861"/>
<text x="216" y="-15.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">纸外的字</text>
</svg>
<!-- /fig -->

### 框住画过的东西

`anchor("ink","方位")` 是到这一句为止的图框：它上面画过的每一条图元合成一个矩形，`south_west` 与
`north_east` 就是它的两个角，与一个起了名的 `rect` 用同一张表。手册 184 页用这一对坐标画两
道框：先框住两个圆，再画一个圆，然后框住"第一道框加这个圆"。

第二道比第一道大，因为它把第一道也围了进去：那道框此时只是画过的东西，与两个圆没有分别。
画框的那一句自己不在框里。名字也可以来自表达式。写 `fmt("%()k","in") as @box;` 后，
`anchor(@box,"south_west")` 取得同一个左下角。

这张卡比手册那一例多画一个圆，一个摆在左下、一个摆在右上，好让第二道框在四边都露在头一道
外面：手册那一例后画的圆在右下，第二道框的上边与左边就压在头一道上。卡上也没有底板：底板
也是一条图元，画在框前面，`ink` 量到的会是整张卡。

```hxs
draw circle([60, 100],16) | stroke("miss");
draw circle([128, 108],22) | stroke("miss");
draw "ink" | anchor("south_west") | rect(anchor("ink","north_east")) | stroke("text_secondary");
draw circle([34, 34],14) | stroke("miss");
draw circle([176, 156],14) | stroke("miss");
draw "ink" | anchor("south_west") | rect(anchor("ink","north_east")) | width(3) | stroke("warm");
```

<!-- fig ink-box -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="18 -172 174 154" width="174" height="154">
<circle cx="60" cy="-100" r="16" fill="none" stroke="#ff8c73" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="128" cy="-108" r="22" fill="none" stroke="#ff8c73" stroke-width="1" stroke-miterlimit="10"/>
<rect x="43.5" y="-130.5" width="107" height="47" rx="0" fill="none" stroke="#b8c4db" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="34" cy="-34" r="14" fill="none" stroke="#ff8c73" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="176" cy="-156" r="14" fill="none" stroke="#ff8c73" stroke-width="1" stroke-miterlimit="10"/>
<rect x="19.5" y="-170.5" width="171" height="151" rx="0" fill="none" stroke="#ffb861" stroke-width="3" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

写完 `bbox` 之后 `anchor("ink",…)` 答的是那个框，不再随墨长大：PGF 在写下框的那条路径末尾停止计数。
没有写 `bbox` 时，顶层 `clip` 后的 `ink` 包含裁切前的墨与最外层窗口的几何；后续图元不再扩大它，
叠加的内层窗口也不改这个框。窗口几何进入 `ink`，即使窗口本身不画出来。组内的读取规则见上面的
「裁掉溢出的部分」。

## 路径上的记号

一条路径的中间可以挂形状，`mark` 写一次挂一个，按写下的次序叠在路径上。位置是 `0..=1` 的
弧长比例、带 `%` 的百分数，或带 `px` 的绝对距离；形状名后面的方括号里写它自己的选项。这张卡
在一条直线路径上放一个圆、一道短杠与一支 `Stealth`。最后一个 `mark` 的字符串里写了 `shorten=end`，
路径在 `Stealth` 的底边截止。下面那条 `bend` 的中点挂一个反向的三角，尖朝着来处。

```hxs
draw line([0, 0],[90, 0]) | stroke("text_secondary") | width(2)
    | mark("0.25:Circle[fill=accent,stroke=text,line=1.5]")
    | mark("0.5:Bar[width=14]")
    | mark("1:Stealth[length=14,width=10,anchor=tip,shorten=end]");
draw bend([0, 40],[90, 40]) | angle(35) | stroke("text") | width(2)
    | mark("0.5:Triangle[length=12,width=9,anchor=tip,reversed]");
```

<!-- fig marks -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1 -59.66 92 67.66" width="92" height="67.65747">
<path d="M 0 -0 L 76 -0" fill="none" stroke="#b8c4db" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 26.5 -0 C 26.5 -2.21, 24.71 -4, 22.5 -4 C 20.29 -4, 18.5 -2.21, 18.5 -0 C 18.5 2.21, 20.29 4, 22.5 4 C 24.71 4, 26.5 2.21, 26.5 -0 Z" fill="#73d9ff" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 45 7 L 45 -7" fill="none" stroke="#b8c4db" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 90 -0 L 76 -5 L 80.55 -0 L 76 5 Z" fill="#b8c4db"/>
<path d="M 0 -40 C 28.86 -60.21, 61.14 -60.21, 90 -40" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 45 -55.16 L 57 -50.66 L 57 -59.66 Z" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

记号画在路径之上，图框包含它们的轮廓。若给上面的直线路径加 `arrow("end")`，要删去字符串内的
`shorten=end` 或改用 `shorten=none`。详见[记号选项](../HELIXLANG.md#23-键)。

## 三种裁切区域

左边的半圆用弦封口，中间的椭圆转过 30°。右边的两个圆放在同一个 `paths` 里，
`fillrule("evenodd")` 让圆心附近空出来。每组里的 `each` 画同一组斜线。

```hxs
draw rect([0,0],[360,130]) | fill("bg");
draw arc([60,44]) | r(50) | from(0) | to(180) | name("a") | stroke("none");
draw ellipse([180,65]) | size([110,58]) | rotate(30) | name("b") | stroke("none");
draw paths() | name("c") | fillrule("evenodd") | stroke("none") {
    draw circle([300,65],48);
    draw circle([300,65],22);
};
draw group() | clip("a") {
    each [0,12,24,36,48,60,72,84,96,108,120] as @x {
        draw line([@x,0],advance([60,130])) | stroke("accent") | width(5);
    }
}
draw group() | clip("b") {
    each [84,96,108,120,132,144,156,168,180,192,204,216,228] as @x {
        draw line([@x,0],advance([60,130])) | stroke("warm") | width(5);
    }
}
draw group() | clip("c") {
    each [204,216,228,240,252,264,276,288,300,312,324,336,348] as @x {
        draw line([@x,0],advance([60,130])) | stroke("accent") | width(5);
    }
}
```

<!-- fig clip-curved-regions -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -130 360 130" width="360" height="130">
<defs>
<clipPath id="clip1">
<path d="M 110 -44 C 110 -71.61, 87.61 -94, 60 -94 C 32.39 -94, 10 -71.61, 10 -44 Z" fill="none"/>
</clipPath>
<clipPath id="clip2">
<path d="M 227.63 -92.5 C 219.62 -106.37, 191.81 -105.3, 165.5 -90.11 C 139.19 -74.93, 124.36 -51.37, 132.37 -37.5 C 140.38 -23.63, 168.19 -24.7, 194.5 -39.89 C 220.81 -55.07, 235.64 -78.63, 227.63 -92.5 Z" fill="none"/>
</clipPath>
<clipPath id="clip3">
<path d="M 348 -65 C 348 -91.51, 326.51 -113, 300 -113 C 273.49 -113, 252 -91.51, 252 -65 C 252 -38.49, 273.49 -17, 300 -17 C 326.51 -17, 348 -38.49, 348 -65 ZM 322 -65 C 322 -77.15, 312.15 -87, 300 -87 C 287.85 -87, 278 -77.15, 278 -65 C 278 -52.85, 287.85 -43, 300 -43 C 312.15 -43, 322 -52.85, 322 -65 Z" clip-rule="evenodd" fill="none"/>
</clipPath>
</defs>
<rect x="0" y="-130" width="360" height="130" rx="0" fill="#04060a"/>
<path d="M 110 -44 A 50 50 0 0 0 10 -44" fill="none"/>
<path d="M 227.63 -92.5 C 219.62 -106.37, 191.81 -105.3, 165.5 -90.11 C 139.19 -74.93, 124.36 -51.37, 132.37 -37.5 C 140.38 -23.63, 168.19 -24.7, 194.5 -39.89 C 220.81 -55.07, 235.64 -78.63, 227.63 -92.5 Z" fill="none"/>
<path d="M 348 -65 C 348 -91.51, 326.51 -113, 300 -113 C 273.49 -113, 252 -91.51, 252 -65 C 252 -38.49, 273.49 -17, 300 -17 C 326.51 -17, 348 -38.49, 348 -65 ZM 322 -65 C 322 -77.15, 312.15 -87, 300 -87 C 287.85 -87, 278 -77.15, 278 -65 C 278 -52.85, 287.85 -43, 300 -43 C 312.15 -43, 322 -52.85, 322 -65 Z" fill="none"/>
<g clip-path="url(#clip1)">
<path d="M 0 -0 L 60 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 12 -0 L 72 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 24 -0 L 84 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 36 -0 L 96 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 48 -0 L 108 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 60 -0 L 120 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 72 -0 L 132 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 84 -0 L 144 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 96 -0 L 156 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 108 -0 L 168 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 120 -0 L 180 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
</g>
<g clip-path="url(#clip2)">
<path d="M 84 -0 L 144 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 96 -0 L 156 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 108 -0 L 168 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 120 -0 L 180 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 132 -0 L 192 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 144 -0 L 204 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 156 -0 L 216 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 168 -0 L 228 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 180 -0 L 240 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 192 -0 L 252 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 204 -0 L 264 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 216 -0 L 276 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 228 -0 L 288 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
</g>
<g clip-path="url(#clip3)">
<path d="M 204 -0 L 264 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 216 -0 L 276 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 228 -0 L 288 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 240 -0 L 300 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 252 -0 L 312 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 264 -0 L 324 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 276 -0 L 336 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 288 -0 L 348 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 300 -0 L 360 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 312 -0 L 372 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 324 -0 L 384 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 336 -0 L 396 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 348 -0 L 408 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
</g>
</svg>
<!-- /fig -->

## 沿弧长重复图案

上方曲线从弧长的十分之一到十分之九排十个周期，左侧波峰高 3，右侧波峰高 6。
下方直线在同一比例范围内长 256，能排下八个长 30 的周期。
`rest("none")` 留空两端和剩下的 16，所以锯齿从横坐标 52 画到 292。
[外显子跳跃图](../../figures/splicing.hxs)把波形用在两段内含子上，弯箭头用锯齿。

```hxs
draw rect([0,0],[360,160]) | fill("bg");
draw curve([20,90],[100,165],[260,165],[340,90])
    | decorate(options() | wave() | amplitude([3,6]) | segments(10) | start(0.1) | stop(0.9))
    | stroke("accent") | width(2) | arrow("end");
draw line([20,38],[340,38])
    | decorate(options() | zigzag() | amplitude(7) | segment_length(30) | start(0.1) | stop(0.9) | rest("none"))
    | stroke("warm") | width(2);
```

<!-- fig repeated-decoration -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -160 360 160" width="360" height="160">
<rect x="0" y="-160" width="360" height="160" rx="0" fill="#04060a"/>
<path d="M 20 -90 L 47.52 -111.06 L 48.4 -112.95 L 49.39 -114.69 L 50.56 -116.14 L 51.97 -117.23 L 53.61 -117.9 L 55.46 -118.19 L 57.47 -118.18 L 59.54 -117.99 L 62.14 -116.76 L 64.55 -115.82 L 66.65 -115.42 L 68.36 -115.76 L 69.68 -116.91 L 70.66 -118.81 L 71.38 -121.3 L 72 -124.11 L 73.12 -125.86 L 74.33 -127.46 L 75.69 -128.74 L 77.22 -129.63 L 78.93 -130.09 L 80.81 -130.14 L 82.79 -129.87 L 84.82 -129.42 L 87.25 -127.88 L 89.52 -126.64 L 91.56 -125.99 L 93.31 -126.12 L 94.77 -127.1 L 95.97 -128.88 L 96.99 -131.26 L 97.94 -133.97 L 99.26 -135.58 L 100.65 -137.02 L 102.14 -138.14 L 103.76 -138.85 L 105.52 -139.1 L 107.38 -138.94 L 109.32 -138.45 L 111.29 -137.77 L 113.52 -135.97 L 115.65 -134.48 L 117.61 -133.61 L 119.37 -133.55 L 120.92 -134.37 L 122.31 -136 L 123.59 -138.26 L 124.82 -140.85 L 126.31 -142.31 L 127.84 -143.59 L 129.45 -144.55 L 131.13 -145.08 L 132.9 -145.15 L 134.73 -144.79 L 136.61 -144.1 L 138.5 -143.22 L 140.54 -141.2 L 142.5 -139.5 L 144.36 -138.44 L 146.11 -138.2 L 147.74 -138.85 L 149.29 -140.33 L 150.79 -142.45 L 152.28 -144.91 L 153.9 -146.21 L 155.55 -147.34 L 157.25 -148.13 L 158.98 -148.49 L 160.74 -148.38 L 162.53 -147.84 L 164.33 -146.97 L 166.12 -145.92 L 167.95 -143.7 L 169.74 -141.82 L 171.49 -140.58 L 173.2 -140.17 L 174.89 -140.66 L 176.58 -141.99 L 178.28 -143.95 L 180 -146.25 L 181.74 -147.39 L 183.5 -148.35 L 185.26 -148.97 L 187.01 -149.17 L 188.76 -148.89 L 190.49 -148.18 L 192.19 -147.14 L 193.88 -145.92 L 195.49 -143.53 L 197.09 -141.49 L 198.71 -140.09 L 200.37 -139.51 L 202.1 -139.84 L 203.91 -141 L 205.79 -142.78 L 207.72 -144.91 L 209.57 -145.88 L 211.41 -146.66 L 213.22 -147.11 L 214.99 -147.13 L 216.7 -146.68 L 218.35 -145.81 L 219.94 -144.61 L 221.5 -143.22 L 222.87 -140.7 L 224.26 -138.51 L 225.73 -136.95 L 227.33 -136.21 L 229.08 -136.37 L 230.99 -137.34 L 233.04 -138.93 L 235.18 -140.85 L 237.11 -141.63 L 239.02 -142.22 L 240.87 -142.49 L 242.63 -142.33 L 244.29 -141.71 L 245.84 -140.67 L 247.31 -139.31 L 248.71 -137.77 L 249.81 -135.12 L 250.96 -132.79 L 252.26 -131.09 L 253.77 -130.19 L 255.53 -130.16 L 257.53 -130.93 L 259.73 -132.29 L 262.06 -133.97 L 264.07 -134.54 L 266.03 -134.92 L 267.9 -134.98 L 269.63 -134.63 L 271.22 -133.83 L 272.65 -132.63 L 273.95 -131.11 L 275.18 -129.42 L 275.97 -126.66 L 276.85 -124.22 L 277.94 -122.38 L 279.33 -121.32 L 281.07 -121.09 L 283.14 -121.61 L 285.49 -122.71 L 288 -124.11 L 290.06 -124.43 L 292.05 -124.57 L 293.92 -124.41 L 295.6 -123.84 L 297.07 -122.86 L 298.35 -121.49 L 299.46 -119.82 L 300.46 -117.99 L 300.89 -115.15 L 301.45 -112.62 L 302.3 -110.66 L 303.53 -109.43 L 305.22 -108.98 L 307.34 -109.23 L 309.81 -110.01 L 312.48 -111.06 L 338.11 -91.45" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 340 -90 L 334.61 -99.41 L 329.51 -92.74 Z" fill="#73d9ff"/>
<path d="M 52 -38 L 59.5 -45 L 67 -38 L 74.5 -31 L 82 -38 L 89.5 -45 L 97 -38 L 104.5 -31 L 112 -38 L 119.5 -45 L 127 -38 L 134.5 -31 L 142 -38 L 149.5 -45 L 157 -38 L 164.5 -31 L 172 -38 L 179.5 -45 L 187 -38 L 194.5 -31 L 202 -38 L 209.5 -45 L 217 -38 L 224.5 -31 L 232 -38 L 239.5 -45 L 247 -38 L 254.5 -31 L 262 -38 L 269.5 -45 L 277 -38 L 284.5 -31 L 292 -38" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 时钟二分频

`decorate(options() | square() | segments(8) | amplitude(12))` 在路径上排八个周期的方波。
每个周期的前半段向左侧偏 12 像素，后半段向右侧偏 12 像素，两段相差 24 像素。

```hxs
draw rect([0,0],[400,120]) | fill("bg");
draw text([58,85],"CLK") | anchor("east");
draw text([58,35],"CLK / 2") | anchor("east");
draw line([68,85],[388,85]) | decorate(options() | square() | segments(8) | amplitude(12))
    | stroke("accent") | width(2);
draw line([68,35],[388,35]) | decorate(options() | square() | segments(4) | amplitude(12))
    | stroke("warm") | width(2);
```

<!-- fig clock-divider -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 400 120" width="400" height="120">
<rect x="0" y="-120" width="400" height="120" rx="0" fill="#04060a"/>
<text x="58" y="-80.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">CLK</text>
<text x="58" y="-30.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">CLK / 2</text>
<path d="M 68 -85 L 68 -97 L 88 -97 L 88 -73 L 108 -73 L 108 -97 L 128 -97 L 128 -73 L 148 -73 L 148 -97 L 168 -97 L 168 -73 L 188 -73 L 188 -97 L 208 -97 L 208 -73 L 228 -73 L 228 -97 L 248 -97 L 248 -73 L 268 -73 L 268 -97 L 288 -97 L 288 -73 L 308 -73 L 308 -97 L 328 -97 L 328 -73 L 348 -73 L 348 -97 L 368 -97 L 368 -73 L 388 -73 L 388 -85" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 68 -35 L 68 -47 L 108 -47 L 108 -23 L 148 -23 L 148 -47 L 188 -47 L 188 -23 L 228 -23 L 228 -47 L 268 -47 L 268 -23 L 308 -23 L 308 -47 L 348 -47 L 348 -23 L 388 -23 L 388 -35" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两条路径都长 320。上排每 40 像素重复一次，下排每 80 像素重复一次。
从横坐标 68 开始，下排每个上升沿都和上排的一个上升沿对齐。

### 弹簧的伸长量

`decorate(options() | coil() | segments(8) | amplitude(12) | start(0.1) | stop(0.9))` 在路径中间的八成排八个上弧。
相邻的上弧用向下的回弯相连。两端各留一成直线，左端接固定支座，右端接滑块。

```hxs
draw rect([0,0],[360,155]) | fill("bg");
draw line([24,20],[24,135]) | stroke("text_dim") | width(4);
draw line([24,110],[224,110])
    | decorate(options() | coil() | segments(8) | amplitude(12) | start(0.1) | stop(0.9))
    | stroke("accent") | width(2);
draw line([24,48],[324,48])
    | decorate(options() | coil() | segments(8) | amplitude(12) | start(0.1) | stop(0.9))
    | stroke("warm") | width(2);
draw rect([236,110]) | size([24,32]) | fill("accent");
draw rect([336,48]) | size([24,32]) | fill("warm");
draw line([236,89],[236,72]) | stroke("text_dim");
draw line([336,89],[336,72]) | stroke("text_dim");
draw line([236,80],[336,80]) | stroke("text_dim") | arrow("both");
draw text([286,86],"100 px") | anchor("base");
```

<!-- fig spring-extension -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -155 360 155" width="360" height="155">
<rect x="0" y="-155" width="360" height="155" rx="0" fill="#04060a"/>
<path d="M 24 -20 L 24 -135" fill="none" stroke="#808ca6" stroke-width="4" stroke-miterlimit="10"/>
<path d="M 24 -110 L 44 -110 C 44 -126, 69 -126, 69 -110 C 69 -94, 59 -94, 59 -110 C 59 -126, 89 -126, 89 -110 C 89 -94, 79 -94, 79 -110 C 79 -126, 109 -126, 109 -110 C 109 -94, 99 -94, 99 -110 C 99 -126, 129 -126, 129 -110 C 129 -94, 119 -94, 119 -110 C 119 -126, 149 -126, 149 -110 C 149 -94, 139 -94, 139 -110 C 139 -126, 169 -126, 169 -110 C 169 -94, 159 -94, 159 -110 C 159 -126, 189 -126, 189 -110 C 189 -94, 179 -94, 179 -110 C 179 -126, 204 -126, 204 -110 L 224 -110" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 24 -48 L 54 -48 C 54 -64, 91.5 -64, 91.5 -48 C 91.5 -32, 76.5 -32, 76.5 -48 C 76.5 -64, 121.5 -64, 121.5 -48 C 121.5 -32, 106.5 -32, 106.5 -48 C 106.5 -64, 151.5 -64, 151.5 -48 C 151.5 -32, 136.5 -32, 136.5 -48 C 136.5 -64, 181.5 -64, 181.5 -48 C 181.5 -32, 166.5 -32, 166.5 -48 C 166.5 -64, 211.5 -64, 211.5 -48 C 211.5 -32, 196.5 -32, 196.5 -48 C 196.5 -64, 241.5 -64, 241.5 -48 C 241.5 -32, 226.5 -32, 226.5 -48 C 226.5 -64, 271.5 -64, 271.5 -48 C 271.5 -32, 256.5 -32, 256.5 -48 C 256.5 -64, 294 -64, 294 -48 L 324 -48" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<rect x="224" y="-126" width="24" height="32" rx="0" fill="#73d9ff"/>
<rect x="324" y="-64" width="24" height="32" rx="0" fill="#ffb861"/>
<path d="M 236 -89 L 236 -72" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 336 -89 L 336 -72" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 237.19 -80 L 334.81 -80" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 336 -80 L 328 -83.36 L 328 -76.64 Z" fill="#808ca6"/>
<path d="M 236 -80 L 244 -76.64 L 244 -83.36 Z" fill="#808ca6"/>
<text x="286" y="-86" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">100 px</text>
</svg>
<!-- /fig -->

上排路径长 200，装饰区间长 160，每圈占 20。下排路径长 300，每圈占 30。
两排的上弧和回弯离横轴都是 12。双向箭头标出滑块中心从横坐标 236 到 336 的位移。

## 从 SVG 取一条路径

`svg` 读一条路径的 `d` 数据。图中三层取自项目的 `assets/logo/web/favicon.svg`，依次画底色、左边的字母和右边的曲线。纵坐标从上往下量，组的原点放在左上角 `[0,256]`。底色的第一段弧从 `[200,256]` 转到 `[256,200]`，画出右上角。

```hxs
draw group() | at([0,256]) {
  draw svg("M200 0 A56 56 0 0 1 256 56 L256 200 A56 56 0 0 1 200 256 L56 256 A56 56 0 0 1 0 200 L0 56
       A56 56 0 0 1 56 0 L200 0 Z") | fill("#04060A") | stroke("none");
  draw svg("M62.36 63.85 L62.36 184.07 L30.72 184.07 L30.72 63.85 L62.36 63.85 Z M30.72 152.44 L30.72
       146.11 L62.36 146.11 L62.36 152.44 L30.72 152.44 Z M30.72 146.11 A39.54 39.54 0 0 1
       109.81 146.11 L78.17 146.11 A7.91 7.91 0 0 0 62.36 146.11 L30.72 146.11 Z M109.81
       146.11 L109.81 184.07 L78.17 184.07 L78.17 146.11 L109.81 146.11 Z") | fill("#F2F7FF")
      | stroke("none");
  draw svg("M149.35 108.14 C149.35 108.53 149.23 107.77 149.41 108.33 C149.6 108.95 149.54 108.82
       150.08 109.69 C150.67 110.63 151.06 111.13 152.07 112.26 C153.13 113.44 154.07
       114.36 155.53 115.65 C157.01 116.96 158.45 118.13 160.29 119.52 C162.14 120.92
       163.99 122.24 166.11 123.7 C168.25 125.17 170.42 126.6 172.76 128.13 C175.11 129.65
       177.51 131.18 180 132.77 L163 159.45 C160.51 157.86 157.99 156.25 155.53 154.66
       C153.07 153.06 150.56 151.4 148.2 149.78 C145.84 148.16 143.38 146.4 141.17 144.73
       C138.94 143.04 136.57 141.12 134.56 139.34 C132.52 137.53 130.27 135.34 128.51
       133.37 C126.71 131.37 124.66 128.7 123.25 126.43 C121.79 124.1 120.16 120.72 119.29
       118.03 C118.41 115.29 117.72 111.17 117.72 108.14 L149.35 108.14 Z M180 132.77
       C182.49 134.36 185.01 135.96 187.47 137.56 C189.92 139.15 192.43 140.81 194.79
       142.43 C197.16 144.06 199.62 145.81 201.83 147.49 C204.05 149.18 206.42 151.09
       208.44 152.88 C210.48 154.68 212.73 156.88 214.49 158.84 C216.29 160.85 218.34
       163.52 219.75 165.78 C221.21 168.12 222.84 171.5 223.7 174.18 C224.59 176.93 225.28
       181.04 225.28 184.07 L193.64 184.07 C193.64 183.68 193.77 184.44 193.59 183.89
       C193.39 183.27 193.46 183.4 192.91 182.53 C192.32 181.58 191.94 181.08 190.92
       179.95 C189.87 178.78 188.93 177.86 187.47 176.57 C185.98 175.25 184.54 174.09
       182.71 172.7 C180.86 171.29 179.01 169.97 176.88 168.51 C174.75 167.05 172.58
       165.61 170.24 164.09 C167.89 162.57 165.49 161.03 163 159.45 L180 132.77 Z M225.28
       108.14 C225.28 109.84 225.06 112.21 224.76 113.84 C224.47 115.45 223.87 117.64
       223.33 119.14 C222.79 120.63 221.92 122.57 221.19 123.95 C220.47 125.29 219.43
       126.99 218.56 128.24 C217.71 129.47 216.56 130.96 215.59 132.11 C214.63 133.25
       213.41 134.57 212.35 135.64 C211.31 136.71 210.04 137.91 208.91 138.93 C207.78
       139.93 206.48 141.05 205.28 142.02 L185.3 117.5 C186.23 116.74 186.96 116.12 187.77
       115.39 C188.58 114.66 189.15 114.12 189.83 113.43 C190.5 112.75 190.89 112.32
       191.43 111.69 C191.95 111.07 192.18 110.78 192.56 110.22 C192.94 109.68 193 109.58
       193.25 109.11 C193.48 108.67 193.43 108.78 193.56 108.42 C193.68 108.09 193.59
       108.42 193.64 108.15 C193.69 107.89 193.64 108.37 193.64 108.14 L225.28 108.14 Z
       M157.7 174.72 C156.77 175.48 156.04 176.1 155.23 176.83 C154.42 177.55 153.85
       178.09 153.17 178.78 C152.5 179.46 152.1 179.89 151.57 180.53 C151.05 181.15 150.82
       181.44 150.43 182 C150.06 182.53 150 182.64 149.75 183.1 C149.52 183.55 149.57
       183.43 149.44 183.79 C149.32 184.13 149.41 183.8 149.36 184.07 C149.31 184.32
       149.35 183.85 149.35 184.07 L117.72 184.07 C117.72 182.37 117.94 180 118.24 178.38
       C118.53 176.77 119.13 174.58 119.67 173.07 C120.21 171.59 121.08 169.64 121.81
       168.27 C122.52 166.92 123.57 165.22 124.43 163.97 C125.29 162.74 126.44 161.26
       127.41 160.11 C128.37 158.97 129.59 157.65 130.64 156.57 C131.69 155.51 132.96
       154.31 134.09 153.29 C135.21 152.28 136.52 151.17 137.72 150.19 L157.7 174.72 Z") | fill("#73D9FF")
      | stroke("none");
}
```
<!-- fig svg-path -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -256 256 256" width="256" height="256">
<path d="M 200 -256 C 230.93 -256, 256 -230.93, 256 -200 L 256 -56 C 256 -25.07, 230.93 -0, 200 -0 L 56 -0 C 25.07 -0, 0 -25.07, 0 -56 L 0 -200 C -0 -230.93, 25.07 -256, 56 -256 L 200 -256 Z" fill="#04060a"/>
<path d="M 62.36 -192.15 L 62.36 -71.93 L 30.72 -71.93 L 30.72 -192.15 L 62.36 -192.15 ZM 30.72 -103.56 L 30.72 -109.89 L 62.36 -109.89 L 62.36 -103.56 L 30.72 -103.56 ZM 30.72 -109.89 C 30.72 -131.73, 48.42 -149.43, 70.26 -149.43 C 92.11 -149.43, 109.81 -131.73, 109.81 -109.89 L 78.17 -109.89 C 78.02 -114.15, 74.52 -117.52, 70.26 -117.52 C 66.01 -117.52, 62.51 -114.15, 62.36 -109.89 L 30.72 -109.89 ZM 109.81 -109.89 L 109.81 -71.93 L 78.17 -71.93 L 78.17 -109.89 L 109.81 -109.89 Z" fill="#f2f7ff"/>
<path d="M 149.35 -147.86 C 149.35 -147.47, 149.23 -148.23, 149.41 -147.67 C 149.6 -147.05, 149.54 -147.18, 150.08 -146.31 C 150.67 -145.37, 151.06 -144.87, 152.07 -143.74 C 153.13 -142.56, 154.07 -141.64, 155.53 -140.35 C 157.01 -139.04, 158.45 -137.87, 160.29 -136.48 C 162.14 -135.08, 163.99 -133.76, 166.11 -132.3 C 168.25 -130.83, 170.42 -129.4, 172.76 -127.87 C 175.11 -126.35, 177.51 -124.82, 180 -123.23 L 163 -96.55 C 160.51 -98.14, 157.99 -99.75, 155.53 -101.34 C 153.07 -102.94, 150.56 -104.6, 148.2 -106.22 C 145.84 -107.84, 143.38 -109.6, 141.17 -111.27 C 138.94 -112.96, 136.57 -114.88, 134.56 -116.66 C 132.52 -118.47, 130.27 -120.66, 128.51 -122.63 C 126.71 -124.63, 124.66 -127.3, 123.25 -129.57 C 121.79 -131.9, 120.16 -135.28, 119.29 -137.97 C 118.41 -140.71, 117.72 -144.83, 117.72 -147.86 L 149.35 -147.86 ZM 180 -123.23 C 182.49 -121.64, 185.01 -120.04, 187.47 -118.44 C 189.92 -116.85, 192.43 -115.19, 194.79 -113.57 C 197.16 -111.94, 199.62 -110.19, 201.83 -108.51 C 204.05 -106.82, 206.42 -104.91, 208.44 -103.12 C 210.48 -101.32, 212.73 -99.12, 214.49 -97.16 C 216.29 -95.15, 218.34 -92.48, 219.75 -90.22 C 221.21 -87.88, 222.84 -84.5, 223.7 -81.82 C 224.59 -79.07, 225.28 -74.96, 225.28 -71.93 L 193.64 -71.93 C 193.64 -72.32, 193.77 -71.56, 193.59 -72.11 C 193.39 -72.73, 193.46 -72.6, 192.91 -73.47 C 192.32 -74.42, 191.94 -74.92, 190.92 -76.05 C 189.87 -77.22, 188.93 -78.14, 187.47 -79.43 C 185.98 -80.75, 184.54 -81.91, 182.71 -83.3 C 180.86 -84.71, 179.01 -86.03, 176.88 -87.49 C 174.75 -88.95, 172.58 -90.39, 170.24 -91.91 C 167.89 -93.43, 165.49 -94.97, 163 -96.55 L 180 -123.23 ZM 225.28 -147.86 C 225.28 -146.16, 225.06 -143.79, 224.76 -142.16 C 224.47 -140.55, 223.87 -138.36, 223.33 -136.86 C 222.79 -135.37, 221.92 -133.43, 221.19 -132.05 C 220.47 -130.71, 219.43 -129.01, 218.56 -127.76 C 217.71 -126.53, 216.56 -125.04, 215.59 -123.89 C 214.63 -122.75, 213.41 -121.43, 212.35 -120.36 C 211.31 -119.29, 210.04 -118.09, 208.91 -117.07 C 207.78 -116.07, 206.48 -114.95, 205.28 -113.98 L 185.3 -138.5 C 186.23 -139.26, 186.96 -139.88, 187.77 -140.61 C 188.58 -141.34, 189.15 -141.88, 189.83 -142.57 C 190.5 -143.25, 190.89 -143.68, 191.43 -144.31 C 191.95 -144.93, 192.18 -145.22, 192.56 -145.78 C 192.94 -146.32, 193 -146.42, 193.25 -146.89 C 193.48 -147.33, 193.43 -147.22, 193.56 -147.58 C 193.68 -147.91, 193.59 -147.58, 193.64 -147.85 C 193.69 -148.11, 193.64 -147.63, 193.64 -147.86 L 225.28 -147.86 ZM 157.7 -81.28 C 156.77 -80.52, 156.04 -79.9, 155.23 -79.17 C 154.42 -78.45, 153.85 -77.91, 153.17 -77.22 C 152.5 -76.54, 152.1 -76.11, 151.57 -75.47 C 151.05 -74.85, 150.82 -74.56, 150.43 -74 C 150.06 -73.47, 150 -73.36, 149.75 -72.9 C 149.52 -72.45, 149.57 -72.57, 149.44 -72.21 C 149.32 -71.87, 149.41 -72.2, 149.36 -71.93 C 149.31 -71.68, 149.35 -72.15, 149.35 -71.93 L 117.72 -71.93 C 117.72 -73.63, 117.94 -76, 118.24 -77.62 C 118.53 -79.23, 119.13 -81.42, 119.67 -82.93 C 120.21 -84.41, 121.08 -86.36, 121.81 -87.73 C 122.52 -89.08, 123.57 -90.78, 124.43 -92.03 C 125.29 -93.26, 126.44 -94.74, 127.41 -95.89 C 128.37 -97.03, 129.59 -98.35, 130.64 -99.43 C 131.69 -100.49, 132.96 -101.69, 134.09 -102.71 C 135.21 -103.72, 136.52 -104.83, 137.72 -105.81 L 157.7 -81.28 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

字母的几个部分由 `M` 分开，合起来填一次。把路径数据绑定到 `@d` 后也可以写 `draw svg(@d) | fill("accent");`。命令、相对坐标与椭圆弧的标志见[路径数据](../HELIXLANG.md#43-svg-路径数据)。

## 两个圆的差集

`difference` 从第一个区域扣去第二个区域。两个名字都用文本给出，先写左圆的 `"a"`，再写右圆的 `"b"`。
图中月牙的内弧沿右圆的边界。两个圆的轮廓用细笔保留。

```hxs
draw circle([60,60],48) | name("a") | stroke("text_dim");
draw circle([94,70],42) | name("b") | stroke("text_dim");
draw boolean("difference","a","b") | fill("accent") | stroke("none");
```

<!-- fig boolean-crescent -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="11.5 -112.5 125 101" width="125" height="101">
<circle cx="60" cy="-60" r="48" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="94" cy="-70" r="42" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -12 C 33.49 -12, 12 -33.49, 12 -60 C 12 -86.51, 33.49 -108, 60 -108 C 64.44 -108, 68.73 -107.4, 72.81 -106.27 L 72.81 -106.27 C 60.36 -98.98, 52 -85.47, 52 -70 C 52 -46.8, 70.8 -28, 94 -28 C 94.61 -28, 95.21 -28.01, 95.81 -28.04 C 87.02 -18.2, 74.23 -12, 60 -12 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

## 没有的

手册这两章还有几项，这里不实现：

- 手册中的 `plot` 在路径里按公式采样。HXS 可用 `range(100) | map(x => [@x,sin_deg(@x)]) as @curve;`
  生成采样点，再用 `draw line(@curve);` 画折线或 `draw spline(@curve);` 画过点曲线。
- **`double equal sign distance`**：按等号两条横线的间距取数，TikZ 用它模仿等号；它是一套
  字号与间距的换算，不是这里的一个数。
- **整页的淡出**：第 15 章其余的动作。裁切这一层已经有三处：`clip` 裁一组图元，
  `clip` 裁这一句下面的语句，`bbox` 与 `trim` 定纸的大小。一句自己的淡出有了（「淡出」），
  管到整页的那种没有；径向的两支（`circle with fuzzy edge`、`fuzzy ring`）也没有。
- **`shading` 的其余铺法**：`axis` / `radial` / `ball` 三个名字收了（「三种坡」）；库里其余
  的铺法（`color wheel`、bilinear 那一族）与内外两层色的键（`inner color=` 一类）没有。
- **`let` 操作**：手册的 `let \p1=(a) in` 是路径里的临时寄存器，只在那一句里有效。
  HXS 用 `as` 绑定变量（§2.9），名字从绑定处到所在块末尾可见。

## 透明组中的过点曲线

两个圆先画在同一组里，交叠处与两侧一样淡。上方圆弧经过中间点，下方的 Hobby 曲线经过四个点。

```hxs
draw group() | opacity(0.5) {
  draw circle([50,50],32) | fill("accent") | stroke("none");
  draw circle([90,50],32) | fill("accent") | stroke("none");
}
draw spline([10,60],[70,95],[130,60]) | via("arc") | stroke("text");
draw spline([10,15],[50,30],[90,5],[130,15]) | hobby() | stroke("warm");
```

<!-- fig isolated-curves -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="9.5 -95.5 121 93.21" width="121" height="93.20524">
<g opacity="0.5">
<circle cx="50" cy="-50" r="32" fill="#73d9ff"/>
<circle cx="90" cy="-50" r="32" fill="#73d9ff"/>
</g>
<path d="M 10 -60 C 22.23 -81.63, 45.15 -95, 70 -95 C 94.85 -95, 117.77 -81.63, 130 -60" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 10 -15 C 18.36 -28.53, 34.81 -34.7, 50 -30 C 65.25 -25.28, 75.03 -10.44, 90 -5 C 104.13 0.13, 119.95 -3.83, 130 -15" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 将数据点映射到画框

折线的数据范围是 0 到 1。映射后，两个端点分别落在六边形和五角星的中心。折线写在最后，所在组的深度为负，因此两个标记盖住线端。

```hxs
draw paths() | sides(6) | r(12) | at([20,20]) | fill("accent") {}
draw paths() | sides(5) | inner(6) | r(14) | angle(90) | at([120,70]) | fill("warm") {}
draw group() | depth(-1) {
  draw paths() | viewport([0,0,1,1,20,20,120,70]) | stroke("text") | width(2) {
    draw line([0,0],[0.5,0.8],[1,1]);
  }
}
```

<!-- fig viewport-symbols -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="8 -84 125.31 74.39" width="125.31479" height="74.3923">
<path d="M 20 -20 L 70 -60 L 120 -70" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 32 -20 L 26 -30.39 L 14 -30.39 L 8 -20 L 14 -9.61 L 26 -9.61 Z" fill="#73d9ff"/>
<path d="M 120 -84 L 116.47 -74.85 L 106.69 -74.33 L 114.29 -68.15 L 111.77 -58.67 L 120 -64 L 128.23 -58.67 L 125.71 -68.15 L 133.31 -74.33 L 123.53 -74.85 Z" fill="#ffb861"/>
</svg>
<!-- /fig -->

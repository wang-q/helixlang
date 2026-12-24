# 坐标

图上的每个位置都是一个坐标。这一页只讲坐标怎么写：每张卡片一句规则、四五行动代码、一张
图。图里的网格可以用来核对位置。

每张 SVG 图都由它上面的那段代码生成，`tests/topics.rs` 核对两者是否一致。规则见
[`README.md`](README.md)。

## 一个点

最简单的写法是一对数。其余几种是在说同一个点的另一种写法：给它起一个名字、取它边界上的
某个方位、从它出发沿某个方向走一段，或者用角度与距离表示。

### 两个数

`[x, y]` 的第一个数给出原点向右多远，第二个数给出原点向上多远。图中的格子只作参照：
`60` 表示 60，而不是两格。第二个数是负的，点落在原点下面。第二个圆心由第一个圆心向右移 120、向下移 84 得到。

```hxs
draw rect([0, -40],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
[60, 60] as @p;
draw circle(@p,4) | fill("warm");
draw @p | offset([120,-84]) | circle(4) | fill("warm");
```

<!-- fig absolute -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 220.5" width="241" height="220.5">
<rect x="0" y="-180" width="240" height="220" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-60" r="4" fill="#ffb861"/>
<circle cx="180" cy="24" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

### 一步一步

`advance([60,0])` 从参考点向右走 60，终点成为新的参考点。`relative([60,0])` 也向右走 60，
保留原参考点。左边三步连着走，画出三边。右边三步都从起点量，第二步落在起点正上方，
第三步落在起点左边。步长也可以是极坐标，`polar(30,70) | advance()` 朝 30° 走 70。

从形状名起步时，位移从中心量。`draw line("r",advance([0,50]));` 的终点在中心上方 50，
路径本身仍从边界出发。

手册那两个例子都写了 `close`，每一步的偏移又正好是方框的下一个角，所以两张图一样，分别
只在文字里。这里不闭合，两条路径因此不同。

```hxs
draw rect([0, 0],[240, 90]) | fill("bg");
draw grid([0, 0],[240, 90],20) | stroke("border");
draw line([20, 10],advance([60, 0]),advance([0, 60]),advance([-60, 0])) | stroke("accent") | width(2);
draw circle([20, 10],3) | fill("accent");
draw line([160, 10],relative([60, 0]),relative([0, 60]),relative([-60, 0])) | stroke("warm") | width(2);
draw circle([160, 10],3) | fill("warm");
```

<!-- fig one-step -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -90.5 241 91" width="241" height="91">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -0 L 20 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -0 L 40 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 140 -0 L 140 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220 -0 L 220 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 240 -20" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 240 -40" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 240 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -10 L 80 -10 L 80 -70 L 20 -70" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="20" cy="-10" r="3" fill="#73d9ff"/>
<path d="M 160 -10 L 220 -10 L 160 -70 L 100 -10" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="160" cy="-10" r="3" fill="#ffb861"/>
</svg>
<!-- /fig -->

### 一个名字

`draw point([60,60],"a");` 给这个点起名 `a`，此后 `"a"` 指的就是它。也可以先写 `"a" as @id;`，再写 `name(@id)`。
名字须是非空文本。给点取名 `"123"` 时写 `name("123")`，去掉引号是数，会在命名处报错。
名字在点与形状表、路径表内都不能重复；两张表分开，所以一个点和一条路径可以同名。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw point([60, 60],"a") | dot() | fill("warm");
draw line("a",[180, 120]) | stroke("accent") | width(1.6);
```

<!-- fig named -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-60" r="2" fill="#ffb861"/>
<path d="M 60 -60 L 180 -120" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 连两个形状

`line("a","b")` 的两端停在两个形状的边界上，不停在中心。形状名没写方位时，端点取两个中心
连线的方向与边界的交点，两端各算各的。
把起点改成 `anchor("a","center")` 就从椭圆中心画起。`"a" | offset([0,0])` 也从中心起笔。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw ellipse([80, 112]) | rotate(10) | name("a") | inset(12) | text("一个椭圆") | stroke("text_dim")
    | fill("track");
draw circle([190, 50],34) | name("b") | text("一个圆") | stroke("text_dim") | fill("track");
draw line("a","b") | width(2) | stroke("accent");
```

<!-- fig to-shapes -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130.14 -120.84 C 127.53 -135.61, 102.98 -143.62, 75.28 -138.74 C 47.59 -133.86, 27.26 -117.93, 29.86 -103.16 C 32.47 -88.39, 57.02 -80.38, 84.72 -85.26 C 112.41 -90.14, 132.74 -106.07, 130.14 -120.84 Z" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="-107.2" transform="rotate(-10 80 -112)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">一个椭圆</text>
<circle cx="190" cy="-50" r="34" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="190" y="-45.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">一个圆</text>
<path d="M 111.25 -94.38 L 160.38 -66.69" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

图中线从椭圆的长轴右侧出发，不落在中心；圆的边界是弧，端点落在弧上。写了方位的
`anchor("a","west")` 是作者给的位置，不再裁。折线中间的形状不裁，线经过的是写下的那个坐标。
手册那一幅的椭圆转了 10°，这里也转了 10°：形状自己的 `rotate` 是下一张卡。

### 形状自己转

`rect` 与 `ellipse` 收 `rotate`，度，逆时针为正。转轴是形状写下的那个坐标，两个角的盒子与
`fit` 的框绕自己的中心转；键与报错见 [`HELIXLANG.md`](../HELIXLANG.md) §2.2。几何、方位词与
字一起转，TikZ 的 `\node[rotate=20]` 是同一件事（`pgfmanual-en-tikz-shapes.tex:1802`）。

```hxs
draw rect([0, 0],[300, 200]) | fill("bg");
draw grid([0, 0],[300, 200],30) | stroke("border");
draw rect([80, 120]) | size([120, 48]) | rotate(20) | name("r") | text("A rectangle") | fill("track")
    | stroke("text_dim");
draw ellipse([210, 65]) | size([130, 56]) | rotate(-30) | name("e") | text("An ellipse")
    | fill("track") | stroke("text_dim");
draw line("r","e") | width(2) | stroke("accent") | arrow("end");
draw "r" | anchor("north") | circle(3) | fill("warm");
```

<!-- fig rotate -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -200.5 301 201" width="301" height="201">
<rect x="0" y="-200" width="300" height="200" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 270 -0 L 270 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 300 -0 L 300 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 300 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 300 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 300 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 300 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 300 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 300 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 300 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 31.83 -76.93 L 144.59 -117.97 L 128.17 -163.07 L 15.41 -122.03 Z" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="-115.2" transform="rotate(-20 80 -120)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A rectangle</text>
<path d="M 266.29 -32.5 C 274.02 -45.89, 255.09 -71.3, 224 -89.25 C 192.91 -107.2, 161.44 -110.89, 153.71 -97.5 C 145.98 -84.11, 164.91 -58.7, 196 -40.75 C 227.09 -22.8, 258.56 -19.11, 266.29 -32.5 Z" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="-60.2" transform="rotate(30 210 -65)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">An ellipse</text>
<path d="M 112.45 -106.27 L 149.84 -90.45" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 152.03 -89.52 L 144.46 -97.29 L 141.19 -89.55 Z" fill="#73d9ff"/>
<circle cx="71.79" cy="-142.55" r="3" fill="#ffb861"/>
</svg>
<!-- /fig -->

红点在 `anchor("r","north")` 上：转了 20° 的盒子，`north` 从正上方移到左上，框里的字也斜着排。
连线停在这条转过的边上：`line("r","e")` 的两端都取转过的边界。椭圆那一端也一样，两条半轴
跟着转，射线碰到的是转过的曲线。

画出来是四个角的一条闭合路径，椭圆是四段三次曲线：SVG 的 `<rect>` 与 `<ellipse>` 都没有
rotation。`circle` 不收这个键，圆的边转过去还是同一个圆，方位词也仍是东南西北，要转的是
字，字另写一条 `text(@p,@s) | rotate(30)`。

### 四个形状一张图

手册 142 页的最后一张图：四个形状，三种线。图里每个形状的位置与尺寸都写死，这里也一样。

```hxs
draw rect([0, 0],[420, 300]) | fill("bg");
draw grid([0, 0],[420, 300],30) | stroke("border");
draw ellipse([70, 90]) | rotate(10) | name("a") | text("An ellipse") | fill("track")
    | stroke("text_dim");
draw circle([210, 30],30) | name("b") | text("A circle") | fill("track") | stroke("text_dim");
draw rect([150, 210]) | size([120, 32]) | rotate(20) | name("c") | text("A rectangle") | fill("track")
    | stroke("text_dim");
draw rect([330, 210]) | size([160, 32]) | rotate(-30) | name("d") | text("Another rectangle")
    | fill("track") | stroke("text_dim");
draw line(anchor("a","south"),"b") | width(3) | stroke("text");
draw line("b","c") | width(3) | stroke("text");
draw line("c","d") | width(3) | stroke("text");
draw line("a",vh([150, 260]),"c") | width(3) | stroke("warm");
draw line("c",vh("b")) | width(3) | stroke("warm") | arrow("end");
draw curve("b",offset("b",[130, 0]),offset("d",[0, -70]),"d") | width(3) | stroke("accent")
    | arrow("both");
```

<!-- fig four-shapes -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -300.5 421 301" width="421" height="301">
<rect x="0" y="-300" width="420" height="300" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 270 -0 L 270 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 300 -0 L 300 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 330 -0 L 330 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 360 -0 L 360 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 390 -0 L 390 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 420 -0 L 420 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 420 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 420 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 420 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 420 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 420 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 420 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 420 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -210 L 420 -210" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -240 L 420 -240" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -270 L 420 -270" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -300 L 420 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 109.42 -96.95 C 108.03 -104.8, 89.26 -108.04, 67.5 -104.21 C 45.73 -100.37, 29.2 -90.9, 30.58 -83.05 C 31.97 -75.2, 50.74 -71.96, 72.5 -75.79 C 94.27 -79.63, 110.8 -89.1, 109.42 -96.95 Z" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="-85.2" transform="rotate(-10 70 -90)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">An ellipse</text>
<circle cx="210" cy="-30" r="30" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="-25.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A circle</text>
<path d="M 99.09 -174.44 L 211.85 -215.49 L 200.91 -245.56 L 88.15 -204.51 Z" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="-205.2" transform="rotate(-20 150 -210)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A rectangle</text>
<path d="M 252.72 -236.14 L 391.28 -156.14 L 407.28 -183.86 L 268.72 -263.86 Z" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="330" y="-205.2" transform="rotate(30 330 -210)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Another rectangle</text>
<path d="M 72.5 -75.79 L 181.54 -39.48" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 200.51 -58.46 L 155.06 -194.82" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 196.78 -210 L 298 -210" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 70 -104.62 L 70 -260 L 150 -260 L 150 -227.03" fill="none" stroke="#ffb861" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 150 -192.97 L 150 -30 L 176.43 -30" fill="none" stroke="#ffb861" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 180 -30 L 168 -35.04 L 168 -24.96 Z" fill="#ffb861"/>
<path d="M 243.58 -30.05 C 337.57 -32.6, 330.39 -135.76, 330.01 -187.96" fill="none" stroke="#73d9ff" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 330 -191.53 L 324.99 -179.52 L 335.07 -179.55 Z" fill="#73d9ff"/>
<path d="M 240.01 -30 L 252.01 -24.95 L 252.02 -35.03 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

黑线从椭圆的 `south` 出发，经过圆与两个盒子，停在第四个形状的边上。TikZ 把这一串写在一个
分号里，经过的形状各算两个边界点、中间插一次 move-to；这里一句话只画一条连续路径，所以按
经过的形状断成三句，画出来一样：每句的两端各停在自己的形状上。

红线用 `vh` 先竖后横，用 `hv` 先横后竖。把终点写在括号里，如 `line("a",vh("b"))`，拐点由两端算出。
要单独取出这个点，用 `xy("p","o")` 取 p 的横坐标与 o 的纵坐标。经过
`A rectangle` 时这条线同样断开。蓝线是 `curve`，两个控制点相对两端各走 130 与 −70，拱顶
落在两个形状之间。

椭圆转 10°，两个盒子各转 20° 与 −30°，框里的字跟着斜。

### 名字上的方位

`rect(@a,@b) | name("b")` 之后，`anchor("b","north")`、`anchor("b","east")`、`anchor("b","center")` 都是坐标：前两个指向形状边界上的
对应位置，`center` 是中心。九个方位词可以出现在任何收坐标的地方，所以一条线的两端可以直接写成
`anchor("b","north")` 与 `anchor("b","east")`。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw rect([90, 80]) | size([90, 60]) | name("b") | corner(8) | fill("track") | stroke("text_dim")
    | width(1);
draw line(anchor("b","north"),anchor("b","east")) | stroke("accent") | width(1.6);
draw "b" | anchor("west") | circle(4) | fill("warm");
```

<!-- fig anchors -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="45" y="-110" width="90" height="60" rx="8" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -110 L 135 -80" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="45" cy="-80" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

### 名字上的角度

`anchor("b",30)` 是从中心沿 30° 射出的射线与边界的交点，交点落在射线先碰到的那条边上：30° 在右边，
135° 在上边。

九个方位词不是角度的特例，只有圆与正方形上两者才重合。盒子的 `north_east` 是盒角，45° 的射线只有
正方形才穿到那里：这个 120×80 的盒子，45° 落在上边，离盒角 20 像素。椭圆的角词朝外接盒
的角，同样不是 45° 那条射线。

手册那一幅画在椭圆上，射线碰到的是曲线，没有哪条边先被碰到；这里用盒子，是为了让"先碰到
哪条边"看得出来。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw rect([120, 90]) | size([120, 80]) | name("b") | corner(8) | fill("track") | stroke("text_dim")
    | width(1);
draw line(anchor("b","center"),anchor("b",30)) | stroke("text_dim") | dash([3,3]);
draw "b" | anchor(30) | circle(5) | fill("accent");
draw "b" | anchor(135) | circle(5) | fill("warm");
```

<!-- fig angle-on-box -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="60" y="-130" width="120" height="80" rx="8" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -90 L 180 -124.64" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="180" cy="-124.64" r="5" fill="#73d9ff"/>
<circle cx="80" cy="-130" r="5" fill="#ffb861"/>
</svg>
<!-- /fig -->

### 一个角度

`polar(30,120)` 从原点沿 30° 方向量出 120 像素。角度和半径都可以计算。
写过 `30 as @a;` 后，`polar(@a,abs(-120))` 给出同一个点。要绕别的点摆放，可以用
`group() | at(@p)` 移动原点。角度逆时针为正，纵坐标向上，所以 30° 指向右上方。
图中斜线的终点与圆心重合。沿两条虚线读出横坐标 103.92、纵坐标 60。

```hxs
draw rect([-20, -20],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
30 as @a;
draw line([0, 0],polar(@a,abs(-120))) | stroke("accent") | width(1.6);
draw circle([0, 0],4) | fill("warm");
polar(30,120) as @p;
@p | xy([0,0]) as @foot;
draw line(@p,@foot) | stroke("text_dim") | dash([3,3]);
draw line([0, 0],@foot) | stroke("text_dim") | dash([3,3]);
draw circle(@p,4) | fill("warm");
```

<!-- fig polar -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -180.5 260.5 200.5" width="260.5" height="200.5">
<rect x="-20" y="-180" width="260" height="200" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 103.92 -60" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="4" fill="#ffb861"/>
<path d="M 103.92 -60 L 103.92 -0" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 0 -0 L 103.92 -0" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="103.92" cy="-60" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

### 多边形的顶点

正多边形的顶点是一组等分的角度：`polar(0,70)`、`polar(60,70)`，一直到 `polar(300,70)`，`close` 把最后一个点
接回第一个。极坐标从原点量起，所以六个点要围着别的中心摆时，`at` 先把原点挪过去。
图中虚线是其中一条半径，六个顶点离中心都是 70。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw group() | at([120, 90]) {
  draw line(polar(0,70),polar(60,70),polar(120,70),polar(180,70),polar(240,70),polar(300,70)) | close()
      | stroke("accent") | width(1.6);
  draw line([0, 0],polar(0,70)) | stroke("text_dim") | dash([3,3]);
  draw circle([0, 0],3) | fill("warm");
  draw circle(polar(0,70),3) | fill("warm");
}
```

<!-- fig polygon -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 190 -90 L 155 -150.62 L 85 -150.62 L 50 -90 L 85 -29.38 L 155 -29.38 Z" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 120 -90 L 190 -90" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="120" cy="-90" r="3" fill="#ffb861"/>
<circle cx="190" cy="-90" r="3" fill="#ffb861"/>
</svg>
<!-- /fig -->

### 第三条轴

图里只有两根轴。立体图的第三条轴是一条写下来的对角线，这里取 `[23.1, 23.1]`，不用 TikZ 默认的
`z`（那是 `(-3.85mm, -3.85mm)`，按 1cm = 60 算大小一样，方向朝左下）。立方体的每个顶点都是三根轴的倍数
加起来，前后两个面差一个 `z`，图中右上那条斜边就是这个差，两端各标一个点：从前面的
`[120, 100]` 到后面的 `[143.1, 123.1]`。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw line([60, 40],[120, 40],[120, 100],[60, 100]) | close() | stroke("accent") | width(1.6);
draw line([60, 100],[83.1, 123.1],[143.1, 123.1],[143.1, 63.1],[120, 40]) | stroke("accent")
    | width(1.6);
draw line([120, 100],[143.1, 123.1]) | stroke("accent") | width(1.6);
draw circle([120, 100],3) | fill("warm");
draw circle([143.1, 123.1],3) | fill("warm");
```

<!-- fig third-axis -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -180 240 180" width="240" height="180">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 60 -40 L 120 -40 L 120 -100 L 60 -100 Z" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 60 -100 L 83.1 -123.1 L 143.1 -123.1 L 143.1 -63.1 L 120 -40" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 120 -100 L 143.1 -123.1" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="120" cy="-100" r="3" fill="#ffb861"/>
<circle cx="143.1" cy="-123.1" r="3" fill="#ffb861"/>
</svg>
<!-- /fig -->

## 别的点

下面这些坐标不直接给出位置，而是由别的点算出来。改一个数，算出来的点都跟着变。

### 路上的一段

`on_path("s",t)` 里的 `t` 是弧长的比例，不是横坐标的比例。图中折线总长 180，走一半正好落在拐角，
而不是两端连线的中点。`t` 的范围包括 0 和 1。超出范围或转成单精度时从非零数变成零，都会报错。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw line([30, 120],[120, 120],[120, 30]) | name("s") | stroke("text_dim") | width(1.6);
draw "s" | on_path(0.25) | circle(4) | fill("warm");
draw "s" | on_path(0.5) | circle(4) | fill("match");
draw "s" | on_path(0.75) | circle(4) | fill("warm");
```

<!-- fig onpath -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -120 L 120 -120 L 120 -30" fill="none" stroke="#808ca6" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="75" cy="-120" r="4" fill="#ffb861"/>
<circle cx="120" cy="-120" r="4" fill="#6bf2ad"/>
<circle cx="120" cy="-75" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

### 两条线的十字

`xy("b","a")` 取 b 的横坐标与 a 的纵坐标，`xy("a","b")` 取 a 的横坐标与 b 的纵坐标。
函数只给出点。图中的虚线从 a 先横后竖，经过第一个点。实线先竖后横，经过第二个点。
只画折线可以写 `draw line("a",hv("b"));` 或 `draw line("a",vh("b"));`，见[直角拐弯](paths.md#直角拐弯)。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw point([60, 60],"a") | dot() | fill("warm");
draw point([180, 120],"b") | dot() | fill("warm");
draw line("a",xy("b","a"),"b") | stroke("text_dim") | dash([3,3]);
draw line("a",xy("a","b"),"b") | stroke("accent") | width(1.6);
```

<!-- fig cross -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-60" r="2" fill="#ffb861"/>
<circle cx="180" cy="-120" r="2" fill="#ffb861"/>
<path d="M 60 -60 L 180 -60 L 180 -120" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 60 -60 L 60 -120 L 180 -120" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 加一段位移

`offset` 把位移数组的两个分量分别加到点的横坐标和纵坐标上。
先用 `xy("b","a")` 取 b 的横坐标和 a 的纵坐标，再把这个交点向上移一个半网格。
写成 `"a" | xy("b",_)` 时，`_` 把 a 放在第二项，得到同一个交点。
图中每格 30，蓝点在绿点上方 45。位移可直接写成 `[0,45]`。
`@cross` 保存整个交点。`xy("b","a")` 要等到布局时才知道两个数，若用 `as [@x,@y]`，
解构得到的是[记录的两项](../HELIXLANG.md#291-算术)。

```hxs
30 as @step;
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],@step) | stroke("border");
draw point([60, 45],"a") | dot() | fill("warm");
draw point([180, 150],"b") | dot() | fill("warm");
"a" | xy("b",_) as @cross;
@cross | offset([0, 1.5 * @step]) as @top;
draw line("a",@cross) | stroke("text_dim") | dash([3,3]);
draw line("b",@cross) | stroke("text_dim") | dash([3,3]);
draw circle(@cross,4) | fill("match");
draw line(@cross,@top) | stroke("accent") | width(1.6);
draw circle(@top,5) | fill("accent");
```

<!-- fig offset -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-45" r="2" fill="#ffb861"/>
<circle cx="180" cy="-150" r="2" fill="#ffb861"/>
<path d="M 60 -45 L 180 -45" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 180 -150 L 180 -45" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="180" cy="-45" r="4" fill="#6bf2ad"/>
<path d="M 180 -45 L 180 -90" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="180" cy="-90" r="5" fill="#73d9ff"/>
</svg>
<!-- /fig -->

### 沿一个方向平移

`offset([150,150],[60,0])` 把点向右移 60，只改变这一处的坐标。把位移的第一项写成零，
点就只沿纵轴移动。位移在语句自己的坐标系里量，随组的 `rotate` 一起转。

```hxs
draw rect([0, 0],[240, 150]) | fill("bg");
draw grid([0, 0],[240, 150],30) | stroke("border");
draw line([30, 30],[150, 150]) | stroke("text") | width(2);
draw line([30, 30],offset([150, 150],[60,0])) | stroke("warm") | width(2);
draw [150, 150] | offset(polar(-30,50)) | circle(4) | fill("accent");
```

<!-- fig shift -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -151 241 151.5" width="241" height="151.5">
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
<path d="M 30 -30 L 150 -150" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30 -30 L 210 -150" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="193.3" cy="-125" r="4" fill="#73d9ff"/>
</svg>
<!-- /fig -->

白线从 `[30,30]` 到 `[150,150]`。橙线的起点相同，终点从 `[150,150]` 向右平移 60，
落在两格以外。蓝点也从 `[150,150]` 量起，位移为 `polar(-30,50)`，所以落在白线终点的右下方。

步进中也可计算位移。`polar(30,100) | offset(polar(135,18)) | advance()` 把两段位移相加，
从参考点出发走一步。`offset` 的第二项必须是两个数，给出形状名会报错。

### 从边界量起的距离

`beside("r","right",90)` 从 `r` 的右边向右量 90，落在蓝点的圆心。蓝点半径为 4，
它与框之间的空白宽 86。两个方向词可以连写成一个角。`right` 与 `above` 一起写，起步点是右上角，
也就是 `anchor("r","north_east")`。

角上写一个数，量的是沿对角线走出去多远：`60` 让两根轴各走 60/√2 ≈ 42.4，斜长正好 60。要两
根轴各自走一个数，写一对 `[60,20]`，前面是横、后面是纵；一对数按轴读，不除 √2。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw rect([60, 60]) | size([60, 60]) | name("r") | corner(6) | fill("track") | stroke("text_dim")
    | width(1);
draw line(anchor("r","east"),beside("r","right",90)) | stroke("text_dim") | dash([3,3]);
draw "r" | beside("right",90) | circle(4) | fill("accent");
draw line(beside("r","right above",0),beside("r","right above",60)) | stroke("match") | dash([3,3]);
draw "r" | beside("right above",60) | circle(4) | fill("match");
draw line(beside("r","right above",0),beside("r","right above",[60, 20])) | stroke("warm")
    | dash([3,3]);
draw "r" | beside("right above",[60, 20]) | circle(4) | fill("warm");
```


<!-- fig aside -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="30" y="-90" width="60" height="60" rx="6" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -60 L 180 -60" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="180" cy="-60" r="4" fill="#73d9ff"/>
<path d="M 90 -90 L 132.43 -132.43" fill="none" stroke="#6bf2ad" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="132.43" cy="-132.43" r="4" fill="#6bf2ad"/>
<path d="M 90 -90 L 150 -110" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="150" cy="-110" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

图中两段虚线从同一个角出发：绿色那一段到 `60`，斜着量；橙色那一段到 `[60,20]`，横 60、纵 20。
同一个数写成一对 `[60,60]`，落点就在绿色那段的延长线上，正对格点。

### 量中心

`anchor("a","center") | beside("below",60)` 从 `a` 的中心向下量 60。两个框的高度分别为 30 和 40，
两边的间隙为 60 − 15 − 20 = 25。改成 `beside("a","below",60)` 就从 `a` 的下边起步，第二个框的中心
会再向下移 15。图中的两个中心都落在格点上，TikZ 的
`on grid` 这个名字说的是这件事。TikZ 把它写成键，把两边的锚都换成 `center`
（`tikzlibrarypositioning.code.tex:98-110`）。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw rect([55, 105],[125, 135]) | name("a") | corner(6) | fill("track") | stroke("text_dim") | width(1);
anchor("a","center") as @center;
draw @center | beside("below",60) | rect() | size([50, 40]) | name("b") | corner(6) | fill("track")
    | stroke("text_dim") | width(1);
draw line(@center,anchor("b","center")) | stroke("text_dim") | dash([3,3]);
draw circle(@center,4) | fill("accent");
draw circle("b",4) | fill("match");
```

<!-- fig centres -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="55" y="-135" width="70" height="30" rx="6" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<rect x="65" y="-80" width="50" height="40" rx="6" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -120 L 90 -60" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="90" cy="-120" r="4" fill="#73d9ff"/>
<circle cx="90" cy="-60" r="4" fill="#6bf2ad"/>
</svg>
<!-- /fig -->

### 不写距离时走多远

`beside("r","right")` 省略距离时用 `spacing` 的值。初值为 `[60,60]`，两根轴各 60。
`spacing(60)` 把斜向距离设为 60，每根轴各走约 42.4。`spacing([60,60])` 在角上沿两根轴各走 60。
TikZ 把同一个设置叫 `node distance`，初值 `1cm and 1cm` 也是一对（`pgfmanual-en-tikz-shapes.tex:1529`）。

```hxs
draw rect([0, 0],[300, 420]) | fill("bg");
draw grid([0, 0],[300, 420],30) | stroke("border");
draw text([14, 404],"spacing(60)") | anchor("west");
draw text([14, 204],"spacing(\\[60,60])") | anchor("west");
["left","right","above","below"] as @axes;
["above left","above right","below left","below right"] as @corners;
draw group() | at([150, 330]) | spacing(60) {
  draw circle([0, 0],9) | name("u") | fill("track");
  anchor("u","center") as @center;
  each @axes as @dir { draw @center | beside(@dir) | circle(6) | fill("accent"); }
  each @corners as @dir { draw @center | beside(@dir) | circle(6) | fill("warm"); }
}
draw group() | at([150, 110]) | spacing([60,60]) {
  draw circle([0, 0],9) | name("v") | fill("track");
  anchor("v","center") as @center;
  each @axes as @dir { draw @center | beside(@dir) | circle(6) | fill("accent"); }
  each @corners as @dir { draw @center | beside(@dir) | circle(6) | fill("warm"); }
}
```

<!-- fig spacing-corner -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -420.5 301 421" width="301" height="421">
<rect x="0" y="-420" width="300" height="420" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 270 -0 L 270 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 300 -0 L 300 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 300 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 300 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 300 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 300 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 300 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 300 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 300 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -210 L 300 -210" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -240 L 300 -240" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -270 L 300 -270" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -300 L 300 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -330 L 300 -330" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -360 L 300 -360" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -390 L 300 -390" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -420 L 300 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="14" y="-399.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">spacing(60)</text>
<text x="14" y="-199.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">spacing([60,60])</text>
<circle cx="150" cy="-330" r="9" fill="#73d9ff29"/>
<circle cx="90" cy="-330" r="6" fill="#73d9ff"/>
<circle cx="210" cy="-330" r="6" fill="#73d9ff"/>
<circle cx="150" cy="-390" r="6" fill="#73d9ff"/>
<circle cx="150" cy="-270" r="6" fill="#73d9ff"/>
<circle cx="107.57" cy="-372.43" r="6" fill="#ffb861"/>
<circle cx="192.43" cy="-372.43" r="6" fill="#ffb861"/>
<circle cx="107.57" cy="-287.57" r="6" fill="#ffb861"/>
<circle cx="192.43" cy="-287.57" r="6" fill="#ffb861"/>
<circle cx="150" cy="-110" r="9" fill="#73d9ff29"/>
<circle cx="90" cy="-110" r="6" fill="#73d9ff"/>
<circle cx="210" cy="-110" r="6" fill="#73d9ff"/>
<circle cx="150" cy="-170" r="6" fill="#73d9ff"/>
<circle cx="150" cy="-50" r="6" fill="#73d9ff"/>
<circle cx="90" cy="-170" r="6" fill="#ffb861"/>
<circle cx="210" cy="-170" r="6" fill="#ffb861"/>
<circle cx="90" cy="-50" r="6" fill="#ffb861"/>
<circle cx="210" cy="-50" r="6" fill="#ffb861"/>
</svg>
<!-- /fig -->

两组只差这一处：上面那组四个角上的点挤在里面，下面那组的正对格点。四个正方向的点两组
一样，因为一个数在单根轴上也走 60。

`spacing([90,20])` 把横向间距设为 90，纵向间距设为 20。斜向同时使用两个数。TikZ 的 `A and B` 在源码里把 `and` 之后那个数给 x
（`tikzlibrarypositioning.code.tex:76`），这里按先横后纵，与 `spacing` 在别处的一对数
是同一次序。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw rect([60, 90],[130, 130]) | name("r") | corner(6) | fill("track") | stroke("text_dim") | width(1);
draw group() | spacing([90,20]) {
  draw line(anchor("r","east"),beside("r","right")) | stroke("text_dim") | dash([3,3]);
  draw line(anchor("r","south"),beside("r","below")) | stroke("text_dim") | dash([3,3]);
  draw "r" | beside("right") | circle(4) | fill("accent");
  draw "r" | beside("below") | circle(4) | fill("match");
  draw "r" | beside("right below") | circle(4) | fill("warm");
}
```

<!-- fig spacing -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="60" y="-130" width="70" height="40" rx="6" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130 -110 L 220 -110" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 95 -90 L 95 -70" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="220" cy="-110" r="4" fill="#73d9ff"/>
<circle cx="95" cy="-70" r="4" fill="#6bf2ad"/>
<circle cx="220" cy="-70" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

青色的点从右边出去 90，绿色的从下边出来 20，橙色的那个写在角上，横着走 90、竖着走 20。
两段虚线就是这两个数。

组的 `at` 使用外层间距。组内的 `beside` 省略距离时采用本组的 `spacing`，子组没有设置时沿用父组的间距。
离开组后恢复外层间距。

### 两点之间的几分之几

`lerp("a","b",0.25)` 取从 a 到 b 这条直线的四分之一处。比例可以小于 0 或大于 1，
例如 1.25 落在 b 之外的延长线上。要沿路径量弧长，用 `on_path("s",t)`，比例限于 0 到 1。
取中点后再平移的例子见[用管道放置标注](#用管道放置标注)。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw point([30, 30],"a") | dot() | fill("warm");
draw point([210, 150],"b") | dot() | fill("warm");
draw line("a","b") | stroke("text_dim");
draw "a" | lerp("b",0.25) | circle(4) | fill("accent");
draw "a" | lerp("b",0.75) | circle(4) | fill("accent");
```

<!-- fig partway -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="30" cy="-30" r="2" fill="#ffb861"/>
<circle cx="210" cy="-150" r="2" fill="#ffb861"/>
<path d="M 30 -30 L 210 -150" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="75" cy="-60" r="4" fill="#73d9ff"/>
<circle cx="165" cy="-120" r="4" fill="#73d9ff"/>
</svg>
<!-- /fig -->

### 按长度走

`toward("a","b",60)` 从 a 沿着 b 的方向走 60 像素。`lerp("a","b",0.5)` 走全程的一半。
图中两点相距 180，蓝点走了两格，绿点走了三格。把 b 沿同一条射线向远处移动，
蓝点保持原位，绿点随 b 移动。一厘米折合 60 个逻辑像素，写长度时给换算后的数值。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw point([30, 60],"a") | dot() | fill("warm");
draw point([210, 60],"b") | dot() | fill("warm");
draw line("a","b") | stroke("text_dim");
draw "a" | toward("b",60) | circle(5) | fill("accent");
draw "a" | lerp("b",0.5) | circle(5) | fill("match");
```

<!-- fig distance -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="30" cy="-60" r="2" fill="#ffb861"/>
<circle cx="210" cy="-60" r="2" fill="#ffb861"/>
<path d="M 30 -60 L 210 -60" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="90" cy="-60" r="5" fill="#73d9ff"/>
<circle cx="120" cy="-60" r="5" fill="#6bf2ad"/>
</svg>
<!-- /fig -->

### 转过去再走

第四个实参给出射线绕起点旋转的角度。`toward("a","b",60,90)` 先把由 a 指向 b 的射线
逆时针转 90°，再走 60。图中 b 在 a 的右边，所以这个点落在 a 的上方。角度改成 −90° 时落在下方。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw point([60, 90],"a") | dot() | fill("warm");
draw point([200, 90],"b") | dot() | fill("warm");
draw line("a","b") | stroke("text_dim");
draw line("a",toward("a","b",60,90)) | stroke("accent") | width(1.2);
draw line("a",toward("a","b",60,-90)) | stroke("warm") | width(1.2);
draw "a" | toward("b",60,90) | circle(5) | fill("accent");
draw "a" | toward("b",60,-90) | circle(5) | fill("warm");
```

<!-- fig turned-length -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-90" r="2" fill="#ffb861"/>
<circle cx="200" cy="-90" r="2" fill="#ffb861"/>
<path d="M 60 -90 L 200 -90" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -90 L 60 -150" fill="none" stroke="#73d9ff" stroke-width="1.2" stroke-miterlimit="10"/>
<path d="M 60 -90 L 60 -30" fill="none" stroke="#ffb861" stroke-width="1.2" stroke-miterlimit="10"/>
<circle cx="60" cy="-150" r="5" fill="#73d9ff"/>
<circle cx="60" cy="-30" r="5" fill="#ffb861"/>
</svg>
<!-- /fig -->

### 拐过来的下一步

`polar(-45,60) | turn()` 从上一点出发，把到达该点的方向顺时针转 45° 再走 60。
管道把极坐标给出的位移传给 `turn`，所以它的圆括号里不再写实参。
手册将它定义为把原点移到上一个点，把横轴转到那一截的切向上（`pgfmanual-en-tikz-coordinates.tex:974`）。

它要两个点，所以在同一条 `line` 里写在第二个点之后才有位置与朝向。下图前两点是写好的
(30, 30) 与 (110, 110)，之后每一步只说转多少度、走多远：−45° 把上坡放平，−30° 把平路压
下去。后两段各 60 像素，等于手册的 1cm。折线的最后一点因此不必先算出来。

```hxs
draw rect([0, 0],[260, 200]) | fill("bg");
draw grid([0, 0],[260, 200],20) | stroke("border");
draw line([30, 30],[110, 110],
    polar(-45,60) | turn(),
    polar(-30,60) | turn())
    | stroke("accent") | width(1.6);
draw arc([110, 110]) | r(34) | from(0) | to(45) | stroke("warm") | width(1);
draw arc([170, 110]) | r(34) | from(-30) | to(0) | stroke("warm") | width(1);
draw circle([30, 30],4) | fill("text_dim");
draw circle([110, 110],4) | fill("accent");
draw circle([170, 110],4) | fill("accent");
draw circle([221.96, 80],4) | fill("accent");
draw text([108, 148],"-45°") | size(11) | color("warm");
draw text([194, 52],"-30°") | size(11) | color("warm");
draw text([36, 18],"起点") | size(10) | color("text_dim");
```

<!-- fig turn-step -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -200.5 261 201" width="261" height="201">
<rect x="0" y="-200" width="260" height="200" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -0 L 20 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -0 L 40 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 140 -0 L 140 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220 -0 L 220 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 260 -0 L 260 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 260 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 260 -20" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 260 -40" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 260 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 260 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 260 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 260 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -140 L 260 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -160 L 260 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 260 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -200 L 260 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -30 L 110 -110 L 170 -110 L 221.96 -80" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 144 -110 A 34 34 0 0 0 134.04 -134.04" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 199.44 -93 A 34 34 0 0 0 204 -110" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="30" cy="-30" r="4" fill="#808ca6"/>
<circle cx="110" cy="-110" r="4" fill="#73d9ff"/>
<circle cx="170" cy="-110" r="4" fill="#73d9ff"/>
<circle cx="221.96" cy="-80" r="4" fill="#73d9ff"/>
<text x="108" y="-148" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="start">-45°</text>
<text x="194" y="-52" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="start">-30°</text>
<text x="36" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#808ca6" text-anchor="start">起点</text>
</svg>
<!-- /fig -->

步子也可以写一对数：`turn([10, 4])` 是顺着刚才的走向 10、朝左手边 4。两个数在转过的框里
量，所以同一步在平路与在上坡落在不同的地方。

写在 `line` 的第一个点上，它接的是**上一条语句**：这一句从上一笔画到的地方起笔，`turn` 给出
的是第二点，两点之间那一段也画出来。下图先画一段四分之一圆弧，再从弧的端点顺着切线接一条
折线；虚线是那一点的半径，切线与它垂直。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],20) | stroke("border");
draw line([80, 60],[80, 120]) | stroke("warm") | width(1) | dash([3,3]);
draw arc([80, 60]) | r(60) | from(0) | to(90) | stroke("accent") | width(1.6);
draw line(turn([40,0]),[20, 120]) | stroke("accent") | width(1.6);
draw circle([80, 120],4) | fill("text_dim");
draw text([86, 96],"半径") | size(10) | color("warm");
draw text([44, 132],"切向") | size(10) | color("accent");
```

<!-- fig turn-after-arc -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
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
<path d="M 80 -60 L 80 -120" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 140 -60 A 60 60 0 0 0 80 -120" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 80 -120 L 40 -120 L 20 -120" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="80" cy="-120" r="4" fill="#808ca6"/>
<text x="86" y="-96" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#ffb861" text-anchor="start">半径</text>
<text x="44" y="-132" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#73d9ff" text-anchor="start">切向</text>
</svg>
<!-- /fig -->

### 勾回来

`curve` 的控制点也能写 `turn`，读的仍是接上来的那一截：一段的三个控制点读同一个方向。
下图画一条折线，折线末端顺着来向再走一段，曲线从那里起笔。两个 `turn([50,0])` 顺着接上来的
方向摆控制点，`polar(-90,50) | turn()` 把终点摆到它右边，曲线在顶上回头，端点在折线末端的右侧。
第一段的三个控制点读上一条语句的收尾方向，接成几段的 `curve` 从第二段起读上一段末两点连的弦。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],20) | stroke("border");
draw line([50, 30],[140, 30],[140, 60],turn([50, 50])) | stroke("accent") | width(1.6);
draw curve([90, 110],turn([50,0]),turn([50,0]),polar(-90,50) | turn()) | stroke("accent") | width(1.6);
draw circle([90, 110],4) | fill("text_dim");
draw circle([54.64, 145.36],4) | fill("warm");
draw circle([125.36, 145.36],4) | fill("warm");
draw text([40, 92],"起笔") | size(10) | color("text_dim");
draw text([8, 156],"控制点") | size(10) | color("warm");
draw text([128, 156],"终点") | size(10) | color("warm");
```

<!-- fig turn-curve -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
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
<path d="M 50 -30 L 140 -30 L 140 -60 L 90 -110" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 90 -110 C 54.64 -145.36, 54.64 -145.36, 125.36 -145.36" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="90" cy="-110" r="4" fill="#808ca6"/>
<circle cx="54.64" cy="-145.36" r="4" fill="#ffb861"/>
<circle cx="125.36" cy="-145.36" r="4" fill="#ffb861"/>
<text x="40" y="-92" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#808ca6" text-anchor="start">起笔</text>
<text x="8" y="-156" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#ffb861" text-anchor="start">控制点</text>
<text x="128" y="-156" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#ffb861" text-anchor="start">终点</text>
</svg>
<!-- /fig -->

### 三瓣

省略圆心的 `arc()` 从上一笔的末端起笔：`from` 那一角落在那个点上，圆心是起点沿这一角
退回一个半径。下图照手册第 147 页那一例画：三条 30° 的弧，每两条之间顺切向接一条 60 像素
（手册的 1cm）的直线，三个圆心一个也没有写。暖色的小点与虚线是倒推出来的圆心，各连到它
那条弧的起笔处。

```hxs
draw rect([0, 0],[320, 250]) | fill("bg");
draw group() | at([290, 70]) {
  draw line([-60, 0],[0, 0]) | stroke("warm") | width(1) | dash([3,3]);
  draw line([-90, 51.96],[-38.04, 81.96]) | stroke("warm") | width(1) | dash([3,3]);
  draw line([-141.96, 81.96],[-60, 103.92]) | stroke("warm") | width(1) | dash([3,3]);
  draw arc([-60, 0]) | r(60) | from(0) | to(30) | stroke("accent") | width(1.6);
  draw line(turn([60,0])) | stroke("accent") | width(1.6);
  draw arc() | r(60) | from(30) | to(60) | stroke("accent") | width(1.6);
  draw line(turn([60,0])) | stroke("accent") | width(1.6);
  draw arc() | r(60) | from(60) | to(90) | stroke("accent") | width(1.6);
  draw line(polar(30,60) | turn()) | stroke("accent") | width(1.6);
  draw circle([-60, 0],3) | fill("warm");
  draw circle([-90, 51.96],3) | fill("warm");
  draw circle([-141.96, 81.96],3) | fill("warm");
}
draw circle([290, 70],4) | fill("text_dim");
draw text([296, 58],"起点") | size(10) | color("text_dim");
draw text([296, 88],"30°") | size(10) | color("accent");
draw text([206, 102],"圆心") | size(10) | color("warm");
```

<!-- fig arc-from -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -250 320 250" width="320" height="250">
<rect x="0" y="-250" width="320" height="250" rx="0" fill="#04060a"/>
<path d="M 230 -70 L 290 -70" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 200 -121.96 L 251.96 -151.96" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 148.04 -151.96 L 230 -173.92" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 290 -70 A 60 60 0 0 0 281.96 -100" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 281.96 -100 L 251.96 -151.96" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 251.96 -151.96 A 60 60 0 0 0 230 -173.92" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 230 -173.92 L 178.04 -203.92" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 178.04 -203.92 A 60 60 0 0 0 148.04 -211.96" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 148.04 -211.96 L 96.08 -181.96" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="230" cy="-70" r="3" fill="#ffb861"/>
<circle cx="200" cy="-121.96" r="3" fill="#ffb861"/>
<circle cx="148.04" cy="-151.96" r="3" fill="#ffb861"/>
<circle cx="290" cy="-70" r="4" fill="#808ca6"/>
<text x="296" y="-58" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#808ca6" text-anchor="start">起点</text>
<text x="296" y="-88" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#73d9ff" text-anchor="start">30°</text>
<text x="206" y="-102" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#ffb861" text-anchor="start">圆心</text>
</svg>
<!-- /fig -->

第一条弧前面没有可接的笔画，所以要用 `arc([-60,0])` 写明圆心。后两条的圆心由上一笔的末端与起角算出来：
两条同半径、从接缝处接着转的弧因此落在同一个圆上。接在弧后面的 `line(turn([60,0]))` 读的是弧收尾
的切向，三处接缝都只有一个切向。前面没有留下末端的一笔时报错，`circle` 与 `rect` 之后也接
不上，此时要在 `arc` 里写明圆心。

### 垂足

`foot("a","b","c")` 取 a 在直线 bc 上的垂足，相当于 TikZ 的 `($(b)!(a)!(c)$)`。
第一个实参是要投影的点，后两个点确定直线。后两点重合时会报错。
垂足可以落在延长线上。图中 `a` 的垂足落在 `b` 与 `c` 之间，`b` 的垂足落在 `ac` 的延长线上。
蓝色和橙色的实线分别画出两条高，细虚线从 `a` 画到 `b` 的垂足，标出延长的那一段。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw point([71, 105],"b") | dot() | fill("text_dim");
draw point([230, 110],"c") | dot() | fill("text_dim");
draw point([150, 75],"a") | dot() | fill("text_dim");
draw line("a","b","c") | close() | stroke("text_dim");
draw line("a",foot("a","b","c")) | stroke("accent") | width(1.6);
draw line("b",foot("b","a","c")) | stroke("warm") | width(1.6);
draw line("a",foot("b","a","c")) | stroke("text_dim") | dash([3,3]);
draw "a" | foot("b","c") | circle(4) | fill("accent");
draw "b" | foot("a","c") | circle(4) | fill("warm");
```

<!-- fig foot -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="71" cy="-105" r="2" fill="#808ca6"/>
<circle cx="230" cy="-110" r="2" fill="#808ca6"/>
<circle cx="150" cy="-75" r="2" fill="#808ca6"/>
<path d="M 150 -75 L 71 -105 L 230 -110 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -75 L 148.98 -107.45" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 71 -105 L 94.71 -50.81" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 150 -75 L 94.71 -50.81" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="148.98" cy="-107.45" r="4" fill="#73d9ff"/>
<circle cx="94.71" cy="-50.81" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

### 两条线交在哪

`meet` 的两边都可以是线，只要各有 `name`。两条折线的直段两两联立：平行的两段
跳过，解要落在两段之内才算——与圆和线那一条相同，算的是画出来的那一段，延长之后才相交的
地方不算。

三角形三条中线交于一点。图里只拿两条去 `meet`，第三条从顶点画到对边的中点，正好穿过算出来
的那个点：交点不是摆出来的辅助点。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw point([30, 25],"a") | dot() | fill("text_dim");
draw point([210, 25],"b") | dot() | fill("text_dim");
draw point([140, 155],"c") | dot() | fill("text_dim");
draw line("a","b","c") | close() | name("tri") | stroke("text_dim");
draw line("c",[120, 25]) | name("cm") | stroke("accent") | width(1.6);
draw line("b",[85, 90]) | name("bn") | stroke("warm") | width(1.6);
draw meet("cm","bn") | name("g");   // 两条中线，交于重心
draw line("a",[175, 90]) | stroke("text_dim") | dash([3,3]);
draw circle("g",4) | fill("text");
```

<!-- fig line-meet -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="30" cy="-25" r="2" fill="#808ca6"/>
<circle cx="210" cy="-25" r="2" fill="#808ca6"/>
<circle cx="140" cy="-155" r="2" fill="#808ca6"/>
<path d="M 30 -25 L 210 -25 L 140 -155 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 140 -155 L 120 -25" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 210 -25 L 85 -90" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 30 -25 L 175 -90" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="126.67" cy="-68.33" r="4" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

两条中线各自的端点都是边的中点，交点在每条中线的三分之二处，所以虚线那一条也穿过它。`meet`
不新起图元：交点只是一个地方，进名字表，和 `point` 一样。

两条路径求交时，候选段配对最多比较 1,000,000 对；超过时报错。可以减少其中一条或两条路径的顶点数，再求交。

位置名与路径名分表。`anchor("x","north")` 取形状锚点，`on_path("x",t)` 取路径上的点。`meet` 用文本从两张表查找对象。
若同一词同时存在于两张表，编译会报歧义，给其中一项换个名字。

### 两条曲线之间的区间

两条三次贝塞尔曲线相交两次。`take_side("left")` 取横坐标较小的交点，`take_side("right")` 取另一个。
从这两点向下画虚线，就能标出蓝色曲线高于橙色曲线的区间。

```hxs
draw rect([0,0],[300,160]) | fill("bg");
draw curve([30,30],[110,150],[190,150],[270,30]) | name("a") | stroke("accent") | width(2);
draw curve([30,120],[110,0],[190,0],[270,120]) | name("b") | stroke("warm") | width(2);
draw meet("a","b") | take_side("left") | name("l");
draw meet("a","b") | take_side("right") | name("r");
draw point([30,20],"base");
draw line("base",[270,20]) | stroke("text_dim");
draw line("l",xy("l","base")) | stroke("text_dim") | dash([3,3]);
draw line("r",xy("r","base")) | stroke("text_dim") | dash([3,3]);
draw line(xy("l","base"),xy("r","base")) | stroke("accent") | width(3);
draw circle("l",4) | fill("text");
draw circle("r",4) | fill("text");
```

<!-- fig cubic-meet -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -160 300 160" width="300" height="160">
<rect x="0" y="-160" width="300" height="160" rx="0" fill="#04060a"/>
<path d="M 30 -30 C 110 -150, 190 -150, 270 -30" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30 -120 C 110 -0, 190 -0, 270 -120" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30 -20 L 270 -20" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 65.15 -75 L 65.15 -20" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 234.85 -75 L 234.85 -20" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 65.15 -20 L 234.85 -20" fill="none" stroke="#73d9ff" stroke-width="3" stroke-miterlimit="10"/>
<circle cx="65.15" cy="-75" r="4" fill="#f2f7ff"/>
<circle cx="234.85" cy="-75" r="4" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

两个白点的纵坐标都是 75，不能用 `take_side("above")` 区分。把其中一条曲线换成一条直段时，
仍按同样的方向选交点。两条路径只相切一次时省略 `take_side`。

## 整个坐标系

最后一种与单个点无关：组转过去，组里所有的坐标写法跟着转。

### 转过之后

同一个拐角在转过 20° 的组里再画一遍（实线）。起点相同，拐角的位置不同：算子在语句自己的
坐标系里计算，整条坐标再随组转过去。所以转过 90° 的组里“横线”也是转的，而不是先按世界
坐标算好再转一次。

```hxs
draw rect([0, 0],[240, 180]) | fill("bg");
draw grid([0, 0],[240, 180],30) | stroke("border");
draw line([60, 60],xy([180, 120],[60, 60]),[180, 120]) | stroke("text_dim") | dash([3,3]);
draw circle(xy([180, 120],[60, 60]),5) | fill("text_dim");
draw group() | at([60, 60]) | rotate(20) {
  draw line([0, 0],xy([120, 60],[0, 0]),[120, 60]) | stroke("accent") | width(1.6);
  draw circle(xy([120, 60],[0, 0]),5) | fill("accent");
}
```

<!-- fig turned -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -60 L 180 -60 L 180 -120" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="180" cy="-60" r="5" fill="#808ca6"/>
<path d="M 60 -60 L 172.76 -101.04 L 152.24 -157.42" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="172.76" cy="-101.04" r="5" fill="#73d9ff"/>
</svg>
<!-- /fig -->

## 用管道放置标注

管道 `|` 把上一步的结果传给下一个函数。下面的 `text` 从形状名 `"load"` 开始，
`anchor` 取右边中点，`lerp` 取它与拐角之间的中点，`offset` 再把这个点向上移 8。
这三步合起来给出一个坐标，后面的 `"解析"` 是文字。

```hxs
draw rect([0, 0],[240, 120]) | fill("bg");
draw rect([48, 76]) | size([64, 32]) | name("load") | text("读入")
    | corner(5) | fill("track") | stroke("border");
draw point([200, 76],"elbow1");
draw line("load","elbow1",[200, 20])
    | stroke("accent") | width(1.6) | arrow("end");
draw "load"
    | anchor("east")
    | lerp("elbow1",0.5)
    | offset([0,8])
    | text("解析")
    | anchor("base");
```

<!-- fig pipe-label -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="16" y="-92" width="64" height="32" rx="5" fill="#73d9ff29" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="48" y="-71.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">读入</text>
<path d="M 80 -76 L 200 -76 L 200 -21.9" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 200 -20 L 203.86 -29.2 L 196.14 -29.2 Z" fill="#73d9ff"/>
<text x="140" y="-84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">解析</text>
</svg>
<!-- /fig -->

横段从 `[80,76]` 到 `[200,76]`。「解析」的基线中点在 `[140,84]`。
把框宽从 64 改成 80，右边界向右移 8，标注随中点向右移 4。

## 沿法向和沿纵轴移动

两条斜线方向相同。左图在中点取切向，`sloped` 使文字与路径平行，`above(30)` 沿法向移动 30。
右图的 `offset([0,30])` 沿纵轴向上移 30，文字保持水平。两支箭头各画到离文字基线 3 像素处。

```hxs
draw rect([0,0],[240,132]) | fill("bg");
draw line([22,18],[94,114]) | name("s") | stroke("text_dim") | width(1.6);
draw line([146,18],[218,114]) | name("t") | stroke("text_dim") | width(1.6);
"s" | on_path(0.5) as @p;
draw group() | at(@p) | sloped() { draw line([0,0],[0,27]) | arrow("end") | stroke("accent"); }
draw text(@p,"above") | sloped() | above(30) | anchor("base") | color("accent");
"t" | on_path(0.5) as @q;
draw line(@q,@q | offset([0,27])) | arrow("end") | stroke("warm");
draw @q | offset([0,30]) | text("offset") | anchor("base") | color("warm");
```

<!-- fig path-normal -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -132 240 132" width="240" height="132">
<rect x="0" y="-132" width="240" height="132" rx="0" fill="#04060a"/>
<path d="M 22 -18 L 94 -114" fill="none" stroke="#808ca6" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 146 -18 L 218 -114" fill="none" stroke="#808ca6" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 58 -66 L 37.35 -81.49" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 36.4 -82.2 L 40.78 -74.71 L 44.82 -80.09 Z" fill="#73d9ff"/>
<text x="34" y="-84" transform="rotate(-53.13 34 -88.8)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#73d9ff" text-anchor="middle">above</text>
<path d="M 182 -66 L 182 -91.81" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 182 -93 L 178.64 -85 L 185.36 -85 Z" fill="#ffb861"/>
<text x="182" y="-96" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="middle">offset</text>
</svg>
<!-- /fig -->

左图中点是 `[58,66]`，文字基线的中点向左移 24、向上移 18，落在 `[34,84]`。
右图中点是 `[182,66]`，文字基线的中点落在 `[182,96]`。
`@p`、`@q` 都保留路径切向。`offset` 只给平移后的点，给这个点再写 `sloped` 会报错。

## 没有的

手册这一章还有几项，这里不实现：

- `[relative]` 作用域：`advance` 与 `relative` 只在一条路径里，出了分号就没有位置可量。要接着上一段走，
  把它写成同一条 `line` 的一个点。
- 重心坐标 `barycentric cs:a=1,b=2`：语法不收，它是点的加权和，属于向量算术。手册第 140 页
  那张图里三个角写在 `(90:3cm)` 一类固定坐标上，十个标签的位置是这三个坐标按权重相加再除以
  权重和。用 `as` 绑定三个顶点，再分别计算各标签的横坐标和纵坐标（十个位置与 PDF
  矢量逐位对过）。`lerp` 覆盖两点之间的情形，三点的加权和用同一条算式写。
- TikZ 的 `$…$` 坐标算术，如 `2*(1,1)`、`(a)+(b)`。HXS 直接计算坐标分量，
  例如 `[2 * @x,2 * @y]`。从点 `a` 平移写成 `offset("a",[10,5])`。
- 三维的 `xyz`：输出是二维的。二维的 `xyz polar` 与 `x=` / `y=` 两个轴向量也一并不要：
  它的角度是在那两个向量上读的，画出来是一张压扁或转过的网格（手册 139 页）；这门语言的
  坐标轴固定，`scale` 只管等比，`rotate` 只管整组转过去。
- `tangent cs:`：过圆外一点作圆的切线。语法不收，它是按形状名取点再解方程的一套坐标写法；
  手册第 143 页那张图的两个切点都是闭式，`C + (r²/d)·u ± (r·√(d²−r²)/d)·u⊥`，把圆心、
  半径和外部点分别用 `as` 绑定，算出两个切点后加上一条 `line(@points) | close()` 就是那张图
  （两个点与 PDF 的矢量相差 0.013px，`tests/polar.rs` 钉着）。切线取在半径加半个线宽的圆上，
  那是 TikZ 的 `east` 锚点带着 `outer sep`。
- 显式坐标系 `(canvas polar cs:angle=30,radius=1cm)`：与 `polar(30,60)` 同义。它和
  `\tikzdeclarecoordinatesystem` 是一路的，都给一段代码留了入口：自定义坐标系收到参数后，
  要自己写出 `\pgf@x`、`\pgf@y`。这门语言的坐标在编译期折成数，没有一段代码可以在那里
  执行。数据中的值可以直接参与坐标分量的计算。
- `name intersections`：这里拆成两条语句，`name` 给路径取名，`meet` 算交点。两条路径可含直段与三次段，
  圆可以与另一个圆或直段求交
  （[`HELIXLANG.md`](../HELIXLANG.md) §2.2 的 `meet`）。


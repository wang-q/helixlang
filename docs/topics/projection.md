# 三维投影

## 透视下的立方体

六个面按向外的绕向列出顶点。旋转后只保留朝向读者的三个面。A 在三个面相交的顶点上方。

```hxs
draw group() | at([80,80]) {
  draw project() | mode("perspective") | view([24,-30,0]) | cull()
      | face(options() | p([-40,-40,40]) | p([40,-40,40]) | p([40,40,40]) | p([-40,40,40]) | fill("#92c5de"))
      | face(options() | p([40,-40,-40]) | p([-40,-40,-40]) | p([-40,40,-40]) | p([40,40,-40]) | fill("#32628b"))
      | face(options() | p([40,-40,40]) | p([40,-40,-40]) | p([40,40,-40]) | p([40,40,40]) | fill("#397ca6"))
      | face(options() | p([-40,-40,-40]) | p([-40,-40,40]) | p([-40,40,40]) | p([-40,40,-40]) | fill("#32628b"))
      | face(options() | p([-40,40,40]) | p([40,40,40]) | p([40,40,-40]) | p([-40,40,-40]) | fill("#c7e9ef"))
      | face(options() | p([-40,-40,-40]) | p([40,-40,-40]) | p([40,-40,40]) | p([-40,-40,40]) | fill("#32628b"))
      | text(options() | p([40,46,40]) | text("A") | color("#163653"));
}
```

<!-- fig cube -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="20.11 -133.45 115 118.71" width="115.00236" height="118.70726">
<path d="M 20.11 -113.52 L 98.2 -97.8 L 135.11 -122.86 L 66.68 -133.45 Z" fill="#c7e9ef"/>
<path d="M 96.26 -14.74 L 130.24 -51.88 L 135.11 -122.86 L 98.2 -97.8 Z" fill="#397ca6"/>
<path d="M 25.82 -37.86 L 96.26 -14.74 L 98.2 -97.8 L 20.11 -113.52 Z" fill="#92c5de"/>
<text x="98.37" y="-104.84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#163653" text-anchor="start">A</text>
</svg>
<!-- /fig -->

## 相交面与坐标轴

左图蓝色面位于纵深为零的平面，橙色面上每个点的纵深等于横坐标。两个面都写 `stroke("none")`，投影时沿横坐标为零的交线自动拆开第一个面，
远片在蓝色面后，近片在前。交线上没有额外的描边。
右图三根轴从同一个原点出发，与左图使用相同视角。纵深增加的方向在纸上指向左下。

```hxs
draw rect([0,0],[350,176]) | fill("bg");
draw group() | at([94,88]) {
 draw project() | view([22,-16,0])
     | face(options() | p([-67,-22,-67]) | p([67,-22,67]) | p([67,22,67]) | p([-67,22,-67]) | fill("warm") | stroke("none"))
     | face(options() | p([-42,-42,0]) | p([42,-42,0]) | p([42,42,0]) | p([-42,42,0]) | fill("accent") | stroke("none"));
}
draw group() | at([247,82]) {
 draw project() | view([22,-16,0])
     | line(options() | p([0,0,0]) | p([76,0,0]) | stroke("accent") | arrow("end"))
     | line(options() | p([0,0,0]) | p([0,70,0]) | stroke("text") | arrow("end"))
     | line(options() | p([0,0,0]) | p([0,0,90]) | stroke("warm") | arrow("end"))
     | text(options() | p([88,0,0]) | text("x") | color("accent"))
     | text(options() | p([0,79,0]) | text("y"))
     | text(options() | p([0,0,105]) | text("z") | color("warm"));
}
```

<!-- fig split-depth -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -176 350 176" width="350" height="176">
<rect x="0" y="-176" width="350" height="176" rx="0" fill="#04060a"/>
<path d="M 48.06 -98.65 L 94 -67.6 L 94 -108.4 L 48.06 -139.44 Z" fill="#ffb861"/>
<path d="M 53.63 -53.4 L 134.37 -44.72 L 134.37 -122.6 L 53.63 -131.28 Z" fill="#73d9ff"/>
<path d="M 94 -67.6 L 139.94 -36.56 L 139.94 -77.35 L 94 -108.4 Z" fill="#ffb861"/>
<path d="M 247 -82 L 318.87 -74.28" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 320.06 -74.15 L 312.46 -78.35 L 311.74 -71.67 Z" fill="#73d9ff"/>
<path d="M 247 -82 L 247 -145.71" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 247 -146.9 L 243.64 -138.9 L 250.36 -138.9 Z" fill="#f2f7ff"/>
<text x="331.59" y="-72.91" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#73d9ff" text-anchor="start">x</text>
<text x="247" y="-155.25" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">y</text>
<path d="M 247 -82 L 222.92 -50.54" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 222.19 -49.59 L 229.72 -53.9 L 224.39 -57.99 Z" fill="#ffb861"/>
<text x="218.06" y="-44.19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="start">z</text>
</svg>
<!-- /fig -->

## 在坐标平面上画路径

圆和矩形位于同一张斜放的平面上。圆心与右上角分别命名为 C 和 B。连线使用投影后的两个点，文字保持水平。

```hxs
draw paths() | plane("xy") | view([45,20,20]) | fill(alpha("accent",0.2)) | stroke("accent")
    | anchors([["C",[60,40]],["B",[120,80]]]) {
  draw rect([0,0],[120,80]);
  draw circle([60,40],24);
}
draw line("C","B") | stroke("warm");
draw text("C","C");
draw text("B","B");
```

<!-- fig plane-anchors -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-26.21 -114.83 132.67 115.33" width="132.67418" height="115.33232">
<path d="M 0 -0 L 105.96 -56.29 L 80.25 -102.83 L -25.71 -46.54 ZM 61.32 -62.67 C 57.06 -70.39, 44.12 -71.6, 32.41 -65.38 C 20.71 -59.16, 14.67 -47.87, 18.93 -40.16 C 23.19 -32.45, 36.13 -31.24, 47.84 -37.45 C 59.54 -43.67, 65.58 -54.96, 61.32 -62.67 Z" fill="#73d9ff33" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40.13 -51.42 L 80.25 -102.83" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<text x="40.13" y="-51.42" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">C</text>
<text x="80.25" y="-102.83" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">B</text>
</svg>
<!-- /fig -->

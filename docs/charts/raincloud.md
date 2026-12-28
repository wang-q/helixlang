# 雨云图

[`@plot:layout:raincloud`](../INTEGRATIONS.md#雨云布局)从每组模拟评分同时求半侧密度、箱体和原始点的位置。每分占 20 个逻辑像素。三层沿同一根纵轴读数，左右偏移只用于排版。

## 把原始点放在箱体右边

带宽为 0.6 分。A 组中位数为 3，四个 3 分排在同一高度。最高的 9 分在上须端之外，仍参与密度计算。B 组中位数为 6。

```hxs
import("plot.hxs") as @plot;
draw rect([-43,-42],[421,236],fill="bg",stroke="none");
each [0,2,4,6,8,10] as @v {
    draw line([0,20*@v],[400,20*@v],stroke="#26384a");
    draw text([-10,20*@v],str(@v),size=11,anchor="east");
}
each [[100,"A","#70dabe",[1,2,2,3,3,3,3,4,4,5,5,9]],
      [302,"B","#ffab78",[2,3,4,4,5,6,6,7,7,8,8,9]]] as [@x,@id,@ink,@xs] {
    @plot:layout:raincloud(map(@xs,v=>20*@v),map(range(0,56),i=>4*@i),12,3600,9,27) as @r;
    draw group(at=[@x,0]) {
        draw line(@r:cloud,close=true,fill=alpha(@ink,0.65),stroke=@ink);
        draw @plot:geom:box(17,14,@r:five,@ink);
        each @r:points as [@dx,@y] {
            draw circle([62+@dx,@y],4,fill=@ink,stroke="none");
        }
    }
    draw text([@x+17,-19],@id,size=13,anchor="center");
}
```

<!-- fig raincloud-groups -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-43 -236 464 278" width="464" height="278">
<rect x="-43" y="-236" width="464" height="278" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 400 -0" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 400 -40" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -80 L 400 -80" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -120 L 400 -120" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -160 L 400 -160" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -200 L 400 -200" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 100 -0 L 97.44 -0 L 95.68 -4 L 93.38 -8 L 90.69 -12 L 87.82 -16 L 84.9 -20 L 81.92 -24 L 78.77 -28 L 75.35 -32 L 71.61 -36 L 67.54 -40 L 63.16 -44 L 58.6 -48 L 54.35 -52 L 51.23 -56 L 50.04 -60 L 51.13 -64 L 54.07 -68 L 57.95 -72 L 61.81 -76 L 65.05 -80 L 67.51 -84 L 69.3 -88 L 70.79 -92 L 72.49 -96 L 74.92 -100 L 78.38 -104 L 82.7 -108 L 87.33 -112 L 91.58 -116 L 94.95 -120 L 97.28 -124 L 98.68 -128 L 99.43 -132 L 99.77 -136 L 99.88 -140 L 99.87 -144 L 99.71 -148 L 99.34 -152 L 98.65 -156 L 97.51 -160 L 95.9 -164 L 93.95 -168 L 92.01 -172 L 90.57 -176 L 90.03 -180 L 90.57 -184 L 92.01 -188 L 93.95 -192 L 95.9 -196 L 97.51 -200 L 98.65 -204 L 99.34 -208 L 99.72 -212 L 99.89 -216 L 99.96 -220 L 100 -220 Z" fill="#70dabea6" stroke="#70dabe" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 117 -20 L 117 -55" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 113.5 -20 L 120.5 -20" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 117 -100 L 117 -85" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 113.5 -100 L 120.5 -100" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="110" y="-85" width="14" height="30" rx="0" fill="#70dabe" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 110 -60 L 124 -60" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<circle cx="162" cy="-20" r="4" fill="#70dabe"/>
<circle cx="162" cy="-40" r="4" fill="#70dabe"/>
<circle cx="171" cy="-40" r="4" fill="#70dabe"/>
<circle cx="162" cy="-60" r="4" fill="#70dabe"/>
<circle cx="171" cy="-60" r="4" fill="#70dabe"/>
<circle cx="153" cy="-60" r="4" fill="#70dabe"/>
<circle cx="180" cy="-60" r="4" fill="#70dabe"/>
<circle cx="162" cy="-80" r="4" fill="#70dabe"/>
<circle cx="171" cy="-80" r="4" fill="#70dabe"/>
<circle cx="162" cy="-100" r="4" fill="#70dabe"/>
<circle cx="171" cy="-100" r="4" fill="#70dabe"/>
<circle cx="162" cy="-180" r="4" fill="#70dabe"/>
<text x="117" y="24.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">A</text>
<path d="M 302 -0 L 301.96 -0 L 301.89 -4 L 301.71 -8 L 301.34 -12 L 300.64 -16 L 299.47 -20 L 297.79 -24 L 295.66 -28 L 293.35 -32 L 291.19 -36 L 289.46 -40 L 288.24 -44 L 287.39 -48 L 286.65 -52 L 285.75 -56 L 284.53 -60 L 282.9 -64 L 280.97 -68 L 279.03 -72 L 277.55 -76 L 276.96 -80 L 277.45 -84 L 278.75 -88 L 280.31 -92 L 281.53 -96 L 281.96 -100 L 281.43 -104 L 280.03 -108 L 278.09 -112 L 276.09 -116 L 274.44 -120 L 273.33 -124 L 272.7 -128 L 272.33 -132 L 272.11 -136 L 272.03 -140 L 272.11 -144 L 272.33 -148 L 272.7 -152 L 273.36 -156 L 274.51 -160 L 276.31 -164 L 278.66 -168 L 281.34 -172 L 284.14 -176 L 286.98 -180 L 289.84 -184 L 292.7 -188 L 295.38 -192 L 297.68 -196 L 299.44 -200 L 300.63 -204 L 301.34 -208 L 301.71 -212 L 301.89 -216 L 301.96 -220 L 302 -220 Z" fill="#ffab78a6" stroke="#ffab78" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 319 -40 L 319 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 315.5 -40 L 322.5 -40" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 319 -180 L 319 -145" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 315.5 -180 L 322.5 -180" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="312" y="-145" width="14" height="65" rx="0" fill="#ffab78" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 312 -120 L 326 -120" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<circle cx="364" cy="-40" r="4" fill="#ffab78"/>
<circle cx="364" cy="-60" r="4" fill="#ffab78"/>
<circle cx="364" cy="-80" r="4" fill="#ffab78"/>
<circle cx="373" cy="-80" r="4" fill="#ffab78"/>
<circle cx="364" cy="-100" r="4" fill="#ffab78"/>
<circle cx="364" cy="-120" r="4" fill="#ffab78"/>
<circle cx="373" cy="-120" r="4" fill="#ffab78"/>
<circle cx="364" cy="-140" r="4" fill="#ffab78"/>
<circle cx="373" cy="-140" r="4" fill="#ffab78"/>
<circle cx="364" cy="-160" r="4" fill="#ffab78"/>
<circle cx="373" cy="-160" r="4" fill="#ffab78"/>
<circle cx="364" cy="-180" r="4" fill="#ffab78"/>
<text x="319" y="24.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">B</text>
</svg>
<!-- /fig -->

## 保持箱体和点位不动

带宽增至 1.4 分，密度倍率保持不变。A 组 3 分附近的轮廓收窄，箱体和右侧的十二个点与上一图逐一对应。

```hxs
import("plot.hxs") as @plot;
draw rect([-43,-42],[421,236],fill="bg",stroke="none");
each [0,2,4,6,8,10] as @v {
    draw line([0,20*@v],[400,20*@v],stroke="#26384a");
    draw text([-10,20*@v],str(@v),size=11,anchor="east");
}
each [[100,"A","#70dabe",[1,2,2,3,3,3,3,4,4,5,5,9]],
      [302,"B","#ffab78",[2,3,4,4,5,6,6,7,7,8,8,9]]] as [@x,@id,@ink,@xs] {
    @plot:layout:raincloud(map(@xs,v=>20*@v),map(range(0,56),i=>4*@i),28,3600,9,27) as @r;
    draw group(at=[@x,0]) {
        draw line(@r:cloud,close=true,fill=alpha(@ink,0.65),stroke=@ink);
        draw @plot:geom:box(17,14,@r:five,@ink);
        each @r:points as [@dx,@y] {
            draw circle([62+@dx,@y],4,fill=@ink,stroke="none");
        }
    }
    draw text([@x+17,-19],@id,size=13,anchor="center");
}
```

<!-- fig raincloud-bandwidth -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-43 -236 464 278" width="464" height="278">
<rect x="-43" y="-236" width="464" height="278" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 400 -0" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 400 -40" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -80 L 400 -80" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -120 L 400 -120" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -160 L 400 -160" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -200 L 400 -200" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 100 -0 L 91.73 -0 L 90.08 -4 L 88.25 -8 L 86.27 -12 L 84.15 -16 L 81.93 -20 L 79.65 -24 L 77.36 -28 L 75.11 -32 L 72.95 -36 L 70.95 -40 L 69.16 -44 L 67.63 -48 L 66.41 -52 L 65.54 -56 L 65.03 -60 L 64.91 -64 L 65.17 -68 L 65.8 -72 L 66.77 -76 L 68.06 -80 L 69.62 -84 L 71.41 -88 L 73.38 -92 L 75.48 -96 L 77.66 -100 L 79.86 -104 L 82.04 -108 L 84.15 -112 L 86.14 -116 L 87.99 -120 L 89.66 -124 L 91.13 -128 L 92.38 -132 L 93.4 -136 L 94.21 -140 L 94.82 -144 L 95.23 -148 L 95.49 -152 L 95.62 -156 L 95.65 -160 L 95.63 -164 L 95.58 -168 L 95.54 -172 L 95.53 -176 L 95.57 -180 L 95.66 -184 L 95.83 -188 L 96.06 -192 L 96.34 -196 L 96.67 -200 L 97.03 -204 L 97.4 -208 L 97.77 -212 L 98.13 -216 L 98.46 -220 L 100 -220 Z" fill="#70dabea6" stroke="#70dabe" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 117 -20 L 117 -55" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 113.5 -20 L 120.5 -20" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 117 -100 L 117 -85" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 113.5 -100 L 120.5 -100" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="110" y="-85" width="14" height="30" rx="0" fill="#70dabe" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 110 -60 L 124 -60" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<circle cx="162" cy="-20" r="4" fill="#70dabe"/>
<circle cx="162" cy="-40" r="4" fill="#70dabe"/>
<circle cx="171" cy="-40" r="4" fill="#70dabe"/>
<circle cx="162" cy="-60" r="4" fill="#70dabe"/>
<circle cx="171" cy="-60" r="4" fill="#70dabe"/>
<circle cx="153" cy="-60" r="4" fill="#70dabe"/>
<circle cx="180" cy="-60" r="4" fill="#70dabe"/>
<circle cx="162" cy="-80" r="4" fill="#70dabe"/>
<circle cx="171" cy="-80" r="4" fill="#70dabe"/>
<circle cx="162" cy="-100" r="4" fill="#70dabe"/>
<circle cx="171" cy="-100" r="4" fill="#70dabe"/>
<circle cx="162" cy="-180" r="4" fill="#70dabe"/>
<text x="117" y="24.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">A</text>
<path d="M 302 -0 L 299.88 -0 L 299.32 -4 L 298.68 -8 L 297.94 -12 L 297.11 -16 L 296.2 -20 L 295.21 -24 L 294.15 -28 L 293.05 -32 L 291.9 -36 L 290.74 -40 L 289.58 -44 L 288.43 -48 L 287.31 -52 L 286.24 -56 L 285.23 -60 L 284.28 -64 L 283.4 -68 L 282.6 -72 L 281.86 -76 L 281.19 -80 L 280.58 -84 L 280.01 -88 L 279.48 -92 L 278.98 -96 L 278.49 -100 L 278.03 -104 L 277.58 -108 L 277.15 -112 L 276.76 -116 L 276.42 -120 L 276.15 -124 L 275.97 -128 L 275.9 -132 L 275.97 -136 L 276.18 -140 L 276.56 -144 L 277.12 -148 L 277.86 -152 L 278.77 -156 L 279.85 -160 L 281.09 -164 L 282.45 -168 L 283.93 -172 L 285.48 -176 L 287.07 -180 L 288.68 -184 L 290.26 -188 L 291.79 -192 L 293.24 -196 L 294.59 -200 L 295.83 -204 L 296.93 -208 L 297.9 -212 L 298.73 -216 L 299.44 -220 L 302 -220 Z" fill="#ffab78a6" stroke="#ffab78" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 319 -40 L 319 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 315.5 -40 L 322.5 -40" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 319 -180 L 319 -145" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 315.5 -180 L 322.5 -180" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="312" y="-145" width="14" height="65" rx="0" fill="#ffab78" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 312 -120 L 326 -120" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<circle cx="364" cy="-40" r="4" fill="#ffab78"/>
<circle cx="364" cy="-60" r="4" fill="#ffab78"/>
<circle cx="364" cy="-80" r="4" fill="#ffab78"/>
<circle cx="373" cy="-80" r="4" fill="#ffab78"/>
<circle cx="364" cy="-100" r="4" fill="#ffab78"/>
<circle cx="364" cy="-120" r="4" fill="#ffab78"/>
<circle cx="373" cy="-120" r="4" fill="#ffab78"/>
<circle cx="364" cy="-140" r="4" fill="#ffab78"/>
<circle cx="373" cy="-140" r="4" fill="#ffab78"/>
<circle cx="364" cy="-160" r="4" fill="#ffab78"/>
<circle cx="373" cy="-160" r="4" fill="#ffab78"/>
<circle cx="364" cy="-180" r="4" fill="#ffab78"/>
<text x="319" y="24.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">B</text>
</svg>
<!-- /fig -->

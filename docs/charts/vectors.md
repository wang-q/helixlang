# 向量场与风羽图

[`@plot:geom:vector_tip`](../INTEGRATIONS.md#向量与标量场)用同一比例换算横纵分量。箭头指向运动方向，风羽的杆由观测点伸向来向。两图都以右方为东、上方为北。

## 网格上的旋转场

在整数网格上取向量 (−y,x)。右侧向上，顶侧向左。距中心越远，箭头越长。中央的零向量只有一个圆点。

```hxs
import("plot.hxs") as @plot;
@plot:geom:vector_tip as @vector_tip;
draw rect([-255,-178],[255,178],fill="bg",stroke="none");
each range(-3,4) as @j {
    each range(-5,6) as @i {
        [42*@i,42*@j] as @p;
        draw circle(@p,2,stroke="none",fill="#8dabc0");
        each filter([[-@j,@i]],([u,v])=>@u!=0 or @v!=0) as @uv {
            draw line(@p,@vector_tip(@p,@uv,6),arrow=tip("Stealth",angle=60,side=4),
                stroke=if(@i*@i+@j*@j>12,"#ffc171","#65d0df"),width=1.4);
        }
    }
}
```

<!-- fig vector-vortex -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-255 -178 510 356" width="510" height="356">
<rect x="-255" y="-178" width="510" height="356" rx="0" fill="#04060a"/>
<circle cx="-210" cy="126" r="2" fill="#8dabc0"/>
<path d="M -210 126 L -192.62 154.96" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -192 156 L -192.07 152 L -193.2 153.99 L -195.5 154.06 Z" fill="#ffc171"/>
<circle cx="-168" cy="126" r="2" fill="#8dabc0"/>
<path d="M -168 126 L -150.73 149.03" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -150 150 L -150.48 146.03 L -151.4 148.13 L -153.68 148.43 Z" fill="#ffc171"/>
<circle cx="-126" cy="126" r="2" fill="#8dabc0"/>
<path d="M -126 126 L -108.86 143.14" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -108 144 L -109.04 140.14 L -109.65 142.35 L -111.86 142.96 Z" fill="#ffc171"/>
<circle cx="-84" cy="126" r="2" fill="#8dabc0"/>
<path d="M -84 126 L -67.01 137.33" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -66 138 L -67.77 134.41 L -67.95 136.7 L -69.99 137.74 Z" fill="#ffc171"/>
<circle cx="-42" cy="126" r="2" fill="#8dabc0"/>
<path d="M -42 126 L -25.15 131.62" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -24 132 L -26.65 129.01 L -26.22 131.26 L -27.92 132.8 Z" fill="#65d0df"/>
<circle cx="0" cy="126" r="2" fill="#8dabc0"/>
<path d="M 0 126 L 16.79 126" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 18 126 L 14.54 124 L 15.66 126 L 14.54 128 Z" fill="#65d0df"/>
<circle cx="42" cy="126" r="2" fill="#8dabc0"/>
<path d="M 42 126 L 58.85 120.38" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 60 120 L 56.08 119.2 L 57.78 120.74 L 57.35 122.99 Z" fill="#65d0df"/>
<circle cx="84" cy="126" r="2" fill="#8dabc0"/>
<path d="M 84 126 L 100.99 114.67" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 102 114 L 98.01 114.26 L 100.05 115.3 L 100.23 117.59 Z" fill="#ffc171"/>
<circle cx="126" cy="126" r="2" fill="#8dabc0"/>
<path d="M 126 126 L 143.14 108.86" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 144 108 L 140.14 109.04 L 142.35 109.65 L 142.96 111.86 Z" fill="#ffc171"/>
<circle cx="168" cy="126" r="2" fill="#8dabc0"/>
<path d="M 168 126 L 185.27 102.97" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 186 102 L 182.32 103.57 L 184.6 103.87 L 185.52 105.97 Z" fill="#ffc171"/>
<circle cx="210" cy="126" r="2" fill="#8dabc0"/>
<path d="M 210 126 L 227.38 97.04" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 228 96 L 224.5 97.94 L 226.8 98.01 L 227.93 100 Z" fill="#ffc171"/>
<circle cx="-210" cy="84" r="2" fill="#8dabc0"/>
<path d="M -210 84 L -198.45 112.87" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -198 114 L -197.43 110.04 L -198.87 111.83 L -201.14 111.53 Z" fill="#ffc171"/>
<circle cx="-168" cy="84" r="2" fill="#8dabc0"/>
<path d="M -168 84 L -156.54 106.92" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -156 108 L -155.76 104.01 L -157.05 105.91 L -159.34 105.8 Z" fill="#ffc171"/>
<circle cx="-126" cy="84" r="2" fill="#8dabc0"/>
<path d="M -126 84 L -114.67 100.99" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -114 102 L -114.26 98.01 L -115.3 100.05 L -117.59 100.23 Z" fill="#ffc171"/>
<circle cx="-84" cy="84" r="2" fill="#8dabc0"/>
<path d="M -84 84 L -72.86 95.14" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -72 96 L -73.04 92.14 L -73.65 94.35 L -75.86 94.96 Z" fill="#65d0df"/>
<circle cx="-42" cy="84" r="2" fill="#8dabc0"/>
<path d="M -42 84 L -31.08 89.46" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -30 90 L -32.2 86.66 L -32.09 88.95 L -33.99 90.24 Z" fill="#65d0df"/>
<circle cx="0" cy="84" r="2" fill="#8dabc0"/>
<path d="M 0 84 L 10.79 84" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 12 84 L 8.54 82 L 9.66 84 L 8.54 86 Z" fill="#65d0df"/>
<circle cx="42" cy="84" r="2" fill="#8dabc0"/>
<path d="M 42 84 L 52.92 78.54" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 54 78 L 50.01 77.76 L 51.91 79.05 L 51.8 81.34 Z" fill="#65d0df"/>
<circle cx="84" cy="84" r="2" fill="#8dabc0"/>
<path d="M 84 84 L 95.14 72.86" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 96 72 L 92.14 73.04 L 94.35 73.65 L 94.96 75.86 Z" fill="#65d0df"/>
<circle cx="126" cy="84" r="2" fill="#8dabc0"/>
<path d="M 126 84 L 137.33 67.01" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 138 66 L 134.41 67.77 L 136.7 67.95 L 137.74 69.99 Z" fill="#ffc171"/>
<circle cx="168" cy="84" r="2" fill="#8dabc0"/>
<path d="M 168 84 L 179.46 61.08" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 180 60 L 176.66 62.2 L 178.95 62.09 L 180.24 63.99 Z" fill="#ffc171"/>
<circle cx="210" cy="84" r="2" fill="#8dabc0"/>
<path d="M 210 84 L 221.55 55.13" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 222 54 L 218.86 56.47 L 221.13 56.17 L 222.57 57.96 Z" fill="#ffc171"/>
<circle cx="-210" cy="42" r="2" fill="#8dabc0"/>
<path d="M -210 42 L -204.24 70.81" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -204 72 L -202.72 68.21 L -204.46 69.71 L -206.64 69 Z" fill="#ffc171"/>
<circle cx="-168" cy="42" r="2" fill="#8dabc0"/>
<path d="M -168 42 L -162.29 64.82" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -162 66 L -160.9 62.15 L -162.57 63.73 L -164.78 63.12 Z" fill="#ffc171"/>
<circle cx="-126" cy="42" r="2" fill="#8dabc0"/>
<path d="M -126 42 L -120.38 58.85" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -120 60 L -119.2 56.08 L -120.74 57.78 L -122.99 57.35 Z" fill="#65d0df"/>
<circle cx="-84" cy="42" r="2" fill="#8dabc0"/>
<path d="M -84 42 L -78.54 52.92" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -78 54 L -77.76 50.01 L -79.05 51.91 L -81.34 51.8 Z" fill="#65d0df"/>
<circle cx="-42" cy="42" r="2" fill="#8dabc0"/>
<path d="M -42 42 L -36.86 47.14" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -36 48 L -37.04 44.14 L -37.65 46.35 L -39.86 46.96 Z" fill="#65d0df"/>
<circle cx="0" cy="42" r="2" fill="#8dabc0"/>
<path d="M 0 42 L 4.79 42" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 6 42 L 2.54 40 L 3.66 42 L 2.54 44 Z" fill="#65d0df"/>
<circle cx="42" cy="42" r="2" fill="#8dabc0"/>
<path d="M 42 42 L 47.14 36.86" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 48 36 L 44.14 37.04 L 46.35 37.65 L 46.96 39.86 Z" fill="#65d0df"/>
<circle cx="84" cy="42" r="2" fill="#8dabc0"/>
<path d="M 84 42 L 89.46 31.08" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 90 30 L 86.66 32.2 L 88.95 32.09 L 90.24 33.99 Z" fill="#65d0df"/>
<circle cx="126" cy="42" r="2" fill="#8dabc0"/>
<path d="M 126 42 L 131.62 25.15" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 132 24 L 129.01 26.65 L 131.26 26.22 L 132.8 27.92 Z" fill="#65d0df"/>
<circle cx="168" cy="42" r="2" fill="#8dabc0"/>
<path d="M 168 42 L 173.71 19.18" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 174 18 L 171.22 20.88 L 173.43 20.27 L 175.1 21.85 Z" fill="#ffc171"/>
<circle cx="210" cy="42" r="2" fill="#8dabc0"/>
<path d="M 210 42 L 215.76 13.19" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 216 12 L 213.36 15 L 215.54 14.29 L 217.28 15.79 Z" fill="#ffc171"/>
<circle cx="-210" cy="-0" r="2" fill="#8dabc0"/>
<path d="M -210 -0 L -210 28.79" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -210 30 L -208 26.54 L -210 27.66 L -212 26.54 Z" fill="#ffc171"/>
<circle cx="-168" cy="-0" r="2" fill="#8dabc0"/>
<path d="M -168 -0 L -168 22.79" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -168 24 L -166 20.54 L -168 21.66 L -170 20.54 Z" fill="#ffc171"/>
<circle cx="-126" cy="-0" r="2" fill="#8dabc0"/>
<path d="M -126 -0 L -126 16.79" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -126 18 L -124 14.54 L -126 15.66 L -128 14.54 Z" fill="#65d0df"/>
<circle cx="-84" cy="-0" r="2" fill="#8dabc0"/>
<path d="M -84 -0 L -84 10.79" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -84 12 L -82 8.54 L -84 9.66 L -86 8.54 Z" fill="#65d0df"/>
<circle cx="-42" cy="-0" r="2" fill="#8dabc0"/>
<path d="M -42 -0 L -42 4.79" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -42 6 L -40 2.54 L -42 3.66 L -44 2.54 Z" fill="#65d0df"/>
<circle cx="0" cy="-0" r="2" fill="#8dabc0"/>
<circle cx="42" cy="-0" r="2" fill="#8dabc0"/>
<path d="M 42 -0 L 42 -4.79" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 42 -6 L 40 -2.54 L 42 -3.66 L 44 -2.54 Z" fill="#65d0df"/>
<circle cx="84" cy="-0" r="2" fill="#8dabc0"/>
<path d="M 84 -0 L 84 -10.79" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 84 -12 L 82 -8.54 L 84 -9.66 L 86 -8.54 Z" fill="#65d0df"/>
<circle cx="126" cy="-0" r="2" fill="#8dabc0"/>
<path d="M 126 -0 L 126 -16.79" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 126 -18 L 124 -14.54 L 126 -15.66 L 128 -14.54 Z" fill="#65d0df"/>
<circle cx="168" cy="-0" r="2" fill="#8dabc0"/>
<path d="M 168 -0 L 168 -22.79" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 168 -24 L 166 -20.54 L 168 -21.66 L 170 -20.54 Z" fill="#ffc171"/>
<circle cx="210" cy="-0" r="2" fill="#8dabc0"/>
<path d="M 210 -0 L 210 -28.79" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 210 -30 L 208 -26.54 L 210 -27.66 L 212 -26.54 Z" fill="#ffc171"/>
<circle cx="-210" cy="-42" r="2" fill="#8dabc0"/>
<path d="M -210 -42 L -215.76 -13.19" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -216 -12 L -213.36 -15 L -215.54 -14.29 L -217.28 -15.79 Z" fill="#ffc171"/>
<circle cx="-168" cy="-42" r="2" fill="#8dabc0"/>
<path d="M -168 -42 L -173.71 -19.18" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -174 -18 L -171.22 -20.88 L -173.43 -20.27 L -175.1 -21.85 Z" fill="#ffc171"/>
<circle cx="-126" cy="-42" r="2" fill="#8dabc0"/>
<path d="M -126 -42 L -131.62 -25.15" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -132 -24 L -129.01 -26.65 L -131.26 -26.22 L -132.8 -27.92 Z" fill="#65d0df"/>
<circle cx="-84" cy="-42" r="2" fill="#8dabc0"/>
<path d="M -84 -42 L -89.46 -31.08" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -90 -30 L -86.66 -32.2 L -88.95 -32.09 L -90.24 -33.99 Z" fill="#65d0df"/>
<circle cx="-42" cy="-42" r="2" fill="#8dabc0"/>
<path d="M -42 -42 L -47.14 -36.86" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -48 -36 L -44.14 -37.04 L -46.35 -37.65 L -46.96 -39.86 Z" fill="#65d0df"/>
<circle cx="0" cy="-42" r="2" fill="#8dabc0"/>
<path d="M 0 -42 L -4.79 -42" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -6 -42 L -2.54 -40 L -3.66 -42 L -2.54 -44 Z" fill="#65d0df"/>
<circle cx="42" cy="-42" r="2" fill="#8dabc0"/>
<path d="M 42 -42 L 36.86 -47.14" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 36 -48 L 37.04 -44.14 L 37.65 -46.35 L 39.86 -46.96 Z" fill="#65d0df"/>
<circle cx="84" cy="-42" r="2" fill="#8dabc0"/>
<path d="M 84 -42 L 78.54 -52.92" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 78 -54 L 77.76 -50.01 L 79.05 -51.91 L 81.34 -51.8 Z" fill="#65d0df"/>
<circle cx="126" cy="-42" r="2" fill="#8dabc0"/>
<path d="M 126 -42 L 120.38 -58.85" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 120 -60 L 119.2 -56.08 L 120.74 -57.78 L 122.99 -57.35 Z" fill="#65d0df"/>
<circle cx="168" cy="-42" r="2" fill="#8dabc0"/>
<path d="M 168 -42 L 162.29 -64.82" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 162 -66 L 160.9 -62.15 L 162.57 -63.73 L 164.78 -63.12 Z" fill="#ffc171"/>
<circle cx="210" cy="-42" r="2" fill="#8dabc0"/>
<path d="M 210 -42 L 204.24 -70.81" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 204 -72 L 202.72 -68.21 L 204.46 -69.71 L 206.64 -69 Z" fill="#ffc171"/>
<circle cx="-210" cy="-84" r="2" fill="#8dabc0"/>
<path d="M -210 -84 L -221.55 -55.13" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -222 -54 L -218.86 -56.47 L -221.13 -56.17 L -222.57 -57.96 Z" fill="#ffc171"/>
<circle cx="-168" cy="-84" r="2" fill="#8dabc0"/>
<path d="M -168 -84 L -179.46 -61.08" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -180 -60 L -176.66 -62.2 L -178.95 -62.09 L -180.24 -63.99 Z" fill="#ffc171"/>
<circle cx="-126" cy="-84" r="2" fill="#8dabc0"/>
<path d="M -126 -84 L -137.33 -67.01" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -138 -66 L -134.41 -67.77 L -136.7 -67.95 L -137.74 -69.99 Z" fill="#ffc171"/>
<circle cx="-84" cy="-84" r="2" fill="#8dabc0"/>
<path d="M -84 -84 L -95.14 -72.86" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -96 -72 L -92.14 -73.04 L -94.35 -73.65 L -94.96 -75.86 Z" fill="#65d0df"/>
<circle cx="-42" cy="-84" r="2" fill="#8dabc0"/>
<path d="M -42 -84 L -52.92 -78.54" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -54 -78 L -50.01 -77.76 L -51.91 -79.05 L -51.8 -81.34 Z" fill="#65d0df"/>
<circle cx="0" cy="-84" r="2" fill="#8dabc0"/>
<path d="M 0 -84 L -10.79 -84" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -12 -84 L -8.54 -82 L -9.66 -84 L -8.54 -86 Z" fill="#65d0df"/>
<circle cx="42" cy="-84" r="2" fill="#8dabc0"/>
<path d="M 42 -84 L 31.08 -89.46" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 30 -90 L 32.2 -86.66 L 32.09 -88.95 L 33.99 -90.24 Z" fill="#65d0df"/>
<circle cx="84" cy="-84" r="2" fill="#8dabc0"/>
<path d="M 84 -84 L 72.86 -95.14" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 72 -96 L 73.04 -92.14 L 73.65 -94.35 L 75.86 -94.96 Z" fill="#65d0df"/>
<circle cx="126" cy="-84" r="2" fill="#8dabc0"/>
<path d="M 126 -84 L 114.67 -100.99" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 114 -102 L 114.26 -98.01 L 115.3 -100.05 L 117.59 -100.23 Z" fill="#ffc171"/>
<circle cx="168" cy="-84" r="2" fill="#8dabc0"/>
<path d="M 168 -84 L 156.54 -106.92" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 156 -108 L 155.76 -104.01 L 157.05 -105.91 L 159.34 -105.8 Z" fill="#ffc171"/>
<circle cx="210" cy="-84" r="2" fill="#8dabc0"/>
<path d="M 210 -84 L 198.45 -112.87" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 198 -114 L 197.43 -110.04 L 198.87 -111.83 L 201.14 -111.53 Z" fill="#ffc171"/>
<circle cx="-210" cy="-126" r="2" fill="#8dabc0"/>
<path d="M -210 -126 L -227.38 -97.04" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -228 -96 L -224.5 -97.94 L -226.8 -98.01 L -227.93 -100 Z" fill="#ffc171"/>
<circle cx="-168" cy="-126" r="2" fill="#8dabc0"/>
<path d="M -168 -126 L -185.27 -102.97" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -186 -102 L -182.32 -103.57 L -184.6 -103.87 L -185.52 -105.97 Z" fill="#ffc171"/>
<circle cx="-126" cy="-126" r="2" fill="#8dabc0"/>
<path d="M -126 -126 L -143.14 -108.86" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -144 -108 L -140.14 -109.04 L -142.35 -109.65 L -142.96 -111.86 Z" fill="#ffc171"/>
<circle cx="-84" cy="-126" r="2" fill="#8dabc0"/>
<path d="M -84 -126 L -100.99 -114.67" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -102 -114 L -98.01 -114.26 L -100.05 -115.3 L -100.23 -117.59 Z" fill="#ffc171"/>
<circle cx="-42" cy="-126" r="2" fill="#8dabc0"/>
<path d="M -42 -126 L -58.85 -120.38" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -60 -120 L -56.08 -119.2 L -57.78 -120.74 L -57.35 -122.99 Z" fill="#65d0df"/>
<circle cx="0" cy="-126" r="2" fill="#8dabc0"/>
<path d="M 0 -126 L -16.79 -126" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M -18 -126 L -14.54 -124 L -15.66 -126 L -14.54 -128 Z" fill="#65d0df"/>
<circle cx="42" cy="-126" r="2" fill="#8dabc0"/>
<path d="M 42 -126 L 25.15 -131.62" fill="none" stroke="#65d0df" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 24 -132 L 26.65 -129.01 L 26.22 -131.26 L 27.92 -132.8 Z" fill="#65d0df"/>
<circle cx="84" cy="-126" r="2" fill="#8dabc0"/>
<path d="M 84 -126 L 67.01 -137.33" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 66 -138 L 67.77 -134.41 L 67.95 -136.7 L 69.99 -137.74 Z" fill="#ffc171"/>
<circle cx="126" cy="-126" r="2" fill="#8dabc0"/>
<path d="M 126 -126 L 108.86 -143.14" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 108 -144 L 109.04 -140.14 L 109.65 -142.35 L 111.86 -142.96 Z" fill="#ffc171"/>
<circle cx="168" cy="-126" r="2" fill="#8dabc0"/>
<path d="M 168 -126 L 150.73 -149.03" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 150 -150 L 150.48 -146.03 L 151.4 -148.13 L 153.68 -148.43 Z" fill="#ffc171"/>
<circle cx="210" cy="-126" r="2" fill="#8dabc0"/>
<path d="M 210 -126 L 192.62 -154.96" fill="none" stroke="#ffc171" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 192 -156 L 192.07 -152 L 193.2 -153.99 L 195.5 -154.06 Z" fill="#ffc171"/>
</svg>
<!-- /fig -->

## 同一个场换采样间距

左右两图均为 (x,−y)。左图每隔两格取一个样本，右图每格都取。同一位置的箭头长度不随样本数量变化。

```hxs
import("plot.hxs") as @plot;
@plot:geom:vector_tip as @vector_tip;
draw rect([-134,-134],[398,162],fill="bg",stroke="none");
each [[0,2],[264,1]] as [@left,@step] {
    draw group(at=[@left,0]) {
        draw rect([-112,-112],[112,112],stroke="#3a526a");
        filter(range(-4,5),i=>@i%@step==0) as @grid;
        each @grid as @i {
            each @grid as @j {
                [21*@i,21*@j] as @p;
                draw circle(@p,1.6,fill="#ffa769",stroke="none");
                each filter([[@i,-@j]],v=>@v!=[0,0]) as @v {
                    draw line(@p,@vector_tip(@p,@v,4),stroke="#62c9ff",arrow=tip("Triangle",angle=60,side=3));
                }
            }
        }
        count(@grid) as @n;
        draw text([0,133],fmt("%(@n) x %(@n)"),anchor="center");
    }
}
```

<!-- fig vector-sample -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-134 -162 532 296" width="532" height="296">
<rect x="-134" y="-162" width="532" height="296" rx="0" fill="#04060a"/>
<rect x="-112" y="-112" width="224" height="224" rx="0" fill="none" stroke="#3a526a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-84" cy="84" r="1.6" fill="#ffa769"/>
<path d="M -84 84 L -99.39 68.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -100 68 L -99.22 70.9 L -97.1 68.78 Z" fill="#62c9ff"/>
<circle cx="-84" cy="42" r="1.6" fill="#ffa769"/>
<path d="M -84 42 L -99.23 34.39" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -100 34 L -98.35 36.5 L -97.01 33.82 Z" fill="#62c9ff"/>
<circle cx="-84" cy="-0" r="1.6" fill="#ffa769"/>
<path d="M -84 -0 L -99.13 -0" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -100 -0 L -97.4 1.5 L -97.4 -1.5 Z" fill="#62c9ff"/>
<circle cx="-84" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M -84 -42 L -99.23 -34.39" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -100 -34 L -97.01 -33.82 L -98.35 -36.5 Z" fill="#62c9ff"/>
<circle cx="-84" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M -84 -84 L -99.39 -68.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -100 -68 L -97.1 -68.78 L -99.22 -70.9 Z" fill="#62c9ff"/>
<circle cx="-42" cy="84" r="1.6" fill="#ffa769"/>
<path d="M -42 84 L -49.61 68.77" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -50 68 L -50.18 70.99 L -47.5 69.65 Z" fill="#62c9ff"/>
<circle cx="-42" cy="42" r="1.6" fill="#ffa769"/>
<path d="M -42 42 L -49.39 34.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -50 34 L -49.22 36.9 L -47.1 34.78 Z" fill="#62c9ff"/>
<circle cx="-42" cy="-0" r="1.6" fill="#ffa769"/>
<path d="M -42 -0 L -49.13 -0" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -50 -0 L -47.4 1.5 L -47.4 -1.5 Z" fill="#62c9ff"/>
<circle cx="-42" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M -42 -42 L -49.39 -34.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -50 -34 L -47.1 -34.78 L -49.22 -36.9 Z" fill="#62c9ff"/>
<circle cx="-42" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M -42 -84 L -49.61 -68.77" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -50 -68 L -47.5 -69.65 L -50.18 -70.99 Z" fill="#62c9ff"/>
<circle cx="0" cy="84" r="1.6" fill="#ffa769"/>
<path d="M 0 84 L 0 68.87" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 68 L -1.5 70.6 L 1.5 70.6 Z" fill="#62c9ff"/>
<circle cx="0" cy="42" r="1.6" fill="#ffa769"/>
<path d="M 0 42 L 0 34.87" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 34 L -1.5 36.6 L 1.5 36.6 Z" fill="#62c9ff"/>
<circle cx="0" cy="-0" r="1.6" fill="#ffa769"/>
<circle cx="0" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M 0 -42 L 0 -34.87" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -34 L 1.5 -36.6 L -1.5 -36.6 Z" fill="#62c9ff"/>
<circle cx="0" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M 0 -84 L 0 -68.87" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -68 L 1.5 -70.6 L -1.5 -70.6 Z" fill="#62c9ff"/>
<circle cx="42" cy="84" r="1.6" fill="#ffa769"/>
<path d="M 42 84 L 49.61 68.77" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 50 68 L 47.5 69.65 L 50.18 70.99 Z" fill="#62c9ff"/>
<circle cx="42" cy="42" r="1.6" fill="#ffa769"/>
<path d="M 42 42 L 49.39 34.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 50 34 L 47.1 34.78 L 49.22 36.9 Z" fill="#62c9ff"/>
<circle cx="42" cy="-0" r="1.6" fill="#ffa769"/>
<path d="M 42 -0 L 49.13 -0" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 50 -0 L 47.4 -1.5 L 47.4 1.5 Z" fill="#62c9ff"/>
<circle cx="42" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M 42 -42 L 49.39 -34.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 50 -34 L 49.22 -36.9 L 47.1 -34.78 Z" fill="#62c9ff"/>
<circle cx="42" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M 42 -84 L 49.61 -68.77" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 50 -68 L 50.18 -70.99 L 47.5 -69.65 Z" fill="#62c9ff"/>
<circle cx="84" cy="84" r="1.6" fill="#ffa769"/>
<path d="M 84 84 L 99.39 68.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 68 L 97.1 68.78 L 99.22 70.9 Z" fill="#62c9ff"/>
<circle cx="84" cy="42" r="1.6" fill="#ffa769"/>
<path d="M 84 42 L 99.23 34.39" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 34 L 97.01 33.82 L 98.35 36.5 Z" fill="#62c9ff"/>
<circle cx="84" cy="-0" r="1.6" fill="#ffa769"/>
<path d="M 84 -0 L 99.13 -0" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -0 L 97.4 -1.5 L 97.4 1.5 Z" fill="#62c9ff"/>
<circle cx="84" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M 84 -42 L 99.23 -34.39" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -34 L 98.35 -36.5 L 97.01 -33.82 Z" fill="#62c9ff"/>
<circle cx="84" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M 84 -84 L 99.39 -68.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -68 L 99.22 -70.9 L 97.1 -68.78 Z" fill="#62c9ff"/>
<text x="0" y="-128.2" textLength="22.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">5 x 5</text>
<rect x="152" y="-112" width="224" height="224" rx="0" fill="none" stroke="#3a526a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="180" cy="84" r="1.6" fill="#ffa769"/>
<path d="M 180 84 L 164.61 68.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 164 68 L 164.78 70.9 L 166.9 68.78 Z" fill="#62c9ff"/>
<circle cx="180" cy="63" r="1.6" fill="#ffa769"/>
<path d="M 180 63 L 164.69 51.52" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 164 51 L 165.18 53.76 L 166.98 51.36 Z" fill="#62c9ff"/>
<circle cx="180" cy="42" r="1.6" fill="#ffa769"/>
<path d="M 180 42 L 164.77 34.39" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 164 34 L 165.65 36.5 L 166.99 33.82 Z" fill="#62c9ff"/>
<circle cx="180" cy="21" r="1.6" fill="#ffa769"/>
<path d="M 180 21 L 164.84 17.21" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 164 17 L 166.16 19.09 L 166.88 16.17 Z" fill="#62c9ff"/>
<circle cx="180" cy="-0" r="1.6" fill="#ffa769"/>
<path d="M 180 -0 L 164.87 -0" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 164 -0 L 166.6 1.5 L 166.6 -1.5 Z" fill="#62c9ff"/>
<circle cx="180" cy="-21" r="1.6" fill="#ffa769"/>
<path d="M 180 -21 L 164.84 -17.21" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 164 -17 L 166.88 -16.17 L 166.16 -19.09 Z" fill="#62c9ff"/>
<circle cx="180" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M 180 -42 L 164.77 -34.39" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 164 -34 L 166.99 -33.82 L 165.65 -36.5 Z" fill="#62c9ff"/>
<circle cx="180" cy="-63" r="1.6" fill="#ffa769"/>
<path d="M 180 -63 L 164.69 -51.52" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 164 -51 L 166.98 -51.36 L 165.18 -53.76 Z" fill="#62c9ff"/>
<circle cx="180" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M 180 -84 L 164.61 -68.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 164 -68 L 166.9 -68.78 L 164.78 -70.9 Z" fill="#62c9ff"/>
<circle cx="201" cy="84" r="1.6" fill="#ffa769"/>
<path d="M 201 84 L 189.52 68.69" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 189 68 L 189.36 70.98 L 191.76 69.18 Z" fill="#62c9ff"/>
<circle cx="201" cy="63" r="1.6" fill="#ffa769"/>
<path d="M 201 63 L 189.61 51.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 189 51 L 189.78 53.9 L 191.9 51.78 Z" fill="#62c9ff"/>
<circle cx="201" cy="42" r="1.6" fill="#ffa769"/>
<path d="M 201 42 L 189.72 34.48" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 189 34 L 190.33 36.69 L 191.99 34.19 Z" fill="#62c9ff"/>
<circle cx="201" cy="21" r="1.6" fill="#ffa769"/>
<path d="M 201 21 L 189.82 17.27" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 189 17 L 190.99 19.24 L 191.94 16.4 Z" fill="#62c9ff"/>
<circle cx="201" cy="-0" r="1.6" fill="#ffa769"/>
<path d="M 201 -0 L 189.87 -0" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 189 -0 L 191.6 1.5 L 191.6 -1.5 Z" fill="#62c9ff"/>
<circle cx="201" cy="-21" r="1.6" fill="#ffa769"/>
<path d="M 201 -21 L 189.82 -17.27" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 189 -17 L 191.94 -16.4 L 190.99 -19.24 Z" fill="#62c9ff"/>
<circle cx="201" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M 201 -42 L 189.72 -34.48" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 189 -34 L 191.99 -34.19 L 190.33 -36.69 Z" fill="#62c9ff"/>
<circle cx="201" cy="-63" r="1.6" fill="#ffa769"/>
<path d="M 201 -63 L 189.61 -51.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 189 -51 L 191.9 -51.78 L 189.78 -53.9 Z" fill="#62c9ff"/>
<circle cx="201" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M 201 -84 L 189.52 -68.69" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 189 -68 L 191.76 -69.18 L 189.36 -70.98 Z" fill="#62c9ff"/>
<circle cx="222" cy="84" r="1.6" fill="#ffa769"/>
<path d="M 222 84 L 214.39 68.77" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 214 68 L 213.82 70.99 L 216.5 69.65 Z" fill="#62c9ff"/>
<circle cx="222" cy="63" r="1.6" fill="#ffa769"/>
<path d="M 222 63 L 214.48 51.72" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 214 51 L 214.19 53.99 L 216.69 52.33 Z" fill="#62c9ff"/>
<circle cx="222" cy="42" r="1.6" fill="#ffa769"/>
<path d="M 222 42 L 214.61 34.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 214 34 L 214.78 36.9 L 216.9 34.78 Z" fill="#62c9ff"/>
<circle cx="222" cy="21" r="1.6" fill="#ffa769"/>
<path d="M 222 21 L 214.77 17.39" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 214 17 L 215.65 19.5 L 216.99 16.82 Z" fill="#62c9ff"/>
<circle cx="222" cy="-0" r="1.6" fill="#ffa769"/>
<path d="M 222 -0 L 214.87 -0" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 214 -0 L 216.6 1.5 L 216.6 -1.5 Z" fill="#62c9ff"/>
<circle cx="222" cy="-21" r="1.6" fill="#ffa769"/>
<path d="M 222 -21 L 214.77 -17.39" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 214 -17 L 216.99 -16.82 L 215.65 -19.5 Z" fill="#62c9ff"/>
<circle cx="222" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M 222 -42 L 214.61 -34.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 214 -34 L 216.9 -34.78 L 214.78 -36.9 Z" fill="#62c9ff"/>
<circle cx="222" cy="-63" r="1.6" fill="#ffa769"/>
<path d="M 222 -63 L 214.48 -51.72" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 214 -51 L 216.69 -52.33 L 214.19 -53.99 Z" fill="#62c9ff"/>
<circle cx="222" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M 222 -84 L 214.39 -68.77" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 214 -68 L 216.5 -69.65 L 213.82 -70.99 Z" fill="#62c9ff"/>
<circle cx="243" cy="84" r="1.6" fill="#ffa769"/>
<path d="M 243 84 L 239.21 68.84" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 239 68 L 238.17 70.88 L 241.09 70.16 Z" fill="#62c9ff"/>
<circle cx="243" cy="63" r="1.6" fill="#ffa769"/>
<path d="M 243 63 L 239.27 51.82" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 239 51 L 238.4 53.94 L 241.24 52.99 Z" fill="#62c9ff"/>
<circle cx="243" cy="42" r="1.6" fill="#ffa769"/>
<path d="M 243 42 L 239.39 34.77" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 239 34 L 238.82 36.99 L 241.5 35.65 Z" fill="#62c9ff"/>
<circle cx="243" cy="21" r="1.6" fill="#ffa769"/>
<path d="M 243 21 L 239.61 17.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 239 17 L 239.78 19.9 L 241.9 17.78 Z" fill="#62c9ff"/>
<circle cx="243" cy="-0" r="1.6" fill="#ffa769"/>
<path d="M 243 -0 L 239.87 -0" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 239 -0 L 241.6 1.5 L 241.6 -1.5 Z" fill="#62c9ff"/>
<circle cx="243" cy="-21" r="1.6" fill="#ffa769"/>
<path d="M 243 -21 L 239.61 -17.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 239 -17 L 241.9 -17.78 L 239.78 -19.9 Z" fill="#62c9ff"/>
<circle cx="243" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M 243 -42 L 239.39 -34.77" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 239 -34 L 241.5 -35.65 L 238.82 -36.99 Z" fill="#62c9ff"/>
<circle cx="243" cy="-63" r="1.6" fill="#ffa769"/>
<path d="M 243 -63 L 239.27 -51.82" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 239 -51 L 241.24 -52.99 L 238.4 -53.94 Z" fill="#62c9ff"/>
<circle cx="243" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M 243 -84 L 239.21 -68.84" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 239 -68 L 241.09 -70.16 L 238.17 -70.88 Z" fill="#62c9ff"/>
<circle cx="264" cy="84" r="1.6" fill="#ffa769"/>
<path d="M 264 84 L 264 68.87" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 264 68 L 262.5 70.6 L 265.5 70.6 Z" fill="#62c9ff"/>
<circle cx="264" cy="63" r="1.6" fill="#ffa769"/>
<path d="M 264 63 L 264 51.87" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 264 51 L 262.5 53.6 L 265.5 53.6 Z" fill="#62c9ff"/>
<circle cx="264" cy="42" r="1.6" fill="#ffa769"/>
<path d="M 264 42 L 264 34.87" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 264 34 L 262.5 36.6 L 265.5 36.6 Z" fill="#62c9ff"/>
<circle cx="264" cy="21" r="1.6" fill="#ffa769"/>
<path d="M 264 21 L 264 17.87" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 264 17 L 262.5 19.6 L 265.5 19.6 Z" fill="#62c9ff"/>
<circle cx="264" cy="-0" r="1.6" fill="#ffa769"/>
<circle cx="264" cy="-21" r="1.6" fill="#ffa769"/>
<path d="M 264 -21 L 264 -17.87" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 264 -17 L 265.5 -19.6 L 262.5 -19.6 Z" fill="#62c9ff"/>
<circle cx="264" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M 264 -42 L 264 -34.87" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 264 -34 L 265.5 -36.6 L 262.5 -36.6 Z" fill="#62c9ff"/>
<circle cx="264" cy="-63" r="1.6" fill="#ffa769"/>
<path d="M 264 -63 L 264 -51.87" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 264 -51 L 265.5 -53.6 L 262.5 -53.6 Z" fill="#62c9ff"/>
<circle cx="264" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M 264 -84 L 264 -68.87" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 264 -68 L 265.5 -70.6 L 262.5 -70.6 Z" fill="#62c9ff"/>
<circle cx="285" cy="84" r="1.6" fill="#ffa769"/>
<path d="M 285 84 L 288.79 68.84" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 289 68 L 286.91 70.16 L 289.83 70.88 Z" fill="#62c9ff"/>
<circle cx="285" cy="63" r="1.6" fill="#ffa769"/>
<path d="M 285 63 L 288.73 51.82" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 289 51 L 286.76 52.99 L 289.6 53.94 Z" fill="#62c9ff"/>
<circle cx="285" cy="42" r="1.6" fill="#ffa769"/>
<path d="M 285 42 L 288.61 34.77" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 289 34 L 286.5 35.65 L 289.18 36.99 Z" fill="#62c9ff"/>
<circle cx="285" cy="21" r="1.6" fill="#ffa769"/>
<path d="M 285 21 L 288.39 17.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 289 17 L 286.1 17.78 L 288.22 19.9 Z" fill="#62c9ff"/>
<circle cx="285" cy="-0" r="1.6" fill="#ffa769"/>
<path d="M 285 -0 L 288.13 -0" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 289 -0 L 286.4 -1.5 L 286.4 1.5 Z" fill="#62c9ff"/>
<circle cx="285" cy="-21" r="1.6" fill="#ffa769"/>
<path d="M 285 -21 L 288.39 -17.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 289 -17 L 288.22 -19.9 L 286.1 -17.78 Z" fill="#62c9ff"/>
<circle cx="285" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M 285 -42 L 288.61 -34.77" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 289 -34 L 289.18 -36.99 L 286.5 -35.65 Z" fill="#62c9ff"/>
<circle cx="285" cy="-63" r="1.6" fill="#ffa769"/>
<path d="M 285 -63 L 288.73 -51.82" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 289 -51 L 289.6 -53.94 L 286.76 -52.99 Z" fill="#62c9ff"/>
<circle cx="285" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M 285 -84 L 288.79 -68.84" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 289 -68 L 289.83 -70.88 L 286.91 -70.16 Z" fill="#62c9ff"/>
<circle cx="306" cy="84" r="1.6" fill="#ffa769"/>
<path d="M 306 84 L 313.61 68.77" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 314 68 L 311.5 69.65 L 314.18 70.99 Z" fill="#62c9ff"/>
<circle cx="306" cy="63" r="1.6" fill="#ffa769"/>
<path d="M 306 63 L 313.52 51.72" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 314 51 L 311.31 52.33 L 313.81 53.99 Z" fill="#62c9ff"/>
<circle cx="306" cy="42" r="1.6" fill="#ffa769"/>
<path d="M 306 42 L 313.39 34.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 314 34 L 311.1 34.78 L 313.22 36.9 Z" fill="#62c9ff"/>
<circle cx="306" cy="21" r="1.6" fill="#ffa769"/>
<path d="M 306 21 L 313.23 17.39" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 314 17 L 311.01 16.82 L 312.35 19.5 Z" fill="#62c9ff"/>
<circle cx="306" cy="-0" r="1.6" fill="#ffa769"/>
<path d="M 306 -0 L 313.13 -0" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 314 -0 L 311.4 -1.5 L 311.4 1.5 Z" fill="#62c9ff"/>
<circle cx="306" cy="-21" r="1.6" fill="#ffa769"/>
<path d="M 306 -21 L 313.23 -17.39" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 314 -17 L 312.35 -19.5 L 311.01 -16.82 Z" fill="#62c9ff"/>
<circle cx="306" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M 306 -42 L 313.39 -34.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 314 -34 L 313.22 -36.9 L 311.1 -34.78 Z" fill="#62c9ff"/>
<circle cx="306" cy="-63" r="1.6" fill="#ffa769"/>
<path d="M 306 -63 L 313.52 -51.72" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 314 -51 L 313.81 -53.99 L 311.31 -52.33 Z" fill="#62c9ff"/>
<circle cx="306" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M 306 -84 L 313.61 -68.77" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 314 -68 L 314.18 -70.99 L 311.5 -69.65 Z" fill="#62c9ff"/>
<circle cx="327" cy="84" r="1.6" fill="#ffa769"/>
<path d="M 327 84 L 338.48 68.69" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 339 68 L 336.24 69.18 L 338.64 70.98 Z" fill="#62c9ff"/>
<circle cx="327" cy="63" r="1.6" fill="#ffa769"/>
<path d="M 327 63 L 338.39 51.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 339 51 L 336.1 51.78 L 338.22 53.9 Z" fill="#62c9ff"/>
<circle cx="327" cy="42" r="1.6" fill="#ffa769"/>
<path d="M 327 42 L 338.28 34.48" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 339 34 L 336.01 34.19 L 337.67 36.69 Z" fill="#62c9ff"/>
<circle cx="327" cy="21" r="1.6" fill="#ffa769"/>
<path d="M 327 21 L 338.18 17.27" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 339 17 L 336.06 16.4 L 337.01 19.24 Z" fill="#62c9ff"/>
<circle cx="327" cy="-0" r="1.6" fill="#ffa769"/>
<path d="M 327 -0 L 338.13 -0" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 339 -0 L 336.4 -1.5 L 336.4 1.5 Z" fill="#62c9ff"/>
<circle cx="327" cy="-21" r="1.6" fill="#ffa769"/>
<path d="M 327 -21 L 338.18 -17.27" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 339 -17 L 337.01 -19.24 L 336.06 -16.4 Z" fill="#62c9ff"/>
<circle cx="327" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M 327 -42 L 338.28 -34.48" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 339 -34 L 337.67 -36.69 L 336.01 -34.19 Z" fill="#62c9ff"/>
<circle cx="327" cy="-63" r="1.6" fill="#ffa769"/>
<path d="M 327 -63 L 338.39 -51.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 339 -51 L 338.22 -53.9 L 336.1 -51.78 Z" fill="#62c9ff"/>
<circle cx="327" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M 327 -84 L 338.48 -68.69" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 339 -68 L 338.64 -70.98 L 336.24 -69.18 Z" fill="#62c9ff"/>
<circle cx="348" cy="84" r="1.6" fill="#ffa769"/>
<path d="M 348 84 L 363.39 68.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 364 68 L 361.1 68.78 L 363.22 70.9 Z" fill="#62c9ff"/>
<circle cx="348" cy="63" r="1.6" fill="#ffa769"/>
<path d="M 348 63 L 363.31 51.52" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 364 51 L 361.02 51.36 L 362.82 53.76 Z" fill="#62c9ff"/>
<circle cx="348" cy="42" r="1.6" fill="#ffa769"/>
<path d="M 348 42 L 363.23 34.39" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 364 34 L 361.01 33.82 L 362.35 36.5 Z" fill="#62c9ff"/>
<circle cx="348" cy="21" r="1.6" fill="#ffa769"/>
<path d="M 348 21 L 363.16 17.21" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 364 17 L 361.12 16.17 L 361.84 19.09 Z" fill="#62c9ff"/>
<circle cx="348" cy="-0" r="1.6" fill="#ffa769"/>
<path d="M 348 -0 L 363.13 -0" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 364 -0 L 361.4 -1.5 L 361.4 1.5 Z" fill="#62c9ff"/>
<circle cx="348" cy="-21" r="1.6" fill="#ffa769"/>
<path d="M 348 -21 L 363.16 -17.21" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 364 -17 L 361.84 -19.09 L 361.12 -16.17 Z" fill="#62c9ff"/>
<circle cx="348" cy="-42" r="1.6" fill="#ffa769"/>
<path d="M 348 -42 L 363.23 -34.39" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 364 -34 L 362.35 -36.5 L 361.01 -33.82 Z" fill="#62c9ff"/>
<circle cx="348" cy="-63" r="1.6" fill="#ffa769"/>
<path d="M 348 -63 L 363.31 -51.52" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 364 -51 L 362.82 -53.76 L 361.02 -51.36 Z" fill="#62c9ff"/>
<circle cx="348" cy="-84" r="1.6" fill="#ffa769"/>
<path d="M 348 -84 L 363.39 -68.61" fill="none" stroke="#62c9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 364 -68 L 363.22 -70.9 L 361.1 -68.78 Z" fill="#62c9ff"/>
<text x="264" y="-128.2" textLength="22.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">9 x 9</text>
</svg>
<!-- /fig -->

## 从来向和节数读风羽

北风的杆向上，东风的杆向右。由左向右依次为静风、北风 5 节、东风 10 节、南风 50 节、西风 65 节。最后一项有一面三角旗、一根长羽和一根短羽。

```hxs
import("plot.hxs") as @plot;
draw rect([-52,-105],[444,78],fill="bg",stroke="none");
each zip_strict([0,98,196,294,392],[0,0,90,180,270],[0,5,10,50,65]) as [@x,@angle,@v] {
    draw group([@plot:geom:barb(@angle,@v,50,"#76dcdb")],at=[@x,0]);
    draw circle([@x,0],2,fill="warm",stroke="none");
    draw text([@x,-76],fmt("%(@v) kt"),anchor="center",size=13);
}
```

<!-- fig wind-barbs -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-52 -78 496 183" width="496" height="183">
<rect x="-52" y="-78" width="496" height="183" rx="0" fill="#04060a"/>
<circle cx="0" cy="-0" r="5" fill="none" stroke="#76dcdb" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="2" fill="#ffb861"/>
<text x="0" y="81.2" textLength="20.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">0 kt</text>
<path d="M 98 -0 L 98 -50" fill="none" stroke="#76dcdb" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 98 -42.86 L 89.25 -46.43" fill="none" stroke="#76dcdb" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="98" cy="-0" r="2" fill="#ffb861"/>
<text x="98" y="81.2" textLength="20.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">5 kt</text>
<path d="M 196 -0 L 246 -0" fill="none" stroke="#76dcdb" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 246 -0 L 253.14 -17.5" fill="none" stroke="#76dcdb" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="196" cy="-0" r="2" fill="#ffb861"/>
<text x="196" y="81.2" textLength="27.24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">10 kt</text>
<path d="M 294 -0 L 294 50" fill="none" stroke="#76dcdb" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 294 50 L 311.5 50 L 294 35.71 Z" fill="#76dcdb"/>
<circle cx="294" cy="-0" r="2" fill="#ffb861"/>
<text x="294" y="81.2" textLength="27.24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">50 kt</text>
<path d="M 392 -0 L 342 -0" fill="none" stroke="#76dcdb" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 342 -0 L 342 17.5 L 356.29 -0 Z" fill="#76dcdb"/>
<path d="M 356.29 -0 L 349.14 17.5" fill="none" stroke="#76dcdb" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 363.43 -0 L 359.86 8.75" fill="none" stroke="#76dcdb" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="392" cy="-0" r="2" fill="#ffb861"/>
<text x="392" y="81.2" textLength="27.24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">65 kt</text>
</svg>
<!-- /fig -->

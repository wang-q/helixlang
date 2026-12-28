# 平行坐标图

一条折线代表一行，各轴有各自的量程。把数值和量程按同一次序交给[`@plot:coord:parallel`](../INTEGRATIONS.md#平行坐标与阶段)。与[汽车雷达图](radar.md#七条汽车指标轴)相比，首末两列不相连。

## 七列汽车指标

[汽车表](radar/cars.tsv) 的 392 行来自 G2 的汽车示例。横向依次为油耗效率、气缸数、排量、马力、重量、加速时间和年份。橙色代表八缸，蓝色代表其余车型。看第五轴，较重的车大多连到第二轴的上方。

<!-- data radar/cars -->
```hxs
import("plot.hxs") as @plot;
@plot:coord:parallel as @parallel;
draw rect([-42,-62],[570,254],fill="bg",stroke="none");
["MPG","Cyl","Disp","Power","Weight","Accel","Year"] as @names;
[[9,47],[3,8],[68,455],[46,230],[1600,5200],[8,25],[70,82]] as @axes;
each @cars as @r {
    [@r:mpg,@r:cylinders,@r:displacement,@r:power,@r:weight,
        @r:acceleration,@r:year] as @values;
    draw line(@parallel(@values,@axes,88,190),width=1,
        stroke=alpha(if(@r:cylinders==8,"#ffa564","#60caff"),0.15));
}
each zip_strict(range(0,7),@axes,@names) as [@i,@d,@label] {
    @i*88 as @x;
    draw line([@x,0],[@x,190],stroke="#94adbe");
    each [[-16,first(@d)],[206,last(@d)],[230,@label]] as [@y,@v] {
        draw text([@x,@y],str(@v),anchor="center",size=12);
    }
}
draw text([204,-42],"8 cylinders",color="#ffa564",anchor="center",size=12);
draw text([324,-42],"Other",color="#60caff",anchor="center",size=12);
```

<!-- fig parallel-cars -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-42 -254 612 316" width="612" height="316">
<rect x="-42" y="-254" width="612" height="316" rx="0" fill="#04060a"/>
<path d="M 0 -20 L 88 -190 L 176 -143.36 L 264 -133.21 L 352 -117.22 L 440 -33.53 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -190 L 176 -158.09 L 264 -148.7 L 352 -118.75 L 440 -5.59 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 88 -190 L 176 -115.87 L 264 -107.39 L 352 -109.36 L 440 -39.12 L 528 -31.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -56 L 88 -114 L 176 -80.52 L 264 -45.43 L 352 -87.88 L 440 -114 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45.5 L 88 -114 L 176 -93.28 L 264 -76.41 L 352 -95.53 L 440 -79.35 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -52 L 88 -114 L 176 -80.52 L 264 -45.43 L 352 -84.97 L 440 -102.82 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -76.5 L 88 -38 L 176 -40.75 L 264 -45.43 L 352 -74.05 L 440 -135.24 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -114 L 176 -80.52 L 264 -55.76 L 352 -62.75 L 440 -78.24 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -50 L 88 -114 L 176 -80.52 L 264 -55.76 L 352 -54.57 L 440 -55.88 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -55 L 88 -114 L 176 -80.52 L 264 -55.76 L 352 -69.35 L 440 -89.41 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 88 -114 L 176 -64.32 L 264 -45.43 L 352 -55.31 L 440 -78.24 L 528 -0" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -114 L 176 -93.28 L 264 -66.09 L 352 -71.88 L 440 -61.47 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -114 L 176 -64.32 L 264 -52.66 L 352 -61.96 L 440 -83.82 L 528 -0" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -114 L 176 -80.52 L 264 -55.76 L 352 -70.99 L 440 -89.41 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -50 L 88 -114 L 176 -80.52 L 264 -55.76 L 352 -68.66 L 440 -89.41 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -67.5 L 88 -114 L 176 -80.52 L 264 -45.43 L 352 -78.38 L 440 -107.29 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -115.87 L 264 -107.39 L 352 -140.23 L 440 -83.82 L 528 -63.33" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -190 L 176 -115.87 L 264 -107.39 L 352 -120.97 L 440 -50.29 L 528 -31.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -115.87 L 264 -107.39 L 352 -109.36 L 440 -39.12 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -114 L 176 -93.28 L 264 -66.09 L 352 -112.42 L 440 -122.94 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -32.5 L 88 -190 L 176 -115.87 L 264 -76.41 L 352 -124.66 L 440 -65.94 L 528 -95" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -35 L 88 -114 L 176 -93.28 L 264 -66.09 L 352 -107.24 L 440 -111.76 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -114 L 176 -80.52 L 264 -55.76 L 352 -89.09 L 440 -83.82 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -42.5 L 88 -114 L 176 -93.28 L 264 -50.6 L 352 -84.07 L 440 -109.53 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -50 L 88 -114 L 176 -80.52 L 264 -45.43 L 352 -85.03 L 440 -100.59 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -35 L 88 -190 L 176 -115.87 L 264 -107.39 L 352 -96.74 L 440 -44.71 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -92 L 88 -38 L 176 -26.02 L 264 -35.11 L 352 -56.47 L 440 -78.24 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -55 L 88 -38 L 176 -22.58 L 264 -46.47 L 352 -51.83 L 440 -67.06 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -70 L 88 -38 L 176 -23.07 L 264 -50.6 L 352 -57.74 L 440 -78.24 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -75 L 88 -38 L 176 -19.15 L 264 -45.43 L 352 -43.81 L 440 -72.65 L 528 -0" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -126.5 L 88 -38 L 176 -14.24 L 264 -33.04 L 352 -31.03 L 440 -87.18 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -56.5 L 88 -76 L 176 -30.93 L 264 -58.86 L 352 -64.92 L 440 -88.29 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -137 L 88 -76 L 176 -26.02 L 264 -21.68 L 352 -71.25 L 440 -133 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 88 -38 L 176 -14.73 L 264 -38.21 L 352 -32.67 L 440 -95 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -26.02 L 264 -69.18 L 352 -33.46 L 440 -50.29 L 528 -0" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -62.5 L 88 -38 L 176 -26.02 L 264 -66.09 L 352 -52.78 L 440 -53.65 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -138.45 L 264 -133.21 L 352 -131.94 L 440 -55.88 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 88 -114 L 176 -55.48 L 264 -66.09 L 352 -70.99 L 440 -93.88 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -138.45 L 264 -107.39 L 352 -163.56 L 440 -72.65 L 528 -63.33" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -58 L 88 -114 L 176 -80.03 L 264 -60.92 L 352 -93.94 L 440 -87.18 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 88 -114 L 176 -80.03 L 264 -66.09 L 352 -121.76 L 440 -145.29 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -67 L 88 -114 L 176 -80.03 L 264 -66.09 L 352 -95.79 L 440 -87.18 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -15 L 88 -190 L 176 -190 L 264 -184.84 L 352 -176.86 L 440 -33.53 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -190 L 264 -184.84 L 352 -78.43 L 440 -22.35 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -39.5 L 88 -190 L 176 -138.45 L 264 -112.55 L 352 -145.67 L 440 -77.12 L 528 -142.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -138.45 L 264 -112.55 L 352 -153.16 L 440 -61.47 L 528 -31.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -105 L 88 -38 L 176 -21.11 L 264 -35.11 L 352 -29.29 L 440 -76 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -43.5 L 88 -114 L 176 -80.03 L 264 -122.88 L 352 -97.38 L 440 -60.35 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 88 -114 L 176 -80.03 L 264 -66.09 L 352 -75.95 L 440 -78.24 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -190 L 176 -138.45 L 264 -122.88 L 352 -110.46 L 440 -39.12 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -97 L 88 -38 L 176 -40.75 L 264 -45.43 L 352 -56.47 L 440 -89.41 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -57.5 L 88 -114 L 176 -80.03 L 264 -60.92 L 352 -96.32 L 440 -99.47 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -88 L 88 -38 L 176 -40.75 L 264 -39.24 L 352 -54.62 L 440 -93.88 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -70 L 88 -190 L 176 -138.45 L 264 -81.58 L 352 -121.39 L 440 -105.06 L 528 -142.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -37.5 L 88 -190 L 176 -138.45 L 264 -138.37 L 352 -146.72 L 440 -45.82 L 528 -95" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -35 L 88 -114 L 176 -89.35 L 264 -60.92 L 352 -121.23 L 440 -117.35 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -190 L 176 -138.45 L 264 -102.23 L 352 -149.89 L 440 -67.06 L 528 -79.17" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 88 -38 L 176 -40.75 L 264 -45.43 L 352 -71.25 L 440 -103.94 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -163 L 264 -107.39 L 352 -151.16 L 440 -44.71 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 88 -190 L 176 -116.36 L 264 -86.74 L 352 -118.22 L 440 -82.71 L 528 -142.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -42.5 L 88 -190 L 176 -116.36 L 264 -102.23 L 352 -120.33 L 440 -50.29 L 528 -110.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -125 L 88 -38 L 176 -21.6 L 264 -43.37 L 352 -41.96 L 440 -111.76 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 88 -38 L 176 -21.6 L 264 -43.37 L 352 -54.89 L 440 -118.47 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -95 L 88 -38 L 176 -21.6 L 264 -43.37 L 352 -53.04 L 440 -129.65 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -117.34 L 264 -86.74 L 352 -131.84 L 440 -67.06 L 528 -31.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -35 L 88 -114 L 176 -89.35 L 264 -55.76 L 352 -115.11 L 440 -100.59 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -42.5 L 88 -190 L 176 -116.36 L 264 -97.07 L 352 -138.01 L 440 -55.88 L 528 -95" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 88 -114 L 176 -89.35 L 264 -55.76 L 352 -91.25 L 440 -83.82 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -190 L 176 -117.34 L 264 -86.74 L 352 -100.49 L 440 -44.71 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 88 -38 L 176 -8.35 L 264 -6.2 L 352 -22.96 L 440 -158.71 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -105 L 88 -38 L 176 -14.73 L 264 -22.72 L 352 -29.29 L 440 -95 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -107.5 L 88 -38 L 176 -14.73 L 264 -17.55 L 352 -23.8 L 440 -100.59 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -115.5 L 88 -38 L 176 -14.73 L 264 -24.78 L 352 -27.44 L 440 -83.82 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -72.5 L 88 -114 L 176 -51.55 L 264 -66.09 L 352 -59.38 L 440 -51.41 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -95 L 88 -38 L 176 -40.75 L 264 -45.43 L 352 -56.89 L 440 -95 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -99 L 88 -114 L 176 -51.55 L 264 -71.25 L 352 -52.51 L 440 -36.88 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -42.5 L 88 -114 L 176 -89.35 L 264 -66.09 L 352 -101.33 L 440 -93.88 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L 88 -190 L 176 -163 L 264 -107.39 L 352 -179.29 L 440 -67.06 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -138.45 L 264 -122.88 L 352 -141.13 L 440 -44.71 L 528 -31.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -138.45 L 264 -122.88 L 352 -137.7 L 440 -44.71 L 528 -15.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -189.51 L 264 -179.67 L 352 -145.35 L 440 -11.18 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -51 L 88 -190 L 176 -97.7 L 264 -81.58 L 352 -105.82 L 440 -78.24 L 528 -142.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -138.45 L 264 -102.23 L 352 -126.03 L 440 -55.88 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -57.5 L 88 -114 L 176 -64.81 L 264 -50.6 L 352 -82.07 L 440 -114 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -32.5 L 88 -190 L 176 -138.45 L 264 -128.04 L 352 -135.38 L 440 -38 L 528 -110.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -51 L 88 -190 L 176 -116.36 L 264 -102.23 L 352 -96.32 L 440 -58.12 L 528 -126.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -190 L 176 -138.45 L 264 -102.23 L 352 -130.99 L 440 -55.88 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -190 L 176 -163 L 264 -107.39 L 352 -114.05 L 440 -16.76 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -55 L 88 -190 L 176 -95.25 L 264 -66.09 L 352 -85.55 L 440 -61.47 L 528 -79.17" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -35 L 88 -114 L 176 -89.35 L 264 -55.76 L 352 -88.56 L 440 -111.76 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -114 L 176 -89.35 L 264 -55.76 L 352 -91.62 L 440 -100.59 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -114 L 176 -89.35 L 264 -60.92 L 352 -98.11 L 440 -89.41 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -65 L 88 -114 L 176 -89.35 L 264 -60.92 L 352 -92.52 L 440 -72.65 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -65 L 88 -38 L 176 -35.35 L 264 -26.85 L 352 -42.64 L 440 -122.94 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -95 L 88 -38 L 176 -35.35 L 264 -45.43 L 352 -35.04 L 440 -83.82 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -55 L 88 -38 L 176 -35.35 L 264 -45.43 L 352 -42.64 L 440 -128.53 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 88 -38 L 176 -35.35 L 264 -26.85 L 352 -42.28 L 440 -128.53 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 88 -38 L 176 -35.35 L 264 -29.95 L 352 -49.72 L 440 -100.59 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -77.5 L 88 -38 L 176 -14.73 L 264 -14.46 L 352 -29.77 L 440 -157.59 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -138.45 L 264 -102.23 L 352 -129.57 L 440 -44.71 L 528 -95" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -5 L 88 -190 L 176 -117.34 L 264 -159.02 L 352 -146.51 L 440 -78.24 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -110 L 88 -38 L 176 -25.04 L 264 -37.17 L 352 -59.11 L 440 -127.41 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -32.5 L 88 -190 L 176 -163 L 264 -148.7 L 352 -143.82 L 440 -46.94 L 528 -110.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -43.2 L 264 -47.5 L 352 -51.99 L 440 -72.65 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -43 L 88 -114 L 176 -77.08 L 264 -40.27 L 352 -98.43 L 440 -96.12 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -47.5 L 88 -190 L 176 -143.36 L 264 -107.39 L 352 -123.5 L 440 -55.88 L 528 -142.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -182.64 L 264 -174.51 L 352 -165.46 L 440 -33.53 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -163 L 264 -148.7 L 352 -148.94 L 440 -50.29 L 528 -31.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -130 L 88 -38 L 176 -1.96 L 264 -23.75 L 352 -0.69 L 440 -111.76 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -74.5 L 88 -38 L 176 -25.04 L 264 -52.66 L 352 -42.49 L 440 -77.12 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -119.5 L 88 -38 L 176 -25.04 L 264 -55.76 L 352 -53.57 L 440 -76 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -114 L 88 -38 L 176 -8.35 L 264 -19.62 L 352 -22.17 L 440 -125.18 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -140 L 88 -38 L 176 -8.35 L 264 -19.62 L 352 -19.79 L 440 -127.41 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -159 L 88 -38 L 176 -8.35 L 264 -19.62 L 352 -26.92 L 440 -125.18 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -118.5 L 88 -114 L 176 -49.1 L 264 -88.8 L 352 -69.14 L 440 -38 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -145 L 88 -38 L 176 -11.29 L 264 -21.68 L 352 -20.85 L 440 -91.65 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -141 L 88 -38 L 176 -8.84 L 264 -19.62 L 352 -22.11 L 440 -93.88 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -95 L 88 -38 L 176 -14.24 L 264 -47.5 L 352 -36.31 L 440 -100.59 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -140 L 88 -38 L 176 -25.04 L 264 -47.5 L 352 -44.02 L 440 -78.24 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -91 L 88 -38 L 176 -25.04 L 264 -52.66 L 352 -36.94 L 440 -74.88 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -65 L 88 -38 L 176 -19.64 L 264 -49.57 L 352 -41.11 L 440 -95 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -75 L 88 -38 L 176 -25.04 L 264 -52.66 L 352 -49.88 L 440 -100.59 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -115 L 88 -38 L 176 -7.36 L 264 -15.49 L 352 -21.27 L 440 -122.94 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -76 L 88 -114 L 176 -38.29 L 264 -76.41 L 352 -70.19 L 440 -64.82 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -65 L 88 -114 L 176 -38.29 L 264 -52.66 L 352 -64.12 L 440 -72.65 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -115 L 88 -38 L 176 -8.35 L 264 -24.78 L 352 -20.58 L 440 -100.59 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -152 L 88 -38 L 176 -8.35 L 264 -24.78 L 352 -24.81 L 440 -118.47 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -110 L 88 -38 L 176 -5.4 L 264 -21.68 L 352 -18.47 L 440 -122.94 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -122.5 L 88 -38 L 176 -8.35 L 264 -24.78 L 352 -18.21 L 440 -98.35 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 88 -38 L 176 -14.24 L 264 -43.37 L 352 -27.97 L 440 -72.65 L 528 -0" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 88 -38 L 176 -14.24 L 264 -43.37 L 352 -27.97 L 440 -72.65 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 88 -38 L 176 -32.89 L 264 -39.24 L 352 -48.82 L 440 -89.41 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -84 L 88 -38 L 176 -43.2 L 264 -47.5 L 352 -53.83 L 440 -71.53 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -58 L 88 -114 L 176 -77.08 L 264 -66.09 L 352 -92.89 L 440 -96.12 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -55 L 88 -114 L 176 -77.08 L 264 -55.76 L 352 -108.25 L 440 -108.41 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -48 L 88 -114 L 176 -77.08 L 264 -66.09 L 352 -106.61 L 440 -119.59 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -50.5 L 88 -114 L 176 -77.08 L 264 -45.43 L 352 -94 L 440 -119.59 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -190 L 176 -154.65 L 264 -128.04 L 352 -103.6 L 440 -22.35 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -135 L 88 -38 L 176 -32.89 L 264 -39.24 L 352 -40.64 L 440 -55.88 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -95 L 88 -38 L 176 -14.73 L 264 -35.11 L 352 -29.77 L 440 -78.24 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 88 -38 L 176 -14.48 L 264 -35.11 L 352 -27.76 L 440 -100.59 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -133.5 L 88 -38 L 176 -14.73 L 264 -35.11 L 352 -16.62 L 440 -71.53 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -122.5 L 88 -38 L 176 -14.73 L 264 -38.21 L 352 -25.07 L 440 -88.29 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -14.73 L 264 -34.08 L 352 -34.57 L 440 -108.41 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -94.5 L 88 -38 L 176 -43.2 L 264 -60.92 L 352 -63.33 L 440 -71.53 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -95 L 88 -38 L 176 -10.8 L 264 -29.95 L 352 -27.71 L 440 -72.65 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -35 L 88 -190 L 176 -122.74 L 264 -107.39 L 352 -136.69 L 440 -55.88 L 528 -95" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -122.74 L 264 -107.39 L 352 -150.79 L 440 -61.47 L 528 -63.33" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -190 L 176 -122.74 L 264 -107.39 L 352 -114.9 L 440 -50.29 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -122.74 L 264 -107.39 L 352 -113.74 L 440 -67.06 L 528 -95" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L 88 -190 L 176 -122.74 L 264 -169.35 L 352 -146.83 L 440 -61.47 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -190 L 176 -122.74 L 264 -107.39 L 352 -94.95 L 440 -33.53 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -52 L 88 -190 L 176 -122.74 L 264 -97.07 L 352 -112.68 L 440 -58.12 L 528 -126.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -42.5 L 88 -190 L 176 -122.74 L 264 -97.07 L 352 -130.89 L 440 -63.71 L 528 -126.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -15 L 88 -190 L 176 -154.65 L 264 -138.37 L 352 -177.07 L 440 -39.12 L 528 -15.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -32.5 L 88 -190 L 176 -122.74 L 264 -102.23 L 352 -134.06 L 440 -63.71 L 528 -110.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -109.5 L 88 -38 L 176 -18.17 L 264 -29.95 L 352 -33.25 L 440 -72.65 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -115 L 88 -38 L 176 -32.89 L 264 -39.24 L 352 -36.68 L 440 -40.24 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -46 L 88 -190 L 176 -122.74 L 264 -91.9 L 352 -117.69 L 440 -80.47 L 528 -142.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -14.73 L 264 -45.43 L 352 -35.1 L 440 -83.82 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -23.57 L 264 -29.95 L 352 -34.09 L 440 -67.06 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -105 L 88 -38 L 176 -9.82 L 264 -30.98 L 352 -24.54 L 440 -72.65 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -75 L 88 -38 L 176 -10.8 L 264 -29.95 L 352 -26.81 L 440 -83.82 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 88 -38 L 176 -0 L 264 -3.1 L 352 -14.09 L 440 -128.53 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -95 L 88 -38 L 176 -19.15 L 264 -41.3 L 352 -45.6 L 440 -83.82 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -141.5 L 88 -38 L 176 -11.29 L 264 -23.75 L 352 -27.97 L 440 -74.88 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -110 L 88 -38 L 176 -5.4 L 264 -21.68 L 352 -21.11 L 440 -89.41 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 88 -38 L 176 -35.35 L 264 -47.5 L 352 -51.3 L 440 -77.12 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -163 L 264 -128.04 L 352 -166.04 L 440 -44.71 L 528 -15.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -32.5 L 88 -190 L 176 -138.94 L 264 -99.13 L 352 -129.52 L 440 -70.41 L 528 -142.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -15 L 88 -190 L 176 -163 L 264 -124.95 L 352 -174.48 L 440 -50.29 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -104.5 L 88 -38 L 176 -14.73 L 264 -19.62 L 352 -41.17 L 440 -141.94 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -127 L 88 -38 L 176 -14.73 L 264 -19.62 L 352 -23.49 L 440 -91.65 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -114.88 L 264 -86.74 L 352 -119.81 L 440 -78.24 L 528 -95" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -5 L 88 -190 L 176 -143.36 L 264 -174.51 L 352 -159.12 L 440 -67.06 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -56 L 88 -114 L 176 -64.81 L 264 -40.27 L 352 -72.04 L 440 -87.18 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80.5 L 88 -38 L 176 -35.35 L 264 -43.37 L 352 -59.11 L 440 -82.71 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -66.5 L 88 -38 L 176 -35.35 L 264 -43.37 L 352 -68.08 L 440 -103.94 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -75 L 88 -38 L 176 -35.35 L 264 -47.5 L 352 -66.76 L 440 -93.88 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -87 L 88 -38 L 176 -35.35 L 264 -43.37 L 352 -67.03 L 440 -112.88 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -135.5 L 88 -38 L 176 -14.73 L 264 -20.65 L 352 -10.56 L 440 -71.53 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45.5 L 88 -190 L 176 -114.88 L 264 -96.03 L 352 -84.71 L 440 -35.76 L 528 -126.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -138.94 L 264 -110.49 L 352 -133.48 L 440 -55.88 L 528 -31.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -138.94 L 264 -110.49 L 352 -134.79 L 440 -61.47 L 528 -15.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -190 L 176 -177.24 L 264 -156.96 L 352 -144.66 L 440 -22.35 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -114.88 L 264 -97.07 L 352 -142.18 L 440 -89.41 L 528 -31.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -114.88 L 264 -97.07 L 352 -160.34 L 440 -89.41 L 528 -63.33" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -114.88 L 264 -93.97 L 352 -128.88 L 440 -72.65 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -27.5 L 88 -190 L 176 -138.94 L 264 -109.46 L 352 -138.01 L 440 -53.65 L 528 -95" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -35 L 88 -190 L 176 -114.88 L 264 -97.07 L 352 -134.11 L 440 -67.06 L 528 -63.33" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -114 L 176 -89.35 L 264 -33.04 L 352 -104.18 L 440 -145.29 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -56 L 88 -114 L 176 -64.81 L 264 -43.37 L 352 -77.06 L 440 -101.71 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -65 L 88 -114 L 176 -80.52 L 264 -68.15 L 352 -65.18 L 440 -74.88 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -47.5 L 88 -114 L 176 -89.35 L 264 -53.7 L 352 -101.6 L 440 -122.94 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -43 L 88 -190 L 176 -114.88 L 264 -85.71 L 352 -112.15 L 440 -60.35 L 528 -142.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -138.94 L 264 -115.65 L 352 -145.82 L 440 -55.88 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -138.94 L 264 -105.33 L 352 -161.34 L 440 -61.47 L 528 -79.17" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -114 L 176 -89.35 L 264 -26.85 L 352 -82.23 L 440 -128.53 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -114 L 176 -89.35 L 264 -43.37 L 352 -75 L 440 -95 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 88 -114 L 176 -64.81 L 264 -40.27 L 352 -52.09 L 440 -89.41 L 528 -0" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -75 L 88 -114 L 176 -64.81 L 264 -36.14 L 352 -74.52 L 440 -107.29 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 88 -38 L 176 -35.35 L 264 -41.3 L 352 -62.81 L 440 -84.94 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -82.5 L 88 -38 L 176 -35.35 L 264 -44.4 L 352 -60.96 L 440 -87.18 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -114.88 L 264 -85.71 L 352 -82.81 L 440 -44.71 L 528 -79.17" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -114 L 176 -89.35 L 264 -43.37 L 352 -81.22 L 440 -72.65 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -65 L 88 -38 L 176 -26.51 L 264 -41.3 L 352 -41.96 L 440 -89.41 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 88 -38 L 176 -26.51 L 264 -41.3 L 352 -33.04 L 440 -95 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -114 L 176 -50.57 L 264 -52.66 L 352 -73.04 L 440 -72.65 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -50 L 88 -38 L 176 -26.51 L 264 -40.27 L 352 -37.47 L 440 -117.35 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -70 L 88 -38 L 176 -35.35 L 264 -38.21 L 352 -54.84 L 440 -100.59 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -26.51 L 264 -35.11 L 352 -44.91 L 440 -95 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -87.5 L 88 -38 L 176 -35.35 L 264 -26.85 L 352 -50.93 L 440 -62.59 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -95 L 88 -38 L 176 -25.53 L 264 -34.08 L 352 -54.1 L 440 -118.47 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -35 L 88 -190 L 176 -138.94 L 264 -106.36 L 352 -144.35 L 440 -72.65 L 528 -110.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -50 L 88 -114 L 176 -89.35 L 264 -43.37 L 352 -89.83 L 440 -83.82 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 88 -190 L 176 -114.88 L 264 -97.07 L 352 -97.59 L 440 -27.94 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 88 -190 L 176 -115.87 L 264 -151.79 L 352 -165.3 L 440 -117.35 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -112.5 L 88 -38 L 176 -14.73 L 264 -22.72 L 352 -23.49 L 440 -117.35 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -102.5 L 88 -38 L 176 -14.73 L 264 -22.72 L 352 -28.24 L 440 -96.12 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -117 L 88 -38 L 176 -19.15 L 264 -26.85 L 352 -36.42 L 440 -100.59 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -135 L 88 -38 L 176 -19.15 L 264 -29.95 L 352 -31.93 L 440 -72.65 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -115 L 88 -38 L 176 -11.29 L 264 -21.68 L 352 -19.26 L 440 -86.06 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -130.5 L 88 -38 L 176 -6.38 L 264 -14.46 L 352 -8.44 L 440 -90.53 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -178 L 88 -38 L 176 -11.29 L 264 -21.68 L 352 -13.19 L 440 -64.82 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 88 -38 L 176 -11.29 L 264 -7.23 L 352 -10.29 L 440 -106.18 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -135.5 L 88 -38 L 176 -11.29 L 264 -14.46 L 352 -10.56 L 440 -93.88 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -75 L 88 -38 L 176 -25.53 L 264 -52.66 L 352 -46.92 L 440 -78.24 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 88 -38 L 176 -11.29 L 264 -7.23 L 352 -10.29 L 440 -105.06 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -145 L 88 -38 L 176 -11.29 L 264 -21.68 L 352 -19.26 L 440 -78.24 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -123.5 L 88 -38 L 176 -19.15 L 264 -29.95 L 352 -32.19 L 440 -71.53 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -125.5 L 88 -38 L 176 -8.84 L 264 -19.62 L 352 -19.79 L 440 -80.47 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -0 L 176 -0.98 L 264 -45.43 L 352 -27.66 L 440 -61.47 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -111.5 L 88 -38 L 176 -25.53 L 264 -29.95 L 352 -49.72 L 440 -106.18 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -113 L 88 -38 L 176 -25.53 L 264 -28.91 L 352 -54.62 L 440 -115.12 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -125.5 L 88 -38 L 176 -11.29 L 264 -22.72 L 352 -20.32 L 440 -89.41 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -140 L 88 -38 L 176 -11.29 L 264 -22.72 L 352 -22.43 L 440 -114 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -110 L 88 -38 L 176 -11.29 L 264 -22.72 L 352 -19.53 L 440 -107.29 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -119 L 88 -38 L 176 -4.91 L 264 -6.2 L 352 -20.32 L 440 -127.41 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -188 L 88 -38 L 176 -8.84 L 264 -19.62 L 352 -26.92 L 440 -110.65 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -50 L 88 -0 L 176 -0.98 L 264 -52.66 L 352 -38.53 L 440 -61.47 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -62.5 L 88 -0 L 176 -5.89 L 264 -66.09 L 352 -59.11 L 440 -61.47 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -73.5 L 88 -0 L 176 -0.98 L 264 -55.76 L 352 -43.28 L 440 -50.29 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -105 L 88 -38 L 176 -38.29 L 264 -21.68 L 352 -87.08 L 440 -154.24 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -37.5 L 88 -114 L 176 -49.1 L 264 -76.41 L 352 -117.17 L 440 -97.24 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -82 L 88 -76 L 176 -56.46 L 264 -32.01 L 352 -101.86 L 440 -135.24 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -70 L 88 -38 L 176 -26.51 L 264 -41.3 L 352 -32.72 L 440 -67.06 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 88 -114 L 176 -42.71 L 264 -62.99 L 352 -46.02 L 440 -67.06 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -190 L 176 -114.88 L 264 -86.74 L 352 -142.24 L 440 -77.12 L 528 -110.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -37.5 L 88 -190 L 176 -138.94 L 264 -95 L 352 -124.29 L 440 -58.12 L 528 -142.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -135 L 88 -38 L 176 -14.73 L 264 -24.78 L 352 -27.71 L 440 -103.94 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -15 L 88 -190 L 176 -177.24 L 264 -156.96 L 352 -176.91 L 440 -39.12 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L 88 -190 L 176 -177.24 L 264 -167.28 L 352 -160.07 L 440 -33.53 L 528 -31.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -56 L 88 -190 L 176 -114.88 L 264 -96.03 L 352 -103.97 L 440 -53.65 L 528 -126.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -114 L 176 -89.35 L 264 -26.85 L 352 -96.69 L 440 -145.29 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -54 L 88 -114 L 176 -64.81 L 264 -40.27 L 352 -73.36 L 440 -114 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -59 L 88 -114 L 176 -64.81 L 264 -40.27 L 352 -77.58 L 440 -97.24 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -135 L 88 -38 L 176 -25.53 L 264 -43.37 L 352 -29.56 L 440 -72.65 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -145 L 88 -114 L 176 -95.25 L 264 -40.27 L 352 -74.68 L 440 -100.59 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -88 L 88 -190 L 176 -138.45 L 264 -60.92 L 352 -112.15 L 440 -122.94 L 528 -174.17" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -54.5 L 88 -190 L 176 -94.26 L 264 -66.09 L 352 -93.15 L 440 -83.82 L 528 -126.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -74.5 L 88 -190 L 176 -94.26 L 264 -45.43 L 352 -96.06 L 440 -158.71 L 528 -142.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 88 -190 L 176 -94.26 L 264 -66.09 L 352 -129.83 L 440 -122.94 L 528 -110.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -15 L 88 -190 L 176 -138.45 L 264 -117.72 L 352 -150.73 L 440 -61.47 L 528 -31.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -89 L 88 -114 L 176 -51.55 L 264 -71.25 L 352 -58.06 L 440 -54.76 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L 88 -190 L 176 -138.45 L 264 -138.37 L 352 -108.93 L 440 -33.53 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -74 L 88 -38 L 176 -40.75 L 264 -40.27 L 352 -66.24 L 440 -107.29 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -15 L 88 -190 L 176 -138.45 L 264 -138.37 L 352 -153 L 440 -50.29 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 88 -38 L 176 -23.57 L 264 -36.14 L 352 -32.72 L 440 -99.47 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -95 L 88 -38 L 176 -23.57 L 264 -45.43 L 352 -27.6 L 440 -67.06 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -75 L 88 -38 L 176 -23.57 L 264 -29.95 L 352 -29.45 L 440 -83.82 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -14.24 L 264 -33.04 L 352 -36.94 L 440 -72.65 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -105 L 88 -38 L 176 -5.4 L 264 -24.78 L 352 -25.02 L 440 -128.53 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 88 -38 L 176 -25.53 L 264 -42.34 L 352 -72.78 L 440 -128.53 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -50 L 88 -38 L 176 -25.53 L 264 -43.37 L 352 -88.14 L 440 -155.35 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -70 L 88 -38 L 176 -25.53 L 264 -43.37 L 352 -71.62 L 440 -100.59 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 88 -38 L 176 -20.62 L 264 -42.34 L 352 -56.58 L 440 -106.18 L 528 -0" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -91 L 88 -38 L 176 -35.84 L 264 -25.82 L 352 -83.92 L 440 -187.76 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -95.5 L 88 -38 L 176 -35.84 L 264 -35.11 L 352 -86.03 L 440 -138.59 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -36 L 88 -114 L 176 -46.64 L 264 -89.84 L 352 -95.53 L 440 -87.18 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -82.5 L 88 -38 L 176 -26.51 L 264 -51.63 L 352 -36.94 L 440 -83.82 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -133.54 L 264 -117.72 L 352 -106.03 L 440 -0 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 88 -38 L 176 -8.84 L 264 -18.59 L 352 -14.51 L 440 -93.88 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -11.29 L 264 -24.78 L 352 -18.74 L 440 -139.71 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -143.36 L 264 -128.04 L 352 -161.18 L 440 -55.88 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -55 L 88 -114 L 176 -63.82 L 264 -50.6 L 352 -79.27 L 440 -95 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -65 L 88 -114 L 176 -63.82 L 264 -50.6 L 352 -65.07 L 440 -83.82 L 528 -0" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -70 L 88 -114 L 176 -63.82 L 264 -50.6 L 352 -68.82 L 440 -89.41 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -122.74 L 264 -107.39 L 352 -139.18 L 440 -72.65 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -122.74 L 264 -107.39 L 352 -131.73 L 440 -55.88 L 528 -15.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -182.64 L 264 -174.51 L 352 -143.13 L 440 -5.59 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 88 -190 L 176 -122.74 L 264 -107.39 L 352 -133.79 L 440 -61.47 L 528 -31.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -114 L 176 -77.08 L 264 -50.6 L 352 -115.32 L 440 -122.94 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -35 L 88 -190 L 176 -122.74 L 264 -107.39 L 352 -152.95 L 440 -72.65 L 528 -79.17" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -128.5 L 88 -38 L 176 -18.17 L 264 -17.55 L 352 -32.46 L 440 -77.12 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -145 L 88 -38 L 176 -18.17 L 264 -17.55 L 352 -27.71 L 440 -74.88 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -127.5 L 88 -38 L 176 -18.17 L 264 -24.78 L 352 -29.03 L 440 -77.12 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -126 L 88 -38 L 176 -18.17 L 264 -24.78 L 352 -31.67 L 440 -58.12 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -91 L 88 -38 L 176 -32.89 L 264 -39.24 L 352 -46.97 L 440 -86.06 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -105 L 88 -38 L 176 -32.89 L 264 -39.24 L 352 -41.43 L 440 -54.76 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -71 L 88 -38 L 176 -43.2 L 264 -60.92 L 352 -60.43 L 440 -97.24 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -122.74 L 264 -107.39 L 352 -130.73 L 440 -67.06 L 528 -31.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -35 L 88 -114 L 176 -77.08 L 264 -60.92 L 352 -97.06 L 440 -83.82 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -114 L 176 -77.08 L 264 -60.92 L 352 -106.24 L 440 -95 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -190 L 176 -122.74 L 264 -107.39 L 352 -96.9 L 440 -33.53 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -50 L 88 -114 L 176 -77.08 L 264 -50.6 L 352 -87.82 L 440 -89.41 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -114 L 176 -77.08 L 264 -60.92 L 352 -80.28 L 440 -95 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -65 L 88 -114 L 176 -77.08 L 264 -55.76 L 352 -86.19 L 440 -82.71 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -50 L 88 -114 L 176 -77.08 L 264 -55.76 L 352 -107.14 L 440 -108.41 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -122.74 L 264 -107.39 L 352 -123.5 L 440 -58.12 L 528 -95" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -57.5 L 88 -114 L 176 -77.08 L 264 -55.76 L 352 -96.58 L 440 -102.82 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -70 L 88 -38 L 176 -35.35 L 264 -33.04 L 352 -52.36 L 440 -117.35 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -163 L 264 -133.21 L 352 -151.16 L 440 -39.12 L 528 -15.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -163 L 264 -133.21 L 352 -146.99 L 440 -44.71 L 528 -31.67" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 88 -190 L 176 -190 L 264 -184.84 L 352 -149.1 L 440 -22.35 L 528 -0" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -35 L 88 -190 L 176 -163 L 264 -128.04 L 352 -161.92 L 440 -39.12 L 528 -79.17" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -50 L 88 -114 L 176 -89.35 L 264 -55.76 L 352 -88.77 L 440 -78.24 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -35 L 88 -190 L 176 -163 L 264 -138.37 L 352 -138.28 L 440 -34.65 L 528 -110.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -35 L 88 -190 L 176 -163 L 264 -190 L 352 -141.34 L 440 -16.76 L 528 -47.5" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -110 L 88 -38 L 176 -21.6 L 264 -40.27 L 352 -51.46 L 440 -91.65 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -62.5 L 88 -114 L 176 -80.03 L 264 -71.25 L 352 -86.82 L 440 -82.71 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -51 L 88 -114 L 176 -80.03 L 264 -60.92 L 352 -102.12 L 440 -125.18 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 88 -38 L 176 -40.75 L 264 -45.43 L 352 -59.9 L 440 -111.76 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -122.5 L 88 -38 L 176 -40.75 L 264 -45.43 L 352 -50.46 L 440 -58.12 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 88 -190 L 176 -163 L 264 -133.21 L 352 -186.83 L 440 -44.71 L 528 -15.83" fill="none" stroke="#ffa56426" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -77.5 L 88 -38 L 176 -40.75 L 264 -43.37 L 352 -60.17 L 440 -89.41 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -47.5 L 88 -114 L 176 -89.35 L 264 -66.09 L 352 -107.93 L 440 -91.65 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -13.75 L 264 -23.75 L 352 -31.09 L 440 -111.76 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 88 -38 L 176 -16.2 L 264 -38.21 L 352 -31.77 L 440 -81.59 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -135 L 88 -38 L 176 -5.4 L 264 -12.39 L 352 -11.88 L 440 -118.47 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 88 -38 L 176 -17.67 L 264 -50.6 L 352 -40.9 L 440 -106.18 L 528 -0" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -63 L 88 -38 L 176 -26.02 L 264 -71.25 L 352 -63.07 L 440 -86.06 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -75 L 88 -38 L 176 -26.02 L 264 -66.09 L 352 -55.94 L 440 -67.06 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 88 -38 L 176 -26.02 L 264 -71.25 L 352 -56.53 L 440 -61.47 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -105 L 88 -38 L 176 -14.24 L 264 -21.68 L 352 -20.32 L 440 -93.88 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -124 L 88 -38 L 176 -14.24 L 264 -21.68 L 352 -28.76 L 440 -111.76 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -19.64 L 264 -48.53 L 352 -41.75 L 440 -83.82 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -116.5 L 88 -38 L 176 -14.24 L 264 -21.68 L 352 -24.54 L 440 -109.53 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -55 L 88 -38 L 176 -14.24 L 264 -43.37 L 352 -35.84 L 440 -122.94 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60.5 L 88 -38 L 176 -32.4 L 264 -50.6 L 352 -48.29 L 440 -76 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -115 L 88 -38 L 176 -37.31 L 264 -51.63 L 352 -56.21 L 440 -65.94 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -110 L 88 -38 L 176 -1.47 L 264 -19.62 L 352 -9.13 L 440 -122.94 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -115 L 88 -38 L 176 -1.47 L 264 -19.62 L 352 -12.46 L 440 -145.29 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 88 -38 L 176 -14.24 L 264 -43.37 L 352 -26.39 L 440 -95 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -14.24 L 264 -29.95 L 352 -35.1 L 440 -114 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -145.5 L 88 -38 L 176 -10.31 L 264 -14.46 L 352 -19.42 L 440 -120.71 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -95 L 88 -38 L 176 -14.24 L 264 -29.95 L 352 -29.29 L 440 -93.88 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 88 -38 L 176 -14.24 L 264 -29.95 L 352 -30.14 L 440 -89.41 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -116 L 88 -38 L 176 -19.64 L 264 -29.95 L 352 -35.1 L 440 -80.47 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -117 L 88 -38 L 176 -19.64 L 264 -29.95 L 352 -39.58 L 440 -98.35 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -125 L 88 -38 L 176 -19.64 L 264 -24.78 L 352 -34.04 L 440 -99.47 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -75 L 88 -38 L 176 -22.09 L 264 -50.6 L 352 -35.78 L 440 -83.82 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -104 L 88 -38 L 176 -32.4 L 264 -45.43 L 352 -58.64 L 440 -83.82 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -75 L 88 -38 L 176 -22.09 L 264 -50.6 L 352 -40.74 L 440 -78.24 L 528 -0" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -75 L 88 -38 L 176 -32.4 L 264 -51.63 L 352 -58.16 L 440 -61.47 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 88 -38 L 176 -22.09 L 264 -50.6 L 352 -33.14 L 440 -67.06 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -92.5 L 88 -38 L 176 -32.4 L 264 -50.6 L 352 -50.67 L 440 -69.29 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -110 L 88 -38 L 176 -3.93 L 264 -6.2 L 352 -2.59 L 440 -95 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -82 L 88 -114 L 176 -49.1 L 264 -72.28 L 352 -68.61 L 440 -51.41 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -50 L 88 -114 L 176 -43.2 L 264 -64.02 L 352 -70.19 L 440 -83.82 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -55 L 88 -114 L 176 -43.2 L 264 -78.48 L 352 -63.7 L 440 -61.47 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150.5 L 88 -38 L 176 -5.4 L 264 -12.39 L 352 -8.18 L 440 -99.47 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -143.5 L 88 -38 L 176 -10.31 L 264 -16.52 L 352 -23.75 L 440 -103.94 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -70 L 88 -38 L 176 -25.53 L 264 -52.66 L 352 -47.82 L 440 -72.65 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -130 L 88 -38 L 176 -26.51 L 264 -43.37 L 352 -47.5 L 440 -79.35 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -104 L 88 -38 L 176 -10.31 L 264 -16.52 L 352 -12.93 L 440 -81.59 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -14.24 L 264 -0 L 352 -12.4 L 440 -139.71 L 528 -0" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -65 L 88 -38 L 176 -26.02 L 264 -30.98 L 352 -48.08 L 440 -111.76 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -172 L 88 -38 L 176 -10.8 L 264 -2.07 L 352 -38.79 L 440 -175.47 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 88 -38 L 176 -10.8 L 264 -25.82 L 352 -32.88 L 440 -95 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -5.4 L 264 -21.68 L 352 -19.16 L 440 -83.82 L 528 -63.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -107.5 L 88 -38 L 176 -14.24 L 264 -33.04 L 352 -31.14 L 440 -68.18 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 88 -38 L 176 -18.17 L 264 -28.91 L 352 -31.14 L 440 -69.29 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 88 -38 L 176 -14.24 L 264 -14.46 L 352 -12.35 L 440 -122.94 L 528 -15.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -175 L 88 -38 L 176 -14.24 L 264 -6.2 L 352 -27.97 L 440 -185.53 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -176.5 L 88 -38 L 176 -10.8 L 264 -2.07 L 352 -25.6 L 440 -153.12 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -170.5 L 88 -38 L 176 -10.8 L 264 -2.07 L 352 -20.32 L 440 -150.88 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 88 -38 L 176 -14.24 L 264 -33.04 L 352 -17.94 L 440 -72.65 L 528 -110.83" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -114.5 L 88 -38 L 176 -10.31 L 264 -25.82 L 352 -17.15 L 440 -67.06 L 528 -142.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -135 L 88 -38 L 176 -18.17 L 264 -28.91 L 352 -20.06 L 440 -81.59 L 528 -190" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 88 -38 L 176 -10.8 L 264 -24.78 L 352 -17.79 L 440 -67.06 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 88 -38 L 176 -10.8 L 264 -24.78 L 352 -17.79 L 440 -69.29 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -102.5 L 88 -38 L 176 -14.24 L 264 -25.82 L 352 -11.88 L 440 -46.94 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -162.5 L 88 -38 L 176 -14.73 L 264 -30.98 L 352 -28.71 L 440 -74.88 L 528 -158.33" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -112.5 L 88 -38 L 176 -10.31 L 264 -25.82 L 352 -20.58 L 440 -77.12 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85 L 88 -38 L 176 -14.24 L 264 -0 L 352 -18.47 L 440 -145.29 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -70 L 88 -38 L 176 -14.24 L 264 -8.26 L 352 -34.52 L 440 -173.24 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -50 L 88 -38 L 176 -26.02 L 264 -68.15 L 352 -66.92 L 440 -83.82 L 528 -47.5" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 88 -38 L 176 -26.02 L 264 -68.15 L 352 -70.35 L 440 -72.65 L 528 -31.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -65 L 88 -38 L 176 -26.02 L 264 -53.7 L 352 -70.99 L 440 -72.65 L 528 -79.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -55 L 88 -38 L 176 -30.44 L 264 -57.83 L 352 -81.81 L 440 -86.06 L 528 -95" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 88 -114 L 176 -46.64 L 264 -81.58 L 352 -81.28 L 440 -62.59 L 528 -126.67" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -108.5 L 88 -114 L 176 -37.8 L 264 -30.98 L 352 -82.33 L 440 -129.65 L 528 -174.17" fill="none" stroke="#60caff26" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 0 -190" fill="none" stroke="#94adbe" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">9</text>
<text x="0" y="-201.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">47</text>
<text x="0" y="-225.2" textLength="24.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">MPG</text>
<path d="M 88 -0 L 88 -190" fill="none" stroke="#94adbe" stroke-width="1" stroke-miterlimit="10"/>
<text x="88" y="20.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="88" y="-201.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="88" y="-225.2" textLength="16.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Cyl</text>
<path d="M 176 -0 L 176 -190" fill="none" stroke="#94adbe" stroke-width="1" stroke-miterlimit="10"/>
<text x="176" y="20.8" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">68</text>
<text x="176" y="-201.2" textLength="18.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">455</text>
<text x="176" y="-225.2" textLength="23.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Disp</text>
<path d="M 264 -0 L 264 -190" fill="none" stroke="#94adbe" stroke-width="1" stroke-miterlimit="10"/>
<text x="264" y="20.8" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">46</text>
<text x="264" y="-201.2" textLength="18.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">230</text>
<text x="264" y="-225.2" textLength="33.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Power</text>
<path d="M 352 -0 L 352 -190" fill="none" stroke="#94adbe" stroke-width="1" stroke-miterlimit="10"/>
<text x="352" y="20.8" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1600</text>
<text x="352" y="-201.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">5200</text>
<text x="352" y="-225.2" textLength="36.64" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Weight</text>
<path d="M 440 -0 L 440 -190" fill="none" stroke="#94adbe" stroke-width="1" stroke-miterlimit="10"/>
<text x="440" y="20.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="440" y="-201.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">25</text>
<text x="440" y="-225.2" textLength="28.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Accel</text>
<path d="M 528 -0 L 528 -190" fill="none" stroke="#94adbe" stroke-width="1" stroke-miterlimit="10"/>
<text x="528" y="20.8" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">70</text>
<text x="528" y="-201.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">82</text>
<text x="528" y="-225.2" textLength="22.61" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Year</text>
<text x="204" y="46.8" textLength="56.18" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffa564" text-anchor="middle">8 cylinders</text>
<text x="324" y="46.8" textLength="29.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#60caff" text-anchor="middle">Other</text>
</svg>
<!-- /fig -->

## 横放并反转耗时轴

三台设备的吞吐量从左向右增加，耗时从 100 毫秒减到零，得分从零增到 10。蓝线的耗时为 20 毫秒，在第二轴的八成处。交换两坐标后，文字仍保持水平。

```hxs
import("plot.hxs") as @plot;
draw rect([-92,-185],[345,45],fill="bg",stroke="none");
[[0,500],[100,0],[0,10]] as @domains;
each zip_strict(range(0,3),["Rows/s","Time (ms)","Score"],@domains) as [@i,@name,@d] {
    -80*@i as @y;
    draw line([0,@y],[310,@y],stroke="#667e92");
    draw text([-42,@y],@name,anchor="center",size=12);
    each [[0,first(@d)],[310,last(@d)]] as [@x,@v] {
        draw text([@x,@y+14],str(@v),anchor="center",size=11);
    }
}
each [[[150,20,7],"#60caff"],[[400,75,6],"#ffa564"],[[300,50,9],"#6cdab0"]] as [@row,@c] {
    map(@plot:coord:parallel(@row,@domains,80,310),([x,y])=>[@y,-@x]) as @p;
    draw line(@p,stroke=@c,width=2);
    each @p as @pt { draw circle(@pt,4,fill=@c,stroke="none"); }
}
```

<!-- fig parallel-transpose -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-92 -45 437 230" width="437" height="230">
<rect x="-92" y="-45" width="437" height="230" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 310 -0" fill="none" stroke="#667e92" stroke-width="1" stroke-miterlimit="10"/>
<text x="-42" y="4.8" textLength="38.34" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Rows/s</text>
<text x="0" y="-9.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="310" y="-9.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">500</text>
<path d="M 0 80 L 310 80" fill="none" stroke="#667e92" stroke-width="1" stroke-miterlimit="10"/>
<text x="-42" y="84.8" textLength="52.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Time (ms)</text>
<text x="0" y="70.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">100</text>
<text x="310" y="70.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 0 160 L 310 160" fill="none" stroke="#667e92" stroke-width="1" stroke-miterlimit="10"/>
<text x="-42" y="164.8" textLength="30.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Score</text>
<text x="0" y="150.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="310" y="150.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 93 -0 L 248 80 L 217 160" fill="none" stroke="#60caff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="93" cy="-0" r="4" fill="#60caff"/>
<circle cx="248" cy="80" r="4" fill="#60caff"/>
<circle cx="217" cy="160" r="4" fill="#60caff"/>
<path d="M 248 -0 L 77.5 80 L 186 160" fill="none" stroke="#ffa564" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="248" cy="-0" r="4" fill="#ffa564"/>
<circle cx="77.5" cy="80" r="4" fill="#ffa564"/>
<circle cx="186" cy="160" r="4" fill="#ffa564"/>
<path d="M 186 -0 L 155 80 L 279 160" fill="none" stroke="#6cdab0" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="186" cy="-0" r="4" fill="#6cdab0"/>
<circle cx="155" cy="80" r="4" fill="#6cdab0"/>
<circle cx="279" cy="160" r="4" fill="#6cdab0"/>
</svg>
<!-- /fig -->

## 缺测留在原轴

C 没有读数。用连续有效段分别连线，D 的 9 和 E 的 6 仍在第四、第五轴。孤立的观测也能单独画点。

```hxs
import("plot.hxs") as @plot;
draw rect([-28,-38],[368,164],fill="bg",stroke="none");
[3,7,null,9,6] as @row;
@plot:coord:parallel(@row,map(@row,v=>[0,10]),85,140) as @pts;
each zip_strict(range(0,5),["A","B","C","D","E"]) as [@i,@name] {
    draw line([85*@i,0],[85*@i,140],stroke="#456078");
    draw text([85*@i,-16],@name,anchor="center",size=12);
}
each @plot:data:runs(@pts,p=>is_null(@p)==false) as @run {
    each filter([@run],r=>count(@r)>1) as @part { draw line(@part,stroke="accent",width=2); }
    each @run as @p { draw circle(@p,4,fill="accent",stroke="none"); }
}
draw text([170,77],"NA",color="warm",anchor="center");
```

<!-- fig parallel-gap -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-28 -164 396 202" width="396" height="202">
<rect x="-28" y="-164" width="396" height="202" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -140" fill="none" stroke="#456078" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A</text>
<path d="M 85 -0 L 85 -140" fill="none" stroke="#456078" stroke-width="1" stroke-miterlimit="10"/>
<text x="85" y="20.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">B</text>
<path d="M 170 -0 L 170 -140" fill="none" stroke="#456078" stroke-width="1" stroke-miterlimit="10"/>
<text x="170" y="20.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">C</text>
<path d="M 255 -0 L 255 -140" fill="none" stroke="#456078" stroke-width="1" stroke-miterlimit="10"/>
<text x="255" y="20.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">D</text>
<path d="M 340 -0 L 340 -140" fill="none" stroke="#456078" stroke-width="1" stroke-miterlimit="10"/>
<text x="340" y="20.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">E</text>
<path d="M 0 -42 L 85 -98" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="0" cy="-42" r="4" fill="#73d9ff"/>
<circle cx="85" cy="-98" r="4" fill="#73d9ff"/>
<path d="M 255 -126 L 340 -84" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="255" cy="-126" r="4" fill="#73d9ff"/>
<circle cx="340" cy="-84" r="4" fill="#73d9ff"/>
<text x="170" y="-72.2" textLength="15.24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="middle">NA</text>
</svg>
<!-- /fig -->

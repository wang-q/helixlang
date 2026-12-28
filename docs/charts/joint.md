# 二维核密度与联合分布图

两图使用相同的 16 对模拟观测。[二维核密度](../spec/chart.md#分箱与核密度)保留横纵坐标的原始配对，边缘直方图分别计数。

## 在网格上估计联合密度

两轴带宽均为 0.65，网格间距为 0.25。每个方格以网格位置为中心，颜色越亮表示密度越高。白点是原始观测，两个亮区沿左下到右上的方向分开。

```hxs
import("plot.hxs") as @plot;
draw rect([-42,-35],[350,276],fill="bg",stroke="none");
[[1,1],[1.5,2],[2,1],[2,2],[2.5,1.5],[3,2],[3,3],[4,3],
 [5,4],[5,5],[5.5,4.5],[6,4],[6,5],[6.5,4.5],[7,4],[7,5]] as @pts;
map(@pts,p=>first(@p)) as @xs;
map(@pts,p=>last(@p)) as @ys;
each range(0,9) as @x {
    draw text([40*@x,-15],str(@x),size=11,anchor="center");
}
each range(0,7) as @y {
    draw text([-12,40*@y],str(@y),size=11,anchor="east");
}

map(range(0,33),i=>@i/4) as @gx;
map(range(0,25),i=>@i/4) as @gy;
@plot:stat:kde2d(@xs,@ys,@gx,@gy,0.65,0.65) as @z;
max(map(@z,row=>max(@row))) as @peak;
each zip_strict(@gy,@z) as [@y,@row] {
    each zip_strict(@gx,@row) as [@x,@d] {
        draw rect([40*@x-5,40*@y-5],[40*@x+5,40*@y+5],
            fill=mix("#13233d","#4fd6ae",@d/@peak),stroke="none");
    }
}
each @pts as [@x,@y] {
    draw circle([40*@x,40*@y],3,fill="text",stroke="bg");
}
```

<!-- fig joint-density -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-42 -276 392 311" width="392" height="311">
<rect x="-42" y="-276" width="392" height="311" rx="0" fill="#04060a"/>
<text x="0" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="40" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="80" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="120" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="160" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="200" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="240" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="280" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">7</text>
<text x="320" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="-12" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<text x="-12" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<text x="-12" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<text x="-12" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3</text>
<text x="-12" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<text x="-12" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">5</text>
<text x="-12" y="-235.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<rect x="-5" y="-5" width="10" height="10" rx="0" fill="#152740"/>
<rect x="5" y="-5" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="15" y="-5" width="10" height="10" rx="0" fill="#172f44"/>
<rect x="25" y="-5" width="10" height="10" rx="0" fill="#183347"/>
<rect x="35" y="-5" width="10" height="10" rx="0" fill="#193649"/>
<rect x="45" y="-5" width="10" height="10" rx="0" fill="#1a384b"/>
<rect x="55" y="-5" width="10" height="10" rx="0" fill="#1b3a4b"/>
<rect x="65" y="-5" width="10" height="10" rx="0" fill="#1b3a4b"/>
<rect x="75" y="-5" width="10" height="10" rx="0" fill="#1a394b"/>
<rect x="85" y="-5" width="10" height="10" rx="0" fill="#193649"/>
<rect x="95" y="-5" width="10" height="10" rx="0" fill="#183247"/>
<rect x="105" y="-5" width="10" height="10" rx="0" fill="#172e44"/>
<rect x="115" y="-5" width="10" height="10" rx="0" fill="#152a42"/>
<rect x="125" y="-5" width="10" height="10" rx="0" fill="#142740"/>
<rect x="135" y="-5" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="145" y="-5" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="155" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="165" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="175" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="185" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="195" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="205" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="215" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="225" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="235" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="245" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="255" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="265" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="275" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="285" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="295" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="305" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="315" y="-5" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="-5" y="-15" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="5" y="-15" width="10" height="10" rx="0" fill="#173045"/>
<rect x="15" y="-15" width="10" height="10" rx="0" fill="#1a3749"/>
<rect x="25" y="-15" width="10" height="10" rx="0" fill="#1c3e4e"/>
<rect x="35" y="-15" width="10" height="10" rx="0" fill="#1e4452"/>
<rect x="45" y="-15" width="10" height="10" rx="0" fill="#1f4854"/>
<rect x="55" y="-15" width="10" height="10" rx="0" fill="#204b56"/>
<rect x="65" y="-15" width="10" height="10" rx="0" fill="#214b56"/>
<rect x="75" y="-15" width="10" height="10" rx="0" fill="#204a56"/>
<rect x="85" y="-15" width="10" height="10" rx="0" fill="#1f4653"/>
<rect x="95" y="-15" width="10" height="10" rx="0" fill="#1d404f"/>
<rect x="105" y="-15" width="10" height="10" rx="0" fill="#1a384b"/>
<rect x="115" y="-15" width="10" height="10" rx="0" fill="#183246"/>
<rect x="125" y="-15" width="10" height="10" rx="0" fill="#162c43"/>
<rect x="135" y="-15" width="10" height="10" rx="0" fill="#152840"/>
<rect x="145" y="-15" width="10" height="10" rx="0" fill="#14253f"/>
<rect x="155" y="-15" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="165" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="175" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="185" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="195" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="205" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="215" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="225" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="235" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="245" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="255" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="265" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="275" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="285" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="295" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="305" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="315" y="-15" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="-5" y="-25" width="10" height="10" rx="0" fill="#172e44"/>
<rect x="5" y="-25" width="10" height="10" rx="0" fill="#193649"/>
<rect x="15" y="-25" width="10" height="10" rx="0" fill="#1d404f"/>
<rect x="25" y="-25" width="10" height="10" rx="0" fill="#204b56"/>
<rect x="35" y="-25" width="10" height="10" rx="0" fill="#23545c"/>
<rect x="45" y="-25" width="10" height="10" rx="0" fill="#265b61"/>
<rect x="55" y="-25" width="10" height="10" rx="0" fill="#276064"/>
<rect x="65" y="-25" width="10" height="10" rx="0" fill="#286265"/>
<rect x="75" y="-25" width="10" height="10" rx="0" fill="#286164"/>
<rect x="85" y="-25" width="10" height="10" rx="0" fill="#265c61"/>
<rect x="95" y="-25" width="10" height="10" rx="0" fill="#23535b"/>
<rect x="105" y="-25" width="10" height="10" rx="0" fill="#1f4854"/>
<rect x="115" y="-25" width="10" height="10" rx="0" fill="#1c3d4d"/>
<rect x="125" y="-25" width="10" height="10" rx="0" fill="#183347"/>
<rect x="135" y="-25" width="10" height="10" rx="0" fill="#162c43"/>
<rect x="145" y="-25" width="10" height="10" rx="0" fill="#152840"/>
<rect x="155" y="-25" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="165" y="-25" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="175" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="185" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="195" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="205" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="215" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="225" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="235" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="245" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="255" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="265" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="275" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="285" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="295" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="305" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="315" y="-25" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="-5" y="-35" width="10" height="10" rx="0" fill="#183146"/>
<rect x="5" y="-35" width="10" height="10" rx="0" fill="#1b3c4c"/>
<rect x="15" y="-35" width="10" height="10" rx="0" fill="#204955"/>
<rect x="25" y="-35" width="10" height="10" rx="0" fill="#24575e"/>
<rect x="35" y="-35" width="10" height="10" rx="0" fill="#296466"/>
<rect x="45" y="-35" width="10" height="10" rx="0" fill="#2c6f6d"/>
<rect x="55" y="-35" width="10" height="10" rx="0" fill="#2f7772"/>
<rect x="65" y="-35" width="10" height="10" rx="0" fill="#317b75"/>
<rect x="75" y="-35" width="10" height="10" rx="0" fill="#317b75"/>
<rect x="85" y="-35" width="10" height="10" rx="0" fill="#2f7671"/>
<rect x="95" y="-35" width="10" height="10" rx="0" fill="#2b6b6a"/>
<rect x="105" y="-35" width="10" height="10" rx="0" fill="#265c61"/>
<rect x="115" y="-35" width="10" height="10" rx="0" fill="#214c57"/>
<rect x="125" y="-35" width="10" height="10" rx="0" fill="#1c3e4e"/>
<rect x="135" y="-35" width="10" height="10" rx="0" fill="#183347"/>
<rect x="145" y="-35" width="10" height="10" rx="0" fill="#162c43"/>
<rect x="155" y="-35" width="10" height="10" rx="0" fill="#142740"/>
<rect x="165" y="-35" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="175" y="-35" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="185" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="195" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="205" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="215" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="225" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="235" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="245" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="255" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="265" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="275" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="285" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="295" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="305" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="315" y="-35" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="-5" y="-45" width="10" height="10" rx="0" fill="#183347"/>
<rect x="5" y="-45" width="10" height="10" rx="0" fill="#1c3f4e"/>
<rect x="15" y="-45" width="10" height="10" rx="0" fill="#214e58"/>
<rect x="25" y="-45" width="10" height="10" rx="0" fill="#275f63"/>
<rect x="35" y="-45" width="10" height="10" rx="0" fill="#2d706e"/>
<rect x="45" y="-45" width="10" height="10" rx="0" fill="#328077"/>
<rect x="55" y="-45" width="10" height="10" rx="0" fill="#368c7f"/>
<rect x="65" y="-45" width="10" height="10" rx="0" fill="#399484"/>
<rect x="75" y="-45" width="10" height="10" rx="0" fill="#399685"/>
<rect x="85" y="-45" width="10" height="10" rx="0" fill="#389182"/>
<rect x="95" y="-45" width="10" height="10" rx="0" fill="#34847a"/>
<rect x="105" y="-45" width="10" height="10" rx="0" fill="#2e736f"/>
<rect x="115" y="-45" width="10" height="10" rx="0" fill="#275f63"/>
<rect x="125" y="-45" width="10" height="10" rx="0" fill="#214c57"/>
<rect x="135" y="-45" width="10" height="10" rx="0" fill="#1c3d4d"/>
<rect x="145" y="-45" width="10" height="10" rx="0" fill="#183246"/>
<rect x="155" y="-45" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="165" y="-45" width="10" height="10" rx="0" fill="#14273f"/>
<rect x="175" y="-45" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="185" y="-45" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="195" y="-45" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="205" y="-45" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="215" y="-45" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="225" y="-45" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="235" y="-45" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="245" y="-45" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="255" y="-45" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="265" y="-45" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="275" y="-45" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="285" y="-45" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="295" y="-45" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="305" y="-45" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="315" y="-45" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="-5" y="-55" width="10" height="10" rx="0" fill="#183247"/>
<rect x="5" y="-55" width="10" height="10" rx="0" fill="#1c3f4e"/>
<rect x="15" y="-55" width="10" height="10" rx="0" fill="#224f59"/>
<rect x="25" y="-55" width="10" height="10" rx="0" fill="#286365"/>
<rect x="35" y="-55" width="10" height="10" rx="0" fill="#2f7772"/>
<rect x="45" y="-55" width="10" height="10" rx="0" fill="#368a7e"/>
<rect x="55" y="-55" width="10" height="10" rx="0" fill="#3b9b89"/>
<rect x="65" y="-55" width="10" height="10" rx="0" fill="#3fa790"/>
<rect x="75" y="-55" width="10" height="10" rx="0" fill="#41ac93"/>
<rect x="85" y="-55" width="10" height="10" rx="0" fill="#40a891"/>
<rect x="95" y="-55" width="10" height="10" rx="0" fill="#3c9c89"/>
<rect x="105" y="-55" width="10" height="10" rx="0" fill="#35897d"/>
<rect x="115" y="-55" width="10" height="10" rx="0" fill="#2e726f"/>
<rect x="125" y="-55" width="10" height="10" rx="0" fill="#265c61"/>
<rect x="135" y="-55" width="10" height="10" rx="0" fill="#204855"/>
<rect x="145" y="-55" width="10" height="10" rx="0" fill="#1b3a4b"/>
<rect x="155" y="-55" width="10" height="10" rx="0" fill="#172f45"/>
<rect x="165" y="-55" width="10" height="10" rx="0" fill="#152941"/>
<rect x="175" y="-55" width="10" height="10" rx="0" fill="#14263f"/>
<rect x="185" y="-55" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="195" y="-55" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="205" y="-55" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="215" y="-55" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="225" y="-55" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="235" y="-55" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="245" y="-55" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="255" y="-55" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="265" y="-55" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="275" y="-55" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="285" y="-55" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="295" y="-55" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="305" y="-55" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="315" y="-55" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="-5" y="-65" width="10" height="10" rx="0" fill="#183146"/>
<rect x="5" y="-65" width="10" height="10" rx="0" fill="#1b3c4d"/>
<rect x="15" y="-65" width="10" height="10" rx="0" fill="#214c57"/>
<rect x="25" y="-65" width="10" height="10" rx="0" fill="#286164"/>
<rect x="35" y="-65" width="10" height="10" rx="0" fill="#2f7772"/>
<rect x="45" y="-65" width="10" height="10" rx="0" fill="#378e81"/>
<rect x="55" y="-65" width="10" height="10" rx="0" fill="#3ea28d"/>
<rect x="65" y="-65" width="10" height="10" rx="0" fill="#43b297"/>
<rect x="75" y="-65" width="10" height="10" rx="0" fill="#45b99c"/>
<rect x="85" y="-65" width="10" height="10" rx="0" fill="#45b89b"/>
<rect x="95" y="-65" width="10" height="10" rx="0" fill="#41ad94"/>
<rect x="105" y="-65" width="10" height="10" rx="0" fill="#3b9b88"/>
<rect x="115" y="-65" width="10" height="10" rx="0" fill="#33837a"/>
<rect x="125" y="-65" width="10" height="10" rx="0" fill="#2b6b6a"/>
<rect x="135" y="-65" width="10" height="10" rx="0" fill="#24545c"/>
<rect x="145" y="-65" width="10" height="10" rx="0" fill="#1e4251"/>
<rect x="155" y="-65" width="10" height="10" rx="0" fill="#193649"/>
<rect x="165" y="-65" width="10" height="10" rx="0" fill="#162d44"/>
<rect x="175" y="-65" width="10" height="10" rx="0" fill="#152840"/>
<rect x="185" y="-65" width="10" height="10" rx="0" fill="#14263f"/>
<rect x="195" y="-65" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="205" y="-65" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="215" y="-65" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="225" y="-65" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="235" y="-65" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="245" y="-65" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="255" y="-65" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="265" y="-65" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="275" y="-65" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="285" y="-65" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="295" y="-65" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="305" y="-65" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="315" y="-65" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="-5" y="-75" width="10" height="10" rx="0" fill="#172e44"/>
<rect x="5" y="-75" width="10" height="10" rx="0" fill="#1a384a"/>
<rect x="15" y="-75" width="10" height="10" rx="0" fill="#1f4754"/>
<rect x="25" y="-75" width="10" height="10" rx="0" fill="#265b60"/>
<rect x="35" y="-75" width="10" height="10" rx="0" fill="#2e726f"/>
<rect x="45" y="-75" width="10" height="10" rx="0" fill="#368b7f"/>
<rect x="55" y="-75" width="10" height="10" rx="0" fill="#3da18d"/>
<rect x="65" y="-75" width="10" height="10" rx="0" fill="#43b298"/>
<rect x="75" y="-75" width="10" height="10" rx="0" fill="#46bc9d"/>
<rect x="85" y="-75" width="10" height="10" rx="0" fill="#46bc9e"/>
<rect x="95" y="-75" width="10" height="10" rx="0" fill="#43b498"/>
<rect x="105" y="-75" width="10" height="10" rx="0" fill="#3ea48e"/>
<rect x="115" y="-75" width="10" height="10" rx="0" fill="#378f81"/>
<rect x="125" y="-75" width="10" height="10" rx="0" fill="#2f7772"/>
<rect x="135" y="-75" width="10" height="10" rx="0" fill="#276063"/>
<rect x="145" y="-75" width="10" height="10" rx="0" fill="#214c57"/>
<rect x="155" y="-75" width="10" height="10" rx="0" fill="#1c3d4e"/>
<rect x="165" y="-75" width="10" height="10" rx="0" fill="#183347"/>
<rect x="175" y="-75" width="10" height="10" rx="0" fill="#162c43"/>
<rect x="185" y="-75" width="10" height="10" rx="0" fill="#152840"/>
<rect x="195" y="-75" width="10" height="10" rx="0" fill="#14263f"/>
<rect x="205" y="-75" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="215" y="-75" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="225" y="-75" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="235" y="-75" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="245" y="-75" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="255" y="-75" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="265" y="-75" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="275" y="-75" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="285" y="-75" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="295" y="-75" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="305" y="-75" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="315" y="-75" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="-5" y="-85" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="5" y="-85" width="10" height="10" rx="0" fill="#183347"/>
<rect x="15" y="-85" width="10" height="10" rx="0" fill="#1d404f"/>
<rect x="25" y="-85" width="10" height="10" rx="0" fill="#23525b"/>
<rect x="35" y="-85" width="10" height="10" rx="0" fill="#2a6969"/>
<rect x="45" y="-85" width="10" height="10" rx="0" fill="#328178"/>
<rect x="55" y="-85" width="10" height="10" rx="0" fill="#3a9786"/>
<rect x="65" y="-85" width="10" height="10" rx="0" fill="#40a891"/>
<rect x="75" y="-85" width="10" height="10" rx="0" fill="#43b297"/>
<rect x="85" y="-85" width="10" height="10" rx="0" fill="#44b498"/>
<rect x="95" y="-85" width="10" height="10" rx="0" fill="#42af95"/>
<rect x="105" y="-85" width="10" height="10" rx="0" fill="#3ea38e"/>
<rect x="115" y="-85" width="10" height="10" rx="0" fill="#389384"/>
<rect x="125" y="-85" width="10" height="10" rx="0" fill="#327e77"/>
<rect x="135" y="-85" width="10" height="10" rx="0" fill="#2b6969"/>
<rect x="145" y="-85" width="10" height="10" rx="0" fill="#24565d"/>
<rect x="155" y="-85" width="10" height="10" rx="0" fill="#1f4753"/>
<rect x="165" y="-85" width="10" height="10" rx="0" fill="#1b3b4c"/>
<rect x="175" y="-85" width="10" height="10" rx="0" fill="#183247"/>
<rect x="185" y="-85" width="10" height="10" rx="0" fill="#162c43"/>
<rect x="195" y="-85" width="10" height="10" rx="0" fill="#152840"/>
<rect x="205" y="-85" width="10" height="10" rx="0" fill="#14263f"/>
<rect x="215" y="-85" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="225" y="-85" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="235" y="-85" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="245" y="-85" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="255" y="-85" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="265" y="-85" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="275" y="-85" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="285" y="-85" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="295" y="-85" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="305" y="-85" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="315" y="-85" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="-5" y="-95" width="10" height="10" rx="0" fill="#152941"/>
<rect x="5" y="-95" width="10" height="10" rx="0" fill="#172f44"/>
<rect x="15" y="-95" width="10" height="10" rx="0" fill="#1a394b"/>
<rect x="25" y="-95" width="10" height="10" rx="0" fill="#204855"/>
<rect x="35" y="-95" width="10" height="10" rx="0" fill="#265c61"/>
<rect x="45" y="-95" width="10" height="10" rx="0" fill="#2d716e"/>
<rect x="55" y="-95" width="10" height="10" rx="0" fill="#34847a"/>
<rect x="65" y="-95" width="10" height="10" rx="0" fill="#399484"/>
<rect x="75" y="-95" width="10" height="10" rx="0" fill="#3c9d8a"/>
<rect x="85" y="-95" width="10" height="10" rx="0" fill="#3da18d"/>
<rect x="95" y="-95" width="10" height="10" rx="0" fill="#3da18c"/>
<rect x="105" y="-95" width="10" height="10" rx="0" fill="#3b9b89"/>
<rect x="115" y="-95" width="10" height="10" rx="0" fill="#389182"/>
<rect x="125" y="-95" width="10" height="10" rx="0" fill="#338279"/>
<rect x="135" y="-95" width="10" height="10" rx="0" fill="#2d716e"/>
<rect x="145" y="-95" width="10" height="10" rx="0" fill="#286064"/>
<rect x="155" y="-95" width="10" height="10" rx="0" fill="#23525a"/>
<rect x="165" y="-95" width="10" height="10" rx="0" fill="#1e4552"/>
<rect x="175" y="-95" width="10" height="10" rx="0" fill="#1b3b4c"/>
<rect x="185" y="-95" width="10" height="10" rx="0" fill="#183247"/>
<rect x="195" y="-95" width="10" height="10" rx="0" fill="#162d43"/>
<rect x="205" y="-95" width="10" height="10" rx="0" fill="#152941"/>
<rect x="215" y="-95" width="10" height="10" rx="0" fill="#14273f"/>
<rect x="225" y="-95" width="10" height="10" rx="0" fill="#14263f"/>
<rect x="235" y="-95" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="245" y="-95" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="255" y="-95" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="265" y="-95" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="275" y="-95" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="285" y="-95" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="295" y="-95" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="305" y="-95" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="315" y="-95" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="-5" y="-105" width="10" height="10" rx="0" fill="#14273f"/>
<rect x="5" y="-105" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="15" y="-105" width="10" height="10" rx="0" fill="#183347"/>
<rect x="25" y="-105" width="10" height="10" rx="0" fill="#1c3e4e"/>
<rect x="35" y="-105" width="10" height="10" rx="0" fill="#214d57"/>
<rect x="45" y="-105" width="10" height="10" rx="0" fill="#265d62"/>
<rect x="55" y="-105" width="10" height="10" rx="0" fill="#2c6d6b"/>
<rect x="65" y="-105" width="10" height="10" rx="0" fill="#307974"/>
<rect x="75" y="-105" width="10" height="10" rx="0" fill="#338379"/>
<rect x="85" y="-105" width="10" height="10" rx="0" fill="#35897d"/>
<rect x="95" y="-105" width="10" height="10" rx="0" fill="#378d80"/>
<rect x="105" y="-105" width="10" height="10" rx="0" fill="#378e80"/>
<rect x="115" y="-105" width="10" height="10" rx="0" fill="#368a7e"/>
<rect x="125" y="-105" width="10" height="10" rx="0" fill="#338279"/>
<rect x="135" y="-105" width="10" height="10" rx="0" fill="#2f7772"/>
<rect x="145" y="-105" width="10" height="10" rx="0" fill="#2b6a6a"/>
<rect x="155" y="-105" width="10" height="10" rx="0" fill="#265d61"/>
<rect x="165" y="-105" width="10" height="10" rx="0" fill="#225059"/>
<rect x="175" y="-105" width="10" height="10" rx="0" fill="#1e4452"/>
<rect x="185" y="-105" width="10" height="10" rx="0" fill="#1b3a4c"/>
<rect x="195" y="-105" width="10" height="10" rx="0" fill="#183347"/>
<rect x="205" y="-105" width="10" height="10" rx="0" fill="#172e44"/>
<rect x="215" y="-105" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="225" y="-105" width="10" height="10" rx="0" fill="#152a41"/>
<rect x="235" y="-105" width="10" height="10" rx="0" fill="#152941"/>
<rect x="245" y="-105" width="10" height="10" rx="0" fill="#152941"/>
<rect x="255" y="-105" width="10" height="10" rx="0" fill="#152941"/>
<rect x="265" y="-105" width="10" height="10" rx="0" fill="#152840"/>
<rect x="275" y="-105" width="10" height="10" rx="0" fill="#152840"/>
<rect x="285" y="-105" width="10" height="10" rx="0" fill="#14273f"/>
<rect x="295" y="-105" width="10" height="10" rx="0" fill="#14263f"/>
<rect x="305" y="-105" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="315" y="-105" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="-5" y="-115" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="5" y="-115" width="10" height="10" rx="0" fill="#152840"/>
<rect x="15" y="-115" width="10" height="10" rx="0" fill="#162d43"/>
<rect x="25" y="-115" width="10" height="10" rx="0" fill="#193548"/>
<rect x="35" y="-115" width="10" height="10" rx="0" fill="#1c3f4e"/>
<rect x="45" y="-115" width="10" height="10" rx="0" fill="#204a56"/>
<rect x="55" y="-115" width="10" height="10" rx="0" fill="#24555d"/>
<rect x="65" y="-115" width="10" height="10" rx="0" fill="#275f63"/>
<rect x="75" y="-115" width="10" height="10" rx="0" fill="#2a6869"/>
<rect x="85" y="-115" width="10" height="10" rx="0" fill="#2d706e"/>
<rect x="95" y="-115" width="10" height="10" rx="0" fill="#307873"/>
<rect x="105" y="-115" width="10" height="10" rx="0" fill="#327f77"/>
<rect x="115" y="-115" width="10" height="10" rx="0" fill="#338179"/>
<rect x="125" y="-115" width="10" height="10" rx="0" fill="#327f77"/>
<rect x="135" y="-115" width="10" height="10" rx="0" fill="#307973"/>
<rect x="145" y="-115" width="10" height="10" rx="0" fill="#2d706e"/>
<rect x="155" y="-115" width="10" height="10" rx="0" fill="#296567"/>
<rect x="165" y="-115" width="10" height="10" rx="0" fill="#255a5f"/>
<rect x="175" y="-115" width="10" height="10" rx="0" fill="#214e58"/>
<rect x="185" y="-115" width="10" height="10" rx="0" fill="#1e4351"/>
<rect x="195" y="-115" width="10" height="10" rx="0" fill="#1b3b4c"/>
<rect x="205" y="-115" width="10" height="10" rx="0" fill="#193649"/>
<rect x="215" y="-115" width="10" height="10" rx="0" fill="#183347"/>
<rect x="225" y="-115" width="10" height="10" rx="0" fill="#183246"/>
<rect x="235" y="-115" width="10" height="10" rx="0" fill="#183146"/>
<rect x="245" y="-115" width="10" height="10" rx="0" fill="#183146"/>
<rect x="255" y="-115" width="10" height="10" rx="0" fill="#173045"/>
<rect x="265" y="-115" width="10" height="10" rx="0" fill="#172f45"/>
<rect x="275" y="-115" width="10" height="10" rx="0" fill="#172e44"/>
<rect x="285" y="-115" width="10" height="10" rx="0" fill="#162c42"/>
<rect x="295" y="-115" width="10" height="10" rx="0" fill="#152941"/>
<rect x="305" y="-115" width="10" height="10" rx="0" fill="#142740"/>
<rect x="315" y="-115" width="10" height="10" rx="0" fill="#14253f"/>
<rect x="-5" y="-125" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="5" y="-125" width="10" height="10" rx="0" fill="#14263f"/>
<rect x="15" y="-125" width="10" height="10" rx="0" fill="#152941"/>
<rect x="25" y="-125" width="10" height="10" rx="0" fill="#162d43"/>
<rect x="35" y="-125" width="10" height="10" rx="0" fill="#183347"/>
<rect x="45" y="-125" width="10" height="10" rx="0" fill="#1b3a4c"/>
<rect x="55" y="-125" width="10" height="10" rx="0" fill="#1d4150"/>
<rect x="65" y="-125" width="10" height="10" rx="0" fill="#204955"/>
<rect x="75" y="-125" width="10" height="10" rx="0" fill="#23515a"/>
<rect x="85" y="-125" width="10" height="10" rx="0" fill="#265b60"/>
<rect x="95" y="-125" width="10" height="10" rx="0" fill="#296567"/>
<rect x="105" y="-125" width="10" height="10" rx="0" fill="#2c6f6d"/>
<rect x="115" y="-125" width="10" height="10" rx="0" fill="#2f7571"/>
<rect x="125" y="-125" width="10" height="10" rx="0" fill="#2f7772"/>
<rect x="135" y="-125" width="10" height="10" rx="0" fill="#2f7571"/>
<rect x="145" y="-125" width="10" height="10" rx="0" fill="#2d706e"/>
<rect x="155" y="-125" width="10" height="10" rx="0" fill="#2a6969"/>
<rect x="165" y="-125" width="10" height="10" rx="0" fill="#276063"/>
<rect x="175" y="-125" width="10" height="10" rx="0" fill="#24565d"/>
<rect x="185" y="-125" width="10" height="10" rx="0" fill="#214e58"/>
<rect x="195" y="-125" width="10" height="10" rx="0" fill="#1f4754"/>
<rect x="205" y="-125" width="10" height="10" rx="0" fill="#1e4351"/>
<rect x="215" y="-125" width="10" height="10" rx="0" fill="#1d4150"/>
<rect x="225" y="-125" width="10" height="10" rx="0" fill="#1d404f"/>
<rect x="235" y="-125" width="10" height="10" rx="0" fill="#1d404f"/>
<rect x="245" y="-125" width="10" height="10" rx="0" fill="#1c3f4f"/>
<rect x="255" y="-125" width="10" height="10" rx="0" fill="#1c3e4e"/>
<rect x="265" y="-125" width="10" height="10" rx="0" fill="#1b3c4d"/>
<rect x="275" y="-125" width="10" height="10" rx="0" fill="#1a394b"/>
<rect x="285" y="-125" width="10" height="10" rx="0" fill="#193548"/>
<rect x="295" y="-125" width="10" height="10" rx="0" fill="#173045"/>
<rect x="305" y="-125" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="315" y="-125" width="10" height="10" rx="0" fill="#152840"/>
<rect x="-5" y="-135" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="5" y="-135" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="15" y="-135" width="10" height="10" rx="0" fill="#14263f"/>
<rect x="25" y="-135" width="10" height="10" rx="0" fill="#152840"/>
<rect x="35" y="-135" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="45" y="-135" width="10" height="10" rx="0" fill="#172f45"/>
<rect x="55" y="-135" width="10" height="10" rx="0" fill="#193448"/>
<rect x="65" y="-135" width="10" height="10" rx="0" fill="#1a394b"/>
<rect x="75" y="-135" width="10" height="10" rx="0" fill="#1d4050"/>
<rect x="85" y="-135" width="10" height="10" rx="0" fill="#204a55"/>
<rect x="95" y="-135" width="10" height="10" rx="0" fill="#23545c"/>
<rect x="105" y="-135" width="10" height="10" rx="0" fill="#275e62"/>
<rect x="115" y="-135" width="10" height="10" rx="0" fill="#296667"/>
<rect x="125" y="-135" width="10" height="10" rx="0" fill="#2b6a6a"/>
<rect x="135" y="-135" width="10" height="10" rx="0" fill="#2b6b6a"/>
<rect x="145" y="-135" width="10" height="10" rx="0" fill="#2a6969"/>
<rect x="155" y="-135" width="10" height="10" rx="0" fill="#296667"/>
<rect x="165" y="-135" width="10" height="10" rx="0" fill="#286164"/>
<rect x="175" y="-135" width="10" height="10" rx="0" fill="#265d62"/>
<rect x="185" y="-135" width="10" height="10" rx="0" fill="#25595f"/>
<rect x="195" y="-135" width="10" height="10" rx="0" fill="#24575e"/>
<rect x="205" y="-135" width="10" height="10" rx="0" fill="#24565d"/>
<rect x="215" y="-135" width="10" height="10" rx="0" fill="#24565d"/>
<rect x="225" y="-135" width="10" height="10" rx="0" fill="#24565d"/>
<rect x="235" y="-135" width="10" height="10" rx="0" fill="#24565d"/>
<rect x="245" y="-135" width="10" height="10" rx="0" fill="#24555d"/>
<rect x="255" y="-135" width="10" height="10" rx="0" fill="#23535b"/>
<rect x="265" y="-135" width="10" height="10" rx="0" fill="#224f59"/>
<rect x="275" y="-135" width="10" height="10" rx="0" fill="#204a55"/>
<rect x="285" y="-135" width="10" height="10" rx="0" fill="#1d4251"/>
<rect x="295" y="-135" width="10" height="10" rx="0" fill="#1b3a4b"/>
<rect x="305" y="-135" width="10" height="10" rx="0" fill="#183246"/>
<rect x="315" y="-135" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="-5" y="-145" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="5" y="-145" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="15" y="-145" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="25" y="-145" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="35" y="-145" width="10" height="10" rx="0" fill="#14273f"/>
<rect x="45" y="-145" width="10" height="10" rx="0" fill="#152941"/>
<rect x="55" y="-145" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="65" y="-145" width="10" height="10" rx="0" fill="#172f45"/>
<rect x="75" y="-145" width="10" height="10" rx="0" fill="#193548"/>
<rect x="85" y="-145" width="10" height="10" rx="0" fill="#1b3c4d"/>
<rect x="95" y="-145" width="10" height="10" rx="0" fill="#1e4553"/>
<rect x="105" y="-145" width="10" height="10" rx="0" fill="#214e58"/>
<rect x="115" y="-145" width="10" height="10" rx="0" fill="#24555c"/>
<rect x="125" y="-145" width="10" height="10" rx="0" fill="#25595f"/>
<rect x="135" y="-145" width="10" height="10" rx="0" fill="#265b61"/>
<rect x="145" y="-145" width="10" height="10" rx="0" fill="#265d61"/>
<rect x="155" y="-145" width="10" height="10" rx="0" fill="#275e62"/>
<rect x="165" y="-145" width="10" height="10" rx="0" fill="#275f63"/>
<rect x="175" y="-145" width="10" height="10" rx="0" fill="#286265"/>
<rect x="185" y="-145" width="10" height="10" rx="0" fill="#296667"/>
<rect x="195" y="-145" width="10" height="10" rx="0" fill="#2b6b6a"/>
<rect x="205" y="-145" width="10" height="10" rx="0" fill="#2c6f6d"/>
<rect x="215" y="-145" width="10" height="10" rx="0" fill="#2e726f"/>
<rect x="225" y="-145" width="10" height="10" rx="0" fill="#2e7470"/>
<rect x="235" y="-145" width="10" height="10" rx="0" fill="#2e7571"/>
<rect x="245" y="-145" width="10" height="10" rx="0" fill="#2e7370"/>
<rect x="255" y="-145" width="10" height="10" rx="0" fill="#2d706d"/>
<rect x="265" y="-145" width="10" height="10" rx="0" fill="#2b6969"/>
<rect x="275" y="-145" width="10" height="10" rx="0" fill="#276063"/>
<rect x="285" y="-145" width="10" height="10" rx="0" fill="#23535c"/>
<rect x="295" y="-145" width="10" height="10" rx="0" fill="#1f4653"/>
<rect x="305" y="-145" width="10" height="10" rx="0" fill="#1b3a4b"/>
<rect x="315" y="-145" width="10" height="10" rx="0" fill="#173045"/>
<rect x="-5" y="-155" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="5" y="-155" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="15" y="-155" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="25" y="-155" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="35" y="-155" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="45" y="-155" width="10" height="10" rx="0" fill="#14253f"/>
<rect x="55" y="-155" width="10" height="10" rx="0" fill="#14273f"/>
<rect x="65" y="-155" width="10" height="10" rx="0" fill="#152941"/>
<rect x="75" y="-155" width="10" height="10" rx="0" fill="#162d43"/>
<rect x="85" y="-155" width="10" height="10" rx="0" fill="#183247"/>
<rect x="95" y="-155" width="10" height="10" rx="0" fill="#1a394b"/>
<rect x="105" y="-155" width="10" height="10" rx="0" fill="#1c3f4f"/>
<rect x="115" y="-155" width="10" height="10" rx="0" fill="#1e4452"/>
<rect x="125" y="-155" width="10" height="10" rx="0" fill="#1f4854"/>
<rect x="135" y="-155" width="10" height="10" rx="0" fill="#204b56"/>
<rect x="145" y="-155" width="10" height="10" rx="0" fill="#224e58"/>
<rect x="155" y="-155" width="10" height="10" rx="0" fill="#23545c"/>
<rect x="165" y="-155" width="10" height="10" rx="0" fill="#265c61"/>
<rect x="175" y="-155" width="10" height="10" rx="0" fill="#2a6768"/>
<rect x="185" y="-155" width="10" height="10" rx="0" fill="#2e7370"/>
<rect x="195" y="-155" width="10" height="10" rx="0" fill="#327f77"/>
<rect x="205" y="-155" width="10" height="10" rx="0" fill="#368a7e"/>
<rect x="215" y="-155" width="10" height="10" rx="0" fill="#389183"/>
<rect x="225" y="-155" width="10" height="10" rx="0" fill="#399685"/>
<rect x="235" y="-155" width="10" height="10" rx="0" fill="#3a9786"/>
<rect x="245" y="-155" width="10" height="10" rx="0" fill="#399585"/>
<rect x="255" y="-155" width="10" height="10" rx="0" fill="#379082"/>
<rect x="265" y="-155" width="10" height="10" rx="0" fill="#34867c"/>
<rect x="275" y="-155" width="10" height="10" rx="0" fill="#2f7873"/>
<rect x="285" y="-155" width="10" height="10" rx="0" fill="#2a6667"/>
<rect x="295" y="-155" width="10" height="10" rx="0" fill="#23535b"/>
<rect x="305" y="-155" width="10" height="10" rx="0" fill="#1d4250"/>
<rect x="315" y="-155" width="10" height="10" rx="0" fill="#193448"/>
<rect x="-5" y="-165" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="5" y="-165" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="15" y="-165" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="25" y="-165" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="35" y="-165" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="45" y="-165" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="55" y="-165" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="65" y="-165" width="10" height="10" rx="0" fill="#14263f"/>
<rect x="75" y="-165" width="10" height="10" rx="0" fill="#152840"/>
<rect x="85" y="-165" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="95" y="-165" width="10" height="10" rx="0" fill="#172f45"/>
<rect x="105" y="-165" width="10" height="10" rx="0" fill="#183347"/>
<rect x="115" y="-165" width="10" height="10" rx="0" fill="#1a3749"/>
<rect x="125" y="-165" width="10" height="10" rx="0" fill="#1b3a4b"/>
<rect x="135" y="-165" width="10" height="10" rx="0" fill="#1c3d4d"/>
<rect x="145" y="-165" width="10" height="10" rx="0" fill="#1d4251"/>
<rect x="155" y="-165" width="10" height="10" rx="0" fill="#204b56"/>
<rect x="165" y="-165" width="10" height="10" rx="0" fill="#25585f"/>
<rect x="175" y="-165" width="10" height="10" rx="0" fill="#2b6a6a"/>
<rect x="185" y="-165" width="10" height="10" rx="0" fill="#327f77"/>
<rect x="195" y="-165" width="10" height="10" rx="0" fill="#389283"/>
<rect x="205" y="-165" width="10" height="10" rx="0" fill="#3ea38e"/>
<rect x="215" y="-165" width="10" height="10" rx="0" fill="#42ae95"/>
<rect x="225" y="-165" width="10" height="10" rx="0" fill="#44b599"/>
<rect x="235" y="-165" width="10" height="10" rx="0" fill="#45b79a"/>
<rect x="245" y="-165" width="10" height="10" rx="0" fill="#44b599"/>
<rect x="255" y="-165" width="10" height="10" rx="0" fill="#41ad94"/>
<rect x="265" y="-165" width="10" height="10" rx="0" fill="#3da18c"/>
<rect x="275" y="-165" width="10" height="10" rx="0" fill="#378e81"/>
<rect x="285" y="-165" width="10" height="10" rx="0" fill="#2f7772"/>
<rect x="295" y="-165" width="10" height="10" rx="0" fill="#275f63"/>
<rect x="305" y="-165" width="10" height="10" rx="0" fill="#204955"/>
<rect x="315" y="-165" width="10" height="10" rx="0" fill="#1a384a"/>
<rect x="-5" y="-175" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="5" y="-175" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="15" y="-175" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="25" y="-175" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="35" y="-175" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="45" y="-175" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="55" y="-175" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="65" y="-175" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="75" y="-175" width="10" height="10" rx="0" fill="#14263f"/>
<rect x="85" y="-175" width="10" height="10" rx="0" fill="#142740"/>
<rect x="95" y="-175" width="10" height="10" rx="0" fill="#152941"/>
<rect x="105" y="-175" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="115" y="-175" width="10" height="10" rx="0" fill="#162d43"/>
<rect x="125" y="-175" width="10" height="10" rx="0" fill="#172f45"/>
<rect x="135" y="-175" width="10" height="10" rx="0" fill="#183347"/>
<rect x="145" y="-175" width="10" height="10" rx="0" fill="#1a394b"/>
<rect x="155" y="-175" width="10" height="10" rx="0" fill="#1e4452"/>
<rect x="165" y="-175" width="10" height="10" rx="0" fill="#24565d"/>
<rect x="175" y="-175" width="10" height="10" rx="0" fill="#2c6c6b"/>
<rect x="185" y="-175" width="10" height="10" rx="0" fill="#34867c"/>
<rect x="195" y="-175" width="10" height="10" rx="0" fill="#3d9f8c"/>
<rect x="205" y="-175" width="10" height="10" rx="0" fill="#44b499"/>
<rect x="215" y="-175" width="10" height="10" rx="0" fill="#49c3a2"/>
<rect x="225" y="-175" width="10" height="10" rx="0" fill="#4bcba7"/>
<rect x="235" y="-175" width="10" height="10" rx="0" fill="#4ccea9"/>
<rect x="245" y="-175" width="10" height="10" rx="0" fill="#4bcba7"/>
<rect x="255" y="-175" width="10" height="10" rx="0" fill="#48c2a2"/>
<rect x="265" y="-175" width="10" height="10" rx="0" fill="#43b398"/>
<rect x="275" y="-175" width="10" height="10" rx="0" fill="#3c9d8a"/>
<rect x="285" y="-175" width="10" height="10" rx="0" fill="#338279"/>
<rect x="295" y="-175" width="10" height="10" rx="0" fill="#2a6768"/>
<rect x="305" y="-175" width="10" height="10" rx="0" fill="#214e58"/>
<rect x="315" y="-175" width="10" height="10" rx="0" fill="#1b3b4c"/>
<rect x="-5" y="-185" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="5" y="-185" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="15" y="-185" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="25" y="-185" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="35" y="-185" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="45" y="-185" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="55" y="-185" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="65" y="-185" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="75" y="-185" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="85" y="-185" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="95" y="-185" width="10" height="10" rx="0" fill="#14263f"/>
<rect x="105" y="-185" width="10" height="10" rx="0" fill="#14273f"/>
<rect x="115" y="-185" width="10" height="10" rx="0" fill="#152840"/>
<rect x="125" y="-185" width="10" height="10" rx="0" fill="#152a41"/>
<rect x="135" y="-185" width="10" height="10" rx="0" fill="#162d43"/>
<rect x="145" y="-185" width="10" height="10" rx="0" fill="#193448"/>
<rect x="155" y="-185" width="10" height="10" rx="0" fill="#1d404f"/>
<rect x="165" y="-185" width="10" height="10" rx="0" fill="#23535b"/>
<rect x="175" y="-185" width="10" height="10" rx="0" fill="#2b6c6b"/>
<rect x="185" y="-185" width="10" height="10" rx="0" fill="#35887d"/>
<rect x="195" y="-185" width="10" height="10" rx="0" fill="#3ea48e"/>
<rect x="205" y="-185" width="10" height="10" rx="0" fill="#46ba9c"/>
<rect x="215" y="-185" width="10" height="10" rx="0" fill="#4bcaa6"/>
<rect x="225" y="-185" width="10" height="10" rx="0" fill="#4ed3ac"/>
<rect x="235" y="-185" width="10" height="10" rx="0" fill="#4fd6ae"/>
<rect x="245" y="-185" width="10" height="10" rx="0" fill="#4ed3ac"/>
<rect x="255" y="-185" width="10" height="10" rx="0" fill="#4bcaa6"/>
<rect x="265" y="-185" width="10" height="10" rx="0" fill="#46ba9c"/>
<rect x="275" y="-185" width="10" height="10" rx="0" fill="#3ea38e"/>
<rect x="285" y="-185" width="10" height="10" rx="0" fill="#34867c"/>
<rect x="295" y="-185" width="10" height="10" rx="0" fill="#2b6969"/>
<rect x="305" y="-185" width="10" height="10" rx="0" fill="#224f59"/>
<rect x="315" y="-185" width="10" height="10" rx="0" fill="#1b3c4d"/>
<rect x="-5" y="-195" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="5" y="-195" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="15" y="-195" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="25" y="-195" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="35" y="-195" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="45" y="-195" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="55" y="-195" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="65" y="-195" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="75" y="-195" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="85" y="-195" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="95" y="-195" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="105" y="-195" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="115" y="-195" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="125" y="-195" width="10" height="10" rx="0" fill="#14273f"/>
<rect x="135" y="-195" width="10" height="10" rx="0" fill="#152a41"/>
<rect x="145" y="-195" width="10" height="10" rx="0" fill="#183146"/>
<rect x="155" y="-195" width="10" height="10" rx="0" fill="#1c3d4d"/>
<rect x="165" y="-195" width="10" height="10" rx="0" fill="#224f59"/>
<rect x="175" y="-195" width="10" height="10" rx="0" fill="#2a6868"/>
<rect x="185" y="-195" width="10" height="10" rx="0" fill="#33837a"/>
<rect x="195" y="-195" width="10" height="10" rx="0" fill="#3c9e8a"/>
<rect x="205" y="-195" width="10" height="10" rx="0" fill="#43b398"/>
<rect x="215" y="-195" width="10" height="10" rx="0" fill="#48c2a2"/>
<rect x="225" y="-195" width="10" height="10" rx="0" fill="#4bcba7"/>
<rect x="235" y="-195" width="10" height="10" rx="0" fill="#4ccea9"/>
<rect x="245" y="-195" width="10" height="10" rx="0" fill="#4bcba7"/>
<rect x="255" y="-195" width="10" height="10" rx="0" fill="#48c2a2"/>
<rect x="265" y="-195" width="10" height="10" rx="0" fill="#43b398"/>
<rect x="275" y="-195" width="10" height="10" rx="0" fill="#3c9d8a"/>
<rect x="285" y="-195" width="10" height="10" rx="0" fill="#338279"/>
<rect x="295" y="-195" width="10" height="10" rx="0" fill="#2a6768"/>
<rect x="305" y="-195" width="10" height="10" rx="0" fill="#214e58"/>
<rect x="315" y="-195" width="10" height="10" rx="0" fill="#1b3b4c"/>
<rect x="-5" y="-205" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="5" y="-205" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="15" y="-205" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="25" y="-205" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="35" y="-205" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="45" y="-205" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="55" y="-205" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="65" y="-205" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="75" y="-205" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="85" y="-205" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="95" y="-205" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="105" y="-205" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="115" y="-205" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="125" y="-205" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="135" y="-205" width="10" height="10" rx="0" fill="#152840"/>
<rect x="145" y="-205" width="10" height="10" rx="0" fill="#172e44"/>
<rect x="155" y="-205" width="10" height="10" rx="0" fill="#1a394b"/>
<rect x="165" y="-205" width="10" height="10" rx="0" fill="#204955"/>
<rect x="175" y="-205" width="10" height="10" rx="0" fill="#275f63"/>
<rect x="185" y="-205" width="10" height="10" rx="0" fill="#2f7772"/>
<rect x="195" y="-205" width="10" height="10" rx="0" fill="#378e81"/>
<rect x="205" y="-205" width="10" height="10" rx="0" fill="#3da18c"/>
<rect x="215" y="-205" width="10" height="10" rx="0" fill="#41ad94"/>
<rect x="225" y="-205" width="10" height="10" rx="0" fill="#44b599"/>
<rect x="235" y="-205" width="10" height="10" rx="0" fill="#45b79a"/>
<rect x="245" y="-205" width="10" height="10" rx="0" fill="#44b599"/>
<rect x="255" y="-205" width="10" height="10" rx="0" fill="#41ad94"/>
<rect x="265" y="-205" width="10" height="10" rx="0" fill="#3da18c"/>
<rect x="275" y="-205" width="10" height="10" rx="0" fill="#378e81"/>
<rect x="285" y="-205" width="10" height="10" rx="0" fill="#2f7772"/>
<rect x="295" y="-205" width="10" height="10" rx="0" fill="#275f63"/>
<rect x="305" y="-205" width="10" height="10" rx="0" fill="#204955"/>
<rect x="315" y="-205" width="10" height="10" rx="0" fill="#1a384a"/>
<rect x="-5" y="-215" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="5" y="-215" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="15" y="-215" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="25" y="-215" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="35" y="-215" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="45" y="-215" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="55" y="-215" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="65" y="-215" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="75" y="-215" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="85" y="-215" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="95" y="-215" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="105" y="-215" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="115" y="-215" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="125" y="-215" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="135" y="-215" width="10" height="10" rx="0" fill="#14273f"/>
<rect x="145" y="-215" width="10" height="10" rx="0" fill="#162c43"/>
<rect x="155" y="-215" width="10" height="10" rx="0" fill="#193548"/>
<rect x="165" y="-215" width="10" height="10" rx="0" fill="#1d4251"/>
<rect x="175" y="-215" width="10" height="10" rx="0" fill="#23535b"/>
<rect x="185" y="-215" width="10" height="10" rx="0" fill="#2a6667"/>
<rect x="195" y="-215" width="10" height="10" rx="0" fill="#307873"/>
<rect x="205" y="-215" width="10" height="10" rx="0" fill="#34867c"/>
<rect x="215" y="-215" width="10" height="10" rx="0" fill="#379082"/>
<rect x="225" y="-215" width="10" height="10" rx="0" fill="#399585"/>
<rect x="235" y="-215" width="10" height="10" rx="0" fill="#3a9786"/>
<rect x="245" y="-215" width="10" height="10" rx="0" fill="#399585"/>
<rect x="255" y="-215" width="10" height="10" rx="0" fill="#379082"/>
<rect x="265" y="-215" width="10" height="10" rx="0" fill="#34867c"/>
<rect x="275" y="-215" width="10" height="10" rx="0" fill="#2f7873"/>
<rect x="285" y="-215" width="10" height="10" rx="0" fill="#2a6667"/>
<rect x="295" y="-215" width="10" height="10" rx="0" fill="#23535b"/>
<rect x="305" y="-215" width="10" height="10" rx="0" fill="#1d4250"/>
<rect x="315" y="-215" width="10" height="10" rx="0" fill="#193448"/>
<rect x="-5" y="-225" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="5" y="-225" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="15" y="-225" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="25" y="-225" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="35" y="-225" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="45" y="-225" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="55" y="-225" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="65" y="-225" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="75" y="-225" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="85" y="-225" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="95" y="-225" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="105" y="-225" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="115" y="-225" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="125" y="-225" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="135" y="-225" width="10" height="10" rx="0" fill="#14263f"/>
<rect x="145" y="-225" width="10" height="10" rx="0" fill="#152941"/>
<rect x="155" y="-225" width="10" height="10" rx="0" fill="#173045"/>
<rect x="165" y="-225" width="10" height="10" rx="0" fill="#1b3a4b"/>
<rect x="175" y="-225" width="10" height="10" rx="0" fill="#1f4653"/>
<rect x="185" y="-225" width="10" height="10" rx="0" fill="#23535c"/>
<rect x="195" y="-225" width="10" height="10" rx="0" fill="#276063"/>
<rect x="205" y="-225" width="10" height="10" rx="0" fill="#2b6969"/>
<rect x="215" y="-225" width="10" height="10" rx="0" fill="#2d706d"/>
<rect x="225" y="-225" width="10" height="10" rx="0" fill="#2e7370"/>
<rect x="235" y="-225" width="10" height="10" rx="0" fill="#2e7470"/>
<rect x="245" y="-225" width="10" height="10" rx="0" fill="#2e7370"/>
<rect x="255" y="-225" width="10" height="10" rx="0" fill="#2d706d"/>
<rect x="265" y="-225" width="10" height="10" rx="0" fill="#2b6969"/>
<rect x="275" y="-225" width="10" height="10" rx="0" fill="#276063"/>
<rect x="285" y="-225" width="10" height="10" rx="0" fill="#23535c"/>
<rect x="295" y="-225" width="10" height="10" rx="0" fill="#1f4653"/>
<rect x="305" y="-225" width="10" height="10" rx="0" fill="#1b3a4b"/>
<rect x="315" y="-225" width="10" height="10" rx="0" fill="#173045"/>
<rect x="-5" y="-235" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="5" y="-235" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="15" y="-235" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="25" y="-235" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="35" y="-235" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="45" y="-235" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="55" y="-235" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="65" y="-235" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="75" y="-235" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="85" y="-235" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="95" y="-235" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="105" y="-235" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="115" y="-235" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="125" y="-235" width="10" height="10" rx="0" fill="#13243d"/>
<rect x="135" y="-235" width="10" height="10" rx="0" fill="#14253e"/>
<rect x="145" y="-235" width="10" height="10" rx="0" fill="#142740"/>
<rect x="155" y="-235" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="165" y="-235" width="10" height="10" rx="0" fill="#183246"/>
<rect x="175" y="-235" width="10" height="10" rx="0" fill="#1b3a4b"/>
<rect x="185" y="-235" width="10" height="10" rx="0" fill="#1d4251"/>
<rect x="195" y="-235" width="10" height="10" rx="0" fill="#204a55"/>
<rect x="205" y="-235" width="10" height="10" rx="0" fill="#224f59"/>
<rect x="215" y="-235" width="10" height="10" rx="0" fill="#23535b"/>
<rect x="225" y="-235" width="10" height="10" rx="0" fill="#24555d"/>
<rect x="235" y="-235" width="10" height="10" rx="0" fill="#24565d"/>
<rect x="245" y="-235" width="10" height="10" rx="0" fill="#24555d"/>
<rect x="255" y="-235" width="10" height="10" rx="0" fill="#23535b"/>
<rect x="265" y="-235" width="10" height="10" rx="0" fill="#224f59"/>
<rect x="275" y="-235" width="10" height="10" rx="0" fill="#204a55"/>
<rect x="285" y="-235" width="10" height="10" rx="0" fill="#1d4251"/>
<rect x="295" y="-235" width="10" height="10" rx="0" fill="#1b3a4b"/>
<rect x="305" y="-235" width="10" height="10" rx="0" fill="#183246"/>
<rect x="315" y="-235" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="-5" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="5" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="15" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="25" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="35" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="45" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="55" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="65" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="75" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="85" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="95" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="105" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="115" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="125" y="-245" width="10" height="10" rx="0" fill="#13233d"/>
<rect x="135" y="-245" width="10" height="10" rx="0" fill="#13243e"/>
<rect x="145" y="-245" width="10" height="10" rx="0" fill="#14253f"/>
<rect x="155" y="-245" width="10" height="10" rx="0" fill="#152840"/>
<rect x="165" y="-245" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="175" y="-245" width="10" height="10" rx="0" fill="#173045"/>
<rect x="185" y="-245" width="10" height="10" rx="0" fill="#193548"/>
<rect x="195" y="-245" width="10" height="10" rx="0" fill="#1a394b"/>
<rect x="205" y="-245" width="10" height="10" rx="0" fill="#1b3c4d"/>
<rect x="215" y="-245" width="10" height="10" rx="0" fill="#1c3e4e"/>
<rect x="225" y="-245" width="10" height="10" rx="0" fill="#1c3f4f"/>
<rect x="235" y="-245" width="10" height="10" rx="0" fill="#1c3f4f"/>
<rect x="245" y="-245" width="10" height="10" rx="0" fill="#1c3f4f"/>
<rect x="255" y="-245" width="10" height="10" rx="0" fill="#1c3e4e"/>
<rect x="265" y="-245" width="10" height="10" rx="0" fill="#1b3c4d"/>
<rect x="275" y="-245" width="10" height="10" rx="0" fill="#1a394b"/>
<rect x="285" y="-245" width="10" height="10" rx="0" fill="#193548"/>
<rect x="295" y="-245" width="10" height="10" rx="0" fill="#173045"/>
<rect x="305" y="-245" width="10" height="10" rx="0" fill="#162b42"/>
<rect x="315" y="-245" width="10" height="10" rx="0" fill="#152840"/>
<circle cx="40" cy="-40" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-80" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="80" cy="-40" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="80" cy="-80" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="100" cy="-60" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="120" cy="-80" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="120" cy="-120" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="160" cy="-120" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="200" cy="-160" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="200" cy="-200" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="220" cy="-180" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="240" cy="-160" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="240" cy="-200" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="260" cy="-180" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="280" cy="-160" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="280" cy="-200" r="3" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 沿用散点图的两根轴

上方直方图按横坐标分箱，右侧按纵坐标分箱。每箱宽 1，左闭右开，最后一箱包含右端点。横坐标从 2 到 3 的箱中有 3 个点。纵坐标从 4 到 5 的箱中有 5 个点。

```hxs
draw rect([-42,-35],[408,312],fill="bg",stroke="none");
[[1,1],[1.5,2],[2,1],[2,2],[2.5,1.5],[3,2],[3,3],[4,3],
 [5,4],[5,5],[5.5,4.5],[6,4],[6,5],[6.5,4.5],[7,4],[7,5]] as @pts;
map(@pts,p=>first(@p)) as @xs;
map(@pts,p=>last(@p)) as @ys;
each range(0,9) as @x {
    draw text([40*@x,-15],str(@x),size=11,anchor="center");
}
each range(0,7) as @y {
    draw text([-12,40*@y],str(@y),size=11,anchor="east");
}

draw rect([0,0],[320,240],fill="#152439",stroke="none");
each zip_strict(range(0,8),bin_counts(@xs,range(0,9))) as [@i,@n] {
    each filter([@n],n=>@n>0) as @v {
        draw rect([40*@i+1,250],[40*@i+39,250+10*@v],fill="#8caaff",stroke="none");
    }
}
each zip_strict(range(0,6),bin_counts(@ys,range(0,7))) as [@i,@n] {
    each filter([@n],n=>@n>0) as @v {
        draw rect([330,40*@i+1],[330+10*@v,40*@i+39],fill="#65d6bc",stroke="none");
    }
}
each @pts as [@x,@y] {
    draw circle([40*@x,40*@y],4,fill="#ffbb83",stroke="none");
}
```

<!-- fig joint-margins -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-42 -312 450 347" width="450" height="347">
<rect x="-42" y="-312" width="450" height="347" rx="0" fill="#04060a"/>
<text x="0" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="40" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="80" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="120" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="160" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="200" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="240" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="280" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">7</text>
<text x="320" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="-12" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<text x="-12" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<text x="-12" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<text x="-12" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3</text>
<text x="-12" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<text x="-12" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">5</text>
<text x="-12" y="-235.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<rect x="0" y="-240" width="320" height="240" rx="0" fill="#152439"/>
<rect x="41" y="-270" width="38" height="20" rx="0" fill="#8caaff"/>
<rect x="81" y="-280" width="38" height="30" rx="0" fill="#8caaff"/>
<rect x="121" y="-270" width="38" height="20" rx="0" fill="#8caaff"/>
<rect x="161" y="-260" width="38" height="10" rx="0" fill="#8caaff"/>
<rect x="201" y="-280" width="38" height="30" rx="0" fill="#8caaff"/>
<rect x="241" y="-280" width="38" height="30" rx="0" fill="#8caaff"/>
<rect x="281" y="-270" width="38" height="20" rx="0" fill="#8caaff"/>
<rect x="330" y="-79" width="30" height="38" rx="0" fill="#65d6bc"/>
<rect x="330" y="-119" width="30" height="38" rx="0" fill="#65d6bc"/>
<rect x="330" y="-159" width="20" height="38" rx="0" fill="#65d6bc"/>
<rect x="330" y="-199" width="50" height="38" rx="0" fill="#65d6bc"/>
<rect x="330" y="-239" width="30" height="38" rx="0" fill="#65d6bc"/>
<circle cx="40" cy="-40" r="4" fill="#ffbb83"/>
<circle cx="60" cy="-80" r="4" fill="#ffbb83"/>
<circle cx="80" cy="-40" r="4" fill="#ffbb83"/>
<circle cx="80" cy="-80" r="4" fill="#ffbb83"/>
<circle cx="100" cy="-60" r="4" fill="#ffbb83"/>
<circle cx="120" cy="-80" r="4" fill="#ffbb83"/>
<circle cx="120" cy="-120" r="4" fill="#ffbb83"/>
<circle cx="160" cy="-120" r="4" fill="#ffbb83"/>
<circle cx="200" cy="-160" r="4" fill="#ffbb83"/>
<circle cx="200" cy="-200" r="4" fill="#ffbb83"/>
<circle cx="220" cy="-180" r="4" fill="#ffbb83"/>
<circle cx="240" cy="-160" r="4" fill="#ffbb83"/>
<circle cx="240" cy="-200" r="4" fill="#ffbb83"/>
<circle cx="260" cy="-180" r="4" fill="#ffbb83"/>
<circle cx="280" cy="-160" r="4" fill="#ffbb83"/>
<circle cx="280" cy="-200" r="4" fill="#ffbb83"/>
</svg>
<!-- /fig -->

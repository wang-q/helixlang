# 韦恩图与集合交集图

[`@plot:stat:regions`](../INTEGRATIONS.md#集合与流量)按成员实际出现在哪些集合中计数。每个成员只归到一个区域。圆的位置用于区分归属，数量看区域内的数字或柱高。

## 只给两个圆的交集填色

A 中重复的 2 只计一次。3 和 4 同时在两组中，5、6、7 只在 B 中。用[区域布尔](../spec/paths.md#区域布尔)对两个有名字的圆求交，交集标 2。

```hxs
import("plot.hxs") as @plot;
draw rect([-166,-109],[166,131],fill="bg",stroke="none");
@plot:stat:regions([[1,2,2,3,4],[3,4,5,6,7]]) as @r;
draw circle([-54,0],86,name="left",stroke="#60caff",width=2);
draw circle([54,0],86,name="right",stroke="#ffa660",width=2);
draw boolean("intersection","left","right",fill="#276c79",stroke="none");
each [[-85,[0]],[0,[0,1]],[85,[1]]] as [@x,@key] {
    sum(map(filter(@r,p=>first(@p)==@key),p=>last(@p))) as @n;
    draw text([@x,0],str(@n),size=21,anchor="center");
}
draw text([-64,105],"A",color="#60caff",anchor="center");
draw text([64,105],"B",color="#ffa660",anchor="center");
```

<!-- fig sets-venn -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-166 -131 332 240" width="332" height="240">
<rect x="-166" y="-131" width="332" height="240" rx="0" fill="#04060a"/>
<circle cx="-54" cy="-0" r="86" fill="none" stroke="#60caff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="54" cy="-0" r="86" fill="none" stroke="#ffa660" stroke-width="2" stroke-miterlimit="10"/>
<path d="M -0.0000037679295 66.93657 C -19.5176 51.171272, -31.999998 27.043352, -32 0.000007518359 C -32.000004 -27.04334, -19.517601 -51.17127, -0.000001081495 -66.93657 L -0.000001003601 -66.93657 C 19.517593 -51.171272, 31.999996 -27.043356, 32 -0.000015036718 C 32 -0.000010024479, 32 -0.0000050122394, 32 -0 C 32 27.043344, 19.517595 51.17127, -0.0000037679295 66.93657 Z" fill="#276c79"/>
<text x="-85" y="8.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="21" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="0" y="8.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="21" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="85" y="8.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="21" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="-64" y="-100.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#60caff" text-anchor="middle">A</text>
<text x="64" y="-100.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffa660" text-anchor="middle">B</text>
</svg>
<!-- /fig -->

## 三个集合的七个区域

A 与 B 的公共成员是 4、5、6、7。只在 A 和 B 的有 2 个，三组都有的另有 2 个。七个数相加为 11。

```hxs
import("plot.hxs") as @plot;
draw rect([-168,-191],[168,152],fill="bg",stroke="none");
@plot:stat:regions([[1,2,3,4,5,6,7,8],[4,5,6,7,9,10],[6,7,8,10,11]]) as @r;
each [[-54,31,"#64caff"],[54,31,"#ffa660"],[0,-59,"#76e3bb"]] as [@x,@y,@c] {
    draw circle([@x,@y],90,stroke=@c,fill=alpha(@c,0.12),width=2);
}
each [[-88,54,[0]],[88,54,[1]],[0,-96,[2]],[0,72,[0,1]],
    [-50,-30,[0,2]],[50,-30,[1,2]],[0,0,[0,1,2]]] as [@x,@y,@key] {
    filter(@r,p=>first(@p)==@key) as [@hit];
    draw text([@x,@y],str(last(@hit)),anchor="center",size=17);
}
each [[-117,122,"A"],[117,122,"B"],[0,-168,"C"]] as [@x,@y,@name] {
    draw text([@x,@y],@name,anchor="center");
}
```

<!-- fig sets-three -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-168 -152 336 343" width="336" height="343">
<rect x="-168" y="-152" width="336" height="343" rx="0" fill="#04060a"/>
<circle cx="-54" cy="-31" r="90" fill="#64caff1f" stroke="#64caff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="54" cy="-31" r="90" fill="#ffa6601f" stroke="#ffa660" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="0" cy="59" r="90" fill="#76e3bb1f" stroke="#76e3bb" stroke-width="2" stroke-miterlimit="10"/>
<text x="-88" y="-47.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="17" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="88" y="-47.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="17" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="0" y="102.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="17" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="0" y="-65.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="17" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="-50" y="36.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="17" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="50" y="36.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="17" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="0" y="6.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="17" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="-117" y="-117.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A</text>
<text x="117" y="-117.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">B</text>
<text x="0" y="172.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">C</text>
</svg>
<!-- /fig -->

## 用点阵标出每根柱的成员归属

复用上图的成员，按人数降序排列。第一列只有 A 亮起，对应成员 1、2、3。由 A、B 两行都亮起的各列求和，仍得到 4。

```hxs
import("plot.hxs") as @plot;
draw rect([-68,-115],[380,155],fill="bg",stroke="none");
@plot:stat:regions([[1,2,3,4,5,6,7,8],[4,5,6,7,9,10],[6,7,8,10,11]]) as @r;
each [[0,"A"],[1,"B"],[2,"C"]] as [@i,@name] {
    draw text([-42,-26-30*@i],@name,anchor="center",size=13);
    draw line([-19,-26-30*@i],[349,-26-30*@i],stroke="#263d52");
}
each zip_strict(range(0,count(@r)),sort_by(@r,p=> -last(@p))) as [@i,@v] {
    @v as [@ids,@n];
    55*@i as @x;
    draw rect([@x-15,0],[@x+15,38*@n],fill="#53bbcd",stroke="none");
    draw text([@x,38*@n+13],str(@n),anchor="center",size=13);
    each filter([@ids],s=>count(@s)>1) as @s {
        draw line([@x,-26-30*first(@s)],[@x,-26-30*last(@s)],stroke="#ffb965",width=2);
    }
    each range(0,3) as @j {
        draw circle([@x,-26-30*@j],6,fill=if(contains(@ids,@j),"#ffb965","#34485e"),stroke="none");
    }
}
```

<!-- fig sets-upset -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-68 -155 448 270" width="448" height="270">
<rect x="-68" y="-155" width="448" height="270" rx="0" fill="#04060a"/>
<text x="-42" y="31.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">A</text>
<path d="M -19 26 L 349 26" fill="none" stroke="#263d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-42" y="61.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">B</text>
<path d="M -19 56 L 349 56" fill="none" stroke="#263d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-42" y="91.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">C</text>
<path d="M -19 86 L 349 86" fill="none" stroke="#263d52" stroke-width="1" stroke-miterlimit="10"/>
<rect x="-15" y="-114" width="30" height="114" rx="0" fill="#53bbcd"/>
<text x="0" y="-121.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">3</text>
<circle cx="0" cy="26" r="6" fill="#ffb965"/>
<circle cx="0" cy="56" r="6" fill="#34485e"/>
<circle cx="0" cy="86" r="6" fill="#34485e"/>
<rect x="40" y="-76" width="30" height="76" rx="0" fill="#53bbcd"/>
<text x="55" y="-83.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 55 26 L 55 56" fill="none" stroke="#ffb965" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="55" cy="26" r="6" fill="#ffb965"/>
<circle cx="55" cy="56" r="6" fill="#ffb965"/>
<circle cx="55" cy="86" r="6" fill="#34485e"/>
<rect x="95" y="-76" width="30" height="76" rx="0" fill="#53bbcd"/>
<text x="110" y="-83.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 110 26 L 110 86" fill="none" stroke="#ffb965" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="110" cy="26" r="6" fill="#ffb965"/>
<circle cx="110" cy="56" r="6" fill="#ffb965"/>
<circle cx="110" cy="86" r="6" fill="#ffb965"/>
<rect x="150" y="-38" width="30" height="38" rx="0" fill="#53bbcd"/>
<text x="165" y="-45.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 165 26 L 165 86" fill="none" stroke="#ffb965" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="165" cy="26" r="6" fill="#ffb965"/>
<circle cx="165" cy="56" r="6" fill="#34485e"/>
<circle cx="165" cy="86" r="6" fill="#ffb965"/>
<rect x="205" y="-38" width="30" height="38" rx="0" fill="#53bbcd"/>
<text x="220" y="-45.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">1</text>
<circle cx="220" cy="26" r="6" fill="#34485e"/>
<circle cx="220" cy="56" r="6" fill="#ffb965"/>
<circle cx="220" cy="86" r="6" fill="#34485e"/>
<rect x="260" y="-38" width="30" height="38" rx="0" fill="#53bbcd"/>
<text x="275" y="-45.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 275 56 L 275 86" fill="none" stroke="#ffb965" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="275" cy="26" r="6" fill="#34485e"/>
<circle cx="275" cy="56" r="6" fill="#ffb965"/>
<circle cx="275" cy="86" r="6" fill="#ffb965"/>
<rect x="315" y="-38" width="30" height="38" rx="0" fill="#53bbcd"/>
<text x="330" y="-45.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">1</text>
<circle cx="330" cy="26" r="6" fill="#34485e"/>
<circle cx="330" cy="56" r="6" fill="#34485e"/>
<circle cx="330" cy="86" r="6" fill="#ffb965"/>
</svg>
<!-- /fig -->

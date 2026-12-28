# Kaplan–Meier 生存曲线

[生存库](../INTEGRATIONS.md#生存率与风险人数)用模拟的随访月数和状态绘制右删失数据。每人从零时刻进入。状态 1 表示发生事件，0 表示随访到此结束且未观察到事件。短斜线标出有删失的时刻，同刻多次删失共用一个标记。

## 在跳跃后标出删失

第 2 月开始时有 9 人处于风险中，1 人发生事件，另 1 人删失。生存率从 0.9 降到 0.8，第 4 月开始时剩 7 人。阴影按 Greenwood 方差和双对数变换计算点态 95% 置信区间。

```hxs
import("survival.hxs") as @s;
draw rect([-82,-94],[391,244],fill="bg",stroke="none");
each [0,0.2,0.4,0.6,0.8,1] as @v {
    draw line([0,200*@v],[360,200*@v],stroke="#293d52");
    draw text([-10,200*@v],str(@v),size=11,anchor="east");
}
[0,2,4,6,8,10,12] as @ticks;
each @ticks as @t {
    draw text([30*@t,-16],str(@t),size=11,anchor="center");
}
draw text([0,222],"Survival",size=12,anchor="west");
draw text([-12,-16],"Month",size=11,anchor="east");
draw text([-12,-39],"At risk",size=11,anchor="east");
[[1,1],[2,1],[2,0],[4,1],[5,0],[7,1],[9,0],[10,1],[12,0],[12,0]] as @a;

each [[@a,"A","#63d9bc",-60]] as [@data,@id,@ink,@base] {
    @s:km(@data) as @rows;
    each window(@rows,2) as [@r,@next] {
        draw rect([30*@r:time,200*@r:low],[30*@next:time,200*@r:high],
            fill="#16403c",stroke="none");
    }

    draw line(map(@s:steps(@rows),([x,y])=>[30*@x,200*@y]),stroke=@ink,width=2);
    each filter(@rows,r=>@r:censored>0) as @r {
        30*@r:time as @x;
        200*@r:survival as @y;
        draw line([@x-4,@y-5],[@x+4,@y+5],stroke=@ink,width=2);
    }
    draw text([-12,@base],@id,anchor="east",color=@ink,size=12);
    each zip_strict(@ticks,@s:risk(@rows,@ticks)) as [@t,@n] {
        draw text([30*@t,@base],str(@n),anchor="center",size=11);
    }
}
```

<!-- fig survival-band -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-82 -244 473 338" width="473" height="338">
<rect x="-82" y="-244" width="473" height="338" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 360 -0" fill="none" stroke="#293d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 360 -40" fill="none" stroke="#293d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.2</text>
<path d="M 0 -80 L 360 -80" fill="none" stroke="#293d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.4</text>
<path d="M 0 -120 L 360 -120" fill="none" stroke="#293d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.6</text>
<path d="M 0 -160 L 360 -160" fill="none" stroke="#293d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.8</text>
<path d="M 0 -200 L 360 -200" fill="none" stroke="#293d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<text x="0" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="60" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="120" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="180" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="240" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="300" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="360" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12</text>
<text x="0" y="-217.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Survival</text>
<text x="-12" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Month</text>
<text x="-12" y="43.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">At risk</text>
<rect x="30" y="-197.06" width="30" height="102.45" rx="0" fill="#16403c"/>
<rect x="60" y="-189.17" width="60" height="107.44" rx="0" fill="#16403c"/>
<rect x="120" y="-177.43" width="30" height="116.51" rx="0" fill="#16403c"/>
<rect x="150" y="-177.43" width="60" height="116.51" rx="0" fill="#16403c"/>
<rect x="210" y="-161.28" width="60" height="123.82" rx="0" fill="#16403c"/>
<rect x="270" y="-161.28" width="30" height="123.82" rx="0" fill="#16403c"/>
<rect x="300" y="-138.34" width="60" height="125.49" rx="0" fill="#16403c"/>
<path d="M 0 -200 L 30 -200 L 30 -180 L 60 -180 L 60 -160 L 120 -160 L 120 -137.14 L 150 -137.14 L 210 -137.14 L 210 -109.71 L 270 -109.71 L 300 -109.71 L 300 -73.14 L 360 -73.14" fill="none" stroke="#63d9bc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 56 -155 L 64 -165" fill="none" stroke="#63d9bc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 146 -132.14 L 154 -142.14" fill="none" stroke="#63d9bc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 266 -104.71 L 274 -114.71" fill="none" stroke="#63d9bc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 356 -68.14 L 364 -78.14" fill="none" stroke="#63d9bc" stroke-width="2" stroke-miterlimit="10"/>
<text x="-12" y="64.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#63d9bc" text-anchor="end">A</text>
<text x="0" y="64.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="60" y="64.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">9</text>
<text x="120" y="64.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">7</text>
<text x="180" y="64.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="240" y="64.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="300" y="64.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="360" y="64.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
</svg>
<!-- /fig -->

## 按相同月份列出两组人数

两组共用查询月份，风险人数包含当月才发生事件或删失的人。B 组最后一人在第 10 月发生事件，曲线降至零并在该月结束。第 12 月的风险表仍列出 0。

```hxs
import("survival.hxs") as @s;
draw rect([-82,-94],[391,244],fill="bg",stroke="none");
each [0,0.2,0.4,0.6,0.8,1] as @v {
    draw line([0,200*@v],[360,200*@v],stroke="#293d52");
    draw text([-10,200*@v],str(@v),size=11,anchor="east");
}
[0,2,4,6,8,10,12] as @ticks;
each @ticks as @t {
    draw text([30*@t,-16],str(@t),size=11,anchor="center");
}
draw text([0,222],"Survival",size=12,anchor="west");
draw text([-12,-16],"Month",size=11,anchor="east");
draw text([-12,-39],"At risk",size=11,anchor="east");
[[1,1],[2,1],[2,0],[4,1],[5,0],[7,1],[9,0],[10,1],[12,0],[12,0]] as @a;

[[2,1],[3,0],[3,1],[4,1],[6,0],[6,1],[8,1],[10,1]] as @b;
each [[@a,"A","#63d9bc",-56],[@b,"B","#ffae78",-76]] as [@data,@id,@ink,@base] {
    @s:km(@data) as @rows;

    draw line(map(@s:steps(@rows),([x,y])=>[30*@x,200*@y]),stroke=@ink,width=2);
    each filter(@rows,r=>@r:censored>0) as @r {
        30*@r:time as @x;
        200*@r:survival as @y;
        draw line([@x-4,@y-5],[@x+4,@y+5],stroke=@ink,width=2);
    }
    draw text([-12,@base],@id,anchor="east",color=@ink,size=12);
    each zip_strict(@ticks,@s:risk(@rows,@ticks)) as [@t,@n] {
        draw text([30*@t,@base],str(@n),anchor="center",size=11);
    }
}
```

<!-- fig survival-risk -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-82 -244 473 338" width="473" height="338">
<rect x="-82" y="-244" width="473" height="338" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 360 -0" fill="none" stroke="#293d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 360 -40" fill="none" stroke="#293d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.2</text>
<path d="M 0 -80 L 360 -80" fill="none" stroke="#293d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.4</text>
<path d="M 0 -120 L 360 -120" fill="none" stroke="#293d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.6</text>
<path d="M 0 -160 L 360 -160" fill="none" stroke="#293d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.8</text>
<path d="M 0 -200 L 360 -200" fill="none" stroke="#293d52" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<text x="0" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="60" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="120" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="180" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="240" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="300" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="360" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12</text>
<text x="0" y="-217.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Survival</text>
<text x="-12" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Month</text>
<text x="-12" y="43.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">At risk</text>
<path d="M 0 -200 L 30 -200 L 30 -180 L 60 -180 L 60 -160 L 120 -160 L 120 -137.14 L 150 -137.14 L 210 -137.14 L 210 -109.71 L 270 -109.71 L 300 -109.71 L 300 -73.14 L 360 -73.14" fill="none" stroke="#63d9bc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 56 -155 L 64 -165" fill="none" stroke="#63d9bc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 146 -132.14 L 154 -142.14" fill="none" stroke="#63d9bc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 266 -104.71 L 274 -114.71" fill="none" stroke="#63d9bc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 356 -68.14 L 364 -78.14" fill="none" stroke="#63d9bc" stroke-width="2" stroke-miterlimit="10"/>
<text x="-12" y="60.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#63d9bc" text-anchor="end">A</text>
<text x="0" y="60.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="60" y="60.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">9</text>
<text x="120" y="60.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">7</text>
<text x="180" y="60.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="240" y="60.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="300" y="60.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="360" y="60.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 0 -200 L 60 -200 L 60 -175 L 90 -175 L 90 -150 L 120 -150 L 120 -120 L 180 -120 L 180 -90 L 240 -90 L 240 -45 L 300 -45 L 300 -0" fill="none" stroke="#ffae78" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 86 -145 L 94 -155" fill="none" stroke="#ffae78" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 176 -85 L 184 -95" fill="none" stroke="#ffae78" stroke-width="2" stroke-miterlimit="10"/>
<text x="-12" y="80.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffae78" text-anchor="end">B</text>
<text x="0" y="80.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="60" y="80.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="120" y="80.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="180" y="80.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="240" y="80.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="300" y="80.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="360" y="80.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
</svg>
<!-- /fig -->

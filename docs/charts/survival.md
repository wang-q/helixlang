# Kaplan–Meier 生存曲线

[生存曲线](../INTEGRATIONS.md#生存率与风险人数)根据模拟的随访月数和状态估计，包含右删失的记录。每人从零时刻进入。状态 1 表示发生事件，0 表示随访到此结束且未观察到事件。短斜线标出有删失的时刻，同刻多次删失共用一个标记。

## 在跳跃后标出删失

第 2 月开始时有 9 人处于风险中，1 人发生事件，另 1 人删失。生存率从 0.9 降到 0.8，第 4 月开始时剩 7 人。阴影按 Greenwood 方差和双对数变换计算点态 95% 置信区间。阴影从首次事件开始，到下一个随访时刻才改变高度。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(470,330,12) as @t;
page @t:page;
draw @t:background;
[0,2,4,6,8,10,12] as @ticks;
@plot:scale:frame([80,105],[440,305],
    options(min=0,max=12,ticks=@ticks,title="Month"),
    options(min=0,max=1,ticks=options(step=0.2),grid=true,title="Survival")) as @f;
[[1,1],[2,1],[2,0],[4,1],[5,0],[7,1],[9,0],[10,1],[12,0],[12,0]] as @a;
@plot:stat:km(@a) as @rows;
draw @f:chart | with(style=@t:chart)
    | area(data=@rows,x="time",low="low",high="high",interpolate="step-after",fill="#16403c");
draw line(map(@plot:geom:survival_steps(@rows),([x,y])=>@f:at(@x,@y)),style=@t:line);
each filter(@rows,r=>@r:censored>0) as @r {
    @f:at(@r:time,@r:survival) as [@x,@y];
    draw line([@x-4,@y-5],[@x+4,@y+5],stroke=@t:accent,width=2);
}
draw text([64,45],"At risk",anchor="east",style=@t:label);
each zip_strict(@ticks,@plot:stat:risk(@rows,@ticks)) as [@t0,@n] {
    draw text([@f:x(@t0),45],str(@n),anchor="center",style=@t:label);
}
```

<!-- fig survival-band -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -330 470 330" width="470" height="330">
<rect x="0" y="-330" width="470" height="330" rx="0" fill="#04060a"/>
<path d="M 80 -105 L 80 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="80" y="-84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 140 -105 L 140 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="140" y="-84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 200 -105 L 200 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="200" y="-84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 260 -105 L 260 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="260" y="-84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 320 -105 L 320 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="320" y="-84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 380 -105 L 380 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="380" y="-84" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 440 -105 L 440 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="440" y="-84" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">12</text>
<path d="M 80 -105 L 440 -105" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="260" y="-64.6" textLength="34.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Month</text>
<path d="M 80 -105 L 75 -105" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="71" y="-100.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0.0</text>
<path d="M 80 -145 L 440 -145" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 80 -145 L 75 -145" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="71" y="-140.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0.2</text>
<path d="M 80 -185 L 440 -185" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 80 -185 L 75 -185" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="71" y="-180.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0.4</text>
<path d="M 80 -225 L 440 -225" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 80 -225 L 75 -225" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="71" y="-220.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0.6</text>
<path d="M 80 -265 L 440 -265" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 80 -265 L 75 -265" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="71" y="-260.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0.8</text>
<path d="M 80 -305 L 440 -305" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 80 -305 L 75 -305" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="71" y="-300.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1.0</text>
<path d="M 80 -105 L 80 -305" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="43.52" y="-200.2" transform="rotate(-90 43.52 -205)" textLength="41.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Survival</text>
<path d="M 110 -302.06 L 140 -302.06 L 140 -294.17 L 200 -294.17 L 200 -282.43 L 230 -282.43 L 230 -282.43 L 290 -282.43 L 290 -266.28 L 350 -266.28 L 350 -266.28 L 380 -266.28 L 380 -243.34 L 440 -243.34 L 440 -243.34 L 440 -117.85 L 440 -117.85 L 380 -117.85 L 380 -142.45 L 350 -142.45 L 350 -142.45 L 290 -142.45 L 290 -165.92 L 230 -165.92 L 230 -165.92 L 200 -165.92 L 200 -186.74 L 140 -186.74 L 140 -199.6 L 110 -199.6 Z" fill="#16403c"/>
<path d="M 80 -305 L 110 -305 L 110 -285 L 140 -285 L 140 -265 L 200 -265 L 200 -242.14 L 230 -242.14 L 290 -242.14 L 290 -214.71 L 350 -214.71 L 380 -214.71 L 380 -178.14 L 440 -178.14" fill="none" stroke="#64d9c2" stroke-width="1.71" stroke-miterlimit="10"/>
<path d="M 136 -260 L 144 -270" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 226 -237.14 L 234 -247.14" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 346 -209.71 L 354 -219.71" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 436 -173.14 L 444 -183.14" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<text x="64" y="-40.2" textLength="31.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">At risk</text>
<text x="80" y="-40.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="140" y="-40.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">9</text>
<text x="200" y="-40.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">7</text>
<text x="260" y="-40.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="320" y="-40.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="380" y="-40.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="440" y="-40.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
</svg>
<!-- /fig -->

## 按相同月份列出两组人数

两组共用查询月份，风险人数包含当月才发生事件或删失的人。B 组最后一人在第 10 月发生事件，曲线降至零并在该月结束。第 12 月的风险表仍列出 0。
横轴和人数表共用同一列月份。只画[坐标轴](../spec/chart.md#单独画轴与取点)后，用同一换算把表里的数字放在相应的刻度下面。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(470,330,12) as @t;
page @t:page;
draw @t:background;
[0,2,4,6,8,10,12] as @ticks;
@plot:scale:frame([80,105],[440,305],
    options(min=0,max=12,ticks=@ticks,title="Month"),
    options(min=0,max=1,ticks=options(step=0.2),grid=true,title="Survival")) as @f;
[[1,1],[2,1],[2,0],[4,1],[5,0],[7,1],[9,0],[10,1],[12,0],[12,0]] as @a;
[[2,1],[3,0],[3,1],[4,1],[6,0],[6,1],[8,1],[10,1]] as @b;
draw @f:chart | with(style=@t:chart,axes_only=true);
each [[@a,"A",@t:accent,45],[@b,"B",@t:warm,24]] as [@data,@id,@ink,@base] {
    @plot:stat:km(@data) as @rows;
    draw line(map(@plot:geom:survival_steps(@rows),([x,y])=>@f:at(@x,@y)),style=@t:line,stroke=@ink);
    each filter(@rows,r=>@r:censored>0) as @r {
        @f:at(@r:time,@r:survival) as [@x,@y];
        draw line([@x-4,@y-5],[@x+4,@y+5],stroke=@ink,width=2);
    }
    draw text([64,@base],@id,anchor="east",style=@t:label,color=@ink);
    each zip_strict(@ticks,@plot:stat:risk(@rows,@ticks)) as [@t0,@n] {
        draw text([@f:x(@t0),@base],str(@n),anchor="center",style=@t:label);
    }
}
```

<!-- fig survival-risk -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -330 470 330" width="470" height="330">
<rect x="0" y="-330" width="470" height="330" rx="0" fill="#04060a"/>
<path d="M 80 -105 L 80 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="80" y="-84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 140 -105 L 140 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="140" y="-84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 200 -105 L 200 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="200" y="-84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 260 -105 L 260 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="260" y="-84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 320 -105 L 320 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="320" y="-84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 380 -105 L 380 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="380" y="-84" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 440 -105 L 440 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="440" y="-84" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">12</text>
<path d="M 80 -105 L 440 -105" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="260" y="-64.6" textLength="34.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Month</text>
<path d="M 80 -105 L 75 -105" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="71" y="-100.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0.0</text>
<path d="M 80 -145 L 440 -145" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 80 -145 L 75 -145" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="71" y="-140.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0.2</text>
<path d="M 80 -185 L 440 -185" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 80 -185 L 75 -185" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="71" y="-180.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0.4</text>
<path d="M 80 -225 L 440 -225" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 80 -225 L 75 -225" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="71" y="-220.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0.6</text>
<path d="M 80 -265 L 440 -265" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 80 -265 L 75 -265" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="71" y="-260.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0.8</text>
<path d="M 80 -305 L 440 -305" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 80 -305 L 75 -305" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="71" y="-300.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1.0</text>
<path d="M 80 -105 L 80 -305" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="43.52" y="-200.2" transform="rotate(-90 43.52 -205)" textLength="41.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Survival</text>
<path d="M 80 -305 L 110 -305 L 110 -285 L 140 -285 L 140 -265 L 200 -265 L 200 -242.14 L 230 -242.14 L 290 -242.14 L 290 -214.71 L 350 -214.71 L 380 -214.71 L 380 -178.14 L 440 -178.14" fill="none" stroke="#64d9c2" stroke-width="1.71" stroke-miterlimit="10"/>
<path d="M 136 -260 L 144 -270" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 226 -237.14 L 234 -247.14" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 346 -209.71 L 354 -219.71" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 436 -173.14 L 444 -183.14" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<text x="64" y="-40.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#64d9c2" text-anchor="end">A</text>
<text x="80" y="-40.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="140" y="-40.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">9</text>
<text x="200" y="-40.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">7</text>
<text x="260" y="-40.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="320" y="-40.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="380" y="-40.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="440" y="-40.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 80 -305 L 140 -305 L 140 -280 L 170 -280 L 170 -255 L 200 -255 L 200 -225 L 260 -225 L 260 -195 L 320 -195 L 320 -150 L 380 -150 L 380 -105" fill="none" stroke="#ffae78" stroke-width="1.71" stroke-miterlimit="10"/>
<path d="M 166 -250 L 174 -260" fill="none" stroke="#ffae78" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 256 -190 L 264 -200" fill="none" stroke="#ffae78" stroke-width="2" stroke-miterlimit="10"/>
<text x="64" y="-19.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffae78" text-anchor="end">B</text>
<text x="80" y="-19.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="140" y="-19.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="200" y="-19.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="260" y="-19.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="320" y="-19.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="380" y="-19.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="440" y="-19.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0</text>
</svg>
<!-- /fig -->

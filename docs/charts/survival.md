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

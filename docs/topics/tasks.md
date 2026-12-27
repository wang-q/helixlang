# 微秒级的任务时段

[时段表](tasks.tsv)取自 G2 [微秒区间图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-range-micro/)。
以 `2023-06-28 03:30:33.900000` 为原点，把起止时刻写成相对微秒数。首段开始时刻为 `03:30:33.900123`，表中写 123。
先做这一步，再把数值[交给图稿](../spec/chart.md#数值精度)。运行 `hxs main.hxs --data docs/topics/tasks.tsv`。

## 同一行保留多个时段

同一个任务有多个起止区间。按任务取组，每个任务占一行，各区间按输入次序绘制。
横轴长 300，范围为 0 到 3000 微秒。每行高 32。蓝色表示状态 0，橙色表示状态 1。
检查端点和状态后再求差，倒序或越界时用任务名和组内序号定位。零时长保留任务名，省去矩形。相接处没有留白，重叠时后画的段盖在上面。

```hxs
group_by(@tasks,r => @r:task) as @groups;
count(@groups) as @n;
draw rect([-66,-32],[330,32*@n+27],fill="bg",stroke="none");
draw text([0,32*@n+12],"Time (us)",size=11,anchor="west");
each range(0,3001,step=500) as @t {
    draw line([@t/10,0],[@t/10,32*@n],stroke="border");
    draw text([@t/10,-12],@t,decimals=0,size=11,anchor="center");
}
each zip_strict(range(0,@n),@groups) as [@i,@g] {
    first(@g) as @name;
    32*(@n-@i)-16 as @y;
    draw text([-8,@y],@name,size=11,anchor="east");
    each zip_strict(range(1,count(last(@g))+1),last(@g)) as [@j,@r] {
        @r:start>=0 and @r:start<=@r:end and @r:end<=3000
            and (@r:status==0 or @r:status==1) as @ok;
        fmt("%(@name) #%(@j)") as @id;
        [["key",@id],["row",@r]] as @entry;
        row_by_key(if(@ok,[@entry],[]),@id) as @checked;
        each filter([@checked:row],v => @v:start<@v:end) as @v {
            draw rect([@v:start/10,@y-10],[@v:end/10,@y+10],
                fill=if(@v:status==0,"accent","warm"),stroke="none");
        }
    }
}
```

<!-- fig task-spans -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-66 -59 396 91" width="396" height="91">
<rect x="-66" y="-59" width="396" height="91" rx="0" fill="#04060a"/>
<text x="0" y="-39.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Time (us)</text>
<path d="M 0 -0 L 0 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="16.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 50 -0 L 50 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="16.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">500</text>
<path d="M 100 -0 L 100 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="16.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1000</text>
<path d="M 150 -0 L 150 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="16.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1500</text>
<path d="M 200 -0 L 200 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="16.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
<path d="M 250 -0 L 250 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="16.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2500</text>
<path d="M 300 -0 L 300 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="16.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3000</text>
<text x="-8" y="-11.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">task0</text>
<rect x="12.3" y="-26" width="55.5" height="20" rx="0" fill="#73d9ff"/>
<rect x="112.3" y="-26" width="155.5" height="20" rx="0" fill="#ffb861"/>
</svg>
<!-- /fig -->

`task0` 的两段分别持续 555、1555 微秒，图上长 55.5 和 155.5。前段在 678 结束，后段从 1123 开始，
中间留出的 44.5 个逻辑像素对应 445 微秒。

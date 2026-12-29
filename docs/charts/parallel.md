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

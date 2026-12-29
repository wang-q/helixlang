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

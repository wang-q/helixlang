# 相关矩阵与散点矩阵

两图共用四列模拟观测，每列九项。同行的 A 和 B 相加等于 100，C 是 A 离 5 的距离的平方，D 恒为 7。[`@plot:stat:cor`](../INTEGRATIONS.md#成对统计与共享尺度)按行号配对。

## 区分零相关和没有定义

青色表示正相关，橙色表示负相关。A 与 B 的系数是 −1，A 与 C 的系数是 0。D 的方差为零，连对角格也标作 NA。

```hxs
import("plot.hxs") as @plot;
draw rect([-48,-30],[380,397],fill="bg",stroke="none");
[[1,2,3,4,5,6,7,8,9],[99,98,97,96,95,94,93,92,91],
 [16,9,4,1,0,1,4,9,16],[7,7,7,7,7,7,7,7,7]] as @cols;
["A","B","C","D"] as @names;
@plot:stat:cor(@cols) as @m;
each range(0,4) as @i {
    92*(3-@i) as @y;
    draw text([-17,@y+43],item(@names,@i),size=14,anchor="center");
    draw text([92*@i+43,378],item(@names,@i),size=14,anchor="center");
    each range(0,4) as @j {
        92*@j as @x;

        item(item(@m,@i),@j) as @r;
        if(is_null(@r),"#172231",if(abs(@r)<0.0001,"#304357",if(@r>0,"#176859","#93492e"))) as @color;
        draw rect([@x,@y],[@x+86,@y+86],fill=@color,stroke="none");
        if(is_null(@r),"NA",if(abs(@r)<0.0001,"0.00",fmt("%(@r:.2)"))) as @t;
        draw text([@x+43,@y+43],@t,anchor="center",size=15);

    }
}
```

<!-- fig matrix-pearson -->

## 每列共用一种尺度

列名指定横坐标，行名指定纵坐标。A 从 1 到 9，C 从 0 到 16，分别占 70 个逻辑像素。第三行第一格是一条 U 形点列，说明零相关仍可能有确定关系。D 的点落在面板中线，重合的点只看见一个。

```hxs
import("plot.hxs") as @plot;
draw rect([-48,-30],[380,397],fill="bg",stroke="none");
[[1,2,3,4,5,6,7,8,9],[99,98,97,96,95,94,93,92,91],
 [16,9,4,1,0,1,4,9,16],[7,7,7,7,7,7,7,7,7]] as @cols;
["A","B","C","D"] as @names;
@plot:scale:columns(@cols,70) as @p;
each range(0,4) as @i {
    92*(3-@i) as @y;
    draw text([-17,@y+43],item(@names,@i),size=14,anchor="center");
    draw text([92*@i+43,378],item(@names,@i),size=14,anchor="center");
    each range(0,4) as @j {
        92*@j as @x;

        draw rect([@x,@y],[@x+86,@y+86],fill="#1c2e41",stroke="none");
        each zip_strict(item(@p,@j),item(@p,@i)) as [@u,@v] {
            draw circle([@x+8+@u,@y+8+@v],3,fill=if(@i==@j,"#97b0ff","#70dbc1"),stroke="none");
        }

    }
}
```

<!-- fig matrix-pairs -->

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

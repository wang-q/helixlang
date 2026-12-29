# 蜂群图与抖动图

同一批模拟评分中，横向偏移只用于区分点。两张图的纵坐标和样本次序相同，见[离散点的位置](../INTEGRATIONS.md#离散点与密度层)。

## 按直径腾出空位

B 组有七个 6 分。横向依次占据中间、右、左三个位置，再向两侧扩展。圆心至少相距 11，包含半径 5 和边线。

```hxs
import("plot.hxs") as @plot;
draw rect([-42,-43],[365,224],fill="bg",stroke="none");
each [0,2,4,6,8,10] as @v {
    draw line([0,20*@v],[340,20*@v],stroke="#26384a");
    draw text([-12,20*@v],str(@v),anchor="east",size=11);
}
each [[60,"A","#69d6c1",[2,3,3,4,4,4,4,4,5,5,6,6,7,8]],
      [170,"B","#9ab4ff",[1,2,4,5,6,6,6,6,6,6,6,7,8,9]],
      [280,"C","#ffac73",[3,5,5,6,7,7,8,8,8,8,9,9,9,10]]] as [@x,@id,@ink,@values] {
    map(@values,v=>20*@v) as @ys;
    @plot:position:swarm(@ys,11,45) as @offsets;
    each zip_strict(@ys,@offsets) as [@y,@dx] {
        draw circle([@x+@dx,@y],5,fill=alpha(@ink,0.84),stroke="bg");
    }
    draw text([@x,-20],@id,size=13,anchor="center");
}
```

<!-- fig swarm-lanes -->

## 按行号打散

用行号产生固定偏移，半宽为 38。B 组的七个 6 分仍在同一高度。抖动不检查圆心间距，不能靠数可见的圆来确定样本量。

```hxs
import("plot.hxs") as @plot;
draw rect([-42,-43],[365,224],fill="bg",stroke="none");
each [0,2,4,6,8,10] as @v {
    draw line([0,20*@v],[340,20*@v],stroke="#26384a");
    draw text([-12,20*@v],str(@v),anchor="east",size=11);
}
each [[60,"A","#69d6c1",[2,3,3,4,4,4,4,4,5,5,6,6,7,8]],
      [170,"B","#9ab4ff",[1,2,4,5,6,6,6,6,6,6,6,7,8,9]],
      [280,"C","#ffac73",[3,5,5,6,7,7,8,8,8,8,9,9,9,10]]] as [@x,@id,@ink,@values] {
    map(@values,v=>20*@v) as @ys;
    map(range(0,count(@ys)),i=>@plot:position:jitter(@i,38)) as @offsets;
    each zip_strict(@ys,@offsets) as [@y,@dx] {
        draw circle([@x+@dx,@y],5,fill=alpha(@ink,0.84),stroke="bg");
    }
    draw text([@x,-20],@id,size=13,anchor="center");
}
```

<!-- fig swarm-jitter -->

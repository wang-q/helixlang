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

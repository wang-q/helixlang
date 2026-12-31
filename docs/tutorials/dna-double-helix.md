# DNA 双螺旋的前后遮挡

[教程目录](README.md) · [完整图稿](../examples/dna-double-helix/dna-double-helix.hxs) · [图稿集](https://wang-q.github.io/helixlang/#gallery/examples/dna-double-helix) · [在线编辑](https://wang-q.github.io/helixlang/#play/dna-double-helix)

从左端的 3′ 沿蓝绿色骨架向右看。第一次相交时，它盖住紫色骨架。第二次相交时，
紫色骨架从它前面经过。两条骨架共交叉六次，连接它们的彩色短线表示 31 对碱基。

![蓝绿色与紫色骨架交替从前方经过。上方相邻的两个花括号左窄右宽，分别标出小沟和大沟。下方括号对准蓝绿色骨架的相邻波谷，括住 10 对碱基](../examples/dna-double-helix/dna-double-helix.png)

同一条骨架上，深色段在前，浅色段在后。最左边的一对碱基与图例左列对应，
上半段是橙红色的 A，下半段是黄色的 T。第二对仍是 A 和 T，上下位置互换。

## 独立示例

先画一圈，让两条骨架相差半圈。每条骨架分成左右两段，中间加四条黄色竖线。

```hxs
draw group(depth=-2) {
    draw rect([-10,-50],[210,50],fill="#ffffff",stroke="none");
}
each [[0,1],[100,-1]] as [@x,@side] {
    each [[@side,"#264653"],[-@side,"#6d597a"]] as [@d,@ink] {
        40*@d as @y;
        draw group(depth=@d) {
            draw line([@x,@y],cosine([@x+50,0]),sine([@x+100,-@y]),
                width=9,cap="round",stroke=if(@d>0,@ink,mix(@ink,"#ffffff",0.48)));
        }
    }
}
each [25,75,125,175] as @x {
    draw line([@x,-28],[@x,28],width=5,stroke="#e9c46a");
}
```

外层的 `each` 先画左半圈，再画右半圈。内层的 `@d` 取 1 时，路径从纵坐标 40 降到 −40，
取 −1 时则从 −40 升到 40。每段用[余弦和正弦](../spec/paths.md#正弦与余弦)各画四分之一圈，
两段接在横坐标 100 处，接缝两侧的切线都水平。

`depth` 决定[图层内的次序](../spec/painting.md#图层内的次序)，值小的先画。
白底取 −2，浅色骨架取 −1，黄色竖线用默认值 0，深色骨架取 1。
在横坐标 50 处，蓝绿色这段的 `@d` 为 1。在横坐标 150 处，换成紫色这段的 `@d` 为 1。
竖线写在最后，绘制时排在两段骨架之间。最左边的竖线上端被蓝绿色骨架盖住，下端盖住浅紫色骨架。

## 从圈数算出位置

完整图稿用 `@bases` 保存第一条链的碱基。`@partner` 给出另一条链同一位置的碱基，
`@ink` 给出每种碱基的颜色，图底的图例也从这张表取色。

```hxs
str:split("ATGCGATTACAGGCTTACGATCGGATCCTAG","") as @bases;
[["A","T"],["T","A"],["C","G"],["G","C"]] as @partner;
[["A","#e76f51"],["T","#e9c46a"],["G","#2a9d8f"],["C","#457b9d"]] as @ink;
```

这张示意图用 100 个逻辑像素表示 1 nm。相邻碱基对沿轴相距 0.34 nm，每圈画 10 对，
一圈的长度 `@pitch` 为 340。31 对碱基占 3.1 圈，两条骨架的横坐标都从 0 到 1054。

```hxs
100 as @nm;
@nm as @radius;
0.34*@nm as @rise;
10 as @perTurn;
@perTurn*@rise as @pitch;
3/8 as @lag;
count(@bases)/@perTurn as @turns;
count(@bases)*@rise as @length;
```

每条骨架用四项记录相位偏移、颜色和左右两端的标记。蓝绿色骨架从左到右是 3′ 到 5′，
紫色骨架的两个标记相反。紫色骨架比蓝绿色骨架晚 3/8 圈到达最高点。

```hxs
q(\mathbf{3}^{\prime}) as @three;
q(\mathbf{5}^{\prime}) as @five;
[[0,"#264653",@three,@five],[@lag,"#6d597a",@five,@three]] as @strands;
```

用 `@u` 表示从左端走过的圈数，横坐标为 `@pitch*@u`。减去各自的相位偏移 `@s`，
再将圈数换算成弧度，就得到两条骨架在这个位置的转角。

```hxs
((u,s)=>rad(360*(@u-@s))) as @angle;
((u,s)=>@radius*cos(@angle(@u,@s))) as @height;
```

转角的余弦乘半径给出纵坐标，正弦乘半径给出纵深。纵深为正时，骨架在螺旋轴的前方。
例如蓝绿色骨架从最高点出发，到 1/4 圈时纵坐标为 0，纵深为 100，离观察者最近。

## 在纵深为零处切分骨架

两条骨架投影相交时，纵坐标相同。第一次交叉在 3/16 圈处，两条骨架的转角分别是 67.5° 和 −67.5°。
这两个角的余弦相同，正弦一正一负。此时蓝绿色骨架在前，到半圈处的最低点才转到后方。

纵深为 0 的位置是 `@s+@k/2`，其中 `@k` 为整数。相邻两个位置之间，纵深的正负不变。
`max` 和 `min` 把首尾两段截在图稿范围内。

```hxs
8 as @pieces;
each @strands as [@s,@color,@start,@end] {
    each range(int(floor(-2*@s)),int(ceil(2*(@turns-@s)))) as @k {
        max(0,@s+@k/2) as @a;
        min(@turns,@s+(@k+1)/2) as @b;
```

紫色骨架从 `@k=-1` 开始，第一段从 0 到 3/8 圈。蓝绿色骨架的最后一段从 3 到 3.1 圈。
每条骨架各有七段。`@k` 为偶数的段放在碱基对前面，奇数的段放在后面，颜色中混入 48% 的白色。

```hxs
        @k%2==0 as @front;
        draw group(depth=if(@front,1,-1)) {
            draw curve(concat([@tangent(@a,@s)],@controls),width=13.5,cap="round",
                stroke=if(@front,@color,mix(@color,"#ffffff",0.48)));
        }
```

## 用切线接成一段骨架

首尾可能只有半圈的一部分。为了在任意角度开始和结束，完整图稿用三次曲线近似余弦。
`@tangent` 省略 `h` 时返回骨架上的点。给出 `h` 时，横坐标增加 `@pitch*@h`，
纵坐标按该点的切线斜率变化。

```hxs
((u,s,h=0)=>{
    @angle(@u,@s) as @a;
    [@pitch*(@u+@h), @radius*(cos(@a)-rad(360*@h)*sin(@a))]
}) as @tangent;
```

上面的 `@pieces` 把每段等分成八小段。每小段的第一个控制点从起点沿切线前进，第二个从终点沿切线后退，
横向距离各占小段宽度的三分之一。

```hxs
        (@b-@a)/@pieces as @step;
        flat_map(range(0,@pieces),i=>{
            @a+@i*@step as @u;
            [@tangent(@u,@s,h=@step/3), @tangent(@u+@step,@s,h=-@step/3),
             @tangent(@u+@step,@s)]
        }) as @controls;
```

`flat_map` 把八组“控制点、控制点、终点”排成一个数组。
`concat` 在最前面加上起点，`curve` 用这 25 个点[接成一条曲线](../spec/paths.md#接成一条曲线)。
相邻小段共用一个端点，端点两侧的控制点在同一条切线上。

## 在两条骨架之间画碱基对

每对碱基放在所占区间的中央。下标从 0 开始，第一对的横坐标是 17，最后一对是 1037，
左右各留半个间距。两个 `@height` 分别算出两端的纵坐标。

```hxs
    item(@bases,@i) as @base;
    (@i+0.5)/@perTurn as @u;
    @pitch*@u as @x;
    @height(@u,0) as @a;
    @height(@u,@lag) as @b;
    (@a+@b)/2 as @mid;
```

每一端向中点画出所在半段的 90%，中间留下全长的 10%。
`@fade` 按两个转角的平均值计算。同一对碱基共用这个比例，越靠前混入的白色越少，最多混入 36%。

```hxs
    0.18*(1-sin(@angle(@u,@lag/2))) as @fade;
    each [[@a,@base],[@b,lookup(@partner,@base)]] as [@y,@letter] {
        draw line([@x,@y],[@x,@mid+0.1*(@y-@mid)],width=9.5,
            stroke=mix(lookup(@ink,@letter),"#ffffff",@fade));
    }
```

`lookup(@partner,@base)` 从蓝绿色骨架上的碱基查出紫色骨架上的配对碱基。
图例每列也画两段竖线，中间留空。左列画 A 和 T，右列画 G 和 C。
每段取 `@ink` 里的原色，字母和全名与这一段的中点对齐。

## 标出小沟、大沟和尺寸

图上方的两个花括号从 1 圈处的蓝绿色波峰跨到 2 圈处的同色波峰。
中间的紫色波峰在 1.375 圈处，把这一圈分成两段。左边的 3/8 圈对应图中的小沟，右边的 5/8 圈对应大沟。

用 `@pitch` 乘以圈数，得到每个波峰的横坐标。两个[花括号](../spec/paths.md#括号的方向)从左向右画，
共用紫色波峰正上方的端点。`amplitude=21` 表示括号尖比两端高 21，文字居中放在括号尖上方。

```hxs
each [[1,1+@lag,"minor groove"],[1+@lag,2,"major groove"]] as [@a,@b,@name] {
    @pitch*@a as @l;
    @pitch*@b as @r;
    @radius+14 as @edge;
    draw brace([@l,@edge],[@r,@edge],amplitude=21,stroke="#747474",width=1.8);
    draw text([(@l+@r)/2,163],@name,style=@note,size=22);
}
```

三个波峰的横坐标依次为 340、467.5、680。两个花括号分别宽 127.5 和 212.5，合起来与下方的标尺等长。
右侧的尺寸线从负半径画到正半径，标出直径 2 nm。

## 用相邻波谷标出一圈

下方标尺的两端向上延伸，对准蓝绿色骨架的第二、第三个波谷。两个波谷在 1.5 圈和 2.5 圈处，
横坐标分别是 510 和 850。它们相距一个螺距，按图中的比例换算为 3.4 nm。

```hxs
1.5*@pitch as @x0;
@x0+@pitch as @x1;
-@radius-12 as @top;
-@radius-45 as @bottom;
options(stroke="#555555",width=2) as @dimension;
draw line([@x0,@top],[@x0,@bottom],[@x1,@bottom],[@x1,@top],style=@dimension);
```

从左往右数，括号内有 10 对碱基。第 16 对的横坐标是 527，第 25 对是 833。
它们距括号的左端和右端各 17，正好是相邻碱基对间距的一半。

## 改动图稿

- 在独立示例中把 `depth=@d` 改成 `depth=0`。两次交叉都由后写的紫色骨架盖住蓝绿色骨架，
  四条黄色竖线也会盖住两端的骨架。
- 在完整图稿中把 `3/8 as @lag` 改成 `1/4 as @lag`。两个花括号的公共端点随紫色波峰向左移到横坐标 425，
  左右两段分别宽 85 和 255。两端的蓝绿色波峰和各对碱基的横坐标保持原值。
- 把 `@mid+0.1*(@y-@mid)` 改成 `@mid`。每对碱基的两段在中点相接，骨架的位置不变。

## 与 CeTZ 图稿的对应关系

构图源自 Petar Veličković 的 [TikZ 图稿](https://github.com/PetarV-/TikZ/tree/86aee049f5355d77c598b936399e42caf8941e60/DNA)。
本图沿用 [DNA Double Helix](https://diagrams.janosh.dev/dna-double-helix) 的序列、比例和配色，
用白底衬出浅色骨架。原图的螺距标尺对准上方的两个波峰，这里用朝上开口的括号对准相邻的两个波谷。
[CeTZ 源码](https://github.com/janosh/diagrams/blob/main/assets/dna-double-helix/dna-double-helix.typ)
在每条骨架上取 401 个点，遇到纵深变号就另起一段。这里先算出纵深为零的位置，再逐段绘制三次曲线。

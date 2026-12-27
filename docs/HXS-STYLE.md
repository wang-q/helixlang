# HXS 数据图与库函数的写法

修改数据图时，先找出随行数、组数和面板数重复执行的部分。下面每节的两段程序在给定输入上产生相同的图或返回值。第一段保留容易重复计算的写法，第二段给出改法。遇到超限时，按[绘图问题排查与经验](LESSONS.md)逐段缩短图稿。

## H01 先构造系列，再放入新图表

每次调用 `line` 都返回已有系列和新系列。每条折线取八个点，系列数从 1 增至 K 时，这些返回值累计包含 K(K+1)/2 条折线。

```hxs
map(range(0,2), j => map(range(0,8), i => @i+@j)) as @ys;
draw reduce(@ys,chart([0,0],[200,120]),(c,y) => @c | line(x=range(0,8),y=@y));
```

一次组装时按原来的绘制顺序建立系列数组。图表已有 `items` 时要保留原有条目，避免重复字段。累加器只保存一个数时，仍可用 `reduce` 求和。

```hxs
map(range(0,2), j => map(range(0,8), i => @i+@j)) as @ys;
map(@ys,y => ["line",options(x=range(0,8),y=@y)]) as @items;
draw concat(chart([0,0],[200,120]),[["items",@items]]);
```

## H02 取组时计算整表扫描次数

每组筛一遍，全表有 N 行、G 组时需执行 N×G 次判定。

```hxs
[2,1,2,1,3] as @keys;
map([1,2,3],k => filter(@keys,v => @v==@k))
```

下面先稳定排序，再按相邻键的变化切片。五行数据的切片起点是 0、2、4，最后一个终点是 5。这里按键升序输出。若绘制顺序来自样式表，可直接用[分组库](INTEGRATIONS.md#分组库)按文本键取组。它用 `group_by` 保留组内原行序，再按样式表排组。只取一个组时直接筛选即可。

```hxs
sort_by([2,1,2,1,3],v => @v) as @keys;
count(@keys) as @n;
filter(range(0,@n),i => if(@i==0,true,item(@keys,@i)!=item(@keys,@i-1))) as @starts;
concat(@starts,[@n]) as @ends;
map(range(0,count(@starts)),j => slice(@keys,item(@starts,@j),end=item(@ends,@j+1)))
```

## H03 让取相同行的图层共用结果

两层都画平方值时，逐层计算会把每个数乘两次。

```hxs
[0,1,2] as @x;
draw chart([0,0],[200,120])
    | line(x=@x,y=map(@x,v => @v*@v))
    | scatter(x=@x,y=map(@x,v => @v*@v));
```

绑定一次计算结果。若折线需要删除缺失值而散点需要保留原行号，只共用筛选前的数据。

```hxs
[0,1,2] as @x;
map(@x,v => @v*@v) as @y;
draw chart([0,0],[200,120])
    | line(x=@x,y=@y)
    | scatter(x=@x,y=@y);
```

## H04 分开面板共用的计算和各自的布局

下面两个面板取相同的观测，分别画折线和散点。每个面板都做了一次筛选。

```hxs
[1,-2,3] as @raw;
draw chart([0,0],[200,120]) | line(x=[0,1],y=filter(@raw,v => @v>0));
draw chart([0,150],[200,270]) | scatter(x=[0,1],y=filter(@raw,v => @v>0));
```

把筛选移到两个面板之前。按不同纵坐标列排序时，每个面板仍须单独排序。

```hxs
[1,-2,3] as @raw;
filter(@raw,v => @v>0) as @y;
draw chart([0,0],[200,120]) | line(x=[0,1],y=@y);
draw chart([0,150],[200,270]) | scatter(x=[0,1],y=@y);
```

## H05 把不随组变化的配置移出循环

每次构造系列时都生成同一列横坐标。

```hxs
map([[1,3],[3,2]],y => ["line",options(x=range(0,2),y=@y)]) as @items;
draw concat(chart([0,0],[200,120]),[["items",@items]]);
```

先绑定横坐标。若该计算依赖当前组，或提前执行会使空表触发原来不会执行的取值，就保留在循环内。绑定只能省下重复生成的计算，宿主返回整个系列时仍按完整值计量。

```hxs
range(0,2) as @x;
map([[1,3],[3,2]],y => ["line",options(x=@x,y=@y)]) as @items;
draw concat(chart([0,0],[200,120]),[["items",@items]]);
```

若每组还要用 `with` 设置标记和图例，先改完样式，最后附上这组记录。这样每次修改样式返回的值都只含配置。见[最后附上数据行](maintenance/large-data-graphics.md#最后附上数据行)。

## H06 按需要的操作选择输入形式

将下面三行观测保存为 `samples.tsv`。用 `--data samples.tsv` 可以逐行取值。

```tsv
x	y
1	3
2	4
2	4
```

```hxs
draw chart([0,0],[200,120])
    | scatter(x=map(@samples,r => @r:x),y=map(@samples,r => @r:y));
```

只需数值轴和内置散点标记时，改用 `--columns samples.tsv`。两个重合点仍各画一次。需要文本分组或逐行执行函数时，保留记录输入。多次引用同一数值表的计量见[从 TSV 读表](HELIXLANG.md#294-从-tsv-读表)。

```hxs
draw chart([0,0],[200,120]) | scatter(data=@samples,x="x",y="y");
```

## H07 写明规模和测量终点

只记录最后一个计数，容易遗漏为取得计数而构造的中间数组。下例先生成所有平方值，再求个数。

```hxs
[1,2,3] as @x;
count(map(@x,v => @v*@v))
```

若只需输入行数，直接计数。若原先的转换还负责验证输入，就不能省略。例如输入中含有文本时，下例不会发现乘法类型错误。

```hxs
[1,2,3] as @x;
count(@x)
```

提交数据处理函数时，写明输入形式、行数、组数、面板数、每面板系列数和测量终点。上例只验证三个数的计数，未执行绘制。较大样本的记录见[规模回归](maintenance/hxs-libraries.md#数据图规模回归)。

## H08 保留行序和覆盖次序

轨迹依次经过横坐标 0、2、1。末段向左返回。后画的点覆盖折线。

```hxs
draw chart([0,0],[200,120])
    | line(x=[0,2,1],y=[1,3,2])
    | scatter(x=[0,2,1],y=[1,3,2]);
```

提取选项时保持行序，系列数组仍先放折线。若要画按横坐标排列的趋势线，应在该层明确排序。核对多组图还要检查同名图例、重合点的透明度以及后一组的折线是否盖住前一组的点。

```hxs
options(x=[0,2,1],y=[1,3,2]) as @data;
draw concat(chart([0,0],[200,120]),[["items",[["line",@data],["scatter",@data]]]]);
```

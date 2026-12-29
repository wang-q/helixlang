# 基因区间与共线区块

两份样本都用从 1 开始的坐标，区间包含首尾两个碱基。画成图时，第一个碱基占横坐标 0 到 1，
第 `i` 个碱基占 `i-1` 到 `i`。区间 `[start,end]` 因而从 `start-1` 画到 `end`，长度为 `end-start+1`。

[基因注释](#从-gff3-取四列)在一条序列上比较位置、长度和链方向。
[共线区块](#生成区块配对表)把一个区块在两条序列上的位置配成一对。这是另一份样本，坐标单独计算。

## 从 GFF3 取四列

[基因表](intervals/intervals.tsv)取自 intspan 的 `tests/spanr/NC_007942.gff`。
保留大豆叶绿体中起止位置都在 300 到 9500 bp 之间的六条 `gene` 记录。
每条记录都有一个 `Name` 属性，正链记作 1，负链记作 −1。

```sh
mkdir -p out
awk '
BEGIN { FS=OFS="\t"; print "gene","start","end","strand" }
$1=="NC_007942" && $3=="gene" && $4>=300 && $5<=9500 && ($7=="+" || $7=="-") {
  split($9,a,";")
  for (i in a) if (a[i] ~ /^Name=/) print substr(a[i],6),$4,$5,($7=="+" ? 1 : -1)
}
' ../intspan/tests/spanr/NC_007942.gff > out/intervals.tsv
diff docs/topics/intervals/intervals.tsv out/intervals.tsv
```

### 让两图共用行号

右图用[分类纵轴](../spec/chart.md#分类纵轴与条形)按表中次序从上往下画条形，左图用[数值轴](../INTEGRATIONS.md#数值轴与取点)定位箭头。
数值轴从下往上递增，所以用 `reverse` 倒排记录，再用 [`zip_strict`](../spec/data.md#多列等长检查) 配上从 1 开始的行号。
纵轴上下各留半行，两图的每行都高 30 个逻辑像素，右图省去重复的基因名。

横向位置各有一套单位。左图把起止边界除以 1000，按 kb 取点，箭头放在正链区间的右端或负链区间的左端。
右图的条长和右侧的数字都取 `@span` 算出的碱基数。

<!-- data intervals -->
```hxs
import("plot.hxs") as @plot;
count(@intervals) as @n;
30*@n as @h;
zip_strict(range(1,@n+1),reverse(@intervals)) as @rows;
map(@rows,([i,r])=>[@i,@r:gene]) as @ticks;
(r=>@r:end-@r:start+1) as @span;
draw rect([0,0],[644,@h+78],fill="bg",stroke="none");
draw text([82,@h+57],"NC_007942 (kb)",anchor="west",size=13);
draw text([452,@h+57],"Gene span (bp)",anchor="west",size=13);
@plot:scale:frame([82,34],[422,@h+34],options(min=0,max=10,ticks=options(step=2),grid=true),
    options(min=0.5,max=@n+0.5,ticks=@ticks)) as @f;
draw @f:chart | with(axes_only=true);
draw chart([452,34],[584,@h+34],y_axis=options(categorical=true,inner=true),
    x_axis=options(min=0,max=3000,ticks=options(step=1000)))
    | bar(data=@intervals,x=map(@intervals,@span),y="gene",fill="warm");
each @rows as [@i,@r] {
    @f:at((@r:start-1)/1000,@i) as @a;
    @f:at(@r:end/1000,@i) as @b;
    draw line(@a,@b,stroke="accent",width=2,arrow=if(@r:strand==1,"end","start"));
    draw text([628,@f:y(@i)],@span(@r),decimals=0,anchor="east",size=12);
}
```

<!-- fig gene-spans -->

`matK` 的 2011 到 3528 bp 落在 `trnK-UUU` 的范围内，两支箭头都指向左边。
右侧的 1518 和 2649 表示整个基因区间的长度，包含两端之间的全部碱基。

### 区间内部的两段注释

[基因表](intervals/intervals.tsv)每个基因只有一个区间。查看同一份 GFF3 中 `ID=GlmaCt002.r01` 的两条 `tRNA` 记录，可以读到两个内部边界。

```sh
awk -F '\t' '$3=="tRNA" && $9 ~ /^ID=GlmaCt002\.r01;/ { print $4,$5 }' ../intspan/tests/spanr/NC_007942.gff
```

两段分别覆盖 1638 到 1672 和 4250 到 4286。图稿按基因名筛选，每次用单元素数组接收结果。
表的行序可以改变。基因名缺失或重复时，解构会报错。
[热图矩形](../spec/chart.md#热图矩形)的外侧边界取自 `trnK-UUU` 的记录，内侧边界用上面查到的 1672 和 4250。
换用另一份注释时，这两个位置也要重新读取。

<!-- data intervals -->
```hxs
import("plot.hxs") as @plot;
filter(@intervals,r=>@r:gene=="trnK-UUU") as [@trna];
filter(@intervals,r=>@r:gene=="matK") as [@mat];
draw rect([0,0],[536,166],fill="bg",stroke="none");
@plot:scale:frame([84,56],[504,152],
    options(min=1600,max=4400,ticks=options(step=400),title="NC_007942 (bp)"),
    options(min=0.5,max=2.5,ticks=[[1,@mat:gene],[2,@trna:gene]])) as @f;
draw @f:chart
    | line(x=[@trna:start-1,@trna:end],y=[2,2],stroke="accent")
    | tile(x=[@trna:start-1,4250-1],upper=[1672,@trna:end],low=[1.8,1.8],high=[2.2,2.2],fill="accent");
draw line(@f:at(@mat:start-1,1),@f:at(@mat:end,1),stroke="warm",width=4,
    arrow=if(@mat:strand==1,"end","start"));
```

<!-- fig gene-structure -->

上方两个蓝框的宽度分别对应 35 和 37 bp，合计 72 bp。下方的橙色箭头标出负链上的 `matK`，
它的两个端点都在这两段之间。

### 从区间转成长度

只比较长度时，把起止位置换成碱基数。两端都计入，故用 `end-start+1`。
用基因名作[分类纵轴](../spec/chart.md#分类纵轴与条形)，每行高 30。横轴从 0 到 3000，每 10 bp 占一个逻辑像素。
按[实测字宽](../charts/bar.md#按字母倒序标频率)把读数写在条内或条外。

<!-- data intervals -->
```hxs
map(@intervals,r => @r:end-@r:start+1) as @lengths;
30*count(@lengths) as @h;
draw rect([-85,-32],[327,@h+12],fill="bg",stroke="none");
draw chart([0,0],[300,@h],y_axis=options(categorical=true),
    x_axis=options(min=0,max=3000,grid=true,ticks=options(step=1000)))
    | bar(data=@intervals,x=@lengths,y="gene",fill="accent");
each zip_strict(range(0,count(@lengths)),@lengths) as [@i,@bp] {
    @bp/10 as @w;
    fmt("%(@bp) bp") as @s;
    @w >= width(@s,11)+12 as @inside;
    draw text([@w+if(@inside,-6,6),@h-30*@i-15],@s,size=11,
        anchor=if(@inside,"east","west"),color=if(@inside,"bg","text"));
}
```

<!-- fig gene-lengths -->

psbA 长 1062 bp，标签右端在横坐标 100.2。atpE 长 405 bp，标签左端在 46.5。
两条都从零起量。要判断 trnK-UUU 和 matK 是否重叠，仍需看[区间图](#让两图共用行号)。

## 生成区块配对表

hnsm 的 `tests/synt/small_1_2_500.tsv` 记录两条测试序列的三个共线区块。
每个 `Block_ID` 在两条序列上各占一行。[配对表](intervals/synt.tsv)把两行的边界放在同一行。
下列命令只接受这两条序列，缺少配对、同侧重复或两行的 `Round` 不一致时会退出并报错。

```sh
mkdir -p out
awk -F '\t' '
function fail(id) {
  print "Invalid block " id > "/dev/stderr"
  exit 1
}
BEGIN { OFS="\t"; print "id","a","b","c","d","round" }
NR>1 {
  if ($2 !~ /^small_[12]\.seq1\([+-]\):[0-9]+-[0-9]+$/) fail($1)
  split($2,v,":"); split(v[2],p,"-")
  i=($2 ~ /^small_1/) ? 1 : 2
  if (++seen[$1,i]>1 || ($1 in rounds && rounds[$1]!=$4)) fail($1)
  rounds[$1]=$4
  rev=($2 ~ /\(-\)/)
  l[$1,i]=p[1+rev]; r[$1,i]=p[2-rev]
  if (++n[$1]==2) print $1,l[$1,1],r[$1,1],l[$1,2],r[$1,2],$4
}
END { for (id in n) if (n[id]!=2) fail(id) }
' ../hnsm/tests/synt/small_1_2_500.tsv > out/synt.tsv
diff docs/topics/intervals/synt.tsv out/synt.tsv
```

### 按区块编号配对

`a`、`b` 取第一条序列的两端，`c`、`d` 取第二条序列的两端。制表时先把负向区间的起止位置调换。
画图时 `@edges` 从数值较小的一端减去 1，保留两端的排列次序。
`@f:at` 把区间边界放在两条序列各自的纵坐标上，每条带按上方两端、下方两端的逆序[闭合](../spec/paths.md#收口)。

<!-- data synt -->
```hxs
import("plot.hxs") as @plot;
draw rect([0,0],[572,204],fill="bg",stroke="none");
@plot:scale:frame([76,56],[550,184],
    options(min=0,max=1600,ticks=options(step=200),title="Position (bp)"),
    options(min=0,max=1,ticks=[[0,"small_2"],[1,"small_1"]])) as @f;
draw @f:chart | with(axes_only=true);
((a,b)=>if(@a<=@b,[@a-1,@b],[@a,@b-1])) as @edges;
each @synt as @r {
    @edges(@r:a,@r:b) as [@a,@b];
    @edges(@r:c,@r:d) as [@c,@d];
    draw line(@f:at(@a,1),@f:at(@b,1),@f:at(@d,0),@f:at(@c,0),close=true,
        fill=if(@r:round==501,"accent","warm"),opacity=0.85,stroke="bg");
    (@a+@b+@c+@d)/4 as @mid;
    draw text(@f:at(@mid,0.58),fmt("Block %(:.0)",@r:id),anchor="center",color="bg",size=12);
    draw text(@f:at(@mid,0.42),fmt("Round %(:.0)",@r:round),anchor="center",color="bg",size=11);
}
```

<!-- fig synteny-blocks -->

两条序列上，同一区块的起止位置与方向相同，条带的两侧都竖直。
蓝色区块 0 的 `Round` 为 501，从第 250 个碱基到第 1339 个碱基，覆盖 1090 bp。
两侧橙色区块的 `Round` 都是 11。左边一个在第 249 个碱基结束，恰好接上蓝色区块的左边界。

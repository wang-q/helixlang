# FastQC 报告中的碱基组成

anchr 的 FastQC 测试报告给出了各位置的碱基百分比。前九个位置逐个列出，第十个位置起有合并区间。[示例表](composition.tsv)只取前九个位置。

## 生成数据表

```sh
mkdir -p out
awk -F '\t' '
BEGIN { OFS="\t"; print "pos","g","a","t","c" }
/^>>Per base sequence content/ { active=1; next }
/^>>END_MODULE/ { active=0 }
active && $1 ~ /^[1-9]$/ { print $1,$2,$3,$4,$5 }
' ../anchr/tests/qc/golden/R1.2k_fastqc/fastqc_data.txt > out/composition.tsv
diff docs/topics/composition.tsv out/composition.tsv
```

## 按列累加并映射颜色

A 用[堆叠柱](../spec/chart.md#分类轴与柱形)画每个位置的四列百分数，从下往上依次是 G、A、T、C。
四列之和在舍入误差内为 100%，纵轴只指定下限，保留末段的[实际端点](../LESSONS.md#百分比堆叠在上限-100-处报错)。

B 把四列转成四行。`@plot:geom:tiles` 从下往上读矩阵，因此先给 C，最后给 G。
每一列占一个单位宽，位置标签放在半格处，与 A 的柱中心对齐。
[热图矩形](../spec/chart.md#热图矩形)和色带都用 `@domain` 与 `@colors`，将 18% 到 30% 映射到同一组颜色。

```hxs
import("plot.hxs") as @plot;
draw rect([0,0],[540,364],fill="bg",stroke="none");
draw text([18,341],"A    Base composition",size=14,anchor="west");
sort_by(@composition,r=>@r:pos) as @rows;
draw chart([60,200],[456,314],stacked=true,x_axis=options(categorical=true,inner=true),
    y_axis=options(min=0,ticks=options(step=25,suffix="%")))
    | bar(data=@rows,x="pos",y="g",fill="accent",legend="G")
    | bar(data=@rows,x="pos",y="a",fill="warm",legend="A")
    | bar(data=@rows,x="pos",y="t",fill="#96d3a7",legend="T")
    | bar(data=@rows,x="pos",y="c",fill="#ab93eb",legend="C");
draw text([18,166],"B    Share per base (%)",size=14,anchor="west");
[18,30] as @domain;
["border","accent"] as @colors;
draw @plot:scale:color_bar(@domain,@colors,162) | with(at=[294,166]);
map(["c","t","a","g"],k=>map(@rows,r=>lookup(@r,@k))) as @matrix;
count(@rows) as @n;
@plot:geom:tiles(@matrix,range(0,@n+1),range(0,5)) as @cells;
map(zip_strict(range(0,@n),@rows),([i,r])=>[@i+0.5,fmt("%(:.0)",@r:pos)]) as @ticks;
draw chart([60,56],[456,136],x_axis=options(ticks=@ticks,title="Position"),
    y_axis=options(ticks=[[0.5,"C"],[1.5,"T"],[2.5,"A"],[3.5,"G"]]))
    | tile(@cells | with(domain=@domain,palette=@colors));
```

<!-- fig composition-panels -->

第一列的 G 占 19.55%，第二列约为 27.96%。A 的第一条接缝从 25% 刻度下方升到上方，
B 的 G 行中第二格也比第一格亮。

## 用线型和点形区分四列

同一张表也可以用单色画出四列随位置的变化。A 和 T 用实线，G 和 C 用虚线。A 和 G 标圆圈，T 和 C 标叉。
只看圆圈分不出 A 和 G，只看实线分不出 A 和 T。[复合图例](../spec/chart.md#复合图例)在每个碱基旁边同时画出线型和点形。

```hxs
draw rect([0,0],[540,276],fill="bg");
draw text([20,252],"Base composition (%)",size=14,anchor="west");
group([circle([0,0],3.5,fill="bg",stroke="text",width=1.5)]) as @ring;
group([line([-3,-3],[3,3],width=1.8),line([-3,3],[3,-3],width=1.8)]) as @cross;
options(stroke="text",width=1.4) as @solid;
@solid | with(dash=[4,2]) as @broken;
(base => options(data=@composition,x="pos",y=@base,legend_key=["base",@base])) as @column;
draw chart([54,54],[454,224],x_axis=options(ticks=options(step=1),title="Position"),
    y_axis=options(min=18,max=30,ticks=options(step=2),grid=true))
    | line(@column("a") | with(style=@solid))
    | line(@column("t") | with(style=@solid))
    | line(@column("g") | with(style=@broken))
    | line(@column("c") | with(style=@broken))
    | scatter(@column("a") | with(mark=@ring,legend="A"))
    | scatter(@column("t") | with(mark=@cross,legend="T"))
    | scatter(@column("g") | with(mark=@ring,legend="G"))
    | scatter(@column("c") | with(mark=@cross,legend="C"));
```

<!-- fig base-trends -->

`@column("g")` 选择第 `g` 列，同时把它的折线和圆圈归到同一项。沿带圆圈的虚线从左往右看，
第 1 位的 19.55% 升到第 2 位的约 27.96%。第 4 位最高的是带叉的实线，对应 T 的 28.5%。

## 在同一行比较四种碱基

[横向堆叠](../spec/chart.md#分类纵轴与条形)每个位置一行，按 G、A、T、C 的次序从左到右排列。
四列已是百分数。保留全部读数，让横轴上限包含[浮点加法得到的实际端点](../LESSONS.md#百分比堆叠在上限-100-处报错)。
`suffix` 只给刻度加上百分号。

```hxs
draw rect([-28,-32],[482,194],fill="bg",stroke="none");
draw chart([0,0],[400,180],stacked=true,y_axis=options(categorical=true),
    x_axis=options(min=0,ticks=options(step=25,suffix="%")))
    | bar(data=@composition,x="g",y="pos",fill="accent",legend="G")
    | bar(data=@composition,x="a",y="pos",fill="warm",legend="A")
    | bar(data=@composition,x="t",y="pos",fill="#96d3a7",legend="T")
    | bar(data=@composition,x="c",y="pos",fill="#ab93eb",legend="C");
```

<!-- fig base-rows -->

首行 G 占 19.55%，第一条接缝在横坐标 78.2。第二行 G 的右端超过 25% 刻度。
如果输入的是计数，先按[每行总量](../charts/bar.md#按各地区原总量换算占比)换算。

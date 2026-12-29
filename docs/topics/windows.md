# 窗口 GC 含量与缺行

intspan 的 `ctg_2_1_.gc.tsv` 记录了长度为 100 bp 的窗口、GC 比例和信号。
横坐标取窗口起点与本段第一个起点的差。两段都在序列 2 上，取样间隔不同。

| 起点范围 | 怎样取数 | 对应图稿 |
| --- | --- | --- |
| 3626461 到 3626549 | 89 个连续起点，每隔 4 bp 取一次，共 23 行 | [折线与色条](#折线与色条对齐) |
| 3628165 到 3628199 | 保留范围内的全部记录，35 个可能的起点中有 8 行 | [缺行处断开](#缺失的二十七个起点) |

## 生成数据表

原表第二列乘 100 得到百分数。[采样表](windows/windows.tsv)和[缺行表](windows/gaps.tsv)都保留起点的相对位置。
用行号代替起点会把后一段中的缺口消掉。

```sh
mkdir -p out
awk -F '\t' '
BEGIN {
  OFS="\t"
  print "pos","gc" > "out/windows.tsv"
  print "pos","gc" > "out/gaps.tsv"
}
$1 ~ /^2:[0-9]+-[0-9]+$/ {
  split($1,p,/[:-]/)
  start=p[2]
  if (start>=3626461 && start<=3626549 && (start-3626461)%4==0)
    print start-3626461,100*$2 > "out/windows.tsv"
  if (start>=3628165 && start<=3628199)
    print start-3628165,100*$2 > "out/gaps.tsv"
}
' ../intspan/tests/rgr/ctg_2_1_.gc.tsv
diff docs/topics/windows/windows.tsv out/windows.tsv
diff docs/topics/windows/gaps.tsv out/gaps.tsv
```

## 折线与色条对齐

上图用 `line` 连接读数，`scatter` 标出采样位置。下图用[热图矩形](../spec/chart.md#热图矩形)给同一行的读数上色。
每格从 `pos-2` 到 `pos+2`，宽度取采样间隔。窗口本身仍长 100 bp。
两幅图共用 `@pos`，范围从 −2 到 90，首尾各留半格。`inner=true` 省去上图的刻度文字。
色块与右上角色带共用 15% 到 35% 的范围和同一组颜色。

<!-- data windows -->
```hxs
import("plot.hxs") as @plot;
draw rect([0,0],[540,266],fill="bg",stroke="none");
draw text([18,242],"GC per 100 bp window (%)",anchor="west",size=14);
[15,35] as @limits;
["border","accent"] as @colors;
draw @plot:scale:color_bar(@limits,@colors,162) | with(at=[358,244]);
options(min=-2,max=90,ticks=options(step=8),title="Window start relative to 3626461 (bp)") as @pos;
draw chart([60,104],[520,210],x_axis=@pos | with(inner=true),
    y_axis=options(min=first(@limits),max=last(@limits),ticks=options(step=5,suffix="%"),grid=true))
    | line(data=@windows,x="pos",y="gc",gap=4,stroke="accent",width=2)
    | scatter(data=@windows,x="pos",y="gc",r=2.5,stroke="accent");
draw chart([60,58],[520,80],x_axis=@pos,y_axis=options(ticks=[[0.5,"GC"]]))
    | tile(data=@windows,x=map(@windows,r=>@r:pos-2),upper=map(@windows,r=>@r:pos+2),
        low=map(@windows,r=>0),high=map(@windows,r=>1),tone="gc",domain=@limits,palette=@colors);
```

<!-- fig gc-windows -->

偏移 44 bp 的窗口 GC 含量为 18%。上图的点和下图第十二格的中心都在横坐标 290 处。
删去这一行后，40 和 48 相差 8 bp，超过 `gap=4`，折线在这里断开，色条也空出一格。

## 缺失的二十七个起点

[缺行表](windows/gaps.tsv)保留每个有记录的起点，预期间隔为 1 bp。
按[折线分段规则](../spec/chart.md#折线与误差带)设 `gap=1`，横坐标相差超过 1 的相邻两点不连线。
省略 `gap` 会从偏移 3 直接连到 31。

<!-- data gaps -->
```hxs
draw rect([0,0],[508,226],fill="bg",stroke="none");
draw text([18,202],"GC per 100 bp window",anchor="west",size=14);
draw chart([56,56],[464,178],
    x_axis=options(min=0,max=34,ticks=options(step=2),title="Window start relative to 3628165 (bp)"),
    y_axis=options(min=28,max=31,ticks=options(step=1,suffix="%"),grid=true))
    | line(data=@gaps,x="pos",y="gc",gap=1,stroke="accent",width=2)
    | scatter(data=@gaps,x="pos",y="gc",stroke="accent");
draw text([260,117],"No records at 4 to 30 bp",anchor="center",color="warm",size=12);
```

<!-- fig gaps -->

左边四个点的 GC 含量均为 30%，右边四个点均为 29%。从偏移 4 到 30 缺了 `31 − 3 − 1 = 27` 个起点。
若表里保留了缺测行，见[有效读数与缺口](../charts/line.md#有效读数与缺口)。
要按信号比较更多窗口，见[窗口 GC 含量的分组统计与分布](groups.md)。

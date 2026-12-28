# 基因区间与长度

[示例表](intervals.tsv)取自 intspan 仓库的 `tests/spanr/NC_007942.gff`，包含大豆叶绿体中起止位置都在 300 到 9500 bp 之间的六条 gene 记录。
左图按基因组位置排箭头，右图按同一行的区间长度画条形。两图共用纵坐标。

## 从 GFF3 取四列

这份样本每条 gene 记录都有一个 Name 属性，正链记作 1，负链记作 −1。

```sh
mkdir -p out
awk '
BEGIN { FS=OFS="\t"; print "gene","start","end","strand" }
$1=="NC_007942" && $3=="gene" && $4>=300 && $5<=9500 && ($7=="+" || $7=="-") {
  split($9,a,";")
  for (i in a) if (a[i] ~ /^Name=/) print substr(a[i],6),$4,$5,($7=="+" ? 1 : -1)
}
' ../intspan/tests/spanr/NC_007942.gff > out/intervals.tsv
diff docs/topics/intervals.tsv out/intervals.tsv
```

## 让两图共用行号

GFF3 的首尾碱基都计入长度。起点减一得到左边界，终点就是右边界。左图每 kb 占 34 像素，
所以区间中点与半长都按每 bp 0.017 像素换算。半长乘链方向，负链的箭头从右边界指向左边界。
右图每 bp 占 0.04 像素，数字给出原始长度。

第二个 `each` 用 [`zip_strict`](../spec/data.md#多列等长检查) 把行号与记录配对。第一行的纵坐标是 170，往后每行降低 27。
在图稿开头加上 `[] as @intervals;`，这段[空循环](../spec/programs.md#空循环也要读完块体)只留下两侧的标题和左图的刻度。

```hxs
draw rect([0,0],[620,225], fill="bg");
draw text([82,204],"NC_007942   /   kb", anchor="west", size=13);
draw text([452,204],"Gene span   /   bp", anchor="west", size=13);
each [0,2,4,6,8,10] as @k {
  draw line([82 + 34 * @k,22],[82 + 34 * @k,184], stroke="border");
  draw text([82 + 34 * @k,12],@k, size=11);
}
each @intervals | count() | range(0,_) | zip_strict(@intervals) as [@i,@row] {
  170 - 27 * @i as @y;
  @row:end - @row:start + 1 as @span;
  82 + (@row:start - 1 + @row:end) * 0.017 as @mid;
  @row:strand * @span * 0.017 as @half;
  draw text([12,@y],@row:gene, anchor="west", size=12);
  draw line([@mid - @half,@y],[@mid + @half,@y], stroke="accent", width=2, arrow="end");
  draw rect([452,@y - 4],[452 + @span * 0.04,@y + 4], fill="warm", stroke="none");
  draw text([605,@y],@span, decimals=0, anchor="east", size=12);
}
```

<!-- fig gene-spans -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -225 620 225" width="620" height="225">
<rect x="0" y="-225" width="620" height="225" rx="0" fill="#04060a"/>
<text x="82" y="-198.8" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">NC_007942   /   kb</text>
<text x="452" y="-198.8" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">Gene span   /   bp</text>
<path d="M 82 -22 L 82 -184" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="82" y="-12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0.0</text>
<path d="M 150 -22 L 150 -184" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="-12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">2.0</text>
<path d="M 218 -22 L 218 -184" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="218" y="-12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">4.0</text>
<path d="M 286 -22 L 286 -184" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="286" y="-12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">6.0</text>
<path d="M 354 -22 L 354 -184" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="354" y="-12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">8.0</text>
<path d="M 422 -22 L 422 -184" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="422" y="-12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">10.0</text>
<text x="12" y="-165.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">psbA</text>
<path d="M 128.78 -170 L 95.06 -170" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 92.68 -170 L 102.68 -165.8 L 102.68 -174.2 Z" fill="#73d9ff"/>
<rect x="452" y="-174" width="42.48" height="8" rx="0" fill="#ffb861"/>
<text x="605" y="-165.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1062</text>
<text x="12" y="-138.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">trnK-UUU</text>
<path d="M 227.72 -143 L 140.04 -143" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 137.66 -143 L 147.66 -138.8 L 147.66 -147.2 Z" fill="#73d9ff"/>
<rect x="452" y="-147" width="105.96" height="8" rx="0" fill="#ffb861"/>
<text x="605" y="-138.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">2649</text>
<text x="12" y="-111.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">matK</text>
<path d="M 201.95 -116 L 152.72 -116" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 150.34 -116 L 160.34 -111.8 L 160.34 -120.2 Z" fill="#73d9ff"/>
<rect x="452" y="-120" width="60.72" height="8" rx="0" fill="#ffb861"/>
<text x="605" y="-111.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1518</text>
<text x="12" y="-84.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">rbcL</text>
<path d="M 311.13 -89 L 264.95 -89" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 262.57 -89 L 272.57 -84.8 L 272.57 -93.2 Z" fill="#73d9ff"/>
<rect x="452" y="-93" width="57.12" height="8" rx="0" fill="#ffb861"/>
<text x="605" y="-84.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1428</text>
<text x="12" y="-57.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">atpB</text>
<path d="M 337.71 -62 L 386.23 -62" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 388.61 -62 L 378.61 -66.2 L 378.61 -57.8 Z" fill="#73d9ff"/>
<rect x="452" y="-66" width="59.88" height="8" rx="0" fill="#ffb861"/>
<text x="605" y="-57.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1497</text>
<text x="12" y="-30.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">atpE</text>
<path d="M 388.48 -35 L 399.87 -35" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 402.25 -35 L 392.25 -39.2 L 392.25 -30.8 Z" fill="#73d9ff"/>
<rect x="452" y="-39" width="16.2" height="8" rx="0" fill="#ffb861"/>
<text x="605" y="-30.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">405</text>
</svg>
<!-- /fig -->

`matK` 的 2011 到 3528 bp 落在 `trnK-UUU` 的区间内。两行分开后可以看出两支箭头都指向左边。
右侧的 1518 和 2649 包括两端之间的全部碱基，不能当作剪接后的长度。
图稿按六行、0 到 10 kb 排版。换表时要核对行数、坐标范围和链方向。

## 区间内部的两段注释

表中第二行是 trnK-UUU，第三行是 matK。同一份 GFF3 中，ID 为 `GlmaCt002.r01` 的两条 tRNA 记录分别覆盖
1638 到 1672 和 4250 到 4286。上方两个蓝框的宽度按这两段的 35 和 37 个碱基计算。
下方的橙色箭头画出负链上的 matK。它落在两段之间，整段都在 trnK-UUU 的基因范围内。
图稿按原表的行序取记录，两个内部边界直接取自这份 GFF3，换样本时要一起替换。

```hxs
draw rect([0,0],[530,156], fill="bg");
draw text([16,110],"trnK-UUU", anchor="west", size=12);
draw text([16,62],"matK", anchor="west", size=12);
item(@intervals,1) as @trna;
item(@intervals,2) as @mat;
83 + (@trna:start-1601)*0.15 as @start;
83 + (@trna:end-1600)*0.15 as @end;
draw line([@end,110],[@start,110], name="gene", stroke="accent");
draw rect([@start,102],[83 + (1672-1600)*0.15,118], fill="accent", stroke="none");
draw rect([83 + (4250-1601)*0.15,102],[@end,118], fill="accent", stroke="none");
draw line([83 + (@mat:end-1600)*0.15,62],[83 + (@mat:start-1601)*0.15,62], width=6, stroke="warm",
    arrow="end");
each [1600,2200,2800,3400,4000] as @p {
 draw text([83 + (@p-1600)*0.15,28],@p, decimals=0, size=11);
}
draw text([485,28],"bp", size=11);
```

<!-- fig gene-structure -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -156 530 156" width="530" height="156">
<rect x="0" y="-156" width="530" height="156" rx="0" fill="#04060a"/>
<text x="16" y="-105.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">trnK-UUU</text>
<text x="16" y="-57.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">matK</text>
<path d="M 485.9 -110 L 88.55 -110" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<rect x="88.55" y="-118" width="5.25" height="16" rx="0" fill="#73d9ff"/>
<rect x="480.35" y="-118" width="5.55" height="16" rx="0" fill="#73d9ff"/>
<path d="M 372.2 -62 L 151.64 -62" fill="none" stroke="#ffb861" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 144.5 -62 L 162.5 -54.44 L 162.5 -69.56 Z" fill="#ffb861"/>
<text x="83" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">1600</text>
<text x="173" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">2200</text>
<text x="263" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">2800</text>
<text x="353" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">3400</text>
<text x="443" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">4000</text>
<text x="485" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">bp</text>
</svg>
<!-- /fig -->

## 从区间转成长度

只比较长度时，把起止位置换成碱基数。两端都计入，故用 `end-start+1`。
用基因名作[分类纵轴](../spec/chart.md#分类纵轴与条形)，每行高 30。横轴从 0 到 3000，每 10 bp 占一个逻辑像素。
按[实测字宽](../charts/bar.md#按字母倒序标频率)把读数写在条内或条外。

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-85 -192 412 224" width="412" height="224">
<rect x="-85" y="-192" width="412" height="224" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 100 -0 L 100 -180" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1000</text>
<path d="M 200 -0 L 200 -180" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
<path d="M 300 -0 L 300 -180" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3000</text>
<path d="M 0 -0 L 300 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -15 L -5 -15" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-10.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">atpE</text>
<path d="M 0 -45 L -5 -45" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-40.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">atpB</text>
<path d="M 0 -75 L -5 -75" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-70.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">rbcL</text>
<path d="M 0 -105 L -5 -105" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-100.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">matK</text>
<path d="M 0 -135 L -5 -135" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-130.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">trnK-UUU</text>
<path d="M 0 -165 L -5 -165" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-160.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">psbA</text>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -153 L 106.2 -153 L 106.2 -177 L 0 -177 Z" fill="#73d9ff"/>
<path d="M 0 -123 L 264.9 -123 L 264.9 -147 L 0 -147 Z" fill="#73d9ff"/>
<path d="M 0 -93 L 151.8 -93 L 151.8 -117 L 0 -117 Z" fill="#73d9ff"/>
<path d="M 0 -63 L 142.8 -63 L 142.8 -87 L 0 -87 Z" fill="#73d9ff"/>
<path d="M 0 -33 L 149.7 -33 L 149.7 -57 L 0 -57 Z" fill="#73d9ff"/>
<path d="M 0 -3 L 40.5 -3 L 40.5 -27 L 0 -27 Z" fill="#73d9ff"/>
<text x="100.2" y="-160.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1062 bp</text>
<text x="258.9" y="-130.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2649 bp</text>
<text x="145.8" y="-100.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1518 bp</text>
<text x="136.8" y="-70.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1428 bp</text>
<text x="143.7" y="-40.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1497 bp</text>
<text x="46.5" y="-10.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">405 bp</text>
</svg>
<!-- /fig -->

psbA 长 1062 bp，标签右端在横坐标 100.2。atpE 长 405 bp，标签左端在 46.5。
两条都从零起量。要判断 trnK-UUU 和 matK 是否重叠，仍需看[区间图](#让两图共用行号)。

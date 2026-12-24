# 共线区块

hnsm 的 `tests/synt/small_1_2_500.tsv` 记录两条测试序列的三个共线区块。每个 Block_ID 在两条序列上各占一行。这里用原表的边界数值作图，图中宽度由区间决定。

## 生成数据表

从 HelixLang 仓库根目录运行下面的命令。画廊读取[已生成的表](synt.tsv)，可以直接修改图稿。

```sh
mkdir -p out
awk -F '\t' '
BEGIN { OFS="\t"; print "id","a","b","c","d","round" }
NR>1 {
  if ($2 !~ /^small_[12]\.seq1\([+-]\):[0-9]+-[0-9]+$/) exit 1
  split($2,v,":"); split(v[2],p,"-")
  i=($2 ~ /^small_1/) ? 1 : 2
  if (++seen[$1,i]>1) exit 1
  rev=($2 ~ /\(-\)/)
  l[$1,i]=p[1+rev]; r[$1,i]=p[2-rev]
  if (++count[$1]==2) print $1,l[$1,1],r[$1,1],l[$1,2],r[$1,2],$4
}
END { for (id in count) if (count[id]!=2) exit 1 }
' ../hnsm/tests/synt/small_1_2_500.tsv > out/synt.tsv
diff docs/topics/synt.tsv out/synt.tsv
```

## 按区块编号配对

每行的 a、b 是第一条序列的两端，c、d 是第二条序列的两端。负向区间先调换起止位置，同一条带按 a、b、d、c 的次序闭合。样本中两条序列的方向一致，三个区块上下对齐。
蓝色区块编号为 0，对应窗口参数 Round=501，左右两个橙色区块的 Round 都是 11。转换命令只处理该样本的两条 seq1，缺少配对或同侧重复时报错。

```hxs
draw rect([0,0],[550,186]) | fill("bg");
108 as @x;
0.26 as @k;
draw line([@x,46],[524,46]) | stroke("text_dim");
draw line([@x,134],[524,134]) | stroke("text_dim");
each @synt as @row {
  draw line([@x + @row:a * @k,134],[@x + @row:b * @k,134],
       [@x + @row:d * @k,46],[@x + @row:c * @k,46])
      | close() | fill(if(@row:round > 100,"accent","warm")) | opacity(0.65) | stroke("bg");
}
draw text([16,134],"small_1") | anchor("west") | size(13);
draw text([16,46],"small_2") | anchor("west") | size(13);
each @synt as @row {
  draw text([@x + (@row:a + @row:b) * 0.13,90],@row:id) | decimals(0) | color("bg") | size(14);
}
each [0,400,800,1200,1600] as @iPos {
  draw text([108 + @iPos*0.26,151],@iPos) | decimals(0) | size(11);
}
draw text([180,18],"Round 501") | color("accent") | size(12);
draw text([395,18],"Round 11") | color("warm") | size(12);
```

<!-- fig synteny-blocks -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -186 550 186" width="550" height="186">
<rect x="0" y="-186" width="550" height="186" rx="0" fill="#04060a"/>
<path d="M 108 -46 L 524 -46" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 108 -134 L 524 -134" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 173 -134 L 456.14 -134 L 456.14 -46 L 173 -46 Z" fill="#73d9ffa6" stroke="#04060aa6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 109.3 -134 L 172.74 -134 L 172.74 -46 L 109.3 -46 Z" fill="#ffb861a6" stroke="#04060aa6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 456.4 -134 L 519.84 -134 L 519.84 -46 L 456.4 -46 Z" fill="#ffb861a6" stroke="#04060aa6" stroke-width="1" stroke-miterlimit="10"/>
<text x="16" y="-128.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">small_1</text>
<text x="16" y="-40.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">small_2</text>
<text x="314.57" y="-90" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#04060a" text-anchor="start">0</text>
<text x="141.02" y="-90" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#04060a" text-anchor="start">1</text>
<text x="488.12" y="-90" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#04060a" text-anchor="start">2</text>
<text x="108" y="-151" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0</text>
<text x="212" y="-151" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">400</text>
<text x="316" y="-151" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">800</text>
<text x="420" y="-151" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">1200</text>
<text x="524" y="-151" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">1600</text>
<text x="180" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#73d9ff" text-anchor="start">Round 501</text>
<text x="395" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="start">Round 11</text>
</svg>
<!-- /fig -->

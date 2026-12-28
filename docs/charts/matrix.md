# 相关矩阵与散点矩阵

两图共用四列模拟观测，每列九项。同行的 A 和 B 相加等于 100，C 是 A 离 5 的距离的平方，D 恒为 7。[`@plot:stat:cor`](../INTEGRATIONS.md#成对统计与共享尺度)按行号配对。

## 区分零相关和没有定义

青色表示正相关，橙色表示负相关。A 与 B 的系数是 −1，A 与 C 的系数是 0。D 的方差为零，连对角格也标作 NA。

```hxs
import("plot.hxs") as @plot;
draw rect([-48,-30],[380,397],fill="bg",stroke="none");
[[1,2,3,4,5,6,7,8,9],[99,98,97,96,95,94,93,92,91],
 [16,9,4,1,0,1,4,9,16],[7,7,7,7,7,7,7,7,7]] as @cols;
["A","B","C","D"] as @names;
@plot:stat:cor(@cols) as @m;
each range(0,4) as @i {
    92*(3-@i) as @y;
    draw text([-17,@y+43],item(@names,@i),size=14,anchor="center");
    draw text([92*@i+43,378],item(@names,@i),size=14,anchor="center");
    each range(0,4) as @j {
        92*@j as @x;

        item(item(@m,@i),@j) as @r;
        if(is_null(@r),"#172231",if(abs(@r)<0.0001,"#304357",if(@r>0,"#176859","#93492e"))) as @color;
        draw rect([@x,@y],[@x+86,@y+86],fill=@color,stroke="none");
        if(is_null(@r),"NA",if(abs(@r)<0.0001,"0.00",fmt("%(@r:.2)"))) as @t;
        draw text([@x+43,@y+43],@t,anchor="center",size=15);

    }
}
```

<!-- fig matrix-pearson -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-48 -397 428 427" width="428" height="427">
<rect x="-48" y="-397" width="428" height="427" rx="0" fill="#04060a"/>
<text x="-17" y="-313.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">A</text>
<text x="43" y="-372.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">A</text>
<rect x="0" y="-362" width="86" height="86" rx="0" fill="#176859"/>
<text x="43" y="-313" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">1.00</text>
<rect x="92" y="-362" width="86" height="86" rx="0" fill="#93492e"/>
<text x="135" y="-313" textLength="31.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">-1.00</text>
<rect x="184" y="-362" width="86" height="86" rx="0" fill="#304357"/>
<text x="227" y="-313" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">0.00</text>
<rect x="276" y="-362" width="86" height="86" rx="0" fill="#172231"/>
<text x="319" y="-313" textLength="19.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">NA</text>
<text x="-17" y="-221.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">B</text>
<text x="135" y="-372.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">B</text>
<rect x="0" y="-270" width="86" height="86" rx="0" fill="#93492e"/>
<text x="43" y="-221" textLength="31.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">-1.00</text>
<rect x="92" y="-270" width="86" height="86" rx="0" fill="#176859"/>
<text x="135" y="-221" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">1.00</text>
<rect x="184" y="-270" width="86" height="86" rx="0" fill="#304357"/>
<text x="227" y="-221" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">0.00</text>
<rect x="276" y="-270" width="86" height="86" rx="0" fill="#172231"/>
<text x="319" y="-221" textLength="19.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">NA</text>
<text x="-17" y="-129.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">C</text>
<text x="227" y="-372.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">C</text>
<rect x="0" y="-178" width="86" height="86" rx="0" fill="#304357"/>
<text x="43" y="-129" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">0.00</text>
<rect x="92" y="-178" width="86" height="86" rx="0" fill="#304357"/>
<text x="135" y="-129" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">0.00</text>
<rect x="184" y="-178" width="86" height="86" rx="0" fill="#176859"/>
<text x="227" y="-129" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">1.00</text>
<rect x="276" y="-178" width="86" height="86" rx="0" fill="#172231"/>
<text x="319" y="-129" textLength="19.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">NA</text>
<text x="-17" y="-37.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">D</text>
<text x="319" y="-372.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">D</text>
<rect x="0" y="-86" width="86" height="86" rx="0" fill="#172231"/>
<text x="43" y="-37" textLength="19.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">NA</text>
<rect x="92" y="-86" width="86" height="86" rx="0" fill="#172231"/>
<text x="135" y="-37" textLength="19.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">NA</text>
<rect x="184" y="-86" width="86" height="86" rx="0" fill="#172231"/>
<text x="227" y="-37" textLength="19.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">NA</text>
<rect x="276" y="-86" width="86" height="86" rx="0" fill="#172231"/>
<text x="319" y="-37" textLength="19.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">NA</text>
</svg>
<!-- /fig -->

## 每列共用一种尺度

列名指定横坐标，行名指定纵坐标。A 从 1 到 9，C 从 0 到 16，分别占 70 个逻辑像素。第三行第一格是一条 U 形点列，说明零相关仍可能有确定关系。D 的点落在面板中线，重合的点只看见一个。

```hxs
import("plot.hxs") as @plot;
draw rect([-48,-30],[380,397],fill="bg",stroke="none");
[[1,2,3,4,5,6,7,8,9],[99,98,97,96,95,94,93,92,91],
 [16,9,4,1,0,1,4,9,16],[7,7,7,7,7,7,7,7,7]] as @cols;
["A","B","C","D"] as @names;
@plot:scale:columns(@cols,70) as @p;
each range(0,4) as @i {
    92*(3-@i) as @y;
    draw text([-17,@y+43],item(@names,@i),size=14,anchor="center");
    draw text([92*@i+43,378],item(@names,@i),size=14,anchor="center");
    each range(0,4) as @j {
        92*@j as @x;

        draw rect([@x,@y],[@x+86,@y+86],fill="#1c2e41",stroke="none");
        each zip_strict(item(@p,@j),item(@p,@i)) as [@u,@v] {
            draw circle([@x+8+@u,@y+8+@v],3,fill=if(@i==@j,"#97b0ff","#70dbc1"),stroke="none");
        }

    }
}
```

<!-- fig matrix-pairs -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-48 -397 428 427" width="428" height="427">
<rect x="-48" y="-397" width="428" height="427" rx="0" fill="#04060a"/>
<text x="-17" y="-313.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">A</text>
<text x="43" y="-372.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">A</text>
<rect x="0" y="-362" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="8" cy="-284" r="3" fill="#97b0ff"/>
<circle cx="16.75" cy="-292.75" r="3" fill="#97b0ff"/>
<circle cx="25.5" cy="-301.5" r="3" fill="#97b0ff"/>
<circle cx="34.25" cy="-310.25" r="3" fill="#97b0ff"/>
<circle cx="43" cy="-319" r="3" fill="#97b0ff"/>
<circle cx="51.75" cy="-327.75" r="3" fill="#97b0ff"/>
<circle cx="60.5" cy="-336.5" r="3" fill="#97b0ff"/>
<circle cx="69.25" cy="-345.25" r="3" fill="#97b0ff"/>
<circle cx="78" cy="-354" r="3" fill="#97b0ff"/>
<rect x="92" y="-362" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="170" cy="-284" r="3" fill="#70dbc1"/>
<circle cx="161.25" cy="-292.75" r="3" fill="#70dbc1"/>
<circle cx="152.5" cy="-301.5" r="3" fill="#70dbc1"/>
<circle cx="143.75" cy="-310.25" r="3" fill="#70dbc1"/>
<circle cx="135" cy="-319" r="3" fill="#70dbc1"/>
<circle cx="126.25" cy="-327.75" r="3" fill="#70dbc1"/>
<circle cx="117.5" cy="-336.5" r="3" fill="#70dbc1"/>
<circle cx="108.75" cy="-345.25" r="3" fill="#70dbc1"/>
<circle cx="100" cy="-354" r="3" fill="#70dbc1"/>
<rect x="184" y="-362" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="262" cy="-284" r="3" fill="#70dbc1"/>
<circle cx="231.38" cy="-292.75" r="3" fill="#70dbc1"/>
<circle cx="209.5" cy="-301.5" r="3" fill="#70dbc1"/>
<circle cx="196.38" cy="-310.25" r="3" fill="#70dbc1"/>
<circle cx="192" cy="-319" r="3" fill="#70dbc1"/>
<circle cx="196.38" cy="-327.75" r="3" fill="#70dbc1"/>
<circle cx="209.5" cy="-336.5" r="3" fill="#70dbc1"/>
<circle cx="231.38" cy="-345.25" r="3" fill="#70dbc1"/>
<circle cx="262" cy="-354" r="3" fill="#70dbc1"/>
<rect x="276" y="-362" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="319" cy="-284" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-292.75" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-301.5" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-310.25" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-319" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-327.75" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-336.5" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-345.25" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-354" r="3" fill="#70dbc1"/>
<text x="-17" y="-221.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">B</text>
<text x="135" y="-372.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">B</text>
<rect x="0" y="-270" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="8" cy="-262" r="3" fill="#70dbc1"/>
<circle cx="16.75" cy="-253.25" r="3" fill="#70dbc1"/>
<circle cx="25.5" cy="-244.5" r="3" fill="#70dbc1"/>
<circle cx="34.25" cy="-235.75" r="3" fill="#70dbc1"/>
<circle cx="43" cy="-227" r="3" fill="#70dbc1"/>
<circle cx="51.75" cy="-218.25" r="3" fill="#70dbc1"/>
<circle cx="60.5" cy="-209.5" r="3" fill="#70dbc1"/>
<circle cx="69.25" cy="-200.75" r="3" fill="#70dbc1"/>
<circle cx="78" cy="-192" r="3" fill="#70dbc1"/>
<rect x="92" y="-270" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="170" cy="-262" r="3" fill="#97b0ff"/>
<circle cx="161.25" cy="-253.25" r="3" fill="#97b0ff"/>
<circle cx="152.5" cy="-244.5" r="3" fill="#97b0ff"/>
<circle cx="143.75" cy="-235.75" r="3" fill="#97b0ff"/>
<circle cx="135" cy="-227" r="3" fill="#97b0ff"/>
<circle cx="126.25" cy="-218.25" r="3" fill="#97b0ff"/>
<circle cx="117.5" cy="-209.5" r="3" fill="#97b0ff"/>
<circle cx="108.75" cy="-200.75" r="3" fill="#97b0ff"/>
<circle cx="100" cy="-192" r="3" fill="#97b0ff"/>
<rect x="184" y="-270" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="262" cy="-262" r="3" fill="#70dbc1"/>
<circle cx="231.38" cy="-253.25" r="3" fill="#70dbc1"/>
<circle cx="209.5" cy="-244.5" r="3" fill="#70dbc1"/>
<circle cx="196.38" cy="-235.75" r="3" fill="#70dbc1"/>
<circle cx="192" cy="-227" r="3" fill="#70dbc1"/>
<circle cx="196.38" cy="-218.25" r="3" fill="#70dbc1"/>
<circle cx="209.5" cy="-209.5" r="3" fill="#70dbc1"/>
<circle cx="231.38" cy="-200.75" r="3" fill="#70dbc1"/>
<circle cx="262" cy="-192" r="3" fill="#70dbc1"/>
<rect x="276" y="-270" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="319" cy="-262" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-253.25" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-244.5" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-235.75" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-227" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-218.25" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-209.5" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-200.75" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-192" r="3" fill="#70dbc1"/>
<text x="-17" y="-129.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">C</text>
<text x="227" y="-372.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">C</text>
<rect x="0" y="-178" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="8" cy="-170" r="3" fill="#70dbc1"/>
<circle cx="16.75" cy="-139.38" r="3" fill="#70dbc1"/>
<circle cx="25.5" cy="-117.5" r="3" fill="#70dbc1"/>
<circle cx="34.25" cy="-104.38" r="3" fill="#70dbc1"/>
<circle cx="43" cy="-100" r="3" fill="#70dbc1"/>
<circle cx="51.75" cy="-104.38" r="3" fill="#70dbc1"/>
<circle cx="60.5" cy="-117.5" r="3" fill="#70dbc1"/>
<circle cx="69.25" cy="-139.38" r="3" fill="#70dbc1"/>
<circle cx="78" cy="-170" r="3" fill="#70dbc1"/>
<rect x="92" y="-178" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="170" cy="-170" r="3" fill="#70dbc1"/>
<circle cx="161.25" cy="-139.38" r="3" fill="#70dbc1"/>
<circle cx="152.5" cy="-117.5" r="3" fill="#70dbc1"/>
<circle cx="143.75" cy="-104.38" r="3" fill="#70dbc1"/>
<circle cx="135" cy="-100" r="3" fill="#70dbc1"/>
<circle cx="126.25" cy="-104.38" r="3" fill="#70dbc1"/>
<circle cx="117.5" cy="-117.5" r="3" fill="#70dbc1"/>
<circle cx="108.75" cy="-139.38" r="3" fill="#70dbc1"/>
<circle cx="100" cy="-170" r="3" fill="#70dbc1"/>
<rect x="184" y="-178" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="262" cy="-170" r="3" fill="#97b0ff"/>
<circle cx="231.38" cy="-139.38" r="3" fill="#97b0ff"/>
<circle cx="209.5" cy="-117.5" r="3" fill="#97b0ff"/>
<circle cx="196.38" cy="-104.38" r="3" fill="#97b0ff"/>
<circle cx="192" cy="-100" r="3" fill="#97b0ff"/>
<circle cx="196.38" cy="-104.38" r="3" fill="#97b0ff"/>
<circle cx="209.5" cy="-117.5" r="3" fill="#97b0ff"/>
<circle cx="231.38" cy="-139.38" r="3" fill="#97b0ff"/>
<circle cx="262" cy="-170" r="3" fill="#97b0ff"/>
<rect x="276" y="-178" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="319" cy="-170" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-139.38" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-117.5" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-104.38" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-100" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-104.38" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-117.5" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-139.38" r="3" fill="#70dbc1"/>
<circle cx="319" cy="-170" r="3" fill="#70dbc1"/>
<text x="-17" y="-37.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">D</text>
<text x="319" y="-372.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">D</text>
<rect x="0" y="-86" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="8" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="16.75" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="25.5" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="34.25" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="43" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="51.75" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="60.5" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="69.25" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="78" cy="-43" r="3" fill="#70dbc1"/>
<rect x="92" y="-86" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="170" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="161.25" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="152.5" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="143.75" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="135" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="126.25" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="117.5" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="108.75" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="100" cy="-43" r="3" fill="#70dbc1"/>
<rect x="184" y="-86" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="262" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="231.38" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="209.5" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="196.38" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="192" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="196.38" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="209.5" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="231.38" cy="-43" r="3" fill="#70dbc1"/>
<circle cx="262" cy="-43" r="3" fill="#70dbc1"/>
<rect x="276" y="-86" width="86" height="86" rx="0" fill="#1c2e41"/>
<circle cx="319" cy="-43" r="3" fill="#97b0ff"/>
<circle cx="319" cy="-43" r="3" fill="#97b0ff"/>
<circle cx="319" cy="-43" r="3" fill="#97b0ff"/>
<circle cx="319" cy="-43" r="3" fill="#97b0ff"/>
<circle cx="319" cy="-43" r="3" fill="#97b0ff"/>
<circle cx="319" cy="-43" r="3" fill="#97b0ff"/>
<circle cx="319" cy="-43" r="3" fill="#97b0ff"/>
<circle cx="319" cy="-43" r="3" fill="#97b0ff"/>
<circle cx="319" cy="-43" r="3" fill="#97b0ff"/>
</svg>
<!-- /fig -->

# 数据与折线

[覆盖度图](../../figures/coverage.hxs)把 53 个采样点连成一条路径。下面用六行
[示例数据](data.tsv)说明坐标和读数的区别。第一列 `pos` 是位置，单位为 kb，第二列
`depth` 是覆盖倍数。横坐标从 30 到 330 表示 0 到 6 kb，纵坐标从 20 到 140 表示 0 到 300 倍。

## 从两列数据得到一条路径

`@toPoint` 把一行记录换算成一个点。横坐标每 kb 增加 50，纵坐标每倍增加 0.4。
`@data | map(@toPoint) | line()` 让 `map` 按原表顺序对每行调用这个函数，`line` 连接得到的点。
另一条管道按深度从小到大排序，取末行作为 `@peak`。用同一个函数计算峰值标记的位置。

```hxs
draw rect([0,0],[360,170]) | fill("bg");
draw grid([30,20],[330,140],[50,40]) | phase("corner") | stroke("border");
(r => [30 + @r:pos * 50, 20 + @r:depth * 0.4]) as @toPoint;
draw @data | map(@toPoint) | line() | stroke("accent") | width(2);
@data | sort_by(r => @r:depth) | item(-1) as @peak;
draw point(@toPoint(@peak),"peak") | dot() | fill("warm");
draw "peak" | offset([0,10]) | text(@peak:depth) | decimals(0) | anchor("base") | size(12)
    | color("warm");
draw text([30,5],"0") | anchor("base") | size(11);
draw text([330,5],"6 kb") | anchor("base_east") | size(11);
```

<!-- fig coverage -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -170 360 170" width="360" height="170">
<rect x="0" y="-170" width="360" height="170" rx="0" fill="#04060a"/>
<path d="M 30 -20 L 30 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -20 L 80 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130 -20 L 130 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -20 L 180 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 230 -20 L 230 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 280 -20 L 280 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 330 -20 L 330 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -20 L 330 -20" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -60 L 330 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -100 L 330 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -140 L 330 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -30.4 L 80 -46 L 155 -114 L 180 -68 L 280 -36 L 330 -42" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="155" cy="-114" r="2" fill="#ffb861"/>
<text x="155" y="-124" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="middle">235</text>
<text x="30" y="-5" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="330" y="-5" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6 kb</text>
</svg>
<!-- /fig -->

第三行的位置是 2.5 kb，深度是 235 倍。图中峰顶的坐标为 `[155,114]`，橙色数字取自
`@peak:depth`。把 `@toPoint` 里的 0.4 改为 0.2，峰顶和橙点一起降到纵坐标 67。
数字的基线仍在橙点上方 10 像素处，读数仍为 235。
完整图把两个方向的比例分别绑定到 `@sx` 和 `@sy`，改变框的宽度或高度时不用改表。

## 编译完整图

在仓库根目录运行以下命令。两种输出读取同一份[原始量纲的合成数据](../../figures/coverage.tsv)。

```console
$ hxs figures/coverage.hxs --data figures/coverage.tsv -o coverage.svg
$ hxs figures/coverage.hxs --data figures/coverage.tsv -o coverage.pdf
```

完整图的横坐标从 80 到 600，纵坐标从 60 到 300。峰值 235 对应纵坐标 248，
目标深度 100 对应虚线的纵坐标 140。两条轴的范围由图稿指定，换表时要核对数据范围。

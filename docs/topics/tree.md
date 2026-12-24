# 分类树与注释列

## 按属名对齐

[分类树教程](../tutorials/nwr-common.md)里的叶序是 Homo、Pan、Mus、Danio。
[注释表](tree.tsv)取自 `nwr info --tsv Danio Homo Mus Pan`，用学名作 `key`，保留 `division` 列。
表里 Danio 排第一，图里 Vertebrates 仍在最下一行。

`name("t")` 给每个带标签的节点登记一个点。`xy("col","t_Danio")` 取列首的横坐标与 Danio 的纵坐标。
`row_by_key(@tree,"Danio"):division` 按名字查表，找不到就报错，重复时取第一行。

```hxs
draw rect([0,0],[420,180]) | fill("bg");
draw tree([20,90],"((((Homo,Pan)Homininae,Mus)Euarchontoglires,Danio)Euteleostomi)root;")
    | name("t") | depth(220) | gap(40) | size(14) | stroke("accent") | width(1.6);
draw point([310,0],"col");
each ["Homo", "Pan", "Mus", "Danio"] as @genus {
    draw text(xy("col",fmt("t_%(@genus)")),row_by_key(@tree, @genus):division) | size(14)
        | anchor("base_west") | color("text");
}
```

<!-- fig tree-division -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -180 420 180" width="420" height="180">
<rect x="0" y="-180" width="420" height="180" rx="0" fill="#04060a"/>
<path d="M 20 -65 L 75 -65" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 75 -30 L 75 -100" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 75 -100 L 130 -100" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 75 -30 L 130 -30" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 130 -70 L 130 -130" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 130 -130 L 185 -130" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 130 -70 L 185 -70" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 185 -110 L 185 -150" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 185 -150 L 240 -150" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 185 -110 L 240 -110" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="248.4" y="-150" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Homo</text>
<text x="248.4" y="-110" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Pan</text>
<text x="193.4" y="-70" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Mus</text>
<text x="138.4" y="-30" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Danio</text>
<text x="310" y="-150" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Primates</text>
<text x="310" y="-110" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Primates</text>
<text x="310" y="-70" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Rodents</text>
<text x="310" y="-30" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Vertebrates</text>
</svg>
<!-- /fig -->

## 句法树的节点框

句子 “The swallows cross the Atlantic” 的主语是 NP，谓语是 VP。
`mode("tidy")` 把根 Sentence 的中心放在 (45,140)。内部节点用 12 像素的字，叶子用 16 像素的字。
从 VP 框的东边到 cross 框的西边相距 40，The 和 swallows 两框之间留 16。
橙框用 `fit` 包住 Object 和它下面两个词的框，宽度随 Atlantic 的字宽变化。

```hxs
draw rect([0,0],[352,262]) | fill("bg");
draw tree([45,140],"((The,swallows)NP,(cross,(the,Atlantic)Object)VP)Sentence;")
    | mode("tidy") | depth(40) | gap(16) | size(16) | support(12) | name("t") | stroke("accent")
    | color("text");
draw rect(["t_Object","t_the","t_Atlantic"]) | fit() | pad(6) | stroke("warm");
```

<!-- fig tidy-syntax -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -262 352 262" width="352" height="262">
<rect x="0" y="-262" width="352" height="262" rx="0" fill="#04060a"/>
<path d="M 73.82 -140 L 93.82 -140" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 93.82 -188 L 93.82 -92" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 93.82 -188 L 113.82 -188" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 93.82 -92 L 113.82 -92" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 137.34 -188 L 157.34 -188" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 157.34 -209.6 L 157.34 -166.4" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 157.34 -209.6 L 177.34 -209.6" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 157.34 -166.4 L 177.34 -166.4" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 135.38 -92 L 155.38 -92" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 155.38 -123.2 L 155.38 -58.4" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 155.38 -123.2 L 175.38 -123.2" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 155.38 -58.4 L 175.38 -58.4" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 218.24 -58.4 L 238.24 -58.4" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 238.24 -80 L 238.24 -36.8" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 238.24 -80 L 258.24 -80" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 238.24 -36.8 L 258.24 -36.8" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 16.18 -128.8 L 73.82 -128.8 L 73.82 -151.2 L 16.18 -151.2 Z" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 113.82 -176.8 L 137.34 -176.8 L 137.34 -199.2 L 113.82 -199.2 Z" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 177.34 -196 L 212.14 -196 L 212.14 -223.2 L 177.34 -223.2 Z" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 177.34 -152.8 L 249.28 -152.8 L 249.28 -180 L 177.34 -180 Z" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 113.82 -80.8 L 135.38 -80.8 L 135.38 -103.2 L 113.82 -103.2 Z" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 175.38 -109.6 L 220.16 -109.6 L 220.16 -136.8 L 175.38 -136.8 Z" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 175.38 -47.2 L 218.24 -47.2 L 218.24 -69.6 L 175.38 -69.6 Z" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 258.24 -66.4 L 289.21 -66.4 L 289.21 -93.6 L 258.24 -93.6 Z" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 258.24 -23.2 L 319.82 -23.2 L 319.82 -50.4 L 258.24 -50.4 Z" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-135.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Sentence</text>
<text x="125.58" y="-183.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">NP</text>
<text x="194.74" y="-203.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">The</text>
<text x="213.31" y="-160" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">swallows</text>
<text x="124.6" y="-87.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">VP</text>
<text x="197.77" y="-116.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">cross</text>
<text x="196.81" y="-53.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Object</text>
<text x="273.72" y="-73.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">the</text>
<text x="289.03" y="-30.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">Atlantic</text>
<rect x="169.38" y="-99.6" width="156.44" height="82.4" rx="0" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 从根开始计时

横轴从根的零时刻起算。X 的入枝用暖色，`support(12,0.5)` 把字号为 12 的标签放在入枝中点。Y 以下的两个叶子折叠成一个标签，保留 Y 的时间。

```hxs
draw rect([0,32],[274,222]) | fill("bg");
draw tree([20,140],"((A:2,B:2)X:2,(C:1,D:1)Y:3,E:4);")
    | mode("chronogram") | depth(220) | gap(34) | size(14) | support(12,0.5)
    | collapse("Y") | branch(options() | name("X") | stroke("warm") | width(3));
```

<!-- fig tree-time -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -222 274 190" width="274" height="190">
<rect x="0" y="-222" width="274" height="190" rx="0" fill="#04060a"/>
<path d="M 20 -69.8 L 20 -64.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="20" y="-48.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 75 -69.8 L 75 -64.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="75" y="-48.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 130 -69.8 L 130 -64.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="130" y="-48.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 185 -69.8 L 185 -64.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="185" y="-48.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 240 -69.8 L 240 -64.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="-48.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 20 -69.8 L 240 -69.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -89 L 20 -174" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -174 L 130 -174" fill="none" stroke="#ffb861" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 20 -123 L 185 -123" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -89 L 240 -89" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130 -157 L 130 -191" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130 -191 L 240 -191" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130 -157 L 240 -157" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="248.4" y="-191" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">A</text>
<text x="248.4" y="-157" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">B</text>
<text x="193.4" y="-123" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Y</text>
<text x="248.4" y="-89" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">E</text>
<text x="75" y="-179.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">X</text>
</svg>
<!-- /fig -->

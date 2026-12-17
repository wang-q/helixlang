# 分类树与注释列

## 按属名对齐

[分类树教程](../tutorials/nwr-common.md)里的叶序是 Homo、Pan、Mus、Danio。
[注释表](tree.tsv)取自 `nwr info --tsv Danio Homo Mus Pan`，用学名作 `key`，保留 `division` 列。
表里 Danio 排第一，图里 Vertebrates 仍在最下一行。

`name=t` 给每个带标签的节点登记一个点。`(col |- t_Danio)` 取列首的横坐标与 Danio 的纵坐标。
`$tree[Danio]:division` 按名字查表，找不到就报错，重复时取第一行。

```hxs
rect (0,0) (420,180) fill=bg;
tree (20,90) "((((Homo,Pan)Homininae,Mus)Euarchontoglires,Danio)Euteleostomi)root;"
     name=t depth=220 gap=40 size=14 stroke=accent width=1.6;
point (310,0) name=col;
each $genus in "Homo", "Pan", "Mus", "Danio" {
    text (col |- t_$genus) $tree[$genus]:division size=14 anchor=base_west color=text;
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

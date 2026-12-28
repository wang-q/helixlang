# 树与节点位置

[规范目录](README.md) · [树的选项](HELIXLANG.md#26-树) · [形状与锚点](nodes.md#锚点)

`tree(位置, Newick 字符串, …)` 构造一棵树。矩形树按枝长、层级或时间确定节点的横坐标，
按可见叶的顺序确定纵坐标。`mode="tidy"` 先量节点框，再安排各棵子树。
下文的坐标都在树所在的局部坐标系中。

## 读入一棵树

```hxs
options(stroke="accent", width=1.4, cap="round") as @branch;
draw tree([40,150],"(('Homo sapiens':0.06,'Pan troglodytes':0.07)98:0.05,
                 ('Mus musculus':0.09,'Danio rerio':0.13)72:0.04);",
    style=@branch, depth=170, gap=60, size=13, support=10);
```

将上例保存为 `tree.hxs`，运行 `hxs tree.hxs --svg-outline -o tree.svg`。
这条命令按排版时的字形写出叶名，查看器更换字体也不会改变字宽。需要选择文字时可改用[嵌入字体](output.md#svg-与-html)。

输入是单棵 Newick 树。最外层末尾的分号可省略，字符串外的分号结束 `draw` 指令。
叶名不能为空。圆括号内至少有一棵子树，按书写顺序用逗号分开，右括号后可写内部节点的标签。
标签含空白或分隔符时用单引号包住，连续两个单引号表示一个字面的单引号。
记号之间的方括号注释允许嵌套，读完后丢弃。引号里的方括号保留在标签中。

节点后面的冒号引出通往该节点的枝长。根自身的枝长也要合法，计算累计距离时从零起算。
省略的枝长取 1，[计时树](#时间轴)另有要求。枝长按 `f32` 读入，负数、非有限数和只能存成零的非零数报错。
`0` 与 `-0` 都有效。累计距离按 `f64` 相加，先求比例，再换成绘图坐标。
单条枝长都在范围内时，累计距离可以超过 `f32` 的上限。

上例四个叶名从上到下依次为 Homo sapiens、Pan troglodytes、Mus musculus 和 Danio rerio。
最后一叶累计枝长最长，为 0.17。它的枝端在横坐标 210 处，纵坐标为 60。

## 叶序与枝长

```hxs
draw tree([20,80],"((A:1,B:3)X:1,C:2)R:99;", depth=160, gap=40, name="t");
draw circle("t_R",3, fill="warm");
draw circle("t_X",3, fill="warm");
```

设给定位置为 `[x0,y0]`，可见叶数为 `n`。第一片叶的纵坐标为 `y0 + (n − 1) × gap / 2`，
每往下一片减去 `gap`。内部节点取第一个与最后一个直接子节点纵坐标的中点。

上例三片叶的纵坐标依次为 120、80 和 40。X 位于 A 与 B 之间，纵坐标为 100。
根 R 的两个子节点是 X 和 C，纵坐标分别为 100 和 40，所以根上的圆心在 `[20,70]`。
给定的 80 是整列叶子的纵向中点。

- `phylogram` 将从根到当前节点的累计枝长除以最长的根到叶距离，再乘 `depth`，加到 `x0` 上。
  上例最长距离为 4，每单位枝长占 40 个逻辑像素。X、A、B、C 的横坐标依次为 60、100、180、100。
- `cladogram` 按层级计算。根为第 0 层，每走一条枝增加一层。将 `depth` 按最深层数均分。
  上例改用该模式后，X 和 C 都在横坐标 100 处，A 和 B 都在 180 处。
- `phylogram` 的可见累计距离全为零时按层级排。只要最长距离大于零，仍按枝长排。
  单独一片叶位于给定位置。

### 叶名与内部标签

叶名的基线与枝端同高，左端从枝端向右移 `0.6 × size`。
内部标签用 `support` 指定字号。只标有标签的非根内部节点，基线在入枝上方 `0.45` 倍该字号处。
给单个字号时，文字左端在父节点右侧 4 个逻辑像素处。给 `[字号,比例]` 时，文字水平居中，
比例从父节点的 0 量到子节点的 1。字号为零时省去对应的文字。

`color` 同时设置两类文字的颜色。描边透明度、淡出和阴影逐枝生效，文字独立绘制。
[组缩放](groups.md)改变 `depth` 与 `gap`，字号和上述文字偏移量保持不变。

## 按名字引用节点

给出 `name="t"` 时，每个可见的非空标签都登记一个名字。标签只含字母、数字和下划线。
同名或与已有名字冲突时报错。省略 `name` 时可画同名叶和带空格的标签。

无框节点登记为点。带框节点有[形状锚点](nodes.md#锚点)，用 `anchor("t_NP","center")` 取框心。
只写 `"t_NP"` 作连线端点时取边界，`fit=true` 计入整个框。组变换同时作用于登记的位置。
树的位置能预先确定时可前向引用，位置取自 `ink` 时须等树画完才能引用。

### 按属名对齐

[分类树教程](https://github.com/wang-q/helixlang/blob/main/docs/tutorials/nwr-common.md)中的叶序为 Homo、Pan、Mus、Danio。
[注释表](tree.tsv)取自 `nwr info --tsv Danio Homo Mus Pan`，以属名为 `key`，保留 `division` 列。
将本例保存为 `division.hxs`，运行 `hxs division.hxs --data docs/spec/tree.tsv -o division.svg`。

```hxs
draw rect([0,0],[420,180], fill="bg");
draw tree([20,90],"((((Homo,Pan)Homininae,Mus)Euarchontoglires,Danio)Euteleostomi)root;",
    name="t", depth=220, gap=40, size=14, stroke="accent", width=1.6);
draw point([310,0],"col");
each ["Homo", "Pan", "Mus", "Danio"] as @genus {
    draw text(xy("col",fmt("t_%(@genus)")),row_by_key(@tree, @genus):division, size=14,
        anchor="base_west", color="text");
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
<text x="248.4" y="-150" textLength="38.63" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Homo</text>
<text x="248.4" y="-110" textLength="24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Pan</text>
<text x="193.4" y="-70" textLength="25.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Mus</text>
<text x="138.4" y="-30" textLength="36.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Danio</text>
<text x="310" y="-150" textLength="54.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Primates</text>
<text x="310" y="-110" textLength="54.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Primates</text>
<text x="310" y="-70" textLength="51.13" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Rodents</text>
<text x="310" y="-30" textLength="70.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Vertebrates</text>
</svg>
<!-- /fig -->

`row_by_key(@tree,@genus)` [按属名取行](data.md#按字段取值)，`:division` 取该行的注释。
Danio 在表中排第一，在树上排最后。`xy("col","t_Danio")` 取列首的横坐标 310 和末叶的纵坐标 30，
因此 Vertebrates 的基线与 Danio 的枝端同高。

## 按节点框排树

```hxs
draw tree([40,90],"((Birds)NP,(fly)VP)S;", mode="tidy",
    depth=30, gap=12, size=16, support=12, name="t");
draw circle(anchor("t_NP","east"),2, fill="warm");
```

`tidy` 把根 S 的中心放在 `[40,90]`。叶名用 `size`，内部标签连同根用 `support`，
省略时沿用叶名字号。字盒四周各加 4 个逻辑像素，框和枝共用描边。空标签或字号为零时，
节点只占一个点，省去框和字。

枝长仍须合法，排版只用框的大小和间距。`depth` 从父框东边量到子框西边。
横向范围重叠的相邻子树在纵向至少相隔 `gap`。这两段距离都从边框路径量起。
父节点的纵坐标取首个子框上沿与末个子框下沿的中点。有多个子节点时，枝在父子间隔的中线处分叉。
组缩放改变间距，字盒和框内留白保持原尺寸。

图中的圆心落在 NP 框东边的中点，向右沿枝走 30 个逻辑像素，就到达 Birds 框的西边。

## 句法树的节点框

下例中 Sentence 的两个子节点分别为主语 NP 和谓语 VP。`name="t"` 登记各框的名字，
再用 [`fit=true`](nodes.md#用点和形状定框) 围住宾语 Object 和它下面的两个词。

```hxs
draw rect([0,0],[352,262], fill="bg");
draw tree([45,140],"((The,swallows)NP,(cross,(the,Atlantic)Object)VP)Sentence;",
    mode="tidy", depth=40, gap=16, size=16, support=12, name="t", stroke="accent",
    color="text");
draw rect(["t_Object","t_the","t_Atlantic"], fit=true, pad=6, stroke="warm");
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
<text x="45" y="-135.2" textLength="49.63" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Sentence</text>
<text x="125.58" y="-183.2" textLength="15.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">NP</text>
<text x="194.74" y="-203.2" textLength="26.8" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">The</text>
<text x="213.31" y="-160" textLength="63.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">swallows</text>
<text x="124.6" y="-87.2" textLength="13.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">VP</text>
<text x="197.77" y="-116.8" textLength="36.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">cross</text>
<text x="196.81" y="-53.6" textLength="34.86" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Object</text>
<text x="273.72" y="-73.6" textLength="22.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">the</text>
<text x="289.03" y="-30.4" textLength="53.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">Atlantic</text>
<rect x="169.38" y="-99.6" width="156.44" height="82.4" rx="0" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

根框的中心在 `[45,140]`。从 VP 框东边到 cross 框西边相距 40，The 和 swallows 两框之间留 16。
内部节点用字号 12，叶子用字号 16。把 Atlantic 换成长词，橙框随叶框一起加宽。

## 时间轴

```hxs
draw tree([20,80],"((A:1,B:3)X:1,C:2)R;", mode="chronogram",
    depth=200, gap=40, support=[10,0.5])
    | branch(name="X", stroke="warm", width=2);
```

`chronogram` 要求每条非根枝都写明时长。读入时先检查整棵树，包括将要折叠的部分。
以根为零时刻，按枝长累加，按最大可见累计时长确定比例。最大可见累计时长和 `depth` 都须大于零。
叶子的采样时刻可以不同。树下方的时间轴使用[线性刻度](chart.md#范围与刻度)。

上例的 4 个时间单位占 200 个逻辑像素，时间轴从横坐标 20 延伸到 220。
X 位于时刻 1，通往 X 的入枝从横坐标 20 延伸到 70。标签 X 在这段枝的中点上方，横坐标为 45。
A 与 C 都位于时刻 2，B 位于时刻 4。

## 折叠与入枝

```hxs
draw tree([20,80],"((A:1,B:3)X:1,C:2)R;", depth=160, gap=40, name="t")
    | collapse("X");
draw circle("t_X",3, fill="warm");
```

`collapse("X")` 将唯一的非根内部节点 X 改为叶，保留它的标签与入枝。
多次折叠按书写顺序在剩余的树上查找。找不到、同名、指定根或叶都会报错。
折叠在计算可见距离、分配叶序和登记名字之前完成。

上例折叠后只剩 X 和 C 两片叶，最长累计距离由 4 变为 2。
X 的圆心在 `[100,100]`，C 的枝端在 `[180,60]`。`"t_A"` 与 `"t_B"` 都没有登记。

矩形树的 `branch(name="X", stroke="warm", width=2)` 仅修改通往 X 的水平枝，分叉处的竖线沿用树的样式。
名字必须指向唯一的可见非根节点，每条入枝最多指定一次。数字标签也按字符串传入，例如 `name="98"`。
至少给出 `stroke`、`width`、`dash` 或 `opacity` 中的一项。`collapse` 须直接写在树上。

## 从根开始计时

下例将子树 Y 折叠后，比较 X 的入枝、Y 的枝端和时间轴。

```hxs
draw rect([0,32],[274,222], fill="bg");
draw tree([20,140],"((A:2,B:2)X:2,(C:1,D:1)Y:3,E:4);",
    mode="chronogram", depth=220, gap=34, size=14, support=[12,0.5])
    | collapse("Y") | branch(name="X", stroke="warm", width=3);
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

最长的可见累计时长为 4，每单位时间占 55 个逻辑像素。橙色入枝从时刻 0 延伸到时刻 2，
`support=[12,0.5]` 把 X 的标签放在时刻 1 的上方。Y 仍位于时刻 3，横坐标为 185。

[树布局测试](https://github.com/wang-q/helixlang/blob/main/tests/tree.rs)检查枝长、锚点与组变换。
[时间轴测试](https://github.com/wang-q/helixlang/blob/main/tests/tree_time.rs)检查时长、折叠与入枝。[布局算法](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md#树布局)说明节点框的轮廓怎样合并。

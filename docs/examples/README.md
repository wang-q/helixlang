# 图稿集

在[在线图稿集](https://wang-q.github.io/helixlang/#gallery/examples)按标题、说明或标签找图。选中多个标签时，只显示同时带有这些标签的图稿。
打开一幅图可以查看完整源码、在线修改或下载图稿和成图。分步画法见[教程](../tutorials/README.md)。

## DNA 双螺旋

![两条骨架交替从前方经过，上方的花括号标出小沟和大沟，下方标出一圈](dna-double-helix/dna-double-helix.png)

[查看与下载](https://wang-q.github.io/helixlang/#gallery/examples/dna-double-helix) · [完整图稿](dna-double-helix/dna-double-helix.hxs) · [在线编辑](https://wang-q.github.io/helixlang/#play/dna-double-helix) · [分步讲解](../tutorials/dna-double-helix.md)

把 `3/8 as @lag` 改成 `1/4 as @lag`，紫色骨架的波峰向左移。上方左侧的花括号变窄，右侧的变宽。表示碱基对的彩色短线长度随之变化，横坐标保持不变。
从仓库根目录运行以下命令可以重画原图。

```console
$ cargo run --locked --bin hxs -- docs/examples/dna-double-helix/dna-double-helix.hxs -o dna-double-helix.svg
```

## DNA 复制叉

![右侧的亲代双螺旋在金色的解旋酶处分开。上方的前导链连续延伸，下方的两个花括号各标出一个冈崎片段](dna-replication-fork/dna-replication-fork.png)

[查看与下载](https://wang-q.github.io/helixlang/#gallery/examples/dna-replication-fork) · [完整图稿](dna-replication-fork/dna-replication-fork.hxs) · [在线编辑](https://wang-q.github.io/helixlang/#play/dna-replication-fork)

灰色箭头表示复制叉向右推进。红色箭头从 5′ 端指向 3′ 端，表示新链的合成方向。上方的前导链向右连续合成，下方的滞后链分段合成，每个冈崎片段都向左延伸。

## 冈崎片段的连接

![四步展示滞后链上两个冈崎片段的连接过程。绿色波线表示 RNA 引物，红色箭头表示新片段向左延伸。左侧的旧引物被 DNA 替换后，红色骨架上的切口在最后一步闭合](dna-okazaki-fragment-joining/dna-okazaki-fragment-joining.png)

[查看与下载](https://wang-q.github.io/helixlang/#gallery/examples/dna-okazaki-fragment-joining) · [完整图稿](dna-okazaki-fragment-joining/dna-okazaki-fragment-joining.hxs) · [在线编辑](https://wang-q.github.io/helixlang/#play/dna-okazaki-fragment-joining)

第一步画出完整的复制叉，后三步只画同一段滞后链和它的模板。第三步中，切口两侧的碱基都已配对，红色骨架在 5′-P 和 3′-OH 之间仍然断开。第四步中，DNA 连接酶封闭了这个切口。

## Sanger 测序（链终止法）

![四个反应管分别对应 A、C、G、T 四条泳道。左侧 12 条 DNA 片段从长到短排列，彩色方块标出末端碱基。右侧向上的箭头标出读胶方向](sanger-sequencing/sanger-sequencing.png)

[查看与下载](https://wang-q.github.io/helixlang/#gallery/examples/sanger-sequencing) · [完整图稿](sanger-sequencing/sanger-sequencing.hxs) · [在线编辑](https://wang-q.github.io/helixlang/#play/sanger-sequencing) · [图解与参考资料](sanger-sequencing/sanger-sequencing.md)

短片段在凝胶中迁移得更远。从下往上数，第 4 条带和第 5 条带都在 C 泳道。左侧对应的两个片段只相差一个核苷酸，引物后的序列分别为 `ATGC` 和 `ATGCC`。

## 全基因组鸟枪法测序

![六条读段按重叠部分拼成两段连续序列。一对红箭头标出同一条 DNA 片段两端的读段。下方五条竖虚线把支架上的标记连到染色体图谱上](whole-genome-shotgun/whole-genome-shotgun.png)

[查看与下载](https://wang-q.github.io/helixlang/#gallery/examples/whole-genome-shotgun) · [完整图稿](whole-genome-shotgun/whole-genome-shotgun.hxs) · [在线编辑](https://wang-q.github.io/helixlang/#play/whole-genome-shotgun) · [图解与数据来源](whole-genome-shotgun/whole-genome-shotgun.md)

黄色区域标出相邻读段重叠的部分。两支红箭头分别落在绿色和紫色的连续序列上，可以据此判断两段的相对位置和方向。下方的花括号标出整个支架的跨度，其中包括两段之间的缺口。

## 分层鸟枪法测序

![五个相互重叠的 BAC 克隆覆盖染色体上金框标出的区域。中间的紫色克隆放大后，金橙色读段拼成五段连续序列。珊瑚红色的补充读段跨过四个缺口](hierarchical-shotgun/hierarchical-shotgun.png)

[查看与下载](https://wang-q.github.io/helixlang/#gallery/examples/hierarchical-shotgun) · [完整图稿](hierarchical-shotgun/hierarchical-shotgun.hxs) · [在线编辑](https://wang-q.github.io/helixlang/#play/hierarchical-shotgun) · [图解与数据来源](hierarchical-shotgun/hierarchical-shotgun.md)

分层鸟枪法先根据物理图谱选出尽可能少的克隆来覆盖整个基因组，再逐个测序和组装。第二步的黄色区域标出相邻克隆的重叠部分。后两步只画中间的紫色克隆，最下方的紫色长条表示这个克隆精修后的完整序列。

## 不同生物的基因组大小

![四条横带从上到下依次表示细菌、真菌、陆生植物和动物。18 个圆点标出各物种的基因组大小，小鼠和人类的圆点几乎上下对齐](genome-size/genome-size.png)

[查看与下载](https://wang-q.github.io/helixlang/#gallery/examples/genome-size) · [完整图稿](genome-size/genome-size.hxs) · [在线编辑](https://wang-q.github.io/helixlang/#play/genome-size) · [图解与数据来源](genome-size/genome-size.md)

沿横轴向右移动一格，基因组大小就增加到原来的 10 倍。动物一行中，小鼠和人类的基因组都约为 3 Gb，美洲牛蛙约为人类的两倍，南美肺鱼约为人类的 30 倍。

## 添加图稿

在 `docs/examples/` 下每幅图建一个目录。目录名用小写英文字母、数字和连字符，作为画廊和编辑器链接中的图名。
同一幅图可以有多个学科、主题和绘图技术标签。增减标签不改变链接。

| 文件 | 内容 |
| --- | --- |
| `图名.hxs` | 完整图稿。图中用到的 TSV 放在同一目录，表名取文件主名 |
| `图名.toml` | 填写 `title`、`description` 和非空的 `tags` 数组。可用 `author`、`reference` 和 `license` 注明原作者、参考链接和许可，见[双螺旋的元数据](dna-double-helix/dna-double-helix.toml) |
| `图名.png` | 两倍尺寸的预览。用 `python3 tools/svg2png.py docs/examples/图名/图名.hxs` 从图稿生成 |
| `图名.md` | 可选的读图说明和数据来源，见[全基因组鸟枪法测序](whole-genome-shotgun/whole-genome-shotgun.md) |

标签用小写英文字母、数字和连字符，同一幅图内不重复。[站点构建](../maintenance/gallery.md#构建与核对)自动收录各目录，生成 SVG、PDF 和下载包。
新增图稿无需另写文章。已有同名教程时，在教程中链接这里的源码和预览。

# Topics

一页一个题目。对着 TikZ 手册的一章读：手册那一章是参考（声明 + 键表 + 论证），
这一页只留它**给画图人的那 30%**——同一句话在纸上长什么样。

阅读入口：

- [坐标](coordinates.md)：绝对、相对与极坐标，坐标运算与路径取点。
- [路径](paths.md)：路径段、描边、填充、裁切与图的边界。
- [箭头](arrows.md)：箭头样式、尺寸、多尖与路径端点。
- [节点](nodes.md)：形状、文字、锚点、标注与节点之间的连接。
- [数据与折线](data.md)：把 TSV 中的两列测量值换算成坐标，标出峰值。
- [基因区间与长度](intervals.md)从 GFF3 取六条记录，对齐位置图与长度图。
- [共线区块](synt.md)按编号配对两条序列上的区间。
- [窗口与 GC 含量](windows.md)对齐折线与色条。
- [缺行窗口](gaps.md)按起点间距断开折线。
- [箱线图](boxes.md)比较五个区间的 GC 分布。
- [直方图](histogram.md)与累计计数共用横轴。
- [分组统计与共用图例](groups.md)用 tva 汇总两组窗口。
- [堆叠图与热图](composition.md)读取 FastQC 报告中的碱基百分比。
- [数据图表](chart.md)用两列读数对照预测与实测，标出每次测量的误差。
- [分类树与注释列](tree.md)用枝长计时并折叠子树。
- [三维投影](projection.md)从六个面画出立方体。

以下说明页面的生成与维护方式。

```text
docs/topics/
  README.md              这份规则
  coordinates.md         手册 §13 Specifying Coordinates
  paths.md               手册 §14 Syntax for Path Specifications 与 §15 Actions on Paths
  arrows.md              手册 §16 Arrows
  nodes.md               手册 §17 Nodes and Edges
```

一篇 = 一个 `.md`，里面几十段 `hxs` 代码，每段下面跟着它画出来的图。没有 `.hxs`、
没有 `.png`：这一页的图是**从页面里的代码生成的**，不是另存一份再贴上来。

## 图怎么来的

每段代码下面两行注释框住那张图，中间是生成的 SVG：

````text
```hxs
point (60, 60) name=p dot;
```

<!-- fig absolute -->
<svg …>…</svg>
<!-- /fig -->
````

`tests/topics.rs` 管着这件事：它抽出每个 `hxs` 块、编译、把结果与页面里那张图逐字节比。
不一致就红——**图和代码分家是不可能的**，因为只有一份代码。改完代码要重出：

```console
$ HXS_FILL=1 cargo test --test topics -- --nocapture
docs/topics/coordinates.md：重出了 1 张图
```

`-- --nocapture` 是为了看见这一行：cargo 只在测试失败时打 stdout，成功的测试里那行提示会被吞掉。

这份 README 的片段只演示页面结构，`<svg …>…</svg>` 是占位，不参加图像比对；`tests/topics.rs`
单独检查这段代码能编译。

它**整页跑一遍，但只写回不一致的那几张**——比的是每一张，写的是变了的。改三个数，diff 里就
只有三张图，别的图一个字节不动。全量 0.4 秒，所以不设“只重放一张”的开关：它省不了时间，
却容易漏掉“改了语言、别的图跟着漂了”这一类情况。图自己动了，要么语言长了，要么写出端漂了，
两种都该在 review 里看见——这也是图放在页面里、不放 `.png` 的原因（`.png` 没人 diff）。

## 一起看

十几张卡散在正文里，一张一张翻会看漏：某张挤在角上、某两张对不上、某张其实是空的。
并排看就一眼：

```console
$ python tools/preview.py                      # 每页每张 → out/preview/index.html
$ python tools/preview.py --page coordinates   # 只一页
$ python tools/preview.py --only foot,turned --cols 2
$ python tools/preview.py --png                # 顺手截图 → out/preview/index.png
```

它也能直接吃一张 `.hxs`（用编好的 `hxs` 编译）或一张 `.svg`：

```console
$ python tools/preview.py figures/primer.hxs --png
```

只写 `out/preview/`，不碰 `docs/`——页面里的图仍然是唯一的一份，这个脚本只是换个看法。
它出的 PNG 带灰底和卡片框，是给自己并排看的；要**一张干净的成品**（贴进幻灯片、发给别人），
用 `tools/svg2png.py`，满幅、无底色、2 倍像素：

```console
$ python tools/svg2png.py docs/topics/coordinates.md -o out/cards/   # 整页一组
$ python tools/svg2png.py out/tree.hxs -o out/tree.png               # 单张
```

贴进论文、交给排版，用 `tools/svg2pdf.py`：同样满幅，页面就是图的大小，矢量，字跟着文件走。
`hxs --pdf` 直接从 IR 写，不经过浏览器，内置字只有可打印 ASCII；图里有汉字与 `°` 这类非 ASCII
字符时，先用 `--font`（`--bold-font` / `--italic-font` 管另外两个 cut）交一份有这些字的字体，
否则停在缺的那个字上。各自的取舍见 `README.md` 的 PNG 与 PDF 两节。

## 加一页

1. 抄 `coordinates.md` 的形状：一句规则、一段代码、一张图。
2. 每张图都从 `rect (0, 0) (宽, 高) fill=bg;` 起笔——图自带底纸，才能贴在任意颜色的页面上。
   图要画出原点下面的点（负的纵坐标）时，底纸往那边多留一截：`rect (0, -40) (240, 180)`。
   `paths.md` 的「纸比墨小」反过来：`bbox` 写在最前面，底纸跟在它后面（框要把它排除在外）。
   「框住画过的东西」没有底纸：`(ink.…)` 量的是画过的每一条图元，画在最前面的底纸也算一条。
3. 例子要小：一张图 3–6 行，格子可以用来核对位置。读者是来**核对**一句话的，不是来看画的。
4. 加进上面的目录，跑 `HXS_FILL=1 cargo test --test topics`。
5. 文字按 [`../WRITING.md`](../WRITING.md) 写：一句规则只写事实，不写比喻，不写点评。

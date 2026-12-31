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

## 添加图稿

在 `docs/examples/` 下每幅图建一个目录。目录名用小写英文字母、数字和连字符，作为画廊和编辑器链接中的图名。
同一幅图可以有多个学科、主题和绘图技术标签。增减标签不改变链接。

| 文件 | 内容 |
| --- | --- |
| `图名.hxs` | 完整图稿。图中用到的 TSV 放在同一目录，表名取文件主名 |
| `图名.toml` | 填写 `title`、`description` 和非空的 `tags` 数组。可用 `author`、`reference` 和 `license` 注明原作者、参考链接和许可，见[双螺旋的元数据](dna-double-helix/dna-double-helix.toml) |
| `图名.png` | 两倍尺寸的预览。用 `python3 tools/svg2png.py docs/examples/图名/图名.hxs` 从图稿生成 |

标签用小写英文字母、数字和连字符，同一幅图内不重复。[站点构建](../maintenance/gallery.md#构建与核对)自动收录各目录，生成 SVG、PDF 和下载包。
新增图稿无需另写文章。已有同名教程时，在教程中链接这里的源码和预览。

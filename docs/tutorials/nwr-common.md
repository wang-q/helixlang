# 从 nwr 的分类树生成图稿

`nwr common` 从本地分类数据库取出几个分类单元的共同祖先，按 Newick 输出一棵树。
[图稿](nwr-common.hxs)保存了这次输出的字符串。只重画这张图时，无需安装 nwr。

![四个属的分类树](nwr-common.png)

## 从分类数据库取树

已经装好 nwr 并建好分类数据库时，在终端运行

```console
$ nwr common Homo Pan Mus Danio
((((Homo,Pan)Homininae,Mus)Euarchontoglires,Danio)Euteleostomi)root;
```

括号里的逗号分隔同一节点的子树。右括号后的名字标在通向这个节点的枝上。
`Homo` 和 `Pan` 共用的节点是 `Homininae`，向根再走一级才与 `Mus` 汇合。
数据库更新后，中间节点的名称和层数可能变化。

## 把输出交给 tree

在仓库根目录执行下面的命令。第一行只取这四个属，输出中没有空格或引号，
可以直接放入双引号。生成的文件只画树，完整图稿另加了标题、底色和注记。

```sh
nwr common Homo Pan Mus Danio > genera.nwk
printf 'draw tree([28,122],"%s") | depth(480) | gap(48) | size(15) | support(11) | stroke("accent") | width(1.6) | cap("round");\n' \
    "$(cat genera.nwk)" > genera.hxs
hxs genera.hxs -o genera.svg
hxs docs/tutorials/nwr-common.hxs -o genera.pdf
```

换成物种名时，若 nwr 输出的名字含空格，需先在 Newick 中把这个名字用单引号括起来，
例如 `'Homo sapiens'`。这条命令只示范单词属名，不处理任意 Newick 文件的转义。

## 核对枝与标注

这份输入省略了枝长，每条枝按 1 计。根到最远的叶子经过四条枝，`depth(480)`
让每条横枝长 120 像素。图中的横向距离只表示这份输入保留的层数，不能用来推算分化时间。
`gap(48)` 控制相邻两片叶子的纵坐标差。`support(11)` 显示非根内部节点的名字，
这里给的是分类名。输入若带数值枝长，见[带枝长的树](../../figures/tree.hxs)。

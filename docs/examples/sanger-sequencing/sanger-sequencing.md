# Sanger 测序（链终止法）

[图中](sanger-sequencing.png)画的是经典的四泳道测序。每条带所在的泳道表示新链末端的碱基，条带的高低表示片段的相对长度。沿右侧箭头从下往上读，就能得到引物之后新合成的 DNA 序列。

## 为什么 C 泳道有两条相邻的带

四组反应都含有相同的模板、带标记的引物、DNA 聚合酶和四种普通脱氧核苷三磷酸（dNTP）。每组另有一种双脱氧核苷三磷酸（ddNTP）。图中紫色短线表示引物，金色圆点表示引物 5′ 端的标记。

以加入 ddCTP 的一组为例。模板上连续两个 G 分别对应新链的第 4、5 位。DNA 聚合酶在这两处都可能掺入普通的 C，也可能掺入双脱氧的 C。后者缺少 3′-羟基，无法再接上下一个核苷酸。

- 从下往上第 4 行，一条新链在第 4 位终止，引物后接着 `ATGC`。
- 第 5 行，另一条新链在第 4 位掺入普通的 C，到第 5 位才终止，引物后接着 `ATGCC`。

两个片段都进入 C 泳道。短一个核苷酸的片段在凝胶中迁移得更远，所以 `ATGC` 对应的条带在下方。两条带各读一次，得到连续的 `CC`。

## 新链与模板

图中用 12 个碱基演示读序，引物不计入读数。把新链与上方的模板按碱基配对排在一起，两条链的方向相反。

```text
模板  3′-TACGGCTAAGCT-5′
新链  5′-ATGCCGATTCGA-3′
```

如果也把模板按 5′ 到 3′ 的方向写出，就得到 `5′-TCGAATCGGCAT-3′`。

图中的颜色用来对应反应管、片段末端和读出的碱基。经典胶片上的条带是单色的。图中将条带等距排开，方便逐行比对。引物只画出一小段。

## 参考资料

- F. Sanger、S. Nicklen 和 A. R. Coulson（1977），[DNA sequencing with chain-terminating inhibitors](https://pmc.ncbi.nlm.nih.gov/articles/PMC431765/)，*PNAS* 74，5463–5467。
- F. Sanger（1980），[Determination of nucleotide sequences in DNA](https://www.nobelprize.org/uploads/2018/06/sanger-lecture-1.pdf#page=4)。诺贝尔奖演讲图 2 解释链终止，图 3 展示四组反应与泳道的对应关系，图 4 是实际胶片。
- Alberts 等，[Essential Cell Biology 第 3 版第 10 章配图](https://sites.chemengr.ucsb.edu/~ceweb/courses/che170/files/111711ECB3e_Ch10.pdf#page=32)，图 10–20、10–21。图 10–21 采用带标记的引物，并在胶图旁标出读序方向。
- Wellcome Genome Campus，YourGenome [What is Sanger Sequencing?](https://www.yourgenome.org/theme/what-is-sanger-sequencing/)，附双脱氧测序凝胶的放射自显影照片。

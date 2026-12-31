# 不同生物的基因组大小

[图中](genome-size.png)横轴按对数刻度排列。每向右移动一格，碱基对数就增加到原来的 10 倍。1 kb 为一千个碱基对，1 Mb 为一百万个，1 Gb 为十亿个。

小鼠和人类的圆点几乎上下对齐，两者的单倍体基因组都约为 3 Gb。沿同一条横轴看，岷江百合的基因组约为人类的 12 倍，南美肺鱼约为人类的 30 倍。真菌一行的酵母和锈菌也相差近 80 倍。

## 圆点表示什么

每个圆点标出一个代表值。真核生物按未复制的单倍体细胞核所含的 DNA 量（1C）比较，线粒体和叶绿体的 DNA 另计。普通小麦是六倍体，一个配子中有 A、B、D 三套基本染色体，图中取这三套的总长度。细菌按一份染色体组计算。

这些数值都是近似值。有些来自 DNA 含量测定或基因组大小估算，有些用较完整的单倍型组装长度近似。不同品系的重复序列拷贝数会有差异，组装也可能漏掉重复序列。按质量换算时采用 [1 pg DNA 约合 978 Mb](https://pmc.ncbi.nlm.nih.gov/articles/PMC1669731/)。

| 图中名称 | 大小 | 代表物种和取值依据 |
| --- | ---: | --- |
| *Mycoplasma* | 580 kb | 生殖道支原体 *Mycoplasma genitalium* 的[完整基因组](https://pubmed.ncbi.nlm.nih.gov/7569993/)长 580,070 bp。 |
| *E. coli* | 4.64 Mb | 大肠杆菌 *Escherichia coli* K-12 MG1655 的[染色体](https://www.ebi.ac.uk/ena/browser/api/xml/GCA_000005845.2)长 4,641,652 bp。 |
| *Streptomyces* | 8.67 Mb | 天蓝色链霉菌 *Streptomyces coelicolor* M145 的[线性染色体](https://www.nature.com/articles/417141a)长 8,667,507 bp。 |
| Yeast | 13 Mb | 酿酒酵母 *Saccharomyces cerevisiae* 的[单倍体基因组约为 13 Mb](https://pmc.ncbi.nlm.nih.gov/articles/PMC5658192/)。计入[组装时合并的核糖体 DNA 重复序列](https://pmc.ncbi.nlm.nih.gov/articles/PMC7935868/)后，长度会超过常用参考组装的 12.1 Mb。 |
| Black truffle | 125 Mb | 黑松露 *Tuber melanosporum* 的[单倍体基因组](https://pubmed.ncbi.nlm.nih.gov/20348908/)约为 125 Mb。 |
| Rust fungus | 1.02 Gb | 锈菌 *Austropuccinia psidii* 的[单倍体基因组组装](https://pmc.ncbi.nlm.nih.gov/articles/PMC8063080/)长 1.02 Gb。 |
| *A. thaliana* | 140 Mb | 拟南芥 *Arabidopsis thaliana* [Nd-1 的估计值为 138–140 Mb](https://pmc.ncbi.nlm.nih.gov/articles/PMC12079912/)。另有[对 27 份材料的研究](https://www.nature.com/articles/s41588-025-02293-0)估计其基因组大小在 135–155 Mb 之间。 |
| Rice | 386 Mb | 水稻 *Oryza sativa* 日本晴的[完整参考组装](https://doi.org/10.1016/j.molp.2023.08.003)约为 [385.7 Mb](https://www.frontiersin.org/journals/plant-science/articles/10.3389/fpls.2025.1548766/full)。 |
| Snapdragon | 520 Mb | 金鱼草 *Antirrhinum majus* 的[基因组估计值](https://www.nature.com/articles/s41477-018-0349-9)为 520 Mb，论文报告的组装长度为 510 Mb。 |
| Maize | 2.18 Gb | 玉米 *Zea mays* 自交系 [Mo17 的完整组装](https://pmc.ncbi.nlm.nih.gov/articles/PMC10335936/)长 2,178.6 Mb。 |
| Wheat | 14.5 Gb | 普通小麦 *Triticum aestivum* 中国春的 [CS-IAAS 组装](https://www.nature.com/articles/s41588-025-02137-x)包含 21 条染色体，总长 14.51 Gb。 |
| Lily | 35.6 Gb | 岷江百合 *Lilium regale* 的[染色体级参考基因组](https://www.nature.com/articles/s41467-025-61289-w)。 |
| *C. elegans* | 106 Mb | 秀丽隐杆线虫 *Caenorhabditis elegans* 的 [CGC1 完整组装](https://pmc.ncbi.nlm.nih.gov/articles/PMC12315879/)长 106.4 Mb。 |
| Fruit fly | 175 Mb | 黑腹果蝇 *Drosophila melanogaster* 的[流式细胞术估计值](https://pmc.ncbi.nlm.nih.gov/articles/PMC4242247/)。 |
| Mouse | 2.95 Gb | 小鼠 *Mus musculus* [CAST/EiJ](https://www.nature.com/articles/s41588-025-02367-z) 的[组装总长](https://www.ebi.ac.uk/ena/browser/api/xml/GCA_964188545.1)约为 2.95 Gb，包含 19 条常染色体和 X 染色体。 |
| Human | 3.05 Gb | 人类 *Homo sapiens* [T2T-CHM13](https://pmc.ncbi.nlm.nih.gov/articles/PMC9186530/) 的 22 条常染色体和 X 染色体共 3,054,815,472 bp。 |
| Bullfrog | 6.32 Gb | 美洲牛蛙 *Aquarana catesbeiana* 是两栖动物。图中取[染色体级组装](https://www.nature.com/articles/s41597-025-04697-3)的 13 条染色体总长，约为人类的 2.1 倍。同一研究用短序列频率估计的基因组大小为 5.81 Gb。 |
| Lungfish | 91 Gb | 南美肺鱼 *Lepidosiren paradoxa* 的[基因组大小](https://www.nature.com/articles/s41586-024-07830-1)约为 91 Gb。 |

## 横条的两端

每条横带连接文献中基因组较小和较大的两个例子。两端的数值用来说明跨度，不能据此推断整个类群的绝对上下限或物种在区间内的分布密度。动物一行标有 Lungfish 的圆点代表南美肺鱼，横带右端对应另一种肺鱼。

| 类群 | 左端 | 右端 |
| --- | --- | --- |
| 细菌 | [*Candidatus Nasuia deltocephalinicola*，112 kb](https://pmc.ncbi.nlm.nih.gov/articles/PMC3787670/) | [*Minicystis rosea*，16.04 Mb](https://pmc.ncbi.nlm.nih.gov/articles/PMC5989581/) |
| 真菌 | [微孢子虫 *Encephalitozoon intestinalis*，2.3 Mb](https://pmc.ncbi.nlm.nih.gov/articles/PMC4355639/) | [子囊菌 *Jafnea semitosta*，3.625 Gb](https://link.springer.com/article/10.1007/s00606-017-1424-9) |
| 陆生植物 | [*Genlisea tuberosa*，61 Mb](https://pmc.ncbi.nlm.nih.gov/articles/PMC4649684/) | [*Tmesipteris oblanceolata*，160.45 Gb](https://pmc.ncbi.nlm.nih.gov/articles/PMC11270024/) |
| 动物 | [黏体动物 *Kudoa iwatai*，22.5 Mb](https://pmc.ncbi.nlm.nih.gov/articles/PMC4672818/) | [肺鱼 *Protopterus aethiopicus*，129.9 Gb](https://pmc.ncbi.nlm.nih.gov/articles/PMC11270024/) |

### 为什么细菌横条的左端小于 580 kb

1995 年，研究人员测得生殖道支原体的基因组长约 580 kb。[2006 年的研究](https://pubmed.ncbi.nlm.nih.gov/16407165/)指出，在当时已知能单独培养的生物中，生殖道支原体的基因组最小。这里的单独培养指它能在没有其他活细胞的培养基中生长。

图中的细菌还包括生活在昆虫细胞内的专性内共生菌。宿主能提供部分维持生命所需的物质，内共生菌在长期演化中可以丢失合成这些物质的基因。2013 年，研究人员测得叶蝉体内的 *Nasuia* 基因组只有 112 kb，图中细菌横条的左端就取这个值。

[2026 年的一项研究](https://www.nature.com/articles/s41467-026-69238-x)在飞虱体内发现了基因组更小的 *Vidania*，其中一株仅有 50,141 bp（约 50 kb）。这个值落在图中 100 kb 刻度以左。这样的内共生菌高度依赖宿主，不能用它的基因组大小推断一个细胞独立生长需要多少 DNA。

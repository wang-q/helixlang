# 40 HelixExpr 的概率分布与随机抽样需求

绘图宿主需要把理论分位数函数传给 QQ 图，按每组样本量求回归区间的临界值，并让几幅图共用一份可复现的模拟样本。
建议 HelixExpr 用一个可单独启用的 Cargo 特性 `probability` 提供这些计算。HelixLang 的原生库、命令行和网页编译器统一启用。

首批需要均匀、正态和中心 t 分布。现有图稿可先用 `dist:qnorm` 和 `dist:qt`，模拟数据用带显式种子的抽样函数。
其他分布列在[后续候选](#后续候选)，可分批增加。

本文供 HelixExpr 设计和验收时使用。基线为 HelixLang `77af77cf` 和 HelixExpr 0.2.2。
带 `dist:` 的示例均为提案。在当前版本上可直接运行[现状复测](#现状复测)中的 HXS 和 [R 复算](#用-r-复算)程序。

| 先看什么 | 要确认的事 |
| --- | --- |
| [使用场景](#使用场景) | 哪些计算可以单独在 `hxe` 里完成，哪些仍由绘图库处理 |
| [首批接口](#首批接口) | [函数签名](#p0-三种分布)、[函数值](#调用与函数值)、[随机样本](#种子和重放) |
| [数值与错误](#数值与错误) | 可直接移入 HelixExpr 测试的输入、预期值和容差 |
| [独立验收](#helixexpr-独立验收) | 不依赖 HelixLang 检查特性、求值、工作量及跨平台结果 |
| [绘图验收](#helixlang-接入验收) | 同一份图稿在原生和 WASM 上的读数与工作量 |

## 使用场景

### 把理论分位数交给 QQ 图

[QQ 图](../charts/quantiles.md#对照标准正态分位数)先将样本升序排列，再给每个次序统计量分配一个概率。
理论分位数是横坐标，观测值是纵坐标。只换分布时，排序和概率位置都不变。

```hxs
import("plot.hxs") as @plot;
[3,1,2] as @xs;
[@plot:stat:qq(@xs,dist:qnorm),
 @plot:stat:qq(@xs,p=>dist:qt(@p,4))]
```

第一组的三个点约为 `[[-0.8694237733,1],[0,2],[0.8694237733,3]]`。
第二组固定自由度为 4，两端的横坐标约为 −0.9753483985 和 0.9753483985。两组的中间点都在 `[0,2]`。
`ref/ggplot2-4.0.5/R/stat-qq.R` 第 11 至 27 行也将排序、`stats::ppoints` 和可替换的分位数函数分开。

[现有实现](../../library/stat/distribution.hxs)中，`@plot:stat:quantile(xs,p)` 在给定样本中插值，
`@plot:stat:normal_quantile(p)` 用 Acklam 近似计算标准正态分位数。这里只需替换后者的数值计算。
样本分位数、经验分布、箱线统计和 QQ 概率位置仍由绘图库组织。

### 按组求回归临界值

[回归图](../charts/regression.md#按组拟合)两组各有六对观测，直接写了临界值 `2.776445`。
带截距的一元回归用样本数减 2 作残差自由度。双侧 95% 区间取下尾概率 0.975 对应的分位数。
每组只在拟合后算一次，整列预测位置共用。

```hxs
import("plot.hxs") as @plot;
@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]) as @m;
dist:qt(0.975,@m:n-2) as @critical;
first(@plot:stat:linear_bands(@m,[3.5],@critical))
```

把样本数从 6 改为 10，临界值从约 2.776445 变为 2.306004。
哪些观测进入拟合、区间的置信水平、均值区间与单次预测区间的算法仍由[图稿和绘图库](../INTEGRATIONS.md#线性回归与诊断)决定。

### 一份样本用于几幅图

下面的图稿只生成一份样本，分别计算直方图的频数和正态 QQ 图的位置。两项计数都应为 1,000。

```hxs
import("plot.hxs") as @plot;
dist:rnorm(1000,42,mean=10,sd=2) as @xs;
min(@xs,9) as @lo;
max(@xs,11) as @hi;
@plot:stat:bin(@xs,[@lo,10,@hi]) as @bins;
@plot:stat:qq(@xs,p=>dist:qnorm(@p,mean=10,sd=2)) as @pairs;
[sum(@bins:y),count(@pairs)]
```

两箱以 10 为界，外端至少延伸到 9 和 11。即使样本都在同一侧，另一箱仍有正宽度，频数为零。
图稿在面板外生成样本，后续可增加一条密度曲线或调换面板顺序。
按原始行号确定的[抖动偏移](../../library/position/points.hxs)继续用于排点。分箱、核密度估计与数值列的批量处理沿用[现有分工](../DESIGN.md#统计量与图形的分工)。

## 现状复测

把下列程序存为 `qq.hxs`。程序只返回点数，包含内置库初始化、样本构造、排序、概率计算、回调和结果数组的工作量，未绘制图元。

```hxs
import("plot.hxs") as @plot;
count(@plot:stat:qq(range(0,4000),@plot:stat:normal_quantile))
```

在 HelixLang 根目录运行以下命令。第二次运行将原生额度设为网页默认值。

```console
$ cargo build --locked --bin hxs
$ target/debug/hxs qq.hxs --profile
$ target/debug/hxs qq.hxs --profile --work-limit 1000000
```

按表中各行替换 `qq` 的第二个实参，分别用 `range(0,1000)` 和 `range(0,4000)` 运行。
表中为原生默认额度下的 [`charged`](../spec/output.md#求值工作量)。最后一列由 Node 加载画廊的
`play-worker.js` 和 `hxswasm.wasm`，通过[画廊测试](../../tools/test_gallery.mjs)所用的编译入口执行。

| 分位数回调 | 1,000 项 | 4,000 项 | 4,000 项的 WASM 结果 |
| --- | ---: | ---: | --- |
| `@plot:stat:normal_quantile` | 293,980 | 1,130,177 | `Limit`，`map` 下标 3515 |
| `p=>@p` | 54,183 | 171,183 | 4000 |
| `std:abs` | 55,182 | 175,182 | 4000 |

这些概率都为正，后两行分别经匿名函数和内置函数值返回原概率。它们用于观察调用开销，不能代替正态分位数。
原生端指定 100 万单位后与 WASM 在同一项超限。现有[十一点插图](../charts/quantiles.md#对照标准正态分位数)在两端均能完成。

## 首批接口

### 模块与名字空间

分布参数和种子都可由表达式给出，计算不读取图形、文件、时钟或前一行的状态。
按[公共库与宿主的分工](../DESIGN.md#公共库与宿主的分工)，由 HelixExpr 提供纯计算。算法、Rust 依赖和内部数据结构由 HelixExpr 选择。
图稿不需要安装 R、加载动态库或下载随机数表。

| 使用方式 | 建议行为 |
| --- | --- |
| HelixExpr 关闭默认特性 | 可以单独构建和测试。无额外宿主注册时，`dist:qnorm(0.5)` 在调用检查阶段报 `UnknownName` |
| 关闭默认特性，只开 `probability` | 普通 `parse` 可以使用整组函数，无需启用 `cli`、注册标准环境或在求值时提供宿主回调 |
| 发行的 `hxe` 与 HelixExpr 在线演示 | 建议两处均启用，供读者在绘图前单独试算。在线演示目前关闭默认特性，构建时需显式选入 |
| HelixLang 各入口 | [根包](../../Cargo.toml)在 `helixexpr` 依赖上保留 `default-features = false` 并显式选入 `probability`。[WASM 包](../../skills/helixlang/maintain/wasm/Cargo.toml)沿用根包选择 |

由嵌入方在构建时选择特性，HXS 不另设运行开关。[内置入口](../../library/plot.hxs)静态导入分布库。
只要库里有引用 `dist:qnorm` 的函数体，加载时就要检查它。即使图稿只从 `@plot` 取主题，缺少该函数也会导致整份导入失败。
因此不能只让 `hxs` 的 `cli` 特性启用分布函数。

启用时按 `str:`、`date:` 的全名规则识别 `dist:`。直接调用和传函数值都保留前缀。
普通内置表不增加 `qnorm` 或 `std:qnorm` 别名，`@dist:qnorm` 仍然是读变量的字段。
关闭特性时保留原有宿主自定义全名规则。

### P0 三种分布

沿用 R 的四类函数前缀。`d` 求密度，`p` 求累积概率，`q` 由概率求分位数，`r` 返回随机样本。
表中带等号的是命名选项，其余是必需的位置参数。每个函数都可按全名取作函数值。

| 分布 | 建议签名 | 核对点 |
| --- | --- | --- |
| 均匀 | `dist:dunif(x,min=0,max=1)` | 闭区间内为区间长度的倒数，区间外为 0 |
| 均匀 | `dist:punif(x,min=0,max=1,lower_tail=true)` | 区间 [2,6] 在 3 处下尾概率为 0.25 |
| 均匀 | `dist:qunif(p,min=0,max=1,lower_tail=true)` | 同一区间的 0.25 分位数为 3 |
| 均匀 | `dist:runif(n,seed,min=0,max=1)` | 默认区间抽样不取端点 |
| 正态 | `dist:dnorm(x,mean=0,sd=1)` | 标准差为 0.1 时，均值处密度大于 1 |
| 正态 | `dist:pnorm(x,mean=0,sd=1,lower_tail=true)` | 均值处两尾各为 0.5 |
| 正态 | `dist:qnorm(p,mean=0,sd=1,lower_tail=true)` | 中位数等于均值 |
| 正态 | `dist:rnorm(n,seed,mean=0,sd=1)` | `sd` 给标准差 |
| 中心 t | `dist:dt(x,df)` | 自由度 4 在 0 处密度为 0.375 |
| 中心 t | `dist:pt(x,df,lower_tail=true)` | 任一合法自由度在 0 处两尾各为 0.5 |
| 中心 t | `dist:qt(p,df,lower_tail=true)` | 自由度 1 的 0.75 分位数为 1 |
| 中心 t | `dist:rt(n,seed,df)` | 第三项给自由度 |

`d`、`p`、`q` 每次处理一个数，返回 `float`。数组用 `map` 显式遍历，不按 R 的规则循环补齐短向量。
均匀分布的两端有限且 `min < max`。正态分布的均值有限，标准差有限且为正。中心 t 分布的自由度为有限正数，可以有小数部分。
本轮只考虑非退化的连续分布。

`lower_tail=true` 时，`p` 返回 P(X ≤ x)，`q` 接收这个概率。传入 `false` 时，两者使用 P(X > x)。
右尾要能直接接收和返回很小的概率。用 R 的双精度计算，`1-pnorm(9)` 得 0，`1-1e-20` 得 1。
先求差会使右尾概率丢失，或使有限的分位数变成无穷大。具体读数见[数值对照](#数值对照)。

### 调用与函数值

下面的程序只用公共表达式。前三项都约为 13.9199279691，最后一项约为 `[-1.9599639845,0,1.9599639845]`。

```helixexpr
dist:qnorm as @q;
[dist:qnorm(0.975,mean=10,sd=2),
 0.975 | dist:qnorm(sd=2,mean=10),
 @q(0.025,lower_tail=false,sd=2,mean=10),
 map([0.025,0.5,0.975],@q)]
```

保留固定的位置参数个数，`dist:qnorm` 可作一元回调，`dist:qt` 需要两个位置参数。
从数组里取出的 `first([dist:qnorm])` 和从静态库返回的函数仍能接收选项。
只给 `sd=2` 时用默认均值，显式给 `mean=null` 时报告类型错误。选项表达式按书写顺序各求值一次。
例如 `dist:qnorm(0.5,sd=2 as @s,mean=@s+8)` 应得 10。先按签名重排表达式再求值会使 `mean` 读不到 `@s`。

HelixExpr 0.2.2 的 `src/builtin/mod.rs` 中，`Resolved::lookup` 识别的内置全名还不含 `dist:`。
`src/parser.rs` 的 `function_ref`、`src/program.rs` 的 `Parameters::Builtin` 和 `src/function.rs` 的函数调用只处理至多一个内置选项。
若只提供标准正态，可以在图稿里逐处写平移和缩放。以上提案把分布参数交给同一个函数处理，需要同时核对直接调用和转交函数值时的多选项绑定。
例如 `dist:qnorm(0.5,sd=2)` 应得 0，若把第二项误当成均值就会得到 2。

### 种子和重放

`r` 的前两项始终为数量和种子，返回由 `n` 个 `float` 组成的数组。只抽一个数也返回数组。
数量和种子沿用 HelixExpr 的整数值规则，`42` 和 `42.0` 表示同一个数。数量非负，种子覆盖有符号 64 位整数范围，零和负数也有确定含义。
保留整数输入的全部位数，不能先转成浮点数。省略种子报缺参。每次调用只依赖本次实参，不设置全局种子，也不隐式推进会话状态。

```helixexpr
dist:rnorm(8,42) as @a;
dist:runif(3,7);
[count(@a),@a==dist:rnorm(8,42),@a==take(dist:rnorm(12,42),8)]
```

结果应为 `[8,true,true]`。增加抽样数只延长原序列。换一个无关调用、交换图层、重复运行优化程序或在超限后重试都不改变这八项。
逐行重复调用 `dist:rnorm(1,42)` 会反复得到第一项。需要同一组中不同的观测时，一次生成整组，再按原下标配对。

默认 `dist:runif` 生成严格位于 0 和 1 之间的值，便于送入无界分布的分位数函数。指定区间时，浮点舍入后的结果不能越过两端。
实现一经选定，记录生成算法、种子到初始状态的转换、整数到均匀数的转换和各分布的取样方法。
若将来改变同一种子的输出，说明影响范围，并保留复算旧图所需的版本信息。无需逐项重现 R 的随机序列。

## 数值与错误

### 数值对照

表中取 R 4.4.2 的双精度结果。建议下列普通有限读数用绝对误差 `1e-10` 验收。
标为相对误差的两行用 `abs(实际值 / 参考值 - 1) <= 1e-10`。只查绝对误差会漏掉将 `1.13e-19` 算成零的错误。

| 输入 | 参考值 | 检查目的 |
| --- | ---: | --- |
| `dist:dnorm(0)` | 0.3989422804014327 | 密度归一化 |
| `dist:pnorm(9,lower_tail=false)` | 1.1285884059538408e-19 | 右尾，相对误差 |
| `dist:qnorm(0.975)` | 1.9599639845400536 | 双侧 95% 区间 |
| `dist:qnorm(0.975,mean=10,sd=2)` | 13.919927969080106 | 平移和缩放 |
| `dist:qnorm(1e-20,lower_tail=false)` | 9.262340089798405 | 极小右尾的有限分位数 |
| `dist:pt(2,4)` | 0.9419417382415922 | 下尾 |
| `dist:pt(40,4,lower_tail=false)` | 1.1670081613006347e-6 | 右尾，相对误差 |
| `dist:qt(0.975,4)` | 2.7764451051977934 | 六对观测 |
| `dist:qt(0.975,8)` | 2.3060041352041658 | 十对观测 |
| `dist:qt(0.975,2.5)` | 3.574654842003692 | 自由度保留小数 |

还要用递增概率核对下尾分位数单调不减，右尾单调不增。对中间概率和小概率分别按同一尾部做 `p(q(u))` 回算。
标准正态与中心 t 的 0.5 分位数应精确为 0。标准正态 QQ 图只有一个观测时，该点的横坐标为 0。

### 端点与诊断

分位数接收闭区间 [0,1]。按下尾计算，均匀分布两端返回 `min`、`max`，正态和中心 t 分布两端返回 `-Inf`、`Inf`。右尾次序相反。
密度在正负无穷处为 0，下尾概率在负无穷和正无穷处分别为 0 和 1。参数有效性检查先于端点处理。
绘图时仍由 [QQ 函数](../INTEGRATIONS.md#分位数与累计比例)拒绝非有限位置。

| 输入 | 建议结果或首次错误 |
| --- | --- |
| `if(false,dist:rnorm(3),1)` | 检查时在 `dist:rnorm` 报 `Arity`，缺少种子 |
| `if(false,dist:qnorm(0.5,s=1),1)` | 检查时在 `s` 报 `UnknownName` |
| `dist:qnorm(0.5,sd=1,sd=2)` | 在第二个 `sd` 报 `Duplicate` |
| `map([],dist:qt)` | 检查时在 `map` 报 `Arity`，回调须为一元 |
| `if(false,dist:qnorm(-1),1)` | 返回整数 1，跳过未选分支的值检查 |
| `map([0.5,-1,0.9],dist:qnorm)` | 求值时在 `dist:qnorm` 报 `Domain`，详细诊断含 `map` 下标 1 |
| `dist:pnorm(null)`、`dist:qnorm([0.5])`、`dist:qt(0.5,"4")`、`dist:pt(0,4,lower_tail=1)` | `Type`，数值、布尔和数组不隐式互转 |
| `dist:dnorm(NaN)`、`dist:qunif(1.1)`、`dist:qt(0,0)`、`dist:punif(3,min=6,max=2)` | `Domain`，拒绝 NaN、越界概率与非法分布参数 |
| `dist:runif(0,0)`、`dist:rnorm(1,42)` | 分别返回空数组和单项数组 |
| `dist:rnorm(0,42,sd=0)` | `Domain`，零项仍检查选项 |
| `dist:rt(-1,42,4)`、`dist:runif(1.5,0)`、`dist:rnorm(2,0.5)` | `Domain`，数量须为非负整数值，种子须为整数值 |
| `dist:rnorm(1,1e30)` | `Overflow`，种子越过有符号 64 位整数范围 |
| `dist:runif(9223372036854775807,42)` | 在默认额度下报 `Limit`，不得先分配数组或截成 32 位数量 |

### 用 R 复算

将下列代码保存为 `check.R`，运行 `Rscript --vanilla check.R`。函数参数可查 R 自带的 `stats` 帮助页 `Distributions`、`Uniform`、`Normal`、`TDist` 和 `ppoints`。
`base` 的 `Random` 说明了 `set.seed` 和 `.Random.seed` 如何控制后续调用。此处只用 R 复算确定的数值，常规测试可直接保存参考值。

```r
options(digits=17)
c(dunif(6,2,6), punif(3,2,6), qunif(0.25,2,6))
c(dnorm(0), pnorm(9,lower.tail=FALSE), 1-pnorm(9))
c(qnorm(0.975), qnorm(0.975,mean=10,sd=2), qnorm(1e-20,lower.tail=FALSE))
c(dt(0,4), pt(2,4), pt(40,4,lower.tail=FALSE), qt(0.975,c(4,8,2.5)))
c(pnorm(1)-pnorm(-1), pt(1,4)-pt(-1,4))
cbind(qnorm(ppoints(3)), qt(ppoints(3),4), sort(c(3,1,2)))
qnorm(ppoints(4000))[c(1,4000)]
m <- lm(y~x, data.frame(x=1:6,y=c(2,4,3,7,8,9)))
predict(m,data.frame(x=3.5),interval="confidence")
predict(m,data.frame(x=3.5),interval="prediction")
```

## HelixExpr 独立验收

以下检查在 HelixExpr 仓库内完成，无需编译 HelixLang。建议先验证 `dist:qnorm` 的函数值和 `dist:qt` 的自由度，再按同一约定补齐 P0。

### 构建和调用

| 构建或入口 | 核对内容 |
| --- | --- |
| `cargo test --locked --no-default-features` | 原有函数、宿主注册、手册索引与用例仍能单独通过，依赖树中没有只供分布模块使用的依赖 |
| `cargo test --locked --no-default-features --features probability` | 无命令行依赖，普通解析、带注册表的解析和嵌入入口均可用。逐项核对函数表、签名和错误 |
| `cargo test --locked` | 默认发行的 `hxe` 与库计算相同，文件入口和 `-E` 都可运行公共示例 |
| `wasm32-wasip1` | 显式启用 `probability`，实际运行在线演示使用的求值器，核对数值、抽样和超限重试 |
| `wasm32-unknown-unknown` | 关闭默认特性，只开 `probability` 编译库。实际运行由[绘图宿主](#helixlang-接入验收)验证 |

1. 核对 `builtin_arity("dist:qnorm")` 为 `Some(1..=1)`，`builtin_named_arguments` 给出 `mean`、`sd`、`lower_tail`。
   同名宿主不能覆盖已启用的内置全名，`references()` 不将它列为宿主调用。
2. 比较 `dist:qt(0.975,4)`、`0.975 | dist:qt(4)` 和 `4 | dist:qt(0.975,_)`。
   将 `dist:qnorm` 放进静态库返回，再通过调用方传入 `sd`。把选项换序、只给末项、显式传 `null` 分开检查。
3. 对同一程序比较普通与 `optimized()` 的结果类型、值、绑定、首错类别和源码范围。
   把种子作为输入，复用一次绑定依次传 42、43、42。第一次和第三次应一致，第二次要使用新种子。

### 抽样与工作量

定下算法后，为三种分布各保存固定种子的短序列。复测零、负数、42 和相邻的两个大整数 `9007199254740992`、`9007199254740993`。
同一目标上重复调用逐项相同。跨目标核对原始整数序列和默认均匀样本的位模式。
涉及超越函数的样本允许[浮点末位差异](../maintenance/helixexpr.md#程序边界与首错)，建议逐项检查 `abs(a-b) <= 1e-10 * max(1,abs(a),abs(b))`。
若一次抽样可能重试，另查某一项的舍入差异会不会使后续样本整列错位。

固定种子还要独立检查分布。可各取 10,000 项，查看落在指定区间的比例。标准均匀样本落在 [0.25,0.75] 内的理论比例为 0.5，
标准正态和自由度为 4 的 t 样本落在 [−1,1] 内的理论比例分别约为 0.68269 和 0.62610。
可用种子 42，实测比例偏离理论值超过 0.02 时检查分布选择和参数。保留出错的序列，避免用更换种子的办法通过测试。

抽样前检查参数、数量和剩余额度。每个输出位置至少计一次构造费用，迭代求逆或重复抽取要有工作量或迭代上限。
超限时报告 `Limit`，不返回部分样本。即使只读 `count` 或 `first`，也要检查全部 `n` 项所需的额度。常量折叠和缓存沿用同样的计量。
用同一份 `WorkBudget` 连续调用两次，测刚好足够和少一个单位的情况。另测未选分支不会分配大数组。

下面按 4,000 个次序统计量的位置调用分位数函数，便于在 HelixExpr 中单独复测。默认 100 万单位内应完成。
对照 `[4000,-3.6622599308877,3.6622599308876]`，计数精确相等，两个端点按[数值对照](#数值对照)比较。

```helixexpr
map(range(0,4000),i=>(@i+0.5)/4000) as @ps;
map(@ps,dist:qnorm) as @qs;
[count(@qs),first(@qs),last(@qs)]
```

## HelixLang 接入验收

HelixExpr 确定接口后，在绘图项目按[更新依赖](../maintenance/README.md#更新依赖)和[跨宿主联测](../maintenance/helixexpr.md#跨宿主联测)核对。
以下工作由 HelixLang 完成，不要求姊妹项目提供图元或认识 `plot.hxs`。

| 步骤 | 通过条件 |
| --- | --- |
| 构建和静态导入 | [各特性组合](../../tools/check_features.py)使用同一份 HelixExpr。关闭 HelixLang 的 `cli` 后也能加载整份 `plot.hxs`。记录原生和 WASM 发行文件的大小变化 |
| 公共表达式 | 同一源码分别交给独立求值器、纯计算 HXS 和插入一条 `draw` 的图稿。比较返回值、绑定、错误和调用位置。抽样前后插入绘图指令，序列不变 |
| 正态 QQ 图 | [现状复测](#现状复测)改传 `dist:qnorm`，原生指定 100 万单位、画廊 WASM 默认额度均能返回 4000。另查首末坐标和每个纵坐标的次序，记录实际扣费 |
| 原有分位数入口 | `@plot:stat:normal_quantile` 保留 `0 < p < 1` 检查和[原有诊断](../../tests/standard_library.rs)，内部改用公共计算。[单点、并列值和 10 与 11 项的概率位置](../../tests/quantiles.rs)保持原义 |
| 回归图 | 使用每组自己的 `@m:n-2`。横坐标 3.5 的拟合值为 5.5，均值区间约为 [4.3189419553,6.6810580447]，预测区间约为 [2.3752141298,8.6247858702]。再用不同样本量区分两组临界值 |
| 共享样本 | [两幅图的输入](#一份样本用于几幅图)返回 `[1000,1000]`。另查 QQ 纵坐标与原样本排序结果逐项相等，交换面板顺序不改变分箱频数 |

回归临界值和正态近似的精度改变后，先按[独立读数](../maintenance/plot-composition.md#八份图稿的独立读数)核对位置，再检查插图差异。
只有确实改变画面的图才按[图例维护](../maintenance/figures.md#更新页面和画廊)更新清单，并用[站点构建](../maintenance/gallery.md#构建与核对)复核 WASM 输出。
百万行外部数据仍走[数值列](../INTEGRATIONS.md#数值散点的图元)。这里的抽样返回普通数组，不以提高网页额度为验收条件。

## 后续候选

以下分布均不影响 P0 接入。离散分布的 `d` 返回概率质量，`q` 还需约定在概率跳跃处取哪个整数。

| 次序 | 分布 | 需要先明确的参数 |
| --- | --- | --- |
| P1 | 二项、泊松、指数 | 试验次数与成功概率、平均事件数、速率 |
| P2 | Gamma、Beta、卡方、F | 形状与尺度、两个形状参数、自由度、分子和分母自由度 |
| P3 | 对数正态、负二项、超几何 | 对数尺度参数、停止条件、总体组成与抽取数 |

数组抽样和重排另行确定 `sample`、`shuffle` 的行为，尤其要区分按位置抽取和按值去重、有放回和无放回。
文件中的记录抽样仍由表格工具处理。P0 不要求对数概率、非中心分布、全局随机状态或新的绘图语法。

# PLAN4：盒子的几何从别处来

> 状态：**已落地（2026-12-09）**。前三轮：`PLAN.md`（六条决定）、`PLAN2.md`（坐标代数、
> 锚点、`scale` 口径、`Var::Polyline`、`Item::Path`）、`PLAN3.md`（`--data` 与第一张数据图）。
> 这一轮只碰一件事：一个盒子（`rect`/`circle`）的几何不必都由作者手写——要么由 `size=`
> 加一个锚点算出来，要么由它围住的东西算出来。判据沿用 `PLAN.md` §1，完成定义沿用 §4。

## 0. 结论

三样新东西，一个主题——**几何从别处来**：

1. **`rect (点) size=(宽, 高) [anchor=方位]`**：盒子有尺寸，挂在某一个点上。默认挂中心。
2. **`rect fit (…)` / `circle fit (…)`**：盒子围住已经写出来的点与形状，`pad=` 决定外面留多少。
3. **`pad=` 与 `size=` 都是长度**，与 `corner` / `width` / `size`（字号）同族：不随 `scale=` 缩。

配套两处小改：`rect` 的 `anchor=` 收九个方位名（与 `(名字.方位)` 同一张表）；`group scale=0`
报错，不再把所有点乘成零。

## 1. 今天缺什么（盘点）

**盒子的一半要手算。** `figures/callout.hxs` 里三个盒子写得像这样：

```hxs
rect (60, 180) (220, 236) style=box name=load;
rect (260, 120) (420, 236) style=box name=clean;   // 260 = 220 + 40；420 = 260 + 160
```

第二个盒子的 `260` 是第一个盒子的右边缘加一条缝，`420` 是它再加自己的宽度。改一次缝，
两个数跟着改；改一次宽度，再改两个。这不是排版，是把一条算术复述成标量——而坐标本来就是
表达式（`PLAN2.md` §3.1 已经把 `+`、`-|`、`!t!` 交给作者了）。

**框住它们没有说法。** 围一个盒子可以写
`rect (clean.north_west + (-12, 12)) (clean.south_east + (12, -12))`；围三个就得自己求
最小与最大，盒子一挪框就错，而且错得很难看（框穿过盒子，不报错）。这一条比上一条更硬：
它不是"写起来啰嗦"，是**写不出来**。

TikZ 对这两件事各有一个库：`positioning`（`right=2cm of a`）与 `fit`（`fit=(a)(b)`）。
`PLAN2.md` §5 把 13 个布局库一并划进"不做"，理由是"全是程序式布局"。这条对 `matrix`、
`chains`、`trees`、`mindmap` 成立——它们各自要一套布局算法；对这两个不成立：相对定位是
一次减法，`fit` 是一次取最小最大。两者都没有迭代、没有宏、没有"运行期"，与"图是数据"不冲突。

## 2. 判据

沿用 `PLAN.md` §1 的七条，另加两条（都是这个仓库已经在用的）：

- **语义在 TikZ 里找得到原话**，引行号；不同之处要说出理由，不靠"我觉得"。
- **同一件事只有一个说法**。§9.2 已经用这条挡掉了 `left=`/`right=`（"沿切向挪位置是
  `anchor=` 的事"），§8 第 1 条用同一条挡掉 `right=24 of a`。

## 3. 逐项

### 3.1 `size=` 与 `anchor=`：一个盒子，一个点

```hxs
rect (140, 208) size=(160, 56) name=load style=box;
rect (load.east + (40, 0)) size=(160, 56) anchor=west name=clean style=box;
```

`rect` 于是有三种写法，按"你手里有什么"分：

| 手里有 | 写法 | 坐标个数 |
| --- | --- | --- |
| 两个角 | `rect (角) (角) …` | 2 |
| 尺寸与一个点 | `rect (点) size=(宽, 高) [anchor=方位] …` | 1 |
| 一列要围住的东西 | `rect fit (…) [pad=数] …` | ≥1 |

`anchor=` 指"盒子的哪个方位落在这个点上"，取值是 §2.4 那九个词，默认 `center`。于是
`anchor=west` 读作"盒子从这点往右长"，`anchor=north_east` 读作"盒子从这点往左下长"。
这与 TikZ 的 `at` + `anchor` 是同一件事（`pgfmanual-en-tikz-shapes.tex:1427` 起）。

三种写法互斥，同时写两句就报错，话术给出"那你想写哪一种"，不猜：

- `size=` + 两个角 → "`size=` 与两个角只能写一个：有尺寸就只给一个点，`anchor=` 说盒子
  的哪一边落在它上面"
- 一个角、没有 `size=` → "`rect` 要么两个角，要么 `size=` 加一个点"
- `size=` 里的宽或高为负 → 报错（`-40` 不是尺寸，是把两条边对调）

`size=` 也收一个数：`size=56` 是 56×56 的正方形。写 `size=(56, 56)` 与它同一个结果。

### 3.2 `fit`：一个盒子，别的东西

```hxs
rect fit (load) (clean) (write) pad=24 corner=12 stroke=text_dim dash=dashed;
circle fit (load) (write) pad=8 stroke=accent;
```

`fit` 是一个裸标志，它把后面那串坐标的含义从"角"换成"要围住的东西"：

- 一个**点的名字**（`point`，或 `(名字.center)` 这样的派生坐标）→ 那一个点。
- 一个**形状的名字**（`rect`/`circle` 的 `name=`）→ 这个形状的四条边。
- 一个**坐标字面量**（`(10, 20)`）→ 那一个点。
- `(路径名, t)` → 路径上的那一点。

算出来的包围盒就是盒子的两条边；`pad=` 往四周各推出去那么多，默认 0。

**为什么取四个角，不取 TikZ 的四个方位锚点。** TikZ 的 `fit` 明说它取
`east`/`west`/`north`/`south` 四个锚点（`pgfmanual-en-library-fit.tex:57`）。转过 30° 的
盒子，这四个锚点在四条边的中点上，它们的包围盒**切掉两个角**——框压在形状上。这里取
`center ± u ± v` 的四个角，框永远盖住，代价是转过的形状外面多出一点空隙。宁可多，不可少：
一条框压住形状是错，一条框宽两像素只是松。

**`fit` 的物品按名字取，不按路径取。** 一条 `line … name=elbow` 是路径不是形状，`fit (elbow)`
报"`elbow` 是一条线，没有外框；`fit` 围的是点与形状"。路径的包围盒要等第一张真要它的图。

### 3.3 `pad=` 与 `size=` 的量纲

两个都是长度，与 `corner` 同族：**不随 `scale=` 缩**（`PLAN2.md` §3.3 定的口径，理由是
字号与线宽都不缩，内缩量跟着缩会让缩放过的图看起来"框变厚"）。实现上 `pad` 除以
`xf.s` 后再加进局部坐标，映射回来正好是 `pad` 个世界单位。

`pad` 可以是负的（把框收紧到形状里，TikZ 的例子里就有 `inner sep=-2pt`，
`pgfmanual-en-library-fit.tex:104`）。收到把框翻过来（宽或高变成负）就报错，给出原来的宽高。

### 3.4 `circle fit`：半径取半对角线

`circle fit (…)` 的圆心是包围盒的中心，半径**不是**半个宽也不是半个高，而是半对角线：

```
r = hypot(宽/2, 高/2) + pad
```

这是 PGF `circle` 形状自己的算法：它把文字盒的"半径向量"归一化后取长度
（`pgfmoduleshapes.code.tex:1187-1250`），所以 TikZ 里装着一行字的圆总比字宽出不少。
照抄它，`circle fit` 与 TikZ 的 `circle,fit=` 逐点一致；用半个宽会让框切掉角。

`circle fit` 与 `r=` 同时写报错：半径是算出来的，不是给的。

### 3.5 在 `group` 里

两种新写法都按语句自己的坐标系算，再逐点过 `xf`：

- `size=`：一个点、一个锚点、两个尺寸，都在局部坐标里，结果是局部坐标的四个角。
- `fit`：包围盒由世界坐标的物品求，先 `xf.unapply` 拉回局部，`pad` 也按局部单位加，
  再映射出去。转过 10° 的 group 里画一个 `fit` 框，框跟着 group 转，仍然贴着里面那些东西。

顺带清掉一处旧限制：`PLAN2.md` 之后 `Xf` 有了 `unapply`，旋转 group 里 `rect (a) (b)` 用
命名点**已经能算了**，但代码还留着"命名点转不回去"的报错。这一轮改掉——`local_point` 本来就
做这件事。

`group scale=0` 从这一轮起报错：`unapply` 要除以 `s`，而 `scale=0` 本来也把所有点乘成同
一个点，输出的图是空的。写完不报的那个零，是最难查的零。

## 4. 顺序

1. `ir.rs`：`Shape::sign(word)`（九个方位 → 每轴 −1/0/+1，`Shape::anchor` 改用它）、
   `Shape::extent()`（`center ± u ± v` 的包围盒）。
2. `parse.rs`：`Stmt::Rect`/`Stmt::Circle` 收 `pts: Vec<Coord>` 与 `fit: bool`；元数检查
   全部挪到编译期（`size=` 可能来自 `style=`，解析期看不见）。
3. `compile.rs`：`Keys::pair`、`Keys::anchor_word`、`rect_corners`（收集期与发出期共用）、
   `fit_bounds`；`rect`/`circle` 两个分支按三种写法分派；`group scale=0` 报错。
4. `tests/fit.rs`：下面 §7 那十条。
5. `figures/callout.hxs`：三个盒子改 `size=` + 一个点，围 `clean` 的那一圈改
   `fit (clean) pad=12`，再给整条流水线加一条 `fit (load) (clean) (write) pad=24 corner=12`
   的虚线框。前四个图元几何不变（`140-80=60`、`208-28=180` 都在 `f32` 里精确），
   基准的差别只有那一条新框。
6. 文档：`HELIXLANG.md` §2.2 的 `rect`/`circle` 两行与三种写法的表、§2.3 的键表
   （`size` `pad`，以及 `anchor` 在 `rect` 上的九方位）、§9.2 删掉"闭合形状取名"里那条
   已经能算的限制、§7 测试矩阵加一行；`TUTORIAL.md` 能力表加两行。

## 5. 不做，与等触发的

- **方向键 `right=24 of a`**：不做，见 §8 第 1 条。
- **`ellipse`**：仍然等"第一张要非均匀椭圆的图"（`PLAN2.md` §3.6）。这一轮没有造出那张图，
  所以不动；`size=` 只给 `rect`，`circle` 的尺寸仍是一个 `r=`。
- **`inner sep` / `minimum width` 那套节点模型**：`size=` 是它的最小子集（尺寸由作者给，
  不由内容撑），内容撑尺寸要等"一句话里既有中文又有公式"的 `row`（§9.2）。
- **`fit` 围住一条路径**：等第一张图。
- **`positioning` 的 `node distance`**：没有方向键，就没有默认距离这回事。

## 6. 核对记录（PGF 3.1.12）

| 说法 | 出处 | 我们的处理 |
| --- | --- | --- |
| `above=1cm of node` 的效果是"新节点 south 边与旧节点 north 边正好差 1cm" | `pgfmanual-en-tikz-shapes.tex:1467-1481` | 语义照搬，语法不抄：`(a.north + (0, 10))` 加 `anchor=south` 是同一句话 |
| `node distance` 默认 `1cm and 1cm` | `pgfmanual-en-tikz-shapes.tex:1529` | 不做（没有方向键） |
| `fit` 取"坐标本身，或节点的四个方位锚点" | `pgfmanual-en-library-fit.tex:21-60` | 取四个**角**，理由见 §3.2 |
| `fit` 的 `inner sep` 可以为负 | `pgfmanual-en-library-fit.tex:104` | 允许，翻过来就报错 |
| `circle` 形状的半径是"半径向量的长度"，即半对角线 | `pgfmoduleshapes.code.tex:1187-1250` | 照搬 |
| `at` + `anchor` 定节点的位置 | `pgfmanual-en-tikz-shapes.tex:1427` | 照搬（`rect` 的第二种写法） |

## 7. 完成定义

沿用 `PLAN.md` §4 的七条：规则写进 `HELIXLANG.md`、有真实 `.hxs` 用到、bench 基准更新、
`cargo test` / `fmt --check` / `clippy` 干净。验收面：

- `tests/fit.rs` 十二条，逐条对上面：
  1. `size=` + `anchor=center` 与两个角写出同一个 `Item::Rect`（逐字段相等）。
  2. 七个方位各自落在该落的地方（`west` 的 `min.x` 就是那个点，`north` 的 `max.y` 就是那个点）。
  3. `size=56` 与 `size=(56, 56)` 相同。
  4. `fit` 围两个盒子：`min`/`max` 是两者四角的最小与最大。
  5. `fit` 一个转过 30° 的 40×20 盒子：宽 `2(20cos30 + 10sin30) = 44.64`，不是四方位锚点的 34.64。
  6. `pad=12` 把四条边各推出去 12；`pad=-8` 收进来 8；收反了报错。
  7. `fit` 也收字面坐标：`fit (a) (40, 30)`。
  8. `circle fit` 的半径是半对角线（30×40 的盒子 → 25）。
  9. `group scale=2` 里 `fit … pad=6` 的框大了 40（盒子翻倍），`pad` 仍是 6。
  10. 三条互斥写法（`size=`+两角、`fit`+`size=`、`fit`+`anchor=`）各报一句，话术不重样。
  11. `fit` 一条命名路径：报"是一条线"，不暗中等同于围它的两个端点。
  12. `size=` 写在 `style=` 里也算数：命名盒子的尺寸与它画出来的一致。
- `tests/dsl.rs` 两条改写的：转过 `group` 里的 `rect (a) (b)` 画出来仍是矩形（对角线等长、
  中点是两点中点），转过 `group` 里的 `grid` 每条线仍是 40。
- `figures/callout.hxs` 用上 `size=` `anchor=` `fit` `pad=` 四样。三个盒子与那圈底色重出后
  **逐字节不变**（`140-80=60`、`208-28=180` 在 `f32` 里是精确的），基准的差别只有新加的那条
  虚线框。
- 其余四张基准 `tree`/`primer`/`bars`/`coverage` 一个字节不动。

## 9. 落地后的两处顺带修正

1. **`grid` 也能用命名点了**：它与 `rect` 原本共用一个"命名点转不回去"的缺口，`unapply`
   一到位，两处一起补上，`tests/dsl.rs` 里两条"应当报错"的测试改成"应当算对"。
2. **收集期现在也认样式作用域**：`size=` 可以写在 `style=` 里，而收集期跑在写出期之前，
   `self.styles` 那时还是空的——`key_in` 顺着 `style=` 找不到定义，命名盒子就会按"没有尺寸"
   量。现在 `collect_pass` 与 `collect_paths` 各自压一个作用域栈，`style` 语句往里登记。
   顺带修好一处旧的：`line … style=x` 里 `x` 带 `corner=` 时，`(名字, t)` 以前落在尖角折线上。
3. **`collect_pass` 里圆的锚点算错了**：旧代码拿世界坐标的圆心再加半径，再整体过一次
   `xf`——在带 `at=` 的 group 里，`(名字.east)` 会多出那段平移。现在圆心与半径都在局部算，
   与矩形的两个角走同一条路。没有图受影响（样张里的圆都没 `name=`），但它是个真错。

## 8. 决策（都按 TikZ 的语义定，语法按我们的）

1. **方向键不做。** TikZ 写 `right=24 of a` 是因为节点的位置只能从别的节点算——它没有
   坐标可写。我们有坐标：`rect (a.east + (24, 0)) size=(160, 56) anchor=west` 说的是同一件事，
   而且没有引入"默认距离是多少"这个问题。两套说法会让"盒子在哪"有两个答案，§9.2 挡
   `left=`/`right=` 用的是同一条理由。**能力对齐，语法不抄。**
2. **`anchor=` 在 `rect` 上收九个方位名**，默认 `center`。`text` 的 `anchor=` 仍收 `w` `c` `e`，
   并加上 `west` `east` `center` 三个别名（少一次"为什么这里不行"）。纵向归 `valign=`，
   所以方位名在 `text` 上只取横向那一个分量。
3. **`fit` 取四角**，理由见 §3.2（宁可框大，不可框切）。
4. **`pad` 默认 0、可负、不随 `scale` 缩**，理由见 §3.3。
5. **`circle fit` 半径取半对角线 + `pad`**，照 PGF 的 `circle` 形状（§3.4）。
6. **元数在编译期判，不在解析期。** `size=` 可以来自 `style=`，解析期看不见；同一个错在两处
   判会出现两套话术。解析期只拒绝"一个坐标都没有"。

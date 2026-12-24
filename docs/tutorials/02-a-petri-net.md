# 02 · 一个 Petri 网：一张图，两个形状

> 第 2 篇。索引与进度在 [`README.md`](README.md)，三件套：这篇 `.md`、同名 `.hxs`、同名 `.png`。
> 判据是 `ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tutorial-nodes.tex` 的 **Problem Statement**
> （32–116 行）与 **The Complete Code**（888–1006 行），不是印出来的那张图。

第 1 篇的图里，每个点都能手算。这一篇不能：这张图要说明一件事——**把库所的容量换成两个
库所**——于是左边一张网、右边一张网，中间一条箭头，说明写在箭头上方。

TikZ 在这一章引进的是 **node**：一个形状和它里面的字是一个对象，路径连到 node 就连到它的边界。
这些现在都有了。这一篇补的是图上真用得着的四样：**令牌**（空库所里的小圆点）、**两块 `fit`
出来的圆角底**、**蛇形箭头**、**三行且行内换色的说明**。

终点是 [`02-a-petri-net.hxs`](02-a-petri-net.hxs)：

![把容量换成两个库所的 Petri 网](02-a-petri-net.png)

## 1. 先看源码在说什么

原文的图不是"一张 Petri 网"，是一个**论点**：`s` 这个库所有容量 `s ≤ 3`，把它换掉的办法是拆成
`s`（空着）与 `s̄`（放三个令牌）两个库所，四条边各自接到它们身上——两进两出，交叉成 X。

```tex
\node [place] (s)  [below=of c1,label=above:$s\le 3$] {};
...
\node [red place]     (s1') [below=of c1',xshift=-5mm,label=left:$s$]      {};
\node [red place,tokens=3] (s2') [below=of c1',xshift=5mm,label=right:$\bar s$] {};
```

所以这张图里有三样东西是"字"以外的东西：**令牌**（`tokens=1` / `tokens=3`）、**标签**
（`label=…`，红字，在库所外面）、**两块底**（`fit` 围住六个节点，`rounded corners`）。

## 2. node：形状和它里面的字

第 1 篇讲过的三件事，这一篇照旧成立：

| 键 | TikZ | 作用 |
| --- | --- | --- |
| `text` / `math` | node 的 `{…}` | 形状里的字；**字就是尺寸** |
| `inset` | `inner sep` | 字到边框的距离，默认 3 |
| `minimum` | `minimum size` | 下限：字小了框不缩过它 |

**这张图的库所是空的**，所以尺寸不在字上，在 `r` 上：

```hxs
draw circle([180, 420],18) | style("place") | name("w1");      // 6mm
draw "c1" | beside("left",60) | rect() | size([24, 24]) | style("transition") | name("e1");   // 4mm
```

原图空节点的最小直径为 `6mm`，换算后是 36 像素，因此这里写 `r(18)`。
节点含有文字时，`minimum` 指定尺寸下限，实际尺寸还要容纳文字。



## 3. 从形状的边界量到下一个中心

TikZ 用 `below=of c1`、`left=of c1` 指方向，另用 `[xshift=6cm]` 和 `[xshift=5mm]` 指位移。
在 HelixLang 中，`beside` 从形状边界量出一个点，`offset` 在这个点上加位移。

```hxs
draw "w1" | beside("below",60) | circle(18) | style("place") | name("c1");       // below=of w1
draw "c1" | beside("left",60) | rect() | size([24, 24]) | style("transition") | name("e1");   // left=of c1
[360, 0] as @shift;
draw "w1" | offset(@shift) | circle(18) | style("place") | name("w1b");    // xshift=6cm
draw "c1" | offset(@shift) | circle(18) | style("place") | name("c1b");
draw "c1b" | beside("below",60) | offset([-30, 0]) | circle(18) | style("red_place") | name("s1");   // below=of c1', xshift=-5mm
```

图中 1cm 折 60。TikZ 源码带 `on grid`，所以 `node distance=1.3cm` 给的是 78 的中心距。
库所半径为 18，`beside("w1","below",60)` 从 `w1` 的下边向下量 60，得到 `c1` 的圆心。
两个圆心相距 18 + 60 = 78，圆周间的空隙宽 60 − 18 = 42。方块 `e1` 的中心也从 `c1` 的左边量 60，
方块宽 24，留出的空隙宽 60 − 12 = 48。

把 `w1` 的半径改成 30，`c1` 的圆心就会再向下移 12。要让中心距保持 78，
可以写 `anchor("w1","center") | beside("below",78)`。图中只写死了 `w1` 的中心，移动它，两张网一起移动。

右网的库所和变迁共用位移 `@shift`，向右 6cm，折成 360。`offset("w1",@shift)` 从 `w1` 的中心量起。
红色库所 `s1` 的位置分两步计算。`beside("c1b","below",60)` 从右网的 `c1b` 下边向下量 60，
管道把得到的点传给 `offset([-30,0])`，再向左移 5mm。另一个库所 `s2` 用 `[30,0]`，向右移同样的距离。

## 4. 边停在边界上

TikZ 里 `\draw (a) -- (b)` 的两端各裁到 node 的边界（`\pgfpointshapeborder`），所以箭头是
"从这条边到那条边"。`line("e1","c1")` 做同一件事：端点写在形状名上，就被推到那个形状的边界上。

**方向由 `pre` / `post` 决定，不是由画法决定。** 源码里一条边的两端谁是箭尾、谁是箭头，写在
样式里：

```tex
node [transition] (e1) {}
  edge [pre,bend left]   (w1)      % 箭头在 e1 那头（pre = <-）
  edge [post,bend right] (s)       % 箭头在 s 那头（post = ->）
  edge [post]            (c1);
```

我们的 `arrow` 有两个值正好对上：`arrow("start")` 是 `pre`，`arrow("end")` 是 `post`。而且这三条
边**本来就是一句话**——源码里是一个节点挂三截 `edge`：

```hxs
draw edges("e1",[
  arm("c1") | arrow("end"),
  arm("w1") | angle(45) | arrow("start"),
  arm("s") | angle(-45) | arrow("end")
]) | style("edge");
```

`edges("e1",@arms)` 从同一个起点画出多条边。数组 `@arms` 的每一项给一个终点，
要单独设置选项就把终点放进 `arm`。带 `angle` 的臂画成 `bend`，其余臂画成 `line`。
从 `l1` 到 `w1` 的臂用 `name("post1")` 命名，`on_path("post1",0.5)` 取弧的中点，图里的 2 就放在那里。
`edges` 上的 `style("edge")` 用于每一臂。同名选项以臂上直接写的为准。

裁边界的三条规矩，第 1 篇写过，这一篇原样成立：只裁两端；锚点（`anchor("w1","west")`）不裁；裁的方向是
**路径自己的方向**——直线就是弦，弧就不是。这一点在这一篇第一次看得出来，见下一节。

## 5. 弯边：`angle` 与 45°

`bend left` / `bend right` 是 TikZ 的两种弯法，`bend angle=45` 写在图的选项里，一次管住所有边。
PGF 算一条弯边分两步（`tikzlibrarytopaths.code.tex:252-345`）：

1. **两端先落到形状上**，落在"弦转过 `angle`"的那条射线上：起点沿 `弦 + 45°` 出去，终点从
   `弦 + 180° − 45°` 那一侧进来。所以一条 45° 的弧是**横着**贴上圆的——`e1` 到 `w1` 的弦
   是 45°，`w1` 那头就落在正西；不是从弦与圆的交点斜着扎进去。
2. **控制点**再离这两端各 `0.3915 ×` 两端之间的距离，角度还是那两个。弧顶因此离弦
   `(3/4) × 0.3915 × sin 45° = 0.2076`，弦的两成。

我们的 `bend` 用的就是这套：`angle` 是第一步的那个角，第二步的两个数照抄。

```hxs
draw edges("e1",[arm("w1") | angle(45) | arrow("start")]) | style("edge");    // 从 e1 的顶边竖直出去，横着贴上 w1 的左侧
```

正负是两个方向：正数往行进方向的左侧拐（`bend left`），负数往右侧（`bend right`）。`e1` 上面
那两条边一正一负，就是为了让它们分开走。不写 `angle` 时是 TikZ 的默认 30°。

边上的 `2` 是另一个节点，位置在两处：路径的**中点**，和它**外侧**一点：

```hxs
draw edges("l1",[arm("w1") | angle(-45) | arrow("end") | name("post1")]) | style("edge");
draw "post1" | on_path(0.5) | offset([9, 9]) | math("2") | size(17) | style("note") | anchor("base");
```

`on_path("post1",0.5)` 按弧长取中点，`| offset([9,9])` 把数字 2 的基线中点放在它右上方，
两个方向各移 9。下方的弧用 `[9,-9]`，数字仍在弧外。TikZ 的 `node[swap] {2}`
用 `auto` 和 `swap` 选择文字落在曲线的哪一侧。

## 6. 令牌：库所是空的，点就放得进去

第 1 篇的库所里写着 `p_1`，所以令牌只能放在图例里。这张图的库所是空的，令牌就回到它该在的
地方——中心的黑点（这里是白点，深色底上黑点看不见）。

```hxs
draw circle("w1",5.6) | style("token");      // tokens=1
```

`tokens=3` 不是三颗随手摆的点：petri 库把三颗摆成边长一个 `token distance` 的三角形，
第一颗在上，另两颗在下（`tikzlibrarypetri.code.tex:89-91`）：

```
(0, 0.57)   (−0.5, −0.306)   (0.5, −0.306)     × token distance
```

这里 1ex 折 9.1，`token distance` 是 1.5ex = 13.6，于是：

```hxs
draw "s2" | offset([0, 7.8]) | circle(5.6) | style("token");
draw "s2" | offset([-6.8, -4.2]) | circle(5.6) | style("token");
draw "s2" | offset([6.8, -4.2]) | circle(5.6) | style("token");
```

三个点就是三条 `circle`。让它们好看的是三个数：半径 5.6（`minimum size=1ex` 加 `inner sep`
折过来），间距 13.6，摆法照抄那张表。

## 7. 两块底：`fit` 围住节点

源码把两块灰底画在**背景层**上，因为它们要围住的东西是画完之后才有的：

```tex
\begin{scope}[on background layer]
  \node (r1) [fill=black!10,rounded corners,fit=(w1)(w2)(e1)(e2)(l1)(l2)] {};
```

`layer` 决定叠放顺序，`rect(@points) | fit()` 围住数组中的六个节点。

```hxs
layer 1;
draw rect(["w1","w2","e1","e2","l1","l2"]) | fit() | pad(6) | corner(8) | name("r1") | style("panel");
```

下面分别说明背景范围、层次和样式。

- **`fit` 围的是节点，不是中心。** 写形状名，它取形状的盒子；写坐标，它取那个点。所以两块底
  把四个方块的外沿也算进去，不是只围五个圆。
- **层的顺序就是叠放顺序。** 底在 `layer 1;`，节点在 `layer 2;`，边在 `layer 3;`。`fit` 里的名字
  在这一层还没出现——收集那一趟会来回扫到不再变，所以前向引用是好的。
- **`pad(6)` 是 `fit` 节点自己的 `inner sep`**，`corner(8)` 是 `rounded corners` 的 4pt。

## 8. 中间的蛇形箭头：`wave`

TikZ 为了那条蛇加载了 `decorations.pathmorphing`，参数两个：振幅、段长。

```tex
\draw [shorten >=1mm,->,thick,decorate,
       decoration={snake,amplitude=.4mm,segment length=2mm,pre=moveto,pre length=1mm,post length=2mm}]
  (r1) -- (r2) node [above=1mm,…] {…};
```

`line` 的 `wave([@amp,@period])` 按顺序给出这两个量。

```hxs
draw line("r1","r2") | wave([2.4,12]) | stroke("text") | width(1.4) | arrow("end");
```

`r1`、`r2` 是那两块底的名字，于是这条线从底的右边缘走到另一块的左边缘——和 `shorten >=1mm`
是同一个意图（那条 1mm 的缝这里交给裁边）。

波形照 PGF 的蛇形装饰：整段波长铺满，剩下的弦画直线（它在走完固定宽度之后就落到 `final`），
两端各用 0.3125 个波长把振幅收拢到零——所以箭头顺着弦，不顺着某个零点上的斜率。差别写在
`docs/DESIGN.md` 里：PGF 的收拢是一段四分之一正弦的贝塞尔，这里是一段 `sin²` 的包络，画出来一样。

`wave` 只认**一条两点的开口线**。折线的每一段要按弧长走、曲线要沿切线摆，那是把装饰做成
真的 decoration；没做，就报错，不画近似。

## 9. 三行说明：`\n` 与 `[字]{color=墨}`

说明是三个词的分量：`capacity` 和 `two places` 是红的，"换成两个"这件事全在这两个词上。
TikZ 里它是 `align=center` 加 `\textcolor`；这里是一个字符串里的两种记号：

```hxs
draw "r1" | lerp("r2",0.5) | offset([0,8]) | text(
    "replacement of\nthe [capacity]{color=miss}\nby [two places]{color=miss}") | size(18) | anchor("south");
```

- `lerp("r1","r2",0.5)` 取两个底框中心的中点，`| offset([0,8])` 把它上移 8。
  `anchor("south")` 把整块说明的下边中点放在这里。管道和后面的文字可以分行写。
- `\n` 在图中断行。行距是 1.2 个字号（TeX 的 `\baselineskip`）。
- `[字]{color=墨}` 让这一段字换个颜色，`墨` 是调色板里的名字（`miss`、`accent`、`text@0.5` 都行）。
- `\[` 是字面的方括号，`\\` 是字面的反斜杠。

**断点是我们写的，不是排版器断的。** 源码用 `text width=3cm` 让 TeX 自己断，断出来正好是这
三处；这里写死这三个断点。差别在"改字号要重新想断点"，一样在图上看不出来。

一块字和一行字走的是两条路：一行一段仍是原来那条路（字节不变，`golden` 因此一个都没动）；
多行或多色才逐段落字，锚点量整块，每段从上一段右边接上去。多行文字用 `rotate` 绕整块中心旋转，
形状里的多行字跟着框转（`rect(@p) | text("a\nb") | rotate(30)`）。

## 10. 完整文件

下面的图稿可以独立编译。两块底框、库所和变迁按原图排列。第 3 层各取一例画出边、令牌与标注。
全部连线和令牌见[完整图稿](02-a-petri-net.hxs)。

```hxs
layer 0;
draw rect([0, 0],[720, 500]) | fill("bg");

style panel = options() | fill("neutral") | stroke("none");
layer 1;
draw rect(["w1","w2","e1","e2","l1","l2"]) | fit() | pad(6) | corner(8) | name("r1") | style("panel");
draw rect(["w1b","w2b","e1b","e2b","l1b","l2b"]) | fit() | pad(6) | corner(8) | name("r2")
    | style("panel");

layer 2;
style place = options() | fill(alpha("accent",0.22)) | stroke("accent") | width(1.4);
style red_place = options() | fill(alpha("miss",0.28)) | stroke("miss") | width(1.4);
style transition = options() | fill(alpha("text",0.22)) | stroke("text_dim") | width(1.2);
style edge = options() | stroke("text_dim") | width(1.2);
style note = options() | color("miss");
style token = options() | fill("text") | stroke("none");

draw circle([180, 420],18) | style("place") | name("w1");
draw "w1" | beside("below",60) | circle(18) | style("place") | name("c1");
draw "c1" | beside("below",60) | circle(18) | style("place") | name("s");
draw "s" | beside("below",60) | circle(18) | style("place") | name("c2");
draw "c2" | beside("below",60) | circle(18) | style("place") | name("w2");

[360, 0] as @shift;
draw "w1" | offset(@shift) | circle(18) | style("place") | name("w1b");
draw "c1" | offset(@shift) | circle(18) | style("place") | name("c1b");
draw "c1b" | beside("below",60) | offset([-30, 0]) | circle(18) | style("red_place") | name("s1");
draw "c1b" | beside("below",60) | offset([30, 0]) | circle(18) | style("red_place") | name("s2");
draw "c2" | offset(@shift) | circle(18) | style("place") | name("c2b");
draw "w2" | offset(@shift) | circle(18) | style("place") | name("w2b");

draw "c1" | beside("left",60) | rect() | size([24, 24]) | style("transition") | name("e1");
draw "c2" | beside("left",60) | rect() | size([24, 24]) | style("transition") | name("e2");
draw "c1" | beside("right",60) | rect() | size([24, 24]) | style("transition") | name("l1");
draw "c2" | beside("right",60) | rect() | size([24, 24]) | style("transition") | name("l2");

draw "e1" | offset(@shift) | rect() | size([24, 24]) | style("transition") | name("e1b");
draw "e2" | offset(@shift) | rect() | size([24, 24]) | style("transition") | name("e2b");
draw "l1" | offset(@shift) | rect() | size([24, 24]) | style("transition") | name("l1b");
draw "l2" | offset(@shift) | rect() | size([24, 24]) | style("transition") | name("l2b");

layer 3;
draw edges("e1",[arm("c1") | arrow("end"),arm("w1") | angle(45) | arrow("start"),arm("s") | angle(-45) | arrow("end")])
    | style("edge");

draw circle("w1",5.6) | style("token");
draw "s2" | offset([0, 7.8]) | circle(5.6) | style("token");
draw "s" | offset([0, 24]) | math("$s \le 3$") | size(17) | style("note") | anchor("base");

layer 4;
draw line("r1","r2") | wave([2.4,12]) | stroke("text") | width(1.4) | arrow("end");
draw "r1" | lerp("r2",0.5) | offset([0,8]) | text(
    "replacement of\nthe [capacity]{color=miss}\nby [two places]{color=miss}") | size(18)
    | anchor("south");
```

## 11. 跑起来、改它

```console
$ hxs docs/tutorials/02-a-petri-net.hxs -o out/petri.svg
```

把 `[360, 0] as @shift;` 改成 `[400, 0] as @shift;`。右网向右移 40，两个红色库所仍相距 60，
中间的三行说明向右移 20。

**把 `s̄` 上的三颗令牌改成一颗。** 将写着 `offset("s2",…)` 的三条 `circle` 换成
`draw circle("s2",5.6) | style("token");`。单颗令牌落在中心，和 `w1` 上的一颗相同。

**把 `wave` 改成 `wave([6,24])`。** 振幅翻两倍半、波长翻一倍，箭头还是原来那两个端点：波形是
弦上长出来的东西，端点由写的两个形状名决定。

**把说明改成两行。** 去掉中间那个 `\n`，`the [capacity]{color=miss}` 会接到第一行后面，整块往上收
一行——`anchor("south")` 量的是块，块变矮了，上沿就下来。

## 12. 和 TikZ 的关系

跟了的：

- **node 是一个对象**：形状由字撑开，`inset` 是 `inner sep`，`minimum` 是 `minimum size`。
- **路径裁到边界**：端点写在形状名上就裁到形状边界，方向是路径自己的切向。
- **`pre` / `post`**：`arrow("start")` / `arrow("end")`，方向写在样式里，和画法无关。
- **`bend left/right`**：`angle` 是 `bend angle`，两端落在弦转过它之后的射线上；控制点
  在各端的 `0.3915` 处，弧顶因此是 `0.2076 × 弦`。
- TikZ 的 `edge` 在图中写成 `edges("e1",@arms)`。每条臂都从 `"e1"` 出发，结束在自己的终点。
- `below=of` 和 `left=of` 对应 `beside("名字","below",60)` 和 `beside("名字","left",60)`，从边界量到下一形状的中心。
- `rect(@points) | fit() | pad(6) | corner(8)` 画带圆角的底框，`layer` 决定它在哪一层。
- **`tokens`**：一颗落中心，三颗照库里的表。
- **`decoration=snake`**：`wave([@amp,@period])`。
- **`align=center` + `\textcolor`**：`\n` 与 `[字]{color=墨}`。这里的 `align=` 是 TikZ 的键；
  我们这边的 `align` 管形状里几行靠哪一边，不是同一个东西。

没跟的，和为什么：

- TikZ 的 `label=left:$s$` 包含 `inner sep` 和基线调整。这里用单独的 `math`，在 `offset` 里
  把两侧标签的基线向下移 5 像素。若要把标签写进形状，可以用 `labelmath(["west","s"])`（§2.5）。
- `node distance` 在 TikZ 的图选项里设置。这里逐个写了 60。把 `spacing 60;` 放在前头，
  后面的 `beside("w1","below")` 等就可以省略距离。
- `on_path("名字",0.5)` 给出路径中点。TikZ 的 `auto` 和 `swap` 决定文字在弧的哪一侧，
  这里用 `offset` 和位移 `[9,9]`。
- **`text width` 自己断行。** 断点手写。
- **`wave` 只画一条两点的直线。** 折线与曲线上要按弧长走，还没做。

## 13. 这一篇验证了什么

`tests/nodes.rs` 覆盖：字撑开盒子、`inset` 四边、圆的半对角线、字在正中、写死的
`size`/`r` 不缩水且报差多少、`fit` 装不下字、`text`/`math` 二选一、`minimum` 的下限、`scale`
拒收、命名形状的锚点落在画出来的地方、一条弯边在 45° 的弦上落在圆的正西，以及多行多出来的
一个行距、`align` 把短行放在哪一边、转过的一块整块转。

`tests/blocks.rs` 覆盖：`\n` 断行与 1.2 的字距、`[字]{color=墨}` 接过上一段、锚点量整块、
`anchor("south")` 量块底、空行占高度、`\[` 是字面方括号、三种写坏了的报错、转过的不收、
一行一段仍是老样子。

`tests/wave.rs` 覆盖：波形在两端之间、起伏不超过振幅、斜的弦还是斜的、最后一步顺着弦、
短于一个波长也摆、参数要正数、过细波长因采样点过多报错、折线/闭合/`corner` 各自报错、`bend` 收不了。

`tests/edges.rs` 检查每臂各画一条路径、裁到起点形状的边界、`angle` 画弧及各臂选项的优先顺序，
也检查终点数组为空、缺少终点和整组共用一个路径名时报错。

`tests/aside.rs` 覆盖：默认从边界量、`anchor("名字","center")` 从中心量、初始间距为 `[60,60]`、
`spacing` 改默认步长且只管后面的语句、写死的距离盖过它、角读两个数、转过组里方向跟着转、
`name` 之后还能用、未定义的名字与没有的方位各自报错——这一篇每一个库所的位置都是它算的。

`tests/tutorials.rs` 里这一篇的那条：十一个库所、七颗令牌、两块圆角底、一条蛇形线、四个 `2`、
说明里 `capacity` 与 `two places` 是 `miss` 色，并且**图里每一条路径的两端都不在任何圆的内部**；
另外还查源文件里真的有 `edges` 块与 `beside("w1","below",60)`——正文引了它们，源文件里要是没了，那一节就成了
讲一个不存在的例子。

参考：[`docs/HELIXLANG.md`](../HELIXLANG.md) §2.5（文本与数学，多行与行内换色）、§2.2 与 §2.3
（`wave`、`edges`、`beside("名字","below",42)`）、[`docs/DESIGN.md`](../DESIGN.md)（蛇形包络、多行与
换色、`edges` 与相对摆放、`each` 各自为什么是那个形状）。

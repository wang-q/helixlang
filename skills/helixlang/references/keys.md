# 图形选项表（139 行，175 个函数名）

表中各行摘自 `references/spec/HELIXLANG.md` 的 §2.3。最后一列给出规范行号。
选项用管道设置，如 `draw circle([0,0],12) | fill("warm") | width(2);`。
颜色、方位与模式等用文本，标志写成 `close()`。只有适用的图元才接受该选项。

| 键 | 取值 | 默认 | 规范行 |
| --- | --- | --- | --- |
| `stroke` | 颜色或 `none` | `none`；语句一个墨键都没写时补一条 `stroke("text")`（见下，`design/04-ink.md` 的「默认墨」） | 736 |
| `fill` | 颜色、`[上色,下色]`（两色渐变，方向由 `shadeangle` 转）或 `none` | `none` | 737 |
| `shading` | `axis` / `radial` / `ball`：这层坡往哪儿铺——从上沿到下沿、从框心到框边、还是拿一个颜色调出五个停点从左上照亮（见下「`shading` 说这层坡怎么铺」）。颜色仍取 `fill`：前两个要 `["warm","accent"]`、球要一个色；不写 `fill` 时用 PGF 的默认（灰到白、灰到白、蓝），显式写 `fill("none")` 与它冲突。`text` / `math` / `row` / `point` 没有面；`tree` 的枝条也是开放线段，没有面可填 | 不写即按 `fill` 自己的意思 | 738 |
| `fillrule` | `nonzero` / `evenodd`：一条自己穿过自己的闭合路径，面怎么数圈（见下「数圈」）；TikZ 是两个不带值的开关 `nonzero rule` / `even odd rule`。树枝是开放线段，没有面可填，写了报错 | `nonzero` | 739 |
| `pattern` | 名字：`dots` / `fivepointed-stars` / `bricks` / `horizontal-lines-light-blue` / `crosshatch-dots-light-steel-blue`：这个面是一块瓦片铺满，而不是一种颜色（见下「图案」）。后两块自带颜色，`patterncolor` 换不掉它们。与 `fill` 同时出现时，最后调用的生效。树枝是开放线段，没有面可填，写了报错 | 无 | 740 |
| `patterncolor` | 颜色：瓦片自己那道墨的颜色，TikZ 的 `pattern color`；写在 `pattern` 前后都一样。`pattern` 是自带颜色的那两块时报错 | `text`（默认墨） | 741 |
| `shadow` | 标志：形状底下垫一份自己的副本，TikZ 的 `circular drop shadow`。副本是**这条路径**的第二次走法，绕它包围盒的中心放大、往右下挪一点、填半灰，到盒子的边上淡掉（见下「影子」）。`text` / `math` / `row` / `point` 没有形状，写了报错 | 不写即不垫 | 742 |
| `shadowscale` | 数（大于 0，仅 `shadow`）：副本比原形大多少倍，TikZ 的 `shadow scale`；不写 `shadow` 时报错 | `1.1` | 743 |
| `fading` | 文本。方向名 `south` / `north` / `east` / `west`（这个方向的边上淡到全无）、引号里的 `"circle with fuzzy edge 10 percent"` / `"…15 percent"` / `"…20 percent"` / `"fuzzy ring 15 percent"`（径向：中间实、边上淡掉，或边上留一道窄环），或 `none`（不淡）：这一句自己的墨照这条坡淡掉，TikZ 的 `path fading`（见下「`fading` 淡的是这一句自己的墨」）。`text` / `math` / `row` / `point` 写了报错 | 不写即不淡 | 744 |
| `fadingangle` | 度（仅 `fading` 的四个方向词）：整条坡绕框心转多少，与 `rotate` 一样逆时针量，TikZ 的 `fading angle`；不写 `fading`、写 `fading("none")` 或径向淡出时都报错 | `0` | 745 |
| `width` | 非负数（逻辑像素），或一个名字：`ultra-thin` `very-thin` `thin` `semithick` `thick` `very-thick` `ultra-thick`，依次是 0.1 到 1.6pt，TikZ 的七个命名线宽 | `1.0` | 746 |
| `dash` | 非负长度，偶数个、最多四对，交替画与不画（如 `[4,2]` 或 `[4,2,1,2]`）；画段长度至少有一个大于 0。也可写名字：`solid` `dotted` `densely-dotted` `loosely-dotted` `dashed` `densely-dashed` `loosely-dashed` `dash-dot` `densely-dash-dot` `loosely-dash-dot` `dash-dot-dot` `densely-dash-dot-dot` `loosely-dash-dot-dot`，TikZ 的十三个命名图案 | `solid` | 747 |
| `dashphase` | 数：虚线图案从第几段开始，TikZ 的 `dash phase`；SVG 的 `stroke-dashoffset` 数的也是这个距离，数照抄。没有有效虚线时不起作用 | `0` | 748 |
| `dashexpand` | 标志（仅虚线，且图案是一段画、一段空；多子路径的 `paths` 不收）：空档伸缩，图案正好铺满整条路径，TikZ 的 `dash expand off`。短划保持写下的长度，开头与末尾各留一段空档 | 不写即图案原样重复，末段被路径的尽头切短 | 749 |
| `angle` | 有符号角度（仅 `bend`）：两端对称的弓形，等于 `out(@angle) \| in(180-@angle)`，即 TikZ 的 `bend left=angle`；正数往行进方向的左侧，负数往右侧；不限制在一周内，按角度计算 | `30` | 750 |
| `out` / `in` | 有符号角度（仅 `bend`）：`out` 是起点那个控制点、`in` 是终点那个，都从弦量；正数朝弦的左侧，负数朝右侧。两端在一处时没有弦，改从横轴量。不写 `in` 时取 `180 − out`。TikZ 的 `out` / `in` 默认是绝对角，要写 `relative` 才是这个读法 | `30` / `180 − out` | 751 |
| `looseness` | 非负数（仅 `bend`）：控制点离端点的距离乘几倍，TikZ 的 `looseness`；1 时 `out` 与 `in` 相差 90° 正好一段四分之一圆 | `1` | 752 |
| `outloose` | 非负数（仅 `bend`）：只乘起点那一臂，TikZ 的 `out looseness`；写在 `looseness` 之上 | 等于 `looseness` | 753 |
| `inloose` | 非负数（仅 `bend`）：只乘终点那一臂，TikZ 的 `in looseness` | 等于 `looseness` | 754 |
| `mindist` | 非负长度（仅 `bend`）：两臂都不得短于这个数，TikZ 的 `min distance`；在乘完松紧之后生效，所以松紧很小时仍有一段看得见的弯 | `0` | 755 |
| `apex` | 坐标（仅 `parabola`）：顶点在哪，TikZ 的 `bend=` 键；与 `bendpos` / `height` 只能写一种 | 无 | 756 |
| `bendpos` | 比例（仅 `parabola`）：顶点落在弦的几分之几处，`0` 是起点、`1` 是终点，范围 `0..=1`，TikZ 的 `bend pos` | 写了 `height` 是 `0.5`，否则 `0` | 757 |
| `height` | 长度（仅 `parabola`）：顶点在那个落点上方多高，正数朝语句自己的 y 轴，TikZ 的 `parabola height` | `0` | 758 |
| `amp` | 长度（仅 `brace`）：尖离弦多远，PGF 的 `amplitude`；要大于 0 | `10` | 759 |
| `aspect` | 比例（仅 `brace`）：尖落在弦的几分之几处，范围 `0..=1`，PGF 的 `aspect` | `0.5` | 760 |
| `through` | 名字（仅 `circle`）：半径是圆心到这个点的距离，TikZ 的 `circle through`；与 `r`、`fit`、`text` / `math`、`minimum`、`minw`、`minh` 互斥 | 无 | 761 |
| `startborder` / `endborder` | 闭合路径名。开口 `line` 支持直线和直角折线，沿首段或末段求交。`curve` 取端点到相邻控制点的线段，开口 `spline` 取端点到相邻插值点的线段，先移动端点再生成曲线。多个交点取最靠近线段另一端的一个。没有交点或两点连接线裁短后反向、缩成一点时报错，裁短后的路径可用 `on_path("名字",t)` 取点 | 无 | 762 |
| `take_side` | 单个方向词 `above` / `below` / `left` / `right`（仅 `meet`）：多个交点按这个方向选一个 | 只有一个交点时无 | 763 |
| `wave` | 在装饰选项组里用 `wave()` 选正弦波。直接用于折线时给两个有限正数 `[振幅,波长]`（仅两点的开口 `line`）：把这段直线画成蛇形，PGF 的 `decoration=snake`；与非零 `corner` 互斥，`corner(0)` 或全零列表不磨角。相对线长太细、需要超过 100,000 个采样点时，增大波长 | 不写即直线 | 764 |
| `decorate` | 沿单条路径按弧长重复图案，可选 `zigzag`、`wave`、`square`、`coil`（见下文） | 不装饰 | 765 |
| `zigzag` | 标志：这条路径换成沿它走的一圈锯齿，TikZ 的 `decorate, decoration=zigzag`。段长 10pt、振幅 2.5pt，是 PGF 给一切装饰的初值；描边、填充与尖都落在齿上。零长度路径保留原样；`text` / `math` / `row` 没有路径，写了报错 | 不写即原路径 | 766 |
| `arrow` | `start` / `end` / `both` / `none`，或引号里的**箭头样式**（TikZ 那一套：`"-to"`、`"-{Stealth[length=8, open]}"`、`">-Stealth"`，见下「箭头样式」）。启用箭头仅限 `line`（不闭合）/ `curve` / `spline` / `bend` / `parabola` / `brace` / `arc`，其余图元与 `line(@points) \| close()` 都报 "has no endpoints to draw an arrow"。启用箭头的 `arc` 同写 `fill` 也报错，因为填充边界用弦收口。`arrow("none")` 可取消继承的箭头，不触发这两种冲突。尖不挂在描边上：`stroke("none")` 时线不画、尖照画，纸里只留尖 | `none` | 767 |
| `tips` | `tips()`、`tips(true)`、`tips("proper")`、`tips("never")` 或 `tips(false)`：这条路径的尖画不画。`proper` 在零长的路径上不画；`stroke("none")` 不影响尖的显示；不写即 `true` | `true` | 768 |
| `mark` | 引号里的 `位置:形状[选项…]`（仅 `line` / `curve` / `spline` / `bend` / `parabola` / `arc` / `paths`，可重复写，按次序叠在路径上），见下「路径上的记号」 | 无 | 769 |
| `cap` | `butt` / `rect` / `round`：一条描边的两个端点怎么收，`rect` 多出半个线宽（TikZ 也叫 `rect`，SVG 叫 `square`） | `butt` | 770 |
| `line_join` | `miter` / `round` / `bevel`：拐角怎么连，见下「折角」 | `miter` | 771 |
| `miterlimit` | 数（不小于 1，仅 `line_join("miter")`）：尖最多伸出顶点的倍数，越过就改画 bevel，TikZ 的 `miter limit`；SVG 自己的默认是 4，所以这个数总要写出来 | `10` | 772 |
| `double` | 颜色或 `none`：给这条描边一个芯，`stroke` 的颜色成边框；`none` 关闭双线（见下「双线」） | 无（单线） | 773 |
| `core` | 非负数：双线中间那道芯的宽度，TikZ 的 `double distance`；整条 `2 × width + core` 宽，两边边框各一个 `width`。没有 `double` 时报错 | 等于 `width` | 774 |
| `centers` | 数：双线的两条线中心之间隔多远，TikZ 的 `double distance between line centers`；芯厚是它减 `width`，所以必须比线宽大。与 `core` 同写是矛盾 | 无（芯等于 `width`） | 775 |
| `shadeangle` | 度（仅直坡：`fill(["warm","accent"])` 或 `shading("axis")`）：这层过渡朝哪边走，零度是上到下、`90` 是左到右，TikZ 的 `shading angle`。平涂、`radial` 与 `ball` 都没有方向可转，写了报错 | `0` | 776 |
| `corner` | 非负数（逻辑像素，仅 `line` 与 `rect`）：每个顶角沿两边各让出的内缩量，`0` 即尖角。`line` 也可以写数值数组，每个角一个数，按路径经过的次序；`rect` 只收一个数 | `0` | 777 |
| `opacity` | 不透明度。取 0 到 1，含两端，越界报错。`text`、`math`、`row` 不收这个键，可写 `color(alpha("text_dim",0.4))` | `1` | 778 |
| `anchor` | 这个点指的是盒子的哪个点：`center` / `north` / `south` / `east` / `west` / 四个角，基线的三种 `base` / `base_west` / `base_east`，中线的三种 `mid` / `mid_west` / `mid_east`。`text`、`math` 收这十五个；`rect`、`ellipse` 在 `size` 或字确定盒子时收这十五个，`fit` 不收。`circle` 的坐标固定指圆心，不收 `anchor`；圆周上的点写 `anchor("名字","方位")`（§2.4） | `base_west`（形状是 `center`） | 779 |
| `size` | 非负数（仅 `text` `math` `row` 与 `tree`，字号；`text` / `math` / `row` 的 `0` 不输出，`tree` 的 `0` 不画叶名）；一个数或非负的 `[宽,高]`（仅 `rect` `ellipse`，盒子的尺寸，`rect(@p) \| size([@w,@h])` 那一种写法） | `12`；`rect` `ellipse` 无 | 780 |
| `shape` | `box` / `diamond` / `triangle` / `dart` / `trapezium`（仅 `rect`）：这个盒子的边框是哪一条。`box` 是四条边，四个多边形都按射线求方位、方位词落在边上；前三条内接在盒子里，梯形的上下边不同宽、下边伸到盒子外面（`size` 给的是上边），它另有八个边角词；只收 `corner(0)` | `box` | 781 |
| `borderrotate` | 度（仅 `shape` 是多边形的 `rect`）：边框自己转一个角，字留在原处，TikZ 的 `shape border rotate`。角在形状自己的框里量、绕中心转，与 `rotate` 叠着走；盒子不变，转出去的边框可以越出盒子。盒子、圆与椭圆不收 | `0` | 782 |
| `fit` | 标志（仅 `rect`、`ellipse` 与 `circle`）：构造函数接收要围住的点和形状，`fit()` 直接写在图元上 | 不写即不围 | 783 |
| `pad` | 数（仅 `fit`，逻辑像素）：框往四周推出去多少，可为负；不随 `scale` 缩 | `0` | 784 |
| `color` | 颜色（仅 `text` `math` `row` `tree`，以及形状里的字）：字要有颜色，不能写 `none` | `text` | 785 |
| `bg` | `bg()` 取默认底色，`bg("warm")` 指定颜色，`bg("none")` 取消底色（仅 `text` `math`）：这一行字垫一块底色，压住它穿过的线；转过的字不收 | 不写即不垫 | 786 |
| `inset` | 数：字到框边的距离，TikZ 的 `inner sep`。写在 `text` `math` 上要配 `bg`，默认 `2`；写在形状上就是字到形状边框的距离，默认 `3` | 见左 | 787 |
| `align` | `left` / `center` / `right` / `justify`（形状里的 `text`）：几行字靠墨盒的哪一边；只有一行、又没写 `textwidth` 时没有分别（三种边是同一个点）。`justify` 把除了段末行与 `\n` 断出来的行之外的每一行撑到列宽，撑开的是词间空档；一行字时它与 `left` 相同 | `center` | 788 |
| `textwidth` | 正数（仅形状里的 `text`，逻辑像素）：这一列排多宽，TikZ 的 `text width`。超出去就折行，框宽 = 它 + 两边各一份 `inset`；一个词比它宽时报错并给出它要多少 | 无（不写即按最宽的一行撑开） | 789 |
| `textheight` / `textdepth` | 数（仅形状里的字，逻辑像素，不小于 0）：字盒的高与深，TikZ 的 `text height` / `text depth`。写下的数换掉量出来的那一份，框按新盒子加 `inset` 长，字坐在盒子的下沿；高换掉整块字的高度，行距不再另加；`minh` 托的是框，两者取大的 | 无（不写即按排出来的量） | 790 |
| `label` / `labelmath` | `"文字"`、`[位置,"文字"]` 或 `options() \| position("east") \| text("文字")`（仅 `rect` `circle` `ellipse`）：在边框外挂一段字，TikZ 的 `label`；`center` 把字放在形状中心。位置是任意有限角度（度，按 360° 周期计算）或九个方位名；不写是 `north`；字的锚自己朝外；`labelmath` 排的是公式；选项见 §2.5「标注自己的样子」 | 无 | 791 |
| `pin` / `pinmath` | 同上（仅 `rect` `circle` `ellipse`）：另外画一条从边框到字的细线，TikZ 的 `pin`；`center` 把字放在形状中心，引线长度为零 | 无 | 792 |
| `labeldistance` | 数（仅 `rect` / `circle` / `ellipse`）：标注与边框之间再插多远，TikZ 的 `label distance`；负数往里；按页面坐标给定，不随 `scale` 缩放 | `0` | 793 |
| `pindistance` | 数（仅 `rect` / `circle` / `ellipse`）：`pin` 那条细线多长，TikZ 的 `pin distance`；标注自己的 `pindistance` 可覆盖；按页面坐标给定，不随 `scale` 缩放 | `3ex`（字号 12 时 19.5） | 794 |
| `text` / `math` | 字符串（仅 `rect` `circle` `ellipse`）：形状里的字，**形状由它撑开**（§2.5「形状里的字」）；两个只能写一个 | 无 | 795 |
| `split_node` | 标志（仅 `circle`）：把圆分成两半，上半段装 `text` / `math`、下半段装 `lower_text` / `lowermath`，TikZ 的 `circle split`；弦在正中，框按高的那半算（§2.5「拆开的圆」） | 不写即一个圆 | 796 |
| `lower_text` / `lowermath` | 字符串（仅带 `split_node` 的 `circle`）：下半段的字，与 `text` / `math` 同一对读法 | 无（与 `split_node` 同写） | 797 |
| `lowerfont` / `lowercut` / `lowerface` / `lowercolor` | 正数 / 切面 / 字面 / 颜色（仅带 `split_node` 的 `circle`）：下半段自己的字号、切面、字面与颜色；字要有颜色，不能写 `none`。TikZ 的 `every lower node part`；不写就取上半段的 | 同上半段 | 798 |
| `font` | 正数（仅形状里的字）：字多大 | `12` | 799 |
| `face` | `sans` / `mono` / `serif`：正文、`row` 与形状文字用哪一份字；公式内容仍由公式引擎排版 | `sans` | 800 |
| `cut` | `plain` / `bold` / `italic` / `bold-italic`（形状里的 `text` 与 `row` 的正文段）：字的切面，TikZ 样式里的 `font=\itshape` | `plain` | 801 |
| `minimum` | 由字撑开的形状用非负数指定宽高下限，对应 TikZ 的 `minimum size`。不能与精确的 `size`、`r` 或 `fit` 同写。数值轴用它指定下限 | 形状无限制，轴取数据下界 | 802 |
| `minw` / `minh` | 非负数（仅由字撑开的形状）：矩形与椭圆只给宽或只给高的下限，TikZ 的 `minimum width` / `minimum height`；与 `minimum` 同写取大的。圆只有一个半径，这两个键都给直径下限，取较大的值。不能与精确的 `size` / `r` 或 `fit` 同写 | 无 | 803 |
| `outersep` | 非负数或 `auto`（`rect` / `ellipse` / `circle`，逻辑像素）：锚点落在边框外面多远，TikZ 的 `outer sep`。画出来的框不动，`fit` 围的盒子与停到边框上的路径跟着动；不随 `scale` 缩；`auto` 取描边线宽的一半，无描边时为零 | `0` | 804 |
| `mono` | 标志（仅 `text`）：用等宽脸排这一行 | 不写即正文脸 | 805 |
| `format` | 数字格式包括 `p` / `sci` / `si` / `bases` / `plain` / `num` / `signed` / `bits` / `score` / `tally`（`text` 与 `math` 的数值标签，与 `decimals` / `fixed` 互斥。图表刻度另见 §2.13） | 无 | 806 |
| `name` | 名字（§2.4）。`point` 给点取名；`tree` 给节点名加前缀（§2.6）；`paths` 给裁切区域取名；`line` / `curve` / `spline` / `bend` / `parabola` / `brace` / `arc` 给路径取名，坐标写 `on_path("名字",t)` 取上面的点；`rect` / `circle` / `ellipse` 给形状取名，坐标写 `anchor("名字","方位")`（§2.4）。名字属于具体语句，不能写进 `style` | 无 | 807 |
| `spacing` | `group` 或 `usepic` 内 `beside` 省略距离时的默认值。给一个非负数，或按横向、纵向给一对非负数，如 `spacing([90,30])` | 继承外层，初值 `[60,60]` | 808 |
| `clip` | 名字（仅 `group`）：一个起了名字的形状或路径，组里的东西只显示在它围出的面里；区域形状自己的墨按原语句的样式照常画，`corner` 的圆角也不带过来（区域是那个框） | 无 | 809 |
| `sloped` | 标志（`text`、`group`、`usepic`）：角度取所在路径的切线；切向朝左时先把方向转过来 180°，字从左往右读。与 `rotate` 互斥 | 不写即不转 | 810 |
| `along` | 标志（仅 `text`）：在 `on_path("路径名",t)` 处按字宽逐字取切向，只收单行。与 `sloped`、`upsidedown`、`rotate`、`bg` 互斥 | 不写即整行排 | 811 |
| `upsidedown` | 标志（`text`、`group`、`usepic`，与 `sloped` 同写，TikZ 的 `allow upside down`）：不转那 180°，字顺着路径自己的方向倒过去 | 不写即翻正 | 812 |
| `rotate` | 度（`math`、`row` 绕各自盒心转；`text`：绕自身盒心转，与 `sloped`、`along` 互斥；`rect` / `ellipse`：形状自己转，绕它写下的那个点，方位词与字一起转；`circle` 不收） | `0` | 813 |
| `above` / `below` | 数（`text`、带 `sloped` 的 `group` 或 `usepic`，逻辑像素，互斥）：沿路径法向把这一句挪开，`above` 在行进方向的左侧；`sloped` 把方向转过来时法向跟着转 | 无 | 814 |
| `style` | 选项值，如 `style(@edge)` 或 `style(options() \| stroke("accent"))`。覆盖次序见 §2.4 | 无 | 815 |
| `gap` | 数：树的相邻叶纵向距离（`tidy` 为相邻子树的最小纵向间隔，不得为负），或一行里相邻两段之间的距离（仅 `row`） | `40`；`row` 是 `6` | 816 |
| `phase` | `origin` / `corner`（仅 `grid`）：网格线按步长从语句原点或框的最小角起算 | `origin` | 817 |
| `depth` | 非负数（仅 `tree`，根到最深叶的横向距离，`tidy` 为父子框的横向间隔） | 必写 | 818 |
| `mode` | 树用 `phylogram` / `cladogram` / `tidy` / `chronogram`，投影用 `ortho` / `perspective` | 树用 `phylogram`，投影用 `ortho` | 819 |
| `view` | `project` 的三轴转角 | `[0,0,0]` | 820 |
| `distance` / `near` | 透视的相机距离与近平面距离 | 按场景纵深算 | 821 |
| `cull` | 只保留投影后逆时针的面 | 关 | 822 |
| `point` / `line` / `face` / `text` | 投影图元的选项组，每个顶点写一个 `p([@x,@y,@z])` | 无 | 823 |
| `matrix` | 同一列的段靠左对齐（仅 `row`） | 关 | 824 |
| `rowsep` | 行盒之间的非负间距（仅 `row`） | 按基线与内容算 | 825 |
| `collapse` | 折叠具名内部节点（仅 `tree`） | 无 | 826 |
| `branch` | 按节点名指定入枝样式（仅矩形树） | 沿用树的笔 | 827 |
| `supportpos` | 内部节点的标签沿入枝摆放的比例，0 到 1（仅矩形树） | 从父节点起向右留空 | 828 |
| `support` | 非负数（仅 `tree`，内部节点标注的字号；`0` 不画） | `tidy` 沿用 `size`，其余为 `0` | 829 |
| `inline` / `display` | 标志，互斥（仅 `math`） | 不写即 `display` | 830 |
| `at` | 坐标。指定组或图块实例的原点、正多边形的中心，或更新带位置的图元 | 组与正多边形默认为原点 | 831 |
| `scale` | 组和图块的缩放倍数，绝对值至少 0.000001 | `1` | 832 |
| `floating` | 标志。组内图元不扩大外层的自动边界 | 关 | 833 |
| `step` | 网格步长、沿路径重复放置的距离或图表主刻度间隔 | 见 §2.2、§2.4、§2.13 | 834 |
| `stop` | 沿路径放置或装饰区段的结束比例 | `1` | 835 |
| `bbox` | `page` 的画框。两个角组成数组，如 `bbox([[0,0],[120,80]])`，也可以用点名或坐标表达式 | 按图元测量 | 836 |
| `left` / `right` | `page` 的左右边界横坐标，如 `left(10)` 和 `right(110)` | 保留原边界 | 837 |
| `close` | 标志。把 `line` 或 `spline` 的末点连回首点 | 关 | 838 |
| `mirror` | 标志。翻转 `brace` 的方向 | 关 | 839 |
| `dot` | 标志。在命名点上画圆点 | 关 | 840 |
| `hobby` / `via` | `spline` 的全局插值标志或三点构造方法，见下文 | 局部插值 | 841 |
| `center` | 圆弧或环形扇区的中心。也可用构造函数的第一个实参给出 | `arc()` 接续上一笔，`wedge` 必填 | 842 |
| `r` | 圆、圆弧、投影点或正多边形的半径 | 依图元而定 | 843 |
| `from` / `to` | 圆弧或环形扇区的起角和终角，单位为度 | 必填 | 844 |
| `inner` / `outer` | 环形扇区的内外半径。`inner` 也可为正多边形指定内顶点半径 | 扇区两项必填 | 845 |
| `merge` | 标志。拼接 `paths` 的开放子路径 | 关 | 846 |
| `sides` | 正多边形边数，3 到 1000000 的整数 | 无 | 847 |
| `affine` / `viewport` | `paths` 的六项仿射变换或八项矩形映射，二选一 | 原坐标 | 848 |
| `plane` / `offset` | `paths` 所在的三维平面与法向偏移量。`offset` 还可用二维位移移动带位置的图元 | 不投影 | 849 |
| `anchors` | `paths` 的名字与局部点对，如 `[["A",[0,0]]]` | 无 | 850 |
| `position` | 标注的位置，可给角度或方位 | `north` | 851 |
| `absolute` | 标志。标注位置按画面方向计算 | 跟随形状 | 852 |
| `outline` | 标志。给标注加框 | 关 | 853 |
| `pinedge` | 引线的选项组 | 见 §2.5 | 854 |
| `snake` / `prelength` | 引线上启用波浪的标志与开头的直段长度 | 见 §2.5 | 855 |
| `shorten` | 引线从形状一端缩短的距离 | `0` | 856 |
| `square` / `coil` | 装饰选项组里的方波或弹簧标志 | 无 | 857 |
| `amplitude` | 装饰图案的振幅，正数或正数数组 | 必填 | 858 |
| `segments` / `segment_length` | 周期数或每周期长度，二选一 | 必填一项 | 859 |
| `start` / `rest` | 装饰的起始比例与剩余区段的画法 | `0`、`line` | 860 |
| `fixed` / `decimals` | 数字标签保留或裁去尾零的小数位数。刻度只用 `decimals` | 见 §2.5、§2.13 | 861 |
| `prefix` / `suffix` | 刻度标签前后的文字。数字标签也收 `prefix` | 空文本 | 862 |
| `p` | 投影对象的一个三维顶点，可重复 | 必填 | 863 |
| `x_axis` / `y_axis` | 图表的横轴或纵轴选项组 | 自动范围 | 864 |
| `maximum` | 数值轴上限。下限用 `minimum` | 数据上界 | 865 |
| `ticks` | 刻度选项组 | 自动 | 866 |
| `about` / `minor` | 期望的主刻度间隔数与每段的小刻度数 | `5`、`0` | 867 |
| `logarithmic` / `grid` | 数值轴取对数或在主刻度画网格的标志。分类轴也收 `grid` | 关 | 868 |
| `categorical` / `autorotate` | 分类横轴与标签自动旋转标志 | 关 | 869 |
| `line` / `scatter` / `bar` / `histogram` | 图表系列选项组，按调用顺序绘制 | 至少一个系列 | 870 |
| `stacked` | 标志。堆叠柱形系列 | 并排 | 871 |
| `data` | 系列引用的表 | 无 | 872 |
| `x` / `y` / `upper_data` | 横坐标、纵坐标、直方图区间右端点的列名或数组 | 见 §2.13 | 873 |
| `error` / `legend` | 系列的误差列或数组、图例文字 | 无 | 874 |

`arrow("-{Stealth[length=8, open]}")` 的引号内使用箭头样式语法，详见 §2.3。

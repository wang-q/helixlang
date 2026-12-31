# 图形选项表（130 行，156 个键）

表中各行摘自 `references/spec/HELIXLANG.md` 的 §2.3。最后一列给出规范行号。
选项用命名参数设置，如 `draw circle([0,0],12, fill="warm", width=2);`。
颜色、方位与模式等用文本，标志写成 `close=true`。只有适用的图元才接受该选项。

| 键 | 取值 | 默认 | 规范行 |
| --- | --- | --- | --- |
| `stroke` | 颜色或 `none` | `none`。是否补 `stroke="text"` 见本节「默认墨」 | 276 |
| `fill` | 颜色、`[上色,下色]`（两色渐变，用 `shading=["axis",角度]` 转向）或 `none` | `none` | 277 |
| `shading` | `"axis"` 线性渐变、`"radial"` 径向渐变或 `"ball"` 球面渐变。只有 `shading=["axis",90]` 这类线性渐变可给角度，逆时针为正。前两种接收两色 `fill`，球面接收单色。见下文「线型与填充」 | 按 `fill` 决定 | 278 |
| `fillrule` | `nonzero` 按绕数判断内部，`evenodd` 按奇偶判断。用于树枝时报错。见下文「线型与填充」 | `nonzero` | 279 |
| `pattern` | `"dots"`、`"fivepointed-stars"`、`"bricks"` 可用两项数组指定图案和颜色。`"horizontal-lines-light-blue"` 和 `"crosshatch-dots-light-steel-blue"` 自带颜色。与 `fill` 同时出现时，最后写的生效 | 不画图案，启用时默认用 `text` 色 | 280 |
| `shadow` | 在形状下方画阴影。`shadow=true` 用默认缩放倍数，`shadow=1.3` 指定倍数，须为正数。见下文「线型与填充」 | 不画阴影，启用时默认放大 1.1 倍 | 281 |
| `fading` | `"south"`、`"north"`、`"east"`、`"west"` 指定淡出方向，可用两项数组指定方向和逆时针角度。径向淡出和 `"none"` 不接收角度，见下文 | 不淡出 | 282 |
| `width` | 非负数（逻辑像素），或一个名字：`ultra-thin` `very-thin` `thin` `semithick` `thick` `very-thick` `ultra-thick`，依次是 0.1 到 1.6pt，TikZ 的七个命名线宽 | `1.0` | 283 |
| `dash` | 非负长度，偶数个、最多四对，交替画与不画（如 `[4,2]` 或 `[4,2,1,2]`）；画段长度至少有一个大于 0。也可写名字：`solid` `dotted` `densely-dotted` `loosely-dotted` `dashed` `densely-dashed` `loosely-dashed` `dash-dot` `densely-dash-dot` `loosely-dash-dot` `dash-dot-dot` `densely-dash-dot-dot` `loosely-dash-dot-dot`，TikZ 的十三个命名图案。除 `solid` 外可给 `[图案,相位]`，相位的单位为逻辑像素，与 SVG 的 `stroke-dashoffset` 同号 | `solid`，虚线相位为 0 | 284 |
| `dashexpand` | 标志（仅虚线，且图案是一段画、一段空；多子路径的 `paths` 不收）：空档伸缩，图案正好铺满整条路径，TikZ 的 `dash expand off`。短划保持写下的长度，开头与末尾各留一段空档 | 不写即图案原样重复，末段被路径的尽头切短 | 285 |
| `angle` | 角度用度数。圆弧和扇区必写 `[起角,终角]`。弯边与分支可给两端控制点相对弦的角度 `[起点角,终点角]`，两端重合时从横轴量。单个数 a 表示 `[a,180−a]`。正多边形用一个数指定首个顶点的角度 | 弯边取 30，分支默认走直线，正多边形取 0 | 286 |
| `looseness` | 弯边控制点到端点的距离倍数。一个非负数同时设置两端，或用两个非负数 `[起点倍数,终点倍数]` 分别指定 | `1` | 287 |
| `mindist` | 非负长度（仅 `bend`）：两臂都不得短于这个数，TikZ 的 `min distance`；在乘完松紧之后生效，所以松紧很小时仍有一段看得见的弯 | `0` | 288 |
| `apex` | 坐标（仅 `parabola`）：顶点在哪，TikZ 的 `bend=` 键；与 `aspect` / `height` 只能写一种 | 无 | 289 |
| `height` | 长度（仅 `parabola`）：顶点在那个落点上方多高，正数朝语句自己的 y 轴，TikZ 的 `parabola height` | `0` | 290 |
| `aspect` | 弦上的位置比例，范围 `0..=1`。`brace` 取括号尖的位置，`parabola` 取顶点加上 `height` 之前的位置 | 括号和给出 `height` 的抛物线取 `0.5`，其余抛物线取 `0` | 291 |
| `through` | 名字（仅 `circle`）：半径是圆心到这个点的距离，TikZ 的 `circle through`；与 `r`、`fit`、`text` / `math`、`min` 互斥 | 无 | 292 |
| `startborder` / `endborder` | 闭合路径名。开口 `line` 支持直线和直角折线，沿首段或末段求交。`curve` 取端点到相邻控制点的线段，开口 `spline` 取端点到相邻插值点的线段，先移动端点再生成曲线。多个交点取最靠近线段另一端的一个。没有交点或两点连接线裁短后反向、缩成一点时报错，裁短后的路径可用 `on_path("名字",t)` 取点 | 无 | 293 |
| `take` | `meet` 取一个交点。正整数从 1 起沿第一个对象排序。单个方向词 `above` / `below` / `left` / `right` 取该方向的唯一最远点 | 恰有一个交点时可省略 | 294 |
| `crossings` | `group`、`usepic` 给出两个名字，沿第一个对象依次在每个交点放置图块，最多 2048 处 | 不重复 | 295 |
| `wave` | 在装饰选项组里用 `wave=true` 选正弦波。两点的开口 `line` 可直接给两个有限正数 `[振幅,波长]`，沿弦排完整周期，余段画直线。默认箭头沿弦向外，[沿弦裁短](spec/arrows.md#描边如何裁短)的总量须小于弦长。与非零 `corner` 互斥，`corner=0` 或全零列表不磨角。采样点超过 100,000 时需增大波长 | 不写即直线 | 296 |
| `decorate` | 沿单条路径按弧长重复图案，可选 `zigzag`、`wave`、`square`、`coil`（见下文） | 不装饰 | 297 |
| `zigzag` | 标志：这条路径换成沿它走的一圈锯齿，TikZ 的 `decorate, decoration=zigzag`。段长 10pt、振幅 2.5pt，是 PGF 给一切装饰的初值；描边、填充与尖都落在齿上。零长度路径保留原样；`text` / `math` / `row` 没有路径，写了报错 | 不写即原路径 | 298 |
| `arrow` | `"start"`、`"end"`、`"both"`、`"none"` 或 `tip("Stealth")` 等箭头规格，多支用数组。只在开口的 `line`、`curve`、`spline`、`bend`、`parabola`、`brace` 和无填充的 `arc` 上启用 | `"none"` | 299 |
| `tips` | `true` 照常绘制，`"proper"` 只在路径长度为正时绘制，`"never"` 或 `false` 隐藏箭头 | `true` | 300 |
| `mark` | 路径接收 `mark("circle", at=0.5)` 等记号规格或规格数组。图表的散点和孤立样本用 `mark="Diamond"` 等形状名；`scatter` 还接收不含变换的匿名 `group([...])` 自定义标记 | 路径无记号，图表用 `"Circle"` | 301 |
| `cap` | `butt` / `rect` / `round`：一条描边的两个端点怎么收，`rect` 多出半个线宽（TikZ 也叫 `rect`，SVG 叫 `square`） | `butt` | 302 |
| `join` | `"miter"` 斜接、`"round"` 圆接或 `"bevel"` 斜切。`join=["miter",上限]` 限制斜接的尖长倍数，上限至少为 1 | `"miter"`，上限 10 | 303 |
| `double` | 双线的芯色和可选芯宽。芯宽为非负数，默认等于 `width`。芯宽为 0 时只画外层，`stroke="none"` 时两层都不画。`double="none"` 关闭双线，不能指定芯宽 | 单线 | 304 |
| `centers` | 双线的两条描边的中心间距，须大于 `width`。芯宽等于中心间距减线宽，不能同时给 `double` 指定芯宽 | 见 `double` | 305 |
| `corner` | 非负数（逻辑像素，仅 `line` 与 `rect`）：每个顶角沿两边各让出的内缩量，`0` 即尖角。`line` 也可以写数值数组，每个角一个数，按路径经过的次序；`rect` 只收一个数 | `0` | 306 |
| `opacity` | 不透明度。取 0 到 1，含两端，越界报错。`text`、`math`、`chem`、`latex`、`row` 不收这个键，可写 `color=alpha("text_dim",0.4)` | `1` | 307 |
| `anchor` | 这个点指的是盒子的哪个点：`center` / `north` / `south` / `east` / `west` / 四个角，基线的三种 `base` / `base_west` / `base_east`，中线的三种 `mid` / `mid_west` / `mid_east`。`text`、`math`、`chem`、`latex` 收这十五个；`rect`、`ellipse` 在 `size` 或字确定盒子时收这十五个，`fit` 不收。`circle` 的坐标固定指圆心，不收 `anchor`；圆周上的点写 `anchor("名字","方位")`（§2.4） | `base_west`（形状是 `center`） | 308 |
| `size` | 非负数（`text` `math` `chem` `latex` `row` 与 `tree` 的字号；`text` / `math` / `chem` / `latex` / `row` 的 `0` 不输出，`tree` 的 `0` 不画叶名）；`chart` 的字号须为正数；一个数或非负的 `[宽,高]`（仅 `rect` `ellipse`，盒子的尺寸，`rect(@p, size=[@w,@h])` 那一种写法） | `12`，`chart` 为 `11`；`rect` `ellipse` 无 | 309 |
| `shape` | `box` / `diamond` / `triangle` / `dart` / `trapezium`（仅 `rect`）：这个盒子的边框是哪一条。`box` 是四条边，四个多边形都按射线求方位、方位词落在边上；前三条内接在盒子里，梯形的上下边不同宽、下边伸到盒子外面（`size` 给的是上边），它另有八个边角词；只收 `corner=0` | `box` | 310 |
| `borderrotate` | 度（仅 `shape` 是多边形的 `rect`）：边框自己转一个角，字留在原处，TikZ 的 `shape border rotate`。角在形状自己的框里量、绕中心转，与 `rotate` 叠着走；盒子不变，转出去的边框可以越出盒子。盒子、圆与椭圆不收 | `0` | 311 |
| `fit` | 标志（仅 `rect`、`ellipse` 与 `circle`）：构造函数接收要围住的点和形状，`fit=true` 直接写在图元上 | 不写即不围 | 312 |
| `pad` | 用于 `fit` 时，从包围盒四边向外量，可为负，单位为逻辑像素，不随 `scale` 改变。数字排版的同名键见 §2.5 | `0` | 313 |
| `color` | `text`、`math`、`chem`、`latex`、`row`、`tree`、`chart` 和形状内文字的颜色，不能写 `none` | `text` | 314 |
| `bg` | `bg=true` 取默认底色，`bg="warm"` 指定颜色，`bg="none"` 取消底色（仅 `text` `math` `chem` `latex`）。底色覆盖整个字盒和 `inset`，不能和旋转合用 | 不写即不垫 | 315 |
| `inset` | 数：字到框边的距离，TikZ 的 `inner sep`。写在 `text` `math` `chem` `latex` 上要配 `bg`，默认 `2`；写在形状上就是字到形状边框的距离，默认 `3` | 见左 | 316 |
| `align` | `left` / `center` / `right` / `justify`。形状里的正文和 `latex` 片段按列对齐。`justify` 仅在自动折行处拉开词间空格，末行和显式换行前的行靠左 | 形状内 `center`，片段 `left` | 317 |
| `textwidth` | 正数，单位为逻辑像素。指定形状内正文或 `latex` 片段的列宽。无法拆分的内容超宽时报错并给出所需宽度。形状的内边距另计 | 不写时取最宽一行 | 318 |
| `textheight` / `textdepth` | 数（仅形状里的字，逻辑像素，不小于 0）：字盒的高与深，TikZ 的 `text height` / `text depth`。写下的数换掉量出来的那一份，框按新盒子加 `inset` 长，字坐在盒子的下沿；高换掉整块字的高度，行距不再另加；`min` 给出框的下限，两者取大的 | 无（不写即按排出来的量） | 319 |
| `label` | 在矩形、圆或椭圆的边框旁排字。给出内容或 `[位置,内容]`。位置可以是角度或九个方位名。内容可以是字符串、`text("A")`、`math("x")`、`chem("H2O")` 或 `latex("Area $A$")`，见第 2.5 节「标注选项」 | 默认放在北侧 | 320 |
| `pin` | 用法同 `label`，另从边界向标注画一条细线。位置为 `center` 时引线长度为零 | 默认放在北侧 | 321 |
| `text` / `math` | 字符串。`rect`、`circle`、`ellipse` 的内文，可用于确定形状尺寸（§2.5）。二者只能写一个 | 无 | 322 |
| `split` | 用水平直径把圆分成两半。上半段由圆的 `text` 或 `math` 给出，参数给出下半段的字符串、正文、公式或 LaTeX 片段 | 省略时不分隔 | 323 |
| `font` | 正数（仅形状里的字）：字多大 | `12` | 324 |
| `face` | `sans` / `mono` / `serif`：正文、`latex`、`row`、图表与形状文字用哪一份字；公式内容仍由公式引擎排版 | `sans` | 325 |
| `cut` | `plain` / `bold` / `italic` / `bold-italic`（形状里的 `text`、`row` 的正文段和 `latex`）：字的切面，TikZ 样式里的 `font=\itshape` | `plain` | 326 |
| `min` | 由文字撑开的形状用非负数或 `[宽,高]` 指定尺寸下限。圆取两项中较大的值作为直径下限。不能与精确的 `size`、`r` 或 `fit` 同写。数值轴用一个数指定下限 | 形状无限制，轴取数据下界 | 327 |
| `outersep` | 非负数或 `auto`（`rect` / `ellipse` / `circle`，逻辑像素）：锚点落在边框外面多远，TikZ 的 `outer sep`。画出来的框不动，`fit` 围的盒子与停到边框上的路径跟着动；不随 `scale` 缩；`auto` 取描边线宽的一半，无描边时为零 | `0` | 328 |
| `format` | 数字格式包括 `p` / `sci` / `si` / `bases` / `plain` / `num` / `signed` / `bits` / `score` / `tally`（`text` 与 `math` 的数值标签，与 `decimals` / `fixed` 互斥。图表刻度另见 §2.13） | 无 | 329 |
| `name` | 名字（§2.4）。`point` 给点取名；`tree` 给节点名加前缀（§2.6）；`paths` 给裁切区域取名；`line` / `curve` / `spline` / `bend` / `parabola` / `brace` / `arc` 给路径取名，坐标写 `on_path("名字",t)` 取上面的点；`rect` / `circle` / `ellipse` 给形状取名，坐标写 `anchor("名字","方位")`（§2.4）。名字属于具体语句，不能写进 `style` | 无 | 330 |
| `columns` | 组内按实际范围排版的列数，正整数。每个直接子图形占一格，逐行排列 | 按所给位置绘制 | 331 |
| `min_step` | 组用 `columns` 排版时，相邻原点间距的下限。非负数或 `[横向,纵向]` | 仅按画框与 `gap` 排列 | 332 |
| `ports` | `group`、`usepic` 的局部位置名数组。空数组隐藏全部内部名字，非空时须给组命名，组后用 `"组名.位置名"` 取点或形状 | 普通组沿用外层作用域，排版组公开各格的直接输出 | 333 |
| `spacing` | `group` 或 `usepic` 内 `beside` 省略距离时的默认值。给一个非负数，或按横向、纵向给一对非负数，如 `spacing=[90,30]` | 继承外层，初值 `[60,60]` | 334 |
| `clip` | 名字（仅 `group`）：一个起了名字的形状或路径，组里的东西只显示在它围出的面里；区域形状自己的墨按原语句的样式照常画，`corner` 的圆角也不带过来（区域是那个框） | 无 | 335 |
| `sloped` | 标志（`text`、`group`、`usepic`）：角度取所在路径的切线；切向朝左时先把方向转过来 180°，字从左往右读。与 `rotate` 互斥 | 不写即不转 | 336 |
| `along` | 标志（仅 `text`）：在 `on_path("路径名",t)` 处按字宽逐字取切向，只收单行。与 `sloped`、`upsidedown`、`rotate`、`bg` 互斥 | 不写即整行排 | 337 |
| `upsidedown` | 标志（`text`、`group`、`usepic`，与 `sloped` 同写，TikZ 的 `allow upside down`）：不转那 180°，字顺着路径自己的方向倒过去 | 不写即翻正 | 338 |
| `rotate` | 度（`math`、`chem`、`latex`、`row` 绕各自盒心转；`text`：绕自身盒心转，与 `sloped`、`along` 互斥；`rect` / `ellipse`：形状自己转，绕它写下的那个点，方位词与字一起转；`circle` 不收） | `0` | 339 |
| `style` | 选项值，如 `style=@edge` 或 `style=options(stroke="accent")`。覆盖次序见 §2.4 | 无 | 340 |
| `gap` | `columns` 的行列间隔，非负数或 `[列间隔,行间隔]`。`row` 的段间距，也可给 `[段间距,行间距]`。形状或标注上指定字与边框的距离。树上指定纵向间距，折线和面积系列上指定横坐标差的断开阈值 | 分格间隔 0。段间距 6，行间距按内容算。`label` 为 0，`pin` 为 3ex。树为 40，系列默认不断开 | 341 |
| `phase` | `origin` / `corner`（仅 `grid`）：网格线按步长从语句原点或框的最小角起算 | `origin` | 342 |
| `depth` | `tree` 量根到最远叶的横向距离，`tidy` 量父子框的间隔。树取非负数，计时树取正数（§2.6）。顶层 `group` 指定层内绘制顺序，可为负数（§2.11） | `tree` 必写，`group` 为 `0` | 343 |
| `mode` | 树用 `phylogram` / `cladogram` / `tidy` / `chronogram`，投影用 `ortho` / `perspective` | 树用 `phylogram`，投影用 `ortho` | 344 |
| `view` | `project` 的三轴转角 | `[0,0,0]` | 345 |
| `distance` / `near` | 透视的相机距离与近平面距离 | 按场景纵深算 | 346 |
| `cull` | 只保留投影后逆时针的面 | 关 | 347 |
| `point` / `line` / `face` / `text` | 投影图元的选项组，每个顶点写一个 `p([@x,@y,@z])` | 无 | 348 |
| `matrix` | 同一列的段靠左对齐（仅 `row`） | 关 | 349 |
| `collapse` | 折叠具名内部节点（仅 `tree`） | 无 | 350 |
| `branch` | 按节点名指定入枝样式（仅矩形树） | 沿用树的笔 | 351 |
| `support` | 树的内部标签字号，非负数，`0` 隐藏。矩形树也可给 `[字号,比例]`，比例指定沿入枝的位置，范围 `0..=1`。省略时从父节点向右留空 | `tidy` 沿用 `size`，其余为 `0` | 352 |
| `inline` | 标志。把独立的 `math`、`chem` 或只有一个 `\ce`、`\cesplit` 命令的 `latex` 改为行内样式 | 行间样式 | 353 |
| `at` | 坐标。指定组或图块实例的原点、正多边形的中心、圆弧或扇区的圆心，也可更新带位置的图元 | 组与正多边形默认为原点 | 354 |
| `scale` | 组和图块的缩放倍数，绝对值至少 0.000001 | `1` | 355 |
| `floating` | 标志。组内图元不扩大外层的自动边界 | 关 | 356 |
| `step` | 网格步长、沿路径重复放置的距离、路径装饰的周期长度或图表主刻度间隔 | 见 §2.2、§2.4、§2.13 | 357 |
| `stop` | 沿路径放置或装饰区段的结束比例 | `1` | 358 |
| `bbox` | `page` 的画框。两个角组成数组，如 `bbox=[[0,0],[120,80]]`，也可以用点名或坐标表达式 | 按图元测量 | 359 |
| `left` / `right` | `page` 的左右边界横坐标，如 `left=10` 和 `right=110` | 保留原边界 | 360 |
| `close` | 标志。把 `line` 或 `spline` 的末点连回首点 | 关 | 361 |
| `dot` | 标志。在命名点上画圆点 | 关 | 362 |
| `via` | `spline` 的插值方法。可选 `hobby`、`arc`、`circle`、`bezier` | 局部插值 | 363 |
| `r` | 圆、圆弧、投影点与正多边形的半径。扇区写外半径或 `[内半径,外半径]`。正多边形给出两个半径时画星形 | 依图元而定 | 364 |
| `merge` | 标志。拼接 `paths` 的开放子路径 | 关 | 365 |
| `sides` | 正多边形边数，3 到 1000000 的整数 | 无 | 366 |
| `affine` / `viewport` | `paths` 的六项仿射变换或八项矩形映射，二选一 | 原坐标 | 367 |
| `plane` | `paths` 所在的三维平面 | 不投影 | 368 |
| `offset` | 数值。沿路径法向移动文字、带 `sloped` 的组或图块，或沿平面法向移动 `paths` | 不移动 | 369 |
| `anchors` | `paths` 的名字与局部点对，如 `[["A",[0,0]]]` | 无 | 370 |
| `absolute` | 标志。标注位置按画面方向计算 | 跟随形状 | 371 |
| `outline` | 标志。给标注加框 | 关 | 372 |
| `pinedge` | 引线的选项组 | 见 §2.5 | 373 |
| `snake` | 波浪引线，参数为开头直段的非负长度 | `snake=true` 从起点开始起波 | 374 |
| `shorten` | 引线从形状一端缩短的距离 | `0` | 375 |
| `square` / `coil` | 装饰选项组里的方波或弹簧标志 | 无 | 376 |
| `amplitude` | 括号用非零数指定尖高，正数朝左，负数朝右。路径装饰用正数或正数数组指定振幅 | 括号取 10，装饰必填 | 377 |
| `segments` | 路径装饰的完整周期数，与 `step` 二选一 | 见下文「按弧长重复图案」 | 378 |
| `start` / `rest` | 装饰的起始比例与剩余区段的画法 | `0`、`line` | 379 |
| `fixed` / `decimals` | 数字标签保留或裁去尾零的小数位数。刻度只用 `decimals` | 见 §2.5、§2.13 | 380 |
| `prefix` / `suffix` | 刻度标签前后的文字。数字标签也收 `prefix` | 空文本 | 381 |
| `p` | 投影对象的三维位置，如 `p=[10,20,0]`。用 `p([x,y,z])` 按次序追加顶点 | 必填 | 382 |
| `x_axis` / `y_axis` | 图表的横轴或纵轴选项组 | 自动范围 | 383 |
| `max` | 数值轴上限。下限用 `min` | 数据上界 | 384 |
| `window` | 数值轴显示的区间 `[下界,上界]`，以原始单位给出 | 显示完整范围 | 385 |
| `axes_only` | 标志。只画两根有明确上下限的数值轴 | 关 | 386 |
| `title` / `inner` | 单根轴的题名 / 省去该轴的题名与刻度文字 | 无题名、显示刻度文字 | 387 |
| `ticks` | 数值轴的刻度选项组或指定主刻度的数组 | 自动 | 388 |
| `grid_style` | 图表的网格线选项组，接受 `stroke` 和 `width` | `"border"`、`0.7` | 389 |
| `about` / `minor` | 期望的主刻度间隔数与每段的小刻度数 | `5`、`0` | 390 |
| `logarithmic` / `grid` | 数值轴取对数或在主刻度画网格的标志。分类轴也收 `grid` | 关 | 391 |
| `categorical` / `autorotate` | 分类标志或有序类别数组 / 分类横轴标签自动旋转 | 关 | 392 |
| `dodge` | 分类轴上的组名数组，或柱、点、折线系列要选的组名 | 柱按系列排，点和折线在类别中心 | 393 |
| `labels` | 分类柱、散点或折线的逐行文字数组或字段名 | 无 | 394 |
| `line` / `area` / `scatter` / `bar` / `histogram` / `tile` | 图表系列选项组，按调用顺序绘制 | 除 `axes_only=true` 外至少一个系列 | 395 |
| `stacked` | 标志。堆叠分类柱或同界直方图 | 分类柱并排，直方图重叠 | 396 |
| `data` | 系列引用的表 | 无 | 397 |
| `x` / `y` / `upper` | 横坐标、纵坐标、直方图或矩形的右端点的列名或数组 | 见 §2.13 | 398 |
| `low` / `high` | 两列绝对端点，写列名或数组。面积与矩形用它们替代 `y`，散点用它们标明读数的区间 | 面积用 `y` 与零，散点无区间，矩形必填 | 399 |
| `magnitude` | 散点的非负面积读数列，配合 `r` 与 `max` | 固定大小 | 400 |
| `raster` | [数值散点的位图倍率](spec/chart.md#只把散点画成位图)，每逻辑像素采样的像素数，取正整数 | 未指定导出倍率时保留矢量标记 | 401 |
| `tone` / `domain` / `palette` | 圆点或矩形的颜色读数列、两端数值或各色所在的数值、颜色数组 | 无，三项同给 | 402 |
| `error` / `legend` | 系列的误差列或数组、图例文字 | 无 | 403 |
| `interpolate` | 图表折线与面积边界的插值方式，取 `"linear"`、`"step-after"`、`"step-before"`、`"step-mid"` 或 `"monotone"` | `"linear"` | 404 |
| `legend_key` | 折线、面积或散点的复合图例键 `[映射名,数据键]`，两项都是文本 | 各系列独立 | 405 |

`arrow=tip("Stealth", length=8, fill="none")` 在终点画空心箭头，见[箭头规格](spec/arrows.md)。

# 图形函数的合并与迁移

从 `0bbb625` 的 223 个函数名开始，按作图任务合并。已有函数能表达同一种取值时，沿用它的名字。
两个量有固定次序时，按几何次序传一对数。文字与公式有自己的样式时，先构造内容再交给图形。
合并后旧函数名报错。完整用法见[函数索引](../FUNCTIONS.md)。

## 用现有选项或默认值

- `mono()` 改成 `face("mono")`。正文、混排和形状里的字用同一组字体名。
- 单独排版的 `math` 默认用行间样式，删去 `display()`。行内样式保留 `inline()`。
- 圆弧和环形扇区的 `center(@p)` 改成 `at(@p)`。构造时可直接写 `arc(@p)` 或 `wedge(@p)`。
  从关联数组读取圆心时，字段也改为 `at`。
- `hobby()` 改成 `via("hobby")`。Hobby 插值仍可闭合，另外三种三点构造只接受开放路径。
- 括号的 `amp(8)` 改成 `amplitude(8)`，`amp(8) | mirror()` 改成 `amplitude(-8)`。
  只写了 `mirror()` 时用 `amplitude(-10)`。端点次序保持不变，沿路径量的位置也保持不变。
- `shadow() | shadowscale(1.3)` 合成 `shadow(1.3)`。省略倍数的 `shadow()` 仍取 1.1。

```hxs
draw brace([0,0],[100,0]) | amplitude(-8) | aspect(0.35);
draw text([35,-22],"0123") | face("mono");
```

## 有顺序的两个数

同一个选项重复出现时，最后一个值替换整对数。旧图稿若把两个数分在样式和图元上，
改写时先算出最终两个数。要沿用其中一项，可用 `as` 绑定该数或从数组里取出。

- 弯边的 `out(a) | in(b)` 改成 `angle([a,b])`，先起点，后终点。只写 `out(a)` 时用
  `angle(a)`，终点角仍为 180° 减起点角。只写 `in(b)` 时用 `angle([30,b])`。
- `outloose(x) | inloose(y)` 改成 `looseness([x,y])`。原先只写一端时，
  另一端用原来的 `looseness`，省略时为 1。
- 圆弧和扇区的 `from(a) | to(b)` 改成 `angle([a,b])`，先起角，后终角。两项都以度为单位。
- 扇区的 `inner(6) | outer(20)` 和星形的 `inner(6) | r(20)` 都改成 `r([6,20])`。
  只写 `r(20)` 时，扇区内半径为零，正多边形只有一圈顶点。
- `minw(64) | minh(24)` 改成 `minimum([64,24])`。只限宽度写 `minimum([64,0])`。
  原来还写了 `minimum(30)` 时，两个方向各取较大值，结果是 `minimum([64,30])`。

```hxs
draw rect([0,0]) | text("A") | minimum([64,24]) | name("a");
draw wedge([128,0]) | r([6,20]) | angle([-90,90]) | fill("warm");
draw bend("a",[128,0]) | angle([45,-135]) | looseness([1.5,1]) | arrow("end");
```

## 混排的内容

`span("A")` 改成 `text("A")`，`formula("x")` 改成 `math("x")`。
单参数形式返回选项组，分别等于 `options() | text("A")` 和 `options() | math("x")`。
单独绘制时给出位置，如 `draw math([0,0],"x");`。

`row` 数组中单独一项 `"\n"` 代替 `newline()`。不带样式的正文可直接给字符串。
从宿主传入段数组时，也用上述选项组或字符串。

```hxs
math("x^2") | color("warm") as @term;
draw row([0,60],["平方",@term,"\n",text("根") | cut("bold"),math("x")]) | matrix();
```

## 标注和分隔圆

`label` 和 `pin` 接收字符串、`text` 或 `math` 构造的内容。指定位置时，把位置与内容排成一对。

- `labelmath("v")` 改成 `label(math("v"))`。
- `pinmath(["east","x_1"])` 改成 `pin(["east",math("x_1")])`。
- `label(options() | position(45) | text("A") | color("warm"))` 改成
  `label([45,text("A") | color("warm")])`。省略位置时，标注放在北侧。

`split_node` 直接接收圆的下半段。`split_node() | lower_text("B")` 改成 `split_node("B")`，
`lowermath("x")` 用 `split_node(math("x"))`。原先的 `lowerfont`、`lowerface`、
`lowercut`、`lowercolor` 分别改用这一段自己的 `size`、`face`、`cut`、`color`。
未写的属性从上半段继承。外部记录中去掉 `lower` 等字段，原来的 `["split",true],["lower","B"]` 改成 `["split","B"]`。

```hxs
math("x_1") | color("warm") as @term;
draw circle([0,0]) | text("A") | split_node(@term);
draw circle([72,0],12) | label(["east",@term]) | pin([135,"B"]);
```

## 沿路径放置

- 路径上的文字、带 `sloped` 的组或图块用 `offset(8)` 代替 `above(8)`，用 `offset(-8)`
  代替 `below(8)`。参数为单个数时沿法向移动，传 `[dx,dy]` 时仍按横纵坐标平移。
  `beside` 和 `take_side` 中的方向词 `"above"`、`"below"` 保持原义。
- 抛物线的 `bendpos(t)` 改成 `aspect(t)`。与括号一样，`0` 表示起点，`1` 表示终点。
- 路径装饰中的 `segment_length(20)` 改成 `step(20)`。外部记录的字段 `segment-length` 相应改为 `step`。
- 引线的 `snake() | prelength(8)` 合成 `snake(8)`。整条引线都起波时写 `snake()`。

```hxs
draw parabola([0,0],[100,0]) | aspect(0.4) | height(25) | name("s");
draw on_path("s",0.5) | text("A") | sloped() | offset(-12);
draw circle([100,0],4) | gap(40)
    | pin(["east",text("B") | pinedge(options() | snake(8))]);
```

## 图案和渐变

- `pattern("dots") | patterncolor("warm")` 写成 `pattern("dots","warm")`。
- `shadeangle(90)` 写成 `shading("axis",90)`。已有 `shading("axis")` 时，直接加上角度。
- `fading("east") | fadingangle(30)` 写成 `fading("east",30)`。

第二个参数和第一个参数一起保存、一起替换。原来在样式里选图案、在图元上换颜色时，
可以把图案名绑定为 `@tile`，图元上写 `pattern(@tile,"warm")`。

```hxs
draw rect([0,0],[60,30]) | pattern("dots","warm");
draw rect([70,0],[130,30]) | fill(["warm","accent"])
    | shading("axis",90) | fading("east",30);
```

## 描边与入枝标签

- `dash([6,3]) | dashphase(2)` 写成 `dash([6,3],2)`。线型名也可以带相位，如 `dash("dashed",2)`。
  没有虚线时删掉原来的 `dashphase`。实线 `dash("solid")` 不接受相位。
- `miterlimit(2)` 写成 `line_join("miter",2)`。上限至少为 1。
- `double("track") | core(4)` 写成 `double("track",4)`。要固定两条描边的中心间距时，
  仍用 `double("track") | centers(6)`，由编译器根据线宽计算芯宽。
- `support(12) | supportpos(0.5)` 写成 `support(12,0.5)`。原先在样式里指定字号时，
  把字号和入枝位置写在同一次调用里。

```hxs
draw line([0,0],[60,0]) | dash([6,3],2);
draw line([0,15],[60,15]) | width(2) | double("track",4);
draw tree([100,40],"((A,B)X,C);") | depth(80) | support(12,0.5);
```

## 混排和标注的间距

- `gap(16) | rowsep(8)` 合成 `gap(16,8)`，先段间距，后行间距。原来只有 `rowsep(8)` 时，
  段间距写原来的默认值 6。
- 只用一种标注时，`labeldistance(6)` 和 `pindistance(6)` 都改成 `gap(6)`。
  两种标注共用一个形状时，形状上的 `gap` 对两种都生效。只想移动其中一条时，
  在该条标注的 `text` 或 `math` 后写 `gap`，另一条仍取默认值。

```hxs
draw circle([0,0],16)
    | label(["south","A"])
    | pin(["east",math("x") | gap(24)]);
draw row([80,15],["A","1","\n","B","2"]) | matrix() | gap(16,8);
```

## 保留单独写法的情形

- `centers(6)` 依赖实际描边宽度。`width("thin")` 和从样式继承的线宽要等排版时才确定。
- `near(5)` 只指定投影的近平面，省略 `distance` 时相机距离仍由几何范围决定。
- `fixed(2)` 保留末尾的零，`decimals(2)` 可以省略末尾的零。`3.5` 分别印成 `3.50` 和 `3.5`。
- `clamp` 在下界大于上界时报错，`zip_strict` 在各数组长度不同时报错。改成普通的取极值或配对会丢掉这些检查。

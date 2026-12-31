# HelixLang 语言规范

[在线查看图例](https://wang-q.github.io/helixlang/#search?topic=规范分册) · [总规范](HELIXLANG.md) · [按功能查函数](FUNCTIONS.md) · [图形选项与默认值](HELIXLANG.md#23-键) · [核验用例](cases.md) · [如何判定一致](#如何判定一致)

一份 `.hxs` 文件可以返回一个值、绘制图形，或同时做这两件事。
下例在三个位置各画一个圆，并返回位置的个数。

```hxs
[10,30,50] as @xs;
draw @xs
    | map(x => circle([@x,8],4, fill="accent"))
    | group();
count(@xs)
```

第一行把三个横坐标绑定给 `@xs`。`map` 依次构造三个半径为 4 的圆，`group` 把它们组成一个图元值。
`draw` 在纵坐标 8 处画出这三个圆。最后一行返回整数 3。给它加上分号，图形不变，程序没有返回值。

## 规范目录

分册把绘图规则和可运行的图例放在一起。按图形种类查画法见[图形与画法](https://github.com/wang-q/helixlang/blob/main/docs/charts/README.md)，
从原始记录制表和读图见[数据分析案例](https://github.com/wang-q/helixlang/blob/main/docs/topics/README.md)，按步骤完成整幅图见[教程](https://github.com/wang-q/helixlang/blob/main/docs/tutorials/README.md)。

### 程序与输入

- [程序与求值](programs.md)规定[文件文法](programs.md#文件与表达式)、[绑定与闭包](programs.md#绑定与闭包)、[混合程序的作用域](programs.md#混合程序的作用域)、[重新绑定与解构](programs.md#重新绑定与解构)、[绘图参数](programs.md#绘图参数)和[空循环的检查](programs.md#空循环也要读完块体)。
- [数组和数据表](data.md)说明[数组如何生成图形](data.md#一个数组画几次)、[如何传入点列](data.md#点数组与路径)、[读表时的类型](data.md#从表格读入的类型)、[逐行作图](data.md#用覆盖度图核对点数组)和[多列等长检查](data.md#多列等长检查)。给定一行数据时用[当前行](programs.md#输入与宿主)。
- [条件与数值](data.md#条件与数值)规定[绘图精度](data.md#转成绘图数值)、[角度换算](data.md#角度和弧度)和[按条件选色](data.md#按条件选色)。
- [指令与构造函数](HELIXLANG.md#22-语句)列出支持的图形和四条指令。按数组执行语句块的次数上限见 [each](HELIXLANG.md#2102-用-each-展开语句块)。

### 从表达式到图形

- [坐标与路径步进](coordinates.md)规定点和位移的表示、[取点的时机](coordinates.md#何时能求出两个数)、[形状间距](coordinates.md#从边界量起的距离)、[局部锚点](coordinates.md#路径锚点与局部坐标)以及[路径端点和切向](coordinates.md#位置与使用方式)。图例比较[按比例和距离取点](coordinates.md#按距离取点)、[旋转组中的拐点](coordinates.md#旋转组中的拐点)和[标注的两种移动方向](coordinates.md#沿法向和沿纵轴移动)。
- [图元与命名参数](graphics.md)规定[实参次序和选项覆盖](graphics.md#位置选项与次序)、[文字定位](graphics.md#文字的位置与正文)与[追加标注](graphics.md#共用标注样式)。输入记录的字段见[图元记录](HELIXLANG.md#图元记录与外部输入)。
- [样式、组与纸张](groups.md)规定[样式的优先级](groups.md#样式提供默认选项)、[图块放置](groups.md#沿路径放置)、[裁切与间距](groups.md#组的范围与纸张设置)和[纸张边界](groups.md#纸张设置)。

### 布局与绘制

- [路径、交点与区域](paths.md)规定[相对坐标的基准](paths.md#参考点和端点)、[曲线插值](paths.md#曲线)、[笔画接续](paths.md#接续上一笔)、[求交](paths.md#求交与选点)、[复合路径](paths.md#复合路径)与[区域布尔](paths.md#区域布尔)。图例见[圆弧与扇区](paths.md#圆弧与扇区)、[网格](paths.md#网格的起点与步长)、[沿弧长重复图案](paths.md#沿弧长重复图案)和 [SVG 路径数据](paths.md#svg-路径数据)。
- [箭头与路径记号](arrows.md)用图例对照[箭头形状](arrows.md#形状与简写)、[尺寸](arrows.md#尺寸计算)、[叠放与停靠](arrows.md#叠放与停靠)和[曲线上的方向](arrows.md#曲线上的方向)，并规定[记号的裁短位置](arrows.md#裁到记号内侧)。
- [节点、形状与锚点](nodes.md)规定[按点列定框](nodes.md#用点和形状定框)、[基线与方位锚点](nodes.md#锚点)和[边框旋转](nodes.md#边框与旋转)。图例见[按文字定框](nodes.md#按文字定框)、[标注与引线](nodes.md#标注与引线)和[复用图元](nodes.md#复用图元)。图形名的引用次序见[作用域与命名](HELIXLANG.md#24-作用域与命名)。
- [描边、合成与画框](painting.md)规定[默认用色](painting.md#默认描边和填充)、[线型与双线](painting.md#线型与双线)、[填充与图案](painting.md#填充与图案)、[当前画框](painting.md#读取当前画框)、[组的不透明度](painting.md#透明组合成)和[图层内的次序](painting.md#图层内的次序)。图例见[描边](paths.md#描边)、[填充](paths.md#填充)与[裁切](paths.md#裁切与画框)。
- [文字、公式与标注](text.md)规定[基线对齐](text.md#字盒与基线)、[化学式](text.md#化学式与反应方程式)、[混排](text.md#正文与公式混排)、[LaTeX 片段](text.md#latex-片段)、[按文字定框](text.md#按文字确定形状尺寸)和[引线](text.md#标注与引线)。图例比较[框内换行](nodes.md#框里的字)和[沿路径排字](nodes.md#沿路径放置文字)。写数字用[数字格式](HELIXLANG.md#数字格式)。
- [三维投影与坐标平面](projection.md)规定[视角](projection.md#对象与视角)、[投影与裁剪](projection.md#透视与近平面)、[相交面的次序](projection.md#相交面的绘制次序)和[路径锚点的映射](projection.md#坐标平面与路径锚点)。图中可核对[立方体的可见面](projection.md#透视下的立方体)与[交线两侧的遮挡](projection.md#相交面与坐标轴)。
- [树与节点位置](tree.md)规定[叶序与枝长](tree.md#叶序与枝长)、[计时](tree.md#时间轴)、[子树折叠](tree.md#折叠与入枝)、[节点框](tree.md#按节点框排树)和[节点命名](tree.md#按名字引用节点)。图例见[分类树与注释列](tree.md#按属名对齐)和[句法树](tree.md#句法树的节点框)。
- [数据图表](chart.md)规定[表与列](chart.md#表与列)、[坐标轴](chart.md#范围与刻度)、[误差带与分段](chart.md#折线与误差带)、[面积与区间带](chart.md#面积与区间带)、[柱形堆叠](chart.md#分类轴与柱形)、[横向条形](chart.md#分类纵轴与条形)、[直方图区间](chart.md#直方图)和[复合图例](chart.md#复合图例)。图例比较[不同表共用位置尺度](chart.md#不同表共用位置尺度)、[实测值与误差带](chart.md#对数轴与误差带)、[对数轴上的均值](chart.md#均值的计算顺序)、[并排的柱形](chart.md#同一时刻的两次读数)和[用面积表示频数](chart.md#用面积表示频数)。

### 编译结果与写出

- [中间表示与路径几何](ir.md)规定[图元和画框](ir.md#绘制次序和画框)、[名字与绑定](ir.md#名字与绑定)、[公式部件](ir.md#文字和公式)和[弧长与切向](ir.md#弧长和切向)。
- [渲染与矢量输出](rendering.md)规定[填充与描边](rendering.md#填充与描边)、[基线换算](rendering.md#基线换算)、[SVG 坐标](rendering.md#svg-坐标)、[PDF 写出](rendering.md#pdf-写出)和[源码位置](rendering.md#源码位置)。
- [返回值与图形输出](output.md)规定[标准输出与文件](output.md#标准输出与文件)、[画框与单位](output.md#画框与单位)、[字体与缺字](output.md#字体与缺字)、[页面与局部位图](output.md#页面与局部位图)和[终端预览](output.md#终端预览)。

### 诊断与核验

- [错误与诊断](diagnostics.md)规定[原文行列](diagnostics.md#原文行列)、[检查顺序](diagnostics.md#检查顺序)、[循环中的位置](diagnostics.md#绘图语句与循环)和[系列中的位置](diagnostics.md#图表系列)。[命令行](output.md#命令行-hxs)列出输入与输出选项，批处理失败的规则见[多个输入与失败](output.md#多个输入与失败)。
- [核验用例](cases.md)列出[返回值与图元](cases.md#返回值与图元)、[插入绘图指令](cases.md#插入绘图指令)、[空循环与一次循环](cases.md#循环次数与检查时机)和[单行错误](cases.md#单行错误)的预期结果。

## 适用范围

[总规范](HELIXLANG.md)与本目录各分册共同规定 HelixLang 的行为。总规范列出语法、选项、默认值和限制，分册规定这些写法组合时如何求值和绘制。两处有出入时以总规范为准。
[设计决定与依据](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md)说明算法、参考实现和取舍。[语法结构图](https://github.com/wang-q/helixlang/blob/main/docs/GRAMMAR.md)说明当前编译器如何执行这些规则。
构建、发行和各次测量见[维护目录](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/README.md)。

公用的词法、表达式、值和函数遵循 [HelixExpr 规范](https://github.com/wang-q/helixexpr/tree/v0.2.3/docs/spec)。
绘图环境启用[概率分布与样本统计](programs.md#概率分布与样本统计)。
HelixLang 在此基础上提供绘图函数、命名参数、绘图指令和输入环境。构建所用的公共库见[依赖与发行](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/README.md#依赖与发行)。
比较不同宿主前，先核对各自提供的输入和函数。例如 `hxs --data` 提供整张表，`hxe` 可以逐行提供字段。

## 如何判定一致

固定 UTF-8 原文、输入值、当前行、字体、已注册图块、函数环境、编译目标与资源上限。分别核对以下结果。

1. 完整的公共程序保持原文。按[程序判据](programs.md#完整程序的判据)比较返回值的有无、类型、值、可见绑定和首错位置。
2. 在计算之间插入绘图指令时，核对各处能读到的绑定和求值次序。将同一位置的表达式改为先绑定再传入时，保持作用域与输入相同。
3. 作图成功时，分别核对可见图形、命名位置、路径、文字、画框和绘制次序。调用方请求来源时，再核对[语句位置与循环序号](rendering.md#源码位置)。
4. 失败时核对原因和原文行列。脚本依赖的退出状态和输出文件见[接口与版本](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#接口与版本)。

[规范测试](https://github.com/wang-q/helixlang/blob/main/tests/spec.rs)直接读取核验用例与诊断示例。[文档测试](https://github.com/wang-q/helixlang/blob/main/tests/parse.rs)执行本页和分册中的图稿，[命令行测试](https://github.com/wang-q/helixlang/blob/main/tests/cli.rs)核对写出结果。[插图测试](https://github.com/wang-q/helixlang/blob/main/tests/topics.rs)核对规范、图形指南和数据分析案例的画布尺寸与 SVG 摘要。
[跨宿主联测](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/helixexpr.md#跨宿主联测)核对公共程序的计算结果。

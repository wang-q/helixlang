# 26 写出端读取的图稿

[第 25 篇](25-drawing-ir.md)把图元从整图中分出。写出一页需要按绘制顺序排列的图元、
已经确定的画布范围和正文字体。名称与表达式绑定供宿主查询，分层位置供宿主取出图元切片。
写出端按图元次序绘制，不再按层排序。源码位置和插入的位图由调用方另传。

## 方案和试验

| 方案 | 要核对的边界 |
| --- | --- |
| 在根包内把参数改成绘制视图 | 编译器能限制可读字段，单独构建仍会带入整图和表达式求值 |
| 把整图的绑定改为泛型或可选字段 | 检查原有结构体字面量、默认值和读取绑定的方法是否需要改写 |
| 把共享几何和写出端分别拆包 | 只依赖写出包的程序应能画路径、文字和已排好的公式，依赖树中没有编译包和求值器 |

在副本中试第三种。把借用视图 `Drawing<'a>` 放在 ir，借用图元切片和字体，按值取画布范围。
保留 `Figure` 的字段，用 `Figure::drawing()` 取得视图。若从图元重新量算范围，
显式画框和裁边会丢失。若把几何算法全部移入 ir，数学排版也会编译路径求交和箭头定位。

根包保留接收 `&Figure` 的函数。写出包接收视图，文档逐页取各自的范围和字体。
按终端格子统计数据的接口没有整图输入，单独检查它与终端图稿预览共享哪些计算。

## 验收

1. 检查图元与字体的地址。更改名称、绑定和分层后，比较各格式输出与诊断。
2. 单独构建写出包，检查向量和光栅两种配置的依赖树。几何与数学排版互不依赖。
3. 对照手工图元、编译结果、源码位置、多页 PDF、插图和终端预览，检查原有调用方式。
4. 核对工作区、解包后的测试、依赖检查和 WASM 金样。

## 试拆结果

以 `88dc7d5c` 为基线。在副本中把整图构造函数从边界量算和路径构造中分出，
其余几何运算只需图元和字体。把绑定改成泛型仍会让写出端接触名称和分层位置，
还要给 `Figure::number` 限定值的类型。保留整图，用视图约束写出端可读的字段。

下表列出当时工作区内的直接依赖。语法包后来[改用几何包和绘制包](29-frontend-boundary.md)。每行的包名省去 `helixlang-` 前缀。

| 包 | 直接依赖 | 负责的内容 |
| --- | --- | --- |
| ir | 无 | 图元、字体、画框和绘制视图 |
| geometry | ir | 路径、描边范围、箭头、散点与调色板 |
| math | ir | 公式排版 |
| render | ir、geometry | 读取绘制视图，写出各格式 |
| figure | ir、geometry | 构造整图、分层、形状锚点和绑定 |
| syntax | figure | HXS 语法、表达式与内置库 |
| engine | syntax、figure、math | 编译和布局 |
| 根包 | engine、figure、render | 宿主接口、命令行和直接读取数据的终端图表 |

[绘制视图](../../crates/helixlang-ir/src/drawing.rs)按值传入写出端。
[图元和字体](../../crates/helixlang-figure/tests/drawing.rs)的地址保持不变。
[根包的 PDF 接口](../../src/render/pdf.rs)保留 `PdfPage.figure: &Figure`。
多页写出时按页建立视图数组，附上原来的替代文字和插图引用，额外空间随页数增加。
只画一个位图区块时，调用方已给出范围和图层，光栅化只从整图借用字体。

终端预览把已排好的图元转换成字符。另有一组[终端图表](../../src/render/terminal.rs)直接接收数据流，
按格子累计计数或连接相邻样本。它们没有编译后的图稿，留在根包，与预览共用格子数检查和盲文点位。

## 复核

```console
$ cargo tree --locked -p helixlang-geometry
$ cargo test --locked -p helixlang-render
$ cargo test --locked -p helixlang-render --features png
$ cargo test --locked -p helixlang --test writers drawing::
$ python3 tools/check_features.py
```

几何包的完整依赖树只有 ir 和 ttf-parser。两种写出配置都能绘制[手工构造的公式](../../crates/helixlang-render/tests/drawing.rs)，
公式原文为空。写出包不依赖 figure、HelixExpr、HelixTeX、数学排版和 HXS 编译器。
[跨包对照](../../tests/writers/drawing.rs)检查名称、绑定和分层变化前后的输出，另核对源码位置、
逐页画框、位图插入和终端诊断。SVG 公式序列化的许可和来源说明随写出包分发。

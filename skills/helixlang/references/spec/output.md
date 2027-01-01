# 返回值与图形输出

[规范目录](README.md) · [程序与求值](programs.md#取得结果) · [纸张设置](groups.md#纸张设置) · [命令行选项](#命令行-hxs)

一次执行可以同时得到返回值和图形。返回值由程序末尾的表达式决定，图形的尺寸由[画框](painting.md#自动画框)决定。
写出格式只改变这两个结果的呈现方式。

## 同一份图稿的输出

把下列图稿保存为 `span.hxs`。它画一条从横坐标 0 到 48 的直线，并返回直线的长度。

```hxs
page options(bbox=[[-12,6],[60.25,42.5]]);
48 as @span;
draw line([0,24],[@span,24], stroke="accent");
@span
```

运行 `hxs span.hxs` 得到 `span.svg`，标准输出为 `48` 和一个换行。文件名、尺寸与图元数的摘要写到标准错误。
画框左下角是 `[-12,6]`，右上角是 `[60.25,42.5]`，宽 72.25、高 36.5。摘要显示取整后的逻辑尺寸，文件按原尺寸生成。

| 运行命令 | 可以核对的结果 |
| --- | --- |
| `hxs span.hxs -s` | 标准输出是 SVG，`viewBox="-12 -42.5 72.25 36.5"` |
| `hxs span.hxs -s -H` | 标准输出是含同一幅 SVG 的 HTML 页面 |
| `hxs span.hxs -o span.png` | 图片宽 145 像素、高 73 像素 |
| `hxs span.hxs -o span.pdf` | 页面约宽 34.134 点、高 17.244 点 |
| `hxs span.hxs --terminal --ascii --cols 12 --rows 3` | 中间一行有八个 `-`，左右各留两格 |

### 纯计算与空画框

把下面两行保存为 `sum.hxs`。

```hxs
[10,20,30] as @radii;
sum(@radii)
```

运行 `hxs sum.hxs` 只输出 `60` 和一个换行。末尾加分号后没有返回值，也没有图形文件。
运行 `hxs span.hxs sum.hxs` 时，标准输出依次为 `48`、`60`，各占一行。只有 `span.hxs` 产生图形摘要。

显式指定文件、目录、图形格式、SVG 字体选项或图形标准输出时，即使程序只计算也要尝试写图。
`sum.hxs` 的画框宽高都是零。`-o sum.svg` 生成 1 × 1 的空 SVG，HTML 内的 SVG 也取这个尺寸。
PDF、PNG 和终端要求画框宽高都是正数，写出失败时也不打印该输入的返回值。
在程序开头加 `page options(bbox=[[0,0],[24,12]]);` 可指定一个宽 24、高 12 的空页面。

## 命令行 `hxs`

运行 `hxs main.hxs` 时，[标准库](programs.md#静态导入)从程序内读取，项目文件以入口文件实际所在的目录为项目根。
符号链接解析后仍须在根内。导入失败不写图。输出文件与入口、已读取的库、表格或字体指向同一个文件时报错。

`hxs` 接受一份或多份图稿。每个输入分别求值，按需要写出一个文件。
返回值、图形摘要和错误的去向见[标准输出与文件](#标准输出与文件)。
同一图稿在不同格式下的尺寸见[输出示例](#同一份图稿的输出)。

```console
$ hxs figures/tree.hxs -o out/tree.html
$ hxs figures/tree.hxs -s --svg-embed > out/tree.svg
$ hxs figures/tree.hxs figures/cube.hxs --pdf -o out
$ hxs figures/coverage.hxs --data figures/coverage.tsv -o out/coverage.svg
```

### 输入与输出目标

| 选项 | 用途 |
| --- | --- |
| `--work-limit N` | 指定每份[求值额度](#求值工作量)，单位为表达式工作量 |
| `--profile` | 将[求值工作量](#求值工作量)写到标准错误 |
| `--columns 路径` | 读入[散点或面积系列的数值表](HELIXLANG.md#294-从-tsv-读表)，文件主名绑定为文本 |
| `--data 路径` | 读入一份 TSV。可重复，按[文件主名](HELIXLANG.md#294-从-tsv-读表)绑定整张表 |
| `--font 路径`、`--bold-font 路径`、`--italic-font 路径` | 指定正体、粗体、斜体的字体文件 |
| `-o 路径`、`--out 路径` | 指定输出文件或目录 |
| `-s`、`--stdout` | 将 SVG 或 HTML 写到标准输出，只收一个输入 |
| `--terminal` | 将纯文本预览写到标准输出，只收一个输入 |

`-o`、`-s` 和 `--terminal` 互斥。`-o` 后的路径以 `.svg`、`.html`、`.pdf`、`.png`、`.txt` 或 `.ansi` 结尾时，
按扩展名选文件格式，忽略大小写。其他路径按目录处理。[多个输入](#多个输入与失败)共用输出目录时，路径不得重合。
省略 `-o` 时在输入文件所在目录写图。纯计算文件的例外见[纯计算与空画框](#纯计算与空画框)。

### 求值工作量

原生命令行默认每份 1000 万单位，WASM 默认每份 100 万单位。`hxs main.hxs --work-limit 50000000` 让每份额度增至 5000 万。参数是当前平台 `usize` 范围内的非负整数。零表示第一笔正数扣费即失败。多个输入文件分别计量，前一个文件的余额不带到下一个文件。

分段导出中间函数另有同样大小的额度，两项不能互借。提高额度允许生成更大的数组和字符串。表达式深度、导入缓存、统计计算量和图元限制仍分别检查。工作量与内存的关系见[区间裁剪](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/large-data-graphics.md#区间裁剪)。

[随机抽样](programs.md#概率分布与样本统计)在分配数组前扣除整组的工作量。
例如 `dist:normal_sample(1000,42)` 的抽样部分按每项 65 单位计，外层调用和参数求值另计。
即使用 `first` 只看第一项，仍按整组计量。其他分布和统计检验见[公共计量规则](https://github.com/wang-q/helixexpr/blob/v0.2.3/docs/spec/diagnostics.md#分布与统计的工作量)。

`hxs main.hxs --profile` 为每份进入编译的输入单独列出表达式扣费。报告写到标准错误。原有返回值、图形输出、错误位置和退出状态保持不变。求值中途失败时，先列出已扣的工作量，再显示原诊断。文件、字体或表格读取失败时尚未进入求值。

例如把下面两行保存为 `main.hxs`。

```text
draw circle([0,0],len(range(0,600000))/600000);
draw circle([1,1],len(range(0,600000))/600000);
```

在 HelixExpr 0.2.2 下，报告开头为

```text
Expression work for main.hxs: budgets=2 charged=1200074 unattributed=0
  main.hxs:1:19  visits=1 exclusive=600004 inclusive=600004
  main.hxs:2:19  visits=1 exclusive=600004 inclusive=600004
```

用 `hxs main.hxs --work-limit 1000000 --profile` 复跑，两个圆仍能画出。两次绘图参数求值各有一份额度，所以累计扣费可以超过 100 万。若在开头加上 `import("plot.hxs") as @plot;`，库初始化和两次绘图共用一份额度，第二个圆会超限。
报告用 `std:plot.hxs`、`std:data/rows.hxs` 等名字标出内置库，项目文件使用项目内的路径。

| 字段 | 含义 |
| --- | --- |
| `budgets` | 本次使用的独立求值额度份数 |
| `charged` | 所有额度实际扣除的工作量，超限时未能扣除的那笔申请不计 |
| `unattributed` | 未归入已知源码位置的扣费，包括装入外部输入等开销 |
| `visits` | 进入该位置的次数，包括求值失败的尝试 |
| `exclusive` | 该位置自身的扣费，报告按此项从大到小排列 |
| `inclusive` | 包含嵌套表达式的扣费，同一笔工作可出现在多层中 |

行列从 1 开始，列按字符计。同一文件同一行列的多次执行合并为一行。所有 `exclusive` 之和加上 `unattributed` 等于 `charged`。常量折叠和合并执行的工作归入实际执行的位置。报告不打印输入行或绑定值。分段导出中间函数的独立额度、数值表引用行数、进程内存和渲染时间不计入这些字段。

### 格式与选项

未指定文件格式时默认写 SVG。格式选项互斥，须与文件后缀一致，例如 `-H -o tree.pdf` 会报错。
`--stdout` 可以配合 `-H`，不能写 PDF 或 PNG。

| 选项 | 用途 |
| --- | --- |
| `-H`、`--html` | 把 SVG 放入 HTML 页面 |
| `--show-bounds` | 在 SVG 或 HTML 上叠加[页面和图元的范围](#检查画框)，检查命名位置 |
| `--pdf` | 直接写 PDF |
| `--png` | 直接写透明背景的 PNG |
| `--svg-embed`、`--svg-subset`、`--svg-outline` | 分别为完整嵌入字体、嵌入子集、文字转路径。三者互斥，只用于 SVG 或 HTML |
| `--svg-alt` | 为独立或内嵌的 SVG 指定[整图替代文字](#整图替代文字) |
| `--pdf-title`、`--pdf-author`、`--pdf-subject` | 设置 PDF 的标题、作者、主题，均取文本 |
| `--pdf-alt` | 为整页 PDF 指定非空的替代文字 |
| `--scale` | PNG 的正整数倍率，默认 2 |
| `--raster-scatter N` | SVG、HTML、PDF 中[散点层的导出倍率](#散点层的导出倍率) |
| `--cols`、`--rows` | 终端列数与行数，取正整数或比例 |
| `--ascii` | 终端预览使用 ASCII 字符，标签也须为 ASCII |

字体选择与各格式的缺字处理见[字体与缺字](#字体与缺字)。终端选项只配合 `--terminal`、`.txt` 或 `.ansi`，
尺寸的基准值、比例与取整方式见[终端预览](#终端预览)。

## 标准输出与文件

- 默认按输入次序显示每个成功输入的返回值。只要有一个值要显示，全批的图形摘要都写到标准错误。
  整批没有返回值时，图形摘要写到标准输出。没有绘图指令的纯计算程序默认不写文件。
- `-s` 或 `--stdout` 只将 SVG 或 HTML 写到标准输出。`--terminal` 只写终端预览。
  这两种输出都要求单个输入。结果表达式仍要求值，求值错误仍会中止该输入。
- 显示返回值时，文本保留原内容，空文本写一个换行。空值显示为 `null`，数组如 `[10,20,30]`，函数为 `<lambda>`。
  单次显示限 1,000,000 个 UTF-8 字节。超限报 `Limit`，该输入的值和图形都不写出。
  Rust 调用方用 `Execution::result` 取得原值，调用 `result_text()` 时才需要显示文本。
- 写文件时，默认替换输入名的最后一个扩展名。[输出目标](#输入与输出目标)缺少的父目录会自动建立。`hxs sample.v1.hxs --png -o out` 对应 `out/sample.v1.png`。

### 多个输入与失败

多个输入共用 `-o` 时必须给目录。读入图稿前检查各自的目标路径。若多个输入会写入同一位置，整批失败，不写文件。
检查会沿符号链接解析路径，先跟随链接再处理 `..`，也检查链接指向的尚未创建的文件。

预检通过后逐个处理输入。每个输入先读取图稿和字体，再检查[数据表名](data.md#从表格读入的类型)是否重复，随后读取数据、求值并写出。
某个输入读取、编译或写出失败时，不显示它的返回值和图形摘要，继续处理其他输入。任一输入失败，命令以非零状态退出。
[编译诊断](diagnostics.md)给出输入名和原文行列。表格解析失败给出数据文件和出错位置，读写文件失败给出相关路径。

## 画框与单位

设画框的横坐标范围为 `[x₀,x₁]`，纵坐标范围为 `[y₀,y₁]`，宽高分别为 `w` 和 `h`。
写出端使用排版后的画框和图元次序。手工构造 `Figure` 时，调用方须保证[中间表示](ir.md)有效。

- SVG 把纵坐标取负，以 `[x₀,−y₁]` 为左上角。`viewBox` 的宽高分别取 `max(w,1)` 和 `max(h,1)`。
  普通 SVG 的 `width`、`height` 使用这两个数。HTML 把 SVG 放在以调色板 `bg` 为底色的页面上，图内不增加背景图元。
- PDF 的原点在页面左下角，纵坐标向上。画框左下角移到原点，页面尺寸为 `w × s` 点和 `h × s` 点，
  其中 `s = 72 / (2.54 × 60)`。这是 PDF 的点，与[图稿中换算的 TeX 点](HELIXLANG.md#21-总体形状)不同。
- PNG 在透明画布上绘制。宽高各乘正整数倍率后分别向上取整。默认倍率 2，
  因此 `span.hxs` 的宽度取 `ceil(72.25 × 2) = 145`。像素总数最多 67,108,864，图案单元的边长最多 8,192 像素。
- 终端将画框等比缩放并居中放入所给的行列。点阵每格宽 2 点、高 4 点，第一行对应图的上方。

### 检查画框

`--show-bounds` 临时扩大输出视口，把原页面以外的图元也显示出来。例如将[斜接示例](painting.md#自动画框)
保存为 `corners.hxs`，分别生成检查页和普通图。

```console
$ hxs corners.hxs --show-bounds -o bounds.html
$ hxs corners.hxs -o corners.svg
```

在 HTML 页上勾选要查看的范围。指针移到框线上可以读到画布坐标。检查用的 SVG 直接显示三类标记。

| 开关 | 图上显示的内容 |
| --- | --- |
| `Page` | 橙色虚线画出原来的页面，包含 `page` 的裁纸结果 |
| `Items` | 蓝色虚线标出各个顶层图元的测量范围。裁切取整个窗口，透明组和批量记号各画一个框 |
| `Names` | 紫色十字标出命名点和形状中心，实线框标出形状与命名组的范围 |

检查标记在写出时添加，不参与 `"ink"`、组框和位置的计算。只有名字没有笔画的点也能用十字找到。
该选项只用于 SVG 和 HTML，与 PDF、PNG 或终端输出同用时报错。

分类系列用 `labels` 标值时，`--show-bounds` 还会在标准错误中报告每幅图表检出的第一对重叠标签。系列按图表中的先后次序编号，数据行在各自系列内从 1 起算。提示给出后一项所在系列的源码位置，不改变退出状态。检查对象是同一绘图区内显示的逐行文字框，不包括图表外另画的文字。

## 整图替代文字

`--svg-alt` 把作者写的说明放在 SVG 根元素的 `aria-label` 中，并标明 `role="img"`。说明去掉首尾空白后须有内容，不能含非法 XML 字符。引号、与号、尖括号和换行按属性值转义。

```console
$ hxs trend.hxs --svg-outline --svg-alt "四月到六月的降雨量从 12 毫米增至 36 毫米" -o trend.html
```

说明在文字转路径后仍可读，HTML 的网页标题仍取输入路径。批量输出时，每幅图使用同一段说明。省略选项时不添加这两个属性。输出 PDF、PNG 或终端字符时给出 `--svg-alt` 会报错。PDF 的 `--pdf-alt` 见[页面与局部位图](#页面与局部位图)。

## 字体与缺字

排版时使用的字体随 `Figure` 传给写出端。[字宽度量](text.md#正文行内标记与字宽)允许估宽，写出端若需要实际字形仍须检查字体。
命令行用 `--font` 指定 `face="ui"` 的正体，用 `--bold-font` 和 `--italic-font` 指定粗体与斜体。
Rust 对应 `Font::with_bold` 和 `Font::with_italic`。粗斜体先取调用方给的斜体，再取粗体，缺少这两者时使用内置粗斜体。衬线和等宽字族独立选字。

内置正文子集覆盖 95 个可打印 ASCII 字符。图中有中文时，为需要实际字形的每种切面提供含相应字符的字体。
改变字体可能改变排版和画框，需要重新编译图稿。

### SVG 与 HTML

默认模式保留 `<text>`，查看器可从本机字体补字。自定义正文的字族名写在默认字体列表之前，
优先取字体名称表第 16 项，缺失时取第 1 项。字重和斜体标记取相应字体文件。下列三种显式模式互斥，SVG 和 HTML 共用同一套规则。

| 选项 | 普通文字 | 写出要求 |
| --- | --- | --- |
| `--svg-embed` | 保留文字，完整嵌入用到的字体 | 独立 TTF 或 OTF 文件 |
| `--svg-subset` | 保留文字和本图用到的字形 | 可裁剪的独立 TrueType 轮廓字体 |
| `--svg-outline` | 字形转路径，不能再按字选择 | 可以提取轮廓 |

显式模式缺字时报错。两种嵌入模式都要求查看器支持 `@font-face` 和 `data:` 字体资源。
子集按实际字重生成，不保留复杂整形表和可变轴，修改文字后须重新导出。
公式始终由排版后的路径构成。元素和属性见[SVG 写出](rendering.md#元素与属性)，Rust 的字体接口见[文字与字体](rendering.md#文字与字体)。

### PDF 与 PNG

PDF 中的普通正文和衬线文字使用嵌入的[字体子集](rendering.md#pdf-字体与文字)，保留字符映射供选择和搜索。
等宽文字只收 ASCII，使用 Courier 系列。PDF 先检查画框、图元、颜色和样式的数值是否有限。
PNG 将普通文字的字形和公式部件画成像素，跳过颜色全透明的普通文字。两种格式缺少需要绘制的字形时都报告错误。

## 页面与局部位图

命令行每个输入写一份 PDF。可以为整批设置同一组标题、作者和主题，三项全省略时不写文档信息字典。
替代文字去掉首尾空白后须非空。给出替代文字的页面标为一个 `Figure`，这个选项不保证 PDF/UA 合规。

Rust 的 `pdf::to_pdf_pages` 和 `pdf::to_pdf_document` 按输入次序写多页文档，页面列表不能为空。
每页使用自己的画框。字体配置相同的页面共用字形子集。`PdfPage::alt` 逐页指定替代文字。
画框怎样换算成页面尺寸、替代文字怎样对应到页面，见 [PDF 写出](rendering.md#pdf-写出)。

印刷 SVG 的宽高按每毫米 6 个逻辑像素换算，`viewBox` 仍使用逻辑像素。
用 `png::rasterize` 把局部区域栅格化后，位图按原区域放回。倍率只改变采样密度，不扩大画框或页面。
[印刷 SVG 与 PDF](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#位图与分页)按顶层图元下标插入位图。下标 0 在第一个图元之前，
`items.len()` 在末尾。相同下标按传入次序绘制，越界报错。

只需整张 PNG 时，命令行直接指定 `.png` 后缀。Rust 调用方可[组合像素矩阵、点列和图元](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#组合数据图层)。

```console
$ cargo run --release --bin hxs -- figures/tree.hxs -o tree.png
```

### 散点层的导出倍率

`--raster-scatter 2` 把每个未指定 `raster` 的散点系列按两倍采样写入 SVG、HTML 或 PDF。
图稿里已写的倍率优先。只需选择其中几个系列时，直接给这些 [`scatter`](chart.md#只把散点画成位图) 写 `raster`，
省略命令行倍率。两种写法都只改变数据标记的输出，图例、轴、文字和叠加的折线仍按原有方式绘制。

倍率取正整数。批量导出时逐份检查。指定命令行倍率后，如果图稿没有散点系列，或有不支持的散点系列，编译报错。
这项命令行选项不能与 `--scale`、整张 PNG 或终端输出合用。图稿中的 `raster` 在这些输出下仍检查，
PNG 和终端都直接画原来的点。Rust 构建需要 `png` 特性。

每张图的散点位图累计最多 64 × 1024 × 1024 个像素，嵌套裁切组和透明组共用这一限额。计算时先按裁切区域限制各标记的范围，
取外接矩形，向外取整并在四周各留一个像素。两个方向各放大一倍，像素数约为原来的四倍。
超限时减小倍率或图幅。印刷原尺寸下，倍率 2 约合 305 像素每英寸。
完整命令和示例见[散点图的混合导出](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#散点图的混合导出)。

## 终端预览

```console
$ hxs figures/cube.hxs --terminal --cols 80 --rows 24
$ hxs figures/cube.hxs --ascii -o cube.txt
$ hxs figures/cube.hxs -o cube.ansi
```

第一条命令把[立方体](https://github.com/wang-q/helixlang/blob/main/figures/cube.hxs)画在 80 列、24 行的终端上，后两条分别写出纯文本和带颜色的文件。
`--terminal` 和 `.txt` 输出纯文本，`.ansi` 使用真彩色前景，着色行的末尾恢复默认样式。
`--ascii` 选择 ASCII 字符。行列数都须为正，总格数最多 1,048,576。

- `--cols` 和 `--rows` 的正整数取值表示格数。带小数点、大于 0 且不超过 1 的数表示比例。
  乘基准值后四舍五入，至少取一格。`--cols 1` 只用一列，`--cols 1.0` 使用全部列。
- 写文件时基准为 80 列、24 行。`--terminal` 优先读 `COLUMNS` 和 `LINES` 的有效正整数值。
  缺少某一项时尝试读取标准输出所在终端的相应尺寸。未接终端或检测失败时，仍按 80 列、24 行补足。
- 若第一项是与画框重合的直角矩形，用 `bg` 或不透明纯白色填充、无描边和渐隐，且后面还有图元，终端用空白表示这层底色。
  选择线框或点阵时跳过这层底色。
- 图中除文字和上述底色外只有画框内的水平、垂直实线段时，开口单线组成线框字符。
  要求描边不透明、宽度为正，且没有填充、虚线、双线、渐隐和箭头。每段占一格宽，格内按连接方向合并。
  ASCII 模式用 `+` 表示转角和分叉。
- 其他几何图元使整幅图改用点阵。每格不透明度大于零的点组成盲文字符，颜色取格内最不透明的点。
  纯文本不保留颜色，相邻实心填充可能连成一片。
- 文字颜色全透明的标签不占格子，裁切和透明组内也一样。其余标签按显示列宽对齐，靠边时向内移动，覆盖下方的图形。
  [纵轴题名](chart.md#单独画轴与取点)和旋转 90° 的文字从下向上逐字排成一列。旋转 −90° 时从上向下排，字符本身保持正立。列的中心取旋转后的文字框中心。
  竖排时每个字符须能单独占格，逐字列宽之和须等于整段列宽。中文字符可占两列，组合附加符不能单独占一行。
  文字重叠、超出可用行列数、含控制字符、以其他角度倾斜或处于裁切和透明组内时，预览报错。
  [净度与大麦组图](https://github.com/wang-q/helixlang/blob/main/docs/charts/panels.md)在 80 × 24 格下有文字碰撞，可给 `--cols 120 --rows 50`。
  ASCII 模式要求标签也只含 ASCII 字符。终端不排公式，遇到公式报错。

## 核对方法

[命令行测试](https://github.com/wang-q/helixlang/blob/main/tests/cli.rs)直接运行上面两份图稿，核对结果、文件、画框和终端行列。
[SVG](https://github.com/wang-q/helixlang/blob/main/tests/svg.rs)、[PDF](https://github.com/wang-q/helixlang/blob/main/tests/pdf.rs)、[PNG](https://github.com/wang-q/helixlang/blob/main/tests/writers/png.rs)和[终端](https://github.com/wang-q/helixlang/blob/main/tests/terminal.rs)分别检查各格式的细节。
[分页](https://github.com/wang-q/helixlang/blob/main/tests/pdf_pages.rs)、[文档信息](https://github.com/wang-q/helixlang/blob/main/tests/pdf_metadata.rs)与[位图](https://github.com/wang-q/helixlang/blob/main/tests/writers/raster_output.rs)另查多页和混合输出。

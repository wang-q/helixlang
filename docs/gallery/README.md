# HelixLang 站点、画廊与在线编译

[在线手册](https://wang-q.github.io/helixlang/)可以按章节阅读，也可以查标题、正文、图名和源码。
图下的「画廊」打开对应的卡片，「在线编译」把图稿和使用的表格一起带进编辑器。
从画廊返回手册，点卡片上的小节标题。

[画廊与在线编译](https://wang-q.github.io/helixlang/gallery/)共用一个页面。顶部导航可以切换四个视图。

| 视图 | 内容 |
| --- | --- |
| 在线编译 | 编辑 `.hxs`，查看图形、返回值和诊断 |
| 画廊 | 对照[规范分册](../spec/README.md)、[图形指南](../charts/README.md)和[数据分析案例](../topics/README.md)中的图与代码 |
| 横评 | 对照直接写 SVG、用 TikZ 和用 HelixLang 画出的五类图 |
| 代码量 | 比较四份示例中 SVG 和 HelixLang 源码的行数与字符数 |

## 在线编译

编译器在浏览器本地运行。浏览画廊中的静态图无需加载编译器。
第一次打开编辑器或启用卡片的「源码联动」时，页面才会加载 WebAssembly 模块。

在编辑器输入 `10 as @x; @x + 1`，右边显示返回值 `11` 和类型 `int`。
末尾再写一个分号，右边显示「无返回值」。同一份程序也可以画图，在预览下方显示返回值。

打开「实时」后，停止输入 200 毫秒就会编译。关闭后，状态栏用「未编译的改动」提示源码已改。
点「编译」或按 `Ctrl+Enter`（macOS 上也可按 `Cmd+Enter`）运行。浏览器记住「实时」的选择。

编译失败时，点诊断可以跳到出错的行和列。若已有预览，页面提示「这一版没通过，图停在上一版」。
「复制」和「下载」都取上一次成功生成的 SVG，不含返回值或源码追踪属性。下载的文件名为 `figure.svg`。

### 带表格的图稿

1. 在手册里搜索 `monthly-pairs`，打开[比较同一个月的两项读数](../charts/bar.md#比较同一个月的两项读数)。
   点图下的「在线编译」，或从画廊卡片点「编辑器」。两处都载入双城降雨表，图稿用 `@rain` 取各月读数。
2. 把 `stacked=false` 改成 `stacked=true`。原来一月的两根柱并排，改后下段高 18.9，上段高 12.4，
   顶端在 31.3，见[比较接缝和顶端](../charts/bar.md#比较接缝和顶端)。
   编辑前可以点「来自 …」回到原卡片。改动源码后，这个链接消失，表格仍在。
3. 在本机重画时，将编辑器中的源码保存为 `rain.hxs`，从手册图下下载
   [rain.tsv](../charts/bar/rain.tsv)，放在同一目录。进入该目录运行下列命令。

```console
$ hxs rain.hxs --data rain.tsv -o rain.svg
```

`--data` 用表格的文件主名绑定 `@rain`。图稿导入的 `plot.hxs` 已内置在 `hxs` 中。
一次读入多张表时，重复使用 [`--data`](../HELIXLANG.md#294-从-tsv-读表)，每张表须有不同的名字。

### 从图元定位到源码

在编辑器打开「源码追踪」，光标所在行画出的图元保持原色，其他图元变淡。
将鼠标停在图元上可以查看对应行，点击图元可以把光标移到该行。同一行生成的图元一起高亮。

`draw @dot;` 绘制已绑定的组。点击其中的图元会跳到这一条 `draw`，另起一行放置的同一组不受影响。
`draw group() { … }` 内的子语句各自保留行号。裁切容器里的图元也指向各自的语句。

画廊卡片默认按整幅图联动。鼠标移到代码上，图会高亮，移到图上，代码会高亮。点击可锁定。
点卡片上的「源码联动」后，可以按行查看对应的图元，或点图元定位到源码行。

## 地址与视图

链接中 `#` 后面的部分指定视图和图号。以柱状图的 `monthly-pairs` 为例，文章名为 `bar`，图号为 `bar-04`。

| `gallery/` 后的地址 | 打开的内容 |
| --- | --- |
| 留空或 `#play` | 在线编译 |
| `#play/bar-04` | 带降雨表的图稿 |
| `#gallery` | 画廊的坐标页 |
| `#gallery/bar` 或 `#gallery/all` | 柱状图或全部图例 |
| `#gallery/bar/bar-04` | 柱状图中框出的双城降雨图 |
| `#compare` 或 `#size` | 横评或代码量 |

`#<文章名>` 和 `#<文章名>/<图号>` 也能打开对应的画廊页和卡片。
图号取自[手册中的图例](#从目录到图例)。本机预览站点的步骤见[构建与核对](#构建与核对)。

## 站点怎么来的

`docs/` 保存手册、图稿和数据。`site/` 保存手册页面与搜索脚本，`site/gallery/` 保存四个视图、字体和图标。
`tools/pages.py` 用 Git 跟踪的文件重新生成 `target/pages/`。页面、索引、插图与编译器部署到同一目录，
可挂在域名下的子目录中。文档原件保留原有的相对路径。

### 从目录到图例

手册把[教程](../tutorials/README.md)、[规范分册](../spec/README.md)、[图形与画法](../charts/README.md)和[数据分析案例](../topics/README.md)分开排列。
各组文章的次序取自目录页里同级文章的链接。多次链接到同一篇的不同小节时，取第一次出现的位置。
画廊依次收录规范分册、图形指南和数据分析案例中的插图。标题、说明和源码都取自文章，
标签取自 `fig` 注释，表格按[给图稿配表](../maintenance/figures.md#给图稿配表)的规则读取。

| 构建结果 | 取值与用途 |
| --- | --- |
| `reference.json` | 以相对于 `docs/` 的路径为键，记录分组 `topic` 和原文 `text`。带图示例按图号引用，阅读时只加载所需的 SVG |
| `catalog.json` | 每幅图记录 `id`、文章标题 `topic`、小节标题 `name`、图名 `label`、图稿 `source` 与说明位置 `section`。使用外部表时还给出 TSV 路径 |
| `gallery/data.js` | 同一批示例的源码、SVG、指令、行数和编译输入，供画廊和编辑器读取 |
| `gallery/hxswasm.wasm` | `tools/package_wasm.py` 用锁定的依赖编译，和独立技能包使用同一份文件 |

每幅图有一个全站唯一的[图号](../maintenance/figures.md#更新页面和画廊)。
例如 `bar-04` 的图名为 `monthly-pairs`，对应 `charts/bar.md#比较同一个月的两项读数`，使用
[双城降雨表](../charts/bar/rain.tsv)。同一小节里可以有多幅图，每幅图有自己的画廊和编辑器链接。
已移到其他文章的图保留原图号。打开带图号的画廊链接时，页面按图号定位到当前文章。

### 构建与核对

从仓库根目录运行，需 Python 3.9 以上、Node.js 22 以上和 Rust 工具链。新增的文章、表格和页面文件要先纳入 Git。

```console
$ rustup target add wasm32-unknown-unknown
$ python3 tools/pages.py
$ python3 -m http.server 8000 --directory target/pages
```

打开 `http://localhost:8000/` 阅读手册，打开 `http://localhost:8000/gallery/` 在线编译。
手册通过 HTTP 读取索引，编辑器通过 HTTP 加载编译器。生成的站点、索引和 WASM 均不提交。

`tools/pages.py` 自动完成以下核对。

1. 对 `docs/` 下的全部 Markdown 检查本地链接和小节。另查在线手册的目录覆盖和标题是否重复。
2. 按图号核对手册、画廊和编辑器的示例。图名在篇内唯一，图号在全站唯一。
   核对代码与图的配对、数据表、小节位置，以及[绘图标准库](../FUNCTIONS.md#绘图标准库)每一条的用法和图例链接。
3. 在打包后的工作线程中重新编译每幅图，对比文档中的 SVG。解压技能包，核对单独安装时的结果。

页面改动后，在浏览器里按[带表格的图稿](#带表格的图稿)核对数据和预览，
从画廊试一次「源码联动」，再点小节标题回手册。用已有的图号直接打开卡片，检查定位。

在仓库 Settings → Pages → Build and deployment 中将 Source 设为 GitHub Actions。
[站点工作流](../../.github/workflows/pages.yml)对拉取请求和 `main` 运行相同的构建与核对，
仅在主分支上部署 `target/pages/`。主分支也可手动运行。

### 重新生成数据（从仓库根目录运行）

只调试画廊数据时可以直接读取工作目录。下列第一条命令写出 `target/pages/gallery/data.js`，
第二条逐字节核对该文件。完整构建只读 Git 跟踪的文件，核对时会报告工作目录里的示例或数据表引起的差异。

```console
$ python3 tools/gallery.py
$ python3 tools/gallery.py --check
```

打包时 `tools/test_gallery.mjs` 加载实际的编辑器脚本和 Web Worker，运行[公共规范用例](../../tests/expr_host/cases.tsv)，
比较追踪来源前后的结果和诊断。另核对默认图稿、变量着色、错误位置以及每张卡片的 SVG。

[原生测试](../../tests/topics.rs)和 [WASM 测试](../../skills/helixlang/maintain/verify_golden.mjs)分别逐字节核对全部画廊插图。
[添加示例](../maintenance/figures.md#添加示例)中的结构示例只检查能否编译。

### 横评与代码量示例表

横评与代码量视图的九份 HXS 也由同一工作线程重画，
逐字节比对页面上的 SVG。函数图的四条曲线各取 181 个点。双螺旋的四条曲线各取 97 个点，
横档端点直接取链上的第 5、13、21 个点，之后每隔 8 个点取一次。
这两份图稿用 `map` 生成点数组，把坐标舍入到小数点后两位，再交给 `spline`。
黄金角螺旋的 987 个点也由图稿直接计算。

需要外部数据的图在源码旁提供可下载的 TSV。保存图稿后按注释中的 `--data` 参数指定同名表。
早期快照未附原始表格。下面四份示例表只用于重画图形。代码量统计不含 TSV 的长度。

| 表格 | 记录数 | 重建依据 |
| --- | ---: | --- |
| [bar.tsv](tables/bar.tsv) | 6 | 横评柱图 TikZ 源码中的分类、三组数值、误差和趋势比例。趋势点取同图的横纵坐标 |
| [gwas.tsv](tables/gwas.tsv) | 902 | 取散点的横纵坐标。每 41 个点为一组，按 22 组编号。按纵坐标 50 对应 0、427.17 对应 7.3 换算示例值 |
| [bases.tsv](tables/bases.tsv) | 60 | 四段合计 560。按各段的上下边界和高度求前三段比例，使位置和高度保留两位小数后与原图一致 |
| [corr.tsv](tables/corr.tsv) | 576 | 在 `cold` 到 `hot` 或 `negative` 的插值范围内，选取能还原每格颜色的示例值。对角线取 1 |

坐标和色值经过舍入，无法唯一确定原始数据。热力图的上下三角不对称，仅演示如何按正负和大小配色。

## 编译器与数据接口

`play.js` 按需加载并编译一次 WASM 模块。`play-worker.js` 在工作线程中实例化模块，编译图稿。
发起下一次编译时，若前一次仍在运行，页面会终止旧线程，用同一模块启动新线程。页面线程负责显示 SVG。
工作线程用两个存根命名空间满足依赖带入的 `wasm-bindgen` 导入。编译过程只调用 C 接口。
实例化或编译出错时，页面显示诊断。

[WASM 入口](../../skills/helixlang/maintain/wasm/src/lib.rs)按输入和源码追踪选用下列函数。

| 编译输入 | 普通 SVG | 追踪源码 |
| --- | --- | --- |
| 只有源码 | `hxs_compile` | `hxs_compile_traced` |
| 源码和数据包 | `hxs_compile_with_data` | `hxs_compile_traced_with_data` |

用 `hxs_alloc` 分配输入缓冲区。源码和数据包各占一个缓冲区。
编译返回的指针指向四字节小端无符号整数 `n`，随后是 `n` 字节的 UTF-8 JSON。
用完后用 `hxs_free` 按各自长度释放输入，按 `4 + n` 释放输出。

### 输入表与变量

数据包是一段 JSON 文本。`{"tables":{"t":"depth\n3\n"},"vars":{"cutoff":2}}`
把一张表绑定到 `@t`，把整数 `2` 绑定到 `@cutoff`。表名和变量名不能重复。
`tables` 中每份 TSV 原文由 `helixlang::table::read_value` 读取。
在 `each @t as @row { … }` 中，`@row:depth` 取得浮点数 `3`，见[读表规则](../spec/data.md#从表格读入的类型)。

`vars` 接受空值、布尔值、带符号 64 位整数、浮点数、文本、数组和记录。数组可以为空或嵌套。
JSON 整数字面量按整数读取，带小数点或指数的数按浮点数读取。超过 JavaScript 安全整数范围时，
直接传原始 JSON 文本，避免在调用 `JSON.stringify` 之前丢失精度。

变量或记录字段的值可以用 `{"word":"accent"}`、`{"point":[1,2]}` 和
`{"polyline":[[1,2],[3,4]]}` 指定绘图类型。作为数组元素的对象一律按记录读取。
例如 `{"vars":{"rows":[{"word":"A"},null]}}` 中，`first(@rows):word` 得到文本 `"A"`。
数组里的点直接写成 `[1,2]`。

[多文件图稿](../INTEGRATIONS.md#多文件图稿)用 `entry` 指定源码缓冲区对应的入口文件名，
`files` 按文件名给出其余文件的源码。传入 `files` 时必须给出 `entry`，不能在 `files` 里重复入口。

若文章旁有同名 TSV，例如 [chart.tsv](../spec/chart.tsv) 或 [composition.tsv](../topics/composition.tsv)，
`tools/gallery.py` 默认把这张表放在该页每张卡片的 `data` 中。
[按图指定表格](../maintenance/figures.md#给图稿配表)时，卡片只带指定的表。
技能包的 [render.mjs](../../skills/helixlang/tools/render.mjs) 将 `--data` 指定的表打包给同一入口。
[自测](../../skills/helixlang/tools/selftest.mjs)逐字节核对带表格的 SVG。构建与分发见[维护说明](../../skills/helixlang/maintain/README.md)。

### 返回值与源码位置

编译成功时 `has_drawing` 表明源码是否使用了绘图语法。`result` 是带类型和显示文本的对象，
如 `{"type":"int","text":"9007199254740993"}`，大整数无需转成 JavaScript 浮点数。
`null` 的对象为 `{"type":"null","text":"null"}`，空文本为 `{"type":"string","text":""}`，
没有返回值时 `result` 才是 JSON 的 `null`。源码追踪开关不影响计算结果。

追踪编译用 `data-hxs-line` 标出每个图元的来源行，`each` 展开的图元另有 `data-hxs-each-copy`。
裁切容器对应裁切语句，子项各有来源，嵌套裁切逐层对应，见[源码位置](../spec/rendering.md#源码位置)。
画廊按卡片缓存本次页面会话中的追踪结果。关闭联动时，卡片恢复数据文件中的普通 SVG。

## 深浅主题

手册和画廊右上角的按钮切换深浅主题。未手动选择时，页面跟随系统的 `prefers-color-scheme`。
手动选择后，浏览器用 `localStorage` 的 `helixlang-theme` 保存设置。

界面颜色由 CSS 变量给出。手册以图片形式显示原始 SVG。画廊和编辑器在浅色主题下会换算预览的颜色，
图元的位置和形状保持不变。复制或下载的 SVG 保留编译器输出的颜色。

[theme.js](../../site/gallery/theme.js) 的 `colorize()` 分两步处理十六进制颜色。

1. 在 `MAP` 中查找前六位颜色。`#rrggbbaa` 末尾两位透明度保留原值。
2. 未列在表中的颜色由 `fallback()` 转成 HSL。色相不变，亮度取 `1 − L` 并限制在 0.07 到 0.95，
   饱和度取 `0.72 × S`，最高为 0.55。结果按原十六进制颜色缓存。

例如 `agreement-01` 的 `#27394c` 和渐变中的许多中间色都用第二步换算。
`rgb()` 和 `rgba()` 只替换表中列出的颜色。

## 代码高亮

`play.js` 里的 `highlightHelix()` 标出注释、字符串、数字、指令、函数和 `@变量`。
例如 `draw [10,20] | circle(8, fill="warm");` 中，`draw` 是指令，`circle` 构造圆，
命名参数 `fill` 设置填色。函数实参的类型和用途由编译器判断。

`<pre class="hl">` 在下层给代码着色，`<textarea>` 在上层显示光标和选区。
两层在 `styles.css` 中共用 `#src, .hl` 的字体、行高、内边距、制表位和换行规则。
`syncHighlight()` 同步滚动。源码以换行结尾时，`highlight()` 给下层补一个换行，使末行与输入框对齐。

`with(clip="window", style=@axis)` 中的 `clip` 和 `style` 按命名参数着色，`@axis` 按变量着色。
`==` 与 `=>` 前面的词按普通表达式处理。语法颜色取自两套主题各自的 `--tok-` 系列变量。

`play.js` 在 `app.js` 前加载，给编辑器和画廊提供同一个 `window.HelixHL`。
画廊的 `cardHTML` 先给整段源码着色，再分行。跨行的 SVG 路径、Newick 文本和普通字符串
在换行处各自闭合并重新打开颜色标签。

`tools/gallery.py` 从代码提取图形和指令，跳过字符串、注释和变量。标签按第一次出现的顺序排列。
`chart` 的系列、`project` 的对象和节点上的正文跟着所在图形分类。每张卡片都用 `draw`，
因此筛选栏省去这个共同的标签。

编辑器、预览和诊断区各自滚动，画廊按整页滚动。`shell.js` 量出滚动条的宽度写进 `--sbw`。
在线编译视图锁定页面滚动时，`html.is-locked body` 用这段宽度补右内边距，使切换视图前后内容等宽。
再用 `scrollbar-gutter` 留出滚动条位置会重复补偿。

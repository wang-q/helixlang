# HelixLang 站点、画廊与在线编译

[在线手册](https://wang-q.github.io/helixlang/)可以按章节阅读，也可以查标题、正文、图名和源码。
例如搜索 `monthly-pairs`，打开[比较同一个月的两项读数](../topics/bar.md#比较同一个月的两项读数)，
图下的「画廊」和「在线编译」分别定位到这幅图和带有降雨表的图稿。画廊卡片上的小节标题链接回手册。

[在线编译](https://wang-q.github.io/helixlang/gallery/)和画廊共用一个页面，顶部导航在四个视图之间切换。

| 视图 | 内容 |
| --- | --- |
| 在线编译 | 左边写 `.hxs`，右边出图；编译器是 wasm，代码不出本机 |
| 画廊 | 对照[规范分册](../spec/README.md)和[数据案例](../topics/README.md)中的图与代码 |
| 横评 | 5 类图形 × 直接 SVG / TikZ / helixlang 三方对照 |
| 代码量 | 4 个案例 × SVG / helixlang，比源码行数与字符数；案例一的两份源码直接并排铺开 |

## 站点怎么来的

`docs/` 保存手册、图稿和数据。`site/` 保存手册页面与搜索脚本，`site/gallery/` 保存四个视图、字体和图标。
`tools/pages.py` 用 Git 跟踪的文件重新生成 `target/pages/`。页面、索引、插图与编译器部署到同一目录，
可挂在域名下的子目录中。文档原件保留原有的相对路径。

### 从目录到图例

[教程](../tutorials/README.md)、[规范分册](../spec/README.md)和[数据案例](../topics/README.md)
各按目录页里同级文章的链接顺序排列。多次链接到同一篇的不同小节时，取第一次出现的位置。
画廊依次收录规范和案例中带图的文章。新增一篇案例时，在案例表里登记一次即可。
标题、说明和源码都取自文章，标签取自 `fig` 注释，表格按[添加示例](../topics/README.md#添加示例)的规则读取。

| 构建结果 | 取值与用途 |
| --- | --- |
| `reference.json` | 以相对于 `docs/` 的路径为键，记录分组 `topic` 和原文 `text`。带图示例按图号引用，阅读时只加载所需的 SVG |
| `catalog.json` | 每幅图记录 `id`、文章标题 `topic`、小节标题 `name`、图名 `label`、图稿 `source` 与说明位置 `section`。使用外部表时还给出 TSV 路径 |
| `gallery/data.js` | 同一批示例的源码、SVG、指令、行数和编译输入，供画廊和编辑器读取 |
| `gallery/hxswasm.wasm` | `tools/package_wasm.py` 用锁定的依赖编译，和独立技能包使用同一份文件 |

图号由文件主名和篇内带图示例的序号组成。单独的代码块、教程摘录和用于说明写法的围栏不占图号。
例如 `bar-04` 的图名为 `monthly-pairs`，对应 `topics/bar.md#比较同一个月的两项读数`，使用
[双城降雨表](../topics/bar/rain.tsv)。同一小节里可以有多幅图，每幅图有自己的画廊和编辑器链接。
新增示例时把它放在已发布的图例之后，保留原有图号。

### 构建与核对

从仓库根目录运行，需 Python 3.9 以上、Node.js 22 以上和 Rust 工具链。新增的文章、表格和页面文件要先纳入 Git。

```console
$ rustup target add wasm32-unknown-unknown
$ python3 tools/pages.py
$ python3 -m http.server 8000 --directory target/pages
```

打开 `http://localhost:8000/` 阅读手册，打开 `http://localhost:8000/gallery/` 在线编译。
手册通过 HTTP 读取索引，编辑器通过 HTTP 加载编译器。生成的站点、索引和 WASM 均不提交。

1. 构建时核对目录覆盖的文章、标题与站内链接。缺少章节、链接目标或小节时报告来源。
2. 按图号核对手册、画廊和编辑器的示例。图名在篇内唯一，图号在全站唯一。核对代码与图的配对、数据表和小节位置。
3. 用打包后的工作线程重新编译每幅图，对比文档中的 SVG，再解压技能包，核对单独安装时的结果。
4. 在浏览器中从手册打开带表格的图，检查画廊定位、编辑器回填、源码联动和返回原小节。直接打开旧链接也应定位到原图。

在仓库 Settings → Pages → Build and deployment 中将 Source 设为 GitHub Actions。
[站点工作流](../../.github/workflows/pages.yml)对拉取请求和 `main` 运行相同的构建与核对，
仅在主分支上部署 `target/pages/`。主分支也可手动运行。

### 重新生成数据（从仓库根目录运行）

只调试画廊数据时可以直接读取工作目录。下列第一条命令写出 `target/pages/gallery/data.js`，
第二条逐字节核对该文件。完整构建后单独运行第二条，可以查出未纳入 Git 的改动。

```console
$ python3 tools/gallery.py
$ python3 tools/gallery.py --check
```

打包时 `tools/test_gallery.mjs` 加载实际的编辑器脚本和 Web Worker，原样运行 669 条公共规范用例，
比较追踪来源前后的结果和诊断。另核对默认图稿、变量着色、错误位置以及每张卡片的 SVG。
横评与代码量视图的九份 HXS 也由同一工作线程重画，
逐字节比对页面上的 SVG。函数图的四条曲线各取 181 个点。双螺旋的四条曲线各取 97 个点，
横档端点直接取链上的第 5、13、21 个点，之后每隔 8 个点取一次。
这两份图稿用 `map` 生成点数组，把坐标舍入到小数点后两位，再交给 `spline`。
黄金角螺旋的 987 个点也由图稿直接计算。

需要外部数据的图在源码旁提供可下载的 TSV。保存图稿后按注释中的 `--data` 参数指定同名表。

### 横评与代码量示例表

早期快照未附原始表格。下面四份示例表只用于重画图形。代码量统计不含 TSV 的长度。

| 表格 | 记录数 | 重建依据 |
| --- | ---: | --- |
| [bar.tsv](tables/bar.tsv) | 6 | 横评柱图 TikZ 源码中的分类、三组数值、误差和趋势比例。趋势点取同图的横纵坐标 |
| [gwas.tsv](tables/gwas.tsv) | 902 | 取散点的横纵坐标。每 41 个点为一组，按 22 组编号。按纵坐标 50 对应 0、427.17 对应 7.3 换算示例值 |
| [bases.tsv](tables/bases.tsv) | 60 | 四段合计 560。按各段的上下边界和高度求前三段比例，使位置和高度保留两位小数后与原图一致 |
| [corr.tsv](tables/corr.tsv) | 576 | 在 `cold` 到 `hot` 或 `negative` 的插值范围内，选取能还原每格颜色的示例值。对角线取 1 |

坐标和色值经过舍入，无法唯一确定原始数据。热力图的上下三角不对称，仅演示如何按正负和大小配色。

## 地址与视图

`shell.js` 只认 hash，`index.html` 里四个 `<section class="view">` 靠它切换：

| hash | 结果 |
| --- | --- |
| （空）/ `#play` | 在线编译，默认示例 |
| `#compare` | 横评 |
| `#play/<fig id>` | 在线编译，载入那张图的代码（卡片上的「编辑器」就是它） |
| `#gallery` / `#gallery/<slug>` | 画廊，默认打开坐标页。`#gallery/all` 显示全部 |
| `#gallery/<slug>/<fig id>` | 画廊，定位并框出某张图 |
| `#size` | 代码量 |
| `#<slug>` / `#<slug>/<id>` | 旧链接的兼容写法，等同上面两条 |

首次在线编译或开启卡片的源码联动时加载 wasm。浏览静态卡片无需加载编译器。

视图的滚动行为不同：**在线编译锁在视口里**（`html.is-locked` + `body[data-view=play]`），
页面本身不滚，只有编辑器、预览、诊断各自内部滚；画廊照常整页滚动。

滚动条只在非编译视图出现，所以编译页要用内边距把那条缝补上，否则切换视图时整页会左右跳半个滚动条
（Windows 上 7px）。`shell.js` 用一个探针量出真实宽度写进 `--sbw`，`html.is-locked body`
拿它做 `padding-right`——两个视图的内容宽度因此始终相等。不要改成 `scrollbar-gutter: stable`：
`overflow: hidden` 下它不保留槽位，两套一起用还会反向补偿 8px。

## 深浅主题

右上角的按钮切换深浅。没手动选过时跟着系统的 `prefers-color-scheme`，选过一次就记住
（`localStorage` 的 `helixlang-theme`）。

界面颜色全部走 CSS 变量，浅色只是同一套变量换一组值。图不一样：编译器输出的 SVG 里颜色
已经解析成 sRGB 字面量，所以浅色下要在 `theme.js` 里重映射一次——这是 `src/palette.rs`
开头明确允许的：

> A consumer that draws the IR sees resolved sRGB values; it can map them onto its own
> theme without consulting this table.

`theme.js` 里的 `MAP` 覆盖 `data.js` 与 `compare-data.js`（「横评」视图）实际出现的全部颜色
（含带透明度的 `#rrggbbaa`，只换前六位、保留结尾的透明度）。**形状一个像素都不动，只换颜色**；浅色下的
取值是"纸变白、墨变深、色相保住、亮度倒过来、饱和度压一点"，渐变两端也顺着翻。

`size-data.js`（代码量视图）里的热力图与螺旋是渐变填充，实测有 973 种插值色，逐个写进表里不现实。
所以 `colorize()` 有一条兜底：表里没有的颜色，转成 HSL、亮度取反、色相保留、饱和度乘 0.72 并封顶
0.55，结果按十六进制缓存。表里有的仍走表，行为不变。

## 代码高亮

`play.js` 里的 `highlightHelix()` 标出注释、字符串、数字、指令、函数和 `@变量`。
例如 `draw [10,20] | circle(8, fill="warm");` 中，`draw` 是指令，`circle` 构造圆，
命名参数 `fill` 设置填色。函数实参的类型和用途由编译器判断。

实现是两层叠在一起：`<pre class="hl">` 在下画颜色，`<textarea>` 在上只留光标与选区
（`color: transparent` + `caret-color`）。所以**两层的字体、行高、内边距、制表位、换行规则
必须完全一致**，差一项就会整列错位；这几项在 `styles.css` 里由 `#src, .hl` 共享一条规则，
不要单独给某一边加 padding 或 font。滚动的同步在 `play.js` 的 `syncHighlight()`。

两个已知的坑，都已在代码里处理：

- 源码以换行结尾时 `<pre>` 不会多出一行，`textarea` 会——`highlight()` 补一个换行对齐。
- `with(clip="window", style=@axis)` 中的 `clip` 和 `style` 按命名参数着色。
  `@axis` 按变量着色。`==` 与 `=>` 前面的词按普通表达式处理。

颜色全部是 CSS 变量（`--tok-w/k/n/s/v/c`），深浅主题各一套，切换时不需要重画。

画廊卡片和编辑器共用着色器。`app.js` 的 `cardHTML` 先给整段源码着色，再分行。
跨行的 SVG 路径、Newick 文本和普通字符串在换行处各自闭合并重新打开颜色标签。

`tools/gallery.py` 从代码提取图形和指令，跳过字符串、注释和变量。标签按第一次出现的顺序排列。
`chart` 的系列、`project` 的对象和节点上的正文跟着所在图形分类。每张卡片都用 `draw`，
因此筛选栏省去这个共同的标签。

它挂在 `window.HelixHL` 上，所以 **`play.js` 必须排在 `app.js` 前面**——画廊首屏渲染时就要用。
`index.html` 里的加载顺序是有意的：`shell` → `theme` → `data` → `play` → `app`，别按字母顺手排。

## 在线编译

在编辑器输入 `10 as @x; @x + 1`，右边显示返回值 `11` 和类型 `int`。把末尾改成 `@x + 1;`，
右边显示「无返回值」。含绘图语句的程序可在预览下方显示返回值。复制和下载只取图形。

`play.js` 异步编译 wasm 模块，再把它交给 `play-worker.js` 实例化和运行。
wasm 编译在 Web Worker 里执行，页面线程可以继续编辑和导航；发起新编译时会终止尚未完成的旧任务，
用同一份已编译 wasm 模块启动新 worker。返回后的 SVG 仍在页面线程处理和显示。没有后端，代码不出本机。ABI 提供
`hxs_alloc` / `hxs_compile` / `hxs_compile_traced` / `hxs_compile_with_data` /
`hxs_compile_traced_with_data` / `hxs_free`，返回值是 `[u32 长度][UTF-8 JSON]`，
带 `_with_data` 的两个入口都使用独立的图稿缓冲区和数据缓冲区。约定见 [WASM 入口](../../skills/helixlang/maintain/wasm/src/lib.rs)。

编译成功时 `has_drawing` 表明源码是否使用了绘图语法。`result` 是带类型和显示文本的对象，
如 `{"type":"int","text":"9007199254740993"}`，大整数无需转成 JavaScript 浮点数。
`null` 的对象为 `{"type":"null","text":"null"}`，空文本为 `{"type":"string","text":""}`，
没有返回值时 `result` 才是 JSON 的 `null`。源码追踪开关不影响计算结果。

- wasm 文件只取一次，后续编译都在本地运行。同步编译调用不占页面线程；若输入变化后旧编译仍在运行，
  下一个编译请求会终止旧 worker，避免排队处理过期源码。
- 模块带着 wasm-bindgen 的导入（`__wbindgen_placeholder__` 等，由依赖树里的 js-sys / web-sys
  带进来），而 ABI 本身是纯 C。`play-worker.js` 用两个存根命名空间满足导入；编译路径不会调用
  JS 互操作函数。实例化或编译出错时会在页面上报出来。
- 数据包是一段受限 JSON：`{"tables":{"名字":"TSV 文本"},"vars":{…}}`。`tables` 用
  `helixlang::table::read` 读取。`each @t as @row { … }` 逐行处理，字段写成 `@row:depth`。
  `vars` 接受空值、布尔值、带符号 64 位整数、浮点数、文本、数组和记录。数组可以为空或嵌套。
  JSON 整数字面量按整数读取，带小数点或指数的数按浮点数读取。超过 JavaScript 安全整数范围时，
  直接传原始 JSON 文本，避免 `JSON.stringify` 之前就丢失精度。输入表和变量不能重名。
  变量或记录字段的值可以用 `{"word":"accent"}`、`{"point":[x,y]}` 和 `{"polyline":[[x,y],…]}` 指定绘图类型。
  作为数组元素的对象一律按记录读取。例如 `{"vars":{"rows":[{"word":"A"},null]}}` 中，
  `first(@rows):word` 得到文本 `"A"`。数组里的点直接写成 `[x,y]`。
  若分册或案例旁有同名 TSV，例如 [`chart.tsv`](../spec/chart.tsv) 或 [`gaps.tsv`](../topics/gaps.tsv)，
  `gallery.py` 默认把这张表放在该页每张卡片的 `data` 中。
  [按图指定表格](../topics/README.md#添加示例)时，卡片只带指定的表。例如[柱状图](../topics/bar.md)中的双城降雨图只带 `rain`。
  画廊与在线编译器
  按是否追踪源码选择 `hxs_compile_with_data` 或 `hxs_compile_traced_with_data`。没有数据包时
  使用 `hxs_compile` 或 `hxs_compile_traced`。
  技能包的 [`render.mjs`](../../skills/helixlang/tools/render.mjs) 将 `--data` 指定的表打包给同一入口。
  [自测](../../skills/helixlang/tools/selftest.mjs)逐字节核对带表格的 SVG，字段类型见[读表规则](../spec/data.md#从表格读入的类型)。
- 工具条上的「实时」开关：开着时每敲一次键重编译（防抖 200 ms）；关掉后只在点「编译」或
  按 `Ctrl+Enter` 时编译，改动未编译期间底部状态条会亮一个 `未编译的改动`，编译按钮转为实心。
  偏好存在 `localStorage`，关一次就记住。
- 卡片上的「编辑器」把那张图的代码带进在线编译：`#play/<fig id>`。反过来，编辑器里的
  「来自 …」是一个链接，跳回 `#gallery/<slug>/<fig id>`。

`tests/topics.rs` 和 `verify_golden.mjs` 分别用原生编译器和 WASM 逐字节核对全部画廊插图。
[添加示例](../topics/README.md#添加示例)中的结构示例只检查能否编译。

构建与分发步骤见[维护说明](https://github.com/wang-q/helixlang/blob/main/skills/helixlang/maintain/README.md)。

## 交互做到哪一步

| 档 | 粒度 | 状态 |
| --- | --- | --- |
| L0 | 鼠标进代码块 → 整图发亮；反之亦然；点击可锁定 | 已生效 |
| L1 | 一行代码 ↔ 一组图形元素 | 在线编译器可选开启，点击图元跳到源码行 |
| L2 | 单张卡片的行级联动 | 任意卡片的「源码联动」按钮；点击后按行定位代码与图元 |

在线编译器的「源码追踪」开关调用 `hxs_compile_traced`，为每个顶层 IR 图元写入
`data-hxs-line`；由 `each` 展开的图元另有 `data-hxs-each-copy`。裁切容器内部也按图元分别写入
来源行（子项指向各自的语句，裁切语句本身是外层容器），嵌套裁切逐层对应。编辑器光标所在行会
淡化其他图元；悬停图元会暂时切换高亮行，点击图元会把光标移到其源码行。普通 `hxs_compile`
和下载的 SVG 不带这些属性。映射精度是行级，多个图元由同一语句生成时会一起高亮。

`draw @dot;` 绘制绑定的组。点击其中的图元会跳到这一条 `draw`，同一个组另一次放置的图元不受影响。
`draw group() { … }` 内的子语句各自保留行号，属性名与迭代序号见[源码位置](../spec/rendering.md#源码位置)。

画廊每张卡片都可以按需请求追踪编译，结果按卡片缓存到当前页面会话；首次点击按钮时编译，
之后切换联动复用缓存。追踪编译含裁切、阴影与 `each` 的卡片都按层输出对应属性；关闭联动恢复
数据文件中的普通 SVG。带数据的卡片同时把 `data` 传给 `hxs_compile_traced_with_data`。

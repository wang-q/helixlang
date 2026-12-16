# HelixLang：在线编译 + 画廊

一个页面、四个视图，顶部导航切换：

| 视图 | 内容 |
| --- | --- |
| 在线编译 | 左边写 `.hxs`，右边出图；编译器是 wasm，代码不出本机 |
| 画廊 | `docs/topics/` 里 142 组「代码 + 图」的对照 |
| 横评 | 5 类图形 × 直接 SVG / TikZ / helixlang 三方对照 |
| 代码量 | 4 个案例 × SVG / helixlang，比源码行数与字符数；案例一的两份源码直接并排铺开 |

纯静态：`index.html` / `styles.css` / `shell.js` / `theme.js` / `app.js` / `play.js` / `play-worker.js` /
`data.js` / `compare-data.js` / `compare.js` / `size-data.js` / `size.js` / `hxswasm.wasm` /
`fonts/`（品牌字标一个 woff2，7 KB）/ `icons/`（浏览器标签图标，来自 `assets/logo/web/`），
没有框架、没有构建步骤、没有后端。顶栏的标志直接内联在 `index.html` 里，来源见 `assets/logo/guidelines.md`。

## 本地看

`file://` 下没有编译器——`fetch` 取不到 `hxswasm.wasm`。起个本地服务：

```console
$ cd docs/gallery
$ python -m http.server 8000
```

然后打开 `http://localhost:8000/`。`file://` 下图库照样能看，编辑器会直接说明为什么编不了。

## 重新生成数据（从仓库根目录运行）

图不是重新画的，是从 Markdown 里抽出来的——`docs/topics/*.md` 仍是唯一真相：

```console
$ python docs/gallery/tools/gallery.py --src docs/topics
$ python docs/gallery/tools/gallery.py --src docs/topics --check     # 只校验，不写文件
```

`--check` 在代码块数与图数不相等时返回非零退出码，可以挂 CI。改了 `docs/topics/` 之后要重跑，
否则画廊里的图和文档会对不上。

## 站点怎么来的

这个目录就是 GitHub Pages 的发布源，不需要单独开仓库：

```text
仓库 Settings → Pages → Source: Deploy from a branch
Branch: main    Folder: /docs
```

`docs/.nojekyll` 必须留在 `docs/` 根目录（不是本目录）——它让 Pages 跳过 Jekyll，
直接发布静态文件。少了它，构建会卡在 `Build with Jekyll` 那一步，deploy 永远不执行。

站点地址：`https://<owner>.github.io/helixlang/gallery/`。

## 地址与视图

`shell.js` 只认 hash，`index.html` 里四个 `<section class="view">` 靠它切换：

| hash | 结果 |
| --- | --- |
| （空）/ `#play` | 在线编译，默认示例 |
| `#compare` | 横评 |
| `#play/<fig id>` | 在线编译，载入那张图的代码（卡片上的「编辑器」就是它） |
| `#gallery` / `#gallery/<slug>` | 画廊，全部 / 某个主题 |
| `#gallery/<slug>/<fig id>` | 画廊，定位并框出某张图 |
| `#size` | 代码量 |
| `#<slug>` / `#<slug>/<id>` | 旧链接的兼容写法，等同上面两条 |

wasm（6.1 MiB）只在第一次进「在线编译」时取，落在画廊页不会白白下载。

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

`play.js` 里的 `highlightHelix()` 只做词法：注释、字符串、数字、语句名、属性名、`$变量`。**不解释语义**——
`fill=bg` 里的 `bg` 是颜色还是长度要查符号表，那是编译器的事；在这里猜错会把画错的行显示成对的。

实现是两层叠在一起：`<pre class="hl">` 在下画颜色，`<textarea>` 在上只留光标与选区
（`color: transparent` + `caret-color`）。所以**两层的字体、行高、内边距、制表位、换行规则
必须完全一致**，差一项就会整列错位；这几项在 `styles.css` 里由 `#src, .hl` 共享一条规则，
不要单独给某一边加 padding 或 font。滚动的同步在 `play.js` 的 `syncHighlight()`。

两个已知的坑，都已在代码里处理：

- 源码以换行结尾时 `<pre>` 不会多出一行，`textarea` 会——`highlight()` 补一个换行对齐。
- 属性名的判定要回看后面有没有 `=`：`style axis = …` 里的 `style` 是语句，
  `style=slice` 里的 `style` 是属性。只看词本身分不出来。

颜色全部是 CSS 变量（`--tok-w/k/n/s/v/c`），深浅主题各一套，切换时不需要重画。

同一套着色器也用在**画廊卡片**的代码上（`app.js` 的 `cardHTML`）：卡片里是一行一行算的，
因为字符串和注释都不跨行；这样就不必把整段 HTML 再按换行切开，那才是容易切坏的地方。

它挂在 `window.HelixHL` 上，所以 **`play.js` 必须排在 `app.js` 前面**——画廊首屏渲染时就要用。
`index.html` 里的加载顺序是有意的：`shell` → `theme` → `data` → `play` → `app`，别按字母顺手排。

## 在线编译

编辑器把 `.hxs` 编成 SVG：`play.js` 异步编译 wasm 模块，再把它交给 `play-worker.js` 实例化和运行。
wasm 编译在 Web Worker 里执行，页面线程可以继续编辑和导航；发起新编译时会终止尚未完成的旧任务，
用同一份已编译 wasm 模块启动新 worker。返回后的 SVG 仍在页面线程处理和显示。没有后端，代码不出本机。ABI 提供
`hxs_alloc` / `hxs_compile` / `hxs_compile_traced` / `hxs_compile_with_data` /
`hxs_compile_traced_with_data` / `hxs_free`，返回值是 `[u32 长度][UTF-8 JSON]`，
约定写在 `skills/helixlang/maintain/wasm/src/lib.rs` 里。

- wasm 文件只取一次，后续编译都在本地运行。同步编译调用不占页面线程；若输入变化后旧编译仍在运行，
  下一个编译请求会终止旧 worker，避免排队处理过期源码。
- 模块带着 wasm-bindgen 的导入（`__wbindgen_placeholder__` 等，由依赖树里的 js-sys / web-sys
  带进来），而 ABI 本身是纯 C。`play-worker.js` 用两个存根命名空间满足导入；编译路径不会调用
  JS 互操作函数。实例化或编译出错时会在页面上报出来。
- 数据包是一段受限 JSON：`{"tables":{"名字":"TSV 文本"},"vars":{…}}`。`tables` 用
  `helixlang::table::read` 读成 `$名字:字段`；`vars` 里数字是 `Var::Num`、字符串是 `Var::Text`，
  数组按元素推断为数列、文字列、`[x,y]` 点列或记录列，`{"word":"accent"}`、`{"point":[x,y]}`、
  `{"polyline":[[x,y],…]}` 单独标出这几类。`docs/topics/` 里某页旁边放同名 `.tsv`
  （如 `paths.tsv`），`gallery.py` 会把这张表挂在该页每张卡片的 `data` 上；画廊与在线编译器
  据此调用 `hxs_compile_with_data`，不传数据时仍走原来的入口。没有提供数据的图里，
  `$变量` 会按字面量画出来——所以文字、公式里 **不能** 放"会被替换的数字"。默认示例因此刻意
  写成：`r` 和 `deg` 各只有一个来源（两行 `let`），文字里不出现任何数字，公式用 `\theta`
  而不是写死 `42^\circ`。早先那版把 35 同时写在 `let deg`、公式和提示语里，只有一处驱动几何，
  改错地方就成了"只变文字"。
- 工具条上的「实时」开关：开着时每敲一次键重编译（防抖 200 ms）；关掉后只在点「编译」或
  按 `Ctrl+Enter` 时编译，改动未编译期间底部状态条会亮一个 `未编译的改动`，编译按钮转为实心。
  偏好存在 `localStorage`，关一次就记住。
- 卡片上的「编辑器」把那张图的代码带进在线编译：`#play/<fig id>`。反过来，编辑器里的
  「来自 …」是一个链接，跳回 `#gallery/<slug>/<fig id>`。

输出与本地编译器一致：141 张专题图逐字节比过，**零差异**。规则页
`docs/topics/README.md` 另有一段结构示例，SVG 是占位、不参与比对；`tests/topics.rs` 单独检查它能编译。

重新生成 wasm 使用本仓库的 `skills/helixlang/maintain/wasm/`，从仓库根目录运行：

```console
$ cargo build --release --target wasm32-unknown-unknown --manifest-path skills/helixlang/maintain/wasm/Cargo.toml
$ node skills/helixlang/maintain/verify_golden.mjs --wasm target/wasm32-unknown-unknown/release/hxswasm.wasm
$ cp target/wasm32-unknown-unknown/release/hxswasm.wasm docs/gallery/
$ cp target/wasm32-unknown-unknown/release/hxswasm.wasm skills/helixlang/bin/
```

两处使用相同产物。工具链与构建细节见[维护说明](https://github.com/wang-q/helixlang/blob/main/skills/helixlang/maintain/README.md)。

换文件之前先跑一次逐字节比对——wasm32 的 libm 与系统 libm 在极少数输入上差最后一位，
虽然这次 141 张全过，但那是实测结论，不是保证。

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

画廊每张卡片都可以按需请求追踪编译，结果按卡片缓存到当前页面会话；首次点击按钮时编译，
之后切换联动复用缓存。追踪编译含裁切、阴影与 `each` 的卡片都按层输出对应属性；关闭联动恢复
数据文件中的普通 SVG。带数据的卡片同时把 `data` 传给 `hxs_compile_traced_with_data`。

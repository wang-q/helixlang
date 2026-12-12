# HelixLang 画廊

`docs/topics/` 里全部「代码 + 图」的对照浏览页，页首带一个在浏览器里直接编译 `.hxs` 的编辑器。
纯静态：`index.html` / `styles.css` / `app.js` / `play.js` / `data.js` / `hxswasm.wasm`，
没有框架、没有构建步骤、没有后端。

## 本地看

`file://` 下没有编译器——`fetch` 取不到 `hxswasm.wasm`。起个本地服务：

```console
$ python -m http.server 8000
```

然后打开 `http://localhost:8000/`。图库部分在 `file://` 下也能看，只是编辑器会提示加载失败。

## 重新生成数据

图不是重新画的，是从 Markdown 里抽出来的——`docs/topics/*.md` 仍是唯一真相：

```console
$ python tools/gallery.py --src ../topics
$ python tools/gallery.py --src ../topics --check     # 只校验，不写文件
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

## 在线编译

页首的编辑器把 `.hxs` 编成 SVG：`hxswasm.wasm` 用 `WebAssembly.instantiate` 加载，
没有后端，代码不出本机。ABI 是三个 C 函数——`hxs_alloc` / `hxs_compile` / `hxs_free`，
返回值是 `[u32 长度][UTF-8 JSON]`，约定写在生成它的 `wasm/src/lib.rs` 里。

- 体积 4.7 MB（gzip 后 1.7 MB）。页面先画图库，再在 `setTimeout` 之后开始取 wasm，
  之后全在本地跑。实测：一行的小图 0.12 ms，`docs/tutorials/01` 那张大图 5.2 ms，
  所以每敲一个字都能重画，不必按按钮。
- 模块带着 wasm-bindgen 的导入（`__wbindgen_placeholder__` 等，由依赖树里的 js-sys / web-sys
  带进来），而 ABI 本身是纯 C。`play.js` 用两个存根命名空间糊过去——那些导入只服务于 JS
  互操作路径，这个 ABI 不走。真走到会抛异常并在页面上报出来，不会静默出错。
- `$变量` 不会被替换（传的是 `Vars::new()`），会按字面量画出来。
- 卡片右上角的「编辑器」把那张图的代码带进页首的编辑器：`#play/<fig id>`。

输出与本地编译器一致：拿 `docs/topics` 里的 140 张能编译的图逐字节比过，除尾部换行外**零差异**。
唯一的例外是 `docs/topics/README.md` 里的片段（`point (60, 60) dot;`，缺 `name=`），
那段从未被 `tests/topics.rs` 编译过，原生编译器同样报错。

重新生成 wasm（那个工程不在本仓库内）：

```console
$ cd <wasm 工程>
$ cargo build --release --target wasm32-unknown-unknown
$ cp target/wasm32-unknown-unknown/release/hxswasm.wasm <repo>/docs/gallery/hxswasm.wasm
```

换文件之前先跑一次逐字节比对——wasm32 的 libm 与系统 libm 在极少数输入上差最后一位，
虽然这次 140 张全过，但那是实测结论，不是保证。

## 交互做到哪一步

| 档 | 粒度 | 状态 |
| --- | --- | --- |
| L0 | 鼠标进代码块 → 整图发亮；反之亦然；点击可锁定 | 已生效 |
| L1 | 一行代码 ↔ 一组图形元素 | 未做，需要手工映射（限小图） |
| L2 | 全部图的行级联动 | 未做：编译器不输出元素与源码行的对应关系 |

L1 与 L2 的前提见仓库外的实现计划文档。

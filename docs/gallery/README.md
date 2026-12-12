# HelixLang 画廊

HelixLang 项目 `docs/topics/` 里 141 组「代码 + 图」的对照浏览页。纯静态：三个文件
（`index.html` / `styles.css` / `app.js`）加一份 `data.js`，没有框架，没有构建步骤，
没有后端。

## 本地看

直接双击 `index.html` 即可（脚本用经典 `<script>`，不走 `fetch`，`file://` 下也能跑）。
也可以起个本地服务：

```console
$ python -m http.server 8000
```

## 重新生成数据

图不是重新画的，是从 Markdown 里抽出来的——`docs/topics/*.md` 仍是唯一真相：

```console
$ python tools/gallery.py --src ../helixlang-main/docs/topics
$ python tools/gallery.py --src ../helixlang-main/docs/topics --check   # 只校验，不写文件
```

`--check` 在代码块数与图数不相等时返回非零退出码，可以挂 CI。

## 发到 GitHub Pages

```console
$ git init
$ git add .
$ git commit -m "gallery: first build"
$ git remote add origin git@github.com:<你的账号>/helixlang-gallery.git
$ git push -u origin main
```

然后在仓库的 Settings → Pages：Source 选 `Deploy from a branch`，分支 `main`，
目录 `/ (root)`。几十秒后访问：

```text
https://<你的账号>.github.io/helixlang-gallery/
```

两点说明：

- 仓库根目录的 `.nojekyll` 必须留着。没有它，以 `_` 开头的文件会被 Jekyll 忽略。
- 本目录没有 `_` 前缀的文件，但留着它省得以后改名时踩坑。

## 交互做到哪一步

| 档 | 粒度 | 状态 |
| --- | --- | --- |
| L0 | 鼠标进代码块 → 整图发亮；反之亦然；点击可锁定 | 已生效 |
| L1 | 一行代码 ↔ 一组图形元素 | 未做，需要手工映射（限小图） |
| L2 | 全部 141 组行级联动 | 未做，需要编译器输出 sidecar 映射 |

L1 与 L2 的前提见 `../画廊与教程-实现计划.md` 的 §4。

## 在线编译（play.html）

`play.html` 在浏览器里把 `.hxs` 编成 SVG：`hxswasm.wasm` 用 `WebAssembly.instantiate` 加载，
没有后端，代码不出本机。ABI 是三个 C 函数——`hxs_alloc` / `hxs_compile` / `hxs_free`，
返回值是 `[u32 长度][UTF-8 JSON]`，约定写在生成它的 `wasm/src/lib.rs` 里。

- 体积 4.7 MB（gzip 后 1.7 MB），进页面即开始加载，之后全在本地跑。实测：一行的小图 0.12 ms，
  `docs/tutorials/01` 那张大图 5.2 ms，所以每敲一个字都能重画，不必按按钮。
- 模块带着 wasm-bindgen 的导入（`__wbindgen_placeholder__` 等，由依赖树里的 js-sys / web-sys
  带进来），而 ABI 本身是纯 C。`play.js` 用两个存根命名空间糊过去——那些导入只服务于 JS
  互操作路径，这个 ABI 不走。真走到会抛异常并在页面上报出来，不会静默出错。
- `$变量` 不会被替换（传的是 `Vars::new()`），会按字面量画出来。
- 从画廊的任意卡片点「编辑器」可以带着那张图的代码进来：`play.html#<fig id>`。

重新生成 wasm（那个工程不在本仓库内）：

```console
$ cd <wasm 工程>
$ cargo build --release --target wasm32-unknown-unknown
$ cp target/wasm32-unknown-unknown/release/hxswasm.wasm <repo>/docs/gallery/hxswasm.wasm
```

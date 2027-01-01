# 维护：从 helixlang 仓库重新生成这份 skill

Release 的 `helixlang-skill.zip` 自带 `bin/hxswasm.wasm`。源码检出后需按第 2 节构建。规范在
`references/spec/`，模板与金样在 `templates/`。只有下面几种情况才来这里，并且都要一份 helixlang 仓库。

这份 skill 在仓库里的位置是 `skills/helixlang/`。下面的命令都在**仓库根目录**下跑。

仓库按这个次序找：`--src` → `$HELIXLANG_SRC` → skill 所在的仓库（往上两层）→ 往上两层旁边的
`helixlang-main`。示例图（`templates/ex-*`）不在上游仓库里：给了 `--examples` / `$HELIXLANG_EXAMPLES`、
或仓库里有含 `.hxs` 的 `examples/` 时从那里重抄；都没有（空目录也算没有）就保留 skill 里现有的 `ex-*` 不动。

## 1 上游改了文档或规范 → 重新生成

```console
$ python skills/helixlang/maintain/extract.py --check     # 先看有没有漂移
$ python skills/helixlang/maintain/extract.py             # 重写 templates/、references/keys.md、palette.md、spec/
$ python tools/package_wasm.py                          # 核对模板和金样，验证独立安装
```

生成和检查 `references/palette.md` 都需要 Cargo。脚本在源码仓库运行
`cargo run --quiet --locked -p helixlang-figure --example palette`，用锁定的 HelixDraw 取得颜色名和 SVG 色值。
打包时用 WASM 逐色绘图核对。使用已安装的技能包无需 Cargo。

`references/syntax.md`、`diagnostics.md` 和 `pitfalls.md` 由人工维护。规范的章节、示例或报错有变化时，
逐项核对这三份速查。选项表和模板索引里的行号由脚本更新。

`docs/spec/README.md` 按主题列出分册。新增或重命名时，在目录里用相对链接指向相应的 `.md` 文件。
提取前核对分册和目录。`--check` 还会列出 `references/spec/` 里缺少来源的旧分册，脚本保留这些文件。
确认新分册和引用都已迁移后，删除对应的旧副本，再运行 `--check`。

随包的 `references/spec/` 包含总规范、函数索引、规范目录、各分册和 `docs/spec/` 下的 TSV。
分册与同名表格相邻，例如 `chart.md` 和 `chart.tsv`。总规范和函数索引中需要改指随包资料的教程链接由
`SPEC_REDIRECTS` 处理。分册中未打包的设计依据、图形指南、数据分析案例和测试链接指向上游仓库。

编号模板按 `extract.py` 的 `TARGETS` 排列。规范分册、图形指南和数据分析案例的带图示例用文件名和 `<!-- fig 名字 -->` 定位，
没有配图的示例用能唯一匹配代码块的片段定位。改写示例后若匹配不到或匹配到多处，脚本会报错。
随包的示例 SVG 用于离线核对。`--check` 直接比对 `tests/golden/topics.tsv` 中相应图稿的 SHA-256。
新增模板或改变成图后，先更新[插图清单](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/figures.md#更新页面和画廊)并运行 `cargo build --locked --bin hxs`，
再运行提取脚本。缺失或变化的 SVG 由本机编译器重画，摘要一致后才写入模板目录。

新增模板放在表尾即可保留原编号。`templates/index.json` 的 `statements` 与画廊共用
`tools/gallery.py` 的 `statements_of`，记录指令、绑定与图形构造函数。
`tools/selftest.mjs` 还会检查索引，并按行号核对选项表与规范中的内容。

## 2 构建和分发

在 Git 工作区中使用 Python 3.9 以上、Node 22 以上和满足根目录 `Cargo.toml` 的 Rust 工具链。
新增的站点或 skill 文件先用 `git add` 加入索引。脚本按索引选文件，读取工作区内容。

```console
$ rustup target add wasm32-unknown-unknown
$ python tools/package_wasm.py
```

输入适配器的本机测试用 `cargo test --locked --manifest-path skills/helixlang/maintain/wasm/Cargo.toml`。
打包脚本按 `maintain/wasm/Cargo.lock` 构建一次，核对画廊插图、数据表、嵌套数组和整数精度，再重建 `target/wasm-dist/`。

| 产物 | 用途 |
| --- | --- |
| `hxswasm.wasm` | 单独下载的编译器，供 `--wasm` 或 `HXS_WASM` 指定 |
| `helixlang-skill.zip` | 解压后得到 `helixlang/`，内含同一份编译器。脚本解压到临时目录运行自检 |

`python tools/pages.py` 在构建站点时完成上面的打包步骤，将同一份编译器放入 `target/pages/gallery/`，
用网页工作线程和解包后的 skill 交叉核对。`pages.yml` 在 `main` 更新时部署 `target/pages/`。
`publish.yml` 在 `v*` 标签通过版本和测试检查后，将表中两项上传到 GitHub Release。
本地直接运行源码中的工具时用环境变量指定已构建的文件。

```console
$ export HXS_WASM="$PWD/target/wasm-dist/hxswasm.wasm"
$ node skills/helixlang/maintain/verify_golden.mjs
$ node skills/helixlang/tools/selftest.mjs
```

## 3 编译器接口

`maintain/wasm/` 是一个独立 crate。它关闭 `cli`，启用 `png` 以在 SVG 内嵌散点位图。它把 helixlang 库包成
C ABI，导出 `hxs_alloc` / `hxs_compile` / `hxs_compile_traced` / `hxs_compile_with_data` /
`hxs_compile_traced_with_data` / `hxs_free`。`_with_data` 收第二个缓冲区，内容是
`{"tables":{…},"vars":{…}}` 的受限 JSON，约定见 `wasm/src/lib.rs`。这组入口供画廊和 skill
内部使用，不承诺第三方 ABI 兼容。它的 `Cargo.toml` 用 `path = "../../../.."`
依赖仓库根目录的库，所以 skill 在 `skills/helixlang/` 时可以原地构建；放在别处就改那一行。

当前模块没有导入项。画廊和 `tools/render.mjs` 直接实例化 WASM。
升级依赖后用 `WebAssembly.Module.imports(module)` 检查导入表，重新打包后核对金样和独立安装。
发行包中的 `MATH-LICENSES.txt` 收录公式源码、符号表和字体的许可与版权声明，以及 mhchem 原文件与配套的 TeX 文件。

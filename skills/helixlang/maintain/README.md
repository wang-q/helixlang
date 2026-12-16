# 维护：从 helixlang 仓库重新生成这份 skill

用 skill 画图**不需要**这个目录，也不需要 helixlang 仓库：编译器在 `bin/hxswasm.wasm`，规范在
`references/spec/`，模板与金样在 `templates/`。只有下面几种情况才来这里，并且都要一份 helixlang 仓库。

这份 skill 在仓库里的位置是 `skills/helixlang/`。下面的命令都在**仓库根目录**下跑。

仓库按这个次序找：`--src` → `$HELIXLANG_SRC` → skill 所在的仓库（往上两层）→ 往上两层旁边的
`helixlang-main`。示例图（`templates/ex-*`）不在上游仓库里：给了 `--examples` / `$HELIXLANG_EXAMPLES`、
或仓库里有含 `.hxs` 的 `examples/` 时从那里重抄；都没有（空目录也算没有）就保留 skill 里现有的 `ex-*` 不动。

## 1 上游改了文档或规范 → 重新生成

```console
$ python skills/helixlang/maintain/extract.py --check     # 先看有没有漂移
$ python skills/helixlang/maintain/extract.py             # 重写 templates/、references/keys.md、palette.md、spec/
$ node skills/helixlang/tools/selftest.mjs                # 新模板全编得过、金样逐字节一致
```

`references/syntax.md`、`diagnostics.md`、`pitfalls.md` 是人写的，带规范行号。随包规范会把
仓库内的教程链接改指到随包的语法速查；其余内容逐字复制。`--check` 报规范漂移时，行号可能挪了，
要人工核对这三份手写参考。

## 2 上游改了编译器 → 重建 wasm

`maintain/wasm/` 是一个独立 crate：把 helixlang 库（`default-features = false`，关掉 `cli`）包成
C ABI，导出 `hxs_alloc` / `hxs_compile` / `hxs_compile_traced` / `hxs_compile_with_data` /
`hxs_compile_traced_with_data` / `hxs_free`。`_with_data` 收第二个缓冲区，内容是
`{"tables":{…},"vars":{…}}` 的受限 JSON，约定见 `wasm/src/lib.rs`。这组入口供画廊和 skill
内部使用，不承诺第三方 ABI 兼容。它的 `Cargo.toml` 用 `path = "../../../.."`
依赖仓库根目录的库，所以 skill 在 `skills/helixlang/` 时可以原地构建；放在别处就改那一行。

```console
$ rustup target add wasm32-unknown-unknown    # 国内网络：RUSTUP_DIST_SERVER=https://rsproxy.cn
$ cargo build --release --target wasm32-unknown-unknown --ignore-rust-version \
    --manifest-path skills/helixlang/maintain/wasm/Cargo.toml
```

- 仓库的 `.cargo/config.toml` 把整棵树的产物都放进根目录的 `target/`（`.gitignore` 已忽略），
  所以产物在 **`target/wasm32-unknown-unknown/release/hxswasm.wasm`**。skill 不在仓库里构建时，
  产物落在 `maintain/wasm/target/…`，那个 `target/` 由同目录的 `.gitignore` 忽略。
- `--ignore-rust-version`：仓库写的是 `rust-version = "1.97.1"`，实测 1.96.0 也编得出。
- 国内拉 crates.io 慢：在 `maintain/wasm/` 里放 `.cargo/config.toml`，把 `crates-io` 换成
  `sparse+https://rsproxy.cn/index/`（这个文件是本机偏好，别提交）。
- 产物约 6.1 MiB，原样放进 `bin/`，**不 strip**：它与画廊的 `docs/gallery/hxswasm.wasm` 是同一个文件，
  字节相同 git 只存一份。换 wasm 时两处一起换、保持相同，否则仓库里就多存一份。
- 模块会导入 7 个 wasm-bindgen shim（`ratex-svg → fontdb → web-sys` 带进来的）。编译路径一次也不碰，
  `tools/render.mjs` 用桩子接住，真被调到就抛错。新版本的导入名变了，实例化会报 `LinkError`，
  照报错改 `render.mjs` 里的 `stubs()`。

换上新产物之前，先对整份 `docs/topics` 回归，过了再替换：

```console
$ node skills/helixlang/maintain/verify_golden.mjs --wasm target/wasm32-unknown-unknown/release/hxswasm.wasm
$ cp target/wasm32-unknown-unknown/release/hxswasm.wasm skills/helixlang/bin/
$ cp target/wasm32-unknown-unknown/release/hxswasm.wasm docs/gallery/
$ node skills/helixlang/tools/selftest.mjs
```

## 3 只想确认 wasm 与上游一致

```console
$ node skills/helixlang/maintain/verify_golden.mjs   # 专题页逐字节比对；README.md 是占位图，跳过
```

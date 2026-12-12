# 交接

截至 2026-12-12。这一轮做 **0.1.0 的发布准备**，没有发版：`cargo release` 由用户自己跑。

- 两次审核（文档、代码）之后，补齐了发版需要的骨架：`Cargo.toml` 的 `repository` /
  `homepage` / `documentation`，`release.toml`（照 `clmd` / `nwr` / `pgr` 的写法），
  `CHANGELOG.md` 的空 `## Unreleased - ReleaseDate` 段，README 的 Installation 与
  「As a library」两节。
- 代码审核里能修的已修：`each` 循环变量的字节切片、`#` 后非 ASCII 的十六进制色、
  数字字面量的 `f32` 溢出、`decimals=` / `fixed=` / `pad=` 的上限、`wave=` 的采样上限、
  `arc` 的半径、`wedge` 的 `inner=`、`font=` 的字号、Newick 未收尾的引号/注释与负枝长、
  只带 `\r` 行尾的 TSV、SVG 里的控制字符、`Diag` 实现 `Error`、`math` 报错的中文前缀。
  每条都有测试。
- 文档与代码对不上的地方一并改了：`STATEMENTS` 补 `ellipse`，`KEY_NAMES` 补
  `amp` / `aspect` / `through` / `take` / `format`，`13-code-size.md` 的 03b 记数，
  `topics/README.md` 的「十几段」，`HELIXLANG.md` §2.3 的编号，`design/README.md` 的
  07/08 缺号，`.gitignore` 指向的 `docs/REFERENCE.md`。
- 验收：`cargo fmt --check`、`cargo clippy --all-targets`（零警告；Windows 增量锁的
  `os error 5` 是环境噪音）、`cargo test` 81 个 suite、1224 passed、`cargo doc --no-deps`
  无警告、`cargo package --offline` 通过。
- CI 补上了，照 `necom` / `freecell` 的写法：`build.yml`（三平台 `cargo test`、
  `cargo package`、MSRV 1.97.1），`publish.yml`（推 `v*` tag → 三个平台的
  `hxs` 二进制，Linux 走 zigbuild glibc 2.17，Windows 走静态 CRT，macOS 钉 `macos-26` +
  `aarch64-apple-darwin`），`codecov.yml`（push `main` 时 tarpaulin 上传，`CODECOV_TOKEN`
  已由用户加好），`dependabot.yml`（每周把 cargo 与 actions 各并一条 PR）。README 加了
  三个 badge。
  lint（fmt / clippy / rustdoc）**从 CI 里拿掉了**：`4605ecd` 第一次跑，runner 的 `stable`
  比本地 1.97.1 新，clippy 报出本地没有的警告，判的是工具链而不是改动；这三样只在提交前
  手工跑。第一次推到 GitHub 后要看 `msrv`、`codecov` 与 `publish` 的资产名是否如预期。
- `tips::shortening` 改成了 `pub`：兄弟仓 `helixplay` 的 `docs/DEBT.md` D1 要的就是这个口子，
  渲染端按同一个和把箭头尖放回原路径末端，不必在那边抄一份 `cut_of`。`tests/tips.rs` 加了
  一条从 crate 外读它、并与 SVG 里线的端点对账的测试。那边删 `cut_of`、跑 `--stills` 对账
  是另一件事，没动。

## 还差什么

发版本身：版本号、tag、推送，按用户自己的流程走。审核里判定「先不做」的三条留在代码里：

- 递归下降没有深度上限：几百 KB 的 `group {` / `((((` 会把栈撑爆，报 abort 而不是 `Diag`。
- `svg::to_svg` 遇到排不出的公式会静默跳过那一块（`compile` 阶段已经排过一次，实际很难触发）。
- 库的公开面还宽：`parse::Atom`、`parse::nearest`、`calc` 的内部类型都在 `pub` 里，
  0.1.0 之后收窄算破坏性改动。

`text` 语句的 `size=0` 是「不画」（`net` 靠它把字号乘成零），负数没有单独报错，保持原样。

## 判过的，别再开

上一轮那份长表在 `git show 8aa2ba9:HANDOFF.md`，判据仍在 `docs/design/06-reference-and-open.md`。
`AGENTS.md` 里「仓库没有远端」已改为「有 `origin`，不 push」。

## 材料

发布约定照 `clmd` / `nwr` / `pgr`：`release.toml` 的四条替换、`v0.1.0` 这样的 tag、
`README.md` 里的 `Current release:` 一行、`CHANGELOG.md` 的 `Unreleased` / `ReleaseDate` 两个记号。

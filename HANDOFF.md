# 交接

截至 2026-12-12。**0.1.0 已发出**（`9a205b2` 的 `v0.1.0`）：GitHub Release 三个二进制、
crates.io（18:10，MIT，lib + `hxs`，1.7 MB）、docs.rs 构建成功。之后没有新 tag。

- 0.1.0 之后合并进来两件：PR #2 `feat/gallery`（`docs/gallery/`，141 组「代码 + 图」的
  静态浏览页，`data.js` 由 `docs/gallery/tools/gallery.py` 从 `docs/topics/*.md` 抽，
  Markdown 仍是唯一真相；README 改版加 hero / pipeline 两张 SVG 与 `README.zh-CN.md`），
  与 PR #1（dependabot 的 actions 组）。
- CI 四个文件，照 `necom` / `freecell`：`build.yml`（三平台 `cargo test`、`cargo package`、
  MSRV = `rust-version` 1.97.1）、`publish.yml`（`v*` tag → 先跑测试再传三平台 `hxs`；
  Linux zigbuild glibc 2.17、Windows 静态 CRT、macOS 钉 `macos-26` +
  `aarch64-apple-darwin`，0.1.0 那次端到端跑通）、`codecov.yml`（push `main` 跑 tarpaulin，
  `--follow-exec` 才量得到 `tests/cli.rs` 的子进程）、`dependabot.yml`（每周 cargo 与
  actions 各一条 PR）。lint（fmt / clippy / rustdoc）**不进 CI**：`4605ecd` 第一次跑，
  runner 的 `stable` 比本地 1.97.1 新，报的是本地不存在的 lint，判的是工具链；这三样按
  「必须遵守」在提交前手工跑。
- `tips::shortening` 改成 `pub`（`2622f69`），是 `helixplay` 的 `docs/DEBT.md` D1 要的口子，
  那边已核对过。`tests/tips.rs` 有一条从 crate 外读它、与 SVG 里线的端点对账的测试。
  这条记在 `CHANGELOG.md` 的 `Unreleased`，不在 0.1.0 段：`git tag --contains 2622f69` 为空。

## 还差什么

- **画廊已经挂在 Pages 上**：`https://wang-q.github.io/helixlang/gallery/`，141 组，`data.js`
  287 KB，站点源是 `docs/`（没有 workflow）。根路径 `/helixlang/` 是 404，因为 `docs/` 下
  没有 `index.html`。README 里没有指向这个页面的链接，只有 About 的 Website 写着它。
- `gallery.py --check` 能从仓库根跑（`python docs/gallery/tools/gallery.py --src docs/topics
  --check`，现在通过：坐标 29 / 路径 53 / 节点 44 / 箭头 14 / readme 1），但没挂 CI；
  `data.js` 是手工生成的，改了 `docs/topics/` 它不会自己跟。
- GitHub Release `v0.1.0` 的 body 是空的，`CHANGELOG.md` 的 0.1.0 段可以贴上去。
- crates.io 与 docs.rs 上的 README 是 0.1.0 打包那份，改版要等下一次发版才跟得上。
- `codecov.yml` 本地验不了（tarpaulin 只跑 Linux，本机没 docker），第一次 push `main`
  时看那一格；`msrv` job 也还没在 GHA 上跑过。
- `tools/svg-pdf` 是独立 crate，不在 CI 里。

审核里判「先不做」的三条仍在：递归下降没有深度上限（几百 KB 的 `group {` 会把栈撑爆，
报 abort 而不是 `Diag`）；`svg::to_svg` 遇到排不出的公式静默跳过那一块；库的公开面还宽
（`parse::Atom`、`parse::nearest`、`calc` 的内部类型），0.1.0 之后收窄算破坏性改动。
`text` 的 `size=0` 是「不画」（`net` 靠它把字号乘成零），负数不单独报错，保持原样。

## 下一轮先做

把 `gallery.py --check` 挂进 `build.yml`（一条 step），别让 `data.js` 和 `docs/topics/`
悄悄走散；README 顺手补一行指向画廊页的链接。

## 判过的，别再开

上一轮那份长表在 `git show 8aa2ba9:HANDOFF.md`，判据仍在 `docs/design/06-reference-and-open.md`。
`AGENTS.md` 里「仓库没有远端」已改为「有 `origin`，不 push」。

## 材料

发布约定照 `clmd` / `nwr` / `pgr`：`release.toml` 的四条替换、`v0.1.0` 这样的 tag、
`README.md` 里的 `Current release:` 一行、`CHANGELOG.md` 的 `Unreleased` / `ReleaseDate`
两个记号。

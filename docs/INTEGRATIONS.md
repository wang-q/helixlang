# 集成配方

`hxs` 可以单独放在文档构建或 CI 的生成步骤里。`.hxs` 文件和 TSV 仍由项目维护，构建时再生成 SVG 或 PDF。

## Pandoc HTML

让 Markdown 和生成的 SVG 放在同一目录。`report/index.md`：

```markdown
# Report

![Tree diagram](tree.svg)
```

生成图和 HTML：

```console
$ mkdir -p report
$ hxs figures/tree.hxs -o report/tree.svg
$ pandoc --standalone report/index.md -o report/index.html
```

`report/index.html` 与 `tree.svg` 相邻，图片链接可直接打开。需要 PDF 文件时，可由 `hxs` 直接写出：

```console
$ hxs figures/tree.hxs --pdf -o report/tree.pdf
```

## Quarto HTML

在 `report.qmd` 中引用输出目录里的 SVG：

```markdown
---
title: "Report"
format: html
---

![Tree diagram](report-assets/tree.svg)
```

先生成资源，再运行 Quarto：

```console
$ mkdir -p report-assets
$ hxs figures/tree.hxs -o report-assets/tree.svg
$ quarto render report.qmd
```

`.qmd` 里的相对路径按项目根目录解析。

## GitHub Actions 批量生成

下面的 workflow 下载固定版本的 Linux x86_64 预编译程序，编译普通图和读取 TSV 的图，再把 SVG 作为 workflow artifact 保存。首次使用或切换版本时，将 `HXS_VERSION` 改成要用的已发布 tag。

保存为 `.github/workflows/render-figures.yml`：

```yaml
name: Render figures

on:
  push:
  pull_request:
  workflow_dispatch:

permissions:
  contents: read

jobs:
  render:
    runs-on: ubuntu-24.04
    env:
      HXS_VERSION: v0.3.0
    steps:
      - uses: actions/checkout@v7

      - name: Install hxs
        run: |
          curl --fail --location --silent --show-error \
            "https://github.com/wang-q/helixlang/releases/download/${HXS_VERSION}/hxs-x86_64-unknown-linux-gnu.tar.gz" \
            --output "$RUNNER_TEMP/hxs.tar.gz"
          mkdir -p "$RUNNER_TEMP/hxs"
          tar -xzf "$RUNNER_TEMP/hxs.tar.gz" -C "$RUNNER_TEMP/hxs"
          echo "$RUNNER_TEMP/hxs" >> "$GITHUB_PATH"

      - name: Compile figures
        run: |
          hxs figures/tree.hxs figures/primer.hxs -o out/figures
          hxs figures/coverage.hxs --data figures/coverage.tsv -o out/figures

      - uses: actions/upload-artifact@v7
        with:
          name: figures
          path: out/figures/*.svg
```

该程序包由仓库的发布 workflow 生成。输入路径和 `--data` 表名沿用本地 `hxs` 的规则；若其中一个图编译失败，命令会返回非零状态，workflow 会失败。GitHub artifact 用于下载构建结果，不会自动提交或发布到站点。

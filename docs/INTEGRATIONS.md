# 集成配方

`hxs` 可以单独放在文档构建或 CI 的生成步骤里。`.hxs` 文件和 TSV 仍由项目维护，构建时再生成 SVG 或 PDF。

## Rust 调用方直接生成图元

[分组图样例](../examples/grouped.rs)只使用公开接口。它读取[同一张表](topics/groups.tsv)，
在两个绘图区分别绘制平均 GC 含量和窗口数。运行以下命令可以生成 SVG 并与[专题图稿](topics/groups.md)比较。

```console
$ cargo run --quiet --no-default-features --example grouped > grouped.svg
$ cargo test --no-default-features --example grouped
```

使用 `compile_with` 时，`chart` 计算数据到坐标的映射，排列刻度和图例。直接生成 `Item` 时，
调用方决定这些位置，并显式指定描边颜色和线宽。`Style::default()` 的描边和填充都为空。
样例把标签中心的纵坐标减去 `字号 × Font::half()` 得到基线，横轴标题则直接给出基线。

按绘制顺序将图元传给 `figure_of`，即可沿用编译器的画框计算。使用自定义字体时改用
`figure_of_with`，排版时也要使用同一份字体。样例中的背景矩形将两幅图的总范围定为
542 × 358 个逻辑像素。测试比较两种方式的画框尺寸和完整 SVG 字节，并检查直接生成的图元能否写出 PDF。

### 绘制前测量标签与面板

`bounds_of(&items, &font)` 接受已排版的图元切片，返回逻辑像素坐标下的轴对齐包围盒。
例如先用 `compile_with_font` 排好一个两行图例，再把 `&legend.items` 和 `&legend.font` 传给
`bounds_of`，即可在组合整张图前确定留白。只量其中一行时，传入该行各段对应的切片。
`Item::Text` 与 `Item::Math` 的 `pos` 保存各段的基线锚点。旋转时还需结合 `rotate` 和字盒中心定位。

没有图元贡献范围时返回 `None`。行间的空行影响后续基线位置。缺字时预量沿用字体的估宽规则，
需要嵌入字体的写出端仍会检查字符覆盖。包围盒计入描边和箭头，忽略整幅图的 `bbox` 与 `trim`。

并排绘制两个面板时，每个 `Item::Clip` 只放本面板的数据图元，轴标题和共用图例放在两个容器之外。
裁切容器按裁切区域的几何范围计算，即使数据只覆盖其中一部分也保留整个面板。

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

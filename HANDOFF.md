# 交接

截至 2026-12-12。停在「`point` 只认一色墨」这一轮：四个墨键之外的样式键报「落不到它上面」，
`dot` 两种墨都拿掉也报错；13–17 章那本账一例未动。仓库没有远端，commit 号看 `git log -1`。

这一份只写会变的：停在哪、还差什么、下一轮先做哪一件。能画什么看 `docs/HELIXLANG.md`，
取舍的理由看 `docs/DESIGN.md`，手册那五章逐例的账看 `docs/design/09-chapter-account.md`，
接手入口是 `AGENTS.md`。

## 还差什么

- **16 章还剩 1 例**：`arrows={[bend]}` 的作用域，源码里就是一个 `...`，没有图。
- **13 章剩下的两条都判过不做**：自定义坐标系（1）、`name intersections` 的通用版（1）。
- **14 章剩下的十六项**：`insert path` / `append after command`（2）、`svg`（1）、`every to` /
  `to path=`（4）、`foreach`（1）、`let` 的路径语法（4）、属性动画（1）、`\pgfextra`（2）、
  soft path（1）。这一族大半是路径语法的机制，判法是"拿别的句子重画同样墨迹的图不算这一例
  画得出"（`09` 里写着）。
- **15 章剩下的那一例**：外部图片（`\includegraphics`，1），要一个读图的一端。
- **17 章**：`node halign header`（1，`code only` 无图）、`foreach` 自己（2）、非线性变换（1）。
- **另几个输出模型**：整页的淡出（0 例要）、动画（1）、图案库其余十五种（20 种收了 5）。
  `decorations` 的通用机制没收，`coil` 等装饰没有图要。
- **影子的 `opacity` 那句理由记错了**（零代码，下一轮就改）：`DESIGN.md`「影子」末尾与
  `HELIXLANG.md` §2.3 都写"TikZ 那边整条路径一起淡"。核过源码：preaction 在 `tikz@finish`
  的第 3 步跑（`frontendlayer/tikz/tikz.code.tex:2230`），这一句的 `opacity=` 装在
  `tikz@options` 里、第 5' 步才执行（`:2286`，键在 `:248`），所以 TikZ 的影子也不跟这一句
  自己的 `opacity=` 淡；跟着淡的只有外层作用域设下的那一层，而这里没有作用域。
- **`text` / `math` / `row` 同样吞掉笔那几类键**（同一族，`point` 这一轮已经是这个样子）：
  `text (0, 0) "x" width=4;` 与 `dash=dashed` 都不响。
- **pt 换算有两套口径**：两支画出来的尖的尺寸用代码里的 `PT`（`60×2.54/72.27`，1pt = 2.1088
  像素，与 `zigzag` / `snake` 同一个数），表里其余尖的尺寸是 `1pt = 4/3`（`src/tips.rs` 的
  注释与 `HELIXLANG.md` §3.1、09 的账都这么写）。两套差 1.58 倍，只在那两支尖上看得出来。
  要定就一起定：改表里的数会动所有金样，改代码就要重核 `zigzag` 与 `snake` 的图。
- **`point` 之外还有一处不查样式键**：不写 `dot` 的 `point` 什么都不画，四个墨键落在它上面
  也是空的，这一轮没有管（它没有画出别的东西，与"静默降级"不同）。

## 下一轮先做哪一件

影子的那句理由：零代码，改 `DESIGN.md`「影子」末尾与 `HELIXLANG.md` §2.3 各一句，再补核对
记录一行；源码行号已经量好（见上）。之后是 `text` / `math` / `row` 的笔键——要接这三句，先定
"一行字有没有面"（`text` 的 `bg=` 是面，`width=` 仍不是笔）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那几条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 147                    # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是
  `ref/pgf_3.1.12.tds/tex/generic/pgf/`（`DESIGN.md` 引它时省掉前面三段），
  CeTZ 是 `ref/cetz-0.5.3/`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。

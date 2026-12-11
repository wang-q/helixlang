# 箭头：线端与缩短

状态：已落地，做法见 [HELIXLANG.md](../HELIXLANG.md) §10.2 与「箭头样式」两节；下面「提议」那一段记的是落地之前的想法，第四节写实际取的另一条路。

现在 `arrow=` 收 TikZ 那一套样式文本（`"-Stealth"`、`"-{Stealth[length=8, open]}"`），一端最多四个尖，十种形；线端与尖分开这件事按原提议做了，但分在编译期而不是写出端。

## 参考实现

TikZ 的箭头是一个 tip，tip 记四个位置：tip end、back end、line end、visual end。`\pgf@arrow@fullname` 把线宽编进实例名，不同线宽各算一次（`pgfcorearrows.code.tex:619`）。缩短在 `\pgf@prepare@end@of@path` 里做：读 line end，加上 `shorten >`，再把路径从末端切开（`pgfcorepathusage.code.tex:332`）。tip 的形状与路径的终点是两个量。

CeTZ 的 mark 沿路径摆。`place-mark-on-path` 先算 `distance + mark.length − offset`（`src/mark.typ:322`），交给 `path-util.shorten-to` 切路径；`shorten-to` 取 `auto`、`none` 或一个数，那个数表示只缩前几个 mark（`src/mark.typ:321`）。mark 用 tip 与 base 两个锚点，方向从 tip 指向 base。

## 现在

以下是落地**之前**的样子，`svg::base` 与 `svg::head` 两个函数已删，留下是为了说明改的是哪两处。

- `src/geom.rs:101` 的 `End { tip, dir }`；`arrow_ends`（`:373`）给出尖与方向，闭合路径返回空。
- `src/svg.rs:383` 的 `arrows` 在 `tip` 上画三角；路径另写，末点仍是 `tip`。
- `head_len(width) = 6.0 + 2.0·width`（`src/geom.rs:35`），半宽是 `0.42·size`（`:31`）。

`arrow=` 只对 `line`（不闭合）、`curve`、`bend`、`arc` 开放；`stroke=none` 时写 `arrow=` 报错（`src/compile.rs:2115`）。

最后一句在后来改了：尖是它自己的一份墨，`stroke=none` 只把线拿走，只挂尖的一条路径照样画
（`DESIGN.md` 的「尖是独一份的墨」）。

## 提议

`End` 加一个 `line: P`，`arrow_ends` 同时给出 tip 与 line：

```text
line = tip − dir · (head_len(width) + shorten)
```

写出时分两处：路径的末点（`arrow=start` 时还有首点）换成 `line`，三角仍以 `tip` 为尖、`back = tip − dir·size`。`shorten=` 收进 `Style`，默认 0，可以为负。

路径切分要一个新的几何函数 `trim(path, from, to)`，按弧长切；`curve` 与 `bend` 也要用。直线与圆弧可以用 `at` 的结果重建。

## 边界

- 闭合路径：`arrow_ends` 返回空，`arrow=` 在编译期已经报错（`src/compile.rs:2019`），`shorten` 没有作用。
- 两个头长超过路径：两个三角叠在一起。按不静默降级，报错并给出路径长度与两个头长。
- 零长路径：写 `arrow=` 报错（`src/compile.rs:2094`），不写就什么也不画。
- 端点写在形状名上：`trim_ends`（`src/compile.rs:1704`）已经把点挪到边界，`line` 再退一个头长，两处互不冲突。
- `(名字,t)` 量原路径的弧长，不随 `shorten` 变；`t=1` 落在 `tip`，不落在 `line`。

## 影响

原以为金样都会变。实际没有：**实心尖不裁线**，路径一个数不动，`primer.svg` 逐字节仍是原样。只有空心的尖（`open`，以及本来就不带面的 `>` `|` `[` `Hooks`）把两端各退 `Σlength + Σsep − 末支 inset`，而那时路径本来就是空心的，没有金样依赖它。

## 落地

提议里有三处没照做。

**分在编译期，不在写出端。** `End` 没加 `line`，`arrow_ends` 也没同时给两个点。`compile.rs` 的 `push` 是所有图元进 IR 的唯一入口，`shortened(item)` 在那里按 `tips::shortening` 改首末点：`Line` 改两个端点（沿端点朝内挪，夹在 `len·0.999` 里防翻），`Curve` 平移末两个 / 首两个控制点，`Arc` 把长度折成角度、留 `1e-3` 度不翻 sweep，`Item::Path` 只改第一段与最后一段。写出端因此不必知道"线该停在哪"，`svg` 里也不再有一份几何。

**没有 `trim(path, from, to)`。** 四个 `Item` 各自的端点是解析式，改端点不必按弧长切路径：弧按半径换算角度就够，曲线挪控制点就够。

**没有 `shorten=`。** 提议里的 `shorten` 是给手写的偏移留的，而"退多少"现在是每支尖自己的 `inset`（TikZ 的 `line end` 与 `tip end` 之差）。要手写偏移的地方仍是坐标的事，不加键。

一处提议之外的：空心的尖退完线以后，`svg::arrows` 拿到的端点是裁过的，尖会被摆到线的**里面**去。所以 `arrows()` 先算一次 `tips::shortening`，把端点沿方向推回去，尖才落在"路径原来结束的地方"；这条与"实心推回 0"是同一个式子。

`tests/arrows.rs` 那三条没写：`tests/tips.rs` 的 13 条已经逐条量了线端（`stroke_end()`）与形（`points()`），其中包括 `open` 的线端、叠两个尖的间距、`harpoon` 的半支。缺的是 `dash` / `opacity` 各配一张真图，等第一张需要的图。

## 以后

- **`.`（线停在哪支尖之前）。** `-{Stealth.}` 是 TikZ 的 `line end = tip end`，现在只有 `open` 一种裁法。加它要 `Tip` 多一个布尔，`shortening` 里不扣那支的 `length`。
- **`flex` / `bend`。** 尖跟着路径弯，`tip_at` 现在只按一条直线摆。要沿切线把每支形的轮廓弯过去，等于把 `Cmd` 的直线段换成小段折线。
- **链尾（`Butt Cap` 一族）** 与 `Implies`：前者是给"粗线当箭头"用的另一组默认尺寸，后者是一支形，两者都只是在 `defaults` / `outline` 里各加一段。
- **`/.tip` 与 `tips` 库**：给一支尖起名字、不画路径只放尖。前者要 `Style` 之外的一张表，后者要一条没有几何的语句。

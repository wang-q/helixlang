# 箭头：线端与缩短

状态：提议，未实现。涉及 `src/geom.rs`、`src/ir.rs`、`src/svg.rs`。

现在 `arrow=` 把三角的尖放在路径末端，路径也画到那个尖上。实心三角把线盖住；虚线、半透明与以后要加的空心记号会把线头露出来。

## 参考实现

TikZ 的箭头是一个 tip，tip 记四个位置：tip end、back end、line end、visual end。`\pgf@arrow@fullname` 把线宽编进实例名，不同线宽各算一次（`pgfcorearrows.code.tex:619`）。缩短在 `\pgf@prepare@end@of@path` 里做：读 line end，加上 `shorten >`，再把路径从末端切开（`pgfcorepathusage.code.tex:332`）。tip 的形状与路径的终点是两个量。

CeTZ 的 mark 沿路径摆。`place-mark-on-path` 先算 `distance + mark.length − offset`（`src/mark.typ:322`），交给 `path-util.shorten-to` 切路径；`shorten-to` 取 `auto`、`none` 或一个数，那个数表示只缩前几个 mark（`src/mark.typ:321`）。mark 用 tip 与 base 两个锚点，方向从 tip 指向 base。

## 现在

- `src/geom.rs:101` 的 `End { tip, dir }`；`arrow_ends`（`:373`）给出尖与方向，闭合路径返回空。
- `src/svg.rs:383` 的 `arrows` 在 `tip` 上画三角；路径另写，末点仍是 `tip`。
- `head_len(width) = 6.0 + 2.0·width`（`src/geom.rs:35`），半宽是 `0.42·size`（`:31`）。

`arrow=` 只对 `line`（不闭合）、`curve`、`bend`、`arc` 开放；`stroke=none` 时写 `arrow=` 报错（`src/compile.rs:2115`）。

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

默认缩进以后，带箭头的金样都会变：路径 `d` 的末点变了。视觉上只有虚线、半透明与空心会不同；不透明的实心三角下，旧线与新线都被盖住。

`tests/arrows.rs` 补三条真图：`dash=` 加箭头、`opacity=0.5` 加箭头、`arrow=both` 的短边。

## 以后

空心三角、bar、点各是一组定位点。记号做成一张表：每种给 tip、line、base、半宽与填充规则；`arrow=` 取表里的名字，`size=` 与 `shorten=` 作用于那几组点。语法不变，只改 `svg::head` 的分派。

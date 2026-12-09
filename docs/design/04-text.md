# 字宽与折行

状态：记录。折行等 `row`；这一篇只记形状与理由。

## 现在

`src/font.rs` 从字体字节读 `head`、`hhea`、`cmap`、`hmtx`，字号乘步进得宽；`width($一句话, 字号)` 在算式里能取到这个数（[HELIXLANG.md](../HELIXLANG.md):925）。`sans` 与 `serif` 各四切面，读 TTF；`mono` 的步进仍是常数（`src/font.rs:467` 起）。缺字退回 0.55em（ASCII）或 1em（其余）。不做字偶距，宽是步进之和。

`text` 的宽度是量出来的结果，不是输入：换行由作者写 `\n`，一段里换色、加粗、倾斜由 `[字]{…}` 写。按宽度折行没做，[HELIXLANG.md](../HELIXLANG.md):463 与 [DESIGN.md](../DESIGN.md):530 都写了理由：要先有 `row`，中文还要一张避头尾表。

## 参考实现

TikZ 的 node 盒子由 TeX 排。`text width` 把盒宽定成一个长度（`tikz.code.tex:1132`），断行交给一个 `minipage`（`:3888`）；`inner sep`、`minimum width` 在盒子外面再加一圈。盒子的宽是排版的输入，高度是排版的输出。

CeTZ 的内容由 Typst 排，`std.measure` 量出宽高（`src/canvas.typ:198`、`src/draw/shapes.typ:1082`）；内容本身可以是一段有 `width` 的 block，断行由 Typst 做。

两边都是先排版、再量盒子，最后从盒子算锚点。我们现在的顺序是反的：先量字，再由字撑开盒子（`text` 的 `bg=` 与形状的 `text=`），所以宽度只能是结果。

## 如果要折行

一个最小的形状，不改 `text` 现在的语义：

```hxs
text (100, 200) "……" text width=180 align=left;
```

`text width=` 是段落宽度；`align=` 取 `left`、`center`、`right`，默认 `left`，决定每行在段落里的位置，不改变 `anchor=` 对整块的定位。键名不能叫 `width=`，那个已经是描边宽度。

断行只在空格与中文的任意字之间。一个词比段落还宽时报错，错误里给那个词与它的宽度。标点落在行首这一版不管，避头尾表是第二步。

这个形状要等 `row`：一句话里夹公式时，断行落在“文本段与公式段之间”还是“公式内部”，现在说不清。[DESIGN.md](../DESIGN.md):530 把 `row` 放在前面，理由在这里。

## 现在能做的

- `width()` 与 `text` 的宽度已经同源，盒子与下一句的起点不会差一个字。
- 缺字只影响非 ASCII 的拉丁字母（内置子集只有可打印 ASCII）。`Font::measured` 可以拿来做检查，测试里已经用它保证 ASCII 都在字面里。
- 字偶距的误差在千分之几个 em；一行 16 号字十几个字母，差不到一个像素。要更准就要带一个 shaper，那是另一个量级的依赖。

## 结论

折行不做，直到 `row` 出现。字宽这部分已经按字体字节走；余下两处（等宽的常数、缺字估计）各有测试兜底，不需要现在动。

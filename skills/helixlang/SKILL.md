---
name: helixlang
description: Write, compile and review HelixLang figure sources (`.hxs`) — the declarative DSL that compiles to SVG with real LaTeX math typesetting, a TikZ replacement whose syntax is incompatible with TikZ. Use when the user mentions HelixLang, `.hxs`, the `hxs` compiler, or wants a vector figure typeset from a text language instead of hand-drawn SVG — axes, geometry, charts, heatmaps, flowcharts, state machines, trees, petri nets, pathways, annotated schematics, info cards. Also use when an `.hxs` file fails to compile, or when teaching this language. Self-contained: the compiler ships as wasm inside the skill (`tools/render.mjs`, Node ≥ 22), so a figure is written, compiled to SVG, screenshotted and fixed in one loop on any machine, without the HelixLang repo or a Rust toolchain.
---

# HelixLang 作图

HelixLang 用几行声明式文字描述一张图，编译成 SVG：坐标是算出来的，公式由 ratex 排成路径，
中文写在字符串里，不需要 LaTeX。语法与 TikZ **不兼容**——TikZ 的命令与习惯一个都不能照搬。

下文的 `<skill>` 指这份 `SKILL.md` 所在的目录。命令都写成绝对路径去调，工作目录留在用户的项目里，
出的 `.svg` / `.png` 落在 `.hxs` 旁边。

## 这份 skill 能做什么、不能做什么

| | |
| --- | --- |
| 能 | 写出 `.hxs`；**真的编译出 SVG**（编译器是随 skill 带的 wasm，与上游逐字节一致）；按诊断改错；截图看效果；查键、颜色、锚点、规范原文 |
| 不能 | 判断「好不好看」只能靠截图 + 人眼；`--data` 可传多张 TSV，其他输入走 `render.mjs` 导入接口 |
| 因此 | 循环是：写 → 编译 → 读诊断 → 截图 → 改。**编过 ≠ 画对 ≠ 好看**，三件事分开说 |

**需要**：Node ≥ 22。截图另要本机有 Chrome / Edge / Chromium（没有就只能交 SVG）。
第一次在一台机器上用，或者 skill 刚搬过家，先跑一次：

```console
$ node <skill>/tools/selftest.mjs     # Node 版本、wasm、全部模板编译、金样逐字节、浏览器
```

## 工具

| 命令 | 做什么 |
| --- | --- |
| `node <skill>/tools/render.mjs fig.hxs` | **编译**：写出 `fig.svg`，打印 `宽×高 元素数`；出错按 `文件:行:列  消息` 打印，退出码 1 |
| `node <skill>/tools/render.mjs fig.hxs --json` | 机器可读：`{file, ok, svg, w, h, diagnostics[]}` |
| `node <skill>/tools/shot.mjs fig.hxs` | 编译 + 截图：`fig.svg` 与 `fig.png`（默认 2 倍）；也收 `.svg`。`--scale 1`、`-o`、`--browser 路径` |
| `node <skill>/tools/lint.mjs fig.hxs` | 启发式预检（不是编译器）：`#` 注释、单位、TikZ 命令、字上写 `fill=` 之类 |
| `node <skill>/tools/selftest.mjs` | 环境自检，见上 |

`render.mjs` 与 `shot.mjs` 会在写入前拒绝覆盖输入或重复的输出路径；截图的中间 SVG 也参与检查。

用户本机若自己构建了原生 `hxs`，也可以用：`hxs fig.hxs`、`hxs fig.hxs -o out/fig.svg`、
`hxs fig.hxs --data t.tsv`。两者出图一致。

## 五步流程

### 1 先分类

| 用户要的 | 你做什么 |
| --- | --- |
| 画一张新图 | 走 2–5 |
| 改已有的 `.hxs` | 先读它，只改必要的语句；保住原有风格与命名；改完照样编译 |
| 报错求助 | 先自己用 `render.mjs` 编一遍拿到完整诊断，再走 `references/diagnostics.md`，按 `行:列` 定位，不要重写整份文件 |
| 讲语法 | 走 `references/syntax.md`，每条结论带规范行号；要引原文就读 `references/spec/HELIXLANG.md` 那一行 |

### 2 找模板，不要从零写

`templates/index.json` 是索引：`covers` 说它演示什么，`statements` 列出用到的语句，`lock` 说可信度：

| `lock` | 文件 | 是什么 |
| --- | --- | --- |
| `golden` | `NN-*.hxs` + 同名 `.svg` | 专题里的短例子，上游逐字节核对 `.svg` |
| `spec` | `NN-*.hxs` | 规范里的例子，编得过，出图没有锁定 |
| `tutorial` | `full-*.hxs` | 上游教程的整份版面：标题 + 图 + 信息卡 + 分层 |
| `example` | `ex-*.hxs` | 按门类的整图：几何、柱状图、热图、流程图、状态机、甘特、公式、装饰、网络、表格、仪表盘、通路图、谱系树、时间轴…… |
| `see-also` | — | 没有单独小例子的语句，指到用了它的整图或规范行号 |

起图顺序：先在 `example` / `tutorial` 里挑**门类**最近的一份抄结构改数，再按 `golden` 小例子加语句。
空文件从零写是最后手段。

### 3 写文件

- 先读 `references/pitfalls.md`：都是实测出来的坑，大部分编译器不报。
- 一条语句只做一件事；坐标能算就别手算成一堆常数。
- 一次取点直接调用函数。连续取点用 `|` 按计算顺序写，见[用管道放置标注](templates/34-pipe.hxs)。几处共用的点用 `as` 绑定。
- 要复用同一段文字的位置和样式时，用 `text(位置,正文)` 构造图元，`draw` 每次画一个，见[复用文字图元](templates/35-draw.hxs)。
- 先骨架（`bbox` / 底色 `rect` / 坐标系），再主体，最后标注与信息卡。
- 层次用 `layer`，不要靠语句先后硬压（后者能用，但读者猜不到意图）。层号从 0 连续加。
- 用 `250 as @cx;` 绑定圆心的横坐标，后续写 `[@cx,0]` 或 `[@cx + 5,0]`。也可以直接绑定一个点，如 `[250,0] as @p;`。组内的绑定只在组内生效。
- 注释讲**为什么**（这条次序为了压住谁），不要复述语句。

### 4 验收（由硬到软，前一层不过不进下一层）

1. **编译**（必做）：`node <skill>/tools/render.mjs fig.hxs`。有诊断就按 `references/diagnostics.md` 改，
   先把全部诊断读完再动手；同一行连续两轮报错，回规范原文读边界，不要继续猜。
2. **读数**（有定位要求就做）：越界、对齐、压线看 SVG 里的数——`viewBox`、`path` 的 `d`、
   `rect` 的 `x/y/width/height`、`<text>` 的 x。SVG 的 y 已翻过一次（`viewBox="0 -H W H"`）。
3. **截图**（能截就截）：`node <skill>/tools/shot.mjs fig.hxs`，然后把 `fig.png` 读进来看：
   有没有缺东西、标签压线、箭头朝向、留白是否失衡。

`lint.mjs` 可以放在第 1 步之前当快速预检，但它不能代替编译：**lint 过 ≠ 编过 ≠ 画对 ≠ 好看**。

### 5 交付

- 给出 `.hxs` 与 `.svg`（截了图就加 `.png`）的路径、用到的模板出处、一句这张图在讲什么。
- 如实说跑到了哪一层：「已编译，800×540，132 个元素；已截图看过」或「已编译，未截图（本机没有浏览器）」。
  **没跑过 `render.mjs` 就不说「出图成功」**；跑失败了就贴诊断，不要装作成功。
- 截图里看出、但没改的问题（比如中文底框略窄）直接说出来。

## 十条铁律

每条都在 `references/syntax.md` 里有规范行号，违反其中一条基本都会编译不过或图不对。

1. 普通语句以 `;` 结尾，块语句以 `}` 收尾。文件末尾可加一个不带分号的结果表达式。注释用 `//`，`#` 留给颜色。
2. 长度用逻辑像素，1cm = 60、1mm = 6、1pt ≈ 2.11。沿直线从 a 朝 b 走 1cm，写 `toward("a","b",60)`。
3. **y 向上**。图的上方 y 更大；写出 SVG 时才翻一次。
4. 坐标分量直接写 HelixExpr 表达式，如 `[2 * @n,0]`。数组用 `each` 逐项绘图。`line`、`spline`、`curve` 能直接读取点数组。
5. `"a"` 引用图形，`@a` 读变量。`xy("a","b") | offset([10,0])` 取 a 的横坐标和 b 的纵坐标，再右移 10。路径先横后竖写 `line "a" hv "b";`，先竖后横写 `vh`。
6. **后画的压住先画的**；`layer` 是显式的摞，`clip` 只管它下面的语句且只在顶层。
7. **一条语句画一条路径**：断开就另写一句（两段各自描边，接点不是拐角），`close` 才收口。
8. **字没有笔画也没有面**：`text`/`math`/`row` 只收 `color=`/`size=`/`anchor=`/`bg=` 那一类，
   写 `stroke=`/`fill=` 直接报「has no stroke」「has no face」。
9. 用 `color=alpha("text_dim",0.4)` 设置文字的不透明度。`math` 只收 LaTeX 子集，拒绝 `\text{}`、`\color{}` 和字号命令。
   矩阵、`cases` 与 `aligned` 里用 `&` 分列、`\\` 分行，不收 `\cr`。
10. **纸由墨量出来**：一张底色的 `rect` 会顺带把纸定成那个尺寸（模板里常这么写）；要跟墨无关的固定尺寸才写 `bbox`——`bbox` 只能写**一条**，写第二条报错。

## 常用写法对照（TikZ 迁移者最容易错的地方）

| 直觉（TikZ） | HelixLang |
| --- | --- |
| `\draw (0,0) -- (1,0);` | `line [0,0] [60,0];` —— 坐标是像素，y 向上 |
| `\node at (0,0) {字};` | `text [0,0] "字" anchor=base_west;`（默认锚就是 `base_west`） |
| `\node[draw,fill=white]` | `rect [0,0] size=[40,24] fill=paper stroke=border text="字";` |
| `\foreach \x in {1,2}` | `each [1,2] as @x { … }`，可嵌套，每轮独立绑定 |
| `\clip` 当状态用 | `clip "名字";` 管**它下面**的语句 |
| `[thick]` | `width=thick`（七个命名线宽）或 `width=1.6` |
| `fill=red!20` | `fill=alpha("miss",0.2)` 在白底上叠一层 20% 不透明的红色，底色变化时效果也会变 |
| `node distance=1cm` | `spacing 60;`（或 `spacing [90,20];`） |

## 文件导航

| 文件 | 什么时候读 |
| --- | --- |
| `references/pitfalls.md` | **先读这个**：十七张图跑出来的实测坑（编译期 10 条 + 只能靠看的 7 条 + 工具坑 + 各门类最吃力的一步） |
| `references/syntax.md` | 写任何语句之前先查 §3 的语句签名表 |
| `references/keys.md` | 用不确定的键；按规范 §2.3 查取值、默认值和行号 |
| `references/palette.md` | 选颜色；28 个名字 + hex + alpha |
| `references/diagnostics.md` | 编译报错时；按消息查原因与改法 |
| `references/spec/HELIXLANG.md` | 随包规范（与上游正文一致；教程链接改指随包的语法速查）；上面几份里的行号都指这里。很长，按行号读，别整份读 |
| `templates/index.json` | 起图前找最接近的模板 |
| `tools/` | 见「工具」 |
| `bin/hxswasm.wasm` | 编译器本体，`render.mjs` 自动加载；`--wasm` 或 `$HXS_WASM` 可换 |
| `maintain/` | 只在上游更新、要重新生成或重建 wasm 时用；画图用不到，见 `maintain/README.md` |

## 已知边界

- `render.mjs fig.hxs --data t.tsv --data u.tsv` 把两张表读进 `@t` 和 `@u`，表名取文件主名。
  `each @t as @row { text [@row:x,0] @row:label; }` 用每行的 `x` 和 `label` 画一个标签。
  传入其他值时，先 `const compiler = await loadCompiler()`，再调用
  `compiler.compile(src, {vars: {x: 10, labels: ["A", "B"]}})`。图稿中用 `@x`、`@labels` 读取。
  数组里的对象按记录读取。例如 `rows: [{word: "A"}, null]` 中，`first(@rows):word` 得到 `"A"`。
  超过 JavaScript 安全整数范围的数要直接传原始 JSON 文本，例如 `compiler.compile(src, '{"vars":{"n":9007199254740993}}')`。
- **中文按 1 em 估宽**：中文标签的 `bg=` 底框可能差一两个字，只有截图看得出来。
- **`spec` / `tutorial` / `example` 模板只保证编得过**，出图没有逐字节锁定；照抄数值前先看一眼它的截图。
- 截图依赖本机浏览器；`shot.mjs` 找不到时用 `--browser` 或 `$HXS_BROWSER` 指路。

## 这份 skill 从哪儿来

- 上游是 helixlang 仓库（版本见 `templates/index.json` 的 `source_repo`）。
- 模板：`docs/topics/*.md` 的「代码 + 图」与 `docs/tutorials/*.hxs`，逐字复制，只加出处注释；
  `ex-*` 是本地画的示例图。`references/keys.md`、`palette.md`、`spec/` 由 `maintain/extract.py`
  **机械抽取**，不手写，所以不会与实现漂移。
- `references/syntax.md`、`diagnostics.md`、`pitfalls.md`：人工蒸馏 + 实测，每条结论后跟规范行号、
  源码出处或「实测」。
- 编译器：`maintain/wasm/` 这个 crate 构建出的 wasm，对上游 `docs/topics` 的金样逐字节一致。

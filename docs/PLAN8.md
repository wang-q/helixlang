# PLAN8：弧该从哪里接到形状上

> 状态：**已落地（2026-12-09）**。前七轮：`PLAN.md`～`PLAN7.md`。这一轮没有新能力，只有一处
> 一直错着的地方：**弯边接到形状上的点**。第 2 篇的图把它露了出来——最上面那个圆的两条箭头
> 斜着扎进圆的下半部，而手册里它们是横着贴上圆的左右两端的。

## 0. 结论

我们的顺序是"先按**弦**把端点裁到形状边界，再由这两个端点算控制点"（PLAN6 §3 第三条，当时
记成"故意不跟"）。TikZ 不是这样。PGF 算一条 `bend left=45` 分两步
（`tikzlibrarytopaths.code.tex:252-345`）：

1. **两端各落在"弦转过弯角"的那条射线上。** 起点沿 `弦 + out` 出去，终点沿 `弦 + in`
   进来（`out = angle`，`in = 180° − angle`，所以 `bend left=45` 是 `弦 + 45°` 与
   `弦 + 135°`）。这一步用的是 `\pgfpointshapeborder{node}{那个方向上的点}`，也就是**路径
   自己的去向**，不是"另一个端点在哪"。
2. **控制点**离这两端各 `0.3915 × 两端之间的距离`，角度还是那两个，量在一个以两端为 x 轴的
   坐标系里（`\tikz@to@compute@distance@main`）。

弦是 45°、弯角也是 45° 时，第 1 步给出的终点方向正好是 `45° + 135° = 180°` —— 圆的**正西**，
弧在那里是水平的。这就是手册里"箭头指到水平直径"的来源，也是我们那张图缺的东西。

## 1. 错在哪一行

```rust
let a = self.border_of(from, a, b);   // 朝另一个端点裁 —— 弦
let b = self.border_of(to, b, a);
let (c1, c2) = bend_controls(a, b, *lift);
```

`border_of(…, toward)` 里的 `toward` 是**另一头**。直线无所谓（弦就是切向），弧就有所谓：
`e1` 在 `w1` 的左下 45°，弦与圆交在 225°，弧却从正西进来，两者差 45°。箭头于是斜着扎进圆的
左下角，指着圆心。

顺带发现第二处：`lift` 这个参数化本身也和 TikZ 不同。PGF 的弧是"偏 45° 出去、偏 45° 进来"，
弧顶因此是 `(3/4) × 0.3915 × sin 45° = 0.2076` 个弦长；我们的 `lift` 是直接给弧顶高度，画出来的
是一条二次弧，出射角是 `atan(4 × lift / 弦)`。要让它落在正西（而不是 195°），只能换成 PGF 的
角度参数化。

## 2. 改成什么

```rust
fn bend_curve(a: P, b: P, shape_a: Option<&Shape>, shape_b: Option<&Shape>, angle: f32) -> (P, P, P, P)
```

- `phi = atan2(b − a)`；`out = angle`，`far = π − angle`。
- `p0 = shape_a.border_dir(phi + out)`，`p3 = shape_b.border_dir(phi + far)`；
  没写形状名的一端就在写的地方。
- `psi = atan2(p3 − p0)`，`d = |p3 − p0|`，`c1 = p0 + 0.3915 d · (cos(psi+out), sin(psi+out))`，
  `c2 = p3 + 0.3915 d · (cos(psi+far), sin(psi+far))`。

`Shape::border(toward)` 拆成 `border_dir(dir)` 加一层包装：`border` 是"朝那个点"，`border_dir`
是"朝那个方向"，弯边要的是后者。矩形与圆的分支一个字没动。

`bend` 的键从 `lift=` 换成 `angle=`，默认 `30` —— 那是 `\def\tikz@to@bend{30}`，`bend left`
不写角度时就是它；第 2 篇的图画的是 `bend angle=45`，所以八条弧都写 `angle=±45`。

**`curve` 不用改。** 它一直是朝相邻的控制点裁的（`border_of(&pts[3], p[3], p[2])`），那正是
TikZ 对显式 `.. controls c1 and c2 ..` 的做法（`tikz.code.tex:3230-3240`）——曲线在那一端的
切向就是"指向那个控制点"。这一轮把 `bend` 对齐到同一件事上。

## 3. 动了什么

- `src/ir.rs`：`Shape::border_dir`，`border` 变成它的一层包装。
- `src/parse.rs`：`Stmt::Bend { angle }`（原 `lift`），`angle=` 不是数就报错。
- `src/compile.rs`：`bend_curve` 取代 `bend_controls`；两个 pass 都改；`shape_named` 抽出来，
  `border_of` 用它；`KEY_NAMES` 37 项（补 `angle`）。
- `figures/primer.hxs`：`lift=24` → `angle=45`。
- `docs/tutorials/02-a-petri-net.hxs`：八条弧 `lift=±16` → `angle=±45`。
- 文档：`HELIXLANG.md`（语句表、键表、§2.4 裁边规则、两处例子、golden 历史）、
  `02-*.md` §4/§5/§12/§13、`tutorials/README.md`、`PLAN6.md` §3 补一条"已兑现"。

## 4. 测试

- 新：`tests/nodes.rs::a_bent_edge_lands_on_the_horizontal_diameter` —— 两个半径 20 的圆，
  远的一个在 45° 上方，`angle=45`：起点必须是近圆的正北 `(0, 20)`，终点必须是远圆的正西
  `(50, 70)`。弦裁会给 `(55.86, 55.86)`，差 10 个像素，一眼看得出。
- 改：`tests/arrows.rs` 三条（`lift=` → `angle=`；切向那条从 58° 改成 60°，期望 `(0.5, 0.866)`）、
  `tests/dsl.rs::bend_arcs_off_the_chord`（控制点高度 `39.15 × sin 30° ≈ 19.575`）、
  `tests/paths.rs`（弧顶 `0.2936 × 100 ≈ 20.77`）、`tests/wave.rs` 一条（`bend … wave=` 的报错
  用例）、`tests/geom.rs` 一条（它抄了 primer 的控制点，注释与数字跟着换）。

## 5. golden

`primer.svg` 动了三行：弧的控制点从 `C 125.33 -52, 162.67 -52, 200 -20` 变成
`C 119.01 -51.01, 168.99 -51.01, 200 -20`（弧顶 24 → 23.3），箭头跟着转了 2°，`A` 的
`rotate` 从 24.73° 变成 22.55°。其余四张一字未动。

## 6. 还没有的

- **`out=` / `in=` / `looseness=`**：两端各给自己的角度，`angle=` 只能画对称的弓形。
- **`edge` 一条语句挂多条边**：第 2 篇的源码是一串 `edge`，我们一条一条写，图一样。
- **`auto` / `swap` / `pos=`**：弧上的字仍要手写偏移（那两个 `2` 是 `(9, 9)`）。
- **`shorten >=`**：TikZ 那条蛇形箭头在末端收了 1mm，我们交给裁边。

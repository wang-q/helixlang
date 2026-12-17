# Rust 绘图库接口核对

独立绘图库负责数据映射、分组、统计和图例。HelixLang 接收已经定位的图元。
下表是当前调用建议，未承诺跨版本兼容。升级时用两个例子核对输出。

| 调用场景 | 建议入口 | 边界 |
| --- | --- | --- |
| 直接画图 | `Item`、`Style`、`P`、`figure_of` | 纵坐标向上，每毫米 6 个逻辑像素。使用默认样式补齐未设置的字段 |
| 字体与布局 | `Font::from_bytes`、`Face::width`、`bounds_of`、`figure_of_with` | 度量和写出使用同一份字体。空图可能没有有效面积，固定版面显式设置 `Figure.bounds` |
| 语言输入 | `compile`、`compile_with`、`compile_with_font` | 保留编译诊断。手工构造图元不会自动执行语言层的阴影、锯齿与虚线展开 |
| 矢量输出 | `svg::to_svg`、`pdf::to_pdf` | 默认 SVG 由查看器选择字体。PDF 缺字时返回错误 |
| 密集图层 | `png::render`、`png::Layer`、`png::rasterize` | 仅启用 `png` 即可。显式给出画框和图层顺序，位图不参与自动边界计算 |
| 印刷输出 | `svg::to_print_svg`、`pdf::to_pdf_with_rasters` | 插入位置对应顶层图元下标。需要标题或整图替代文字时调用 `pdf::to_pdf_with_rasters_and_metadata` |

## 集成核对

- `cargo test --example grouped` 比较同一张分组图的语言输入和 Rust 输入。SVG 和 PNG 逐字节比较，PDF 检查能否写出。
- `cargo run --example hybrid` 用同一份碱基组成数据生成纯矢量图和混合图。[印刷尺寸与图层](16-png.md)记录采样规则。
- 外部项目优先使用构造函数，避免复制整份 `Figure` 字段表。解析器、AST、源码映射与语法键表适合编辑器和语言工具，绘图数据结构无需依赖这些接口。
- `Figure.items` 和 `Figure.bounds` 可分别修改。修改图元后应重新计算自动边界，或保留调用方指定的固定画框。

## 构造路径和安排图层

以下接口接收逻辑像素坐标，见 `tests/construction.rs`。返回的 `Subpath` 可直接放入 `Item::Path`，描边与填充由调用方设置。

| 操作 | Rust 入口与边界 |
| --- | --- |
| 三点圆与弧 | `geom::circle_through` 返回圆心和半径。共线时报错。`arc_through` 在第二点分段，按顺序经过三点 |
| 插值 | `geom::bezier_through` 按两段弦长之比确定中间点的参数。`hobby` 使用单位张力和单位端点卷曲度，闭合时不重复首点 |
| 顶点 | `geom::polygon` 与 `star` 从给定角度逆时针排点，角度用度，星形另给内半径 |
| 拼接 | `geom::merge_path` 将开放子路径接成一条，间隙用直线连接，最后可选择闭合 |
| 映射 | `geom::viewport` 从数据范围和画框得到六个仿射系数。`transform_path` 同时变换端点和控制点，描边宽度不变 |
| 平面 | `geom::project_plane` 接收投影后的原点和两个基向量，适用于正交投影的任意坐标平面。透视投影和遮挡仍由 `project` 处理 |
| 排序 | `geom::layered_figure` 按有符号整数深度从小到大排序，同深度保留输入次序并合并为一层。使用内置字体 |
| 组透明度 | `png::Layer::Group` 在独立透明画布上绘制子层，再统一应用 0 到 1 的不透明度。每层嵌套增加一幅画布。可经 `png::rasterize` 嵌入 SVG 与 PDF，组内内容随之栅格化 |

图稿中的 `spline hobby`、`spline` 的 `via=` 和 `paths merge` 复用这些构造函数。保留矢量内容时使用 `group opacity=` 或 `Item::Opacity`。图稿中的 `layer` 仍按原顺序切层。

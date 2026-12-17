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

## 位图与分页

`png::Raster::from_rgba(bounds, width, height, rgba)` 接收从上到下排列的 RGBA8 行，保留原始行列数。分类热图默认用最近邻。连续色带可调用 `.interpolate(true)`，PNG 使用双线性采样，SVG 从 pixelated 改为 auto，PDF 为图像和透明蒙版设置 Interpolate。查看器可自行决定最终显示方式。

`.place(degrees, flip_x, flip_y, clip)` 替换上一次放置参数。先沿指定方向翻转，再绕图像中心逆时针旋转，最后按页面坐标的矩形裁切。图像不会扩大画框。PNG 使用 `png::Layer::Image(&image)`，印刷 SVG 和 PDF 沿用顶层图元下标插入位图。把轴和标签放在图像之后，裁切不影响它们。可运行 `cargo test --test raster_output` 验证。

`svg::to_print_svg_with_subsets` 同时嵌入 PNG 和文字所需字形。Firefox 实测两种采样下的 Heatmap 标签均可选中，宽度与完整嵌入字体相差不到 0.00001 像素。Poppler 检查两份 PDF，原图均保留 2 列 1 行，插值标志分别为 yes 和 no。

用 `pdf::to_pdf_pages(&[&first, &second])` 按输入顺序合并图稿。每页的纸张尺寸取自该页画框，空列表报错。字体文件及粗体、斜体配置相同的页面共用字体子集，子集包含这些页面用到的全部字形。CLI 批处理仍按输入文件分别输出。

逐页插入位图或设置替代文字时，用 `pdf::to_pdf_document`。下面的例子在第二页的第一个图元之前插入位图，标题用于整份文档。

```rust
use helixlang::pdf::{PdfMetadata, PdfPage, to_pdf_document};

let images = [(0, &heatmap)];
let mut pages = [PdfPage::new(&first), PdfPage::new(&second)];
pages[0].alt = Some("Cover");
pages[1].alt = Some("Heatmap");
pages[1].images = &images;
let metadata = PdfMetadata { title: Some("Data"), ..Default::default() };
let bytes = to_pdf_document(&pages, metadata)?;
```

`images` 字段需要默认启用的 `png` 特性。下标等于本页图元数时，位图放在最后，超过图元数时报错。
设置了 `alt` 的页面在文档结构树中各占一个 Figure，按页序排列。省略 `alt` 时该页仍会输出，空字符串或纯空白会报错。
可运行 `cargo test --test pdf_pages` 核对跨页字体、位图和替代文字。

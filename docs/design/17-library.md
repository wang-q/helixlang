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
| 印刷输出 | `svg::to_print_svg`、`pdf::to_pdf_with_rasters` | 插入位置对应顶层图元下标。当前混合 PDF 接口不能同时指定元数据和替代文字 |

## 集成核对

- `cargo test --example grouped` 比较同一张分组图的语言输入和 Rust 输入。SVG 和 PNG 逐字节比较，PDF 检查能否写出。
- `cargo run --example hybrid` 用同一份碱基组成数据生成纯矢量图和混合图。[印刷尺寸与图层](16-png.md)记录采样规则。
- 外部项目优先使用构造函数，避免复制整份 `Figure` 字段表。解析器、AST、源码映射与语法键表适合编辑器和语言工具，绘图数据结构无需依赖这些接口。
- `Figure.items` 和 `Figure.bounds` 可分别修改。修改图元后应重新计算自动边界，或保留调用方指定的固定画框。

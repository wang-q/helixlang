# 交接

文档与代码一致性审核仍在进行。

本轮核对公开库接口与 IR 契约：规范补明 figure_of* 只量边界、不做源码编译的检查与变换，手工 IR 由调用方保证有效；补明 layers 的索引前提、SVG 最小尺寸与 PDF 正尺寸要求。公开注释同步修正字体度量范围与透明图元边界说法。skill 规范副本已同步。

验证通过：cargo fmt、cargo clippy --all-targets（零警告）、cargo test、cargo doc --no-deps、skill 提取无漂移与自检。本轮没有改变运行行为。下一轮继续核对 IR 各字段、默认样式与各写出端对它们的处理。

# 接口兼容约定

本文说明 `helixlang` 0.x 的接口状态，以及进入 1.0 后维护者采用的版本规则。语法和语义以 [`HELIXLANG.md`](HELIXLANG.md) 为准。

## 当前状态

项目尚未承诺 1.0 前的源代码兼容性。公开 Rust 项、`hxs` 命令行选项和 `.hxs` 语法都可能调整；破坏性变化应提高 0.x 的次版本号，并在 `CHANGELOG.md` 说明变化和迁移方法。修复错误行为时，图形或诊断可能随之变化，也应记入变更记录。

0.4 开发版移除了图形名开头的绘图语句、裸标志和 `键=值` 选项。构造函数返回图元，`draw` 才绘制。
`STATEMENTS` 只列出 `draw`、`each`、`layer`、`page`。`Stmt::Clip` 和 `Stmt::Spacing` 已移除，改用[组的选项](design/31-directives.md)。
`Stmt::Bbox`、`Stmt::Trim` 合为 `Stmt::Page`。间距和画框的选项值分别用 `ast::Value::Walk` 与 `ast::Value::Corners` 表示。
旧图稿见[图形迁移表](design/29-drawing-values.md#旧图稿怎么改)。
`Stmt::Style`、`style 名字 = …` 和 `pic 名字 { … }` 已移除。样式和图块改用[变量绑定](design/30-reuse.md#旧图稿怎么改)。
`usepic` 只读取 Rust 注册的图块，使用 `Library::compile_with_source_map` 可同时取得正文行号与调用行号。
点和数值列表改用数组，坐标运算改用宿主函数，见[符号迁移表](design/27-array-coordinates.md)。
使用 `let` 与 `$` 的图稿另见[变量迁移指南](design/24-hxs-migration.md)。
直接匹配公开语法树的 Rust 调用方还要调整 [`ast::Value` 的分支](design/23-hxs-expressions.md#旧图稿与宿主接口)。

`src/lib.rs` 暴露的公开模块和类型构成 Rust 调用面，包括公开字段和枚举变体。`Figure`、`Item` 等 IR 类型供 Rust 调用方直接构造和读取，但不是稳定的序列化格式。

`hxs` 的文档选项是命令行接口。帮助文字、诊断措辞和 SVG / PDF 的确切字节不是机器接口；脚本应依赖退出状态、明确文档化的选项和生成文件，而不要解析人类可读的诊断句子或依赖未承诺的 XML 排版。

默认 SVG 与 HTML 保留 `<text>`，查看端可用系统字体补字。显式选择 `--svg-outline` 或 `SvgOptions { outline_text: true }` 后，普通文字转成路径，查看端无需安装字体。缺字或无法提取轮廓时写出失败。文字无法再按字符选中、复制或搜索。

`--svg-embed` 在 SVG 与 HTML 中保留文字，嵌入实际用到的完整字体文件。查看器需支持 CSS `@font-face` 和 `data:` 字体资源。若查看器忽略内嵌字体，显示字形可能不同。缺字和字体集合在导出时报错。

`--svg-subset` 保留文字，只嵌入当前图用到的 TrueType 字形。它不保留复杂整形表，修改文字后需重新导出。三种显式字体模式互斥，均可用于 SVG 和 HTML。

`skills/helixlang/maintain/wasm/` 是画廊和随包 skill 使用的内部适配器。C 函数、缓冲区协议及 JSON 字段没有独立版本或第三方兼容承诺；CI 从同一份源码构建 wasm，核对金样并自检解压后的 skill。外部调用方应使用 Rust 库或 `hxs` CLI。画廊使用 `hxs_compile_traced` 和 `hxs_compile_traced_with_data` 追踪图元来源。

## 1.0 起的版本规则

进入 `1.0.0` 后，按语义化版本维护 Rust 公共 API、文档化的 CLI 选项和 `.hxs` 语言规范：兼容新增用次版本号，兼容性修复用修订号，破坏性变化用主版本号。每次发布在 `CHANGELOG.md` 和发布说明列出用户可见变化；破坏性变化附迁移说明。发布 workflow 会核对 tag、`Cargo.toml`、两份 README 与 `CHANGELOG.md` 中的版本号。

SVG 与 PDF 的具体序列化字节、诊断的确切文本、内部 IR 布局和 wasm C ABI 不属于上述稳定承诺。图稿的语义输出仍由规范与回归测试维护，但正确性修复可以改变此前错误或不一致的画面。

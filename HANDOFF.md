# 交接

本轮完成了文档与代码一致性审核，并修复确认的问题。

- 几何与编译：`wave` 不再在不足一个波长时硬画一个波峰；拟合框在旋转组中按真实四角与轮廓取点；
  部分圆弧的包围盒不再带入圆心；标注名不能覆盖已有名字或 `ink`；未知 `arrow=` 报错。
- 写出端与 CLI：PDF 箭头尖不再继承路径虚线；PDF 的曲线与圆弧包围盒按真实极值计算；零尺寸
  淡出掩码居中；目标扩展名判断不再区分大小写，Windows 上同一路径的大小写拼写不再重复写入。
- 前端与解析：公式检查堵住颜色/字号/间距/盒子/宏定义等绕过路径，并识别 `\begin {…}` 的空白；
  `each` 列表项支持已定义的标量 `$name`；`item()` 的算式参数支持带逗号的函数调用；非复制
  上下文的 `$i` 统一为 1；`row` 重复起点与块末语句缺分号均报错。
- 文档与技能：修正 `src` 行数、设计笔记的倍数说法与 `item()` 示例；重新生成随包规范并同步
  重建的 `hxswasm.wasm`（`skills/helixlang/bin/` 与 `docs/gallery/` 各一份）。
- 验证：`cargo fmt`、`cargo clippy --all-targets`（零警告）、`cargo test` 全绿；
  `extract.py --check` 无漂移；`gallery.py --check`、`selftest.mjs`、`verify_golden.mjs` 均通过。

下一轮先核对 `src/tree.rs` 与 `src/table.rs` 的输入边界，再扫剩余的 `docs/design/` 笔记；
当前没有遗留的已知问题。

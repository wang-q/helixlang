# 交接

在线画廊已加入可选源码追踪入口：Rust API 与 wasm `hxs_compile_traced` 为顶层图元写来源行，`each` 另带副本序号；源码行和图元可互相高亮、点击跳转。普通 SVG 与编译入口保持原样。行级原型及裁切容器子图元映射边界已写入 `docs/ROADMAP.md` 与 `docs/gallery/README.md`。

接下来验证画廊交互与 wasm 的 140 张专题金样，跑全套 fmt、clippy、test 和 skill 自检；若通过，更新两个随库分发的 wasm 文件并收尾提交。之后再按路线图评估安全与资源边界，尤其是输入长度、展开语句数、路径段数和宿主取消机制。

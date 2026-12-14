# 交接

文档与代码一致性审核仍在进行。

本轮核对负角、比例端点与双线厚度：angle/out/in 接受有限有符号角度，负角向弦右侧弯；aspect 与 bendpos 的 0..=1 两端均有效。centers 必须严格大于 width，等于时芯为零并报错；新增等值边界测试。键表补明 angle/out/in 的符号方向与周期读法，skill 副本已同步。

验证通过：cargo fmt、cargo clippy --all-targets（零警告）、cargo test、cargo doc --no-deps、skill 提取无漂移与自检。没有改图形金样。下一轮继续核查尺寸、线宽和双线默认值的边界与报错位置。

# 发布核对

版本号由维护者决定。当前清单沿用拆出时的版本，尚未作为独立包发布。
先确认仓库地址、注册表包名、版本和变更记录，再进行发布预演。

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo +1.97.1 test --locked
cargo build --locked --target wasm32-unknown-unknown
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
cargo package --locked
sh tools/consumer.sh
```

`tools/consumer.sh`在临时目录中用打包产物编译独立调用方，核对命令清单和许可证。
`release.toml`更新 README 和 CHANGELOG。发布前检查版本、日期与标签计划。
只在获得授权后执行发布。标签工作流核对注册表压缩包中的提交号，使用变更记录生成发布说明。
HelixLang 的依赖更新在它自己的仓库中处理。

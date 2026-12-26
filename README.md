# Nekodash

<img src="assets/icons/app-128.png" width="80" height="80" alt="NekoDash">

使用 Rust 和 [Native Shell (nsh)](https://github.com/longbridge/nsh) 编写的跨平台 Mihomo 管理面板。连接本机或局域网中的官方 Mihomo，
查看运行状态、选择节点、检查连接与规则，并调整运行配置。

界面使用纯 Rust，包含连接管理、概览、代理、规则、连接、流量、日志与配置。
原 Slint 版本保留在 `codex/slint` 分支，迁移评估见 [验证记录](docs/verification.md)。
页面按固定上游版本逐项对照，具体进度见 [UI 实现与对照](docs/ui.md)。

## 项目结构

- `crates/nekodash-core`：异步 HTTP/WebSocket 客户端、数据模型、连接会话及配置存储。
- `src/main.rs`、`src/app/ui/`、`ui/icons/` 分别放置桌面入口、Rust 界面和 SVG 图标。
- [上游基线](docs/upstream-baseline.md)：参考版本、协议及功能跟踪。
- [开发约定](docs/development.md)：代码要求、平台目标与验证方式。
- [通信库使用](docs/core.md)：接口、错误、实时订阅及示例。
- [验证记录](docs/verification.md)：已执行检查与平台状态。
- [图标与主题](docs/themes.md)：透明图标、明暗配色与截图对比。
- [构建与发布](docs/releases.md)：tag 自动构建、Android 签名配置及各平台安装方式。

## 开发

CI 使用 Rust 1.98.1，界面依赖 nsh 0.11.0。桌面开发只需要 Cargo 和系统开发库。
Linux 需要 GTK 4.14 或更新版本，Ubuntu 24.04 可安装 `libgtk-4-dev`。
Android 打包另需 nsh CLI，见[构建与发布](docs/releases.md)。

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo run -p nekodash --locked
```

构建 Release：

```sh
cargo build -p nekodash --release --locked
```

发布配置使用 LTO、体积优化、符号裁剪及单个 codegen unit。

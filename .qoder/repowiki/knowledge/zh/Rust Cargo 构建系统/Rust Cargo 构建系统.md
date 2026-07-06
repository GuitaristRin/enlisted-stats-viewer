---
kind: build_system
name: Rust Cargo 构建系统
category: build_system
scope:
    - '**'
source_files:
    - Cargo.toml
    - Cargo.lock
---

本项目采用 Rust 生态标准的 Cargo 作为唯一构建系统，未引入 Makefile、Dockerfile、CI 流水线或跨平台打包脚本等额外构建层。

**构建工具与配置**
- 使用 `Cargo.toml` 声明包名 `enlisted-stat`、版本 `0.1.0`、Rust edition 2021。
- 依赖通过 `[dependencies]` 直接声明（clap、ureq、serde、scraper、resvg 等），无 vendoring 或 workspace 结构。
- `Cargo.lock` 锁定具体依赖版本，保证可重复构建。
- 二进制产物由 `cargo build` / `cargo run` 生成，位于 `target/` 目录。

**开发工作流**
- 本地构建：`cargo build --release` 生成优化后的 `target/release/enlisted-stat`。
- 运行：`cargo run -- <args>` 直接执行源码。
- 测试：项目未见 `tests/` 目录或 `#[cfg(test)]` 模块，未定义自定义 test target。
- 发布：未发现 `cargo publish` 相关配置（如 crates.io token、publish 开关）。

**缺失的构建能力**
- 无跨平台交叉编译配置（未使用 `cross`、`cargo-zigbuild` 或目标 triple 切换）。
- 无容器化（无 Dockerfile / docker-compose）。
- 无 CI/CD 集成（无 `.github/workflows`、`.gitlab-ci.yml` 等）。
- 无安装器或分发脚本（无 `install.sh`、`setup.py`、`Makefile`）。
- 无资源打包策略（字体文件 `assets/fonts/` 和 i18n JSON 以相对路径运行时加载，未嵌入二进制）。

**开发者约定**
- 新增依赖需同步更新 `Cargo.toml` 并重新生成 `Cargo.lock`。
- 所有业务逻辑集中在 `src/` 下单 crate 中，无需考虑多 crate 构建顺序。
- 由于未做资源内嵌，发布二进制时需确保运行环境能访问同仓库下的 `assets/` 与 `i18n/` 目录。
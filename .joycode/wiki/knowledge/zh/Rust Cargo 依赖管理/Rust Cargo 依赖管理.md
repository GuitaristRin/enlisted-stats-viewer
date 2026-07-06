---
kind: dependency_management
name: Rust Cargo 依赖管理
category: dependency_management
scope:
    - '**'
source_files:
    - Cargo.toml
    - Cargo.lock
---

本项目使用 Rust 生态的标准依赖管理系统，基于 Cargo 和 crates.io 公共注册表。

## 1. 使用的系统与工具
- 包管理器：Cargo（Rust 官方构建系统）
- 注册表：crates.io（registry+https://github.com/rust-lang/crates.io-index），未配置私有源或镜像
- 锁定文件：Cargo.lock，由 Cargo 自动生成并纳入版本控制，确保可重复构建

## 2. 核心文件与包
- Cargo.toml：声明顶层包 enlisted-stat（edition 2021）及全部运行时依赖
- Cargo.lock：精确锁定所有直接/间接依赖的版本与 checksum

项目直接依赖仅 8 个 crate，职责清晰：
- clap 4 (+derive)：CLI 参数解析
- ureq 2：HTTP 客户端，抓取网页数据
- serde 1 + serde_json 1：JSON 序列化/反序列化
- scraper 0.20：HTML 解析（配合 ureq 做网页抓取）
- urlencoding 2：URL 编码辅助
- anyhow 1：统一错误处理
- resvg 0.44：SVG 转 PNG 渲染（雷达图/档案卡输出）

## 3. 架构与约定
- 版本策略：所有依赖均使用语义化主版本号（如 "4"、"2"、"1"），允许次/补丁版本自动升级，兼顾稳定性与安全性更新
- 特性裁剪：按需启用 feature（如 clap 的 derive、serde 的 derive），避免引入不必要的传递依赖
- 无 vendoring：未使用 cargo vendor，依赖通过 crates.io 缓存下载，不提交第三方源码到仓库
- 无自定义 registry：未配置 .cargo/config.toml，完全依赖默认 crates.io

## 4. 开发者应遵循的规则
- 新增依赖时只写主版本号（"X"），让 Cargo 在 Cargo.lock 中锁定具体版本
- 每次修改 Cargo.toml 后提交更新后的 Cargo.lock，保证团队构建一致
- 优先选择活跃维护、API 稳定的 crate；本项目的依赖数量极少，便于审计
- 如需私有 crate，应在 .cargo/config.toml 中配置 [source.crates-io] replace-with 指向内部注册表（当前未启用）
---
kind: error_handling
name: 基于 anyhow 的 Result 错误传播与 Context 包装
category: error_handling
scope:
    - '**'
source_files:
    - src/main.rs
    - src/api.rs
    - src/parser.rs
    - src/render.rs
---

本仓库采用 Rust 生态中标准的 anyhow 库作为统一错误处理方案，所有对外暴露的函数返回 Result<T, anyhow::Error>，通过 ? 操作符向调用方传播错误，并在关键边界处使用 .context() / .with_context() 附加上下文信息。

## 1. 使用的系统与模式
- 统一错误类型：全项目不定义自定义 Error enum，而是直接使用 anyhow::Error，由 anyhow 在运行时收集错误链。
- 结果传播：所有 I/O、解析、渲染等可能失败的函数签名均为 -> Result<T>，上层用 ? 短路返回。
- 上下文增强：在 HTTP 请求、JSON 解析、文件写入等外部交互点，使用 .context("...") 或 .with_context(|| "...") 包裹底层错误，使最终错误消息包含调用位置语义。
- 无 panic/recover：项目中未出现 panic! 或 recover；仅在内部辅助函数中使用 expect/unwrap_or 处理绝不可能失败的场景（如 CSS selector 编译、默认值回退）。

## 2. 关键文件与位置
- src/main.rs：main() -> Result<()> 入口，组合各模块并统一输出 JSON 或 PNG；对每个子步骤调用 .context(...) 标注失败原因。
- src/api.rs：HTTP 层，所有 fetch_* 函数返回 Result<String> / Result<PlayerApiResponse>，在 ureq::get().call() 和 into_string() 后分别 .context(...)。
- src/parser.rs：HTML/JSON 解析函数返回 Result<Vec<...>>，内部对 Selector::parse 使用 expect，对数字解析使用 unwrap_or(0) 做容错。
- src/render.rs：SVG/PNG 导出函数 generate_png_from_svg 返回 anyhow::Result<()>，将 resvg 的错误转为 anyhow::Error。

## 3. 架构与约定
- 分层错误增强：外层（main）负责业务语义上下文（如 Failed to fetch player page for overview），内层（api）负责技术细节上下文（如 HTTP request to /api/player failed），形成可追溯的错误链。
- 用户可见错误：当检测到玩家不存在时，通过 anyhow::bail!("Player \"{id}\" not found on Enlisted Roll Call") 直接生成带友好消息的错误，而非返回特定枚举变体。
- 容错优先于报错：解析器对缺失字段、非法数字采用 unwrap_or(0) / unwrap_or_default() 降级为默认值，避免把脏数据变成硬错误。

## 4. 开发者应遵循的规则
1. 对外 API 一律返回 Result<T>，不要吞掉错误或使用 unwrap() 暴露到公共接口。
2. 在边界处加 .context()：任何跨进程/网络/磁盘的操作都应附带人类可读的上下文字符串。
3. 业务异常用 bail!：如玩家不存在这类可预期的业务错误，使用 anyhow::bail! 生成明确的用户提示。
4. 内部辅助函数可安全 unwrap：仅对常量选择器编译、默认值回退等不可能失败的路径使用 expect/unwrap_or。
5. 禁止 panic：当前代码库未使用 panic!，应保持这一风格，让 CLI 退出码由 main 的 Result 决定。
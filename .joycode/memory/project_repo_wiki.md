---
name: project_repo_wiki
description: 从 .qoder/repowiki 迁移到 .joycode/wiki 的知识库内容索引
type: project
---

# 项目知识库迁移

Qoder 的 repo wiki 已迁移至 `.joycode/wiki/zh/`，包含两类内容：

## 知识卡片 (knowledge/)
- **Enlisted Roll Call 玩家数据抓取与可视化 CLI** — 项目简介、技术栈、架构设计、特殊配置与命令、编码规范
- **Rust Cargo 构建系统** — 构建配置与命令
- **Rust Cargo 依赖管理** — 依赖库说明
- **SVG 程序化渲染与暗色主题风格系统** — 渲染实现细节
- **基于 anyhow 的 Result 错误传播与 Context 包装** — 错误处理策略
- **无专用日志系统** — 日志方案说明

## 项目文档 (content/)
- 项目概述、安装与配置、命令行接口参考、数据模型设计、国际化系统
- 核心架构设计子目录：核心架构、数据获取层、数据解析层、指标计算引擎、可视化渲染系统、国际化系统架构、数据模型设计

**Why:** 统一知识管理到 Joycode 目录，便于后续维护和智能体读取。
**How to apply:** 使用 `wiki_search` 工具搜索关键词即可获取相关文档。
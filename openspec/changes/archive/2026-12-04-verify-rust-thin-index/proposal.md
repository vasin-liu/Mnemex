# 验证 Rust 薄索引

## Why

ADR-015 暂缓 codebase-memory-mcp 的原生准入。根据 ADR-008、ADR-013 和 v3 §4.1、§4.4，用固定结构题验证 Rust 薄索引能否定位符号并给出可复核的调用边，为重新评审索引来源提供依据。

## What Changes

- 在临时独立 Cargo 项目中验证候选解析器 `syn 3.0.10` 与位置依赖 `proc-macro2 1.0.107`。两者已锁定在当前 workspace 的传递依赖中，上游许可均为 MIT 或 Apache-2.0。实验前核对实际发布元数据、许可证、维护、安全状态和 Windows 构建结果。
- 用现有 15 条结构题逐条核对符号及调用证据，单列 7 条调用边，记录未解析和误连。
- 交付可复现的实验和评审结论。

## Capabilities

### New Capabilities

### Modified Capabilities

## Impact

实验限于临时项目与验证资料。生产依赖准入、索引持久化和 CLI 接入各按后续变更评审。

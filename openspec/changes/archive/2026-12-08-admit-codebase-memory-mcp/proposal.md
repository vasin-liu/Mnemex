# codebase-memory-mcp 依赖准入

## Why

ADR-013 已选定结构索引来源。接入前需在 Windows 验证稳定发行版的 C 库能否提供可映射的符号和调用边，并记录实际参与链接的依赖。依据 v3 §4.1、§4.4 和 §八。

## What Changes

- 候选为 `DeusData/codebase-memory-mcp` `v0.12.1`，钉死提交 `a7158ac2f48ca646b4527341b76f930f2aeff87e`，上游许可证 MIT。复核发行节奏、维护状态、安全公告及拟链接组件的许可证。
- 在可准入的 Windows x64 原生库可用时，以合成 Rust 源码执行 C API 冒烟。当前按暂缓准入结项，保留构建阻塞和未执行的冒烟记录。
- 记录准入或暂缓结论，供后续结构索引接入提案使用。

## Capabilities

### New Capabilities

### Modified Capabilities

## Impact

交付准入记录及可复现的验证步骤。结构查询、Rust FFI 和应用依赖接入由后续变更评审。

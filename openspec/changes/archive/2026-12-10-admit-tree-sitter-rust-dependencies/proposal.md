# 准入 Tree-sitter Rust 薄索引生产依赖

## Why

ADR-016 选定 Phase 1 Rust 薄索引。Tree-sitter 探针已在 Rust 1.94.0、Windows x64 MSVC 上通过固定结构题。生产接入前需验证正式 workspace 的实际依赖闭包和构建。依据 ADR-016 和 v3 §4.1、§4.4、§八。

## What Changes

- 将 `tree-sitter 0.27.2`（MIT）和 `tree-sitter-rust 0.24.2`（MIT）引入摄取 crate，固定实际解析版本。实施前复核稳定发行版、维护状态和安全公告。
- 按已确认的个人本地使用范围记录实际特性、普通及构建依赖和上游许可证。保留 Unicode 数据和 Zlib 许可组件的核查证据，供发布前复核。
- 通过 workspace 内的最小测试验收语法加载和节点位置，并验证 Windows x64、Rust 1.94.0 的受影响构建路径。

## Capabilities

### New Capabilities

### Modified Capabilities

## Impact

变更限于摄取 crate 的依赖清单、workspace 锁文件、编译测试和准入记录。索引、存储、CLI 和 45 条生产入口回归属于后续接入变更。

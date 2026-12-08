# Phase 1 Rust 解析依赖准入

## Why

ADR-016 选定 Rust 薄索引，并要求生产依赖独立准入。原型已在 Windows x64 的 Rust 1.94 上跑通固定结构题，生产依赖还需核对实际构建、分发和许可边界。

## What Changes

- 以原型锁定的 `syn 3.0.10` 与 `proc-macro2 1.0.107` 为起点，两者标注 MIT OR Apache-2.0。原型依赖闭包还包含 `quote 1.0.47`（MIT OR Apache-2.0）和 `unicode-ident 1.0.27`（(MIT OR Apache-2.0) AND Unicode-3.0）。执行时复核最新稳定版、维护和安全状态。
- 核对实际启用的 Cargo 特性、依赖闭包、发布包许可证与 Windows x64 构建结果，记录 Unicode-3.0 条款对准入的影响。
- 形成准入或暂缓结论。候选不符时，提交可审查的替代解析方案。

## Capabilities

### New Capabilities

### Modified Capabilities

## Impact

交付依赖证据和决策记录。生产清单和结构索引实现由后续变更承担。依据 ADR-016、v3 §4.1、§4.4 与 §八。

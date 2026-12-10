# 准入 serde_json 运行时依赖

## Why

ADR-016 的生产接入需要从 Cargo 的版本化 JSON 元数据读取 Rust 目标及工作区成员。workspace 已锁定 `serde_json`，此次评审摄取 crate 对它新增的直接运行时依赖边。

## What Changes

- 为 `mnemex-ingest` 准入 `serde_json = "=1.0.157"`，上游许可为 MIT OR Apache-2.0。本次仅使用默认 `std` 特性和结构化 JSON 值。
- 在 Windows x64 MSVC 上核对实际运行时依赖与特性、许可与锁文件差异，并验证 Rust 1.94。
- 用合成 Cargo 元数据验证读取能力，生产模块发现由 `integrate-phase1-rust-thin-index` 实现。

## Capabilities

### New Capabilities

### Modified Capabilities

## Impact

实施涉及摄取 crate 的依赖声明、锁文件、最小编译测试和准入记录。此变更仅涉及依赖接入，因此使用 `skip_specs`。

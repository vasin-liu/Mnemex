# 验证 Tree-sitter Rust 解析器

## Why

ADR-016 选定 Phase 1 Rust 薄索引。上一轮解析依赖准入因 Unicode-3.0 条款暂缓，需要验证可替代的解析依赖及位置证据。依据 ADR-008、ADR-016 和 v3 §4.1、§4.4、§八。

## What Changes

- 候选为 `tree-sitter 0.27.2`（MIT）和 `tree-sitter-rust 0.24.2`（MIT）。复核稳定版本、维护状态和安全公告，锁定 Windows x64 下实际构建及分发依赖。
- 按用户确认的个人本地使用范围，继续用独立探针验证 Rust 1.94.0 MSVC 构建和现有 15 条结构题，单列 7 条调用边。已发现的许可差异进入评审记录。
- 记录准入或暂缓结论，供生产接入评审。

## Capabilities

### New Capabilities

### Modified Capabilities

## Impact

交付依赖闭包、许可清单和验证结果。生产清单和 CLI 接入由后续变更承担。

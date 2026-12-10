# Phase 1 Rust 薄索引生产接入

## Why

ADR-016 已选定 Rust 薄索引，Tree-sitter 依赖准入已归档。现有 CLI 能索引和召回文档，固定题库中的 15 条结构查询仍缺生产执行入口。依据 v3 §4.1、§4.4、§4.5，本次接入完成 Rust 结构查询的真实仓库验证。

## What Changes

- 从 Cargo 目标发现 Rust 模块，抽取顶层自由函数，并为能唯一解析的直接调用保存可核对的证据。
- 将结构索引接入现有 CLI 索引流程和 SQLite，提供只读符号定位和调用边查询。
- 通过生产 CLI 执行 45 条固定题，单列 7 条调用边并核对 30 条文本案例。

## Capabilities

### New Capabilities

- `rust-structure-index` 提供本地 Rust 符号定位和直接调用查询。

### Modified Capabilities

- `phase1-regression-evaluation` 通过正式入口执行固定结构题并逐题核对证据。

## Impact

涉及 `mnemex-ingest`、`mnemex-store`、`mnemex-cli` 和 `eval/phase1`。使用已准入的依赖。范围限于 Rust 自由函数及可确定的直接调用，宏展开、方法分派、完整类型解析及 Phase 2 适配器留待各自评审。

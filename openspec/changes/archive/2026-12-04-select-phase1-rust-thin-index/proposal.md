# 选定 Phase 1 Rust 薄索引路线

## Why

CBM 原生准入仍缺少符合许可要求的 Windows 库。Rust 薄索引探针通过固定样本的 8 条符号查询和 7 条调用边，支持对 ADR-013 的 Phase 1 Rust 路线作阶段性调整。依据 ADR-008、ADR-013、ADR-015 和 v3 §4.1、§4.4。

## What Changes

- 用新 ADR 记录 Phase 1 Rust 结构索引采用自研薄索引的决策，并在 ADR-013 标注被替代的范围。
- 固定模块发现范围、确定调用边的证据要求和未解析引用语义。
- 分别评审生产依赖准入和 CLI 接入。保留 CBM 未完成的离线验证记录。

## Capabilities

### New Capabilities

### Modified Capabilities

- `decision-records` 登记阶段性索引来源及其准入和验收边界。

## Impact

本次交付架构决策和规范增量。生产索引、依赖和评测入口另行实施。

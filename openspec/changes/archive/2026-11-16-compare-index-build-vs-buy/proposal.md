# Proposal

## Why

文本摄取已经能把文档章节和 `commit_sha` 写入 SQLite，但 `mnemex-ingest` 的代码解析仍是占位。ADR-009 要求在 Phase 0 结束前二选一：自研薄索引，或包装一个 Apache-2.0 / MIT 的外部索引器（v3 §4.4）。现在直接做四语言解析，会在这次对比之前把选型定死。现有 `decision-records` 又要求 ADR 只转写基线、且恰好十二份，装不下这份新结论。

## What Changes

- 在同一份四语言样本（Java / Rust / TypeScript / Python 各一个符号形状）上对比两条臂：自研 tree-sitter 薄索引，以及包装外部索引器。
- 包装臂先过许可证。v3 §4.1 里许可证已写明的 Argyph（Apache-2.0）与 codebase-memory-mcp（MIT）进入映射；codegraph 与 open-codebase-index 先核实 SPDX，不是 Apache-2.0 / MIT 就退出。AGPL 候选不进入映射。
- 裁决只看符号图能否填进已经落地的 `CodeSymbol`、`SourceRefs`、chunk 正文和 `knowledge_edge` 整数边，且 SQLite 仍是唯一事实来源。调用边是名字匹配还是类型解析只记一列，不拿来裁决（v3 §4.1、§4.3）。
- 结论写入新的 ADR-013。ADR-009 保持 Accepted，仍是决策门。批次一 ADR-001 至 ADR-012 继续只转写基线。
- 竞品功能矩阵的四列是 Phase 1 交付物（v3 §七），本 change 只核实参加对比的仓库。

## Capabilities

### New Capabilities

（无。索引来源的结论是决策记录的一条新 ADR，不单立运行时能力。）

### Modified Capabilities

- `decision-records`: 批次一仍是 ADR-001 至 ADR-012 的基线转写。目录另增 ADR-013，记录本 spike 选出的索引来源；「不引入新决策」只约束批次一。

## Impact

- `docs/adr/`：新增 ADR-013，并更新 `README.md` 索引。ADR-009 正文不改写成结论。
- 本 change 目录：`spike-notes.md` 记下每个候选的仓库、SPDX、提交或发布日期，以及映射是否成立。
- 不改 `parse.rs`，不引入 tree-sitter 或其他依赖，不改 SQLite 模式、LanceDB 与边表。
- 若结论要替换已经定下的向量库或边表，本 change 只在 ADR-013 里标明替换未做，另开编号 ADR，不在这里换存储。

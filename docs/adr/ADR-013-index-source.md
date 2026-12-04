# ADR-013：索引来源选型

## 状态

Accepted

Phase 1 的 Rust 结构索引来源由 [ADR-016](./ADR-016-phase1-rust-thin-index.md) 替代。本文保留原选型及其验证依据。

## 背景

文本摄取已能写入文档章节与 `commit_sha`，代码解析仍是占位。ADR-009 要求 Phase 0 结束前二选一：自研薄索引，或包装 Apache-2.0 / MIT 外部索引器。本记录是该决策门的结论页，不改写 ADR-009。

## 决策

- 索引来源选定**包装** [codebase-memory-mcp](https://github.com/DeusData/codebase-memory-mcp)（钉死提交见 spike 记录；许可证 **MIT**）。
- 不把任何其他外部索引器同时写成索引来源；不在本记录中选定自研薄索引为来源。
- 实现路径：经其进程内 C API（如 `cbm_extract_file`）取出符号与边，映射进本仓库的 `CodeSymbol` / `knowledge_edge`，对象 id 与内容哈希由本摄取层派生；不采用对方内部 id 作为 `KoId`。
- 不替换 LanceDB 向量库首选，不替换 SQLite 边表。对方的 Nomic 向量与 FTS5 不进入本仓库存储。

## 备选方案

- 自研 tree-sitter 薄索引（四语言语法均为 MIT）：字段可自给，但本 spike 已有候选满足 ADR-009 的映射门，故不选为来源。
- 包装 Argyph 或 Cleboost/codegraph-rs：符号字段可映射，但公开交付为 MCP/CLI 二进制，且整机索引带对方 SQLite/LanceDB 或 FTS，未过当选四条。
- 包装 open-codebase-index：宿主为 TypeScript + NAPI，且绑定 usearch/BM25，未过当选四条。
- Serena / GitNexus / repowise：许可证不是 Apache-2.0 或 MIT，未进入映射。

## 后果

- 后续实现 change 需引入 C FFI（bindgen）与独立依赖准入；`unsafe` 仅限 FFI 模块并另记 ADR（见仓库代码约束）。
- 调用边精度仍按 v3 §4.1 留在 Phase 1 验收（可解释精度；类型解析后置路线不变）。本决策不以 Hybrid LSP 相对名字匹配的精度差作为选型理由。
- ADR-009 保持 Accepted。竞品功能矩阵四列仍是 Phase 1 交付物。
- 若日后要改换向量库或边表，另开编号 ADR；不因本记录自动替换。

## 引用

- `openspec/changes/compare-index-build-vs-buy/spike-notes.md`
- v3 §4.4
- [ADR-009](./ADR-009-build-vs-buy.md)

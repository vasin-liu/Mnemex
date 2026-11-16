# Spike notes：索引来源 build vs buy

本文件只记录钉死版本上读到的事实。未跑的项写阻塞或不成立，不写成通过。

## 四语言符号形状（字段表骨架）

两条臂都对着下面四个形状填「字段有没有」。不在本 change 提交样例仓库。

| 语言 | 路径 | 种类 | 名称 | 容器 |
| --- | --- | --- | --- | --- |
| Java | `src/main/java/com/example/Greeter.java` | Class | `Greeter` | `com.example` |
| Rust | `src/lib.rs` | Function | `greet` | `crate` |
| TypeScript | `src/greeter.ts` | Function | `greet` | （无） |
| Python | `pkg/greeter.py` | Function | `greet` | `pkg` |

## 包装当选条件（design D3）

只当某个候选同时满足下面四条，决策才选定包装，并且只选定这一个：

1. 钉死版本上的 SPDX 是 Apache-2.0 或 MIT。
2. 能作为库放进本 workspace 的进程。只能另起一个 MCP 服务来用，则本条不成立。
3. 对方提供的字段足够我们自己派生对象 id、自己算内容哈希、沿用已有的提交绑定：符号种类能收进函数 / 类 / 模块（更细的种类可以合并或丢掉）、名称、可选的限定容器、正文或可哈希的字节、路径只作辅助。边在我们赋 id 之后能写成整数三元组。对方的内部 id 不存进对象 id。
4. 不导入对方的向量库或全文索引，也不因此替换 LanceDB 或 SQLite 边表。

任一候选四条不能同时满足时，不选定该候选。若名单里没有候选四条全过，决策就是自研薄索引。

## 许可证核实（design D2 / D4）

| 名字 | 仓库 | 钉死版本 | 日期 (UTC) | SPDX（钉死版本） | 进入映射 |
| --- | --- | --- | --- | --- | --- |
| Argyph | https://github.com/Ezzy1630/argyph | `e420f43e1c707c572f4384a87a4b46fc81de61f1` | 2026-07-13 | Apache-2.0（GitHub；README 另写 MIT OR Apache-2.0） | 是 |
| codebase-memory-mcp | https://github.com/DeusData/codebase-memory-mcp | `cdfdf26483fa56f4f7d9d85e7c4c3924133b458b` | 2026-11-14 | MIT（`LICENSE`） | 是 |
| codegraph | https://github.com/Cleboost/codegraph-rs | `9d45aee862f2904ea45390e4d132b6eace927f01` | 2026-07-06 | MIT（`LICENSE` / README） | 是 |
| open-codebase-index | https://github.com/Helweg/open-codebase-index | `41a7cf9d280569755d07d22a2dca4fe1521450fe` | 2026-11-10 | MIT（GitHub） | 是 |
| Serena | https://github.com/oraios/serena | `0cef825f802d5323f8cb4bda3a5af52bf704770f` | 2026-11-15 | GPL-3.0-or-later（整体；`LICENSE`：SolidLSP 为 MIT，应用为 GPL） | 排除 |
| GitNexus | https://github.com/abhigyanpatwari/GitNexus | `160c630134bbf266fe914db9666bb825ee3708a7` | 2026-11-15 | PolyForm Noncommercial 1.0.0（`LICENSE`） | 排除 |
| repowise | https://github.com/repowise-dev/repowise | `0a739560babb8fe269857cc13e0f04b7c5ea56f3` | 2026-11-16 | AGPL-3.0（`LICENSE`） | 排除 |

说明：v3 §4.1 的「codegraph」按 Rust + tree-sitter + SQLite/FTS5 对齐到 `Cleboost/codegraph-rs`。同名的 TypeScript 仓库（如 `colbymchenry/codegraph`）未列入本表映射臂。

## 映射表（进入映射的候选）

格内「有 / 无」都必须能指回钉死版本中的出处。映射成立 = D3 四条同时为真。

### Argyph

| 字段 | 结果 | 出处 |
| --- | --- | --- |
| 符号种类 | 有（可收进 Function/Class/Module；更细种类可合并） | `crates/argyph-parse/src/types.rs` `SymbolKind` |
| 名称 | 有 | 同文件 `Symbol.name` |
| 容器 | 有（嵌套用 `parent`；无独立 package 字段，可选容器可空） | 同文件 `Symbol.parent` |
| 可哈希正文 | 有 | 同文件 `Chunk.text` |
| 路径 | 有 | 同文件 `Symbol.file` |
| 整数边 | 有（赋自有 id 后可重写三元组） | `crates/argyph-graph/src/edge.rs` `Edge` / `EdgeKind` |
| 进程内当库 | 无 | README / crates.io：交付为 MCP/CLI 二进制 `argyph`；无对外库入口文档 |
| 要导入对方向量/全文 | 是（整机索引含 LanceDB + 其 SQLite） | `ARCHITECTURE.md` Tier 2 LanceDB；Tier 0/1 SQLite |
| 调用边 | 名字匹配（跨文件 best-effort / 启发式，非 LSP） | `ARCHITECTURE.md` Tier 1 honest limitation |
| 映射 | 不成立（条件 2、4） | |

### codebase-memory-mcp

| 字段 | 结果 | 出处 |
| --- | --- | --- |
| 符号种类 | 有（`Function` / `Class` / `Method` / `Module` 等） | `internal/cbm/cbm.h` `CBMDefinition.label`；`src/store/store.h` `cbm_node_t.label` |
| 名称 | 有 | `CBMDefinition.name` / `cbm_node_t.name` |
| 容器 | 有 | `qualified_name`、`parent_class` |
| 可哈希正文 | 有（路径 + `start_line`/`end_line`，调用方读文件字节） | `CBMDefinition` 行号字段；无单独 body 列 |
| 路径 | 有 | `file_path` |
| 整数边 | 有 | `cbm_edge_t`（`source_id` / `target_id` / `type`）；赋自有 id 后重写 |
| 进程内当库 | 有 | `cbm_extract_file`（`internal/cbm/cbm.h`）；`cbm_store_open_memory`（`src/store/store.h`）；测试 `tests/test_store_search.c` |
| 要导入对方向量/全文 | 否（可只调 extract，符号写入本仓库 SQLite；不链入其语义检索路径） | extract 与 store/语义检索分层；README 中 Nomic/FTS5 属检索能力 |
| 调用边 | 类型解析（Hybrid LSP） | 仓库 README「Hybrid LSP」 |
| 映射 | 成立 | |

### codegraph（Cleboost/codegraph-rs）

| 字段 | 结果 | 出处 |
| --- | --- | --- |
| 符号种类 | 有 | `crates/codegraph-core/src/kinds.rs` `NodeKind` |
| 名称 | 有 | `crates/codegraph-core/src/model.rs` `Node.name` |
| 容器 | 有 | `Node.qualified_name` |
| 可哈希正文 | 有（`start_line`/`end_line` + 路径） | `Node` 行号字段 |
| 路径 | 有 | `Node.file` |
| 整数边 | 有 | `Edge` / `EdgeKind` |
| 进程内当库 | 无 | README：交付为 `codegraph` 二进制与 MCP；无对外库入口文档 |
| 要导入对方向量/全文 | 是（产品索引为自有 SQLite/FTS5） | README「Tree-sitter knowledge graph in SQLite, served over MCP」 |
| 调用边 | 名字匹配 | README：`calls` edges resolved by name-matcher |
| 映射 | 不成立（条件 2、4） | |

### open-codebase-index

| 字段 | 结果 | 出处 |
| --- | --- | --- |
| 符号种类 | 有（chunk_type：functions/classes/methods/…） | `ARCHITECTURE.md` PARSE；`native/src/types.rs` `ChunkMetadata.chunk_type` / `name` |
| 名称 | 有 | `ChunkMetadata.name` |
| 容器 | 无 | `ChunkMetadata` 无 container / qualified 字段 |
| 可哈希正文 | 有（chunk 文本经 embedding 前存在；`file_hash`） | `ARCHITECTURE.md` CHUNK / STORE |
| 路径 | 有 | `ChunkMetadata.file_path` |
| 整数边 | 有（call graph 持久化） | `ARCHITECTURE.md` / `native/src/db/call_graph.rs`（树路径） |
| 进程内当库 | 无 | 宿主为 TypeScript + Rust NAPI；非本 Rust workspace 可直接依赖的库 |
| 要导入对方向量/全文 | 是（usearch + BM25 + 其 SQLite） | `ARCHITECTURE.md` STORE |
| 调用边 | 名字匹配（tree-sitter query；TS/JS 另有保守本地解析，非 LSP） | `ARCHITECTURE.md` local-module-resolution / call_extractor |
| 映射 | 不成立（条件 2、3 容器、4） | |

## 自研臂（tree-sitter）

本 change 不把下列 crate 写入 `Cargo.toml`。Windows 原生构建体积记为后续依赖 change 的成本（v3 §八）。

| 组件 | 仓库 | 钉死版本 | 日期 (UTC) | SPDX |
| --- | --- | --- | --- | --- |
| tree-sitter | https://github.com/tree-sitter/tree-sitter | `d3f4609518515557af750bcbb729ec7f2233dbea` | 2026-11-16 | MIT |
| tree-sitter-java | https://github.com/tree-sitter/tree-sitter-java | `e10607b45ff745f5f876bfa3e94fbcc6b44bdc11` | 2025-09-15 | MIT |
| tree-sitter-rust | https://github.com/tree-sitter/tree-sitter-rust | `77a3747266f4d621d0757825e6b11edcbf991ca5` | 2026-03-27 | MIT |
| tree-sitter-typescript | https://github.com/tree-sitter/tree-sitter-typescript | `75b3874edb2dc714fb1fd77a32013d0f8699989f` | 2025-01-30 | MIT |
| tree-sitter-python | https://github.com/tree-sitter/tree-sitter-python | `26855eabccb19c6abf499fbc5b8dc7cc9ab8bc64` | 2025-09-15 | MIT |

节点类型是否存在（钉死版本 `src/node-types.json`；TypeScript 为 `typescript/src/node-types.json`）：

| 语言 | Function | Class | Module | 出处节点名 |
| --- | --- | --- | --- | --- |
| Java | 有（方法） | 有 | 无独立 module 节点（用路径/包作容器） | `method_declaration` / `class_declaration` |
| Rust | 有 | 有（`struct_item` / `impl_item` 可收进 Class） | 有 | `function_item` / `struct_item` / `mod_item` |
| TypeScript | 有 | 有 | 无（形状表容器为空） | `function_declaration` / `class_declaration` / `method_definition` |
| Python | 有 | 有 | 无独立 module 节点（用包路径作容器） | `function_definition` / `class_definition` |

对象 id 仍由摄取阶段派生（与文档章节同一套不透明 `KoId` 约定），不采用外部索引器的内部 id。

## 按 D3 的选型结果（供 ADR-013）

进入映射且映射成立的候选：仅 **codebase-memory-mcp**（MIT）。

因此决策选定包装 **codebase-memory-mcp**，不选定自研为索引来源。调用边精度（Hybrid LSP）只记录在上表，不作为选定理由。

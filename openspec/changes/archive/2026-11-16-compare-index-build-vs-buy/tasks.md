# Tasks

## 1. Spike 记录

- [x] 1.1 在本 change 目录写 `spike-notes.md` 的开头：Java、Rust、TypeScript、Python 各一个符号形状（路径、种类、名称、容器），并抄上 design D3 的四条当选条件。此时还没有候选结论。验证：文件里四个形状和四条条件都在，且没有「选定自研」或「选定包装」
- [x] 1.2 按 D2、D4 核实名单。Argyph、codebase-memory-mcp、codegraph、open-codebase-index 各钉一个提交或发布标签，在该版本读 LICENSE，写下仓库、SPDX、日期。SPDX 不是 Apache-2.0 或 MIT 的标明未进入映射。Serena、GitNexus、repowise 各一行「排除」。验证：`spike-notes.md` 覆盖这七个名字，每个都有仓库与 SPDX，进入映射与否和 SPDX 一致
- [x] 1.3 对每个进入映射的候选填映射表：符号种类、名称、容器、可哈希正文、路径、整数边、能否进程内当库、是否要导入对方的向量库或全文索引。每一格注明该钉死版本中的出处；出处没有的写「无」，并因此把映射写成不成立。同时写下调用边是名字匹配、类型解析，或无法判断。验证：进入映射的候选都有这张表和调用边一列；没有出处的格不是「有」
- [x] 1.4 写自研臂：tree-sitter 与 Java、Rust、TypeScript、Python 四门语法的仓库、钉死版本和许可证；函数 / 类 / 模块节点在该版本的节点类型里是否存在；Windows 原生构建按 v3 §八 记为后续依赖 change 的成本。不把这些 crate 写进 `Cargo.toml`。验证：`spike-notes.md` 有这四门的仓库、许可证和节点是否存在；`git diff -- Cargo.toml crates` 为空

## 2. 结论 ADR

- [x] 2.1 按 D3 用 spike 记录写 `docs/adr/ADR-013-index-source.md`。六段齐全，状态 Accepted。决策只选定一条：要么自研，要么恰好一个许可证为 Apache-2.0 或 MIT 的索引器。决策段不把调用边精度写成理由。后果段写明调用边精度留在 Phase 1（v3 §4.1），且不替换 LanceDB 与 SQLite 边表。引用指向 `spike-notes.md`、v3 §4.4 与 ADR-009。不改 ADR-009 正文。验证：六段都在；决策段没有调用边精度作为理由；`git diff -- docs/adr/ADR-009-build-vs-buy.md` 为空
- [x] 2.2 在 `docs/adr/README.md` 为 ADR-013 加一行，状态 Accepted。验证：`docs/adr/` 中 ADR-001 至 ADR-012 共 12 份、ADR-013 一份、GPUI 观察记录一份，索引行与这些文件一一对应；ADR-001 至 ADR-012 的文件没有被修改
- [x] 2.3 把 `openspec/specs/decision-records/spec.md` 的 Purpose 收窄为：批次一 ADR-001 至 ADR-012 仍只转写基线；ADR-013 是索引来源结论，允许新决策。验证：Purpose 含这两句，需求正文留给本 change 的 delta，不在主 spec 里提前改写

## 3. 验收

- [x] 3.1 `cargo test --workspace` 退出码 0。本 change 不改生产代码，这条确认原有测试仍绿
- [x] 3.2 `cargo tree --workspace` 的直接第三方仍仅为 rusqlite、lancedb、sha2 三系
- [x] 3.3 `openspec validate compare-index-build-vs-buy --strict` 通过
- [x] 3.4 把本 change 里 `decision-records` delta 的每条场景指到 ADR-013、`spike-notes.md` 或未改动的批次一文件。核对表追加在本文件末尾

## Workflow follow-up

- 审阅通过后归档。归档时核对主 spec 的 Purpose 仍是 2.3 收窄后的那句。
- 选定的索引来源另开实现 change。本 change 不实现解析器。

## 场景覆盖

| 场景 | 覆盖 |
| --- | --- |
| 批次一 ADR 覆盖面「文件齐全」 | `docs/adr/`：ADR-001…012、ADR-013、`OBSERVATION-gpui.md`；`docs/adr/README.md` 索引一一对应 |
| 批次一 ADR 覆盖面「主题映射」 | ADR-001…012 文件未改；主题仍与脚手架 design 第 3 节映射表一致 |
| ADR 与基线一致「无新决策」 | 审阅范围限于 ADR-001…012；本 change 未改这些文件 |
| ADR 与基线一致「评审语义保持」 | 同上；ADR-013 不在本条范围内 |
| 索引来源只选一条「选定自研」 | 未触发（决策为包装） |
| 索引来源只选一条「选定包装」 | `docs/adr/ADR-013-index-source.md` 决策段：codebase-memory-mcp、MIT |
| 映射记录支撑结论「进入映射的候选都有记录」 | `spike-notes.md` 许可证表 + 四份映射表 |
| 映射记录支撑结论「映射成立的含义」 | `spike-notes.md` codebase-memory-mcp 映射「成立」行与字段表 |
| 映射记录支撑结论「许可证不符则不进入映射」 | `spike-notes.md` Serena / GitNexus / repowise「排除」 |
| 调用边精度不作为裁决「精度差异不决定选型」 | ADR-013 决策段无调用边理由；后果段写明精度留 Phase 1；spike 调用边列仅记录 |
| 结论不替换已定存储「决策门仍在」 | ADR-009 仍 Accepted、未改；ADR-013 引用指向 ADR-009 |
| 结论不替换已定存储「存储与边表不变」 | ADR-013 决策段：不替换 LanceDB 与 SQLite 边表 |
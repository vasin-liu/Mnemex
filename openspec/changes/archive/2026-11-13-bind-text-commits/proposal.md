# Proposal

## Why

文本摄取已经能让文档章节和磁盘对齐，但每条文档章节的 `commit` 仍是空的。v3 §4.3 把 commit 绑定和 freshness 放在记忆面，ADR-007 的 freshness 又依赖 git；v3 §七 Phase 0 的 Git 分析还没做。分支一切换，库里看不出这些正文属于哪一次提交。

## What Changes

- 扫描目录落在 Git 工作区里时，调用本机 `git`。某个文本路径的工作区字节与该路径在 `HEAD` 上的 blob 一致时，这条路径上的文档章节写入 `HEAD` 的提交标识。对象标识仍只由相对路径和标题路径决定。
- 不是 Git 仓库、路径未跟踪，或工作区字节与 `HEAD` blob 不一致：这些章节的 `commit` 为空，索引成功。非 UTF-8 而保留下来的旧章节不改它已有的 `commit`。
- 从扫描目录向上能找到 `.git`（目录或文件），但 `git` 无法执行或无法解析 `HEAD`：整次索引在对账事务之前失败，不删除、不改写已有行。
- 同一对象还在、只是 `HEAD` 变了：同一事务里更新 `commit_sha`，不追加事件。正文变化仍走现有对账，并在同一事务里按上面的规则写下新的 `commit`。
- 不新增依赖，不升模式版本。不解析代码，不创建 `CommitEvent`，不计算 freshness，不打开向量库。

## Capabilities

### New Capabilities

（无。提交绑定是文本摄取写到已有 `commit_sha` 列上的行为，不单立能力。）

### Modified Capabilities

- `text-ingest`: 成功索引后，文档章节的 `commit` 按工作区与 `HEAD` blob 是否一致来填写或清空；Git 读取失败时不写入。
- `sqlite-schema`: 文档同步可以更新留存文档章节的 `commit_sha`，且不因此追加或改写事件。

## Impact

- `mnemex-ingest`：在扫描之后解析提交标识，并让对账计划带上 `commit` 差异。继续只依赖 `mnemex-core` 与 `sha2`，用标准库调用 `git`。
- `mnemex-store`：文档同步事务增加对 `commit_sha` 的更新。不新增迁移。
- `mnemex-cli`：扫描成功且提交解析成功之后才打开对账事务。仍然不调用 `LanceVectorStore`。
- 不改知识对象五种类型、四语言解析、sidecar 与 UI。

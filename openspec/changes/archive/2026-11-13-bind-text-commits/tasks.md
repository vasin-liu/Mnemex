# Tasks

## 1. 对账计划里的提交标识（TDD）

- [x] 1.1 红测试（无 IO）：留存章节的提交标识与本次章节不同时，计划给出该对象的提交标识更新，内容哈希不变则不给出哈希更新；两者都不同时，两类更新都有；提交标识相同且正文不变则计划为空；非 UTF-8 路径上的已有章节不产生提交标识更新；新章节的提交标识留在待插入章节上。确认测试失败（红）
- [x] 1.2 绿实现：按 D4 给 `TextSection`、`StoredSection` 和 `TextSyncPlan` 加上提交标识。`plan_text_sync` 只对本次有章节的留存对象比较提交标识。验证 `cargo test -p mnemex-ingest --lib` 通过

## 2. 存储更新 commit_sha（TDD）

- [x] 2.1 红测试：用真实 SQLite，文档同步把留存文档章节的 `commit_sha` 换成新值后，读回等于新值，创建事件仍是一条；把已有 `commit_sha` 更新为空后，读回为空，事件仍在；同时存在的另一种带 `commit_sha` 的知识对象保持原值；同步前后 `user_version` 相同。确认测试失败（红）
- [x] 2.2 绿实现：按 D5 在 `DocumentSync` 中增加提交标识更新，并在 `sync_documents` 的同一事务里只更新文档章节的 `commit_sha`。`list_document_sections` 读出该列。不新增迁移。验证 `cargo test -p mnemex-store` 通过

## 3. 本机 git 解析（TDD）

- [x] 3.1 红测试：在临时目录用本机 `git` 建仓库。没有 `.git` 时解析成功且提交标识为空；已提交且未改动的文本等于 `HEAD` 的原始字节；未跟踪文件和已改动文件的提交标识为空；同一 Markdown 两个章节的提交标识相同；扫描目录是工作区子目录时仍能对上 blob；只有一个无法解析 `HEAD` 的 `.git` 时解析失败。确认测试失败（红）
- [x] 3.2 绿实现：按 D1、D2 用 `std::process::Command` 调用 `git`，不经过 shell，不新增 crate。非 UTF-8 路径不参加比较。验证 `cargo test -p mnemex-ingest` 通过

## 4. 索引命令（TDD）

- [x] 4.1 红测试：对临时目录执行 `mnemex index`。不是 Git 工作区时提交标识为空且索引成功；已提交未改动的文件（含同一文件两个章节）提交标识等于 `HEAD`；未跟踪文件提交标识为空；改动已提交文件后提交标识为空；不改该文件的新提交使 `HEAD` 变化后，对象标识不变、提交标识等于新 `HEAD`、创建事件仍是一条、对象数与 chunk 数不变；改写并提交后内容哈希和提交标识都变为新值，创建事件仍是一条；只改写不提交时内容哈希更新、提交标识为空、创建事件仍是一条；已绑定的文件改成非 UTF-8 后章节和提交标识都保持；已成功绑定后把 `.git` 换成无法解析 `HEAD` 的条目，再次索引失败，原章节、chunk 和提交标识仍在；上述成功路径的库文件父目录不出现向量数据集子目录。确认测试失败（红）
- [x] 4.2 绿实现：按 D3，扫描成功且提交解析成功之后才 `sync_documents`。新对象写入解析得到的提交标识，留存对象应用 D4 的提交标识更新。解析失败不打开对账事务。仍然不调用 `LanceVectorStore::open`。验证 `cargo test -p mnemex-cli` 通过

## 5. 验收

- [x] 5.1 `cargo build --workspace` 退出码 0
- [x] 5.2 `cargo test --workspace` 退出码 0
- [x] 5.3 `cargo clippy --workspace` 无 error
- [x] 5.4 `cargo tree --workspace` 的直接第三方仍仅为 rusqlite、lancedb、sha2 三系
- [x] 5.5 `openspec validate bind-text-commits --strict` 通过
- [x] 5.6 把 `text-ingest` 与 `sqlite-schema` 这两份 delta 的全部场景逐条指到测试，核对表写在本文件末尾

## Workflow follow-up

- 人工审阅通过后再执行 `/opsx-apply`。
- 验收通过后用 `openspec archive` 归档，不手改 `openspec/specs/`。

## 场景覆盖

| 场景 | 覆盖 |
| --- | --- |
| text-ingest / 已提交且未改动的文件 | `mnemex-ingest` `committed_unchanged_file_binds_head`；`mnemex-cli` `index_binds_committed_sections_to_head` |
| text-ingest / 目录不是 Git 工作区 | `mnemex-ingest` `no_git_leaves_commits_empty`；`mnemex-cli` `index_outside_git_leaves_commit_empty` |
| text-ingest / 未跟踪文件 | `mnemex-ingest` `untracked_and_dirty_files_have_empty_commits`；`mnemex-cli` `index_leaves_untracked_and_dirty_commits_empty` |
| text-ingest / 已提交文件有未提交改动 | 同上 dirty 路径；`mnemex-cli` `index_rewritten_without_commit_clears_commit` |
| text-ingest / 编码变坏时提交不变 | `mnemex-cli` `undecodable_file_keeps_bound_commit`；`mnemex-ingest` reconcile `undecodable_path_keeps_the_stored_section` |
| text-ingest / 正文未变但 HEAD 变了 | `mnemex-cli` `index_updates_commit_when_head_moves_without_body_change`；`mnemex-ingest` reconcile `commit_change_without_body_change_updates_only_the_commit` |
| text-ingest / 正文变化且与新 HEAD 一致 | `mnemex-cli` `index_rewritten_and_committed_body_updates_hash_and_commit` |
| text-ingest / 正文变化但与 HEAD 不一致 | `mnemex-cli` `index_rewritten_without_commit_clears_commit` |
| text-ingest / HEAD 无法解析时原库不变 | `mnemex-cli` `broken_git_after_bind_leaves_the_database`；`mnemex-ingest` `broken_git_dir_fails_the_bind` |
| sqlite-schema / 留存章节换上新的提交标识 | `mnemex-store` `updating_a_section_commit_keeps_events_and_other_kinds` |
| sqlite-schema / 提交标识被清空 | 同上 |
| sqlite-schema / 其他类型的提交标识不动 | 同上 |
| sqlite-schema / 模式版本不提高 | 同上 |

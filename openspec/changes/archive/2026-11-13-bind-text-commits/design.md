# Design

## Context

见 proposal.md 的 Why。现状：`scan_text` 不读 Git；`TextSection` 和 `StoredDocumentSection` 都没有提交标识；`plan_text_sync` 只比较路径、对象标识、内容哈希和 chunk 标识；`DocumentSync` 能更新 `content_hash`，不能更新 `commit_sha`。`knowledge_objects.commit_sha` 已在模式里，`user_version` 由 `SCHEMA_VERSION` 决定，当前没有待加的迁移。`sync_documents` 在调用回调之前就已经打开事务。对象标识来自「相对路径 + `/` + 标题路径」。

## Goals / Non-Goals

**Goals:**

- 提交标识的解析放在 `mnemex-ingest`，对账计划仍是纯函数，落库仍在 `mnemex-store`。
- Git 读取失败发生在 `sync_documents` 之前。
- 留存章节的 `commit_sha` 与内容哈希可以在同一个事务里更新。

**Non-Goals:**

- 见 proposal 的范围。此处再钉死四条：不写 `freshness`；不新增 `CommitEvent` 对象；不读 `.gitignore`；扫描超级仓库时，不为子模块里的文件改用子模块的 `HEAD`。

## Decisions

### D1 先找最近的 `.git`，再决定要不要调用 git

从扫描目录向上找第一个名为 `.git` 的目录或文件，找到文件系统根为止。找不到：不启动 `git`，本次产生的章节提交标识全部为空。找到了：必须能解析该工作区的 `HEAD`，否则整次解析失败。备选：一律调用 `git rev-parse`，用退出码区分「不是仓库」和「仓库坏了」——两者都会失败，无法保住「不是仓库时索引仍成功」，否决。

用 `std::process::Command` 调用 `git`，不经过 shell。工作目录用 `-C` 指到扫描目录。不新增 crate。

### D2 按 blob 标识比较字节，提交标识取 HEAD

先取 `HEAD` 的十六进制标识，再取 `git ls-tree -r -z --full-name HEAD` 的路径到 blob 标识（`--full-name` 保证路径相对工作区根，即使 `-C` 指到子目录）。扫描目录若不是工作区根，blob 路径要加上工作区根到扫描目录的相对前缀，分隔符用 `/`。对本次产生了章节的每个文本路径，用 `git hash-object --stdin-paths --no-filters` 计算工作区文件的 blob 标识（路径按换行分隔；本机 Windows 上的 git 不接受 `hash-object -z`，扫描路径也不含换行）。与 `HEAD` 中该路径的 blob 标识相同，则该路径上每个章节的提交标识都是 `HEAD` 的原始字节（40 位十六进制解码为 20 字节，64 位解码为 32 字节）。路径不在这棵树里，提交标识为空，这不是失败。

`hash-object` 失败、`ls-tree` 失败、无法启动 `git`、无法解析 `HEAD`，或 `HEAD` 不是 40/64 位十六进制：整次解析失败。备选：用 `git status` 判断干净——那表示「Git 认为没改」，不是「字节与 `HEAD` blob 相同」，否决。备选：写入最后一次改动该路径的提交——确认过的规则是写 `HEAD`，否决。

非 UTF-8 路径不参加这次比较。

### D3 解析完成之后才打开对账事务

`index` 的顺序是 `scan_text`、按 D1/D2 解析提交标识、成功后才 `sync_documents`。解析失败与扫描失败一样：进程失败，不调用 `sync_documents`。仍然不调用 `LanceVectorStore::open`。备选：在 `sync_documents` 的回调里调用 `git`——事务已经打开，失败路径要负责回滚，否决。

### D4 计划只比较留存且本次有章节的对象

`TextSection`、`StoredSection`、`StoredDocumentSection` 带上 `Option<CommitSha>`。`TextSyncPlan` 增加提交标识更新：对象标识，以及要写成的 `Option<CommitSha>`（`None` 表示清空）。`list_document_sections` 读出 `commit_sha` 原文。

非 UTF-8 路径上的已有章节仍整段保留，不产生提交标识更新。其余判定顺序不变。对象标识还在时，提交标识与本次章节不同就产生更新；内容哈希仍按原规则单独更新。两者可以同时出现。新章节的提交标识写在插入对象的 `SourceRefs.commit` 上。

`mnemex-store` 继续不依赖 `mnemex-ingest`。

### D5 只更新文档章节的 commit_sha

同一事务里对留存文档章节执行 `UPDATE knowledge_objects SET commit_sha = ?1 WHERE ko_id = ?2`，`None` 写成 `NULL`。不追加、不改写、不删除事件。不碰其他列，不碰其他类型。不新增迁移，`user_version` 保持打开时的值。备选：删掉对象再插入，以便复用现有插入路径——会换掉创建时间和创建事件，否决。

## Risks / Trade-offs

- [Windows 上 `core.autocrlf` 使工作区字节与 blob 不同] → 按 D2 不把 `HEAD` 写进去，提交标识为空。不把「Git 认为干净」当成字节一致。
- [本机没有 `git`，但父目录有一个碰巧叫 `.git` 的条目] → 索引失败，已有行不动。没有 `.git` 时不调用 `git`，索引仍成功。
- [子模块内的文本在超级仓库扫描里对不上 blob] → 提交标识为空。要绑定子模块时，把扫描目录放进该子模块。
- [只改文件后半段时，前一节正文的哈希没变，但整文件已经对不上 `HEAD`] → 该路径上每个章节的提交标识都清空，包括正文未变的那一节。
- [`commit_sha` 写成空会覆盖上一次成功绑定的值] → 这是「字节已不再属于该提交」。无法取得 `HEAD` 时不走这条更新。

## Migration Plan

没有模式迁移，也没有已发布的用户库。已有开发库在下一次成功索引时按 D4 补上或清空 `commit_sha`。回滚是 revert 本 change；库文件不需要降版本。

## Open Questions

（无。调用本机 `git`、比较的是 blob 字节、失败发生在事务之前，都已经写进上面的决定。）

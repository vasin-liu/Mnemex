# Spec Delta

## ADDED Requirements

### Requirement: 文档同步更新提交标识

文档同步 SHALL 能在同一事务内更新留存文档章节的 `commit_sha`，包括把它写成空。该更新 SHALL NOT 追加、改写或删除事件。其他类型知识对象的 `commit_sha` SHALL 保持不变。该更新 SHALL NOT 提高模式版本。

#### Scenario: 留存章节换上新的提交标识

- **WHEN** 一个仍有创建事件的文档章节在文档同步中更新 `commit_sha`
- **THEN** 读回的提交标识等于更新值，创建事件仍是原来那一条

#### Scenario: 提交标识被清空

- **WHEN** 一个已有 `commit_sha` 的文档章节在文档同步中把该列更新为空
- **THEN** 读回的提交标识为空，该对象的事件仍在

#### Scenario: 其他类型的提交标识不动

- **WHEN** 库中另有一种带 `commit_sha` 的知识对象，文档同步更新了某个文档章节的 `commit_sha`
- **THEN** 另一种类型的提交标识与同步前相同

#### Scenario: 模式版本不提高

- **WHEN** 对已有库执行一次只更新文档章节 `commit_sha` 的文档同步
- **THEN** 模式版本与同步前相同

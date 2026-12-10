# Phase 1 Rust 薄索引生产接入验收

## 测试证据

- Cargo 工作区夹具验证目标发现、外部与内联模块、静态路径属性、同名函数和仓库边界。调用夹具覆盖限定路径、导入别名、局部名称遮蔽和条件编译。
- 真实 SQLite 集成测试覆盖 v2 读取和迁移、保留旧文档、同一调用边的多个位置、重复索引、删除以及事务回滚。
- CLI 测试通过可执行文件执行索引、符号查询、调用查询和文本召回，并从结果中核对未解析引用及删除后的旧证据。
- 固定题初查发现 `if let` 初始化表达式中的调用被误标为未解析。修正绑定作用域后，`structure-13` 和 `structure-14` 已用生产 CLI 单独复验通过。

## 对照与可复现性

对照二进制在接入前保存，用同一版固定题库运行。15 条结构题因旧 CLI 缺少入口而阻塞。30 条文本题中 29 条通过，`freshness-05` 在 Git 子进程异常退出时未能完成。完整评测记录工作树起点、题库哈希和实际二进制哈希。

## 生产入口固定回归

[逐题报告](regression-report.json) 的完整门禁为 `pass`。45 条用例全部执行并通过，其中 8 条符号定位、7 条调用边、15 条决策召回、15 条过时检测。对照报告中已通过的文本案例均未回退，前次因 Git 异常而未完成的 `freshness-05` 本次也通过。

本次评测二进制来自当前未提交工作树，报告记录其实际 SHA-256 `B16559C60551C629FE7A246FA8E238440AFE8D8A4CEDA48ACA3D8EF31DFAFF45`。题库的资料修订由题库本身固定。

生成报告后，workspace 测试定位到 v1 迁移夹具仍把升级和重开后的版本断言写死为 2。夹具现在核对升级达到当前模式版本、重开保持相同版本，并继续验证旧内容保留和新内容可检索。

## Windows x64 最低 Rust 版本

Rust 1.94.0 的下列检查通过，覆盖 CLI 及其依赖的摄取和存储代码。冷构建所需的 [官方 protoc 37.0](https://github.com/protocolbuffers/protobuf/releases/tag/v37.0) 经发布摘要校验后置于 `target`，本次通过命令环境中的 `PROTOC` 指定。

```powershell
$env:PROTOC = (Resolve-Path 'target/phase1-protoc-37/bin/protoc.exe').Path
rtk proxy cargo +1.94.0 check --offline --locked --target x86_64-pc-windows-msvc --target-dir target/tree-sitter-admission-msrv -p mnemex-cli
```

## Workspace 验收

稳定工具链的 Windows x64 workspace 锁定构建、测试与 Clippy 均通过。测试沿用两项忽略标记。Clippy 报告四条可合并条件的风格告警，另有既有未使用依赖告警。OpenSpec 本变更严格校验及全量严格校验均通过。

```powershell
rtk proxy cargo test --offline --locked --workspace --jobs 3
rtk proxy cargo build --offline --locked --workspace --jobs 3
rtk proxy cargo clippy --offline --locked --workspace --jobs 3
rtk openspec validate integrate-phase1-rust-thin-index --strict
rtk openspec validate --all --strict
```

# serde_json 运行时依赖验证

## 版本与锁文件

本变更为 `mnemex-ingest` 添加了 `serde_json 1.0.157` 的直接依赖声明，锁文件在该 crate 的依赖列表中新增一项。已锁定的包版本和校验值沿用 Tree-sitter 准入结果。上游声明 MIT OR Apache-2.0。该版本涵盖 [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649)、[RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650) 与 [RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659) 的修复。

## 运行时特性与测试

Windows x64 MSVC 的摄取 crate 普通依赖树显示 `serde_json` 启用默认 `std`。直接依赖声明未开启 `preserve_order`。依赖声明前，合成 Cargo 元数据测试因 `E0433` 失败。加入依赖后，测试通过，核对了工作区成员与包含 Unicode 转义的目标路径。

Rust 1.94.0 上，摄取 crate 的锁定构建与 24 项测试均通过。

本次直接依赖的普通依赖包括 `itoa`、`memchr`、`serde_core` 和 `zmij`。前三项分别采用 MIT 或 Apache-2.0、MIT、MIT 或 Apache-2.0，`zmij` 采用 MIT。Windows x64 workspace 仍合并启用 `preserve_order`。既有 LanceDB 普通依赖声明已启用该特性，Tree-sitter 构建依赖也启用了它。对应的 `indexmap` 与 Zlib 许可的 `foldhash` 已在变更前的锁文件中，新增摄取依赖边没有引入额外可选特性。发布前仍按 Tree-sitter 准入记录复核实际制品与适用声明。

```powershell
rtk proxy cargo +1.94.0 build --offline --locked --target x86_64-pc-windows-msvc --target-dir target/tree-sitter-admission-msrv -p mnemex-ingest
rtk proxy cargo +1.94.0 test --offline --locked --target x86_64-pc-windows-msvc --target-dir target/tree-sitter-admission-msrv -p mnemex-ingest
```

## Workspace 验收

Windows x64 MSVC 使用稳定工具链执行 workspace 锁定构建、测试和 Clippy，三项均通过。测试沿用两项忽略标记。Cargo 对尚未在生产路径使用的 `serde_json` 和 Tree-sitter 依赖发出未使用警告。OpenSpec 全量严格校验通过 12 项。

```powershell
rtk proxy cargo build --offline --locked --workspace
rtk proxy cargo test --offline --locked --workspace
rtk proxy cargo clippy --offline --locked --workspace
rtk openspec validate --all --strict
```

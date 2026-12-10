# Tree-sitter 生产依赖准入核查

## 发行与维护复核

2026-12-08 复核上游发行页。Tree-sitter 最新稳定版为 0.27.2，近期发行包括 0.27.0、0.27.1、0.27.2，后者包含 Windows 符号可见性修复。Rust 语法包最新稳定版为 0.24.2，发行页保留 0.24.0 至 0.24.2 的记录。Cargo 已解析并编译两项 registry 发布包。[Tree-sitter 发行记录](https://github.com/tree-sitter/tree-sitter/releases) · [Rust 语法包发行记录](https://github.com/tree-sitter/tree-sitter-rust/releases)

独立探针的 RustSec 快照与上游核查见 `openspec/changes/archive/2026-12-08-verify-tree-sitter-rust-parser/verification.md`。workspace 原锁定的 `serde_json 1.0.154` 会被 Tree-sitter 构建脚本复用。锁文件将它更新到两条公告的修复版本 `1.0.157`，另新增 `tree-sitter`、`tree-sitter-rust`、`tree-sitter-language` 和 `streaming-iterator` 四个包。[RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html) · [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html)

## Windows x64 MSVC 依赖及许可

workspace 反向特性树显示 `tree-sitter` 只启用 `std`。运行库启用 `regex/unicode`，Rust 语法包只依赖 `tree-sitter-language` 和构建工具 `cc`。两个上游均由 `cc` 编译原生 C 代码。

| 范围 | 组件 | Cargo 许可 |
| --- | --- | --- |
| 普通 | tree-sitter 0.27.2、tree-sitter-rust 0.24.2、tree-sitter-language 0.1.9 | MIT |
| 普通 | regex 1.13.1、regex-automata 0.4.18、regex-syntax 0.8.11、streaming-iterator 0.1.9 | MIT OR Apache-2.0 |
| 普通，memchr 也用于构建 | aho-corasick 1.1.5、memchr 2.8.3 | Unlicense OR MIT，可选 MIT |
| 构建 | cc 1.11.1、find-msvc-tools 0.1.15、shlex 2.0.1、serde_json 1.0.157、serde_core 1.0.229、itoa 1.0.19、hashbrown 0.17.1 | MIT OR Apache-2.0 |
| 构建 | equivalent 1.0.3、indexmap 2.14.2 | Apache-2.0 OR MIT |
| 构建 | zmij 1.0.23 | MIT |
| 构建 | foldhash 0.2.0 | Zlib |

本次适用用户确认的个人本地使用范围。保留 `regex-syntax` 发布包的 `src/unicode_tables/LICENSE-UNICODE` 和 `foldhash` 的 `LICENSE` 作为许可证核查依据。Tree-sitter 构建图中 `foldhash` 来自 `serde_json/preserve_order`。发布前按实际制品复核构建、链接与分发边界，并随附适用的上游声明。[Unicode 数据声明](https://docs.rs/crate/regex-syntax/0.8.11/source/src/unicode_tables/LICENSE-UNICODE) · [foldhash Zlib 声明](https://docs.rs/crate/foldhash/0.2.0/source/LICENSE)

## 复现命令

接入前，新增测试因两个 crate 未声明而报 `E0433`。接入后，用 Rust 1.94.0 在 `x86_64-pc-windows-msvc` 上锁定构建通过，`mnemex-ingest` 的 23 项测试全部通过。新增测试实际加载 ABI 15 的语法，解析合成 Rust 源码，并核对函数名的字节范围及起止行列。该次 MSRV 验证使用 `--offline --target-dir target/tree-sitter-admission-msrv` 隔离编译产物。

```powershell
rtk proxy cargo +1.94.0 tree --locked --workspace --target x86_64-pc-windows-msvc -e features -i tree-sitter
rtk proxy cargo +1.94.0 tree --locked --target x86_64-pc-windows-msvc -p mnemex-ingest -e normal,build -f '{p} [{l}]'
rtk proxy cargo +1.94.0 build --locked --target x86_64-pc-windows-msvc -p mnemex-ingest
rtk proxy cargo +1.94.0 test --locked --target x86_64-pc-windows-msvc -p mnemex-ingest
rtk proxy cargo build --workspace --locked
rtk proxy cargo test --workspace --locked
rtk proxy cargo clippy --workspace --locked
rtk proxy openspec validate admit-tree-sitter-rust-dependencies --strict
rtk proxy openspec validate --all --strict
```

## 验收结果

Windows x64 MSVC 上，稳定工具链 Rust 1.100.0 的 workspace 锁定构建、测试和 Clippy 均通过。测试有两项沿用既有的忽略标记。Cargo 对两个尚未被生产代码调用的 Tree-sitter 依赖发出 `unused_dependencies` 警告，生产索引接入由后续变更完成。OpenSpec 全量严格校验通过 11 项。

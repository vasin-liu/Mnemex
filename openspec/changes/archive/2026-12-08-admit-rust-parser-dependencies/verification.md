# Rust 解析依赖准入结论

**暂缓当前组合的生产准入。** Windows 技术验证通过。普通依赖闭包包含 `unicode-ident`，其 Unicode-3.0 条款超出仓库默认 MIT / Apache-2.0 准入范围。保留 ADR-016 的薄索引路线，解析器选型等待替代依赖评审。生产 Cargo 清单未变更。

## 版本、维护与许可证

2026-12-08 查询 crates.io 固定版本元数据，表中各版本是查询时最新且未撤回的稳定版，均声明 Rust 1.71。发布记录和本地发布包内容已核对。

| crate | 版本 | 该版发布日期（UTC） | 发布包许可 |
| --- | --- | --- | --- |
| syn | 3.0.10 | 2026-11-09 | MIT OR Apache-2.0 |
| proc-macro2 | 1.0.107 | 2026-07-19 | MIT OR Apache-2.0 |
| quote | 1.0.47 | 2026-07-19 | MIT OR Apache-2.0 |
| unicode-ident | 1.0.27 | 2026-10-12 | (MIT OR Apache-2.0) AND Unicode-3.0 |

归档实验的独立锁文件固定以上四项。Windows x64 的 Cargo 普通及构建依赖视图仅列这四项第三方包。syn 启用默认特性、full、visit，proc-macro2 启用默认特性和 span-locations。syn 直接依赖 unicode-ident，同时通过 proc-macro2 间接使用。发布包中的 `src/lib.rs` 引用标识符字符表，包内含 `LICENSE-UNICODE`。Unicode-3.0 要求随相关再分发在副本或随附文档中保留版权与许可声明。当前发布形态尚无独立的最终安装包清单，生产评审应以拟分发闭包为依据。

在 [RustSec 快照](https://github.com/RustSec/advisory-db/tree/b5747e8b3a855e37e7667a550df07110e553de13) 的 `crates/` 下未发现这四个包的公告目录。该结果限于该快照。

在临时项目关闭两项直接依赖的默认特性，保留 syn 的 full、visit、parsing 和 proc-macro2 的 span-locations 后，Cargo 仍编译 unicode-ident。探针因 `syn::spanned` 需要 printing 而编译失败。该实测用于确认缩减特性没有消除许可阻塞。

参考 [syn](https://crates.io/crates/syn/3.0.10)、[proc-macro2](https://crates.io/crates/proc-macro2/1.0.107)、[quote](https://crates.io/crates/quote/1.0.47)、[unicode-ident](https://crates.io/crates/unicode-ident/1.0.27) 和 [Unicode License v3](https://www.unicode.org/license.txt)。

## Windows 复现

从仓库根目录用 PowerShell 执行。沿用归档实验的清单和锁文件。

```powershell
$probe = 'openspec/changes/archive/2026-12-04-verify-rust-thin-index/experiment'
$env:RUSTUP_TOOLCHAIN = '1.94.0'
cargo tree --locked --offline --manifest-path "$probe/Cargo.toml" --target x86_64-pc-windows-msvc -e features,no-dev
cargo test --locked --offline --manifest-path "$probe/Cargo.toml"
pwsh -NoProfile -File "$probe/Measure-Structure.ps1" -Report (Join-Path $env:TEMP 'mnemex-rust-parser-admission.json')
```

资料固定提交为 `a94839eb0a2950c6ba99d4ea74c6a8c980c63cd7`，题库 SHA-256 为 `C34B2F4A2299E9A7A99A42A4B674A2AD397408D72398C64AFCA0FBB374B45559`。2 项合成测试通过，8 条符号题均通过，7 条调用边如下。

| 用例 | 目标 | 结果 |
| --- | --- | --- |
| structure-09 | mnemex_cli::print_help（两个调用位置） | 通过 |
| structure-10 | mnemex_cli::index | 通过 |
| structure-11 | mnemex_cli::parse_index | 通过 |
| structure-12 | mnemex_ingest::scan::scan_text | 通过 |
| structure-13 | mnemex_ingest::git_bind::bind_text_commits | 通过 |
| structure-14 | mnemex_cli::sync_sections | 通过 |
| structure-15 | mnemex_ingest::reconcile::plan_text_sync | 通过 |

固定结构题内失败、未解析和误连均为 0。探针一次观测耗时 1289.54 ms，包含进程启动和输出。生产 CLI 验收仍待接入。

## 替代候选

优先评估 `tree-sitter 0.27.2` 和 `tree-sitter-rust 0.24.2`。crates.io 查询时两者为最新稳定版，顶层均声明 MIT。此前 Rust 语法单元的 MSVC 对象编译支持进一步验证，当前这组 crate 的完整依赖许可、Windows 构建及结构题尚待独立评审。替代解析器须输出可核对的语法节点位置，并用薄索引自身的作用域和导入逻辑验证调用目标。若实际依赖闭包仍超出许可范围，提交结果供裁决。

[Tree-sitter runtime](https://crates.io/crates/tree-sitter/0.27.2) · [Rust grammar](https://crates.io/crates/tree-sitter-rust/0.24.2)

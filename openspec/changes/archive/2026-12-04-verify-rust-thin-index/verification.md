# Rust 薄索引验证

## 结论

建议重新评审 ADR-013。独立 Rust 探针在固定题库中定位了全部 8 个符号，并给出全部 7 条调用边的可复核证据。该实验使用人工核对的六个模块入口，适用于评估固定样本的实现成本与准确性。生产依赖许可仍需单独评审。

## 依赖与工具链

Windows x64 目标为 `x86_64-pc-windows-msvc`。独立清单与锁文件放在 `experiment/`，workspace 的生产依赖保持原样。crates.io 发布元数据显示下表版本均未撤回，包元数据声明 MSRV 为 1.71。

| 组件 | 固定版 | 发布时间（UTC） | 许可证 |
| --- | --- | --- | --- |
| syn | 3.0.10 | 2026-11-09 | MIT OR Apache-2.0 |
| proc-macro2 | 1.0.107 | 2026-07-19 | MIT OR Apache-2.0 |
| quote | 1.0.47 | 2026-07-19 | MIT OR Apache-2.0 |
| unicode-ident | 1.0.27 | 2026-10-12 | (MIT OR Apache-2.0) AND Unicode-3.0 |

候选包与当前仓库锁文件版本一致。unicode-ident 的 Unicode 数据许可须在生产准入时单独核对。实验复用了本机已安装的依赖，并通过 Cargo 离线构建。

在 [RustSec 公告库快照](https://github.com/RustSec/advisory-db/tree/7a3b44c6877a878e00632e8177af5636e07403ee) 的 `crates/` 下未检出上述四个包的公告目录。发布记录以 crates.io 固定版本元数据为准。

## 复现

在仓库根目录运行。依赖需先按锁文件进入本地 Cargo 缓存。

```powershell
$experiment = 'openspec/changes/archive/2026-12-04-verify-rust-thin-index/experiment'
$env:RUSTUP_TOOLCHAIN = '1.94.0'
cargo test --locked --offline --manifest-path "$experiment/Cargo.toml"
$report = Join-Path $env:TEMP 'mnemex-rust-thin-index.json'
pwsh -NoProfile -File "$experiment/Measure-Structure.ps1" -Report $report
Get-Content -Raw $report
Remove-Item Env:RUSTUP_TOOLCHAIN
```

使用资料提交 `a94839eb0a2950c6ba99d4ea74c6a8c980c63cd7`，现有题库 SHA-256 为 `C34B2F4A2299E9A7A99A42A4B674A2AD397408D72398C64AFCA0FBB374B45559`。Rust 1.100.0 的一次实测读取六个文件，共 44,208 字节。探针含进程启动与输出耗时 619.43 ms，计时排除编译、解包和报告写入。

Rust 1.94.0 x64 MSVC 复跑时，两项合成测试和 15 项结构题均通过。该次探针耗时 199.54 ms。两次测量为独立单次观测。

## 逐题结果

| 用例 | 证据 | 位置 |
| --- | --- | --- |
| structure-01 | main | main.rs 22:4 |
| structure-02 | index | main.rs 49:4 |
| structure-03 | parse_index | main.rs 82:4 |
| structure-04 | sync_sections | main.rs 108:4 |
| structure-05 | new_section | main.rs 153:4 |
| structure-06 | print_help | main.rs 182:4 |
| structure-07 | adr_status | recall.rs 122:4 |
| structure-08 | replacement_target | recall.rs 131:4 |
| structure-09 | main → mnemex_cli::print_help | main.rs 26:13、43:13 |
| structure-10 | main → mnemex_cli::index | main.rs 33:26 |
| structure-11 | index → mnemex_cli::parse_index | main.rs 50:27 |
| structure-12 | index → mnemex_ingest::scan::scan_text | main.rs 57:28 |
| structure-13 | index → mnemex_ingest::git_bind::bind_text_commits | main.rs 64:23 |
| structure-14 | index → mnemex_cli::sync_sections | main.rs 75:23 |
| structure-15 | sync_sections → mnemex_ingest::reconcile::plan_text_sync | main.rs 120:20 |

15 条全部通过。7 条调用边包含 8 个调用位置，样本内未解析和误连均为 0。structure-09 在固定文件有两个满足预期片段的调用位置，两处都指向同一定义。合成测试验证显式导入及重导出、符号与调用位置、形参遮蔽和不同 crate 的重名，后两类无法确定的调用保持未解析。

## 覆盖限制

探针按显式模块清单解析顶层自由函数。作用域验证保守地在整个函数体识别局部模式绑定，部分合法调用因此可能未解析。调用位置可以在外层函数所含的闭包中，证据表示静态归属。自动 crate 发现、条件编译求值、宏展开、方法分派和完整类型解析尚待生产接入评审。实验结果不解除主评测入口中 15 条结构题的阻塞。

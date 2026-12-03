# Phase 1 工程记忆回归评测

在仓库根目录用 PowerShell 7.2 或更新版本执行。先构建当前提交的 CLI，记录被测源码提交。题库会从自身记录的提交读取资料，评测用临时 Git 副本和独立 SQLite 索引。

```powershell
cargo build -p mnemex-cli
$revision = git rev-parse HEAD
$binary = 'target/debug/mnemex.exe'

./eval/phase1/Test-Corpus.ps1
./eval/phase1/Test-Results.ps1
./eval/phase1/Test-Run.ps1 -Binary $binary

$smokeReport = Join-Path $env:TEMP 'mnemex-phase1-smoke.json'
./eval/phase1/Run.ps1 -Binary $binary -BinaryRevision $revision -Smoke -Report $smokeReport

$report = Join-Path $env:TEMP 'mnemex-phase1-full.json'
./eval/phase1/Run.ps1 -Binary $binary -BinaryRevision $revision -Report $report
```

复跑时可用 `-Compare` 指向此前用同版题库生成的报告。`regressions` 提供从通过变为失败的案例及本次证据。报告同时记录题库哈希、资料提交、被测源码提交和二进制哈希。

报告逐题保留预期证据、实际输出和判定理由。运行结束并生成报告后，可通过 `gate` 检查完整门禁状态。结构入口尚未接入时，结构案例记为阻塞，调用边作为结构查询的子集单列。冒烟运行只覆盖题库子集。

## 首份基线

[首版逐题报告](baseline.json) 的资料版本和被测 CLI 源码版本均为 `a94839eb0a2950c6ba99d4ea74c6a8c980c63cd7`。首版题库可从提交 `11a9b09` 复核。当前题库修订了 `recall-02` 与 `freshness-02`，用 ADR-002 决策原文里的“哈希校验”作为查询。

| 类别 | 通过 | 失败 | 阻塞 |
| --- | ---: | ---: | ---: |
| 结构查询 | 0 | 0 | 15 |
| 其中调用边 | 0 | 0 | 7 |
| 决策召回 | 11 | 4 | 0 |
| 过时检测 | 13 | 2 | 0 |

`recall-10` 的完整问句命中历史实测记录，缺少 ADR-010 决策章节。`recall-15` 的技术术语查询命中两个预期章节，但备选方案排在正式决策前。两个失败的过时检测案例均缺少待核验的预期章节。

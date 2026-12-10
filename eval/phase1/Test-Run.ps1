#requires -Version 7.2
param([Parameter(Mandatory)][string]$Binary)
$ErrorActionPreference = 'Stop'
$reportPath = Join-Path ([IO.Path]::GetTempPath()) "mnemex-eval-$([guid]::NewGuid()).json"
$revision = git rev-parse HEAD
if ($LASTEXITCODE -ne 0) { throw 'Unable to resolve the binary source commit' }
$sourceRevision = (Get-Content -Raw "$PSScriptRoot/cases.json" | ConvertFrom-Json).revision
try {
    & "$PSScriptRoot/Run.ps1" -Binary $Binary -BinaryRevision $revision -Report $reportPath -Smoke
    $report = Get-Content -Raw -LiteralPath $reportPath | ConvertFrom-Json
    if ($report.results.Count -ne 3 -or $report.gate -ceq 'pass') { throw 'Unexpected smoke report' }
    $freshness = $report.results | Where-Object id -ceq 'freshness-10'
    if ($freshness.status -cne 'pass' -or $freshness.output -cnotcontains "索引提交 $sourceRevision") {
        throw "Expected modified source to remain associated with its original index. $($freshness.reason)"
    }
    if (($report.results | Where-Object id -ceq 'structure-01').status -cne 'pass') {
        throw 'Expected the production CLI to return the pinned definition'
    }
    $incompatibleBinary = (Get-Command git -CommandType Application | Select-Object -First 1).Source
    & "$PSScriptRoot/Run.ps1" -Binary $incompatibleBinary -BinaryRevision $revision -Report $reportPath -Smoke
    $failures = (Get-Content -Raw -LiteralPath $reportPath | ConvertFrom-Json).results | Where-Object status -ceq 'fail'
    if (@($failures).Count -ne 3 -or @($failures | Where-Object reason -like '*index exited*').Count -ne 3) {
        throw 'Expected failed index commands to be traceable'
    }
} finally {
    if (Test-Path -LiteralPath $reportPath) { Remove-Item -LiteralPath $reportPath }
}

#requires -Version 7.2
param([Parameter(Mandatory)][string]$Report)
$ErrorActionPreference = 'Stop'
$repo = (git -C $PSScriptRoot rev-parse --show-toplevel)
if ($LASTEXITCODE -ne 0) { throw 'Unable to locate source repository' }
$corpusPath = Join-Path $repo 'eval/phase1/cases.json'
$corpus = Get-Content -Raw -LiteralPath $corpusPath | ConvertFrom-Json
$manifest = Join-Path $PSScriptRoot 'Cargo.toml'
cargo build --locked --offline --manifest-path $manifest
if ($LASTEXITCODE -ne 0) { throw 'Probe build failed' }
$binary = Join-Path $PSScriptRoot 'target/debug/tree-sitter-admission-probe.exe'

# Module names and crate-root aliases are checked against the fixed snapshot.
$modules = [ordered]@{
    mnemex_cli = 'crates/mnemex-cli/src/main.rs'
    'mnemex_cli::recall' = 'crates/mnemex-cli/src/recall.rs'
    mnemex_ingest = 'crates/mnemex-ingest/src/lib.rs'
    'mnemex_ingest::scan' = 'crates/mnemex-ingest/src/scan.rs'
    'mnemex_ingest::git_bind' = 'crates/mnemex-ingest/src/git_bind.rs'
    'mnemex_ingest::reconcile' = 'crates/mnemex-ingest/src/reconcile.rs'
}
$targets = @{
    'structure-09' = 'mnemex_cli::print_help'
    'structure-10' = 'mnemex_cli::index'
    'structure-11' = 'mnemex_cli::parse_index'
    'structure-12' = 'mnemex_ingest::scan::scan_text'
    'structure-13' = 'mnemex_ingest::git_bind::bind_text_commits'
    'structure-14' = 'mnemex_cli::sync_sections'
    'structure-15' = 'mnemex_ingest::reconcile::plan_text_sync'
}
$temp = Join-Path ([IO.Path]::GetTempPath()) "mnemex-thin-index-$([guid]::NewGuid())"
$null = New-Item -Path $temp -ItemType Directory
try {
    $archive = Join-Path $temp 'sources.zip'
    $paths = @($modules.Values)
    git -C $repo archive --format=zip -o $archive $corpus.revision -- @paths
    if ($LASTEXITCODE -ne 0) { throw 'Snapshot extraction failed' }
    Expand-Archive -LiteralPath $archive -DestinationPath $temp
    $arguments = @($modules.GetEnumerator() | ForEach-Object { "$($_.Key)=$($_.Value)" })
    Push-Location $temp
    try {
        $watch = [Diagnostics.Stopwatch]::StartNew()
        $lines = @(& $binary @arguments)
        $watch.Stop()
        if ($LASTEXITCODE -ne 0) { throw 'Index probe failed' }
    } finally {
        Pop-Location
    }
    $evidence = @($lines | ConvertFrom-Csv -Delimiter "`t")
    $results = foreach ($case in $corpus.cases | Where-Object category -ceq 'structure') {
        $expected = $case.expected
        $source = Get-Content -LiteralPath (Join-Path $temp $expected.path)
        $matching = if ($expected.symbol) {
            $evidence | Where-Object {
                $_.basis -ceq 'definition' -and $_.file -ceq $expected.path -and
                $_.symbol.EndsWith("::$($expected.symbol)") -and
                $source[[int]$_.line - 1].Substring([int]$_.column - 1).StartsWith($expected.symbol)
            }
        } else {
            $evidence | Where-Object {
                $_.file -ceq $expected.path -and $_.caller -ceq $expected.caller -and
                $_.symbol -ceq $expected.callee -and
                $source[[int]$_.line - 1].Contains($expected.callsite)
            }
        }
        $status = if (!$matching) { 'missing-or-ambiguous' }
        elseif ($expected.symbol) {
            if (@($matching).Count -eq 1) { 'pass' } else { 'missing-or-ambiguous' }
        }
        elseif ($matching | Where-Object { $_.target -and $_.target -cne $targets[$case.id] }) { 'wrong-target' }
        elseif ($matching | Where-Object { !$_.target }) { 'unresolved' }
        else { 'pass' }
        [ordered]@{ id = $case.id; status = $status; expected = $expected; evidence = @($matching) }
    }
    [ordered]@{
        revision = $corpus.revision
        corpusHash = (Get-FileHash -LiteralPath $corpusPath).Hash
        scanMilliseconds = [Math]::Round($watch.Elapsed.TotalMilliseconds, 2)
        inputBytes = ($paths | ForEach-Object { (Get-Item -LiteralPath (Join-Path $temp $_)).Length } | Measure-Object -Sum).Sum
        moduleCount = $modules.Count
        results = @($results)
    } | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $Report -Encoding utf8
} finally {
    $resolved = (Resolve-Path -LiteralPath $temp).Path
    if ($resolved -ceq [IO.Path]::GetFullPath($temp)) {
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}

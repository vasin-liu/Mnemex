#requires -Version 7.2
param(
    [Parameter(Mandatory)][string]$Binary,
    [Parameter(Mandatory)][ValidatePattern('^[a-f0-9]{40}$')][string]$BinaryRevision,
    [Parameter(Mandatory)][string]$Report,
    [string]$Compare,
    [switch]$WorkingTree,
    [switch]$Smoke
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
. "$PSScriptRoot/Corpus.ps1"
. "$PSScriptRoot/Results.ps1"
$repo = (Resolve-Path "$PSScriptRoot/../..").Path
$Binary = (Resolve-Path -LiteralPath $Binary).Path
$corpusPath = "$PSScriptRoot/cases.json"
$corpusBytes = [IO.File]::ReadAllBytes($corpusPath)
$corpusHash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($corpusBytes))
$corpus = [Text.Encoding]::UTF8.GetString($corpusBytes) | ConvertFrom-Json -AsHashtable
Assert-Corpus $corpus

function Invoke-Checked([string]$Program, [string[]]$Arguments) {
    $lines = @(& $Program @Arguments 2>&1 | ForEach-Object { "$_" })
    if ($LASTEXITCODE -ne 0) {
        throw "$(Split-Path -Leaf $Program) $($Arguments[0]) exited $LASTEXITCODE. $($lines -join ' ')"
    }
    $lines
}

function New-IndexedSnapshot([string]$Name) {
    $identity = "$Name-$([guid]::NewGuid())"
    $snapshot = Join-Path $temp $identity
    $database = Join-Path $temp "$identity.sqlite"
    $null = Invoke-Checked git @('-c', 'core.autocrlf=false', 'clone', '--quiet', '--shared', '--no-checkout', '--', $repo, $snapshot)
    $null = Invoke-Checked git @('-C', $snapshot, '-c', 'core.autocrlf=false', 'checkout', '--quiet', '--detach', $corpus.revision)
    $null = Invoke-Checked $Binary @('index', '--dir', $snapshot, '--db', $database)
    @{dir = $snapshot; db = $database}
}

function Update-Snapshot([string]$Directory, $Mutation) {
    $path = Join-Path $Directory $Mutation.path
    if ($Mutation.operation -ceq 'remove') {
        Remove-Item -LiteralPath $path
        return
    }
    $source = [IO.File]::ReadAllText($path)
    $pattern = [regex]::new('(?m)^## ' + [regex]::Escape($Mutation.heading) + '\r?$')
    if ($pattern.Matches($source).Count -ne 1) { throw '待修改章节必须恰好出现一次' }
    $source = $pattern.Replace($source, { param($match) "$($match.Value.TrimEnd("`r"))`n`n评测记录：索引后修改此章节。" }, 1)
    [IO.File]::WriteAllText($path, $source)
}

$binaryVersion = @(Invoke-Checked $Binary @('--version'))
$temp = Join-Path ([IO.Path]::GetTempPath()) "mnemex-phase1-$([guid]::NewGuid())"
$null = New-Item -ItemType Directory -Path $temp
try {
    $cases = @($corpus.cases | Where-Object { !$Smoke -or $corpus.smoke -ccontains $_.id })
    $results = foreach ($case in $cases) {
        $result = [ordered]@{
            id = $case.id; category = $case.category; query = $case.query
            expected = $case.expected; mutation = $case.mutation
            status = 'fail'; reason = ''; output = @()
        }
        try {
            if ($case.mutation) {
                $snapshot = New-IndexedSnapshot $case.id
                Update-Snapshot $snapshot.dir $case.mutation
            } else {
                if (!$cleanSnapshot) { $cleanSnapshot = New-IndexedSnapshot 'clean' }
                $snapshot = $cleanSnapshot
            }
            if ($case.category -ceq 'structure') {
                $query = if ($case.expected.symbol) { @('--symbol', $case.expected.symbol) }
                    else { @('--caller', $case.expected.caller) }
                $result.output = @(Invoke-Checked $Binary (@('structure', '--dir', $snapshot.dir, '--db', $snapshot.db) + $query))
                $verdict = Measure-Structure $case.expected $result.output $snapshot.dir
            } else {
                $result.output = @(Invoke-Checked $Binary @('recall', '--dir', $snapshot.dir, '--db', $snapshot.db, '--query', $case.query))
                $verdict = Measure-Recall $case.expected $result.output
            }
            $result.status = $verdict.status
            $result.reason = $verdict.reason
        } catch {
            if ($case.category -ceq 'structure' -and $_.Exception.Message.Contains('unknown command `structure`')) {
                $result.status = 'blocked'
                $result.reason = '被测 CLI 缺少结构查询入口'
            } else {
                $result.reason = "执行异常。$($_.Exception.Message.Replace($temp, '<临时目录>'))"
            }
        }
        $result
    }
} finally {
    $resolvedTemp = (Resolve-Path -LiteralPath $temp).Path
    if ($resolvedTemp -eq [IO.Path]::GetFullPath($temp)) {
        Remove-Item -LiteralPath $resolvedTemp -Recurse -Force
    }
}

$summary = foreach ($category in 'structure', 'recall', 'freshness', 'call-edges') {
    $group = @($results | Where-Object {
        $_.category -ceq $category -or ($category -ceq 'call-edges' -and $_.expected.callsite)
    })
    [ordered]@{
        category = $category
        executed = @($group | Where-Object status -cne 'blocked').Count
        pass = @($group | Where-Object status -ceq 'pass').Count
        fail = @($group | Where-Object status -ceq 'fail').Count
        blocked = @($group | Where-Object status -ceq 'blocked').Count
    }
}
$baseline = [ordered]@{
    corpusRevision = $corpus.revision
    corpusHash = $corpusHash
    binaryRevision = $BinaryRevision
    binaryWorkingTree = [bool]$WorkingTree
    binaryVersion = $binaryVersion -join ' '
    binaryHash = (Get-FileHash -LiteralPath $Binary).Hash
    mode = $(if ($Smoke) { 'smoke' } else { 'full' })
    gate = $(if (!$Smoke -and !($results | Where-Object status -cne 'pass')) { 'pass' } else { 'pending' })
    summary = @($summary)
    results = @($results)
}
if ($Compare) {
    $previous = Get-Content -Raw -LiteralPath $Compare | ConvertFrom-Json -AsHashtable
    $baseline.regressions = @(Find-Regressions $previous $baseline)
}
$baseline | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath $Report -Encoding utf8

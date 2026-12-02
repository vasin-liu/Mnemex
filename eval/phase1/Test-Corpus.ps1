#requires -Version 7.2
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/Corpus.ps1"
$corpus = Get-Content -Raw "$PSScriptRoot/cases.json" | ConvertFrom-Json -AsHashtable
Assert-Corpus $corpus

$repo = (Resolve-Path "$PSScriptRoot/../..").Path
foreach ($case in $corpus.cases) {
    $expected = $case.expected
    $source = @(git -C $repo show "$($corpus.revision):$($expected.path)")
    if ($LASTEXITCODE -ne 0) { throw "Missing source for $($case.id)" }
    if ($expected.symbol -and !($source -cmatch "\bfn $($expected.symbol)\(")) {
        throw "Missing symbol for $($case.id)"
    }
    if ($expected.callsite) {
        $caller = $null
        $found = foreach ($line in $source) {
            if ($line -cmatch '^fn (\w+)\(') { $caller = $Matches[1] }
            if ($caller -ceq $expected.caller -and $line.Contains($expected.callsite)) { $line }
        }
        if (!$found) { throw "Missing call site for $($case.id)" }
    }
    if ($expected.heading -and $source -cnotcontains "## $($expected.heading)") {
        throw "Missing heading for $($case.id)"
    }
}

foreach ($defect in 'duplicate', 'evidence', 'count', 'smoke') {
    $invalid = $corpus | ConvertTo-Json -Depth 20 | ConvertFrom-Json -AsHashtable
    switch ($defect) {
        duplicate { $invalid.cases[1].id = $invalid.cases[0].id }
        evidence { $invalid.cases[0].expected.path = '' }
        count { $invalid.cases = @($invalid.cases | Where-Object category -ne 'structure') }
        smoke { $invalid.smoke[0] = 'missing' }
    }
    try {
        Assert-Corpus $invalid
    } catch {
        if (!$_.Exception.Message.StartsWith("${defect}:")) { throw }
        continue
    }
    throw "Accepted invalid corpus: $defect"
}

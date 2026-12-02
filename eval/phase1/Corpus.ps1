function Assert-Corpus($Corpus) {
    if ($Corpus.revision -cnotmatch '^[0-9a-f]{40}$') { throw 'Expected a full Git commit SHA' }
    $ids = @{}
    foreach ($case in $Corpus.cases) {
        if ($case.id -cnotmatch '^[a-z]+-[0-9]+$' -or $ids.ContainsKey($case.id)) {
            throw "duplicate: invalid or repeated case ID $($case.id)"
        }
        $ids[$case.id] = $case.category
        $expected = $case.expected
        if (!$case.query -or $expected.path -cnotmatch '^[a-zA-Z0-9_.-]+(/[a-zA-Z0-9_.-]+)+$' -or
            ($expected.path -split '/') -contains '..') {
            throw "evidence: missing query or invalid path for $($case.id)"
        }
        switch ($case.category) {
            structure {
                if (!$expected.symbol -and !($expected.caller -and $expected.callee -and $expected.callsite)) {
                    throw "evidence: missing symbol or call site for $($case.id)"
                }
            }
            recall {
                if (!$expected.heading) { throw "evidence: missing heading for $($case.id)" }
            }
            freshness {
                if (!$expected.heading -or !$expected.state -or $expected.commit -cne $Corpus.revision -or
                    $case.mutation.path -cne $expected.path -or $case.mutation.operation -cnotin 'edit', 'remove' -or
                    ($case.mutation.operation -ceq 'edit' -and $case.mutation.heading -cne $expected.heading)) {
                    throw "evidence: invalid freshness case $($case.id)"
                }
            }
            default { throw "Unknown category for $($case.id)" }
        }
    }
    foreach ($category in 'structure', 'recall', 'freshness') {
        if (@($ids.Values | Where-Object { $_ -ceq $category }).Count -lt 15) {
            throw "count: fewer than 15 cases in $category"
        }
    }
    $smokeCategories = foreach ($id in $Corpus.smoke) {
        if (!$ids.ContainsKey($id)) { throw "smoke: unknown ID $id" }
        $ids[$id]
    }
    if (@($smokeCategories | Sort-Object -Unique).Count -ne 3) {
        throw 'smoke: expected every category'
    }
}

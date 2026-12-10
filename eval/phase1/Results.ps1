function Measure-Recall($Expected, [string[]]$Lines) {
    $hits = for ($i = 0; $i -lt $Lines.Count; $i++) {
        if ($Lines[$i] -cmatch '^\[(规范|已接受 ADR|历史材料|文档)\] (.+) · (.*)$') {
            $path = $Matches[2]
            $heading = $Matches[3]
            if ($i + 2 -ge $Lines.Count -or $Lines[$i + 1] -cnotmatch '^(索引提交 [0-9a-f]{40}|未绑定提交)$' -or
                $Lines[$i + 2] -cnotin '章节与索引一致', '来源已变化，需复核', '无法核验') {
                return @{status = 'fail'; reason = '来源证据格式异常'}
            }
            @{
                path = $path; heading = $heading.Split('/')[-1]; fullHeading = $heading; position = $i
                commit = $Lines[$i + 1] -creplace '^索引提交 ', ''; state = $Lines[$i + 2]
            }
        }
    }
    $hit = $hits | Where-Object { $_.path -ceq $Expected.path -and $_.heading -ceq $Expected.heading } | Select-Object -First 1
    $reason = if (!$hit) { '缺少预期章节' }
    elseif ($Expected.commit -and $hit.commit -cne $Expected.commit) { '索引提交不符' }
    elseif ($Expected.state -and $hit.state -cne $Expected.state) { '来源状态不符' }
    elseif ($Expected.before) {
        $other = $hits | Where-Object { $_.path -ceq $Expected.path -and $_.heading -ceq $Expected.before } | Select-Object -First 1
        if (!$other -or $hit.position -ge $other.position) { '正式决策未排在备选方案之前，或备选方案未命中' }
    }
    if (!$reason -and $Expected.replacement) {
        $target = $Expected.replacement
        $replacement = $hits | Where-Object {
            $_.path -ceq $target.path -and $_.heading -ceq $target.heading -and $_.state -ceq '章节与索引一致'
        } | Select-Object -First 1
        $link = "已被取代 · $($Expected.path) → $($target.path) · $($replacement.fullHeading)"
        if (!$replacement -or $Lines -cnotcontains $link) { $reason = '缺少可核验的替代双引用' }
    }
    if ($reason) { return @{status = 'fail'; reason = $reason} }
    @{status = 'pass'; reason = '符合预期证据'}
}

function Read-StructureRange($Row, [string]$Directory, [string]$Prefix = '') {
    $relative = $Row["${Prefix}path"]
    if (!$relative -or [IO.Path]::IsPathRooted($relative) -or ($relative -split '/') -contains '..') { return }
    $path = Join-Path $Directory $relative
    if (!(Test-Path -LiteralPath $path -PathType Leaf)) { return }
    $start = 0
    $end = 0
    $line = 0
    $column = 0
    if (![int]::TryParse($Row["${Prefix}start_byte"], [ref]$start) -or
        ![int]::TryParse($Row["${Prefix}end_byte"], [ref]$end) -or
        ![int]::TryParse($Row["${Prefix}line"], [ref]$line) -or
        ![int]::TryParse($Row["${Prefix}column"], [ref]$column) -or
        $start -lt 0 -or $end -le $start -or $line -lt 1 -or $column -lt 1) { return }
    $bytes = [IO.File]::ReadAllBytes($path)
    if ($end -gt $bytes.Length) { return }
    $before = [Text.Encoding]::UTF8.GetString($bytes, 0, $start)
    $startOfLine = $before.LastIndexOf("`n") + 1
    if (($before.Split("`n")).Count -ne $line -or
        [Text.Encoding]::UTF8.GetByteCount($before.Substring($startOfLine)) + 1 -ne $column) { return }
    $text = [Text.Encoding]::UTF8.GetString($bytes, $start, $end - $start)
    $lines = [IO.File]::ReadAllLines($path)
    if ($line -gt $lines.Count) { return }
    @{text = $text; line = $lines[$line - 1]}
}

function Measure-Structure($Expected, [string[]]$Lines, [string]$Directory) {
    if ($Lines.Count -lt 2) { return @{status = 'fail'; reason = '缺少预期结构证据'} }
    $header = $Lines[0].Split("`t")
    foreach ($record in $Lines | Select-Object -Skip 1) {
        $values = $record.Split("`t")
        if ($values.Count -ne $header.Count) { continue }
        $row = @{}
        for ($i = 0; $i -lt $header.Count; $i++) { $row[$header[$i]] = $values[$i] }
        if ($row.path -cne $Expected.path) { continue }
        $range = Read-StructureRange $row $Directory
        if (!$range) { continue }
        if ($Expected.symbol) {
            if ($row.symbol -ceq $Expected.symbol -and
                $range.text -cmatch ('\bfn\s+' + [regex]::Escape($Expected.symbol) + '\b')) {
                return @{status = 'pass'; reason = '定义与源码范围一致'}
            }
            continue
        }
        if (($row.caller -csplit '::')[-1] -cne $Expected.caller -or $row.callee -cne $Expected.callee -or
            !$row.target -or !$row.basis -or !$range.line.Contains($Expected.callsite)) { continue }
        $expression = $range.text.Replace('\', '\\').Replace("`t", '\t').Replace("`r", '\r').Replace("`n", '\n')
        $definition = Read-StructureRange $row $Directory 'target_'
        if ($expression -ceq $row.expression -and $definition -and
            $definition.text -cmatch ('\bfn\s+' + [regex]::Escape($Expected.callee) + '\b')) {
            return @{status = 'pass'; reason = '调用位置和目标定义与源码一致'}
        }
    }
    @{status = 'fail'; reason = '缺少可与源码核对的结构证据'}
}

function Find-Regressions($Prior, $Current) {
    if ($Prior.corpusHash -cne $Current.corpusHash) { return }
    $passed = @($Prior.results | Where-Object status -ceq 'pass' | ForEach-Object id)
    $Current.results | Where-Object { $_.status -ceq 'fail' -and $passed -ccontains $_.id }
}

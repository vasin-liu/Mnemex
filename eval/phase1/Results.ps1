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

function Find-Regressions($Prior, $Current) {
    if ($Prior.corpusHash -cne $Current.corpusHash) { return }
    $passed = @($Prior.results | Where-Object status -ceq 'pass' | ForEach-Object id)
    $Current.results | Where-Object { $_.status -ceq 'fail' -and $passed -ccontains $_.id }
}

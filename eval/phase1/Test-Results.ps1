#requires -Version 7.2
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/Results.ps1"
$commit = 'a' * 40
$expected = @{path = 'docs/adr/ADR-001.md'; heading = '决策'; before = '备选方案'; commit = $commit; state = '来源已变化，需复核'}
$decision = @('[已接受 ADR] docs/adr/ADR-001.md · 决策', "索引提交 $commit", '来源已变化，需复核')
$alternative = @('[已接受 ADR] docs/adr/ADR-001.md · 备选方案', "索引提交 $commit", '章节与索引一致')
if ((Measure-Recall $expected ($decision + $alternative)).status -cne 'pass') { throw 'Expected correct order and freshness to pass' }
if ((Measure-Recall $expected ($alternative + $decision)).status -cne 'fail') { throw 'Expected reversed order to fail' }
if ((Measure-Recall $expected @($decision[0], 'unexpected output')).reason -cne '来源证据格式异常') {
    throw 'Expected malformed output to be diagnosed'
}
$expected.Remove('before')
$expected.state = '章节与索引一致'
$expected.replacement = @{path = 'docs/adr/ADR-002.md'; heading = '决策'}
$decision[2] = '章节与索引一致'
$replacement = @('[已接受 ADR] docs/adr/ADR-002.md · 决策', "索引提交 $commit", '章节与索引一致')
$link = '已被取代 · docs/adr/ADR-001.md → docs/adr/ADR-002.md · 决策'
if ((Measure-Recall $expected ($decision + $link + $replacement)).status -cne 'pass') { throw 'Expected linked evidence to pass' }
if ((Measure-Recall $expected ($decision + $link)).status -cne 'fail') { throw 'Expected missing replacement to fail' }

$prior = @{corpusHash = 'same'; results = @(@{id = 'recall-01'; status = 'pass'})}
$current = @{corpusHash = 'same'; results = @(@{id = 'recall-01'; status = 'fail'})}
if ((Find-Regressions $prior $current).id -cne 'recall-01') { throw 'Expected regression by case ID' }
$current.corpusHash = 'different'
if (Find-Regressions $prior $current) { throw 'Expected changed corpus to be incomparable' }

#requires -Version 7.4
<#
.SYNOPSIS
Checks GPUI and Kit. Use -IncludeExtensions to also query the tracked GitHub projects.
.EXAMPLE
./scripts/review-upstream.ps1
.EXAMPLE
./scripts/review-upstream.ps1 -Target dae5f99965b8da7f845223060411f6ad9058de72 -Json
#>
[CmdletBinding()]
param(
    [ValidatePattern('^(main|[a-f0-9]{40})$')]
    [string]$Target = 'main',
    [switch]$Json,
    [switch]$IncludeExtensions
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = Split-Path $PSScriptRoot
$lock = Get-Content -Raw -LiteralPath "$root/upstream.lock.json" | ConvertFrom-Json -AsHashtable
if ($lock.repository -cne 'https://github.com/zed-industries/gpui' -or
    $lock.revision -notmatch '^[a-f0-9]{40}$' -or $lock.lastReviewed -notmatch '^[a-f0-9]{40}$') {
    throw 'Expected the official GPUI repository and full commit IDs in upstream.lock.json.'
}
$api = 'https://api.github.com/repos/zed-industries/gpui'

function Read-UpstreamJson([string]$url) {
    try {
        Invoke-RestMethod -Uri $url -UserAgent 'gpui-vitra upstream review' -TimeoutSec 45
    } catch {
        throw "Review incomplete. Cannot read $url. $($_.Exception.Message)"
    }
}

function Read-SourceTree([string]$sha) {
    $result = Read-UpstreamJson "$api/git/trees/${sha}?recursive=1"
    if ($result.truncated -or !$result.tree.Count) {
        throw "Incomplete tree at $sha. No reliable file comparison is possible."
    }
    $files = [hashtable]::new([StringComparer]::Ordinal)
    foreach ($entry in $result.tree) {
        if ($entry.type -ne 'tree') { $files.Add($entry.path, "$($entry.mode) $($entry.sha)") }
    }
    if (!$files.Contains('crates/gpui/Cargo.toml')) { throw "Unexpected GPUI tree at $sha" }
    return $files
}

function Get-Impact([string]$path) {
    if ($path -cin 'Cargo.toml','Cargo.lock','rust-toolchain.toml') { return 'dependency' }
    if ($path -cnotmatch '^crates/([^/]+)/(.+)$') { return 'other' }
    $crate = $Matches[1]
    $file = $Matches[2]
    if ($lock.renderers.Contains($crate)) {
        $backend = $lock.renderers[$crate]
        if ($file -cin $backend.shared) { return 'shared' }
        if ($file -cin $backend.adapted) { return 'adapted' }
        return 'renderer-review'
    }
    if ($lock.platformRenderers.Contains($crate)) { return 'platform' }
    if ($crate -like 'gpui_renderer_*') { return 'renderer-review' }
    if ($crate -like 'gpui*') { return 'core' }
    return 'other'
}

function Compare-Upstream([string]$from) {
    $range = "$from...$head"
    $compare = Read-UpstreamJson "$api/compare/${range}?per_page=1"
    # Compare lists at most 300 files, and uses the merge base for diverged refs.
    # Always compare endpoint trees. Renames are shown as a removal and an addition.
    $before = if ($from -eq $head) { $targetTree } else { Read-SourceTree $from }
    $paths = [Collections.Generic.SortedSet[string]]::new([StringComparer]::Ordinal)
    foreach ($key in $before.Keys) { [void]$paths.Add($key) }
    foreach ($key in $targetTree.Keys) { [void]$paths.Add($key) }
    $files = @(foreach ($path in $paths) {
        if ($before[$path] -eq $targetTree[$path]) { continue }
        $change = if (!$before.Contains($path)) { 'added' }
                  elseif (!$targetTree.Contains($path)) { 'removed' }
                  else { 'modified' }
        [pscustomobject]@{ path = $path; change = $change; impact = Get-Impact $path }
    })
    $counts = [ordered]@{}
    foreach ($group in $files | Group-Object impact) { $counts[$group.Name] = $group.Count }
    $review = @(
        if ($compare.status -in 'diverged','behind') {
            'History is not a fast-forward. File counts compare exact endpoints.'
        }
        if ($counts.Contains('shared')) { 'Check imports of unchanged upstream modules.' }
        if ($counts.Contains('adapted')) { 'Inspect local renderer changes and compare glass and light output.' }
        if ($counts.Contains('renderer-review')) { 'Check new or unmapped renderer files and crate boundaries.' }
        if ($counts.Contains('platform')) { 'Check platform adapters, feature flags and renderer aliases.' }
        if ($counts.Contains('core') -or $counts.Contains('dependency')) {
            'Check Scene, PlatformWindow, atlas and dependency compatibility.'
        }
    )
    [ordered]@{
        from = $from
        status = $compare.status
        ahead = $compare.ahead_by
        behind = $compare.behind_by
        commitsUrl = "$($lock.repository)/compare/$range"
        changedFiles = $files.Count
        impact = $counts
        review = $review
        files = $files
    }
}

$verification = @(& "$PSScriptRoot/check-upstream.ps1")
. "$PSScriptRoot/capabilities.ps1"
$catalog = Read-Capabilities
$head = (Read-UpstreamJson "$api/commits/$Target").sha
if ($head -notmatch '^[a-f0-9]{40}$' -or ($Target -ne 'main' -and $Target -ne $head)) {
    throw 'Failed to resolve the requested GPUI commit.'
}
$stable = (Read-UpstreamJson 'https://crates.io/api/v1/crates/gpui').crate.max_stable_version
if (!$stable) { throw 'No stable GPUI version reported by crates.io.' }
$targetTree = Read-SourceTree $head
$report = [ordered]@{
    target = $head
    pinnedVersion = $lock.version
    latestStable = $stable
    sources = $verification
    backports = $lock.backports
    sinceReview = Compare-Upstream $lock.lastReviewed
    sinceBase = Compare-Upstream $lock.revision
}
$kit = $lock.kit
if ($kit.repository -cne 'https://github.com/longbridge/gpui-kit') { throw 'Unexpected Kit repository' }
$kitRelease = Read-UpstreamJson 'https://api.github.com/repos/longbridge/gpui-kit/releases/latest'
$kitStable = (Read-UpstreamJson 'https://crates.io/api/v1/crates/gpui-base').crate.max_stable_version
if (!$kitStable -or !$kitRelease.tag_name) { throw 'Missing Kit version information' }
$report.kit = [ordered]@{
    pinnedVersion = $kit.version
    revision = $kit.revision
    latestStable = $kitStable
    latestRelease = $kitRelease.tag_name
    url = $kitRelease.html_url
}
$branchHeads = @{}
$report.extensions = @(foreach ($item in $catalog.extensions) {
    if ($item.state -eq 'retired') { continue }
    $url = "https://github.com/$($item.repository)"
    $entry = [ordered]@{
        id = $item.id
        state = $item.state
        license = $item.license
        source = "$url/blob/$($item.revision)/$($item.source)"
        status = 'not-queried'
    }
    if ($IncludeExtensions) {
        $endpoint = "https://api.github.com/repos/$($item.repository)/commits/$($item.branch)"
        if (!$branchHeads.Contains($endpoint)) {
            $branchHeads[$endpoint] = (Read-UpstreamJson $endpoint).sha
        }
        $entry.head = $branchHeads[$endpoint]
        $entry.status = if ($entry.head -eq $item.revision) { 'current' } else { 'review' }
        $entry.diff = "$url/compare/$($item.revision)...$($entry.head)"
    }
    $entry
})
$report.overlaps = @(Find-CapabilityOverlap $catalog @{
    gpui = @($report.sinceBase.files + $report.sinceReview.files |
        Where-Object change -ne 'removed' | ForEach-Object path)
    kit = @($kitRelease.body -split '\r?\n')
} @{
    gpui = $head
    kit = if ($kitRelease.tag_name -eq "v$($kit.version)") { $kit.revision } else { $null }
})
if ($Json) { $report | ConvertTo-Json -Depth 10; return }

Write-Output "GPUI $($lock.version) | latest stable $stable | $Target -> $head"
Write-Output "Kit $($kit.version) | latest stable $kitStable | $($kitRelease.html_url)"
foreach ($item in $report.extensions) {
    Write-Output "$($item.id) [$($item.state), $($item.license)] $($item.status) $($item.source)"
    if ($item.status -eq 'review') { Write-Output $item.diff }
}
Write-Output 'Possible overlaps from GPUI paths and the latest Kit release notes. Review manually.'
foreach ($hit in $report.overlaps) {
    if ($hit.action -eq 'keep') {
        Write-Output "  keep $($hit.id) | $($hit.reviewed.reason -join ' ')"
        continue
    }
    Write-Output "  $($hit.action) $($hit.id) | $($hit.evidence[0])"
    Write-Output "  Required: $($hit.replaceWhen)"
    Write-Output "  Check: $($hit.checks -join ', ')"
}
Write-Output "Source checks passed. Recorded backports: $($lock.backports.Count)"
foreach ($key in 'sinceReview','sinceBase') {
    $diff = $report[$key]
    Write-Output "$key $($diff.from) | $($diff.status) +$($diff.ahead) -$($diff.behind) commits | $($diff.changedFiles) paths"
    Write-Output $diff.commitsUrl
    foreach ($note in $diff.review) { Write-Output "  $note" }
    foreach ($pair in $diff.impact.GetEnumerator()) { Write-Output "  $($pair.Key) $($pair.Value)" }
    foreach ($item in $diff.files | Where-Object impact -In 'shared','adapted') {
        Write-Output "  $($item.impact) $($item.change) $($item.path)"
    }
}
Write-Output 'Review shared modules, adapted code and platform APIs before upgrading. Use -Json for all paths. Lock unchanged.'

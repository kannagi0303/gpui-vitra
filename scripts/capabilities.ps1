# Shared by the offline integrity check and the online review.
function Read-Capabilities {
    $catalog = Get-Content -Raw -LiteralPath "$PSScriptRoot/../capabilities.json" | ConvertFrom-Json -AsHashtable
    $ids = @{}
    foreach ($layer in 'vitra','extensions') {
        if (!$catalog.Contains($layer)) { throw "Missing $layer inventory" }
        foreach ($item in $catalog[$layer]) {
            $id = $item.id
            if ($id -cnotmatch '^[a-z][a-z0-9-]+$' -or $ids.Contains($id)) { throw "Invalid or duplicate id: $id" }
            $ids.Add($id, $true)
            if (!$item.checks) { throw "No acceptance checks for $id" }
            $retired = $item['state'] -eq 'retired'
            if ($retired -and (!$item.replacedBy -or !$item.verification)) {
                throw "Missing replacement and verification evidence for $id"
            }
            if ($layer -eq 'extensions') {
                if ($item.repository -cnotmatch '^[\w.-]+/[\w.-]+$' -or $item.branch -cnotmatch '^[\w./-]+$' -or
                    $item.revision -cnotmatch '^[a-f0-9]{40}$' -or !$item.source -or !$item.license -or
                    !$item.licensePath -or !$item.goal) { throw "Incomplete provenance for $id" }
                switch ($item.state) {
                    'reference' {
                        if ($item.Contains('paths')) { throw "Reference $id cannot own local code" }
                    }
                    'integrated' {
                        if (!$item.method -or !$item.licenseReview -or !$item.localChanges -or !$item.paths) {
                            throw "Missing integration or license review for $id"
                        }
                    }
                    'retired' { }
                    default { throw "Invalid state for $id" }
                }
            } elseif ($item.role -notin 'identity','bridge' -or !$item.paths) {
                throw "Missing Vitra ownership for $id"
            }
            if ($retired) { continue }
            if ($layer -eq 'vitra' -or $item.state -eq 'integrated') {
                foreach ($path in $item.paths) {
                    if ($path -notmatch '^[\w./-]+$' -or $path.Contains('..') -or $path.StartsWith('/') -or
                        ($layer -eq 'extensions' -and !$path.StartsWith("extensions/$id/")) -or
                        !(Test-Path -LiteralPath "$PSScriptRoot/../$path" -PathType Leaf)) {
                        throw "Invalid local path for $id ($path)"
                    }
                }
            }
            if ($layer -eq 'vitra' -and $item.role -eq 'identity') { continue }
            if ($item.upstream -notin 'gpui','kit' -or !$item.signals -or !$item.replaceWhen) {
                throw "No replacement policy for $id"
            }
        }
    }
    return $catalog
}

# A hit is a review lead only. Never infer parity from a name or delete a module.
function Find-CapabilityOverlap($catalog, $evidence, $revisions) {
    foreach ($layer in 'vitra','extensions') {
        foreach ($item in $catalog[$layer]) {
            if (!$item.Contains('signals') -or $item['state'] -eq 'retired' -or $item['role'] -eq 'identity') { continue }
            $terms = foreach ($signal in $item.signals) {
                [regex]::Escape($signal).Replace('\ ', '[\s_./-]+')
            }
            $hits = @($evidence[$item.upstream] -match ($terms -join '|') | Sort-Object -Unique)
            if (!$hits.Count) { continue }
            $reviewed = @($item['reviewed'] | Where-Object {
                $_ -and $_.revision -eq $revisions[$item.upstream] -and $_.evidence -cin $hits -and $_.reason
            })
            $pending = @($hits | Where-Object { $_ -cnotin @($reviewed | ForEach-Object evidence) })
            [ordered]@{
                id = $item.id
                action = if (!$pending.Count) { 'keep' }
                         elseif ($item['state'] -eq 'reference') { 'check-before-import' } else { 'review-replacement' }
                layer = $layer
                upstream = $item.upstream
                evidence = $pending
                reviewed = $reviewed
                paths = @($item['paths'] | Where-Object { $_ })
                replaceWhen = $item.replaceWhen
                checks = $item.checks
            }
        }
    }
}

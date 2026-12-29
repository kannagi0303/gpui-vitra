#requires -Version 7.4
# Compare with published crates without unpacking or changing the working tree.
[CmdletBinding()]
param([switch]$Offline)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = Split-Path $PSScriptRoot
. "$PSScriptRoot/capabilities.ps1"
$catalog = Read-Capabilities
Write-Output "Verified inventory: $($catalog.vitra.Count) Vitra capabilities, $($catalog.extensions.Count) external records"
$lock = Get-Content -Raw -LiteralPath "$root/upstream.lock.json" | ConvertFrom-Json -AsHashtable
$cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$HOME/.cargo" }

function Read-CrateFiles([string]$name, $source = $lock, $checksum = $lock.archives[$name], $cratePath = "crates/$name") {
    $id = "$name-$($source.version)"
    $cached = Get-Item "$cargo/registry/cache/index.crates.io-*/$id.crate" -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if ($cached) {
        $bytes = [IO.File]::ReadAllBytes($cached.FullName)
    } elseif ($Offline) {
        throw "$id missing from Cargo cache"
    } else {
        $url = "https://static.crates.io/crates/$name/$id.crate"
        $bytes = (Invoke-WebRequest -Uri $url -TimeoutSec 60).RawContentStream.ToArray()
    }
    if ([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)) -ne $checksum) {
        throw "$id archive checksum mismatch"
    }
    $stream = [IO.MemoryStream]::new($bytes)
    $gzip = [IO.Compression.GZipStream]::new($stream, [IO.Compression.CompressionMode]::Decompress)
    $reader = [System.Formats.Tar.TarReader]::new($gzip)
    $files = [hashtable]::new([StringComparer]::Ordinal)
    try {
        while ($null -ne ($entry = $reader.GetNextEntry())) {
            if (!$entry.DataStream -or !$entry.Name.StartsWith("$id/")) { continue }
            $path = $entry.Name.Substring($id.Length + 1)
            $buffer = [IO.MemoryStream]::new()
            $entry.DataStream.CopyTo($buffer)
            $files.Add($path, $buffer.ToArray())
            $buffer.Dispose()
        }
    } finally { $reader.Dispose() }
    $vcs = [Text.Encoding]::UTF8.GetString($files['.cargo_vcs_info.json']) | ConvertFrom-Json
    if ($vcs.git.sha1 -ne $source.revision -or $vcs.path_in_vcs -cne $cratePath) {
        throw "$id source revision or path mismatch"
    }
    return $files
}

function Read-SourceText([byte[]]$bytes) {
    # Local adapters and renderers use normal Git line endings. Snapshots are byte-exact.
    return [Text.Encoding]::UTF8.GetString($bytes).Replace("`r`n", "`n")
}

function Get-ManifestBody([string]$manifest) {
    return (($manifest -split "`n") | Where-Object { $_ -notmatch '^(#|$)' }) -join "`n"
}

function Assert-Snapshot([string]$name, [hashtable]$official, [string[]]$paths) {
    $snapshot = "$root/upstream/$name"
    foreach ($path in $paths) {
        $hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($official[$path]))
        if ((Get-FileHash -LiteralPath "$snapshot/$path").Hash -ne $hash) {
            throw "Modified upstream file: $name/$path"
        }
    }
    $actual = @(Get-ChildItem -LiteralPath $snapshot -Recurse -Force -File)
    if ($actual.Count -ne $paths.Count) { throw "Unexpected files in $snapshot" }
}

# These are source anchors for review, not a Rust type or behavior check.
# Workspaces resolve separately. Use Cargo's checksums for Kit.
$kit = $lock.kit
$checksums = @{}
$lockfiles = 'Cargo.lock','gallery/Cargo.lock','gallery/web/Cargo.lock'
foreach ($file in $lockfiles) {
    $packages = (Get-Content -Raw -LiteralPath "$root/$file") -split '(?m)^\[\[package\]\]'
    foreach ($name in (@('gpui') + @($kit.packages.Keys))) {
        $version = if ($name -eq 'gpui') { $lock.version } else { $kit.version }
        $blocks = @($packages -cmatch "(?m)^name = `"$name`"\r?$")
        if ($blocks.Count -ne 1 -or !$blocks[0].Contains("version = `"$version`"") -or
            $blocks[0] -cnotmatch '(?m)^checksum = "([a-f0-9]{64})"\r?$') {
            throw "Expected exactly one published $name $version in $file"
        }
        if ($checksums.Contains($name) -and $checksums[$name] -ne $Matches[1]) { throw "$name differs in $file" }
        $checksums[$name] = $Matches[1]
    }
}
# Both Gallery targets use the published Kit packages.
foreach ($manifest in 'gallery/Cargo.toml','gallery/web/Cargo.toml') {
    $flags = @()
    if ($Offline) { $flags += '--offline' }
    if ($manifest -eq 'gallery/web/Cargo.toml') { $flags += @('--target','wasm32-unknown-unknown') }
    $graph = cargo tree --manifest-path "$root/$manifest" --locked --prefix none -e normal,build @flags
    if ($LASTEXITCODE) { throw "Cannot resolve $manifest" }
    foreach ($name in $kit.packages.Keys) {
        if (!($graph -cmatch "^$name ")) { throw "Missing $name in $manifest" }
    }
    if ($graph -cmatch '^(vitra-kit-|vitra-core )') {
        throw "Unexpected control dependencies in $manifest"
    }
}
foreach ($name in $kit.packages.Keys) {
    $null = Read-CrateFiles $name $kit $checksums[$name] $kit.packages[$name]
}
Write-Output "GPUI Kit $($kit.version) at $($kit.revision) verified across $($lockfiles.Count) lockfiles"

foreach ($name in $lock.archives.Keys) {
    $official = Read-CrateFiles $name
    if ($lock.platformRenderers.Contains($name)) {
        $adapter = "$root/crates/$name"
        $paths = @($official.Keys | Where-Object { $_ -cmatch '^(src/|LICENSE-APACHE$)' })
        Assert-Snapshot $name $official $paths
        $manifest = Read-SourceText ([IO.File]::ReadAllBytes("$adapter/Cargo.toml"))
        $backend = $lock.platformRenderers[$name]
        $package = $lock.renderers[$backend].package
        # Keep GPUI's dependency key and features. Select Vitra's package by alias.
        $lib = 'path = "src/' + $name + '.rs"'
        $localLib = 'path = "../../upstream/' + $name + '/src/' + $name + '.rs"'
        $localBackend = 'path = "../' + $package + '"'
        $expected = (Read-SourceText $official['Cargo.toml']).Replace('publish = true','publish = false').Replace($lib,$localLib)
        $section = 'dependencies.' + $backend + ']'
        $expected = $expected.Replace($section, $section + "`n" + $localBackend)
        $expected = $expected.Replace('package = "' + $backend + '"', 'package = "' + $package + '"')
        if ((Get-ManifestBody $manifest) -cne (Get-ManifestBody $expected) -or
            !$manifest.Contains($localBackend) -or (Test-Path "$adapter/src")) {
            throw "$name adapter wiring changed"
        }
        Write-Output "$name -> $package ($($paths.Count) pristine files)"
    } else {
        $renderer = $lock.renderers[$name]
        $local = "$root/crates/$($renderer.package)"
        $paths = @($official.Keys | Where-Object { $_ -cmatch '^(src/|build\.rs$)' })
        # Every upstream implementation file must be accounted for on upgrades.
        $changes = Compare-Object $paths ($renderer.shared + $renderer.adapted) -CaseSensitive
        if ($changes) { throw "$name unclassified source change: $($changes.InputObject -join ', ')" }
        Assert-Snapshot $name $official ($renderer.shared + 'LICENSE-APACHE')
        $sources = (Get-ChildItem "$local/src" -Recurse -File -Filter '*.rs' |
            ForEach-Object { Get-Content -LiteralPath $_.FullName -Raw }) -join "`n"
        foreach ($path in $renderer.shared) {
            if ((Test-Path "$local/$path") -or !$sources.Contains('"../../../upstream/' + $name + '/' + $path + '"')) {
                throw "$name must import upstream/$name/$path directly"
            }
        }
        foreach ($path in $renderer.adapted) {
            $file = $path.Replace("src/$name.rs", "src/lib.rs")
            if (!(Test-Path -LiteralPath "$local/$file" -PathType Leaf)) { throw "Missing $local/$file" }
        }
        Write-Output "$($renderer.package) ($($renderer.shared.Count) pristine modules, $($renderer.adapted.Count) adapted)"
    }
}

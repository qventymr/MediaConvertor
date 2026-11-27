param([switch]$SkipChecks,[switch]$SkipArchive)
$ErrorActionPreference = 'Stop'
$projectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$targetRoot=if($env:CARGO_TARGET_DIR) {[IO.Path]::GetFullPath($env:CARGO_TARGET_DIR,$projectRoot)} else {Join-Path $projectRoot 'target'}
$releaseRoot=Join-Path $targetRoot 'x86_64-pc-windows-msvc\release'
Push-Location -LiteralPath $projectRoot
try {
    if (-not $SkipChecks) {
        & cargo fmt --all -- --check
        if ($LASTEXITCODE -ne 0) { throw 'rustfmt failed' }
        & cargo clippy --offline --locked --release --all-targets -- -D warnings
        if ($LASTEXITCODE -ne 0) { throw 'Clippy failed' }
        & cargo test --offline --locked --release --all-targets
        if ($LASTEXITCODE -ne 0) { throw 'Tests failed' }
    }
    & cargo build --offline --locked --release
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed' }
    $cliPath = Join-Path $releaseRoot 'mc-console.exe'
    $catalog = & $cliPath catalog --markdown
    if ($LASTEXITCODE -ne 0) { throw 'Catalog generation failed' }
    $catalog | Set-Content -LiteralPath (Join-Path $projectRoot 'CONVERSION_STATUS.md') -Encoding utf8
    $destination = Join-Path $projectRoot 'dist\MediaConvertor'
    [IO.Directory]::CreateDirectory($destination) | Out-Null
    foreach ($binary in @('mediaconvertor.exe','mc-console.exe')) {
        Copy-Item -LiteralPath (Join-Path $releaseRoot $binary) -Destination (Join-Path $destination $binary) -Force
    }
    $version=[regex]::Match([IO.File]::ReadAllText((Join-Path $projectRoot 'Cargo.toml')),'(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
    Copy-Item -LiteralPath (Join-Path $releaseRoot 'mediaconvertor_core.dll') -Destination (Join-Path $destination ('mediaconvertor_shell_'+$version+'.dll')) -Force
    foreach ($document in @('README.md','BUILDING.md','DOWNLOADS.md','FILE_CONVERSIONS.md','CONVERSION_STATUS.md','TESTING.md','ARCHITECTURE.md','THIRD_PARTY.md')) {
        Copy-Item -LiteralPath (Join-Path $projectRoot $document) -Destination (Join-Path $destination $document) -Force
    }
    $ascii = [Text.ASCIIEncoding]::new()
    [IO.File]::WriteAllText((Join-Path $destination 'install-context-menu.cmd'), "@echo off`r`n" + '"%~dp0mc-console.exe" install-menu --exe "%~dp0mediaconvertor.exe"' + "`r`nif errorlevel 1 pause`r`n", $ascii)
    [IO.File]::WriteAllText((Join-Path $destination 'uninstall-context-menu.cmd'), "@echo off`r`n" + '"%~dp0mc-console.exe" uninstall-menu' + "`r`nif errorlevel 1 pause`r`n", $ascii)
    $toolsRoot=Join-Path $projectRoot 'tools'
    if (-not [IO.Directory]::Exists($toolsRoot)) {$toolsRoot=Join-Path $destination 'tools'}
    foreach($required in @('ffmpeg\ffmpeg.exe','ffmpeg\ffprobe.exe','pandoc\pandoc.exe','libreoffice\program\soffice.com','libreoffice\program\python.exe')) {
        if (-not [IO.File]::Exists((Join-Path $toolsRoot $required))) {throw "Missing runtime: $required. Run fetch-tools.ps1 first."}
    }
    if (@(Get-ChildItem -LiteralPath $toolsRoot -Recurse -Force | Where-Object {($_.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0}).Count) {throw 'Unexpected tool reparse point'}
    if($toolsRoot -ine (Join-Path $destination 'tools')) {
        & robocopy.exe $toolsRoot (Join-Path $destination 'tools') /E /COPY:DAT /DCOPY:DAT /R:1 /W:1 /XF '*.msi' /XJ /NFL /NDL /NJH /NJS /NP
        if ($LASTEXITCODE -ge 8) {throw "Runtime copy failed: $LASTEXITCODE"}
    }
    $metadataText=& cargo metadata --offline --format-version 1
    if ($LASTEXITCODE -ne 0) {throw 'Dependency metadata failed'}
    $metadata=$metadataText | ConvertFrom-Json
    $licenses=Join-Path $destination 'licenses\crates'
    $licenseRecords=foreach($package in $metadata.packages | Where-Object source) {
        $crateRoot=[IO.Path]::GetDirectoryName($package.manifest_path)
        $licenseFiles=@(Get-ChildItem -LiteralPath $crateRoot -File | Where-Object {$_.Name -match '^(LICENSE|LICENCE|COPYING|NOTICE|COPYRIGHT)'})
        $crateDestination=Join-Path $licenses ($package.name+'-'+$package.version)
        [IO.Directory]::CreateDirectory($crateDestination) | Out-Null
        foreach($file in $licenseFiles) {Copy-Item -LiteralPath $file.FullName -Destination $crateDestination -Force}
        [ordered]@{Name=$package.name;Version=$package.version;License=$package.license;Repository=$package.repository;Files=@($licenseFiles.Name)}
    }
    $licenseRecords | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $destination 'licenses\crates.json') -Encoding utf8
    $checksumFile=Join-Path $destination 'SHA256SUMS.txt'
    function File-Hash([string]$Path) {
        $stream=[IO.File]::OpenRead($Path)
        try {[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($stream)).ToLowerInvariant()} finally {$stream.Dispose()}
    }
    $checksums=foreach($file in Get-ChildItem -LiteralPath $destination -Recurse -File | Sort-Object FullName) {
        if ($file.FullName -eq $checksumFile) {continue}
        (File-Hash $file.FullName)+'  '+[IO.Path]::GetRelativePath($destination,$file.FullName).Replace('\','/')
    }
    $checksums | Set-Content -LiteralPath $checksumFile -Encoding utf8
    if (-not $SkipArchive) {
        $archivePath=Join-Path $projectRoot 'dist\MediaConvertor-windows-x64.zip'
        if ([IO.File]::Exists($archivePath)) {Remove-Item -LiteralPath $archivePath -Force}
        [IO.Compression.ZipFile]::CreateFromDirectory($destination,$archivePath,[IO.Compression.CompressionLevel]::Fastest,$true)
        ((File-Hash $archivePath)+'  MediaConvertor-windows-x64.zip') | Set-Content -LiteralPath ($archivePath+'.sha256') -Encoding ascii
        Write-Output "Portable archive: $archivePath"
    }
    Write-Output "Portable application: $destination"
} finally { Pop-Location }

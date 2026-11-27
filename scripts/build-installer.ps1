#Requires -Version 7.4
param(
    [Parameter(Mandatory=$true)][string]$ISCC,
    [string]$SourceDirectory,
    [string]$OutputDirectory
)
$ErrorActionPreference='Stop'
$projectRoot=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
if(-not $SourceDirectory) {$SourceDirectory=Join-Path $projectRoot 'dist\MediaConvertor'}
if(-not $OutputDirectory) {$OutputDirectory=Join-Path $projectRoot 'dist'}
$SourceDirectory=(Resolve-Path -LiteralPath $SourceDirectory).Path
$ISCC=(Resolve-Path -LiteralPath $ISCC).Path
$OutputDirectory=[IO.Path]::GetFullPath($OutputDirectory)
$version=[regex]::Match([IO.File]::ReadAllText((Join-Path $projectRoot 'Cargo.toml')),'(?m)^version\s*=\s*"([0-9.]+)"').Groups[1].Value
if(-not $version) {throw 'Cannot determine application version'}
$shellName='mediaconvertor_shell_'+$version+'.dll'
$shellClassId=[regex]::Match([IO.File]::ReadAllText((Join-Path $projectRoot 'src\windows\shell_extension.rs')),'CLSID_TEXT: &str = "(\{[0-9A-F-]+\})"').Groups[1].Value
if(-not $shellClassId) {throw 'Cannot determine Explorer COM class ID'}
foreach($required in @('mediaconvertor.exe','mc-console.exe',$shellName,'tools\ffmpeg\ffmpeg.exe','tools\ffmpeg\ffprobe.exe','tools\libreoffice\program\soffice.com','tools\libreoffice\program\python.exe','tools\pandoc\pandoc.exe','THIRD_PARTY.md','licenses\crates.json')) {
    if(-not [IO.File]::Exists((Join-Path $SourceDirectory $required))) {throw "Incomplete application payload: $required"}
}
if(@(Get-ChildItem -LiteralPath $SourceDirectory -Recurse -Force | Where-Object {($_.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0}).Count) {throw 'Unexpected payload reparse point'}
$temporaryParent=[IO.Path]::GetFullPath([IO.Path]::GetTempPath())
$staging=Join-Path $temporaryParent ('mc-installer-manifest-'+[Guid]::NewGuid().ToString('N'))
[IO.Directory]::CreateDirectory($staging) | Out-Null
function Get-Sha256([string]$Path) {
    $stream=[IO.File]::OpenRead($Path)
    try {[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($stream)).ToLowerInvariant()} finally {$stream.Dispose()}
}
try {
    $manifest=Join-Path $staging 'SHA256SUMS.txt'
    $checksums=foreach($file in Get-ChildItem -LiteralPath $SourceDirectory -Recurse -File | Sort-Object FullName) {
        $relative=[IO.Path]::GetRelativePath($SourceDirectory,$file.FullName)
        if($relative -ieq 'SHA256SUMS.txt' -or $relative -ieq 'mediaconvertor_core.dll') {continue}
        if($relative -like 'mediaconvertor_shell_*.dll' -and $relative -ine $shellName) {continue}
        (Get-Sha256 $file.FullName)+'  '+$relative.Replace('\','/')
    }
    [IO.File]::WriteAllLines($manifest,[string[]]$checksums,[Text.UTF8Encoding]::new($false))
    [IO.Directory]::CreateDirectory($OutputDirectory) | Out-Null
    $compilerArguments=@('/Qp',('/DAppVersion='+$version),('/DSourceDir='+$SourceDirectory),('/DRepoDir='+$projectRoot),('/DPayloadManifest='+$manifest),('/DShellClassId='+$shellClassId),('/DShellHash='+(Get-Sha256 (Join-Path $SourceDirectory $shellName))),('/O'+$OutputDirectory),(Join-Path $projectRoot 'installer\MediaConvertor.iss'))
    & $ISCC @compilerArguments
    if($LASTEXITCODE -ne 0) {throw "Installer compiler failed: $LASTEXITCODE"}
    $installer=Join-Path $OutputDirectory ('MediaConvertor-'+$version+'-Setup-x64.exe')
    if(-not [IO.File]::Exists($installer)) {throw 'Compiler did not produce the installer'}
    [IO.File]::WriteAllText(($installer+'.sha256'),(Get-Sha256 $installer)+'  '+[IO.Path]::GetFileName($installer)+[Environment]::NewLine,[Text.ASCIIEncoding]::new())
    [ordered]@{Installer=$installer;Bytes=(Get-Item -LiteralPath $installer).Length;PayloadFiles=$checksums.Count} | ConvertTo-Json
} finally {
    $resolved=[IO.Path]::GetFullPath($staging)
    if(-not $resolved.StartsWith([IO.Path]::TrimEndingDirectorySeparator($temporaryParent)+'\',[StringComparison]::OrdinalIgnoreCase) -or [IO.Path]::GetFileName($resolved) -notlike 'mc-installer-manifest-*') {throw 'Unsafe temporary cleanup path'}
    Remove-Item -LiteralPath $resolved -Recurse -Force
}

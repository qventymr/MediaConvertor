param([Parameter(Mandatory=$true)][string]$FfmpegSource,[string]$CrtSource)
$ErrorActionPreference = 'Stop'
$projectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$downloads = Join-Path $projectRoot 'downloads'
$tools = Join-Path $projectRoot 'tools'
[IO.Directory]::CreateDirectory($downloads) | Out-Null
[IO.Directory]::CreateDirectory($tools) | Out-Null
function Download([string]$Url,[string]$Name,[string]$Hash) {
    $path = Join-Path $downloads $Name
    if (-not [IO.File]::Exists($path) -or ($Hash -and (Get-FileHash -LiteralPath $path).Hash -ine $Hash)) {
        Invoke-WebRequest -Uri $Url -OutFile ($path + '.partial')
        if ($Hash -and (Get-FileHash -LiteralPath ($path + '.partial')).Hash -ine $Hash) { throw "SHA256 mismatch: $Name" }
        Move-Item -LiteralPath ($path + '.partial') -Destination $path -Force
    }
    $path
}
[IO.Directory]::CreateDirectory((Join-Path $tools 'ffmpeg')) | Out-Null
foreach ($name in @('ffmpeg.exe','ffprobe.exe')) { Copy-Item -LiteralPath (Join-Path $FfmpegSource $name) -Destination (Join-Path $tools ('ffmpeg\' + $name)) -Force }
$ffmpegLicense=Join-Path $tools 'ffmpeg\COPYING.GPLv3'
if (-not [IO.File]::Exists($ffmpegLicense)) {Invoke-WebRequest -Uri 'https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/COPYING.GPLv3' -OutFile $ffmpegLicense}
& (Join-Path $tools 'ffmpeg\ffmpeg.exe') -version | Set-Content -LiteralPath (Join-Path $tools 'ffmpeg\BUILD.txt') -Encoding utf8
$pandoc = Download 'https://github.com/jgm/pandoc/releases/download/3.14/pandoc-3.14-windows-x86_64.zip' 'pandoc-3.14-windows-x86_64.zip' '0144b96e8c7b023fd382ec5ef5bdc475e873f1019d6fa72502492df2c9a94a3b'
$pandocRoot = Join-Path $tools 'pandoc'
[IO.Directory]::CreateDirectory($pandocRoot) | Out-Null
$archive = [IO.Compression.ZipFile]::OpenRead($pandoc)
try {
    foreach ($entry in $archive.Entries) {
        if ($entry.Name -in @('pandoc.exe','COPYING.rtf','COPYRIGHT.txt')) {
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,(Join-Path $pandocRoot $entry.Name),$true)
        }
    }
} finally { $archive.Dispose() }
$loBase = 'https://download.documentfoundation.org/libreoffice/stable/26.8.3/win/x86_64/'
$loName = 'LibreOffice_26.8.3_Win_x86-64.msi'
$hashText = (Invoke-WebRequest -Uri ($loBase + $loName + '.sha256')).Content
$loHash = [regex]::Match([string]$hashText,'[a-fA-F0-9]{64}').Value
if (-not $loHash) { throw 'No official LibreOffice SHA256 checksum' }
$msi = Download ($loBase + $loName) $loName $loHash
$adminRoot = Join-Path $downloads 'libreoffice-admin'
if (-not [IO.Directory]::Exists((Join-Path $tools 'libreoffice\program'))) {
    $process = Start-Process -FilePath 'msiexec.exe' -ArgumentList @('/a',('"' + $msi + '"'),'/qn',('TARGETDIR="' + $adminRoot + '"'),'/norestart') -WindowStyle Hidden -PassThru
    $process.WaitForExit()
    if ($process.ExitCode -notin @(0,3010)) { throw "LibreOffice extraction failed: $($process.ExitCode)" }
    $program = Get-ChildItem -LiteralPath $adminRoot -Filter 'soffice.com' -Recurse -File | Select-Object -First 1
    if ($null -eq $program) { throw 'No LibreOffice program in the administrative image' }
    $officeRoot = Join-Path $tools 'libreoffice'
    [IO.Directory]::CreateDirectory($officeRoot) | Out-Null
    foreach ($child in (Get-ChildItem -LiteralPath $program.Directory.Parent.FullName)) {
        if ($child.Extension -ne '.msi') { Copy-Item -LiteralPath $child.FullName -Destination $officeRoot -Recurse -Force }
    }
}
if (-not $CrtSource) {
    $vswhere=Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not [IO.File]::Exists($vswhere)) {throw 'Specify -CrtSource with the official x64 Microsoft.VC*.CRT redistributable directory.'}
    $visualStudio=& $vswhere -latest -products '*' -property installationPath
    $redist=Get-ChildItem -LiteralPath (Join-Path $visualStudio 'VC\Redist\MSVC') -Directory | Sort-Object Name -Descending | Select-Object -First 1
    $CrtSource=(Get-ChildItem -LiteralPath (Join-Path $redist.FullName 'x64') -Directory -Filter 'Microsoft.VC*.CRT' | Select-Object -First 1).FullName
}
$officeProgram=Join-Path $tools 'libreoffice\program'
$pythonBin=(Get-ChildItem -LiteralPath $officeProgram -Directory -Filter 'python-core-*' | Select-Object -First 1).FullName
foreach($target in @($officeProgram,(Join-Path $pythonBin 'bin'))) {
    foreach($file in Get-ChildItem -LiteralPath $CrtSource -File -Filter '*.dll') {Copy-Item -LiteralPath $file.FullName -Destination $target -Force}
}
Invoke-WebRequest -Uri 'https://visualstudio.microsoft.com/license-terms/vs2026-ga-visualcpp-v14-redist-runtime/' -OutFile (Join-Path $tools 'libreoffice\MSVC-REDIST-LICENSE.html')
Invoke-WebRequest -Uri 'https://visualstudio.microsoft.com/wp-content/uploads/2025/10/Visual-C-V14-License-Redistributable_and_Runtime_ENU.docx' -OutFile (Join-Path $tools 'libreoffice\MSVC-REDIST-LICENSE.docx')
$records = @(
    [ordered]@{Name='FFmpeg';Source='https://ffmpeg.org/';File='ffmpeg/ffmpeg.exe';SHA256=(Get-FileHash -LiteralPath (Join-Path $tools 'ffmpeg\ffmpeg.exe')).Hash},
    [ordered]@{Name='FFprobe';Source='https://ffmpeg.org/';File='ffmpeg/ffprobe.exe';SHA256=(Get-FileHash -LiteralPath (Join-Path $tools 'ffmpeg\ffprobe.exe')).Hash},
    [ordered]@{Name='Pandoc';Version='3.14';Source='https://github.com/jgm/pandoc/releases/tag/3.14';File='pandoc/pandoc.exe';SHA256=(Get-FileHash -LiteralPath (Join-Path $tools 'pandoc\pandoc.exe')).Hash},
    [ordered]@{Name='LibreOffice';Version='26.8.3';Source=($loBase + $loName);ArchiveSHA256=$loHash;File='libreoffice/program/soffice.com'},
    [ordered]@{Name='Microsoft CRT';Source='https://visualstudio.microsoft.com/license-terms/vs2026-ga-visualcpp-v14-redist-runtime/';File='libreoffice/program/vcruntime140.dll';SHA256=(Get-FileHash -LiteralPath (Join-Path $officeProgram 'vcruntime140.dll')).Hash}
)
$records | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $tools 'manifest.json') -Encoding utf8
Write-Output "Tools ready: $tools"

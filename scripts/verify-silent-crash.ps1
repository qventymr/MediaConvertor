param([string]$Configuration='release')
$ErrorActionPreference='Stop'
$projectRoot=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$root=Join-Path $projectRoot ('test-output\crash-'+[Guid]::NewGuid().ToString('N'))
$tools=Join-Path $root 'tools\ffmpeg';[IO.Directory]::CreateDirectory($tools) | Out-Null
Copy-Item -LiteralPath (Join-Path $projectRoot "target\x86_64-pc-windows-msvc\$Configuration\mediaconvertor.exe") -Destination $root
$code=@'
#[link(name = "kernel32")]
unsafe extern "system" {
    fn RaiseException(code: u32, flags: u32, count: u32, arguments: *const usize);
}
fn main() {
    // Simulate the exact zero-code native exception shown in the regression screenshot.
    unsafe { RaiseException(0, 1, 0, std::ptr::null()) }
}
'@
$source=Join-Path $root 'crash.rs';[IO.File]::WriteAllText($source,$code)
& rustc --edition 2024 -C target-feature=+crt-static $source -o (Join-Path $tools 'ffprobe.exe')
if($LASTEXITCODE -ne 0) {throw 'Cannot build the isolated crash probe'}
Copy-Item -LiteralPath (Join-Path $tools 'ffprobe.exe') -Destination (Join-Path $tools 'ffmpeg.exe')
$inputPath=Join-Path $root 'input.mp4';[IO.File]::WriteAllBytes($inputPath,[byte[]]@(1,2,3,4))
Add-Type -Path (Join-Path $PSScriptRoot 'shell-menu-probe.cs')
$before=@([MediaConvertorShellProbe]::VisibleConverterWindows())
$info=[Diagnostics.ProcessStartInfo]::new((Join-Path $root 'mediaconvertor.exe'))
$info.UseShellExecute=$false;$info.CreateNoWindow=$true
foreach($argument in @('--shell-convert','MKV',$inputPath)) {$info.ArgumentList.Add($argument)}
$process=[Diagnostics.Process]::Start($info)
try {
    $deadline=[DateTime]::UtcNow.AddSeconds(15)
    while(-not $process.WaitForExit(10)) {
        if(@([MediaConvertorShellProbe]::UnexpectedConverterWindows() | Where-Object {$_ -notin $before}).Count) {throw 'Native crash opened a visible error dialog'}
        if([DateTime]::UtcNow -gt $deadline) {throw 'Native crash blocked the hidden conversion'}
    }
    if($process.ExitCode -ne 1) {throw "Wrong crash exit code: $($process.ExitCode)"}
    $report=$inputPath+'.mediaconvertor-error-0.txt'
    if(-not [IO.File]::Exists($report)) {throw 'No sibling error report after native crash'}
    if([IO.File]::Exists((Join-Path $root 'input.converted.mkv'))) {throw 'Native crash published output'}
    if(@(Get-ChildItem -LiteralPath $root -Directory -Force -Filter '.mediaconvertor-*').Count) {throw 'Native crash left scratch data'}
    Write-Output 'Verified native exception 0x00000000: no GUI/error dialog, no blocked process, sibling error report and no partial output.'
    Write-Output "Report: $root"
} finally {
    if(-not $process.HasExited) {$process.Kill($true);$process.WaitForExit(5000) | Out-Null}
    $process.Dispose()
}

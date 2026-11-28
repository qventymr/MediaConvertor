#Requires -Version 7.4
param([Parameter(Mandatory=$true)][string]$Executable,[Parameter(Mandatory=$true)][string]$TestRoot)
$ErrorActionPreference='Stop'
$Executable=(Resolve-Path -LiteralPath $Executable).Path
$appRoot=[IO.Path]::GetDirectoryName($Executable)
$ffmpeg=Join-Path $appRoot 'tools\ffmpeg\ffmpeg.exe'
$ffprobe=Join-Path $appRoot 'tools\ffmpeg\ffprobe.exe'
[IO.Directory]::CreateDirectory($TestRoot) | Out-Null
Add-Type -Path (Join-Path $PSScriptRoot 'progress-window-probe.cs')
Add-Type -Path (Join-Path $PSScriptRoot 'shell-menu-probe.cs')
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$source=Join-Path $TestRoot 'Проверка прогресса.mp4'
& $ffmpeg -hide_banner -v error -nostdin -y -f lavfi -i 'testsrc2=size=640x360:rate=30:duration=20' -c:v libx264 -preset ultrafast -pix_fmt yuv420p $source
if($LASTEXITCODE -ne 0) {throw 'Cannot create the progress video fixture'}
$originalHash=(Get-FileHash -LiteralPath $source).Hash
$beforeWindows=@([MediaConvertorShellProbe]::VisibleConverterWindows())
$processes=[Collections.Generic.List[Diagnostics.Process]]::new()
function Assert-ExpectedUi {
    if(@([MediaConvertorShellProbe]::UnexpectedConverterWindows() | Where-Object {$_ -notin $beforeWindows}).Count) {throw 'Shell conversion opened the desktop interface or an error dialog'}
}
function Start-Conversion([string]$InputFile=$source,[string]$Target='WEBM') {
    $info=[Diagnostics.ProcessStartInfo]::new($Executable)
    $info.UseShellExecute=$false;$info.CreateNoWindow=$true
    foreach($argument in @('--shell-convert',$Target,$InputFile)) {$info.ArgumentList.Add($argument)}
    $process=[Diagnostics.Process]::Start($info);$processes.Add($process)
    return $process
}
function Wait-Progress([Diagnostics.Process]$Process) {
    $deadline=[DateTime]::UtcNow.AddSeconds(15)
    while([DateTime]::UtcNow -lt $deadline) {
        Assert-ExpectedUi
        $window=[ConverterProgressProbe]::Find($Process.Id)
        if($window -ne [IntPtr]::Zero) {return $window}
        if($Process.HasExited) {
            $errors=@(Get-ChildItem -LiteralPath $TestRoot -Filter '*error*.txt' -File | ForEach-Object {[IO.File]::ReadAllText($_.FullName)})
            throw "Conversion finished before showing progress: exit $($Process.ExitCode), $errors"
        }
        Start-Sleep -Milliseconds 25
    }
    throw ('No progress dialog: '+([ConverterProgressProbe]::Describe($Process.Id) -join '; '))
}
function Wait-Conversion([Diagnostics.Process]$Process) {
    $deadline=[DateTime]::UtcNow.AddSeconds(120)
    while(-not $Process.WaitForExit(25)) {Assert-ExpectedUi;if([DateTime]::UtcNow -ge $deadline) {throw 'Progress conversion did not finish'}}
    if($Process.ExitCode -ne 0) {throw "Shell conversion failed: $($Process.ExitCode)"}
    if([ConverterProgressProbe]::Find($Process.Id) -ne [IntPtr]::Zero) {throw 'Progress window remains after completion'}
    if(@(Get-ChildItem -LiteralPath $TestRoot -Directory -Force -Filter '.mediaconvertor-*').Count) {throw 'Progress conversion left temporary data'}
}
function Assert-Unchanged([int]$ExpectedOutputs) {
    if((Get-FileHash -LiteralPath $source).Hash -cne $originalHash) {throw 'Source changed'}
    if(@(Get-ChildItem -LiteralPath $TestRoot -File -Filter '*.converted*.webm').Count -ne $ExpectedOutputs) {throw 'Canceled conversion published an output'}
    if(@(Get-ChildItem -LiteralPath $TestRoot -File -Filter '*error*.txt').Count) {throw 'Cancellation created an error report'}
}
try {
    Write-Output 'Checking progress appearance and successful real FFmpeg conversion...'
    $process=Start-Conversion;$window=Wait-Progress $process
    if(-not [ConverterProgressProbe]::Marquee($window)) {throw 'Progress is not in indeterminate mode'}
    $textDeadline=[DateTime]::UtcNow.AddSeconds(2)
    do {
        $element=[System.Windows.Automation.AutomationElement]::FromHandle($window)
        $names=@($element.FindAll([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.Condition]::TrueCondition) | ForEach-Object {$_.Current.Name})
        if(($names -contains [IO.Path]::GetFileName($source)) -and ($names -match 'WEBM')) {break}
        Start-Sleep -Milliseconds 25
    } while([DateTime]::UtcNow -lt $textDeadline -and -not $process.HasExited)
    $rect=[ConverterProgressProbe+Rect]::new()
    if(-not [ConverterProgressProbe]::GetWindowRect($window,[ref]$rect)) {throw 'Cannot inspect progress size'}
    $dpi=[ConverterProgressProbe]::GetDpiForWindow($window)
    if(($rect.Right-$rect.Left)*96/$dpi -gt 600 -or ($rect.Bottom-$rect.Top)*96/$dpi -gt 320) {throw 'Progress window is not compact'}
    $bitmap=[Drawing.Bitmap]::new($rect.Right-$rect.Left,$rect.Bottom-$rect.Top)
    try {$graphics=[Drawing.Graphics]::FromImage($bitmap);try {$dc=$graphics.GetHdc();try {if(-not [ConverterProgressProbe]::PrintWindow($window,$dc,2)) {throw 'Cannot capture the progress dialog'}} finally {$graphics.ReleaseHdc($dc)}} finally {$graphics.Dispose()};$bitmap.Save((Join-Path $TestRoot 'progress.png'),[Drawing.Imaging.ImageFormat]::Png)} finally {$bitmap.Dispose()}
    if(-not ($names -contains [IO.Path]::GetFileName($source)) -or -not ($names -match 'WEBM')) {throw ('Progress omits the filename or target format: '+($names | ConvertTo-Json -Compress))}
    Wait-Conversion $process
    $output=Join-Path $TestRoot 'Проверка прогресса.converted.webm'
    $metadata=& $ffprobe -v error -show_entries stream=codec_name,width,height -of json $output | ConvertFrom-Json
    if($LASTEXITCODE -ne 0 -or $metadata.streams[0].codec_name -ne 'vp9' -or $metadata.streams[0].width -ne 640 -or $metadata.streams[0].height -ne 360) {throw 'Progress conversion did not produce a valid WEBM video'}
    Assert-Unchanged 1
    Write-Output 'Checking Cancel button and window close...'
    foreach($action in @('button','close')) {
        $process=Start-Conversion;$window=Wait-Progress $process
        if($action -eq 'button') {[ConverterProgressProbe]::Cancel($window)} else {[ConverterProgressProbe]::Close($window)}
        Wait-Conversion $process;Assert-Unchanged 1
    }
    Write-Output 'Checking concurrent progress dialogs and independent cancellation...'
    $first=Start-Conversion;$firstWindow=Wait-Progress $first
    $second=Start-Conversion;$secondWindow=Wait-Progress $second
    if($firstWindow -eq $secondWindow) {throw 'Concurrent conversions share a progress window'}
    [ConverterProgressProbe]::Cancel($firstWindow)
    if(-not $first.WaitForExit(10000) -or $first.ExitCode -ne 0) {throw 'First concurrent cancellation failed'}
    if($second.HasExited -or [ConverterProgressProbe]::Find($second.Id) -eq [IntPtr]::Zero) {throw 'Canceling one conversion affected another'}
    [ConverterProgressProbe]::Close($secondWindow);Wait-Conversion $second;Assert-Unchanged 1
    Write-Output 'Checking a quick conversion without an immediate progress flash...'
    $csv=Join-Path $TestRoot 'Таблица.csv';[IO.File]::WriteAllText($csv,"name,value`nПривет,001`n",[Text.UTF8Encoding]::new($false))
    $timer=[Diagnostics.Stopwatch]::StartNew();$process=Start-Conversion $csv 'JSON'
    while(-not $process.WaitForExit(5)) {Assert-ExpectedUi;if([ConverterProgressProbe]::Find($process.Id) -ne [IntPtr]::Zero -and $timer.ElapsedMilliseconds -lt 350) {throw 'A quick conversion flashed a progress dialog immediately'}}
    if($process.ExitCode -ne 0 -or -not [IO.File]::Exists((Join-Path $TestRoot 'Таблица.converted.json'))) {throw 'Quick shell conversion failed'}
    Assert-ExpectedUi;Assert-Unchanged 1
    Write-Output 'PASS: compact marquee progress, Unicode filename/format, successful conversion, automatic close, Cancel button, close button, isolated concurrent jobs, no partial outputs/errors and delayed appearance.'
    Write-Output "Preview: $(Join-Path $TestRoot 'progress.png')"
} finally {
    foreach($process in $processes) {try {if(-not $process.HasExited) {$window=[ConverterProgressProbe]::Find($process.Id);if($window -ne [IntPtr]::Zero) {[ConverterProgressProbe]::Close($window)};if(-not $process.WaitForExit(10000)) {$process.Kill($true);$process.WaitForExit(5000) | Out-Null}}} finally {$process.Dispose()}}
}

param([string]$Configuration = 'debug')
$ErrorActionPreference = 'Stop'
$projectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$guiPath = Join-Path $projectRoot "target\x86_64-pc-windows-msvc\$Configuration\mediaconvertor.exe"
$testRoot = Join-Path $projectRoot ('test-output\gui-' + [Guid]::NewGuid().ToString('N'))
[IO.Directory]::CreateDirectory($testRoot) | Out-Null
$utf8 = [Text.UTF8Encoding]::new($false)
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class ConverterWindowTest {
    public delegate bool EnumProc(IntPtr window,IntPtr value);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc callback,IntPtr value);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr window,out uint process);
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr window,int id);
    [DllImport("user32.dll")] public static extern bool IsWindowEnabled(IntPtr window);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr window,StringBuilder text,int count);
    [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr window,uint message,IntPtr wparam,IntPtr lparam);
    [DllImport("user32.dll",EntryPoint="SendMessageW",CharSet=CharSet.Unicode)] public static extern IntPtr ReadText(IntPtr window,uint message,IntPtr wparam,StringBuilder text);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window,uint message,IntPtr wparam,IntPtr lparam);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window,out Rect rect);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr window,IntPtr dc,uint flags);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr window,IntPtr after,int x,int y,int width,int height,uint flags);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr window,int command);
    [DllImport("user32.dll")] public static extern bool RedrawWindow(IntPtr window,IntPtr rect,IntPtr region,uint flags);
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left,Top,Right,Bottom; }
    public static IntPtr Find(int process,string className) {
        IntPtr found=IntPtr.Zero;
        EnumWindows((window,value)=>{uint owner;GetWindowThreadProcessId(window,out owner);var name=new StringBuilder(256);GetClassName(window,name,name.Capacity);if(owner==process && name.ToString()==className){found=window;return false;}return true;},IntPtr.Zero);
        return found;
    }
    public static string Text(IntPtr window) { var text=new StringBuilder(32768);ReadText(window,0x0d,(IntPtr)text.Capacity,text);return text.ToString(); }
}
'@

function Control([int]$Id) { [ConverterWindowTest]::GetDlgItem($script:window,$Id) }
function Command([int]$Id) { [ConverterWindowTest]::SendMessage($script:window,0x111,[IntPtr]$Id,[IntPtr]::Zero) | Out-Null }
function Log { [ConverterWindowTest]::Text((Control 114)) }
function Wait-Idle {
    $deadline = [DateTime]::UtcNow.AddSeconds(20)
    while ([DateTime]::UtcNow -lt $deadline) {
        if ($script:process.HasExited) { throw "Window exited: $($script:process.ExitCode)" }
        if ([ConverterWindowTest]::IsWindowEnabled((Control 1))) { return }
        Start-Sleep -Milliseconds 50
    }
    throw "GUI did not return to idle: $(Log)"
}
function Start-Gui([string]$Path) {
    $script:priorProcessIds = @([Diagnostics.Process]::GetProcessesByName('mediaconvertor') | ForEach-Object { $id = $_.Id; $_.Dispose(); $id })
    $info = [Diagnostics.ProcessStartInfo]::new($guiPath)
    $info.ArgumentList.Add('--open'); $info.ArgumentList.Add($Path)
    $info.UseShellExecute = $false; $info.WindowStyle = [Diagnostics.ProcessWindowStyle]::Hidden
    $script:process = [Diagnostics.Process]::Start($info)
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    $script:window = [IntPtr]::Zero
    while ([DateTime]::UtcNow -lt $deadline) {
        if ($script:process.HasExited) { throw "GUI exited with $($script:process.ExitCode)" }
        $script:window = [ConverterWindowTest]::Find($script:process.Id,'MediaConvertor.NativeWindow')
        if ($script:window -ne [IntPtr]::Zero -and (Control 1) -ne [IntPtr]::Zero) { break }
        Start-Sleep -Milliseconds 50
    }
    if ((Control 1) -eq [IntPtr]::Zero) { throw 'Missing native controls' }
    Wait-Idle
    if ([ConverterWindowTest]::Text((Control 110)) -cne $Path) { throw 'Explorer --open lost Unicode filename' }
}
function Stop-Gui {
    if ($null -eq $script:process) { return }
    try {
        if (-not $script:process.HasExited) {
            [ConverterWindowTest]::PostMessage($script:window,0x10,[IntPtr]::Zero,[IntPtr]::Zero) | Out-Null
            if (-not $script:process.WaitForExit(10000)) { $script:process.Kill($true); throw 'GUI did not shut down' }
        }
        if ($script:process.ExitCode -ne 0) { throw "GUI exit code: $($script:process.ExitCode)" }
        $remaining = @([Diagnostics.Process]::GetProcessesByName('mediaconvertor') | ForEach-Object { $id = $_.Id; $_.Dispose(); if ($id -notin $script:priorProcessIds) { $id } })
        if ($remaining.Count -ne 0) { throw 'GUI left a worker process' }
    } finally { $script:process.Dispose(); $script:process = $null }
}
function Capture([string]$Name) {
    [ConverterWindowTest]::ShowWindow($script:window,4) | Out-Null
    [ConverterWindowTest]::RedrawWindow($script:window,[IntPtr]::Zero,[IntPtr]::Zero,0x185) | Out-Null
    Start-Sleep -Milliseconds 150
    $rectangle = [ConverterWindowTest+Rect]::new()
    [ConverterWindowTest]::GetWindowRect($script:window,[ref]$rectangle) | Out-Null
    $bitmap = [Drawing.Bitmap]::new($rectangle.Right-$rectangle.Left,$rectangle.Bottom-$rectangle.Top)
    $graphics = [Drawing.Graphics]::FromImage($bitmap); $dc = $graphics.GetHdc()
    try { if (-not [ConverterWindowTest]::PrintWindow($script:window,$dc,2)) { throw 'PrintWindow failed' } }
    finally { $graphics.ReleaseHdc($dc); $graphics.Dispose() }
    try { $bitmap.Save((Join-Path $testRoot $Name),[Drawing.Imaging.ImageFormat]::Png) }
    finally { $bitmap.Dispose() }
    [ConverterWindowTest]::ShowWindow($script:window,0) | Out-Null
}

$process = $null
try {
    $inputPath = Join-Path $testRoot 'Проверка интерфейса.csv'
    [IO.File]::WriteAllText($inputPath,"name,value`r`nПривет,001`r`n",$utf8)
    Start-Gui $inputPath
    Capture 'desktop.png'
    Command 1
    Wait-Idle
    if ((Log) -notmatch '^Готово:') { throw "Conversion failed in GUI: $(Log)" }
    $jsonPath = Get-ChildItem -LiteralPath $testRoot -Filter '*.converted.json' | Select-Object -First 1
    if ($null -eq $jsonPath) { throw 'GUI did not create JSON' }
    $record = [IO.File]::ReadAllText($jsonPath.FullName) | ConvertFrom-Json
    if ($record.value -cne '001') { throw 'GUI changed table data' }
    Capture 'converted.png'
    [ConverterWindowTest]::ShowWindow($window,4) | Out-Null
    [ConverterWindowTest]::PostMessage($window,0x111,[IntPtr]100,[IntPtr]::Zero) | Out-Null
    $deadline = [DateTime]::UtcNow.AddSeconds(5)
    do {
        $dialog = [ConverterWindowTest]::Find($process.Id,'#32770')
        if ($dialog -ne [IntPtr]::Zero) { break }
        Start-Sleep -Milliseconds 50
    } while ([DateTime]::UtcNow -lt $deadline)
    if ($dialog -eq [IntPtr]::Zero) { throw 'File picker did not open' }
    [ConverterWindowTest]::PostMessage($dialog,0x111,[IntPtr]2,[IntPtr]::Zero) | Out-Null
    do {
        if ([ConverterWindowTest]::Find($process.Id,'#32770') -eq [IntPtr]::Zero -and [ConverterWindowTest]::IsWindowEnabled($window)) { break }
        Start-Sleep -Milliseconds 50
    } while ([DateTime]::UtcNow -lt $deadline)
    if ([ConverterWindowTest]::Find($process.Id,'#32770') -ne [IntPtr]::Zero) { throw 'File picker did not close after cancellation' }
    Wait-Idle
    Stop-Gui

    $bad = Join-Path $testRoot 'Повреждённые субтитры.srt'
    [IO.File]::WriteAllText($bad,'bad subtitles',$utf8)
    Start-Gui $bad
    Command 1
    Wait-Idle
    if ((Log) -notmatch 'неверный|ожидается') { throw "GUI did not explain bad input: $(Log)" }
    Stop-Gui

    $large = Join-Path $testRoot 'Отмена.csv'
    [IO.File]::WriteAllText($large,"name`n" + ((('x' * 64) + "`n") * 60000),$utf8)
    Start-Gui $large
    Command 1
    Command 2
    Wait-Idle
    if ((Log) -notmatch 'отменена') { throw "GUI cancellation failed: $(Log)" }
    if (@(Get-ChildItem -LiteralPath $testRoot -Filter 'Отмена.converted*').Count -ne 0) { throw 'Cancelled job published output' }
    [ConverterWindowTest]::SetWindowPos($window,[IntPtr]::Zero,0,0,720,450,0x16) | Out-Null
    [ConverterWindowTest]::SendMessage($window,0x115,[IntPtr]7,[IntPtr]::Zero) | Out-Null
    Capture 'small-window.png'
    $footer = [ConverterWindowTest+Rect]::new(); $parent = [ConverterWindowTest+Rect]::new()
    [ConverterWindowTest]::GetWindowRect($window,[ref]$parent) | Out-Null
    [ConverterWindowTest]::GetWindowRect((Control 102),[ref]$footer) | Out-Null
    if ($footer.Top -lt $parent.Top -or $footer.Bottom -gt $parent.Bottom) { throw 'Footer is inaccessible in small window' }
    Command 1
    Stop-Gui
    if (@(Get-ChildItem -LiteralPath $testRoot -Force -Directory -Filter '.mediaconvertor-*').Count -ne 0) { throw 'GUI leaked scratch data' }
    Write-Output 'GUI verified: Explorer argument, Unicode, conversion, file-dialog opening/cancellation, errors, cancellation, scrolling and shutdown.'
    Write-Output "Screenshots: $testRoot"
} finally { Stop-Gui }

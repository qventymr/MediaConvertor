#Requires -Version 7.4
param([Parameter(Mandatory=$true)][string]$Installer,[string]$TestRoot)
$ErrorActionPreference='Stop'
$projectRoot=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$Installer=(Resolve-Path -LiteralPath $Installer).Path
$uninstallKey='Software\Microsoft\Windows\CurrentVersion\Uninstall\{08F5F2D8-E19C-4753-84DD-18EE81C25FEA}_is1'
$classId=[regex]::Match([IO.File]::ReadAllText((Join-Path $projectRoot 'src\windows\shell_extension.rs')),'CLSID_TEXT: &str = "(\{[0-9A-F-]+\})"').Groups[1].Value
$serverKey='Software\Classes\CLSID\'+$classId+'\InprocServer32'
$handlerKey='Software\Classes\*\shellex\ContextMenuHandlers\MediaConvertor'
$registry=[Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::CurrentUser,[Microsoft.Win32.RegistryView]::Registry64)
function Get-RegistryValue([string]$Key,[string]$Name='') {
    $opened=$registry.OpenSubKey($Key)
    if($null -eq $opened) {return $null}
    try {$opened.GetValue($Name,$null)} finally {$opened.Dispose()}
}
if($null -ne (Get-RegistryValue $uninstallKey 'DisplayName')) {throw 'An installed MediaConvertor already exists; refusing to replace it during verification'}
$previousServer=Get-RegistryValue $serverKey
$previousConsole=$null
if($previousServer) {
    $previousFolder=[IO.Path]::GetDirectoryName($previousServer)
    $previousConsole=Join-Path $previousFolder 'mc-console.exe'
    if(-not [IO.File]::Exists($previousConsole)) {throw 'Cannot restore the existing Explorer registration after verification'}
}
$temporaryParent=[IO.Path]::GetFullPath([IO.Path]::GetTempPath())
if(-not $TestRoot) {$TestRoot=Join-Path $temporaryParent ('mc-setup-test-'+[Guid]::NewGuid().ToString('N'))}
$TestRoot=[IO.Path]::GetFullPath($TestRoot)
if(-not $TestRoot.StartsWith([IO.Path]::TrimEndingDirectorySeparator($temporaryParent)+'\',[StringComparison]::OrdinalIgnoreCase) -or [IO.Path]::GetFileName($TestRoot) -notlike 'mc-setup-test-*' -or [IO.Directory]::Exists($TestRoot)) {throw 'Use a new mc-setup-test-* directory immediately below TEMP'}
[IO.Directory]::CreateDirectory($TestRoot) | Out-Null
$shortcuts=@((Join-Path ([Environment]::GetFolderPath('Programs')) 'MediaConvertor.lnk'),(Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'MediaConvertor.lnk'))
$shortcutBackups=@{}
foreach($shortcut in $shortcuts) {if([IO.File]::Exists($shortcut)) {$shortcutBackups[$shortcut]=[IO.File]::ReadAllBytes($shortcut)}}
$firstApp=Join-Path $TestRoot 'Программа с пробелами'
$secondApp=Join-Path $TestRoot 'Без меню'
function Invoke-Setup([string]$Destination,[string]$Tasks,[string]$LogName) {
    $arguments='/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /LANG=russian /DIR="'+$Destination+'" /TASKS="'+$Tasks+'" /LOG="'+(Join-Path $TestRoot $LogName)+'"'
    $process=Start-Process -FilePath $Installer -ArgumentList $arguments -WindowStyle Hidden -Wait -PassThru
    if($process.ExitCode -ne 0) {throw "Installer failed: $($process.ExitCode). Log: $LogName"}
    if((Get-RegistryValue $uninstallKey 'InstallLocation').TrimEnd('\') -ine $Destination.TrimEnd('\')) {throw 'Installed application is not registered in Windows Apps'}
}
function Invoke-Uninstall([string]$App,[string]$LogName) {
    $uninstaller=Join-Path $App 'unins000.exe'
    if(-not [IO.File]::Exists($uninstaller)) {throw 'Uninstaller is missing'}
    $arguments='/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG="'+(Join-Path $TestRoot $LogName)+'"'
    $process=Start-Process -FilePath $uninstaller -ArgumentList $arguments -WindowStyle Hidden -Wait -PassThru
    if($process.ExitCode -ne 0) {throw "Uninstaller failed: $($process.ExitCode). Log: $LogName"}
    $deadline=[DateTime]::UtcNow.AddSeconds(30)
    while([IO.File]::Exists($uninstaller) -and [DateTime]::UtcNow -lt $deadline) {Start-Sleep -Milliseconds 100}
    if($null -ne (Get-RegistryValue $uninstallKey 'DisplayName')) {throw 'Windows Apps entry remains after uninstall'}
}
function Get-Sha256([string]$Path) {
    $stream=[IO.File]::OpenRead($Path)
    try {[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($stream)).ToLowerInvariant()} finally {$stream.Dispose()}
}
try {
    Write-Output 'Installing with Explorer menu and desktop shortcut into a Unicode path...'
    Invoke-Setup $firstApp 'explorermenu,desktopicon' 'install.log'
    $registered=Get-RegistryValue $serverKey
    if(-not $registered -or [IO.Path]::GetDirectoryName($registered) -ine $firstApp -or -not [IO.File]::Exists($registered)) {throw 'Installer did not register its Explorer handler'}
    if((Get-RegistryValue $handlerKey) -ine $classId) {throw 'Explorer handler registration is missing'}
    if([IO.File]::Exists((Join-Path $firstApp 'mediaconvertor_core.dll'))) {throw 'Obsolete DLL was included in the installer'}
    $shell=New-Object -ComObject WScript.Shell
    try {foreach($shortcut in $shortcuts) {
        if(-not [IO.File]::Exists($shortcut)) {throw "Missing shortcut: $shortcut"}
        $link=$shell.CreateShortcut($shortcut)
        try {if($link.TargetPath -ine (Join-Path $firstApp 'mediaconvertor.exe')) {throw 'Shortcut points to a different installation'}} finally {[Runtime.InteropServices.Marshal]::FinalReleaseComObject($link) | Out-Null}
    }} finally {[Runtime.InteropServices.Marshal]::FinalReleaseComObject($shell) | Out-Null}
    $verified=0
    foreach($line in [IO.File]::ReadAllLines((Join-Path $firstApp 'SHA256SUMS.txt'))) {
        if($line -notmatch '^([0-9a-f]{64})  (.+)$') {throw 'Invalid installed checksum manifest'}
        $expected=$Matches[1];$relative=$Matches[2]
        if((Get-Sha256 (Join-Path $firstApp $relative)) -cne $expected) {throw "Installed payload checksum mismatch: $relative"}
        $verified++
    }
    Write-Output "Verified $verified installed payload files. Testing actual Explorer commands and icon..."
    $pwsh=(Get-Process -Id $PID).Path
    & $pwsh -NoProfile -File (Join-Path $PSScriptRoot 'verify-cascade.ps1') -Executable (Join-Path $firstApp 'mediaconvertor.exe') -TestRoot (Join-Path $TestRoot 'fixtures')
    if($LASTEXITCODE -ne 0) {throw 'Installed Explorer conversions failed'}
    & $pwsh -NoProfile -File (Join-Path $PSScriptRoot 'verify-icon.ps1') -Executable (Join-Path $firstApp 'mediaconvertor.exe') -OutputDirectory (Join-Path $TestRoot 'icons')
    if($LASTEXITCODE -ne 0) {throw 'Installed Explorer icon failed'}
    & $pwsh -NoProfile -File (Join-Path $PSScriptRoot 'verify-progress.ps1') -Executable (Join-Path $firstApp 'mediaconvertor.exe') -TestRoot (Join-Path $TestRoot 'progress')
    if($LASTEXITCODE -ne 0) {throw 'Installed Explorer progress or cancellation failed'}
    $userFile=Join-Path $firstApp 'keep-user-data.txt';[IO.File]::WriteAllText($userFile,'untracked user content')
    Write-Output 'Uninstalling and checking removal of menu, shortcuts and bundled tools...'
    Invoke-Uninstall $firstApp 'uninstall.log'
    if((Get-RegistryValue $serverKey) -or (Get-RegistryValue $handlerKey)) {throw 'Explorer registration remains after uninstall'}
    foreach($shortcut in $shortcuts) {if([IO.File]::Exists($shortcut)) {throw 'Shortcut remains after uninstall'}}
    $remaining=@(Get-ChildItem -LiteralPath $firstApp -Recurse -File)
    if($remaining.Count -ne 1 -or $remaining[0].FullName -ine $userFile) {throw 'Installed payload was not completely removed'}
    if([IO.File]::ReadAllText($userFile) -cne 'untracked user content') {throw 'Uninstaller changed untracked user content'}
    Write-Output 'Installing without the Explorer menu and checking ownership during uninstall...'
    Invoke-Setup $secondApp '' 'install-without-menu.log'
    if(Get-RegistryValue $serverKey) {throw 'Menu was registered despite the disabled task'}
    if([IO.File]::Exists($shortcuts[1])) {throw 'Desktop shortcut was created despite the disabled task'}
    if($previousConsole) {
        & $previousConsole install-menu --exe (Join-Path ([IO.Path]::GetDirectoryName($previousConsole)) 'mediaconvertor.exe')
        if($LASTEXITCODE -ne 0) {throw 'Cannot register the original application'}
    }
    Invoke-Uninstall $secondApp 'uninstall-without-menu.log'
    if((Get-RegistryValue $serverKey) -ine $previousServer) {throw 'Uninstaller removed a menu owned by another copy'}
    if([IO.Directory]::Exists($secondApp)) {throw 'Second installation directory remains after uninstall'}
    Write-Output "PASS: installer, $verified payload checksums, Unicode paths, shortcuts, Explorer conversions/icon, optional menu, uninstall, preserved user content and foreign registration."
} finally {
    $cleanupErrors=[Collections.Generic.List[string]]::new()
    if($previousConsole) {
        try {
            & $previousConsole install-menu --exe (Join-Path ([IO.Path]::GetDirectoryName($previousConsole)) 'mediaconvertor.exe')
            if($LASTEXITCODE -ne 0) {throw 'Failed to restore the original Explorer menu'}
        } catch {$cleanupErrors.Add($_.ToString())}
    }
    foreach($app in @($firstApp,$secondApp)) {
        try {if([IO.File]::Exists((Join-Path $app 'unins000.exe'))) {Invoke-Uninstall $app ('cleanup-'+[IO.Path]::GetFileName($app)+'.log')}} catch {$cleanupErrors.Add($_.ToString())}
    }
    foreach($shortcut in $shortcutBackups.Keys) {try {[IO.File]::WriteAllBytes($shortcut,$shortcutBackups[$shortcut])} catch {$cleanupErrors.Add($_.ToString())}}
    $registry.Dispose()
    Write-Output "Verification logs: $TestRoot"
    if($cleanupErrors.Count) {throw ('Verification cleanup failed: '+($cleanupErrors -join '; '))}
}

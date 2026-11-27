param([switch]$Install)
$ErrorActionPreference='Stop'
$projectRoot=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$application=Join-Path $projectRoot 'dist\MediaConvertor\mediaconvertor.exe'
$console=Join-Path $projectRoot 'dist\MediaConvertor\mc-console.exe'
if ($Install) {
    & $console uninstall-menu
    if ($LASTEXITCODE -ne 0) {throw 'Menu removal failed'}
    foreach($path in @('Software\Classes\*\shellex\ContextMenuHandlers\MediaConvertor','Software\Classes\CLSID\{49004889-9FA4-45A7-ADDC-0616EC5DC00A}')) {
        $key=[Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($path)
        if($key) {$key.Dispose();throw "Menu removal left a COM registration: $path"}
    }
    $root=[Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Software\Classes\SystemFileAssociations')
    if ($root) {
        try {
            foreach($extension in $root.GetSubKeyNames()) {
                $key=$root.OpenSubKey($extension+'\shell\MediaConvertor')
                if ($key) {$key.Dispose();throw "Menu removal left a registration: $extension"}
            }
        } finally {$root.Dispose()}
    }
}
& (Join-Path $PSScriptRoot 'verify-cascade.ps1') -Executable $application -Install:$Install

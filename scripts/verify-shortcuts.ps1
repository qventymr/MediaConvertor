param([Parameter(Mandatory=$true)][string]$ApplicationDirectory)
$ErrorActionPreference='Stop'
$expected=Join-Path $ApplicationDirectory 'mediaconvertor.exe'
$shortcuts=@((Join-Path ([Environment]::GetFolderPath('Programs')) 'MediaConvertor.lnk'),(Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'MediaConvertor.lnk'))
$shell=New-Object -ComObject WScript.Shell
try {
    foreach($shortcut in $shortcuts) {
        if(-not [IO.File]::Exists($shortcut)) {throw "Missing shortcut: $shortcut"}
        $link=$shell.CreateShortcut($shortcut)
        try {
            if($link.TargetPath -ine $expected) {throw 'Shortcut points to a different installation'}
        } finally {[Runtime.InteropServices.Marshal]::FinalReleaseComObject($link) | Out-Null}
    }
} finally {[Runtime.InteropServices.Marshal]::FinalReleaseComObject($shell) | Out-Null}

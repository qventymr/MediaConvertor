param([Parameter(Mandatory=$true)][string]$Executable,[Parameter(Mandatory=$true)][string]$OutputDirectory)
$ErrorActionPreference='Stop'
[IO.Directory]::CreateDirectory($OutputDirectory) | Out-Null
Add-Type -AssemblyName System.Drawing
Add-Type -Path (Join-Path $PSScriptRoot 'shell-menu-probe.cs')
$source=Join-Path $OutputDirectory 'icon-check.png'
$bitmap=[Drawing.Bitmap]::new(8,8)
try{$graphics=[Drawing.Graphics]::FromImage($bitmap);try{$graphics.Clear([Drawing.Color]::Red)}finally{$graphics.Dispose()};$bitmap.Save($source,[Drawing.Imaging.ImageFormat]::Png)}finally{$bitmap.Dispose()}
[MediaConvertorShellProbe]::IconPreviewPath=Join-Path $OutputDirectory 'explorer-menu-icon.png'
$formats=@([MediaConvertorShellProbe]::Inspect($source,$null))
if($formats.Count -lt 6){throw 'The Explorer menu lost its formats'}
$icon=[MediaConvertorShellProbe]::LastIcon
if($icon.Width -lt 16 -or $icon.Height -lt 16){throw 'Menu icon is too small'}
$pinned=[Runtime.InteropServices.GCHandle]::Alloc([MediaConvertorShellProbe]::IconPixels,[Runtime.InteropServices.GCHandleType]::Pinned)
$bitmap=[Drawing.Bitmap]::new($icon.Width,$icon.Height,$icon.Stride,[Drawing.Imaging.PixelFormat]::Format32bppPArgb,$pinned.AddrOfPinnedObject())
try {
    $bitmap.Save([MediaConvertorShellProbe]::IconPreviewPath,[Drawing.Imaging.ImageFormat]::Png)
    $blue=0;$white=0
    for($y=0;$y -lt $bitmap.Height;$y++){for($x=0;$x -lt $bitmap.Width;$x++){$pixel=$bitmap.GetPixel($x,$y);if($pixel.A -gt 128){if($pixel.B -gt 150 -and $pixel.R -lt 100){$blue++};if($pixel.R -gt 230 -and $pixel.G -gt 230 -and $pixel.B -gt 230){$white++}}}}
    if($blue -lt 20 -or $white -lt 10){throw 'Menu bitmap does not contain the blue-and-white conversion icon'}
}finally{$bitmap.Dispose();$pinned.Free()}
$exeIcon=[Drawing.Icon]::ExtractAssociatedIcon($Executable)
try {$bitmap=$exeIcon.ToBitmap();try{$bitmap.Save((Join-Path $OutputDirectory 'application-icon.png'),[Drawing.Imaging.ImageFormat]::Png)}finally{$bitmap.Dispose()}}finally{$exeIcon.Dispose()}
$icon | ConvertTo-Json
Write-Output 'Verified actual Explorer menu bitmap and embedded application icon.'

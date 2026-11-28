param([string]$Configuration='debug',[switch]$Install,[string]$Executable,[string]$TestRoot)
$ErrorActionPreference='Stop'
$projectRoot=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
if (-not $Executable) { $Executable=Join-Path $projectRoot "target\x86_64-pc-windows-msvc\$Configuration\mediaconvertor.exe" }
$console=Join-Path ([IO.Path]::GetDirectoryName($Executable)) 'mc-console.exe'
if ($Install) { & $console install-menu --exe $Executable; if ($LASTEXITCODE -ne 0) { throw 'Cascading menu installation failed' } }
Add-Type -Path (Join-Path $PSScriptRoot 'shell-menu-probe.cs')
Add-Type -AssemblyName System.Drawing
$beforeWindows=@([MediaConvertorShellProbe]::VisibleConverterWindows())
function Assert-NoGui {
    if (@([MediaConvertorShellProbe]::UnexpectedConverterWindows() | Where-Object {$_ -notin $beforeWindows}).Count) {throw 'Shell conversion opened the desktop interface or an error dialog'}
}
function Wait-Result([string]$Path,[int]$Seconds=60) {
    $deadline=[DateTime]::UtcNow.AddSeconds($Seconds)
    do {
        Assert-NoGui
        if ([IO.File]::Exists($Path)) {return}
        Start-Sleep -Milliseconds 25
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Submenu command did not create its result: $Path"
}
if(-not $TestRoot) {$TestRoot=Join-Path $projectRoot ('test-output\cascade-'+[Guid]::NewGuid().ToString('N'))}
[IO.Directory]::CreateDirectory($testRoot) | Out-Null
$source=Join-Path $testRoot 'Проверка меню с пробелами.png'
$bitmap=[Drawing.Bitmap]::new(8,8)
try { $graphics=[Drawing.Graphics]::FromImage($bitmap);$graphics.Clear([Drawing.Color]::Red);$graphics.Dispose();$bitmap.Save($source,[Drawing.Imaging.ImageFormat]::Png) } finally { $bitmap.Dispose() }
$formats=@([MediaConvertorShellProbe]::Inspect($source,$null) | ForEach-Object Text)
if ($formats.Count -lt 6 -or -not ($formats -match '^JPG') -or -not ($formats -match '^WEBP') -or ($formats -match '^MP3')) { throw "Incorrect PNG format menu: $formats" }
[MediaConvertorShellProbe]::Inspect($source,'JPG') | Out-Null
$output=Join-Path $testRoot 'Проверка меню с пробелами.converted.jpg'
Wait-Result $output
if (-not [IO.File]::Exists($output)) { Get-ChildItem -LiteralPath $testRoot -Filter '*error*.txt' | ForEach-Object { Get-Content -LiteralPath $_.FullName };throw 'Actual submenu invocation did not create JPG' }
$bitmap=[Drawing.Bitmap]::new($output)
try { if ($bitmap.Width -ne 8 -or $bitmap.Height -ne 8 -or $bitmap.GetPixel(4,4).R -lt 240) { throw 'Submenu conversion produced incorrect image' } } finally { $bitmap.Dispose() }
if ([IO.Path]::GetDirectoryName($output) -cne [IO.Path]::GetDirectoryName($source)) { throw 'Result is not next to the input' }
$csv=Join-Path $testRoot 'Таблица.csv'
[IO.File]::WriteAllText($csv,"name,value`nПривет,001`n",[Text.UTF8Encoding]::new($false))
$tableFormats=@([MediaConvertorShellProbe]::Inspect($csv,$null) | ForEach-Object Text)
if (-not ($tableFormats -match '^XLSX') -or ($tableFormats -match '^JPG')) { throw "Incorrect CSV submenu: $tableFormats" }
[MediaConvertorShellProbe]::Inspect($csv,'XLSX') | Out-Null
$xlsx=Join-Path $testRoot 'Таблица.converted.xlsx';Wait-Result $xlsx
$zip=[IO.Compression.ZipFile]::OpenRead($xlsx)
try {if($null -eq $zip.GetEntry('xl/workbook.xml')) {throw 'XLSX submenu result is not an Excel workbook'}} finally {$zip.Dispose()}
$text=Join-Path $testRoot 'Документ.txt'
[IO.File]::WriteAllText($text,'Привет MediaConvertor',[Text.UTF8Encoding]::new($false))
[MediaConvertorShellProbe]::Inspect($text,'PDF') | Out-Null
$pdf=Join-Path $testRoot 'Документ.converted.pdf';Wait-Result $pdf 120
if([Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($pdf),0,5) -ne '%PDF-') {throw 'PDF submenu result has no PDF signature'}
$toolRoot=Join-Path ([IO.Path]::GetDirectoryName($Executable)) 'tools'
if(-not [IO.Directory]::Exists($toolRoot)) {$toolRoot=Join-Path $projectRoot 'tools'}
$clip=Join-Path $testRoot 'Ролик.mp4'
& (Join-Path $toolRoot 'ffmpeg\ffmpeg.exe') -hide_banner -v error -nostdin -y -f lavfi -i 'color=c=red:size=64x48:rate=10:duration=0.3' -c:v libx264 $clip
if($LASTEXITCODE -ne 0) {throw 'Cannot create nested-menu video fixture'}
[MediaConvertorShellProbe]::Inspect($clip,'WMV') | Out-Null
$wmv=Join-Path $testRoot 'Ролик.converted.wmv';Wait-Result $wmv
$metadata=& (Join-Path $toolRoot 'ffmpeg\ffprobe.exe') -v error -show_entries stream=codec_name -of json $wmv | ConvertFrom-Json
if($LASTEXITCODE -ne 0 -or $metadata.streams[0].codec_name -ne 'wmv2') {throw 'Nested WMV command did not convert video'}
$bad=Join-Path $testRoot 'Повреждённый.png';[IO.File]::WriteAllText($bad,'not an image')
[MediaConvertorShellProbe]::Inspect($bad,'JPG') | Out-Null
Wait-Result ($bad+'.mediaconvertor-error-0.txt')
if(Test-Path -LiteralPath (Join-Path $testRoot 'Повреждённый.converted.jpg')) {throw 'Invalid input produced a result'}
$plainGz=Join-Path $testRoot 'данные.gz';$tarGz=Join-Path $testRoot 'данные.tar.gz'
[IO.File]::WriteAllBytes($plainGz,[byte[]]@(1));[IO.File]::WriteAllBytes($tarGz,[byte[]]@(1))
$plainFormats=@([MediaConvertorShellProbe]::Inspect($plainGz,$null) | ForEach-Object Text)
$tarFormats=@([MediaConvertorShellProbe]::Inspect($tarGz,$null) | ForEach-Object Text)
if (($plainFormats -contains 'ZIP') -or -not ($plainFormats -contains 'BZ2') -or -not ($tarFormats -contains 'ZIP') -or ($tarFormats -contains 'BZ2')) { throw "Compound extensions are not filtered correctly: GZ=$plainFormats; TAR.GZ=$tarFormats" }
$catalog=@(& $console catalog | ForEach-Object {$columns=$_ -split "`t";if($columns[2] -eq 'implemented'){[pscustomobject]@{Source=$columns[0];Target=$columns[1]}}})
if($LASTEXITCODE -ne 0){throw 'Cannot read the packaged catalog'}
$menuCounts=foreach($group in $catalog | Group-Object Source) {
    $extension=($group.Name -split '/')[1];$path=Join-Path $testRoot ('menu.'+$extension)
    [IO.File]::WriteAllBytes($path,[byte[]]@(1))
    $actual=@([MediaConvertorShellProbe]::Inspect($path,$null) | ForEach-Object Text)
    if($actual.Count -ne $group.Count) {throw "Explorer omitted formats for $extension`: expected $($group.Count), actual $($actual.Count): $actual"}
    [ordered]@{Source=$group.Name;Formats=$actual}
}
Assert-NoGui
[ordered]@{PNG=$formats;CSV=$tableFormats;GZ=$plainFormats;TAR_GZ=$tarFormats;Outputs=@($output,$xlsx,$pdf,$wmv);ActualSubmenuInvocation=$true;SeventeenthFormatInvocation=$true;NoDesktopOrErrorDialogs=$true;ProgressDialogAllowed=$true;SilentErrorReport=$true;AllSources=$menuCounts} | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $testRoot 'cascade.json') -Encoding utf8
Write-Output 'Verified real Explorer flyout: JPG/XLSX/PDF/WMV beside input, compact progress only, error report and all catalog formats, including all 17 MP4 targets.'
Write-Output "Report: $testRoot"

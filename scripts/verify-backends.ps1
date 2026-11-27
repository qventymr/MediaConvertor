param(
    [ValidateSet('images','media','archives','sheets','office')][string]$Group='media',
    [string]$Configuration='release',
    [string]$Executable,
    [ValidateRange(1,8)][int]$ShardCount=1,
    [ValidateRange(0,7)][int]$ShardIndex=0,
    [string]$PairFilter
)
$ErrorActionPreference='Stop'
$projectRoot=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
if (-not $Executable) { $Executable=Join-Path $projectRoot "target\x86_64-pc-windows-msvc\$Configuration\mc-console.exe" }
$tools=Join-Path $projectRoot 'tools'
$ffmpeg=Join-Path $tools 'ffmpeg\ffmpeg.exe'
$ffprobe=Join-Path $tools 'ffmpeg\ffprobe.exe'
$pandoc=Join-Path $tools 'pandoc\pandoc.exe'
$sevenZip='C:\Program Files\7-Zip\7z.exe'
$testRoot=Join-Path $projectRoot ('test-output\backends-'+$Group+'-'+[Guid]::NewGuid().ToString('N'))
$fixtureRoot=Join-Path $testRoot 'fixtures'
[IO.Directory]::CreateDirectory($fixtureRoot) | Out-Null
$utf8=[Text.UTF8Encoding]::new($false)
$fixtures=@{}
$results=[Collections.Generic.List[object]]::new()
if($Group -eq 'office') {
    Add-Type -Path (Join-Path $PSScriptRoot 'shell-menu-probe.cs')
    $beforeWindows=@([MediaConvertorShellProbe]::VisibleConverterWindows())
}
function Check-NoGui {
    if($Group -eq 'office' -and @([MediaConvertorShellProbe]::VisibleConverterWindows() | Where-Object {$_ -notin $beforeWindows}).Count) {
        throw 'Office conversion opened a visible application/crash window'
    }
}

function Run([string]$File,[string[]]$Arguments,[int]$Timeout=360) {
    $info=[Diagnostics.ProcessStartInfo]::new($File)
    $info.UseShellExecute=$false;$info.CreateNoWindow=$true
    $info.RedirectStandardOutput=$true;$info.RedirectStandardError=$true
    $info.StandardOutputEncoding=$utf8;$info.StandardErrorEncoding=$utf8
    foreach($argument in $Arguments) { $info.ArgumentList.Add($argument) }
    if ([IO.Path]::GetFileName($File) -eq 'python.exe') {
        $info.Environment['PYTHONPATH']=[IO.Path]::GetDirectoryName($File)
        $info.Environment['PYTHONNOUSERSITE']='1';$info.Environment['PYTHONDONTWRITEBYTECODE']='1'
    }
    $process=[Diagnostics.Process]::Start($info)
    try {
        $stdout=$process.StandardOutput.ReadToEndAsync();$stderr=$process.StandardError.ReadToEndAsync()
        $deadline=[DateTime]::UtcNow.AddSeconds($Timeout)
        while(-not $process.WaitForExit(50)) {
            Check-NoGui
            if([DateTime]::UtcNow -ge $deadline) {$process.Kill($true);throw "Timeout: $File $Arguments"}
        }
        Check-NoGui
        $outputText=$stdout.GetAwaiter().GetResult().Trim();$errorText=$stderr.GetAwaiter().GetResult().Trim()
        if ($process.ExitCode -ne 0) { throw "Exit $($process.ExitCode): $File $Arguments`n$errorText" }
        $outputText
    } finally {
        if(-not $process.HasExited) {$process.Kill($true);$process.WaitForExit(5000) | Out-Null}
        $process.Dispose()
    }
}
function Fixture([string]$Name,[string]$Text) {
    $path=Join-Path $fixtureRoot $Name;[IO.File]::WriteAllText($path,$Text,$utf8);$path
}
function Encode([string]$Name,[string[]]$Arguments) {
    $path=Join-Path $fixtureRoot $Name
    Run $ffmpeg (@('-hide_banner','-v','error','-nostdin','-y','-threads','2')+$Arguments+@('-threads','2',$path)) | Out-Null
    $path
}
function Plain-Path([string]$Path) {
    if ($Path.StartsWith('\\?\UNC\')) { '\\'+$Path.Substring(8) }
    elseif ($Path.StartsWith('\\?\')) { $Path.Substring(4) }
    else { $Path }
}
function Convert-File([string]$InputPath,[string]$Target,[string]$Directory) {
    [IO.Directory]::CreateDirectory($Directory) | Out-Null
    Plain-Path (Run $Executable @('convert',$InputPath,'--to',$Target,'--output-dir',$Directory,'--timeout','300'))
}
function Probe([string]$Path) { (Run $ffprobe @('-v','error','-show_streams','-show_format','-of','json',$Path)) | ConvertFrom-Json }
function Check-Raster([string]$Path,[int]$Width,[int]$Height,[string]$Scratch) {
    $metadata=Probe $Path;$stream=@($metadata.streams | Where-Object codec_type -eq 'video')[0]
    if ($stream.width -ne $Width -or $stream.height -ne $Height) { throw "Unexpected image dimensions: $($stream.width)x$($stream.height)" }
    $raw=Join-Path $Scratch 'independent-rgb.bin'
    Run $ffmpeg @('-v','error','-y','-i',$Path,'-frames:v','1','-pix_fmt','rgb24','-f','rawvideo',$raw) | Out-Null
    $bytes=[IO.File]::ReadAllBytes($raw)
    if ($bytes.Length -ne $Width*$Height*3) { throw 'Wrong decoded pixel count' }
    $red=0.0;$green=0.0;$blue=0.0
    for($index=0;$index -lt $bytes.Length;$index+=3) { $red+=$bytes[$index];$green+=$bytes[$index+1];$blue+=$bytes[$index+2] }
    $count=$Width*$Height
    if ($red/$count -lt 170 -or $green/$count -gt 90 -or $blue/$count -gt 110) { throw "Unexpected decoded pixels: $($red/$count),$($green/$count),$($blue/$count)" }
}
function Check-Zip([string]$Path,[string]$EntryName) {
    $archive=[IO.Compression.ZipFile]::OpenRead($Path)
    try { if ($null -eq $archive.GetEntry($EntryName)) { throw "Missing ZIP part $EntryName" } } finally {$archive.Dispose()}
}
function Write-RawZstd([string]$InputPath,[string]$OutputPath) {
    # Zstandard format: single-segment frame, four-byte size, one raw last block.
    # https://github.com/facebook/zstd/blob/dev/doc/zstd_compression_format.md
    $bytes=[IO.File]::ReadAllBytes($InputPath)
    if ($bytes.Length -gt 131072) {throw 'Raw Zstd fixture must fit in one block'}
    $stream=[IO.File]::Create($OutputPath);$writer=[IO.BinaryWriter]::new($stream)
    try {
        $writer.Write([byte[]]@(0x28,0xb5,0x2f,0xfd,0xa0));$writer.Write([uint32]$bytes.Length)
        $header=($bytes.Length -shl 3) -bor 1
        $writer.Write([byte[]]@(($header -band 255),(($header -shr 8) -band 255),(($header -shr 16) -band 255)))
        $writer.Write($bytes)
    } finally {$writer.Dispose();$stream.Dispose()}
}
function Check-Text([string]$Path,[string]$Target,[string]$Needle='Привет') {
    $reader=@{DOCX='docx';ODT='odt';RTF='rtf';MD='commonmark';HTML='html';EPUB='epub'}[$Target]
    $text=if($reader) { Run $pandoc @('--sandbox','--from',$reader,'--to','plain',$Path) } else {[IO.File]::ReadAllText($Path)}
    if ($text -notmatch [regex]::Escape($Needle)) { throw "Content missing from $Target`: $text" }
}

$baseline=Get-ChildItem -LiteralPath (Join-Path $projectRoot 'test-output') -Directory -Filter 'verification-*' |
    Where-Object { [IO.File]::Exists((Join-Path $_.FullName 'изображение.png')) } | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if ($Group -in @('images','media','office')) {
    if ($null -eq $baseline) { throw 'Run verify.ps1 first to create independent raster fixtures.' }
    foreach($extension in 'png','jpg','gif','bmp','tiff','tga','ppm') {
        $path=Join-Path $baseline.FullName ('изображение.'+$extension)
        if ([IO.File]::Exists($path)) {$fixtures[$extension]=$path}
    }
    $fixtures.ico=Join-Path $baseline.FullName 'значок.ico'
    $fixtures.webp=Encode 'изображение.webp' @('-i',$fixtures.png,'-frames:v','1','-c:v','libwebp','-lossless','1')
}
if ($Group -eq 'images') {
    # A 4x4 opaque red DXT1 block, independent of MediaConvertor's DDS reader.
    $stream=[IO.MemoryStream]::new();$writer=[IO.BinaryWriter]::new($stream)
    try {
        $writer.Write([Text.Encoding]::ASCII.GetBytes('DDS '));$writer.Write([uint32]124);$writer.Write([uint32]0x81007)
        $writer.Write([uint32]4);$writer.Write([uint32]4);$writer.Write([uint32]8);$writer.Write([uint32]0);$writer.Write([uint32]0)
        for($i=0;$i -lt 11;$i++) {$writer.Write([uint32]0)}
        $writer.Write([uint32]32);$writer.Write([uint32]4);$writer.Write([Text.Encoding]::ASCII.GetBytes('DXT1'))
        for($i=0;$i -lt 5;$i++) {$writer.Write([uint32]0)}
        $writer.Write([uint32]0x1000);for($i=0;$i -lt 4;$i++) {$writer.Write([uint32]0)}
        $writer.Write([uint16]0xf800);$writer.Write([uint16]0);$writer.Write([uint32]0)
        $fixtures.dds=Join-Path $fixtureRoot 'текстура.dds';[IO.File]::WriteAllBytes($fixtures.dds,$stream.ToArray())
    } finally {$writer.Dispose();$stream.Dispose()}
}
if ($Group -eq 'media') {
    $audio=@('-f','lavfi','-i','sine=frequency=440:sample_rate=44100:duration=0.4')
    $audioProfiles=@{
        mp3=@('-c:a','libmp3lame');wav=@('-c:a','pcm_s16le');flac=@('-c:a','flac');ogg=@('-c:a','libvorbis')
        aac=@('-c:a','aac','-f','adts');m4a=@('-c:a','aac');opus=@('-c:a','libopus');wma=@('-c:a','wmav2')
        aiff=@('-c:a','pcm_s16be');alac=@('-c:a','alac','-f','ipod');amr=@('-ar','8000','-ac','1','-c:a','libopencore_amrnb','-b:a','12.2k')
        ac3=@('-c:a','ac3');dts=@('-c:a','dca','-strict','-2');mka=@('-c:a','flac')
    }
    foreach($extension in $audioProfiles.Keys) {$fixtures[$extension]=Encode ('звук.'+$extension) ($audio+$audioProfiles[$extension])}
    $fixtures.ape=Join-Path $projectRoot 'test-output\external-fixtures\luckynight.ape'
    if (-not [IO.File]::Exists($fixtures.ape)) {throw 'APE reference fixture is missing.'}
    $video=@('-f','lavfi','-i','color=c=red:size=64x48:rate=25:duration=0.4','-f','lavfi','-i','sine=frequency=440:sample_rate=44100:duration=0.4','-shortest')
    $videoProfiles=@{
        mp4=@('-c:v','libx264','-c:a','aac');mkv=@('-c:v','libx264','-c:a','aac');avi=@('-c:v','mpeg4','-c:a','libmp3lame')
        mov=@('-c:v','libx264','-c:a','aac');webm=@('-c:v','libvpx-vp9','-deadline','realtime','-c:a','libopus')
        wmv=@('-c:v','wmv2','-c:a','wmav2');flv=@('-c:v','libx264','-c:a','aac');mpeg=@('-c:v','mpeg2video','-c:a','mp2','-f','mpeg')
        m4v=@('-c:v','libx264','-c:a','aac','-f','mp4');'3gp'=@('-c:v','libx264','-c:a','aac')
        ts=@('-c:v','libx264','-c:a','aac','-f','mpegts');mts=@('-c:v','libx264','-c:a','aac','-f','mpegts')
        vob=@('-c:v','mpeg2video','-c:a','mp2','-f','vob');rm=@('-c:v','rv10','-c:a','ac3','-f','rm')
        ogv=@('-c:v','libtheora','-c:a','libvorbis');asf=@('-c:v','wmv2','-c:a','wmav2');f4v=@('-c:v','libx264','-c:a','aac','-f','f4v')
    }
    foreach($extension in $videoProfiles.Keys) {$fixtures[$extension]=Encode ('видео.'+$extension) ($video+$videoProfiles[$extension])}
    $fixtures.gif=Encode 'анимация.gif' @('-f','lavfi','-i','color=c=red:size=64x48:rate=10:duration=0.4')
    $fixtures.apng=Encode 'анимация.apng' @('-f','lavfi','-i','color=c=red:size=64x48:rate=10:duration=0.4','-c:v','apng','-f','apng')
    $fixtures.avif=Encode 'изображение.avif' @('-i',$fixtures.png,'-frames:v','1','-c:v','libaom-av1','-still-picture','1','-cpu-used','6')
    $fixtures.jxl=Encode 'изображение.jxl' @('-i',$fixtures.png,'-frames:v','1','-c:v','libjxl')
}
if ($Group -in @('sheets','office')) {
    $officeFixtures=Join-Path $projectRoot 'test-output\v2-office-fixtures'
    if (-not [IO.File]::Exists((Join-Path $officeFixtures 'sample.docx'))) {throw 'Generate office fixtures with create-office-fixtures.py first.'}
    foreach($file in Get-ChildItem -LiteralPath $officeFixtures -File) {$fixtures[$file.Extension.TrimStart('.')]=$file.FullName}
    $fixtures.xlsb=Join-Path $projectRoot 'test-output\external-fixtures\float_values.xlsb'
    $fixtures.csv=Fixture 'таблица.csv' "name,value`nПривет,001`n"
    $fixtures.tsv=Fixture 'таблица.tsv' "name`tvalue`nПривет`t001`n"
    $fixtures.txt=Fixture 'текст.txt' "Привет MediaConvertor`nВторая строка 001"
    $fixtures.md=Fixture 'разметка.md' "# Привет MediaConvertor`n`nВторая строка 001"
    $fixtures.html=Fixture 'страница.html' '<!doctype html><html><head><meta charset="utf-8"><title>Test</title></head><body><h1>Привет MediaConvertor</h1><p>Вторая строка 001</p></body></html>'
    $fixtures.tex=Fixture 'документ.tex' '\documentclass{article}\begin{document}Привет MediaConvertor. Вторая строка 001\end{document}'
}
$archiveHashes=@{}
if ($Group -eq 'archives') {
    $tree=Join-Path $fixtureRoot 'tree';[IO.Directory]::CreateDirectory((Join-Path $tree 'папка')) | Out-Null
    [IO.File]::WriteAllText((Join-Path $tree 'папка\данные.txt'),"Привет 001`n",$utf8)
    [IO.File]::WriteAllBytes((Join-Path $tree 'bytes.bin'),[byte[]](0..255))
    [IO.Directory]::CreateDirectory((Join-Path $tree 'empty')) | Out-Null
    foreach($file in Get-ChildItem -LiteralPath $tree -File -Recurse) {$archiveHashes[[IO.Path]::GetRelativePath($tree,$file.FullName)]=(Get-FileHash -LiteralPath $file.FullName).Hash}
    $fixtures.zip=Join-Path $fixtureRoot 'файлы.zip';[IO.Compression.ZipFile]::CreateFromDirectory($tree,$fixtures.zip)
    foreach($extension in '7z','tar') {
        $fixtures[$extension]=Join-Path $fixtureRoot ('файлы.'+$extension)
        Run $sevenZip @('a',('-t'+$extension),$fixtures[$extension],(Join-Path $tree '*')) | Out-Null
    }
    $compressors=@{gz='gzip';bz2='bzip2';xz='xz'}
    $stream=Join-Path $fixtureRoot 'payload.bin';[IO.File]::WriteAllText($stream,"Standalone stream Привет 001`n",$utf8)
    $streamHash=(Get-FileHash -LiteralPath $stream).Hash
    foreach($extension in $compressors.Keys) {
        $fixtures[$extension]=Join-Path $fixtureRoot ('поток.'+$extension)
        Run $sevenZip @('a',('-t'+$compressors[$extension]),$fixtures[$extension],$stream) | Out-Null
        $fixtures['tar.'+$extension]=Join-Path $fixtureRoot ('файлы.tar.'+$extension)
        Run $sevenZip @('a',('-t'+$compressors[$extension]),$fixtures['tar.'+$extension],$fixtures.tar) | Out-Null
    }
    $fixtures.zst=Join-Path $fixtureRoot 'поток.zst';Write-RawZstd $stream $fixtures.zst
    $fixtures['tar.zst']=Join-Path $fixtureRoot 'файлы.tar.zst';Write-RawZstd $fixtures.tar $fixtures['tar.zst']
}
$labels=@{images='image (Rust)';media='FFmpeg / FFprobe';archives='Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz';sheets='calamine / rust_xlsxwriter';office='LibreOffice / Pandoc'}
$pairs=@(Run $Executable @('catalog') | ForEach-Object {$_ -split "`n"} | ForEach-Object {
    $columns=$_ -split "`t"
    if($columns[2] -eq 'implemented' -and $columns[3] -eq $labels[$Group]) {
        [pscustomobject]@{Source=$columns[0];Target=$columns[1]}
    }
})
$pairs=@(for($index=0;$index -lt $pairs.Count;$index++) {if($index % $ShardCount -eq $ShardIndex) {$pairs[$index]}})
if($PairFilter) {$pairs=@($pairs | Where-Object {($_.Source+'>'+ $_.Target) -match $PairFilter})}
foreach($pair in $pairs) {
    $source=($pair.Source -split '/')[1];$target=($pair.Target -split '/')[1]
    $directory=Join-Path $testRoot ($source+'-to-'+$target)
    $watch=[Diagnostics.Stopwatch]::StartNew()
    try {
        if (-not $fixtures.ContainsKey($source)) {throw "Missing fixture $source"}
        $inputPath=$fixtures[$source];$originalHash=(Get-FileHash -LiteralPath $inputPath).Hash
        $output=Convert-File $inputPath $target $directory
        if (-not [IO.File]::Exists($output) -or (Get-Item -LiteralPath $output).Length -eq 0) {throw 'Missing or empty output'}
        if ((Get-FileHash -LiteralPath $inputPath).Hash -ne $originalHash) {throw 'Input changed'}
        if ($Group -eq 'images') { $size=if($source -eq 'dds'){4}else{8};Check-Raster $output $size $size $directory }
        elseif ($Group -eq 'media') {
            $metadata=Probe $output
            if ($pair.Target.StartsWith('audio/')) {
                $audioStream=@($metadata.streams | Where-Object codec_type -eq 'audio')
                if ($audioStream.Count -ne 1 -or @($metadata.streams | Where-Object codec_type -eq 'video').Count -ne 0) {throw 'Wrong output streams'}
                if ($target -eq 'alac' -and ($audioStream[0].codec_name -ne 'alac' -or [IO.Path]::GetExtension($output) -ne '.m4a')) {throw 'Wrong ALAC codec/container'}
                Run $ffmpeg @('-v','error','-i',$output,'-f','null','-') | Out-Null
            } elseif ($pair.Target.StartsWith('video/')) {
                if (@($metadata.streams | Where-Object codec_type -eq 'video').Count -ne 1) {throw 'Video stream missing'}
                if ($pair.Source.StartsWith('video/') -and @($metadata.streams | Where-Object codec_type -eq 'audio').Count -ne 1) {throw 'Audio lost during video conversion'}
                Run $ffmpeg @('-v','error','-i',$output,'-f','null','-') | Out-Null
            } else {
                $width=if($pair.Source.StartsWith('video/') -or $source -in @('gif','apng')){64}else{8}
                $height=if($width -eq 64){48}else{8}
                Check-Raster $output $width $height $directory
            }
        } elseif ($Group -eq 'archives') {
            Run $sevenZip @('t',$output) | Out-Null
            $extracted=Join-Path $directory 'independent-extract';[IO.Directory]::CreateDirectory($extracted) | Out-Null
            Run $sevenZip @('x','-y',('-o'+$extracted),$output) | Out-Null
            if ($target.StartsWith('tar.')) {
                $inner=@(Get-ChildItem -LiteralPath $extracted -File)
                if ($inner.Count -ne 1) {throw 'Expected one TAR stream'}
                $next=Join-Path $directory 'independent-tar';[IO.Directory]::CreateDirectory($next) | Out-Null
                Run $sevenZip @('x','-y',('-o'+$next),$inner[0].FullName) | Out-Null;$extracted=$next
            }
            if ($source -in @('gz','bz2','xz','zst')) {
                $files=@(Get-ChildItem -LiteralPath $extracted -File -Recurse)
                if ($files.Count -ne 1 -or (Get-FileHash -LiteralPath $files[0].FullName).Hash -ne $streamHash) {throw 'Stream bytes changed'}
            } else {
                $files=@(Get-ChildItem -LiteralPath $extracted -File -Recurse)
                if($files.Count -ne $archiveHashes.Count) {throw 'Archive file count changed'}
                foreach($file in $files) {
                    $relative=[IO.Path]::GetRelativePath($extracted,$file.FullName)
                    if ((Get-FileHash -LiteralPath $file.FullName).Hash -ne $archiveHashes[$relative]) {throw "Archive content changed: $relative"}
                }
                if (-not [IO.Directory]::Exists((Join-Path $extracted 'empty'))) {throw 'Empty directory was lost'}
            }
        } elseif ($Group -eq 'sheets') {
            if($target -eq 'xlsx') {
                Check-Zip $output 'xl/worksheets/sheet1.xml'
                $archive=[IO.Compression.ZipFile]::OpenRead($output)
                try {
                    $reader=[IO.StreamReader]::new($archive.GetEntry('xl/sharedStrings.xml').Open())
                    try {$text=$reader.ReadToEnd()} finally {$reader.Dispose()}
                    if($text -notmatch 'Привет' -or $text -notmatch '001') {throw 'XLSX strings changed'}
                } finally {$archive.Dispose()}
            } elseif($source -eq 'xlsb') {
                if ((Get-Item -LiteralPath $output).Length -lt 4) {throw 'Empty XLSB values'}
            } else {Check-Text $output $target 'Привет';Check-Text $output $target '001'}
        } elseif ($target -eq 'pdf') {
            $preview=Join-Path $directory 'independent-pdf.png'
            $pages=Run 'powershell.exe' @('-NoProfile','-ExecutionPolicy','Bypass','-File',(Join-Path $PSScriptRoot 'check-pdf.ps1'),'-Path',$output,'-Preview',$preview)
            if([int]$pages -lt 1) {throw 'PDF did not open in Windows PDF renderer'}
        } elseif($target -in @('xls','xlsx','ods')) {
            if($target -eq 'xlsx'){Check-Zip $output 'xl/workbook.xml'}
            if($target -eq 'ods'){Check-Zip $output 'content.xml'}
            $csv=Convert-File $output 'csv' (Join-Path $directory 'independent-values')
            Check-Text $csv 'csv' 'Привет';Check-Text $csv 'csv' '001'
        } elseif($target -in @('ppt','pptx','odp')) {
            if($target -eq 'pptx'){Check-Zip $output 'ppt/slides/slide1.xml'}
            if($target -eq 'odp'){Check-Zip $output 'content.xml'}
            $pdf=Convert-File $output 'pdf' (Join-Path $directory 'reopened')
            Run 'powershell.exe' @('-NoProfile','-ExecutionPolicy','Bypass','-File',(Join-Path $PSScriptRoot 'check-pdf.ps1'),'-Path',$pdf,'-Preview',(Join-Path $directory 'independent-slide.png')) | Out-Null
        } elseif($target -eq 'doc') {
            $docx=Convert-File $output 'docx' (Join-Path $directory 'reopened');Check-Text $docx 'DOCX'
        } else {Check-Text $output $target.ToUpperInvariant()}
        $results.Add([pscustomobject]@{Source=$pair.Source;Target=$pair.Target;Passed=$true;Seconds=[math]::Round($watch.Elapsed.TotalSeconds,2);Output=$output})
    } catch {
        $results.Add([pscustomobject]@{Source=$pair.Source;Target=$pair.Target;Passed=$false;Seconds=[math]::Round($watch.Elapsed.TotalSeconds,2);Error=$_.Exception.Message})
        Write-Output "FAIL $source -> $target`: $($_.Exception.Message)"
    }
    $results | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $testRoot 'results.json') -Encoding utf8
    if ($results.Count % 20 -eq 0) { Write-Output "$Group`: $($results.Count)/$($pairs.Count) checked" }
}
$failed=@($results | Where-Object {-not $_.Passed})
Write-Output "$Group`: $($results.Count-$failed.Count)/$($results.Count) passed. Report: $testRoot"
if ($failed.Count) {exit 1}

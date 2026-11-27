param([string]$Configuration = 'debug')
$ErrorActionPreference = 'Stop'
$projectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$cliPath = Join-Path $projectRoot "target\x86_64-pc-windows-msvc\$Configuration\mc-console.exe"
$testRoot = Join-Path $projectRoot ('test-output\verification-' + [Guid]::NewGuid().ToString('N'))
[IO.Directory]::CreateDirectory($testRoot) | Out-Null
$utf8 = [Text.UTF8Encoding]::new($false)
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms

function Invoke-Converter([string[]]$Arguments, [bool]$Success = $true) {
    $info = [Diagnostics.ProcessStartInfo]::new($cliPath)
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $info.StandardOutputEncoding = $utf8
    $info.StandardErrorEncoding = $utf8
    foreach ($argument in $Arguments) { $info.ArgumentList.Add($argument) }
    $process = [Diagnostics.Process]::Start($info)
    try {
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        if (-not $process.WaitForExit(20000)) { $process.Kill($true); throw "Timed out: $Arguments" }
        $outputText = $stdout.GetAwaiter().GetResult().Trim()
        $errorText = $stderr.GetAwaiter().GetResult().Trim()
        if (($process.ExitCode -eq 0) -ne $Success) { throw "Unexpected exit $($process.ExitCode): $Arguments : $errorText" }
        [pscustomobject]@{ Output = $outputText; Error = $errorText; ExitCode = $process.ExitCode }
    } finally { $process.Dispose() }
}

function Write-Fixture([string]$Name, [string]$Text) {
    $path = Join-Path $testRoot $Name
    [IO.File]::WriteAllText($path, $Text, $utf8)
    $path
}

function Get-MeanColor([Drawing.Bitmap]$Image) {
    $red = 0; $green = 0; $blue = 0
    for ($y = 0; $y -lt $Image.Height; $y++) { for ($x = 0; $x -lt $Image.Width; $x++) {
        $pixel = $Image.GetPixel($x,$y); $red += $pixel.R; $green += $pixel.G; $blue += $pixel.B
    } }
    $count = $Image.Width * $Image.Height
    [pscustomobject]@{ R = $red / $count; G = $green / $count; B = $blue / $count }
}

$fixtures = @{}
$fixtures.CSV = Write-Fixture 'данные с пробелами.csv' "name,value`r`nПривет,001`r`n"
$fixtures.TSV = Write-Fixture 'данные.tsv' "name`tvalue`r`nПривет`t001`r`n"
$fixtures.JSON = Write-Fixture 'данные.json' '[{"name":"Привет","value":"001"}]'
$fixtures.JSONL = Write-Fixture 'данные.jsonl' '{"name":"Привет","value":"001"}'
$fixtures.INI = Write-Fixture 'данные.ini' "name=Привет`nvalue=001"
$fixtures.XML = Write-Fixture 'данные.xml' '<mc-data version="1"><array><object><member><key>name</key><string>Привет</string></member><member><key>value</key><string>001</string></member></object></array></mc-data>'
$fixtures.SRT = Write-Fixture 'субтитры.srt' "1`n00:00:01,250 --> 00:00:03,500`nПривет`n`n"
$fixtures.VTT = Write-Fixture 'субтитры.vtt' "WEBVTT`n`n00:00:01.250 --> 00:00:03.500`nПривет`n`n"
$fixtures.LRC = Write-Fixture 'субтитры.lrc' '[00:01.25]Привет'
$fixtures.TXT = Write-Fixture 'текст.txt' "Привет 🚀 <script> & {текст}`n"

$bitmap = [Drawing.Bitmap]::new(8, 8, [Drawing.Imaging.PixelFormat]::Format32bppArgb)
try {
    for ($y = 0; $y -lt 8; $y++) { for ($x = 0; $x -lt 8; $x++) { $bitmap.SetPixel($x, $y, [Drawing.Color]::FromArgb(255,200,40,80)) } }
    foreach ($item in @(@('PNG','Png'),@('JPG','Jpeg'),@('GIF','Gif'),@('BMP','Bmp'),@('TIFF','Tiff'))) {
        $path = Join-Path $testRoot ('изображение.' + $item[0].ToLowerInvariant())
        $bitmap.Save($path, [Drawing.Imaging.ImageFormat]::($item[1]))
        $fixtures[$item[0]] = $path
    }
} finally { $bitmap.Dispose() }
$png = [IO.File]::ReadAllBytes($fixtures.PNG)
$iconStream = [IO.MemoryStream]::new()
$iconWriter = [IO.BinaryWriter]::new($iconStream)
try {
    $iconWriter.Write([byte[]]@(0,0,1,0,1,0,8,8,0,0,1,0,32,0))
    $iconWriter.Write([uint32]$png.Length); $iconWriter.Write([uint32]22); $iconWriter.Write($png)
    $fixtures.ICO = Join-Path $testRoot 'значок.ico'
    [IO.File]::WriteAllBytes($fixtures.ICO, $iconStream.ToArray())
} finally { $iconWriter.Dispose(); $iconStream.Dispose() }
$tga = [Collections.Generic.List[byte]]::new()
$tga.AddRange([byte[]]@(0,0,2,0,0,0,0,0,0,0,0,0,8,0,8,0,32,40))
for ($pixel = 0; $pixel -lt 64; $pixel++) { $tga.AddRange([byte[]]@(80,40,200,255)) }
$fixtures.TGA = Join-Path $testRoot 'изображение.tga'
[IO.File]::WriteAllBytes($fixtures.TGA, $tga.ToArray())
$fixtures.PPM = Join-Path $testRoot 'изображение.ppm'
$ppm = [Collections.Generic.List[byte]]::new()
$ppm.AddRange([Text.Encoding]::ASCII.GetBytes("P6`n# independent fixture`n8 8`n255`n"))
for ($pixel = 0; $pixel -lt 64; $pixel++) { $ppm.AddRange([byte[]]@(200,40,80)) }
[IO.File]::WriteAllBytes($fixtures.PPM,$ppm.ToArray())
$fixtures.WAV = Join-Path $testRoot 'звук.wav'
$fixtures.AIFF = Join-Path $testRoot 'звук.aiff'
[IO.File]::WriteAllBytes($fixtures.WAV,[Convert]::FromHexString('524946462A00000057415645666D7420100000000100010044AC00008858010002001000646174610600000034120080FF7F'))
[IO.File]::WriteAllBytes($fixtures.AIFF,[Convert]::FromHexString('464F524D0000003441494646434F4D4D000000120001000000030010400EAC4400000000000053534E440000000E0000000000000000123480007FFF'))

$originalHashes = @{}
foreach ($path in $fixtures.Values) { $originalHashes[$path] = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash }
$catalog = (Invoke-Converter @('catalog')).Output -split "`r?`n"
$implemented = @($catalog | ForEach-Object { $cells = $_ -split "`t"; if ($cells[2] -eq 'implemented' -and ($cells[3] -like 'Rust std:*' -or $cells[3] -like 'Windows Imaging*')) { ,$cells } })
$checked = [Collections.Generic.List[string]]::new()
foreach ($spec in $implemented) {
    $source = ($spec[0] -split '/')[1].ToUpperInvariant()
    $target = ($spec[1] -split '/')[1].ToUpperInvariant()
    if (-not $fixtures.ContainsKey($source)) { throw "Missing fixture: $source" }
    $result = Invoke-Converter @('convert', $fixtures[$source], '--to', $target)
    $outputPath = $result.Output -replace '^\\\\\?\\', ''
    if (-not [IO.File]::Exists($outputPath)) { throw "No output: $source -> $target" }
    if ($spec[0].StartsWith('image/')) {
        $expectedColor = [Drawing.Color]::FromArgb(255,200,40,80)
        if ($source -notin @('TGA','PPM')) {
            if ($source -eq 'ICO') {
                $referenceIcon = [Drawing.Icon]::new($fixtures[$source])
                try { $referenceBitmap = $referenceIcon.ToBitmap() } finally { $referenceIcon.Dispose() }
            } else { $referenceBitmap = [Drawing.Bitmap]::new($fixtures[$source]) }
            try { $expectedColor = Get-MeanColor $referenceBitmap } finally { $referenceBitmap.Dispose() }
        }
        if ($target -eq 'TGA') {
            $bytes = [IO.File]::ReadAllBytes($outputPath)
            if ($bytes[2] -ne 2 -or $bytes[12] -ne 8 -or $bytes[14] -ne 8 -or $bytes.Length -ne 274) { throw "Bad TGA: $outputPath" }
        } elseif ($target -eq 'ICO') {
            $icon = [Drawing.Icon]::new($outputPath)
            try { if ($icon.Width -ne 8 -or $icon.Height -ne 8) { throw 'Bad ICO dimensions' } } finally { $icon.Dispose() }
        } else {
            $decoded = [Drawing.Bitmap]::new($outputPath)
            try {
                if ($decoded.Width -ne 8 -or $decoded.Height -ne 8) { throw "Bad image dimensions: $outputPath" }
                $color = Get-MeanColor $decoded
                if ([Math]::Abs($color.R - $expectedColor.R) -gt 15 -or [Math]::Abs($color.G - $expectedColor.G) -gt 15 -or [Math]::Abs($color.B - $expectedColor.B) -gt 15) { throw "Bad image color: $source -> $target ($color vs $expectedColor)" }
            } finally { $decoded.Dispose() }
        }
    } elseif ($spec[0].StartsWith('audio/')) {
        $expected = [Convert]::ToHexString([IO.File]::ReadAllBytes($fixtures[$target]))
        $actual = [Convert]::ToHexString([IO.File]::ReadAllBytes($outputPath))
        if ($actual -cne $expected) { throw "PCM samples or headers changed: $source -> $target" }
    } else {
        $text = [IO.File]::ReadAllText($outputPath, $utf8)
        switch ($target) {
            'JSON' { $record = $text | ConvertFrom-Json; if ($source -ne 'INI') { $record = @($record)[0] }; if ($record.name -ne 'Привет' -or $record.value -cne '001') { throw 'Bad JSON data' } }
            'JSONL' { $record = $text.Trim() | ConvertFrom-Json; if ($record.value -cne '001') { throw 'Bad JSONL' } }
            'CSV' { $record = $text | ConvertFrom-Csv; if ($record.name -ne 'Привет' -or $record.value -cne '001') { throw 'Bad CSV' } }
            'TSV' { $record = $text | ConvertFrom-Csv -Delimiter "`t"; if ($record.value -cne '001') { throw 'Bad TSV' } }
            'XML' { $document = [xml]$text; if ($document.DocumentElement.LocalName -ne 'mc-data' -or $document.DocumentElement.InnerText -notmatch 'Привет') { throw 'Bad XML' } }
            'HTML' { if ($text -notmatch '<!doctype html>' -or $text -notmatch 'Привет' -or $text -match '<script>') { throw 'Bad HTML' } }
            'RTF' { $rtf = [Windows.Forms.RichTextBox]::new(); try { $rtf.Rtf = $text; if ($rtf.Text.Trim() -cne ([IO.File]::ReadAllText($fixtures.TXT).Trim())) { throw 'Bad RTF Unicode/text' } } finally { $rtf.Dispose() } }
            'SRT' { if ($text -notmatch '00:00:01,250 --> ' -or $text -notmatch 'Привет') { throw 'Bad SRT' } }
            'VTT' { if (-not $text.StartsWith("WEBVTT`n`n") -or $text -notmatch '00:00:01.250 --> ') { throw 'Bad VTT' } }
            'TXT' { if ($text.Trim() -cne 'Привет') { throw 'Bad subtitle text export' } }
            default { throw "No independent validator: $target" }
        }
    }
    $checked.Add("$source -> $target")
}

foreach ($pair in $implemented) {
    $source = ($pair[0] -split '/')[1].ToUpperInvariant()
    $target = ($pair[1] -split '/')[1]
    $wrongSignature = [IO.File]::ReadAllBytes($fixtures[$(if ($source -eq 'PNG') { 'JPG' } else { 'PNG' })])
    foreach ($bytes in @([byte[]]@(), [byte[]]@(0,255,1,2), $wrongSignature)) {
        $bad = Join-Path $testRoot ('bad-' + [Guid]::NewGuid().ToString('N') + '.' + $source.ToLowerInvariant())
        [IO.File]::WriteAllBytes($bad,$bytes)
        Invoke-Converter @('convert',$bad,'--to',$target) $false | Out-Null
        if (@(Get-ChildItem -LiteralPath $testRoot -Filter (([IO.Path]::GetFileNameWithoutExtension($bad)) + '.converted*')).Count -ne 0) { throw 'Partial output on bad input' }
    }
}
$wrongSignature = Join-Path $testRoot 'wrong-signature.jpg'
[IO.File]::WriteAllBytes($wrongSignature,[IO.File]::ReadAllBytes($fixtures.PNG))
Invoke-Converter @('convert',$wrongSignature,'--to','png') $false | Out-Null
$planned = Write-Fixture 'not-a-midi.mid' 'not a midi'
$unavailable = Invoke-Converter @('convert',$planned,'--to','wav') $false
if ($unavailable.Error -notmatch 'DOWNLOADS.md') { throw 'Missing backend message' }
$before = @(Get-ChildItem -LiteralPath $testRoot -File -Filter '*.converted*').Count
Invoke-Converter @('convert',$fixtures.CSV,'--to','json','--frame','0') $false | Out-Null
if (@(Get-ChildItem -LiteralPath $testRoot -File -Filter '*.converted*').Count -ne $before) { throw 'Invalid options created output' }

# Independent pixel checks for alpha preservation and explicit flattening.
$alphaPath = Join-Path $testRoot 'прозрачность.png'
$alpha = [Drawing.Bitmap]::new(8,8,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
try {
    for ($y=0;$y -lt 8;$y++) { for ($x=0;$x -lt 8;$x++) { $alpha.SetPixel($x,$y,[Drawing.Color]::FromArgb(128,0,128,255)) } }
    $alpha.Save($alphaPath,[Drawing.Imaging.ImageFormat]::Png)
} finally { $alpha.Dispose() }
$preserved = (Invoke-Converter @('convert',$alphaPath,'--to','tiff')).Output -replace '^\\\\\?\\',''
$decoded = [Drawing.Bitmap]::new($preserved)
try { if ($decoded.GetPixel(4,4).A -ne 128) { throw 'PNG -> TIFF lost alpha' } } finally { $decoded.Dispose() }
foreach ($target in @('bmp','jpg','gif')) {
    $flattened = (Invoke-Converter @('convert',$alphaPath,'--to',$target,'--background','336699','--quality','100')).Output -replace '^\\\\\?\\',''
    $decoded = [Drawing.Bitmap]::new($flattened)
    try {
        $color = Get-MeanColor $decoded
        if ([Math]::Abs($color.R-25) -gt 10 -or [Math]::Abs($color.G-115) -gt 10 -or [Math]::Abs($color.B-204) -gt 10 -or $decoded.GetPixel(4,4).A -ne 255) { throw "Incorrect alpha background: $target ($color)" }
    } finally { $decoded.Dispose() }
}

# A real multi-page TIFF written by GDI+, not by the converter under test.
$pagesPath = Join-Path $testRoot 'страницы.tiff'
$firstPage = [Drawing.Bitmap]::new(8,8); $secondPage = [Drawing.Bitmap]::new(8,8)
$parameters = [Drawing.Imaging.EncoderParameters]::new(1)
try {
    $graphics = [Drawing.Graphics]::FromImage($firstPage); $graphics.Clear([Drawing.Color]::Red); $graphics.Dispose()
    $graphics = [Drawing.Graphics]::FromImage($secondPage); $graphics.Clear([Drawing.Color]::Blue); $graphics.Dispose()
    $codec = [Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() | Where-Object MimeType -eq 'image/tiff' | Select-Object -First 1
    $parameters.Param[0] = [Drawing.Imaging.EncoderParameter]::new([Drawing.Imaging.Encoder]::SaveFlag,[long][Drawing.Imaging.EncoderValue]::MultiFrame)
    $firstPage.Save($pagesPath,$codec,$parameters)
    $parameters.Param[0].Dispose(); $parameters.Param[0] = [Drawing.Imaging.EncoderParameter]::new([Drawing.Imaging.Encoder]::SaveFlag,[long][Drawing.Imaging.EncoderValue]::FrameDimensionPage)
    $firstPage.SaveAdd($secondPage,$parameters)
    $parameters.Param[0].Dispose(); $parameters.Param[0] = [Drawing.Imaging.EncoderParameter]::new([Drawing.Imaging.Encoder]::SaveFlag,[long][Drawing.Imaging.EncoderValue]::Flush)
    $firstPage.SaveAdd($parameters)
} finally { $parameters.Dispose(); $firstPage.Dispose(); $secondPage.Dispose() }
$pageResult = (Invoke-Converter @('convert',$pagesPath,'--to','png','--frame','2')).Output -replace '^\\\\\?\\',''
$decoded = [Drawing.Bitmap]::new($pageResult)
try { if ($decoded.GetPixel(0,0).B -ne 255 -or $decoded.GetPixel(0,0).R -ne 0) { throw 'Wrong TIFF page' } } finally { $decoded.Dispose() }
Invoke-Converter @('convert',$pagesPath,'--to','png','--frame','3') $false | Out-Null

# Four frames with subrectangles, disposal-to-background and restore-previous.
$animationPath = Join-Path $testRoot 'анимация.gif'
$gifHex = '47494638396102000100800000FF00000000FF21FF0B4E45545343415045322E300301000000' +
    '21F904040A0000002C0000000002000100000202045100' +
    '21F904080A0000002C01000000010001000002024C0100' +
    '21F9040C0A0000002C00000000010001000002024C0100' +
    '21F904040A0000002C01000000010001000002024C01003B'
[IO.File]::WriteAllBytes($animationPath,[Convert]::FromHexString($gifHex))
$referenceAnimation = [Drawing.Bitmap]::new($animationPath)
try {
    if ($referenceAnimation.GetFrameCount([Drawing.Imaging.FrameDimension]::Time) -ne 4) { throw 'Invalid independent GIF fixture' }
    foreach ($frame in @(2,3,4)) {
        $frameResult = (Invoke-Converter @('convert',$animationPath,'--to','png','--frame',"$frame")).Output -replace '^\\\\\?\\',''
        $decoded = [Drawing.Bitmap]::new($frameResult)
        try {
            if ($decoded.Width -ne 2 -or $decoded.Height -ne 1) { throw 'GIF subrectangle was exported without composition' }
            $left = $decoded.GetPixel(0,0); $right = $decoded.GetPixel(1,0)
            if ($frame -eq 3) { if ($left.B -ne 255 -or $right.R -ne 255) { throw 'GIF restore-to-background failed' } }
            else { if ($left.R -ne 255 -or $right.B -ne 255) { throw 'GIF composition/restore-previous failed' } }
        } finally { $decoded.Dispose() }
    }
} finally { $referenceAnimation.Dispose() }
Invoke-Converter @('convert',$animationPath,'--to','png','--frame','5') $false | Out-Null
$transparentGif = Join-Path $testRoot 'прозрачный кадр.gif'
[IO.File]::WriteAllBytes($transparentGif,[Convert]::FromHexString('47494638396102000100800000FF00000000FF21F904050A0000002C01000000010001000002024C01003B'))
$transparentResult = (Invoke-Converter @('convert',$transparentGif,'--to','png')).Output -replace '^\\\\\?\\',''
$decoded = [Drawing.Bitmap]::new($transparentResult)
try { if ($decoded.Width -ne 2 -or $decoded.GetPixel(0,0).A -ne 0 -or $decoded.GetPixel(1,0).B -ne 255) { throw 'GIF transparency/canvas failed' } } finally { $decoded.Dispose() }

# Output names are reserved without replacing an earlier result.
$previous = Get-ChildItem -LiteralPath $testRoot -Filter 'данные с пробелами.converted.json' | Select-Object -First 1
$previousHash = (Get-FileHash -LiteralPath $previous.FullName -Algorithm SHA256).Hash
$collisionResult = (Invoke-Converter @('convert',$fixtures.CSV,'--to','json')).Output -replace '^\\\\\?\\',''
if ($collisionResult -ceq $previous.FullName -or (Get-FileHash -LiteralPath $previous.FullName -Algorithm SHA256).Hash -cne $previousHash) { throw 'An existing result was replaced' }
$nestedDirectory = $testRoot
for ($level=0;$level -lt 4;$level++) { $nestedDirectory = Join-Path $nestedDirectory (('Длинная папка ' * 4).Trim() + $level) }
[IO.Directory]::CreateDirectory($nestedDirectory) | Out-Null
$longResult = (Invoke-Converter @('convert',$fixtures.CSV,'--to','json','--output-dir',$nestedDirectory)).Output
if (-not [IO.File]::Exists($longResult)) { throw 'Long output path failed' }
$oversized = Join-Path $testRoot 'слишком большой.csv'
$stream = [IO.File]::Create($oversized)
try { $stream.SetLength(128*1024*1024+1) } finally { $stream.Dispose() }
Invoke-Converter @('convert',$oversized,'--to','json') $false | Out-Null
[IO.File]::Delete($oversized)
$stream = [IO.File]::Create($oversized)
try { $stream.SetLength(16*1024*1024+1) } finally { $stream.Dispose() }
Invoke-Converter @('convert',$oversized,'--to','json') $false | Out-Null
[IO.File]::Delete($oversized)
foreach ($path in $originalHashes.Keys) { if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -cne $originalHashes[$path]) { throw "Original modified: $path" } }
if (@(Get-ChildItem -LiteralPath $testRoot -Force -Directory -Filter '.mediaconvertor-*').Count -ne 0) { throw 'Leaked scratch directories' }
$summary = [ordered]@{ ImplementedPairs = $checked.Count; ValidatedPairs = $checked.ToArray(); NegativeCases = $checked.Count*3; OriginalHashesPreserved = $true; InvalidInputsRejected = $true; AlphaAndBackground = $true; TiffPages = $true; GifCompositionAndDisposal = $true; OutputCollisions = $true; LongPaths = $true; InputLimit = $true; ScratchCleaned = $true; FixtureDirectory = $testRoot }
$summary | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $testRoot 'verification.json') -Encoding utf8
Write-Output "Verified $($checked.Count) conversion pairs with independent Windows/.NET decoders and validators."
Write-Output "Report: $(Join-Path $testRoot 'verification.json')"

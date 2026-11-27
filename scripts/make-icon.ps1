$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$root=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$assets=Join-Path $root 'assets'
$svg=[xml][IO.File]::ReadAllText((Join-Path $assets 'mediaconvertor.svg'))
$rect=$svg.SelectSingleNode('//*[local-name()="rect"]')
$stops=$svg.SelectNodes('//*[local-name()="stop"]')
$frames=[Collections.Generic.List[byte[]]]::new()
$sizes=@(16,20,24,32,40,48,64,128,256)
foreach($size in $sizes) {
    $scale=4
    $large=[Drawing.Bitmap]::new($size*$scale,$size*$scale,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $image=[Drawing.Bitmap]::new($size,$size,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
    try {
        $graphics=[Drawing.Graphics]::FromImage($large)
        try {
            $graphics.Clear([Drawing.Color]::Transparent)
            $graphics.SmoothingMode=[Drawing.Drawing2D.SmoothingMode]::AntiAlias
            $graphics.ScaleTransform($size*$scale/256.0,$size*$scale/256.0)
            $x=[single]$rect.x;$y=[single]$rect.y;$w=[single]$rect.width;$h=[single]$rect.height;$diameter=2*[single]$rect.rx
            $shape=[Drawing.Drawing2D.GraphicsPath]::new()
            $gradient=[Drawing.Drawing2D.LinearGradientBrush]::new([Drawing.PointF]::new($x,$y),[Drawing.PointF]::new($x+$w,$y+$h),[Drawing.ColorTranslator]::FromHtml($stops[0].GetAttribute('stop-color')),[Drawing.ColorTranslator]::FromHtml($stops[1].GetAttribute('stop-color')))
            try {
                $shape.AddArc($x,$y,$diameter,$diameter,180,90)
                $shape.AddArc($x+$w-$diameter,$y,$diameter,$diameter,270,90)
                $shape.AddArc($x+$w-$diameter,$y+$h-$diameter,$diameter,$diameter,0,90)
                $shape.AddArc($x,$y+$h-$diameter,$diameter,$diameter,90,90)
                $shape.CloseFigure();$graphics.FillPath($gradient,$shape)
            } finally {$gradient.Dispose();$shape.Dispose()}
            foreach($polygon in $svg.SelectNodes('//*[local-name()="polygon"]')) {
                $points=[Drawing.PointF[]]@($polygon.points.Split(' ',[StringSplitOptions]::RemoveEmptyEntries) | ForEach-Object {$xy=$_ -split ',';[Drawing.PointF]::new([single]$xy[0],[single]$xy[1])})
                $graphics.FillPolygon([Drawing.Brushes]::White,$points)
            }
        } finally {$graphics.Dispose()}
        $graphics=[Drawing.Graphics]::FromImage($image)
        try {
            $graphics.CompositingMode=[Drawing.Drawing2D.CompositingMode]::SourceCopy
            $graphics.InterpolationMode=[Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $graphics.PixelOffsetMode=[Drawing.Drawing2D.PixelOffsetMode]::HighQuality
            $graphics.DrawImage($large,[Drawing.Rectangle]::new(0,0,$size,$size))
        } finally {$graphics.Dispose()}
        $memory=[IO.MemoryStream]::new()
        try {$image.Save($memory,[Drawing.Imaging.ImageFormat]::Png);$frames.Add($memory.ToArray())}finally{$memory.Dispose()}
        if($size -eq 256) {$image.Save((Join-Path $assets 'mediaconvertor-preview.png'),[Drawing.Imaging.ImageFormat]::Png)}
    } finally {$image.Dispose();$large.Dispose()}
}
$stream=[IO.File]::Create((Join-Path $assets 'mediaconvertor.ico'))
$writer=[IO.BinaryWriter]::new($stream)
try {
    $writer.Write([uint16]0);$writer.Write([uint16]1);$writer.Write([uint16]$sizes.Count)
    $offset=6+16*$sizes.Count
    for($index=0;$index -lt $sizes.Count;$index++) {
        $dimension=if($sizes[$index] -eq 256){0}else{$sizes[$index]}
        $writer.Write([byte]$dimension);$writer.Write([byte]$dimension);$writer.Write([byte]0);$writer.Write([byte]0)
        $writer.Write([uint16]1);$writer.Write([uint16]32);$writer.Write([uint32]$frames[$index].Length);$writer.Write([uint32]$offset)
        $offset+=$frames[$index].Length
    }
    foreach($frame in $frames) {$writer.Write($frame)}
} finally {$writer.Dispose();$stream.Dispose()}
Write-Output 'Created the multi-resolution ICO and transparent preview from the SVG source.'

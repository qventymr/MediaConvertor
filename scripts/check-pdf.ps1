param([Parameter(Mandatory=$true)][string]$Path,[Parameter(Mandatory=$true)][string]$Preview)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
[Windows.Storage.StorageFile,Windows.Storage,ContentType=WindowsRuntime] | Out-Null
[Windows.Data.Pdf.PdfDocument,Windows.Data.Pdf,ContentType=WindowsRuntime] | Out-Null
[Windows.Data.Pdf.PdfPageRenderOptions,Windows.Data.Pdf,ContentType=WindowsRuntime] | Out-Null
[Windows.Storage.Streams.InMemoryRandomAccessStream,Windows.Storage.Streams,ContentType=WindowsRuntime] | Out-Null
[Windows.Storage.Streams.DataReader,Windows.Storage.Streams,ContentType=WindowsRuntime] | Out-Null
function Await($Operation,[Type]$Type) {
    $method=[System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.IsGenericMethodDefinition -and $_.GetGenericArguments().Count -eq 1 -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' } | Select-Object -First 1
    $task=$method.MakeGenericMethod($Type).Invoke($null,@($Operation))
    if (-not $task.Wait(30000)) { throw 'Windows PDF operation timed out' }
    $task.Result
}
function Await-Action($Operation) {
    $method=[System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and -not $_.IsGenericMethod -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncAction' } | Select-Object -First 1
    $task=$method.Invoke($null,@($Operation))
    if (-not $task.Wait(30000)) { throw 'Windows PDF rendering timed out' }
}
$file=Await ([Windows.Storage.StorageFile]::GetFileFromPathAsync($Path)) ([Windows.Storage.StorageFile])
$document=Await ([Windows.Data.Pdf.PdfDocument]::LoadFromFileAsync($file)) ([Windows.Data.Pdf.PdfDocument])
if ($document.PageCount -lt 1) { throw 'PDF has no pages' }
$page=$document.GetPage(0)
$stream=[Windows.Storage.Streams.InMemoryRandomAccessStream]::new()
try {
    $options=[Windows.Data.Pdf.PdfPageRenderOptions]::new();$options.DestinationWidth=500
    Await-Action ($page.RenderToStreamAsync($stream,$options))
    $reader=[Windows.Storage.Streams.DataReader]::new($stream.GetInputStreamAt(0))
    try {
        $size=Await ($reader.LoadAsync([uint32]$stream.Size)) ([uint32])
        $bytes=New-Object byte[] $size;$reader.ReadBytes($bytes)
        [IO.File]::WriteAllBytes($Preview,$bytes)
    } finally { $reader.Dispose() }
} finally { $stream.Dispose();$page.Dispose() }
Write-Output $document.PageCount

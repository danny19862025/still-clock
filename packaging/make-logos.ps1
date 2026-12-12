# Makes the MSIX / Microsoft Store logo images in packaging/Images from the app icon (src/Still.App/still.ico).
# The icon's hand-tuned 16-48 px frames are used as-is for the small taskbar sizes; everything else is a
# high-quality downscale of its 256 px frame. Re-run this after changing the icon.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path $PSScriptRoot -Parent
$ico = Join-Path $root 'src/Still.App/still.ico'
$out = Join-Path $PSScriptRoot 'Images'
New-Item -ItemType Directory -Force $out | Out-Null

# Read every frame of the .ico (they are stored as PNGs).
$bytes = [IO.File]::ReadAllBytes($ico)
$frames = @{}
for ($i = 0; $i -lt [BitConverter]::ToUInt16($bytes, 4); $i++) {
    $entry = 6 + 16 * $i
    $width = if ($bytes[$entry] -eq 0) { 256 } else { $bytes[$entry] }
    $length = [BitConverter]::ToUInt32($bytes, $entry + 8); $offset = [BitConverter]::ToUInt32($bytes, $entry + 12)
    $frames[[int]$width] = [System.Drawing.Image]::FromStream([IO.MemoryStream]::new($bytes, $offset, $length))
}
$source = $frames[256]

function Save-Logo([string]$name, [int]$width, [int]$height, [int]$iconSize = 0) {
    if ($iconSize -eq 0) { $iconSize = [Math]::Min($width, $height) }
    $bitmap = New-Object System.Drawing.Bitmap $width, $height
    $g = [System.Drawing.Graphics]::FromImage($bitmap)
    $g.Clear([System.Drawing.Color]::Transparent)
    $g.InterpolationMode = 'HighQualityBicubic'; $g.SmoothingMode = 'HighQuality'; $g.PixelOffsetMode = 'HighQuality'; $g.CompositingQuality = 'HighQuality'
    $image = if ($frames.ContainsKey($iconSize)) { $frames[$iconSize] } else { $source }
    $g.DrawImage($image, [int](($width - $iconSize) / 2), [int](($height - $iconSize) / 2), $iconSize, $iconSize)
    $g.Dispose()
    $bitmap.Save((Join-Path $out $name), [System.Drawing.Imaging.ImageFormat]::Png); $bitmap.Dispose()
    "{0,-52} {1}x{2}" -f $name, $width, $height
}

# Store listing / package logo.
Save-Logo 'StoreLogo.scale-100.png' 50 50
Save-Logo 'StoreLogo.scale-200.png' 100 100
Save-Logo 'StoreLogo.scale-400.png' 200 200
# Start menu, taskbar and Settings icon.
Save-Logo 'Square44x44Logo.scale-100.png' 44 44
Save-Logo 'Square44x44Logo.scale-200.png' 88 88
Save-Logo 'Square44x44Logo.scale-400.png' 176 176
foreach ($size in 16, 24, 32, 48, 256) {
    Save-Logo "Square44x44Logo.targetsize-$size.png" $size $size
    # "Unplated": shown without a coloured plate behind it on the taskbar.
    Save-Logo "Square44x44Logo.targetsize-${size}_altform-unplated.png" $size $size
}
# Start tiles.
Save-Logo 'Square150x150Logo.scale-100.png' 150 150 120
Save-Logo 'Square150x150Logo.scale-150.png' 225 225 180
Save-Logo 'Wide310x150Logo.scale-100.png' 310 150 120
Save-Logo 'Wide310x150Logo.scale-150.png' 465 225 180
foreach ($image in $frames.Values) { $image.Dispose() }

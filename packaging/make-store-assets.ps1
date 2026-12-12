<#
.SYNOPSIS
  Makes the Microsoft Store listing images in packaging/store:
    screenshots/*.png   1920x1080 (the Store needs at least one, 1366x768 or larger)
    box-art-*.png       1:1 box art, 1080 and 2160 px
    poster-art-*.png    2:3 poster art, 720x1080 and 1440x2160
  Screenshots are built from Still's own renders: run the app once with --verify first
  (see packaging/STORE-SUBMISSION.md), or pass -Renders.
#>
param([string]$Renders)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path $PSScriptRoot -Parent
if (-not $Renders) {
    $Renders = Get-ChildItem (Join-Path $root 'src/Still.App/bin/Release') -Directory | ForEach-Object { Join-Path $_.FullName 'screenshots' } |
        Where-Object { Test-Path (Join-Path $_ 'neon.png') } | Select-Object -First 1
}
if (-not $Renders -or -not (Test-Path (Join-Path $Renders 'neon.png'))) { throw 'No renders found. Build Still and run "Still.exe --verify" first.' }
$out = Join-Path $PSScriptRoot 'store'; $shots = Join-Path $out 'screenshots'
New-Item -ItemType Directory -Force $shots | Out-Null

function Color([string]$hex, [int]$alpha = 255) { $c = [System.Drawing.ColorTranslator]::FromHtml($hex); [System.Drawing.Color]::FromArgb($alpha, $c) }
function Canvas([int]$w, [int]$h) {
    $b = New-Object System.Drawing.Bitmap $w, $h; $g = [System.Drawing.Graphics]::FromImage($b)
    $g.SmoothingMode = 'AntiAlias'; $g.InterpolationMode = 'HighQualityBicubic'; $g.PixelOffsetMode = 'HighQuality'; $g.TextRenderingHint = 'AntiAliasGridFit'
    return @($b, $g)
}
function Backdrop($g, [int]$w, [int]$h) {
    $brush = New-Object System.Drawing.Drawing2D.LinearGradientBrush ([System.Drawing.Point]::new(0, 0)), ([System.Drawing.Point]::new($w, $h)), (Color '#060A16'), (Color '#1C1033')
    $g.FillRectangle($brush, 0, 0, $w, $h); $brush.Dispose()
    # A soft glow, like the Settings preview stage.
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath; $path.AddEllipse([int]($w * .45), [int]($h * .05), [int]($w * .7), [int]($h * 1.1))
    $glow = New-Object System.Drawing.Drawing2D.PathGradientBrush $path; $glow.CenterColor = (Color '#00E5FF' 34); $glow.SurroundColors = @((Color '#00E5FF' 0))
    $g.FillPath($glow, $path); $glow.Dispose(); $path.Dispose()
}
function RoundRect([float]$x, [float]$y, [float]$w, [float]$h, [float]$r) {
    $p = New-Object System.Drawing.Drawing2D.GraphicsPath
    $p.AddArc($x, $y, 2 * $r, 2 * $r, 180, 90); $p.AddArc($x + $w - 2 * $r, $y, 2 * $r, 2 * $r, 270, 90)
    $p.AddArc($x + $w - 2 * $r, $y + $h - 2 * $r, 2 * $r, 2 * $r, 0, 90); $p.AddArc($x, $y + $h - 2 * $r, 2 * $r, 2 * $r, 90, 90); $p.CloseFigure(); $p
}
# Places a render as a rounded card, scaled to fit the box (never more than 1.35x).
function Card($g, [string]$file, [float]$bx, [float]$by, [float]$bw, [float]$bh, [string]$label = '') {
    $img = [System.Drawing.Image]::FromFile((Join-Path $Renders $file))
    $labelH = if ($label) { 46 } else { 0 }
    $s = [Math]::Min([Math]::Min($bw / $img.Width, ($bh - $labelH) / $img.Height), 1.35)
    $w = $img.Width * $s; $h = $img.Height * $s; $x = $bx + ($bw - $w) / 2; $y = $by + ($bh - $labelH - $h) / 2
    $shadow = RoundRect ($x + 6) ($y + 10) $w $h 18; $g.FillPath((New-Object System.Drawing.SolidBrush (Color '#000000' 90)), $shadow)
    $clip = RoundRect $x $y $w $h 18; $g.SetClip($clip); $g.DrawImage($img, $x, $y, $w, $h); $g.ResetClip()
    $g.DrawPath((New-Object System.Drawing.Pen (Color '#FFFFFF' 26), 1.5), $clip)
    if ($label) {
        $f = New-Object System.Drawing.Font 'Segoe UI Semibold', 17; $sz = $g.MeasureString($label.ToUpper(), $f)
        $g.DrawString($label.ToUpper(), $f, (New-Object System.Drawing.SolidBrush (Color '#8FB3C8')), ($bx + ($bw - $sz.Width) / 2), ($y + $h + 12))
    }
    $img.Dispose()
}
function Heading($g, [string]$title, [string]$subtitle, [float]$x = 96, [float]$y = 70) {
    $g.DrawString($title, (New-Object System.Drawing.Font 'Segoe UI Semibold', 44), [System.Drawing.Brushes]::White, $x, $y)
    if ($subtitle) { $g.DrawString($subtitle, (New-Object System.Drawing.Font 'Segoe UI', 22), (New-Object System.Drawing.SolidBrush (Color '#9FB6C8')), ($x + 4), ($y + 78)) }
}
function Save($b, $g, [string]$path) { $g.Dispose(); $b.Save($path, [System.Drawing.Imaging.ImageFormat]::Png); $b.Dispose(); "{0}" -f (Split-Path $path -Leaf) }

$W = 1920; $H = 1080

# 1. Hero
$b, $g = Canvas $W $H; Backdrop $g $W $H
$g.DrawString('Still', (New-Object System.Drawing.Font 'Segoe UI Semibold', 96), [System.Drawing.Brushes]::White, 110, 250)
$g.DrawString('A futuristic, customizable', (New-Object System.Drawing.Font 'Segoe UI Light', 40), [System.Drawing.Brushes]::White, 120, 410)
$g.DrawString('clock for your desktop', (New-Object System.Drawing.Font 'Segoe UI Light', 40), [System.Drawing.Brushes]::White, 120, 468)
$bullet = New-Object System.Drawing.Font 'Segoe UI', 24; $muted = New-Object System.Drawing.SolidBrush (Color '#9FB6C8'); $cyan = New-Object System.Drawing.SolidBrush (Color '#00E5FF')
$yy = 580; foreach ($line in 'Sixteen looks, from neon to split-flap', 'Optional weather for any city', 'Calendar, glow, frames and your colours', 'No account, no ads, no tracking') {
    $g.FillEllipse($cyan, 124, $yy + 13, 10, 10); $g.DrawString($line, $bullet, $muted, 148, $yy); $yy += 52 }
Card $g 'neon-weather.png' 1040 70 780 940
Save $b $g (Join-Path $shots '01-still.png')

# 2. Presets
$b, $g = Canvas $W $H; Backdrop $g $W $H
Heading $g 'Sixteen looks to start from' 'Pick a preset, then change anything you like'
$cells = 'neon.png|Neon', 'flip.png|Flip', 'spaced.png|Spaced', 'poster.png|Poster', 'signature.png|Signature', 'midnight.png|Midnight', 'hud.png|HUD', 'holo.png|Holo'
for ($i = 0; $i -lt $cells.Count; $i++) {
    $file, $name = $cells[$i].Split('|'); $col = $i % 4; $row = [Math]::Floor($i / 4)
    Card $g $file (96 + $col * 440) (250 + $row * 400) 420 380 $name
}
Save $b $g (Join-Path $shots '02-presets.png')

# 3. Flip
$b, $g = Canvas $W $H; Backdrop $g $W $H
Heading $g 'A split-flap clock, dark or light' 'Weekday and date on top, a pin when it stays on top'
Card $g 'flip.png' 96 260 840 620 'Flip'
Card $g 'flip light.png' 984 260 840 620 'Flip Light'
Save $b $g (Join-Path $shots '03-flip.png')

# 4. Weather
$b, $g = Canvas $W $H; Backdrop $g $W $H
Heading $g 'Weather for any city' 'Optional. Temperature, conditions, sunrise and sunset, and tonight''s low and wind'
Card $g 'neon-weather.png' 96 230 620 800
Card $g 'flip-light-weather-right.png' 760 330 1064 600
Save $b $g (Join-Path $shots '04-weather.png')

# 5. Settings
$b, $g = Canvas $W $H; Backdrop $g $W $H
Heading $g 'Make every detail yours' 'Fonts, colours, glow, frames, calendar, weather, and light or dark settings'
Card $g 'settings.png' 96 220 1728 830
Save $b $g (Join-Path $shots '05-settings.png')

# 6. Calendar
$b, $g = Canvas $W $H; Backdrop $g $W $H
Heading $g 'A calendar beside the time' 'Month, week or strip, below or to the right of any clock'
Card $g 'flip-light-calendar.png' 96 220 860 820
Card $g 'neon-weather.png' 1000 220 824 820
Save $b $g (Join-Path $shots '06-calendar.png')

# ---- Box and poster art: the app icon redrawn as vectors (same colours and proportions as still.ico) ----
function Icon($g, [float]$x, [float]$y, [float]$size) {
    $k = $size / 256
    $tile = RoundRect ($x + 4 * $k) ($y + 4 * $k) (248 * $k) (248 * $k) (58 * $k)
    $g.FillPath((New-Object System.Drawing.SolidBrush (Color '#1A292E')), $tile)
    $g.DrawEllipse((New-Object System.Drawing.Pen (Color '#B6CDBD'), (10 * $k)), ($x + 52 * $k), ($y + 52 * $k), (152 * $k), (152 * $k))
    $hand = New-Object System.Drawing.Pen (Color '#F5F3ED'), (15 * $k); $hand.StartCap = 'Round'; $hand.EndCap = 'Round'
    $g.DrawLine($hand, ($x + 128 * $k), ($y + 128 * $k), ($x + 128 * $k), ($y + 79 * $k))
    $g.DrawLine($hand, ($x + 128 * $k), ($y + 128 * $k), ($x + 170 * $k), ($y + 152 * $k))
}
foreach ($size in 1080, 2160) {
    $b, $g = Canvas $size $size; Backdrop $g $size $size
    Icon $g ($size * .2) ($size * .2) ($size * .6)
    Save $b $g (Join-Path $out "box-art-$size.png")
}
foreach ($w in 720, 1440) {
    $h = $w * 1.5; $b, $g = Canvas $w $h; Backdrop $g $w $h
    Icon $g ($w * .22) ($h * .2) ($w * .56)
    $f = New-Object System.Drawing.Font 'Segoe UI Semibold', ($w * .11), ([System.Drawing.GraphicsUnit]::Pixel); $sz = $g.MeasureString('Still', $f)
    $g.DrawString('Still', $f, [System.Drawing.Brushes]::White, (($w - $sz.Width) / 2), ($h * .62))
    $f2 = New-Object System.Drawing.Font 'Segoe UI Light', ($w * .045), ([System.Drawing.GraphicsUnit]::Pixel); $t = 'futuristic desktop clock'; $sz2 = $g.MeasureString($t, $f2)
    $g.DrawString($t, $f2, (New-Object System.Drawing.SolidBrush (Color '#9FB6C8')), (($w - $sz2.Width) / 2), ($h * .62 + $sz.Height))
    Save $b $g (Join-Path $out "poster-art-${w}x$h.png")
}

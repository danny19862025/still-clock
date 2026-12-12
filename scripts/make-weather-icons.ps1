param([Parameter(Mandatory)][string]$OutDir)
# Draws thin white line icons (transparent PNG, 256 px) for the Sydney weather Rainmeter skin.
Add-Type -AssemblyName System.Drawing
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$S = 256

function New-Canvas { $b = New-Object System.Drawing.Bitmap $S, $S; $g = [System.Drawing.Graphics]::FromImage($b)
  $g.SmoothingMode = 'AntiAlias'; $g.PixelOffsetMode = 'HighQuality'; $g.Clear([System.Drawing.Color]::Transparent); return @($b, $g) }
function New-Pen([double]$w = 7) { $p = New-Object System.Drawing.Pen ([System.Drawing.Color]::White), $w
  $p.StartCap = 'Round'; $p.EndCap = 'Round'; $p.LineJoin = 'Round'; return $p }
function Save($b, $g, $name) { $g.Dispose(); $b.Save((Join-Path $OutDir "$name.png"), [System.Drawing.Imaging.ImageFormat]::Png); $b.Dispose() }

function Cloud-Path([double]$x0, [double]$by, [double]$w) {
  # A cloud outline: three bumps over a flat base, width w, base at y = by.
  $p = New-Object System.Drawing.Drawing2D.GraphicsPath
  $r1 = 0.2 * $w; $c1x = $x0 + $r1; $c1y = $by - $r1
  $r2 = 0.29 * $w; $c2x = $x0 + 0.46 * $w; $c2y = $by - 0.33 * $w
  $r3 = 0.23 * $w; $c3x = $x0 + $w - $r3; $c3y = $by - $r3
  $p.AddArc([single]($c1x - $r1), [single]($c1y - $r1), [single](2 * $r1), [single](2 * $r1), 90, 160)
  $p.AddArc([single]($c2x - $r2), [single]($c2y - $r2), [single](2 * $r2), [single](2 * $r2), 195, 155)
  $p.AddArc([single]($c3x - $r3), [single]($c3y - $r3), [single](2 * $r3), [single](2 * $r3), 260, 190)
  $p.CloseFigure(); return $p
}
function Draw-Sun($g, $pen, [double]$cx, [double]$cy, [double]$r, [double]$ray) {
  $g.DrawEllipse($pen, [single]($cx - $r), [single]($cy - $r), [single](2 * $r), [single](2 * $r))
  for ($i = 0; $i -lt 8; $i++) { $a = $i * [Math]::PI / 4
    $g.DrawLine($pen, [single]($cx + [Math]::Cos($a) * ($r + $ray * .45)), [single]($cy + [Math]::Sin($a) * ($r + $ray * .45)),
                      [single]($cx + [Math]::Cos($a) * ($r + $ray * 1.25)), [single]($cy + [Math]::Sin($a) * ($r + $ray * 1.25))) }
}
function Moon-Path([double]$cx, [double]$cy, [double]$R) {
  # Crescent: the outer circle minus an offset inner circle, traced as two arcs.
  $dx = 0.42 * $R; $dy = -0.32 * $R; $r2 = 0.86 * $R; $d = [Math]::Sqrt($dx * $dx + $dy * $dy)
  $base = [Math]::Atan2($dy, $dx); $h = [Math]::Acos(($R * $R + $d * $d - $r2 * $r2) / (2 * $R * $d))
  $a1 = $base - $h; $a2 = $base + $h
  $p1x = $cx + $R * [Math]::Cos($a1); $p1y = $cy + $R * [Math]::Sin($a1)
  $p2x = $cx + $R * [Math]::Cos($a2); $p2y = $cy + $R * [Math]::Sin($a2)
  $c2x = $cx + $dx; $c2y = $cy + $dy
  $b1 = [Math]::Atan2($p1y - $c2y, $p1x - $c2x); $b2 = [Math]::Atan2($p2y - $c2y, $p2x - $c2x)
  $deg = 180 / [Math]::PI
  $outerStart = $a2 * $deg; $outerSweep = 360 - ($a2 - $a1) * $deg
  $innerStart = $b1 * $deg; $innerSweep = ($b2 - $b1) * $deg; while ($innerSweep -gt 0) { $innerSweep -= 360 }; if ($innerSweep -lt -360) { $innerSweep += 360 }
  $p = New-Object System.Drawing.Drawing2D.GraphicsPath
  $p.AddArc([single]($cx - $R), [single]($cy - $R), [single](2 * $R), [single](2 * $R), [single]$outerStart, [single]$outerSweep)
  $p.AddArc([single]($c2x - $r2), [single]($c2y - $r2), [single](2 * $r2), [single](2 * $r2), [single]$innerStart, [single]$innerSweep)
  $p.CloseFigure(); return $p
}
function Cloud-With($name, [scriptblock]$extra, [double]$by = 168) {
  $b, $g = New-Canvas; $pen = New-Pen; $c = Cloud-Path 40 $by 176; $g.DrawPath($pen, $c)
  if ($extra) { & $extra $g $pen }; Save $b $g $name
}

# Clear
$b, $g = New-Canvas; Draw-Sun $g (New-Pen) 128 128 44 40; Save $b $g 'clear-day'
$b, $g = New-Canvas; $g.DrawPath((New-Pen), (Moon-Path 128 128 72)); Save $b $g 'clear-night'
# Partly cloudy: sun or moon behind a cloud (clipped so lines don't cross the cloud).
foreach ($kind in 'day', 'night') {
  $b, $g = New-Canvas; $pen = New-Pen; $c = Cloud-Path 58 200 172
  $g.SetClip($c, [System.Drawing.Drawing2D.CombineMode]::Exclude)
  if ($kind -eq 'day') { Draw-Sun $g $pen 98 92 32 30 } else { $g.DrawPath($pen, (Moon-Path 100 94 50)) }
  $g.ResetClip(); $g.DrawPath($pen, $c); Save $b $g "partly-$kind"
}
Cloud-With 'cloudy' $null 180
# Fog: a cloud over three horizontal lines.
Cloud-With 'fog' { param($g, $pen) foreach ($i in 0..2) { $y = 186 + $i * 22; $g.DrawLine($pen, [single](56 + $i * 14), [single]$y, [single](200 - (2 - $i) * 10), [single]$y) } } 150
# Drizzle: short dashes; Rain: longer slanted lines.
Cloud-With 'drizzle' { param($g, $pen) foreach ($x in 84, 124, 164) { $g.DrawLine($pen, [single]$x, 186, [single]($x - 5), 198); $g.DrawLine($pen, [single]($x - 12), 214, [single]($x - 17), 226) } } 156
Cloud-With 'rain' { param($g, $pen) foreach ($x in 86, 126, 166) { $g.DrawLine($pen, [single]$x, 182, [single]($x - 16), 226) } } 156
# Snow: small six-armed flakes.
Cloud-With 'snow' { param($g, $pen) $sp = New-Pen 5; foreach ($pt in @(@(86, 198), @(128, 214), @(170, 198))) { for ($i = 0; $i -lt 3; $i++) { $a = $i * [Math]::PI / 3
  $g.DrawLine($sp, [single]($pt[0] - 12 * [Math]::Cos($a)), [single]($pt[1] - 12 * [Math]::Sin($a)), [single]($pt[0] + 12 * [Math]::Cos($a)), [single]($pt[1] + 12 * [Math]::Sin($a))) } } } 158
# Storm: a lightning bolt under the cloud.
Cloud-With 'storm' { param($g, $pen) $pts = [System.Drawing.PointF[]]@((New-Object System.Drawing.PointF 138, 170), (New-Object System.Drawing.PointF 114, 206), (New-Object System.Drawing.PointF 140, 206), (New-Object System.Drawing.PointF 118, 240)); $g.DrawLines($pen, $pts) } 156

# Small icons for the detail rows (drawn a little bolder, as they are shown smaller).
function Horizon-Sun($name, [bool]$up) {
  $b, $g = New-Canvas; $pen = New-Pen 10
  $g.DrawLine($pen, 40, 184, 216, 184)
  $g.DrawArc($pen, 84, 140, 88, 88, 180, 180)
  foreach ($a in 200, 245, 295, 340) { $r = [Math]::PI * $a / 180; $g.DrawLine($pen, [single](128 + 62 * [Math]::Cos($r)), [single](184 + 62 * [Math]::Sin($r)), [single](128 + 80 * [Math]::Cos($r)), [single](184 + 80 * [Math]::Sin($r))) }
  if ($up) { $g.DrawLine($pen, 128, 120, 128, 40); $g.DrawLine($pen, 104, 64, 128, 40); $g.DrawLine($pen, 152, 64, 128, 40) }
  else { $g.DrawLine($pen, 128, 40, 128, 120); $g.DrawLine($pen, 104, 96, 128, 120); $g.DrawLine($pen, 152, 96, 128, 120) }
  Save $b $g $name
}
Horizon-Sun 'sunrise' $true; Horizon-Sun 'sunset' $false
$b, $g = New-Canvas; $g.DrawPath((New-Pen 10), (Moon-Path 128 128 80)); Save $b $g 'moon'
$b, $g = New-Canvas; $pen = New-Pen 10
$g.DrawBezier($pen, 36, 100, 110, 100, 150, 100, 170, 80); $g.DrawArc($pen, 150, 44, 44, 44, 90, -270)
$g.DrawBezier($pen, 36, 140, 130, 140, 190, 140, 206, 118); $g.DrawArc($pen, 176, 88, 40, 40, 90, -270)
$g.DrawLine($pen, 36, 180, 150, 180); $g.DrawArc($pen, 128, 180, 44, 44, -90, 270)
Save $b $g 'wind'
Get-ChildItem $OutDir -Filter *.png | Select-Object Name, Length

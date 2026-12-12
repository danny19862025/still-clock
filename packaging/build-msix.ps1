<#
.SYNOPSIS
  Builds the Microsoft Store package of Still: artifacts/msix/Still-<version>-x64.msix

.DESCRIPTION
  1. Runs the core tests.
  2. Publishes Still (self-contained, win-x64) into a package layout folder.
  3. Copies the logos, fills in packaging/AppxManifest.xml, and indexes the logo
     sizes into resources.pri with MakePri.
  4. Packs the layout with MakeAppx.

  The .msix is unsigned. That is what Partner Center expects (the Store signs it).
  To install it on this PC first, see packaging/README.md.

.PARAMETER IdentityName
  Package/Identity/Name from Partner Center. The default is for local testing only.
.PARAMETER Publisher
  Package/Identity/Publisher from Partner Center (starts with CN=). The default is for local testing only.
.PARAMETER DisplayName
  The app name shown in Start and the Store. Must exactly match a name reserved in Partner Center.
.PARAMETER PublisherDisplayName
  Publisher display name from Partner Center. The default is for local testing only.

.EXAMPLE
  ./packaging/build-msix.ps1
  ./packaging/build-msix.ps1 -IdentityName 12345YourName.Still -Publisher "CN=ABCD1234-..." -PublisherDisplayName "Your Name" -DisplayName "Your reserved name"
#>
param(
    [string]$IdentityName = 'StillClock.LocalTest',
    [string]$Publisher = 'CN=Still Local Test',
    [string]$PublisherDisplayName = 'Still (local test build)',
    [string]$DisplayName = 'Still',
    [switch]$SkipTests
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    # ---- Tools from the Windows SDK ----
    $sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin" -Directory -ErrorAction SilentlyContinue |
        Where-Object { Test-Path (Join-Path $_.FullName 'x64\makeappx.exe') } | Sort-Object { [version]$_.Name } | Select-Object -Last 1
    if (-not $sdk) { throw 'MakeAppx.exe was not found. Install the Windows 10/11 SDK (it includes MakeAppx and MakePri).' }
    $makeAppx = Join-Path $sdk.FullName 'x64\makeappx.exe'
    $makePri = Join-Path $sdk.FullName 'x64\makepri.exe'
    Write-Host "Windows SDK: $($sdk.Name)"

    # ---- Version: four parts ending in .0 (Store requirement) ----
    [xml]$project = Get-Content src/Still.App/Still.App.csproj
    $appVersion = [string]($project.Project.PropertyGroup | ForEach-Object { $_.Version } | Where-Object { $_ } | Select-Object -First 1)
    $parts = $appVersion.Split('.')
    if ($parts.Count -ne 3 -or ($parts | Where-Object { $_ -notmatch '^\d+$' })) { throw "Expected a three-part <Version> in Still.App.csproj, found '$appVersion'." }
    $packageVersion = "$appVersion.0"
    Write-Host "Package version: $packageVersion"

    # ---- Tests ----
    if (-not $SkipTests) {
        dotnet run --project tests/Still.Tests -c Release
        if ($LASTEXITCODE -ne 0) { throw 'Core tests failed.' }
    }

    # ---- Publish into the layout ----
    $out = Join-Path $root 'artifacts/msix'
    $layout = Join-Path $out 'layout'
    if (Test-Path $layout) { Remove-Item $layout -Recurse -Force }
    dotnet publish src/Still.App -c Release -r win-x64 --self-contained true -o $layout -p:DebugType=None -p:DebugSymbols=false
    if ($LASTEXITCODE -ne 0) { throw 'Publish failed.' }
    Copy-Item LICENSE, THIRD-PARTY-NOTICES.md $layout

    # ---- Logos and manifest ----
    Copy-Item packaging/Images (Join-Path $layout 'Images') -Recurse
    $manifest = (Get-Content packaging/AppxManifest.xml -Raw).
        Replace('__IDENTITY_NAME__', [Security.SecurityElement]::Escape($IdentityName)).
        Replace('__PUBLISHER__', [Security.SecurityElement]::Escape($Publisher)).
        Replace('__DISPLAY_NAME__', [Security.SecurityElement]::Escape($DisplayName)).
        Replace('__PUBLISHER_DISPLAY_NAME__', [Security.SecurityElement]::Escape($PublisherDisplayName)).
        Replace('__VERSION__', $packageVersion)
    if ($manifest -match '__[A-Z_]+__') { throw "Unfilled placeholder in the manifest: $($Matches[0])" }
    [IO.File]::WriteAllText((Join-Path $layout 'AppxManifest.xml'), $manifest, [Text.UTF8Encoding]::new($false))

    # resources.pri lets Windows pick the right logo size (scale-100/200/400, targetsize-16...256).
    # Index only the logos: the .NET runtime's translated resource folders (cs, de, ja...) would otherwise
    # be indexed too, and the Store would list languages Still isn't offered in.
    $priRoot = Join-Path $out 'pri-source'
    if (Test-Path $priRoot) { Remove-Item $priRoot -Recurse -Force }
    New-Item -ItemType Directory $priRoot | Out-Null
    Copy-Item (Join-Path $layout 'Images') (Join-Path $priRoot 'Images') -Recurse
    Copy-Item (Join-Path $layout 'AppxManifest.xml') $priRoot
    $priConfig = Join-Path $out 'priconfig.xml'
    & $makePri createconfig /cf $priConfig /dq en-US /pv 10.0.0 /o | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'MakePri createconfig failed.' }
    # The default config moves scale-200/400 images into separate resource packs (for .msixbundle).
    # This is a single .msix, so keep every logo size in the main resources.pri.
    [xml]$config = Get-Content $priConfig
    $config.SelectNodes('//packaging') | ForEach-Object { [void]$_.ParentNode.RemoveChild($_) }
    $config.Save($priConfig)
    & $makePri new /pr $priRoot /cf $priConfig /mn (Join-Path $priRoot 'AppxManifest.xml') /of (Join-Path $layout 'resources.pri') /o | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'MakePri failed.' }

    # ---- Pack ----
    $msix = Join-Path $out "Still-$packageVersion-x64.msix"
    & $makeAppx pack /d $layout /p $msix /o
    if ($LASTEXITCODE -ne 0) { throw 'MakeAppx pack failed.' }
    $file = Get-Item $msix
    Write-Host ''
    Write-Host ("Built {0} ({1:N1} MB)" -f $file.FullName, ($file.Length / 1MB))
    Write-Host "Identity: $IdentityName | Publisher: $Publisher | Version: $packageVersion"
    if ($IdentityName -eq 'StillClock.LocalTest') { Write-Host 'Local-test identity: rebuild with your Partner Center values before uploading.' }
} finally { Pop-Location }

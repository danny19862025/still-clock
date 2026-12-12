# Microsoft Store package (MSIX)

## Build

Needs the .NET 10 SDK and the Windows 10/11 SDK (for `MakeAppx.exe` and `MakePri.exe`).

```powershell
./packaging/build-msix.ps1
```

This runs the tests, publishes Still (self-contained, x64), and writes
`artifacts/msix/Still-<version>-x64.msix`. The unpacked package is left in
`artifacts/msix/layout`. The package version is the `<Version>` in
`src/Still.App/Still.App.csproj` with `.0` added (for example 2.8.1 becomes 2.8.1.0).
Bump the csproj version before each Store submission.

By default the build uses a **local-test identity**. For the Store upload, pass the
values from Partner Center (your app > Product management > Product identity):

```powershell
./packaging/build-msix.ps1 -IdentityName "12345YourName.Still" -Publisher "CN=ABCD1234-..." -PublisherDisplayName "Your Name"
```

Upload that `.msix` unsigned: the Store signs it.

## Install and test on this PC

Exit any other copy of Still first (tray icon > **Exit Still**). Only one copy can run
at a time, and the Store build keeps its own settings.

### Option A: register the unpacked layout (quickest; needs Developer Mode)

Turn on **Settings > System > For developers > Developer Mode**, then:

```powershell
Add-AppxPackage -Register .\artifacts\msix\layout\AppxManifest.xml
```

Start **Still** from the Start menu. To remove it:

```powershell
Get-AppxPackage StillClock.LocalTest | Remove-AppxPackage
```

### Option B: install the .msix file itself

Windows installs only signed packages. Make a test certificate whose subject matches
the manifest's Publisher (`CN=Still Local Test` for the local-test build), trust it,
and sign. The `Import-Certificate` step needs an administrator PowerShell:

```powershell
$cert = New-SelfSignedCertificate -Type Custom -Subject "CN=Still Local Test" -KeyUsage DigitalSignature `
  -FriendlyName "Still local test" -CertStoreLocation Cert:\CurrentUser\My `
  -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")
Export-Certificate -Cert $cert -FilePath .\artifacts\msix\StillLocalTest.cer
Import-Certificate -FilePath .\artifacts\msix\StillLocalTest.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople   # admin
& "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.0.26100.0\x64\signtool.exe" sign /fd SHA256 /sha1 $cert.Thumbprint .\artifacts\msix\Still-2.8.1.0-x64.msix
Add-AppxPackage .\artifacts\msix\Still-2.8.1.0-x64.msix
```

Never sign the Store upload with this test certificate.

### What to check

- Still starts from the Start menu, and the Start menu and taskbar icons look sharp.
- The clock, tray menu, Settings and About work. About has no update section.
- **Launch at sign-in** (Settings > Advanced > Position & startup): turn it on, then look in
  **Settings > Apps > Startup**. Still should be listed and on. Sign out and back in to
  confirm it starts.
- Turn Still **off** in Settings > Apps > Startup and reopen Still's Settings. The toggle should
  be greyed out with a note explaining how to turn it back on.
- **Weather** (Settings > Weather > Show weather) downloads a forecast. That confirms the
  `internetClient` capability.
- Optional: run the **Windows App Certification Kit** (in the Windows SDK) against the
  `.msix` before uploading.

## Store listing notes

- **Privacy policy URL:** required. A draft is in `docs/PRIVACY.md`. Publish it at a public URL.
- **Buy Me a Coffee:** allowed for a non-game app under Store Policies 10.8.1/10.8.2,
  as long as it stays a voluntary tip that unlocks nothing. Mention it in the description,
  and tick Partner Center's third-party payment option if the submission asks about one.

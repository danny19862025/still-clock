# Submitting Still to the Microsoft Store

Everything the submission needs is in this repository. The only values that must come
from Partner Center are the three identity values in step 2.

| What | Where |
| --- | --- |
| Package (.msix) | built by `packaging/build-msix.ps1` into `artifacts/msix/` |
| Listing text | `packaging/store/listing-en-us.md` |
| Screenshots (1920x1080) | `packaging/store/screenshots/` |
| Box art (1:1) and poster art (2:3) | `packaging/store/box-art-*.png`, `poster-art-*.png` |
| App logos inside the package | `packaging/Images/` (made by `make-logos.ps1`) |
| Privacy policy | `docs/PRIVACY.md` |

To regenerate the images: build Still, run `Still.exe --verify` once from its output folder
(it writes renders to `screenshots/` there), then run `packaging/make-store-assets.ps1`.

## 1. Create the app in Partner Center

1. Sign in at https://partner.microsoft.com/dashboard with a Windows developer account
   (individual accounts are free to register).
2. Apps and games > New product > **MSIX or PWA app**.
3. Reserve a name. Try **Still**; if it is taken, **Still Clock** or **Still – Desktop Clock**.
   The name you reserve becomes the product name in the listing.

## 2. Copy the identity values

Product management > **Product identity** shows three values. Build with them:

```powershell
.\packaging\build-msix.ps1 `
  -IdentityName "<Package/Identity/Name>" `
  -Publisher "<Package/Identity/Publisher>" `
  -PublisherDisplayName "<Package/Properties/PublisherDisplayName>" `
  -DisplayName "<the name you reserved, exactly>"
```

The script runs the tests, publishes Still, and writes
`artifacts/msix/Still-<version>-x64.msix`. Leave it unsigned: the Store signs it.
Each new submission needs a higher version: raise `<Version>` in
`src/Still.App/Still.App.csproj` (the package gets it with `.0` appended).

## 3. Pricing and availability

- Markets: all markets (or choose).
- Visibility: Public audience, discoverable.
- Pricing: **Free**. No free trial.

## 4. Properties

- Category: **Utilities & tools** (alternative: Personalization).
- Privacy policy URL: see "Privacy policy URL" below. Required because Still can connect
  to the internet.
- Website: https://danny19862025.github.io/still-clock/
- Support contact: https://github.com/danny19862025/still-clock/issues
- Product declarations:
  - "This app has been tested to meet accessibility guidelines": leave unticked unless you
    have tested with Narrator and keyboard only.
  - "Customers can install this app to alternate drives": ticked is fine.
- System requirements: Minimum and recommended can stay empty. Still is x64 only and needs
  Windows 10 version 1809 (build 17763) or later; the package already declares that.

## 5. Age ratings (IARC questionnaire)

Category: **Utility, productivity, communication or other**. Answers:

- Does the app let users interact or exchange content with each other? **No**
- Does the app share the user's current physical location with other users? **No**
  (Weather sends coordinates to Open-Meteo, a forecast service, not to other users.)
- Does the app allow purchases of digital goods? **No** (the coffee link is a voluntary
  donation that unlocks nothing; see section 8.)
- Does the app contain or link to unrestricted web content? **No** (it only opens its own
  GitHub page, the issue tracker and the Buy Me a Coffee page in the user's browser.)
- Any violence, sexual content, gambling, crude humour, drugs: **No**.

Expected result: rated for everyone (e.g. IARC 3+, ESRB Everyone).

## 6. Packages

Upload `artifacts/msix/Still-<version>-x64.msix`. Device family: **Windows 10/11 Desktop**
only. Partner Center checks the identity values match; if it rejects the package, rebuild
with the exact values from step 2.

## 7. Store listings

Add a listing for **English (United States)** (and English (Australia) or others if you like;
the same text works). Paste from `packaging/store/listing-en-us.md` and upload the
screenshots in the order given there, plus the box and poster art under Store logos.

## 8. Submission options: notes for certification

Paste this into **Notes for certification**:

> Still is a desktop clock (WPF, .NET 10, self-contained, packaged as MSIX).
> No sign-in or test account is needed. On first launch the Settings window opens; press
> Done to show the clock. Right-click the tray icon for all actions.
> Internet: only used if the user turns on Weather (Settings > Weather), to fetch a forecast
> from api.open-meteo.com every 15 minutes. Searching for a city uses Open-Meteo's
> geocoding API. No other network access.
> Launch at sign-in uses the windows.startupTask extension (off by default).
> The "Buy Me a Coffee" button opens buymeacoffee.com in the browser for an optional,
> voluntary donation to the developer. It unlocks no features or content.

### runFullTrust justification

Partner Center asks why the package uses the restricted capability `runFullTrust`. Use:

> Still is a classic Win32 desktop application (WPF) packaged with the Desktop Bridge.
> runFullTrust is required for any packaged desktop app to run as a full-trust process.
> It uses it to draw a borderless, optionally always-on-top clock window, a notification
> area (tray) icon, and to position itself on the user's chosen display.

### Donation link

Store Policy 10.8.2 allows a voluntary tip or donation link in a non-game app as long as it
unlocks nothing. If the submission flow asks whether the app uses a third-party payment
provider, answer that it links to **Buy Me a Coffee** for optional donations only.

## Privacy policy URL

The policy is `docs/PRIVACY.md`. It needs a public URL. After the `windows` branch is merged
into `main`, use:

https://github.com/danny19862025/still-clock/blob/main/docs/PRIVACY.md

Until then, this works (it stops working if the `windows` branch is deleted):

https://github.com/danny19862025/still-clock/blob/windows/docs/PRIVACY.md

## 9. Before you press Submit

- [ ] Built with the real identity values (not the local-test defaults).
- [ ] Version is higher than any earlier submission.
- [ ] `appcert.exe` (Windows App Certification Kit) passes; see below.
- [ ] Privacy policy URL opens in a private browser window.
- [ ] Screenshots uploaded in order, captions added.

Run the certification kit locally (takes a few minutes; needs an elevated PowerShell):

```powershell
& "C:\Program Files (x86)\Windows Kits\10\App Certification Kit\appcert.exe" test -appxpackagepath "$PWD\artifacts\msix\Still-2.8.1.0-x64.msix" -reportoutputpath "$PWD\artifacts\msix\appcert.xml"
```

Certification usually takes up to 3 business days. Store updates replace the in-app update
checker, which this build no longer has.

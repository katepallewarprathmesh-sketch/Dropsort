# Microsoft Store preparation

DropSort's Store channel is an MSIX package of the actual Tauri desktop app, not a web wrapper or a publicly installable unsigned file. The website must keep its existing Windows download until there is a real, approved Store listing; then the Windows button can link to that listing. Do not create a fake listing URL.

## Owner steps

1. Start the free onboarding flow at https://storedeveloper.microsoft.com/ and complete Microsoft identity verification. Use the account type appropriate to the publisher. Do not share passwords, security codes, IDs or other credentials with anyone.
2. In Partner Center, create an MSIX or PWA product and reserve the desired name, DropSort, if available. Open **Product management → Product identity**.
3. Provide these three public values, exactly as listed (not credentials): **Package/Identity/Name**, **Package/Identity/Publisher**, and **Package/Properties/PublisherDisplayName**. The reserved display name must match the package. The Store may require a different display name if DropSort is unavailable.
4. Configure the repository Actions variables `MSIX_IDENTITY_NAME`, `MSIX_PUBLISHER` and `MSIX_PUBLISHER_DISPLAY_NAME`. Run **Microsoft Store package check** on the intended source. Without all three values it produces only a disposable CI test package, never a Store package.
5. After a successful run, download the `dropsort-store-submission-unsigned` Actions artifact and upload it in Partner Center. Complete the listing, screenshots, category, age rating, privacy disclosures and review questions. Microsoft certifies and signs eligible MSIX packages. Only after approval, provide the listing URL for the website's Windows button.

## How it works

`store/manifest.mjs` generates a full-trust x64 manifest. The app opens only a user-selected folder; the native desktop engine needs `runFullTrust`, a restricted capability that must be explained during Store submission. No `broadFileSystemAccess` declaration is made. Windows may virtualize parts of app data. Test selecting, previewing, editing, organizing, watching and undoing files on a real Windows machine installed from the package, as well as upgrades, uninstall/data handling and optional local Ollama. A startup smoke test alone does not establish these work in an MSIX install.

The workflow compiles the app and tests a CI-only package with a disposable certificate trusted solely on the ephemeral Windows runner. The temporary test certificate must never be distributed. If real identity variables are configured, it also creates a separate **unsigned** MSIX for submission; Microsoft signs the approved Store package. This artifact is not a direct download for end users. Version `x.y.z` becomes `x.y.z.0`, as required by the Store; every submission must use an appropriate increasing version.

The currently committed icons are provisional DropSort draft artwork and should be approved/replaced before a public Store submission. macOS and Linux distribution remain unchanged. x64 Windows only is currently prepared.

Sources: https://learn.microsoft.com/en-us/windows/apps/publish/store-readiness-checklist and https://learn.microsoft.com/en-us/windows/msix/desktop/desktop-to-uwp-manual-conversion

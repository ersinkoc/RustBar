# RustBar releases

## Prepare a patch

Advance the patch for each small development increment. From PowerShell 7 at the repository root, run `./scripts/version.ps1 -Patch` once. Use `-WhatIf` to preview. The script checks the existing versions before writing the application and SDK manifests, both lockfiles, MSIX identity and roadmap. Historical benchmark versions stay fixed.

Keep code, test fixtures, release notes and screenshots in English. Use `./scripts/preview.ps1` for fresh English renders. Review them for private information before copying selected PNGs to `docs/screenshots`. The English and Turkish catalogs must keep matching keys.

## Check the candidate

```powershell
$version = ./scripts/version.ps1
./scripts/version.ps1 -Tag "v$version"
./scripts/roadmap.ps1 -Check
./packaging/portable.ps1
./scripts/check-package.ps1
python scripts/measure-isolated.py --mode portable
```

The optional private desktop check uses Windows, Python and PowerShell 7. It extracts the ZIP into a new directory containing spaces and a Greek character, runs the packaged SDK starter and checks two launches without Explorer. It redirects profile folders for the child process. This does not create a Windows account.

## Publish from GitHub Actions

Pull requests and pushes to main run Windows verification. Changes to implementation, SDK, examples, assets, translations, packaging or workflows require a newer version than the base revision. A manual run builds a candidate without publishing it. The Windows job keeps the verified portable ZIP and SHA-256 sidecar as one workflow artifact for 14 days.

After review, push a tag named `vMAJOR.MINOR.PATCH` pointing to the tested commit on main. The tag must match the package version. Only a tag push starts the publishing job. That job downloads the Windows artifact, checks its digest and tag commit, then creates a GitHub Release with generated notes. It never rebuilds the binary. The workflow does not overwrite existing releases.

The portable executable is unsigned. The SHA-256 file detects changes to the archive. Widget and theme signatures cover their respective catalogs. Keep account, device and interactive desktop tests outside unattended CI.

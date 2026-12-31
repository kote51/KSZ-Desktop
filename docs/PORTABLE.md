# KSZ Desktop portable package contract

**Status:** Windows x64 UI-preview packaging workflow has completed successfully and its ZIP artifact has been inspected. This is not a production VPN release.

## User-facing target

The first test distribution is a ZIP archive for Windows 10/11 x64. The user extracts it to a writable folder and starts `KSZ.exe`. It must not require an installer, create a Windows service, install or remove drivers, or silently change routes, DNS, proxy settings, or other network configuration.

## Package layout

```text
KSZ-Desktop-portable-x64/
  KSZ.exe
  portable.flag
  README.txt
  runtime/
    (application runtime files, if required)
  engines/
    mihomo/
      (verified Mihomo Core binary and version metadata, when bundled)
  assets/
    (application assets)
  data/
    profiles/
    subscriptions/
    rules/
    geodata/
    logs/
```

The exact runtime and asset files are determined by the selected GUI technology and release build. Empty data directories may be created on first launch instead of stored in the archive.

## Portable data rules

- Presence of `portable.flag` selects portable data mode.
- Portable mode stores profiles, subscriptions, rules, geodata, preferences, and logs under `data/` beside the executable.
- The current preview writes one `data/logs/ksz.log` file and truncates it at each application launch; see [DIAGNOSTICS.md](DIAGNOSTICS.md).
- If the folder is not writable, the app must explain the problem and must not silently scatter portable user data into another location.
- Application updates replace application/runtime files only. They must preserve `data/` byte-for-byte unless a separately confirmed, backed-up migration is required.
- Secrets must never be written as plaintext to logs. Windows-protected credentials may be tied to the current Windows user and may not be portable to another PC; the UI must disclose this and allow credentials to be entered again.
- Flowseal is detected as an existing user installation; the portable archive must not silently bundle, replace, reconfigure, or remove the user's Flowseal/WinDivert installation.
- Mihomo is bundled only after its source, version, architecture, and SHA-256 have been verified and recorded. Otherwise the app reports that the backend is not installed.

## Build and verification contract

The initial preview workflow (`.github/workflows/windows-preview.yml`) currently:

- Builds the Windows x64 preview executable in CI from the triggering commit.
- Stages the executable, `portable.flag`, a clear preview-only README, build metadata (version, commit, UTC build time, architecture), and reserved empty data directories.
- Creates a versioned ZIP and SHA-256 checksum; uploads both as a 14-day Actions artifact.
- Tests ZIP extraction into a path containing spaces and checks the expected package contents.

Still outstanding before calling this a verified portable release: non-admin launch testing, data-preservation testing across upgrades, and a user-machine smoke test. The preview does not yet implement full portable data persistence.

## Preview stages

- **UI preview:** portable ZIP containing the real desktop shell; engine controls may be marked unavailable until adapters are implemented.
- **Engine preview:** same package with verified Flowseal discovery and Mihomo adapter functionality.
- **Network beta:** only after coexistence, rollback, IPv4/IPv6, and real-traffic tests pass.

A UI preview must never be described as a working VPN client. A successful Rust CI run alone is not a portable release.

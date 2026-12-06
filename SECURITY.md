# Security Policy — Wall Next

## Authentic Releases & Verification

Official releases are published at **https://github.com/afnan-nex/wall-next/releases** and built directly from tagged commits on `afnan-nex/wall-next`.

Before running downloaded binaries:
1. Verify the SHA-256 digest of `WallNext-<version>-Setup.exe` and `WallNext-<version>-windows-x64.zip` against `SHA256SUMS.txt` attached to the corresponding GitHub Release.
2. Verify embedded Setup Wizard payload integrity with `.\WallNext-<version>-Setup.exe --verify-payload`, which checks `package.json` hashes, payload root, and the exact built commit SHA without installing.
3. Unless explicitly signed with a trusted Authenticode timestamped certificate, release binaries are unsigned. Do not disable Windows SmartScreen or Defender globally; verify source digests and checksums instead.

## Reporting a Vulnerability

If you discover a security issue (such as IPC boundary bypass, unsafe path handling, privilege/Task Scheduler abuse, or parser crash):
- Please do **not** post exploit details, personal file paths, or credentials in public issues.
- Report via [GitHub Security Advisories](https://github.com/afnan-nex/wall-next/security/advisories/new) or open a minimal inquiry at [GitHub Issues](https://github.com/afnan-nex/wall-next/issues).

## Signing Key Hygiene

Release signing keys and certificates are never committed to source control or CI configuration. `tools/wall-next/sign-release.ps1` requires a pre-provisioned certificate in the local user store with a valid chain and RFC3161 SHA-256 timestamping.

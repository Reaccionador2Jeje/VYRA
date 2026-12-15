# VYSH distribution packaging

The release workflow builds Linux binaries for x86_64 and aarch64 and publishes:
- Debian packages (`.deb`) for APT-based distributions.
- RPM packages (`.rpm`) for DNF, Zypper, URPMI and other RPM-based systems.
- Portable source-built binary archives with SHA-256 checksums.

These release files can be installed locally with the distribution's native package installer. They are not, by themselves, entries in official distribution repositories.

## Package manager integration

| Ecosystem | Package format / recipe | Publication route |
|---|---|---|
| APT (Debian, Ubuntu, Zorin, Mint, Pop!_OS, elementary) | `.deb` | GitHub Releases now; signed APT repository and distro submissions are separate work |
| DNF (Fedora, RHEL family), Zypper (openSUSE), URPMI (Mageia) | `.rpm` | GitHub Releases now; COPR / OBS / distro repository submissions are separate work |
| Pacman (Arch family) | [PKGBUILD](arch/PKGBUILD) | Build locally or submit the recipe to the AUR |
| APK (Alpine) | APKBUILD | Requires a verified source checksum and Alpine aports submission |
| XBPS (Void) | template | Requires a verified source checksum and Void package repository submission |
| Portage (Gentoo) | ebuild | Requires a verified source checksum and Gentoo overlay submission |
| Nix | flake | Requires a reproducible Cargo.lock and fixed dependency hash |
| Guix | package definition | Requires a reproducible source and Guix package review |
| Termux | termux-packages build recipe | Requires submission to the Termux package repository |

Do not replace package checksums with `SKIP` for source packages intended for official repositories. Generate and verify checksums from the actual versioned release archive first.

## Release process

1. Run CI on `main`.
2. Create a version tag such as `v0.1.1`.
3. The VYSH Packages workflow builds both supported Linux architectures.
4. The workflow attaches `.deb`, `.rpm`, portable archives and checksums to the GitHub Release.
5. Submit or update community package recipes separately. Official repository publication may require maintainer review, signing keys, and repository-specific credentials.

# Helion Suite Installer 0.3.1

[Download](https://gethelion.app/en/downloads/#installer) the Linux installer for x86_64 or aarch64. It uses GTK 4, SVG icon support, curl and OpenSSL 3. Automatic updates require a systemd user session. The graphical installer follows the system locale for all 14 suite languages and defaults to English for unsupported locales. Run as your normal user.

## Verify and start

From this source directory, use the pinned [public key](release.pub) to verify the downloaded executable before opening it.

```sh
set -e
name=helion-installer-$(uname -m)
for file in "$name" "$name.sig"; do
  curl -fSso "$file" "https://gethelion.app/updates/v1/$file"
done
openssl pkeyutl -verify -pubin -inkey release.pub -rawin -in "$name" -sigfile "$name.sig"
chmod +x "$name"
./"$name"
```

Select any combination of Docs, Sheets, Slides, Notes and CLI. Leaving a previously managed app unchecked skips installation without uninstalling it. Flatpaks and standalone AppImages remain separate, so a second launcher can appear if you already use another distribution. RC59 is the first release with per-app controls. Check the release notes before using preview builds in production.

## Command line

```sh
./helion-installer-$(uname -m) --install docs sheets cli --auto
# Alternatively install the full suite
./helion-installer-$(uname -m) --install --all
manager="$HOME/.local/share/helion-suite-installer/helion-installer"
"$manager" --update
systemctl --user status helion-update.timer
journalctl --user -u helion-update.service
"$manager" --no-auto
```

In builds with the update panel, open **Settings → General** in each app. **Check for updates** reports the latest version without installing it or changing your preference. Automatic updates require Installer 0.2 or newer. If upgrading from 0.1, run installer 0.2 once and select your apps to upgrade the installed manager.

The persistent daily timer runs with up to 30 minutes of jitter. It checks only apps opted in to automatic updates. Turning off the last app disables the timer. The previous global setting is inherited by managed apps until the first preference change. Manual `--update` still includes every managed app. Use `--check Docs` to read a version, `--auto-status Docs` to inspect a preference, `--set-auto Docs managed` to enable a managed app and `--set-auto Docs off` to disable it.

For local builds in `~/.local/bin/helion-<app>` with the helper installed at the manager path above, opting in replaces that executable with a signed AppImage only when a newer semantic version is published. The first replacement keeps the original beside it with the suffix `.before-helion-update`. Standalone downloads elsewhere and Flatpak installations can check the catalog. Their package manager handles upgrades.
 The updater itself is upgraded by downloading a new installer. Apps already running use the new version after relaunch.

The client verifies the Ed25519 signature of the channel from gethelion.app and remembers the highest accepted serial. It compares local SHA-256 digests before downloading whole changed AppImages from the same host. Each package is staged and verified before an atomic rename. If an update fails, earlier successful installs remain. A user-level lock prevents concurrent installs.

To remove a managed app, remove its AppImage under `~/.local/share/helion-suite-installer/` and its corresponding `helion-managed-<app>.desktop` entry in `~/.local/share/applications/`. To remove the full installer, disable automatic updates first, remove the managed files and the two helion-update units in `~/.config/systemd/user/`, then run `systemctl --user daemon-reload`. Keep personal files and profiles.

## Terminal and MCP

Run the new installer once to add CLI support to an existing installation. Select CLI plus the applications you need. The launcher uses their AppImages for document operations. It is linked as `~/.local/bin/helion`, or `~/.local/bin/helion-suite-cli` if the first name is occupied. Existing commands are never overwritten. Use the printed path if your shell cannot find the command. `--check cli`, `--auto-status cli` and `--set-auto cli managed` work like the other components. See the [CLI guide](../docs/CLI.md).

## Build and test

```sh
cargo build --locked --release -p helion-installer
cargo test --locked --release -p helion-installer
```

Tests cover a signed catalog, rollback, tampering and same-size file corruption. The ARM64 CLI was smoke-tested under QEMU user emulation using host download tools. Native ARM desktop integration and timer scheduling still need hardware validation.

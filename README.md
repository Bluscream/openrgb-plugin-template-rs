<p align="center"><img src="docs/banner.png" alt="OpenRGB Rust plugin template" width="100%"></p>

<p align="center">
  <a href="https://github.com/Bluscream/openrgb-plugin-template-rs/releases/latest"><img src="https://img.shields.io/github/v/release/Bluscream/openrgb-plugin-template-rs" alt="Latest release"></a>
  <a href="https://github.com/Bluscream/openrgb-plugin-template-rs/releases"><img src="https://img.shields.io/github/downloads/Bluscream/openrgb-plugin-template-rs/total" alt="Downloads"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Bluscream/openrgb-plugin-template-rs" alt="Licence"></a>
  <a href="https://github.com/Bluscream/openrgb-plugin-template-rs/commits/main"><img src="https://img.shields.io/github/last-commit/Bluscream/openrgb-plugin-template-rs" alt="Last commit"></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Rust-2024_edition-CE422B?logo=rust" alt="Rust"></a>
  <a href="https://openrgb.org"><img src="https://img.shields.io/badge/OpenRGB_plugin_API-5-5B2C83" alt="OpenRGB plugin API 5"></a>
  <a href="#install"><img src="https://img.shields.io/badge/platform-Windows_x64_(Linux_pending)-0078D6" alt="Platform: Windows x64, Linux pending"></a>
</p>

# OpenRGB Rust plugin template

Starting point for an [OpenRGB](https://openrgb.org) plugin written in safe Rust with
[openrgb-plugin-rs](https://github.com/Bluscream/openrgb-plugin-rs). Click **Use this template** on
GitHub (name the new repository with an `-rs` suffix, e.g. `openrgb-my-plugin-rs`, so Rust
plugins are told apart from C++ ones), then rename:

1. `Cargo.toml`: package `name` and `[lib] name` (the plugin file is named after the latter; use
   `openrgb_<name>_plugin`, giving `openrgb_<name>_plugin.dll` / `libopenrgb_<name>_plugin.so`, and
   release it as `openrgb_<name>_plugin-windows-x64.zip`),
2. `build.rs`: the plugin id (unique among OpenRGB plugins) and display name,
3. `src/lib.rs`: `PluginInfo::new(<settings key>, <name>)` (end the name with "Rust Plugin", e.g.
   "My Rust Plugin"; OpenRGB keys profile data and the enabled flag by it), the tab label and the
   device names,
4. `tools/icon/logo.png`: your logo; `pwsh tools/icon/make-icon.ps1` regenerates `docs/icon.png`.

Snapshots are published as [releases](https://github.com/Bluscream/openrgb-plugin-template-rs/releases/latest),
with the template plugin built for Windows x64.

The template plugin adds a virtual 8-LED strip, logs colour changes made in OpenRGB, and has a tab
with a text field that is saved in OpenRGB's settings.

> [!NOTE]
> This project was written largely by AI coding agents (Anthropic's Claude) under the maintainer's direction and review. It builds and runs as shown below, but expect rough edges; issues and reports are welcome.

<details><summary><b>Click to show the screenshots</b></summary>

<table>
<tr><td width="50%" valign="top"><sub>Plugin tab</sub><br><b>The template tab</b><br><a href="docs/screenshots/tab-my-plugin.png"><img src="docs/screenshots/tab-my-plugin.png" alt="The template tab" width="100%"></a></td><td width="50%" valign="top"><sub>OpenRGB</sub><br><b>The plugin's entry in Settings > Plugins</b><br><a href="docs/screenshots/plugin-list.png"><img src="docs/screenshots/plugin-list.png" alt="The plugin's entry in Settings > Plugins" width="100%"></a></td></tr>
</table>

Regenerate with `pwsh tools/screenshots.ps1` after a release build. It runs a separate OpenRGB with a throwaway configuration and placeholder data (`tools/screenshots/`), so nothing personal shows up.

</details>

## Install

The template's own plugin, from the latest release (Windows x64 builds only so far; on other systems the script
says so and stops):

```powershell
# PowerShell (Windows PowerShell 5.1 or PowerShell 7)
irm https://raw.githubusercontent.com/Bluscream/openrgb-plugin-template-rs/main/tools/install.ps1 | iex
```

```sh
# sh (Git Bash / MSYS2 on Windows; Linux and macOS once builds exist)
curl -fsSL https://raw.githubusercontent.com/Bluscream/openrgb-plugin-template-rs/main/tools/install.sh | sh
```

The scripts verify the download against the release's `SHA256SUMS` and copy the DLL into OpenRGB's
plugins folder (`%APPDATA%\OpenRGB\plugins`, elsewhere `$XDG_CONFIG_HOME/OpenRGB/plugins` or
`~/.config/OpenRGB/plugins`). If OpenRGB is running they ask whether to restart it (default no;
it is closed gracefully, then started again with the same arguments). Options:

| PowerShell | sh | Environment | Effect |
|---|---|---|---|
| `-PluginsDir <dir>` | `--plugins-dir <dir>` | `OPENRGB_PLUGINS_DIR` | install into another folder |
| `-Yes` | `--yes` | `OPENRGB_RESTART=yes` | restart a running OpenRGB without asking |
| `-NoRestart` | `--no-restart` | `OPENRGB_RESTART=no` | never restart; only warn |

Options with the one-liners: `& ([scriptblock]::Create((irm <url>))) -Yes` and
`curl -fsSL <url> | sh -s -- --yes`. Without a terminal (CI, no `/dev/tty`) they never ask.

Or by hand: copy `openrgb_my_plugin.dll` from
[openrgb_my_plugin-windows-x64.zip](https://github.com/Bluscream/openrgb-plugin-template-rs/releases/latest/download/openrgb_my_plugin-windows-x64.zip)
into the plugins folder.

In a plugin made from this template, change the repository, DLL and asset names at the top of
`tools/install.ps1` and `tools/install.sh`.

## Profiles

Tick the plugin under "Include In Profile" when saving an OpenRGB profile and the saved
greeting goes into the profile as `{"version":1,"greeting":"..."}`; loading the profile shows it
in the tab and saves it as the plugin setting. Profiles without plugin data, from another
version or edited into something invalid are ignored with a log line. `src/profile.rs` is the
example to copy: keep credentials and connection details out of profiles (this one only stores
the greeting).

## Build

Needs the MSVC Rust toolchain on Windows (GCC/Clang on Linux) and **Qt 6 matching your OpenRGB**
(official OpenRGB 1.1 for Windows: Qt 6.8.3, `win64_msvc2022_64`):

```sh
QMAKE=/path/to/Qt/6.8.3/<kit>/bin/qmake cargo build --release
```

Copy `target/release/openrgb_my_plugin.dll` (Linux: `libopenrgb_my_plugin.so`) into
`%APPDATA%\OpenRGB\plugins` (Linux: `~/.config/OpenRGB/plugins`) and restart OpenRGB.

Check before committing: `cargo fmt --check`, `cargo clippy --all-targets` (pedantic).

## Logos and trademarks

The plugin icon (`docs/icon.png`, regenerated by `tools/icon/make-icon.ps1`) combines:

- The OpenRGB logo (256 px image of `qt/OpenRGB.ico` from [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB), GPL-2.0), unmodified apart from scaling. It belongs to the OpenRGB project and is used here only to identify what the plugin is for. Replace `tools/icon/logo.png` with your own logo and rerun the script.
- The [Rust logo](https://github.com/rust-lang/rust-artwork/tree/master/logo) (`rust-logo.svg`) by the Rust Foundation, licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/); changed: recoloured to Rust orange (#CE422B), rotated and scaled (`tools/icon/make-badge.ps1`). Rust and the Rust logo are trademarks of the Rust Foundation; this project is not official or endorsed by the Rust Project.

## License

The source is [0BSD](LICENSE): use it for anything, no attribution needed. The logos in `tools/icon` and `docs/icon.png` keep their own licences (see *Logos and trademarks*).

Built plugins are a different matter: the DLL / .so links OpenRGB's GPL-2.0-or-later plugin interface (vendored in [openrgb-plugin-rs](https://github.com/Bluscream/openrgb-plugin-rs)) and Qt (LGPL-3.0), and is loaded into OpenRGB (GPL-2.0-or-later). Whoever distributes a built plugin should treat the binary as GPL-2.0-or-later and comply with the Qt licence. This is a summary, not legal advice.

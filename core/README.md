**English** · [Español](README.es.md)

# Helion Core

Settings → Styles switches between compact controls and the GTK ribbon. The [CLI guide](https://github.com/exo273/helion-suite/blob/main/docs/CLI.md) covers headless commands, templates, printing and MCP.

Shared Rust library for [Notes](https://github.com/exo273/helion-notes), [Docs](https://github.com/exo273/helion-docs), [Slides](https://github.com/exo273/helion-slides) and [Sheets](https://github.com/exo273/helion-sheets). Each app builds against a pinned revision. No Helion account or background service is required.

## Settings

Docs, Slides and Sheets open Home when launched without a file. Click the app logo to return to Home. Each app supplies its own templates and tracks up to 12 recent files. Under **Home → Settings** you can skip Home on startup, select a printer, set grayscale and duplex preferences, and configure Nextcloud and MCP. Printer support varies by device.

Notes has its own **Settings** window. **General** contains appearance, language, icons, spelling and Nextcloud. **Chat and agents** manages the preferred provider and read access for the active space.

## Chat and files

- Codex, Kiro Crew and Gemini use locally installed CLIs. Hermes, DeepSeek and compatible Chat Completions services use libsoup. Claude Desktop, Cursor and Antigravity use manual paste from the clipboard. API keys entered in chat stay out of saved profiles.
- Save a document before linking it to a synced folder or an HTTPS WebDAV URL. Choose an existing folder and keep credentials out of the URL. GVfs handles mounting. Saving the folder preference alone does not upload files.
- Linked files are checked every minute while their window is open. Uploads use ETags and comparisons use SHA-256. Review downloaded changes separately before deciding which copy to keep. Helion does not merge binary files. Notes synchronizes by space.
- Settings live under `$XDG_CONFIG_HOME/helion-core`. Local copies in `$XDG_DATA_HOME/helion-core/history` do not expire automatically.

## MCP over stdio

Read access is off by default. Once enabled, other clients running under the same user account can read shared content. Suggestions require additional permission and approval in the editor. Slides exposes visible text boxes and tables and excludes speaker notes. Notes exposes `helion_search` and `helion_read` for shared spaces. Window identifiers expire when the window closes.

Use absolute executable paths if the client does not inherit the desktop PATH.

```json
{"mcpServers":{
  "helion-notes":{"command":"helion-notes","args":["--mcp"]},
  "helion-docs":{"command":"helion-docs","args":["--mcp"]},
  "helion-slides":{"command":"helion-slides","args":["--mcp"]},
  "helion-sheets":{"command":"helion-sheets","args":["--mcp"]}
}}
```

## Development

Use Rust 2024, GTK 4.12 or newer, libsoup 3 and D-Bus. Arch Linux packages include rust, base-devel, pkgconf, gtk4 and libsoup3. WebDAV requires the GVfs DAV backend.

```sh
cargo test --locked
dbus-run-session -- xvfb-run -a cargo test --locked desktop_permissions -- --ignored
```

To integrate another editor, implement the path, read and undoable insertion callbacks for `panel::Document`. Reset the connection when the active file changes. Dispatch `--mcp` to `mcp::desktop` before starting the GUI.

<div align="center">
  <img src="helion-notes.svg" width="80" alt="">
  <h1>Helion Notes</h1>
  <p><strong>Notes · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Download · 1.0.0-rc.58](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [What’s new](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-notes/issues) · Markdown · PDF

<p align="center"><a href="README.es.md">Español</a> · <strong>English</strong> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

**RC58**

The editor keeps Insert, Format, Style and Info in the side panel. Choose the ribbon for labeled icons. Use the CLI to inspect a library and export individual notes.

![Helion Notes · Formatting and color controls beside the welcome note](docs/ribbon/notes.en.png)

<p><a href="#install">Installation</a> · <a href="#language">Language and spelling</a> · <a href="#start">Getting started</a> · <a href="#study">Study</a> · <a href="#sync">Nextcloud</a> · <a href="#chat">Chat and agents</a> · <a href="#shortcuts">Keyboard shortcuts</a></p>

Write in blocks, link pages and turn notes into flashcards. Your library stays on your computer.

Write, search, manage tasks, review cards and export to PDF offline without an account. Sync and AI features are optional.

[Editable example · MD](showcase/en/notes.md) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/en/dark/notes.webp">
  <img src="showcase/en/light/notes.webp" width="100%" alt="Notebooks with illustrated covers">
</picture>

### AppImage · Flatpak

Release candidate. Work on copies of your files.

**AppImage** · Allow execution in file properties, then double-click the file.

**Flatpak** · Helion Notes · GNOME 51

```sh
flatpak install --user ./Helion-Notes-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 is installed separately if needed. Sandboxing may restrict local agents and shared folders. If you received a TAR archive, extract it first.

<a name="install"></a>

## Installation

Close the application and back up your library before upgrading. Never overwrite an existing library. Check your notes before reconnecting to Nextcloud.

<a name="build"></a>

### Build from source

Install a C compiler and the following development packages. Graphviz is optional for simple diagrams.

Git · Rust 2024 + Cargo · `pkg-config` · GTK ≥ 4.12 · libadwaita ≥ 1.5 · GtkSourceView 5 · WebKitGTK 6 · Hunspell 1.7 · libsoup 3

On Arch Linux or CachyOS, use the command below. Skip the Rust package if you already use rustup.

```bash
sudo pacman -S --needed base-devel git rust gtk4 libadwaita gtksourceview5 webkitgtk-6.0 libsoup3 graphviz hunspell hunspell-es_es hunspell-en_us
```

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

```bash
git clone https://github.com/exo273/helion-notes.git
cd helion-notes
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-notes" ./helion-notes
./instalar.sh
```

Open the application from the desktop menu. The installer adds the launcher, icon and editor resources to your user profile. The web components are already built.

`~/.local/bin/helion-notes`

<a name="package"></a>

### Prebuilt package

Install the runtime libraries listed above. Extract the archive and run the installer inside the application folder. Only the prebuilt package contains the executable.

CachyOS x86-64 · `cd HelionNotes` → `./instalar.sh`

To upgrade from source, close the application, back up your data and run the following commands.

```bash
git pull --ff-only
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-notes" ./helion-notes
./instalar.sh
```

<a name="language"></a>

## Language and spelling

English is the default language. Use the button on the top bar to choose from the fourteen languages listed above. Apply the change and restart the application. Your notes remain unchanged.

**Settings → General** → Interface language → Apply

**Settings → General** → Check spelling → Writing language

The writing language changes immediately and is independent of the interface. Right-click an underlined word to correct it, ignore it temporarily or add it to your dictionary.

The offline spelling checker skips code, links and email addresses. It checks the body of the note for spelling only.

Install the dictionaries you need. You can use system dictionaries or those included with ONLYOFFICE. For additional languages, put both UTF-8 dictionary files in the folder below and restart.

Hunspell 1.7 · Debian `libhunspell-dev` · `~/.local/share/helion-notes/dictionaries/` → `es_ES.aff` + `es_ES.dic`

<a name="start"></a>

## Getting started

Run this command after installation to explore a separate sample library.

```bash
~/.local/bin/helion-ejemplos
```

Try the table, gallery and Kanban views in the first example. Edit a block in the second example to see its source. Launch the application normally to return to your own notes.

**Estudio de color** · **Taller de diagramas**

<a name="book"></a>

### Your first notebook

1. Choose a space or create one to separate work and study.

2. Create a page, enter a title and press Enter. In the information panel, assign a notebook name. Pages with the same notebook name appear together.

3. Type a slash on a blank line to create a subpage or a card with a preview. Use the parent page shortcut to go back.

4. Open the style panel and choose an illustration or a local image for the notebook cover.

5. Return to the library and open your notebooks. The application remembers your choice of grid or list view.

**Ctrl+N** → New page · `/` → Page or card · **Alt+↑** → Parent page · **Ctrl+H** → Notebooks

**Edit space**

Search icons… · Office · Law · Scales · Medicine · Engineering · Arts and media · [Lucide](icons/LICENSE-Lucide)

Click the pencil next to a space to change its name or icon. Before deleting a space, Helion saves a local backup of the library. The remote name stays the same.

`antes-eliminar-espacio-*.json`

![Your first notebook](docs/cuadernos.png)

<a name="write"></a>

## Writing and organizing

Open pages in tabs, mark favorites and view tasks for the current space. The sidebar shows subpages and headings. Quick search covers titles, notebooks and page content.

`[[` → **Enter** · **Ctrl+🖱** · **Ctrl+K**

Type two opening square brackets, choose a page and press Enter. Hold Ctrl and click the link to open it. Links survive title changes. Only subpages and cards belong to the page hierarchy in the PDF.

Drag the handle in the margin to move a block. Click it to insert, duplicate, reorder or delete blocks. Advanced formatting options let you turn a paragraph into a page or card.

`-` · `1.` · `[]` · `#` · `##` · `###` · `>`

Type a list marker followed by a space. Press Enter to continue the list or Tab to change the level. Use one to three hash signs for headings or a greater-than sign for a quotation. Enter the text and press Enter.

Select text to display the floating toolbar. Use the right panel to adjust alignment, indentation, text color and highlighting. Paragraph decorations have their own colors.

Focus · Block · Frame · Line

Choose a light or dark interface or follow the system theme. Each page has its own font, spacing and background. Choose from twelve themes or save your own combination of paper, border, text and background colors.

Drag the cover to adjust the crop. Zoom ranges from 100% to 250%.

![Writing and organizing](docs/decoraciones.png)

![Tables, collections and technical content](docs/kanban.png)

<a name="tools"></a>

### Tables, collections and technical content

- **Table · TSV** — Edit cells, sort columns, move rows and paste tabular data from Calc. Tables support up to 200 rows and 24 columns of plain text without spreadsheet formulas.

- **Collection · Kanban** — Switch between table, gallery and Kanban views of the same records. Drag cards between columns to change their status.

- **Code · GtkSourceView** — Use line numbers, automatic indentation and syntax highlighting.

- **Graphviz · Mermaid** — Create simple diagrams and export them as SVG or edit Mermaid diagrams.

- **Math · TeX / MathJax** — Preview mathematical expressions. Full LaTeX documents are not supported.

- **Whiteboard · Excalidraw** — Keep the editable drawing alongside its preview.

- **Images and files · PNG, JPEG, `.mmd`, `.mermaid`, `.tex`, `.excalidraw`** — Import images or editable source files up to 32 MiB.

The web editors run locally. Save the block to refresh its preview. Photos are stored as PNG images with a maximum size of 1600 × 1200 pixels. Keep the originals for full resolution.

<a name="study"></a>

## Study

<a name="cards"></a>

### Flashcards and spaced repetition

Open a page and create a question and answer. You can select text first to use it as the answer. Cards are linked to their source page and grouped by space. You can edit or delete them later.

Reveal the answer and rate how hard it was to remember. The first review uses the intervals below. Later intervals depend on your previous rating. Progress is saved locally and review works without AI.

Again | Hard | Good | Easy
--- | --- | --- | ---
10 min | 24 h | 48 h | 96 h

<a name="ai"></a>

### Study and writing assistant

1. Open the assistant from the selection toolbar or study panel.

2. Choose a selection, page or notebook. Request a summary, outline, questions, flashcards, writing help or a custom task.

3. Review the sources before sending. Reduce the scope if you exceed 50,000 characters.

4. Check the response and citations. Edit the result before saving it.

A new note links back to the sources. Replacing a selection saves a version first and inserts plain text. To save flashcards, put one question and answer on each line separated by a vertical bar.

> [!IMPORTANT]
> Sending sources shares their text with the chosen provider even if the space is not shared via MCP. Images and deleted pages are excluded. Changing the task, scope or provider clears the draft.

<a name="export"></a>

## Export

- **PDF · Ctrl+P** — Export the current page with its visible subpages and cards in order. The document includes the optional cover, selectable text, decorations, images, tables and previews.

- **HTML** — Export just the current page with basic formatting, tables, decorations and static previews. The cover and child pages are excluded.

PDF files are generated locally on white A4 pages. Documents with subpages include a clickable index, nested bookmarks and links back to the index or parent page. Open a subpage first to export just that branch.

<a name="sync"></a>

## Nextcloud

1. **Settings → General** → **Nextcloud**

2. Choose a folder synced by the desktop client or paste the HTTPS address of an existing WebDAV folder. GNOME handles authentication through GVfs. Keep credentials out of the address.

3. Sync now. On the second computer, create an empty space with the same name, choose the same folder and sync again.

4. Automatic sync checks for changes on startup, after edits and every minute while the application is open. Return to the library to apply downloads.

`Helion-<espacio>.json`

Each space has one file containing pages, trash, embedded images and editable blocks. External covers, flashcards, local history, desktop settings and MCP permissions are excluded.

Conflicts pause automatic sync for that space. Sync manually to compare pages. Download a copy or choose which version of the entire space to keep. The other version goes into a separate local space. Simultaneous edits are not merged.

<a name="chat"></a>

## Chat and agents

Use **Settings → Chat and agents** to set the default provider, edit custom endpoints and manage MCP access for the active space. Enter temporary API keys in the chat window.

Choose a provider to chat, attach the current page as text or query a shared space. The last 16,000 characters of conversation provide context even when you switch modes. Clear the chat to start over.

- **Codex · `codex exec`** — Uses the local command line session in temporary read-only mode with shell access and web search disabled.

- **Kiro Crew · `kirocrew chat -m -`** — Uses the session, tools and permissions of the installed agent.

- **Claude Desktop · Antigravity · Cursor** — Copy the message and open the client. Paste and review the message before sending it. Paste the reply back into the assistant to edit it.

- **Hermes Agent · `http://127.0.0.1:8642/v1` · `hermes-agent`** — Start the API server and check the default address and model.

- **DeepSeek · `DEEPSEEK_API_KEY`** — Enter an API key or use the environment variable. Charges may apply.

- **Custom · Chat Completions** — Enter the base address, model and optional key. Use HTTPS for remote connections.

Keys entered in the window are discarded when you close it or change providers. Only the address and model are saved. The server must support tool calls or have its own MCP connection to use tools.

<a name="mcp"></a>

### Read-only MCP server

The two tools use standard input and output. They exclude deleted pages and return text without image data.

`helion_search` · `helion_read` · **Settings → Chat and agents** → **Share this space via MCP**

Review the script before running it after installation. It modifies the configuration of detected clients. Restart those clients afterwards.

Python 3 · [`./conectar-agentes.py`](conectar-agentes.py) · Codex, Claude Desktop, Cursor, Antigravity, Kiro

For manual configuration, replace the example path with your absolute executable path and adapt the settings to your client.

```json
{
  "mcpServers": {
    "helion": {
      "command": "/home/usuario/.local/bin/helion-notes",
      "args": ["--mcp"]
    }
  }
}
```

> [!IMPORTANT]
> Enable sharing only for spaces you want agents to read. External clients can query all enabled spaces. Turning off sharing stops future requests. Previously shared content may remain in the agent history. These permissions apply only to the tools provided by this application.

<a name="data"></a>

## Data and recovery

All spaces share one local library. Close the application and copy the entire data folder to another device. Back up external cover images separately because they are referenced by path. The application does not encrypt these files. Store your backups in a private location.

`${XDG_DATA_HOME:-$HOME/.local/share}/helion-notes/`

- **`documentos.json`** — Spaces, pages, blocks, embedded images and previews.

- **`recuperacion.json`** — Local recovery copy offered when the main file is missing or damaged.

- **`versiones/`** — Up to 30 automatic and manual versions per page.

- **`fichas.json`** — Questions, answers and review dates. Cards from deleted pages may remain.

- **`antes-nextcloud-*`** — Local copies made before importing from Nextcloud.

- **`words/`** — Personal dictionaries for each writing language.

- **`~/.config/helion-notes/language.json`** — Interface language and spelling preferences.

Save a version in the information panel. In the version history, choose a date to open a copy or restore the previous content and design. The page stays in its current location.

<a name="shortcuts"></a>

## Keyboard shortcuts

Action | Keys
--- | ---
New page · Save · Documents | Ctrl+N · Ctrl+S · Ctrl+H
Search your notes · Open page | Ctrl+F · Ctrl+K
Documents · Format | Ctrl+L · Ctrl+R
Next · Previous · Close tab | Ctrl+Tab · Ctrl+Shift+Tab · Ctrl+W
Parent page | Alt+↑
Insert | Ctrl+Space · `/`
Link page · Open page | `[[` · Ctrl+🖱
Bold · Italic · Underline | Ctrl+B · Ctrl+I · Ctrl+U
Increase indent · Decrease indent | Tab · Shift+Tab
Task | Ctrl+Enter
Move block up · Move block down | Alt+Shift+↑ · Alt+Shift+↓
Undo · Redo | Ctrl+Z · Ctrl+Y
Export to PDF | Ctrl+P

<a name="dev"></a>

## Development

Run the formatting checks, tests and sample application from the project root.

```bash
cargo fmt --check
cargo test --locked
HELION_EJEMPLOS=1 cargo run --locked
```

Only install Node.js and npm if you want to rebuild the web components.

```bash
cd engines
npm ci
bash prepare.sh
```

[src/](src/) · [engines/](engines/) · [Spanish manual](LEEME.md) · [Licenses](engines/licenses/)

## Repositories

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.md) · [Helion Core](vendor/helion-core/)

How does Helion handle your files? Start with the samples. If something changes, share your version, distribution and steps to reproduce it with fictional data.

[GitHub Issues](https://github.com/exo273/helion-notes/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-notes.svg) · [Sticker](helion-notes-sticker.svg)

## Verify the signature

Download the package and its .sigstore.json file to the same folder. Before opening it, run Cosign 3 with the exact package name. Proceed only if you see `Verified OK`.

```sh
file='Helion-Notes-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-notes/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## License

Helion Suite is released under **AGPL-3.0** to keep it open over time, including in the cloud. If you distribute a modified version, retain the license and provide the corresponding source. If you run a modified version as a network service, offer that source free of charge to everyone who interacts with it remotely. Your documents (XLSX, DOCX, PDF, etc.) remain yours. Using the apps does not put them under the AGPL.

*Third-party components retain their original licenses.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)

# RustForge

RustForge is a Windows desktop application for administering Rust Dedicated Server. A Rust backend owns processes, WebRCON sessions, credentials, files, and schedules. Tauri 2 displays a small Vite frontend in WebView2.

## Build on Windows

Install [Node.js 22 or newer](https://nodejs.org/), [Rust via rustup](https://rustup.rs/) with the stable MSVC toolchain, and Visual Studio 2022 Build Tools with the **Desktop development with C++** workload and a Windows SDK. Install the WebView2 Evergreen Runtime if Windows does not already provide it. See the [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/#windows).

Open a fresh PowerShell window in the project directory. Run the desktop development and build commands from `apps/desktop`.

```powershell
Set-Location apps/desktop
npm.cmd ci
npm.cmd run tauri -- dev
```

Build the release executable and NSIS installer.

```powershell
npm.cmd run tauri -- build -- --locked
```

Cargo places build output in the workspace root. The executable is `target/release/rustforge.exe` and the installer is under `target/release/bundle/nsis/`. To build the executable alone, use `npm.cmd run tauri -- build --no-bundle -- --locked` from `apps/desktop`.

Run the frontend build, Rust formatting check, and Rust type check independently from the workspace root.

```powershell
npm.cmd --prefix apps/desktop run build
cargo fmt --all -- --check
cargo check --workspace --locked
```

## Connect an instance

- **Local server** uses a dedicated folder and distinct ports. Leave the folder blank to assign one automatically under application data. Choose **Refresh from Steam** to discover the branches published for app 258550. The form displays build IDs, update dates, and compatible framework packages. For a private branch missing from anonymous Steam metadata, select **Enter a custom or private branch** and supply its exact name and beta password. Choose **Save, install and start** for the complete setup or **Save instance** to install later.
- **Remote WebRCON** connects to a running Rust server with `+rcon.web 1`. Supply the WebSocket origin and password. Use WSS through a trusted reverse proxy or reach a private WebRCON socket through a VPN.
- **RSM Web** connects to an existing installation. Supply its HTTPS origin, a scoped API key from RSM Web's developer settings, and an optional PEM CA certificate for privately issued certificates. The API workspace exposes the documented endpoints, inputs, and responses. RSM Web enforces the key's module permissions.

Use **Files & config** to edit files within the local server folder. The launcher creates `server/<identity>/cfg/` on first start. After that, create `server/<identity>/cfg/server.cfg` in the file editor if it is absent. RustForge preserves file data during profile edits. Use **Manage by Steam ID** under **Players** to set native roles or framework permissions. Use **Live console** to inspect the server's response to each command.

RustForge saves profiles and notes in the application data directory and credentials in the OS credential store. Local server processes use the current user account. Stop local instances before closing RustForge. The local scheduler runs while RustForge is open. RustForge stores backups and recoverable wipe files in the instance folder.

The branch chooser uses its last successful Steam response when refresh fails. On initial setup, it offers built-in Public and Staging choices. Leave the SteamCMD executable blank to use Valve's Windows package. The local WebRCON endpoint binds to loopback. Use **Live console** to view download output and start the server.

In **World**, choose **Vanilla procedural**, **Procedural · sparse infrastructure**, or **Custom map URL**. The sparse preset uses Rust's procedural generation configuration to reduce roads and rails. Choose a fresh seed or wipe the previous world when changing generation presets. Custom maps require a direct HTTPS URL. Set the optional bind IPv4 address to `127.0.0.1` for local verification.

## Server workspaces

- **Overview** shows kills and deaths received from the bundled RustForgePlayers telemetry plugin. Open the console, map, chat, or maintenance from the dashboard. **App settings** stores the local theme, accent, and language. English and Russian translations are in `apps/desktop/src/i18n/locales/`.
- **Plugins** installs or repairs Oxide and Carbon while the local server is stopped. Browse uMod and ReMod, import a public GitHub script or a local `.cs` file, and manage the installed scripts and their JSON configuration. Framework installation also installs RustForgePlayers for the overview and Players workspace.
- **World map** renders the generated `.map` file. For a direct WebRCON profile, enter the HTTPS URL of that server's current map. Select a live player marker to open the player's profile, statistics and history in a separate window. Activity layers show sampled player, cargo, patrol helicopter, and Bradley positions. The heatmap uses up to an hour of recent samples from the current RustForge session.
- **Analytics** shows visits, daily unique players, peak concurrent players, play time, session durations and the most active players per instance. Choose a 7-, 30- or 90-day window. RustForge reads a fresh snapshot on entry, instance changes or period changes. Day boundaries follow the computer's time zone.
- **Chat log** filters and exports the messages collected from WebRCON. Enable background activity in the profile to keep collecting when the map and chat are closed.
- **Maintenance** lists schedules and their persistent run history. Local servers support world snapshots and full server-data backups. A backup gracefully stops and restarts a running instance. RustForge checks the archive before publishing it and keeps ten generated backups per scope. A missed wipe requires approval. An interrupted wipe or restore offers Continue and Roll back from the saved file plan.
- **Remote lifecycle** uses a direct WebRCON profile plus Windows OpenSSH to start, stop, or restart a Linux systemd service. Add the host to the OpenSSH known-hosts file, configure key authentication, and grant the login permission to manage the selected unit through non-interactive sudo. Scheduled restarts use the same connection. A remote host's systemd policy owns crash recovery.
- **Local crash recovery** is an opt-in per profile. RustForge retries unexpected exits with a bounded backoff. A normal stop cancels recovery, and the stored running intent allows supervised instances to recover after reopening RustForge.

## Project knowledge

- [Feature comparison and API coverage](docs/capabilities.md)
- [Architecture and operational limits](docs/architecture.md)
- [Graphify report](graphify-out/GRAPH_REPORT.md), [GraphRAG data](graphify-out/graph.json), and [interactive knowledge graph](graphify-out/graph.html)

Install Graphify with `uv tool install graphifyy`. Query the committed graph with `graphify query "How does RustForge install and launch a local server?"`. Use `graphify update .` for incremental code extraction. Use the Graphify skill workflow to refresh semantic links when documentation changes.

Refresh the endpoint catalog from [RSM Web's API reference](https://rustservermanager.com/docs/api.html).

```powershell
curl.exe -fsSL https://rustservermanager.com/docs/api.html -o rustforge-api-source.tmp
python scripts/import-rsm-api.py rustforge-api-source.tmp
Remove-Item -LiteralPath rustforge-api-source.tmp
```

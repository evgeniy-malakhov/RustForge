# Capability comparison

The desktop release has three connection modes. **Local** owns server processes and files. **WebRCON** operates a running server through Facepunch's WebSocket protocol. **RSM Web** delegates to a separate RSM Web host. The endpoint catalog contains all 165 entries in the published key-authenticated reference as of December 11, 2026. Entries provide the method, path, module, access level, and available parameter hints. API operations use a generic request and response interface.

| RSM Web module | RustForge Local or WebRCON | RSM Web connection |
| --- | --- | --- |
| Dashboard | Responsive overview for server metrics and a live feed of kills and deaths from RustForgePlayers. Shortcuts open map, chat, maintenance, and console workspaces. | Status, metrics and dashboard endpoints |
| Console and controls | Detached console, search, export, command history, world save, local lifecycle and force stop. Direct remote profiles can use OpenSSH and systemd for lifecycle operations. | Console and lifecycle requests; status polling |
| Install and update | SteamCMD app 258550, live and cached branch catalog, manual private branch entry, beta password, validation, cancel and live output | Branch and build metadata, install, repair and cancellation endpoints |
| Configuration | Launch settings and text editing of `server.cfg`; runtime ConVars through the console | Config reads/writes and settings endpoints |
| Files | Browse, edit with stale-content detection, upload, download, copy, move, trash, mkdir and extract ZIP | RSM host file operations and documented archive downloads |
| Automation | Interval-based WebRCON commands and per-instance one-time, daily, or weekly lifecycle jobs. Local profiles can recover from unexpected exits with bounded retries. | Full documented automation operation set |
| Wipes | Immediate and scheduled map or map-plus-blueprint wipes, local archives and world restore | Wipe settings, map lists, history and execution endpoints |
| Instances | Multiple profiles, group start/stop/install, automatic dedicated roots, port validation and a save-install-start action | Separate API profiles per origin |
| Manager updates | Versioned executable and NSIS installer | RSM Web's own app-update operations |
| Players and moderation | Searchable observed roster, player profiles, sessions, moderation and saved loadouts. The optional server plugin adds combat, queue/loading events, timed mutes, public chat, demo filenames and in-game staff audit. Steam and IPinfo lookups use operator-provided keys. | Online/offline player data, moderation, history, permissions and events where the RSM host provides them |
| Demos | Provider endpoints through RSM Web | Recording lifecycle and downloads |
| Live map | Dedicated window renders generated Rust terrain and routes. Direct WebRCON can use an HTTPS map URL. Live overlays and heatmaps show sampled positions of players, cargo, patrol helicopters, and Bradley. | Coordinate and overlay data exposed to keys |
| Chat logs | Dedicated searchable window with channel filters, persisted WebRCON messages, and text export | Documented history and filter endpoints |
| Reports | Provider endpoints through RSM Web | Report inbox, updates and attachments exposed to keys |
| Teams and clans | Provider endpoints through RSM Web | Team and clan inspection and management endpoints |
| Leaderboard | Provider endpoints through RSM Web | Combat leaderboard endpoints |
| Mod framework | Install, switch or repair from Plugins and Install & mods. Windows Oxide supports public and Windows Carbon supports public/staging. | Framework switching, version and configuration endpoints |
| Plugins | uMod and ReMod catalogs, GitHub and local `.cs` import, installed versions, reload, enable, disable, remove to trash, and validated JSON editing | Installed plugins, updates, uMod and Codefling catalog and install operations |
| Discord | Provider endpoints through RSM Web | RSM host bot settings and operations exposed to keys |
| Users | Rust native owner/moderator and plugin roles | Per-module API key enforcement by RSM Web |
| Notes | Per-instance Markdown editor and export | RSM notes endpoints |
| Developer API | Tauri IPC commands from the desktop frontend | Catalog and direct HTTPS requests using a supplied API key |

## Remaining differences

Standalone work remains for report ingestion, demo playback, Discord relay, account administration, independently hosted scheduling, unattended updates, a public HTTP API, cloning, shared installations, and remote world-file operations. Live map activity is session-scoped, based on WebRCON sampling, and subject to the server's game version and available entities. RustForge stores its interface theme, accent, and English or Russian language on the local machine.

RSM Web documents browser-session requirements for RSM account sign-in, session and API key administration, RSM users/groups, select live streams, and the live map image. A bearer key cannot access these routes. RSM Web modules backed by its server mod require that installation to be operational. A working RSM Web host and API key are required to exercise the connected modules.

## Sources

- [RSM Web feature list](https://rustservermanager.com/features.html)
- [RSM Web API reference and key restrictions](https://rustservermanager.com/docs/api.html#not-for-keys)
- [Historical RSM FMX repository](https://github.com/AdriaanBoshoff/Rust-Server-Manager-FMX)
- [Facepunch dedicated server setup](https://wiki.facepunch.com/rust/Creating-a-server)
- [Facepunch WebRCON](https://github.com/Facepunch/webrcon)
- [Facepunch console commands](https://wiki.facepunch.com/rust/useful_commands)
- [Facepunch world map format](https://wiki.facepunch.com/rust/Map_Data)
- [Facepunch procedural generation configuration](https://wiki.facepunch.com/rust/procedural_generation_customization)
- [Carbon Windows installation](https://carbonmod.gg/owners/installing-carbon)
- [Oxide Rust releases](https://github.com/OxideMod/Oxide.Rust/releases)

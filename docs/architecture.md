# Architecture and operations

## Cargo workspace

| Location | Responsibility |
| --- | --- |
| `apps/desktop/src` | Desktop routes, shared UI controls, and the instance creation and editing feature in `features/instances` |
| `apps/desktop/src-tauri` | Tauri startup and IPC, application state, server maintenance orchestration, and background scheduling |
| `crates/core` | Profile shape, URL and launch-setting validation, and shared result types |
| `crates/storage` | Atomic workspace persistence, OS keyring, scoped files, archive operations, and recoverable wipes |
| `crates/process` | Managed child-process registry, process command setup, and bounded output capture |
| `crates/steamcmd` | Valve tool bootstrap, Rust app metadata and branch parsing, and installer command construction |
| `crates/plugins` | Oxide and Carbon release selection, branch compatibility, and package downloads |
| `crates/rcon` | Persistent WebRCON sessions, command correlation, event delivery, and bounds on queues and frames |
| `crates/api` | RSM Web HTTPS requests, custom CA handling, upload and response limits, and HTTP download helpers |
| `crates/metrics` | Local CPU, memory, uptime, and disk sampling |
| `crates/scheduler` | Recurrence model and due-time calculations |
| `crates/map` | Bounded Rust map decoding and raster rendering of elevation and routes |

The reusable crates build independently of Tauri. Desktop orchestration connects these crates through IPC and supplies the log sink and credentials at the platform boundary. Main and detached windows share the same backend. The frontend has independent profile, server-tool and preference modules with English and Russian JSON dictionaries. The single-instance plugin focuses the existing application on a second launch.

## Branch and installation flow

The profile editor requests the cached catalog through the `branch_catalog` command. An explicit refresh runs SteamCMD's `app_info_print 258550` after anonymous login and extracts the branch table. The catalog stores the last successful result in the desktop application data directory. Branch metadata includes a build ID, update time, and password requirement where Steam supplies them.

The plugin crate defines the supported release combinations for the form and the installer. Public supports Windows Oxide and Carbon, Staging supports Windows Carbon, and other branches can install Vanilla. A branch password is used only for the selected non-public branch. The Tauri runtime serializes SteamCMD work so metadata requests and installations can share the same tool directory.

The instance form can leave the server root blank. The backend assigns `servers/<instance UUID>` under application data and generates a local WebRCON credential. A single form action can save the profile, download the server and start it. The maintenance marker tracks interrupted installations. The framework manifest identifies overlay files to move aside before validating Steam files, and the installed framework marker records which overlay was applied. File operations scope paths to the instance root, detect stale text edits, and refuse linked path components. Wipes back up world files before moving them into the instance trash.

## Launch contract and console output

RustForge calls SteamCMD with the instance directory, anonymous login, app 258550, the selected beta branch, and `validate`. Explicitly passing `-beta public` switches a previously installed beta back to the public branch. When an installation manifest is present, startup checks its completed state and mounted branch before launching.

RustDedicated starts directly in the instance directory. The launcher passes its identity, hostname, player limit, level and either procedural seed/size or a custom map URL. Game and query ports are distinct UDP sockets. Local WebRCON uses its own loopback TCP endpoint. These settings follow [Facepunch's dedicated server guide](https://wiki.facepunch.com/rust/Creating-a-server). Ferrite is published on the [new-engine Steam branch](https://rust.facepunch.com/news/skin-deep).

RustForge starts Windows child processes with `CREATE_NO_WINDOW`. RustDedicated receives `-batchmode -nographics -noconsole -logfile -`, so it runs without interactive console input and sends output to the pipes. The desktop opens its embedded console after a manual start, restart, or installation. A local instance transitions to Online after the current process logs its startup completion and WebRCON reports a positive frame rate.

The desktop captures stdout and stderr from the first line. It redacts the WebRCON password, keeps an interactive history, and archives server process output in two rotating 8 MiB files per instance under app data. **Export server output** includes both retained files. **Export console history** includes the in-memory sources, including SteamCMD and WebRCON. The detached console remains available on explicit request.

The desktop timer writes one run per due occurrence into `operations.sqlite`, deduplicated by the schedule ID and due timestamp. It then advances the workspace schedule, skipping multiple elapsed repetitions. Local, SSH/WebRCON and RSM Web retain their separate capabilities. The local execution gate serializes manual lifecycle operations, scheduled runs, restores and crash recovery by instance. The journal records interrupted and unknown outcomes separately from known failures. Missed backups can run when the desktop returns. Wipes more than 60 seconds late wait for explicit approval. Removing a schedule cancels queued runs and approvals.

## Administration workspaces

The Players view refreshes from the authoritative `playerlist` snapshot when a connection or disconnection is received through WebRCON or local process output. A three-second refresh applies while the Players view is visible, covering events a server does not publish. The overview reads the latest kills and deaths from the SQLite combat journal. A desktop event triggers a refresh after each ingested batch of fight records. A death record reports the attacker or a damage cause when the server provides it.

Install & mods compares the installed build from the local Steam manifest against the selected branch in Valve's SteamCMD branch listing. RustForge automatically refreshes stale metadata and exposes an explicit refresh. A stale or unavailable listing produces an unknown status with the last available values.

Plugins and Install & mods display actual framework installation state. A stopped instance can install or repair Oxide or Carbon for its selected Steam branch, or restore the Vanilla files. RustForge preserves each framework's scripts and data when switching. The plugin workspace searches the [uMod catalog](https://umod.org/plugins/search) and a curated list of [ReMod repositories](https://github.com/Remod-org). It also imports public GitHub `.cs` links and local `.cs` files. RustForge writes scripts into the active framework folder, records their provider, and requests reload while the instance is online. Oxide uses `oxide/plugins`, `oxide/config`, and `oxide.reload`. Carbon uses `carbon/plugins`, `carbon/configs`, and `c.reload`. Disable keeps the script under a `.cs.disabled` suffix, and removal moves it to the instance trash. Updates and config writes keep the previous script, config and source for explicit rollback. The interface shows the write or activation result and separately reports the live framework listing when available.

The plugin catalog opens as a grid and retains the user's grid or list preference. uMod images load lazily from the provider's approved HTTPS icon host, and entries without artwork use a local fallback. Installed uMod versions come from the script metadata and are compared with the catalog version. An update is highlighted only when the catalog version is newer. A Vanilla or incompatible branch keeps the catalog available for browsing and explains what must change before installation. The desktop navigation groups server software and other workspaces into collapsible sections.

The command reference combines a built-in index with the selected server's response to `find .`. The console uses the same index for keyboard completion and can suggest connected Steam IDs, installed plugin names, or common argument values. Tab inserts the highlighted suggestion. Sending a command requires an explicit submit.

### Players and moderation storage

RustForge stores observed players, sessions, combat, moderation and loadouts per instance in its local `players.sqlite` database. The visible directory refreshes on a WebRCON player event and keeps a three-second reconciliation interval. The application polls running local instances in the background. Direct remote instances opt in through background activity collection.

Framework installation includes the bundled `RustForgePlayers.cs`. An existing installation can deploy it from Players. The plugin collects queue updates, loading state, combat, public chat, demo filenames and in-game staff commands. It keeps a bounded journal and exports it to RustForge in ordered batches over WebRCON. The desktop checks for journal updates every two seconds and reconciles player snapshots every eight seconds. The combat timeline contains up to 128 observed player hits in the 90 seconds preceding a death. Data begins when a source starts reporting. RustForge records its own wipes and recognizes new-save events reported by the plugin.

Native kicks, timed bans, role changes and item commands run through WebRCON. Timed mutes use the plugin's persistent expiry table and run with the game server even while RustForge is closed. A configured Steam Web API key enables public profile metadata, playtime and platform ban checks. A configured IPinfo key enables operator-requested country and VPN lookups subject to the provider plan. Both keys use the OS credential store.

The player side panel supports wipe and date-range views. Fight links match procedural seed and size when the historical terrain is available. Demo history contains recording events and filenames. RSM Web profiles retain their separate API workspace.

Live player markers retain their Steam IDs from the WebRCON roster. The clickable marker layer shares the canvas projection, while keyboard focus and pointer input use native buttons. Selecting a marker opens or focuses a Tauri window keyed by instance and Steam ID. That window uses the same profile, combat and moderation workspace as the directory.

The Analytics workspace queries the per-instance `session` table in read-only SQLite. One snapshot covers a selected 7-, 30- or 90-day period. Daily boundaries are calculated in the desktop time zone and preserve daylight-saving transitions. Visits count session starts. Unique players include sessions already in progress at the start of the period, and returning players have a prior recorded session. Play time clips each session to the window and uses the last observed timestamp for open sessions. The average and duration distribution use completed sessions that began in the window. Peak concurrent players are calculated from overlapping session intervals. Opening Analytics, switching instances, or changing the period triggers a new query. This route has no background refresh timer.

### Recovery and data quality

World snapshots contain the instance world directory. Full server-data backups add framework scripts, configuration, data, runtime extensions in `HarmonyMods`, and plugin revisions. Steam-managed binaries are reinstallable through Install & mods. ZIP creation, verification and restore share a 16 GiB expanded limit and a 25,000-entry cap. Verification streams each entry through CRC checking and checks paths and scope. Retention keeps ten newly generated archives per scope and preserves legacy archives. Running instances are saved, stopped and restarted around backups.

Wipes and restores persist the rename plan before moving existing data. A crash between a rename and its journal write is reconciled from the source and destination. The overview links directly to recovery, and startup is blocked until the operator continues or rolls back. Automatic crash recovery retains its bounded retry policy for unrelated process failures. A Windows Job Object ties supervised processes to the RustForge process lifetime. Direct remote lifecycle uses OpenSSH fixed systemd operations and the known-hosts file.

WebRCON has bounded control and telemetry queues. Control calls take precedence over queued samples. The socket never retries a dispatched call on timeout. Open windows share short-lived server and roster snapshots by instance. Remote map renders expire after ten minutes, while local map renders are keyed by file version. Independent maps use separate render slots and archive work is limited to two concurrent worker tasks.

RustForgePlayers 1.1 publishes the last sequence evicted by its bounded journal. The desktop records a visible data-gap marker when a saved cursor precedes it. Player IPs expire after 30 days and recorded chat after 14 days in the desktop player and chat stores and in the updated plugin journal. Rotating native server output and previously exported files are separate. Analytics draws its widgets asynchronously from one read-only snapshot and keeps cards visible even for an empty instance.

## Resource limits

Metrics poll the visible overview every five seconds, retaining up to 240 native FPS samples per visited instance. The console requests only new log entries and initially renders the latest 350 matching entries. Operators can reveal earlier matches from the 4,000-line per-instance history. Inactive windows skip periodic polling. File and archive reads run outside the UI thread. RSM status uses one-hour metrics requested at most once per minute for the active profile.

The chat view reads incremental WebRCON chat history from a bounded per-instance journal. The world view runs a bounded blocking terrain render and caches the most recent PNG. The WebRCON sampler rotates through up to twenty players per observation and queries known event entities. Map views pull incremental samples and render their heat overlays in a bounded canvas. Historical map files use no live overlay.

Client-side measurements depend on the WebView2 runtime, OS caches and configured servers. A launch smoke check can open the release build, add a local profile, switch tabs, open a detached console, then close both windows. For an operational check, install Steam app 258550 in a dedicated test directory and verify WebRCON with `serverinfo` and `playerlist` before exercising saves and moderation. Facepunch documents the dedicated server's storage and memory requirements.

## Boundaries between services

Steam handles game downloads and published branches. WebRCON supplies chat, command responses, and sampled entity positions. Local files supply maps and world backups. For direct remote profiles, RustForge uses the configured HTTPS map URL and optional SSH lifecycle controls. Remote backups and wipes require access to the world files. RSM Web connections use that service's own authentication and operator permissions.

Use the [capability matrix](capabilities.md) for standalone coverage and the [API reference](https://rustservermanager.com/docs/api.html) for permission and request details.

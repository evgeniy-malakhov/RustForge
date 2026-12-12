# Graph Report - rust-server-manager  (2026-12-12)

## Corpus Check
- 70 files · ~61,859 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 3 file(s) not represented in the graph (top: (none) 2, .ico 1)

## Summary
- 1183 nodes · 2945 edges · 65 communities (62 shown, 3 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 145 edges (avg confidence: 0.87)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- RustForgePlayers
- files.rs
- files.rs
- files.rs
- App
- RSM API · mods
- catalog.rs
- RSM API · mods
- Profile
- RSM API · automation
- Server workspaces
- RSM Web capability comparison
- RSM API · mods
- icon
- mod.rs
- analytics.js
- storage/src/lib.rs
- branch_catalog
- RSM API · files
- activity.rs
- Profile
- RSM API · wipes
- tauri.conf.json
- Administration workspaces
- path
- Local server connection
- result
- RustForge
- Desktop shell and Tauri IPC
- RSM API · wipes
- plugins/src/lib.rs
- RSM API · discord
- RSM API · server
- RSM API · demos
- RSM API · dashboard
- RSM API · dashboard
- RSM API · appupdate
- src-tauri/src/branches.rs
- api/src/lib.rs
- WebRCON transport
- main.json
- RSM API · notes
- RustForgePlayers.cs
- Expandable overview cards and separate windows
- Bounded per-instance WebRCON chat journal
- RSM API · discord
- build.rs
- steamcmd/src/lib.rs
- RSM API · demos
- RSM API · dashboard
- RSM API · demos
- RSM API · reports
- RSM API · clans
- RSM API · installer
- main.json
- RSM API · teams
- RSM API · teams
- analytics.rs
- import-rsm-api.py
- preferences.js
- Lazy uMod catalog icons
- RSM API · teams
- crates/storage
- World generation presets

## God Nodes (most connected - your core abstractions)
1. `t()` - 91 edges
2. `esc()` - 81 edges
3. `App` - 79 edges
4. `Profile` - 54 edges
5. `icon()` - 38 edges
6. `RustForgePlayers` - 37 edges
7. `card()` - 35 edges
8. `empty()` - 34 edges
9. `rcon()` - 29 edges
10. `RSM API · players` - 29 edges

## Surprising Connections (you probably didn't know these)
- `Plugins workspace` --semantically_similar_to--> `Framework installation, switching and repair`  [INFERRED] [semantically similar]
  README.md → docs/architecture.md
- `Overview kill and death feed` --semantically_similar_to--> `Overview recent kills and deaths`  [INFERRED] [semantically similar]
  README.md → docs/architecture.md
- `Overview recent kills and deaths` --references--> `recent_game_events()`  [EXTRACTED]
  docs/architecture.md → apps/desktop/src-tauri/src/players/mod.rs
- `Background player collection` --references--> `collect_events()`  [EXTRACTED]
  docs/architecture.md → apps/desktop/src-tauri/src/players/mod.rs
- `RustForgePlayers.cs` --references--> `RustForgePlayers`  [EXTRACTED]
  docs/architecture.md → apps/desktop/src-tauri/src/players/RustForgePlayers.cs

## Import Cycles
- 2-file cycle: `crates/steamcmd/src/lib.rs -> crates/steamcmd/src/manifest.rs -> crates/steamcmd/src/lib.rs`

## Hyperedges (group relationships)
- **Branch refresh pipeline** — docs_architecture_instancing_feature, docs_architecture_branch_catalog, docs_architecture_steamcmd_app_info_print, docs_architecture_branch_metadata, docs_architecture_framework_compatibility [EXTRACTED 1.00]
- **Generated Rust map and live WebRCON activity** — docs_architecture_map_crate, docs_architecture_png_terrain_cache, docs_architecture_webrcon_entity_sampler, docs_architecture_incremental_canvas_overlay, readme_map_file_sources [EXTRACTED 1.00]
- **RustDedicated process readiness observation** — docs_architecture_rustdedicated_headless_pipes, docs_architecture_first_line_output_capture, docs_architecture_startup_readiness, docs_architecture_rcon_transport [EXTRACTED 1.00]
- **Windows desktop delivery** — readme_windows_build, readme_requirements, readme_dev_launch, readme_release_build, readme_build_checks [EXTRACTED 1.00]
- **Plugin catalog presentation, compatibility, and update feedback** — docs_architecture_plugin_grid_and_list_layouts, docs_architecture_lazy_umod_catalog_icons, docs_architecture_vanilla_plugin_install_guard, docs_architecture_installed_plugin_script_version, docs_architecture_catalog_newer_version_indicator [EXTRACTED 1.00]
- **Local instance save, installation and launch** — docs_architecture_automatic_local_instance_root, docs_architecture_save_install_start, docs_architecture_installed_framework_marker, docs_architecture_steamcmd_validate_app_258550, docs_architecture_startup_readiness [EXTRACTED 1.00]
- **Local plugin acquisition, management and activation** — docs_architecture_plugin_source_installation, docs_architecture_plugin_provider_tracking, docs_architecture_plugin_disable_retained_script, docs_architecture_plugin_removal_trash, docs_architecture_plugin_activation_confirmation [EXTRACTED 1.00]
- **RustForge live combat feed** — docs_architecture_rustforge_players_plugin, docs_architecture_ordered_player_journal, docs_architecture_sqlite_combat_journal, docs_architecture_ingested_fight_desktop_event, docs_architecture_overview_recent_activity [EXTRACTED 1.00]

## Communities (65 total, 3 thin omitted)

### Community 1 - "files.rs"
Cohesion: 0.09
Nodes (53): drawBuild(), mountConfig(), activate(), analyticsOptions, buildRequests, call(), canControl(), checkBuild() (+45 more)

### Community 2 - "files.rs"
Cohesion: 0.18
Nodes (16): add_to_archive(), backup(), copy_tree(), Entry, extract(), file_action(), list(), preserve_framework_data() (+8 more)

### Community 3 - "files.rs"
Cohesion: 0.30
Nodes (15): cursor(), detail(), event(), fights(), Filter, ingest(), native_bans(), open() (+7 more)

### Community 4 - "App"
Cohesion: 0.06
Nodes (51): forget_world(), add_schedule(), console_command(), console_logs(), download_file(), list_files(), manage_file(), open_console() (+43 more)

### Community 5 - "RSM API · mods"
Cohesion: 0.14
Nodes (26): applied_message(), apply(), apply_plugin_config(), Change, config_path(), directories(), import_plugin(), install_plugin() (+18 more)

### Community 6 - "catalog.rs"
Cohesion: 0.15
Nodes (35): actionLabel(), actionNames, actor(), ctl(), empty(), fightList(), history(), moderationForm() (+27 more)

### Community 7 - "RSM API · mods"
Cohesion: 0.13
Nodes (4): Call, Connections, Reply, run_socket()

### Community 8 - "Profile"
Cohesion: 0.15
Nodes (18): wipe(), finished(), install(), install_framework(), installed_framework(), maintenance(), reserve(), reserve_operation() (+10 more)

### Community 9 - "RSM API · automation"
Cohesion: 0.24
Nodes (19): plugin_catalog(), Catalog, client(), compatible(), details(), Game, github_json(), github_script() (+11 more)

### Community 10 - "Server workspaces"
Cohesion: 0.09
Nodes (19): Scheduled local world wipe, crates/scheduler, OpenSSH systemd lifecycle, Recurring WebRCON commands, Console and lifecycle controls, One-time, daily or weekly lifecycle jobs, OpenSSH and systemd operations, Persisted WebRCON chat (+11 more)

### Community 11 - "RSM Web capability comparison"
Cohesion: 0.07
Nodes (29): DELETE /api/inventory/loadouts/{id}, GET /api/inventory/items, GET /api/inventory/loadouts, GET /api/players, GET /api/players/admin-commands, GET /api/players/auth-changes, GET /api/players/bans, GET /api/players/bans/live (+21 more)

### Community 12 - "RSM API · mods"
Cohesion: 0.30
Nodes (26): analyticsPage(), referencePage(), detachedPlayerPage(), configPage(), preferencesPage(), action(), apiDetail(), apiPage() (+18 more)

### Community 13 - "icon"
Cohesion: 0.12
Nodes (30): frameworkPanel(), frameworks, mountFramework(), drawGameActivity(), pluginControl(), buildCard(), pluginsPage(), releases (+22 more)

### Community 14 - "mod.rs"
Cohesion: 0.15
Nodes (18): collect(), collect_events(), enable_player_telemetry(), endpoint_ip(), install_script(), open_player_profile(), player_telemetry_state(), run() (+10 more)

### Community 15 - "analytics.js"
Cohesion: 0.22
Nodes (18): boundaries(), duration(), durations, formatNumber(), fullDay(), histogram(), metrics, metricValue() (+10 more)

### Community 16 - "storage/src/lib.rs"
Cohesion: 0.18
Nodes (5): claim_due(), Schedule, forget_secret(), Store, Workspace

### Community 17 - "branch_catalog"
Cohesion: 0.13
Nodes (19): RustForge architecture, Automatic dedicated roots and save-install-start, RSM Web capability comparison, Rust server.cfg, Facepunch console commands, Facepunch WebRCON, Historical RSM FMX, Instance profiles and group controls (+11 more)

### Community 18 - "RSM API · files"
Cohesion: 0.08
Nodes (25): DELETE /api/plugins/{filename}, GET /api/mods/carbon/modules, GET /api/mods/carbon/modules/{name}/config, GET /api/mods/oxide/config, GET /api/mods/oxide/version, GET /api/mods/status, GET /api/plugins/check-updates, GET /api/plugins/codefling/purchased (+17 more)

### Community 19 - "activity.rs"
Cohesion: 0.22
Nodes (15): Activity, capture(), Chat, chat_lines(), chat_path(), ChatLine, flush(), Point (+7 more)

### Community 20 - "Profile"
Cohesion: 0.19
Nodes (7): lifecycle(), systemctl(), origin(), Profile, Result, slug(), validate_ssh()

### Community 21 - "RSM API · wipes"
Cohesion: 0.23
Nodes (12): Background player collection, Combat hit context before deaths, IPinfo player network metadata, Two-second journal and eight-second roster polling, Observed player telemetry, Ordered WebRCON player journal, Server-side persistent timed mutes, OS credential store for player providers (+4 more)

### Community 22 - "tauri.conf.json"
Cohesion: 0.12
Nodes (6): Journal, CONSOLE_HISTORY, Operation, pipe(), Runtime, shutdown_job()

### Community 23 - "Administration workspaces"
Cohesion: 0.10
Nodes (21): DELETE /api/automations/{id}, GET /api/automation/config, GET /api/automation/log, GET /api/automation-runs, GET /api/automation-runs/{id}, GET /api/automations, GET /api/automations/catalog, GET /api/automations/{id} (+13 more)

### Community 24 - "path"
Cohesion: 0.12
Nodes (9): FILE_LIMIT, command(), ensure(), install_command(), path(), RUST_APP_ID, steam_command(), STEAMCMD_URL (+1 more)

### Community 25 - "Local server connection"
Cohesion: 0.18
Nodes (19): blend(), Field, field(), Bytes, Float, Ignored, Int, line() (+11 more)

### Community 26 - "result"
Cohesion: 0.15
Nodes (12): Automatic local instance root, branch_catalog, Branch and installation flow, Installed framework marker, Local server lifecycle, Local save-install-start operation, Automatic dedicated folder, Files & config workspace (+4 more)

### Community 27 - "RustForge"
Cohesion: 0.10
Nodes (20): RSM Web endpoint catalog, DELETE /api/notes/{slug}, GET /api/chat-logs, GET /api/chat-logs/players, GET /api/config, GET /api/installer/settings, GET /api/leaderboard, GET /api/notes (+12 more)

### Community 28 - "Desktop shell and Tauri IPC"
Cohesion: 0.13
Nodes (18): dependencies, lucide@npm:lucide-static@^0.468.0, @tauri-apps/api@^2.0.0, devDependencies, @tauri-apps/cli@^2.0.0, vite@^6.4.0, name, private (+10 more)

### Community 29 - "RSM API · wipes"
Cohesion: 0.11
Nodes (17): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+9 more)

### Community 30 - "plugins/src/lib.rs"
Cohesion: 0.16
Nodes (16): Administration workspaces, Collapsible desktop navigation groups, Framework installation, switching and repair, Persisted plugin layout preference, Plugin catalog grid and list layouts, crates/plugins, Curated ReMod GitHub catalog, Vanilla and incompatible branch installation guard (+8 more)

### Community 31 - "RSM API · discord"
Cohesion: 0.14
Nodes (10): Steam branch metadata, Facepunch dedicated server guide, Ferrite new-engine Steam branch, Dedicated server launch contract, crates/process, RustDedicated direct launch arguments, Installed and selected branch build comparison, SteamCMD app_info_print 258550 (+2 more)

### Community 32 - "RSM API · server"
Cohesion: 0.26
Nodes (13): applicable(), common, description(), getCommands(), mountCompletion(), accept(), paint(), update() (+5 more)

### Community 33 - "RSM API · demos"
Cohesion: 0.23
Nodes (13): configure(), configureMap(), defaultProfile(), fallbackBranches, labels, modes, nextPorts(), openProfileForm() (+5 more)

### Community 34 - "RSM API · dashboard"
Cohesion: 0.20
Nodes (10): crates/api, Cargo workspace, crates/core, crates/metrics, RSM Web HTTPS transport, crates/rcon, Desktop resource limits, RSM Web players workspace (+2 more)

### Community 35 - "RSM API · dashboard"
Cohesion: 0.14
Nodes (14): GET /api/files/list, GET /api/files/read, GET /api/files/roots, GET /api/files/tail, POST /api/files/create, POST /api/files/delete, POST /api/files/download-ticket, POST /api/files/extract (+6 more)

### Community 36 - "RSM API · appupdate"
Cohesion: 0.38
Nodes (10): compareVersions(), pluginCard(), releaseStatus(), mountPlugins(), checkReleases(), drawInstalled(), operate(), refreshInstalled() (+2 more)

### Community 37 - "src-tauri/src/branches.rs"
Cohesion: 0.14
Nodes (18): branch_catalog(), BranchOption, build_status(), BuildStatus, CachedCatalog, Catalog, refresh(), response() (+10 more)

### Community 38 - "api/src/lib.rs"
Cohesion: 0.32
Nodes (8): downloads(), fetch(), limited(), panel(), panel_client(), PanelResponse, Upload, error()

### Community 39 - "WebRCON transport"
Cohesion: 0.14
Nodes (10): Combined command reference index, Console keyboard completion suggestions, Console Tab completion, Export console history, Export server output, First-line stdout and stderr capture, WebRCON capability boundary, Native moderation and inventory via WebRCON (+2 more)

### Community 40 - "main.json"
Cohesion: 0.18
Nodes (9): Fight links to historical terrain, Historical maps without live activity, crates/map, Facepunch world map format, Native Rust map and sampled activity, Live map version and session boundary, Generated map and remote HTTPS map sources, Sampled activity layers (+1 more)

### Community 41 - "RSM API · notes"
Cohesion: 0.15
Nodes (13): DELETE /api/map-lists/{id}, GET /api/map-lists, GET /api/wipes/forced-schedule, GET /api/wipes/history, GET /api/wipes/schedule, GET /api/wipes/scheduled, POST /api/map-lists, POST /api/wipes/run (+5 more)

### Community 43 - "Expandable overview cards and separate windows"
Cohesion: 0.40
Nodes (11): rustforge, rustforge-api, rustforge-core, rustforge-map, rustforge-metrics, rustforge-plugins, rustforge-process, rustforge-rcon (+3 more)

### Community 44 - "Bounded per-instance WebRCON chat journal"
Cohesion: 0.33
Nodes (7): Recorded attacker and death cause, Desktop refresh after ingested fight records, Overview recent kills and deaths, SQLite combat journal, Instance dashboard, Responsive overview workspace, RustForgePlayers live kill and death feed

### Community 45 - "RSM API · discord"
Cohesion: 0.20
Nodes (7): Build and formatting checks, Remote WebRCON connection, Windows build prerequisites, RSM Web connection, RustForge, Tauri 2, Windows build

### Community 46 - "build.rs"
Cohesion: 0.20
Nodes (10): GET /api/discord/channels, GET /api/discord/config, GET /api/discord/groups, GET /api/discord/members, GET /api/discord/status, POST /api/discord/avatar, POST /api/discord/test-connection, PUT /api/discord/config (+2 more)

### Community 47 - "steamcmd/src/lib.rs"
Cohesion: 0.20
Nodes (10): GET /api/server/history, GET /api/server/metrics-history, GET /api/server/status, POST /api/server/command, POST /api/server/kill, POST /api/server/restart, POST /api/server/save, POST /api/server/start (+2 more)

### Community 48 - "RSM API · demos"
Cohesion: 0.31
Nodes (6): download(), Framework, framework_options(), FRAMEWORKS, release(), supports()

### Community 49 - "RSM API · dashboard"
Cohesion: 0.18
Nodes (11): Embedded console after manual lifecycle actions, English and Russian JSON dictionaries, Instance creation and editing feature, Desktop server-tool and preference modules, Shared backend for main and detached windows, Shared desktop UI controls, Desktop shell and Tauri IPC, Local English or Russian preferences (+3 more)

### Community 50 - "RSM API · demos"
Cohesion: 0.22
Nodes (9): DELETE /api/demos/{id}, GET /api/demos, GET /api/demos/status, PATCH /api/demos/{id}, POST /api/demos/download-ticket, POST /api/demos/start, POST /api/demos/stop, PUT /api/demos/auto/{steamId} (+1 more)

### Community 51 - "RSM API · reports"
Cohesion: 0.33
Nodes (6): DELETE /api/dashboards/{id}, GET /api/dashboards, GET /api/dashboards/{id}, POST /api/dashboards, PUT /api/dashboards/{id}, RSM API · dashboard

### Community 52 - "RSM API · clans"
Cohesion: 0.33
Nodes (6): DELETE /api/reports/{id}, GET /api/reports, GET /api/reports/{id}, GET /api/reports/{id}/image, PATCH /api/reports/{id}, RSM API · reports

### Community 53 - "RSM API · installer"
Cohesion: 0.33
Nodes (6): GET /api/app-update/log, GET /api/app-update/status, POST /api/app-update/check, POST /api/app-update/restore, POST /api/app-update/start, RSM API · appupdate

### Community 54 - "main.json"
Cohesion: 0.33
Nodes (6): GET /api/clans, POST /api/clans/{clanId}/cancel-invite, POST /api/clans/{clanId}/disband, POST /api/clans/{clanId}/kick, POST /api/clans/{clanId}/role, RSM API · clans

### Community 55 - "RSM API · teams"
Cohesion: 0.33
Nodes (6): GET /api/installer/status, GET /api/installer/version, POST /api/installer/reset, POST /api/installer/start, POST /api/installer/stop, RSM API · installer

### Community 56 - "RSM API · teams"
Cohesion: 0.40
Nodes (4): identifier, permissions, $schema, windows

### Community 57 - "analytics.rs"
Cohesion: 0.35
Nodes (6): Day, DayUsage, player_analytics(), PlayerUsage, read(), Snapshot

### Community 58 - "import-rsm-api.py"
Cohesion: 0.33
Nodes (4): endpoints(), field(), plain(), shape()

### Community 60 - "preferences.js"
Cohesion: 0.32
Nodes (7): applyPreferences(), defaultPreferences, preferenceKey, preferences(), savePreferences(), systemDark, setLanguage()

### Community 61 - "Lazy uMod catalog icons"
Cohesion: 0.25
Nodes (7): plugin_release(), Approved HTTPS plugin icon host, Newer catalog version indicator, Installed plugin version from script metadata, Lazy uMod catalog icons, Local plugin artwork fallback, uMod plugin catalog

### Community 62 - "RSM API · teams"
Cohesion: 0.40
Nodes (5): GET /api/teams, POST /api/teams/{teamId}/disband, POST /api/teams/{teamId}/kick, POST /api/teams/{teamId}/promote, RSM API · teams

### Community 63 - "crates/storage"
Cohesion: 0.50
Nodes (3): crates/storage, Rust workspace state, Instance file operations

### Community 64 - "World generation presets"
Cohesion: 0.50
Nodes (3): Facepunch procedural generation configuration, Custom map HTTPS source, World generation presets

## Knowledge Gaps
- **212 isolated node(s):** `Close`, `Open`, `Float`, `Ignored`, `Int` (+207 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 382 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Overview recent kills and deaths` connect `Bounded per-instance WebRCON chat journal` to `Server workspaces`, `App`, `icon`, `plugins/src/lib.rs`?**
  _High betweenness centrality (0.311) - this node is a cross-community bridge._
- **What connects `Close`, `Open`, `Float` to the rest of the system?**
  _212 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `RustForgePlayers` be split into smaller, more focused modules?**
  _Cohesion score 0.10520487264673312 - nodes in this community are weakly interconnected._
- **Why does `drawGameActivity()` connect `icon` to `files.rs`, `RSM API · mods`, `catalog.rs`, `Bounded per-instance WebRCON chat journal`?**
  _High betweenness centrality (0.276) - this node is a cross-community bridge._
- **Should `files.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08831168831168831 - nodes in this community are weakly interconnected._
- **Why does `RSM Web capability comparison` connect `branch_catalog` to `World generation presets`, `RSM API · dashboard`, `main.json`, `Server workspaces`, `Bounded per-instance WebRCON chat journal`, `RustForge`, `plugins/src/lib.rs`, `crates/storage`?**
  _High betweenness centrality (0.273) - this node is a cross-community bridge._
- **Should `App` be split into smaller, more focused modules?**
  _Cohesion score 0.05630834086118639 - nodes in this community are weakly interconnected._
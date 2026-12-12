# Graph Report - rust-server-manager  (2026-12-12)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1203 nodes · 2987 edges · 64 communities (61 shown, 3 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 150 edges (avg confidence: 0.87)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- RustForgePlayers
- files.rs
- RustForgePlayers
- files.rs
- process/src/lib.rs
- RSM API · mods
- catalog.rs
- RSM API · mods
- Profile
- RSM API · automation
- Server workspaces
- RSM Web capability comparison
- RSM API · mods
- analytics.rs
- Server workspaces
- RSM API · mods
- Local server connection
- branch_catalog
- RSM API · files
- activity.rs
- files.rs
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
- pathbuf
- api/src/lib.rs
- RSM API · files
- main.json
- RSM API · notes
- Profile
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
- RSM API · reports
- RSM API · appupdate
- build.rs
- RSM API · installer
- main.json
- RSM API · teams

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
- `Open a live player profile from a world-map marker` --semantically_similar_to--> `Shared detached player profile window`  [INFERRED] [semantically similar]
  README.md → docs/architecture.md
- `Analytics 7-, 30- and 90-day periods` --semantically_similar_to--> `Analytics snapshot period`  [INFERRED] [semantically similar]
  README.md → docs/architecture.md
- `Overview kill and death feed` --semantically_similar_to--> `Overview recent kills and deaths`  [INFERRED] [semantically similar]
  README.md → docs/architecture.md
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
- **WebRCON identity through map markers to a detached player profile** — docs_architecture_marker_steam_id, docs_architecture_live_player_markers, docs_architecture_marker_native_buttons, docs_architecture_player_profile_window_key, docs_architecture_detached_player_profile [EXTRACTED 1.00]
- **Local instance save, installation and launch** — docs_architecture_automatic_local_instance_root, docs_architecture_save_install_start, docs_architecture_installed_framework_marker, docs_architecture_steamcmd_validate_app_258550, docs_architecture_startup_readiness [EXTRACTED 1.00]
- **Local plugin acquisition, management and activation** — docs_architecture_plugin_source_installation, docs_architecture_plugin_provider_tracking, docs_architecture_plugin_disable_retained_script, docs_architecture_plugin_removal_trash, docs_architecture_plugin_activation_confirmation [EXTRACTED 1.00]
- **Analytics counts and intervals derived from player sessions** — docs_architecture_player_sessions_sqlite, docs_architecture_analytics_visits, docs_architecture_analytics_unique_players, docs_architecture_analytics_returning_players, docs_architecture_analytics_play_time, docs_architecture_analytics_open_session_cutoff, docs_architecture_analytics_completed_sessions, docs_architecture_analytics_peak_concurrency [EXTRACTED 1.00]
- **Analytics snapshot scope and refresh lifecycle** — docs_architecture_analytics_workspace, docs_architecture_player_sessions_sqlite, docs_architecture_analytics_snapshot_period, docs_architecture_analytics_local_days, docs_architecture_analytics_refresh_trigger [EXTRACTED 1.00]
- **RustForge live combat feed** — docs_architecture_rustforge_players_plugin, docs_architecture_ordered_player_journal, docs_architecture_sqlite_combat_journal, docs_architecture_ingested_fight_desktop_event, docs_architecture_overview_recent_activity [EXTRACTED 1.00]

## Communities (64 total, 3 thin omitted)

### Community 0 - "RustForgePlayers"
Cohesion: 0.09
Nodes (52): drawBuild(), mountConfig(), activate(), analyticsOptions, buildRequests, call(), canControl(), checkBuild() (+44 more)

### Community 1 - "files.rs"
Cohesion: 0.15
Nodes (42): actionLabel(), actionNames, actor(), ctl(), empty(), fightList(), history(), moderationForm() (+34 more)

### Community 3 - "files.rs"
Cohesion: 0.12
Nodes (25): add_schedule(), console_command(), console_logs(), download_file(), list_files(), manage_file(), open_console(), open_server_window() (+17 more)

### Community 4 - "process/src/lib.rs"
Cohesion: 0.06
Nodes (8): Sampler, CONSOLE_HISTORY, Log, Operation, pipe(), Runtime, shutdown_job(), Oxide.Plugins

### Community 5 - "RSM API · mods"
Cohesion: 0.15
Nodes (24): Action, duration(), Item, moderation_action(), moderation_history(), player_loadouts(), safe_text(), save_loadout() (+16 more)

### Community 6 - "catalog.rs"
Cohesion: 0.13
Nodes (17): wipe(), finished(), framework_status(), install(), install_framework(), installed_framework(), maintenance(), reserve() (+9 more)

### Community 7 - "RSM API · mods"
Cohesion: 0.09
Nodes (26): mountMap(), choose(), draw(), paintHeat(), Background player collection, Combat hit context before deaths, Combined command reference index, Console keyboard completion suggestions (+18 more)

### Community 8 - "Profile"
Cohesion: 0.15
Nodes (21): collect(), collect_events(), database(), enable_player_telemetry(), endpoint_ip(), enrich_player(), install_script(), open_player_profile() (+13 more)

### Community 9 - "RSM API · automation"
Cohesion: 0.07
Nodes (29): DELETE /api/inventory/loadouts/{id}, GET /api/inventory/items, GET /api/inventory/loadouts, GET /api/players, GET /api/players/admin-commands, GET /api/players/auth-changes, GET /api/players/bans, GET /api/players/bans/live (+21 more)

### Community 10 - "Server workspaces"
Cohesion: 0.27
Nodes (27): analyticsPage(), referencePage(), detachedPlayerPage(), buildCard(), configPage(), preferencesPage(), toolPage(), action() (+19 more)

### Community 11 - "RSM Web capability comparison"
Cohesion: 0.14
Nodes (17): common, referenceButton(), frameworks, mountFramework(), drawGameActivity(), ctl(), mapLayers, mountChat() (+9 more)

### Community 12 - "RSM API · mods"
Cohesion: 0.09
Nodes (24): RustForge architecture, WebRCON capability boundary, crates/storage, Rust workspace state, Automatic dedicated roots and save-install-start, RSM Web capability comparison, Rust server.cfg, Facepunch console commands (+16 more)

### Community 13 - "analytics.rs"
Cohesion: 0.14
Nodes (19): Day, DayUsage, player_analytics(), PlayerUsage, read(), Snapshot, Average and duration distribution of completed sessions started in the period, Local daily boundaries with daylight-saving transitions (+11 more)

### Community 14 - "Server workspaces"
Cohesion: 0.09
Nodes (23): Recorded attacker and death cause, Embedded console after manual lifecycle actions, English and Russian JSON dictionaries, Desktop refresh after ingested fight records, Instance creation and editing feature, Overview recent kills and deaths, Desktop server-tool and preference modules, Shared backend for main and detached windows (+15 more)

### Community 15 - "RSM API · mods"
Cohesion: 0.08
Nodes (25): DELETE /api/plugins/{filename}, GET /api/mods/carbon/modules, GET /api/mods/carbon/modules/{name}/config, GET /api/mods/oxide/config, GET /api/mods/oxide/version, GET /api/mods/status, GET /api/plugins/check-updates, GET /api/plugins/codefling/purchased (+17 more)

### Community 16 - "Local server connection"
Cohesion: 0.11
Nodes (16): Automatic local instance root, branch_catalog, Branch and installation flow, Collapsible desktop navigation groups, Framework installation, switching and repair, Installed framework marker, Local server lifecycle, Facepunch procedural generation configuration (+8 more)

### Community 17 - "branch_catalog"
Cohesion: 0.17
Nodes (8): lifecycle(), systemctl(), recover(), run(), run_jobs(), logger(), player_connection(), rcon()

### Community 18 - "RSM API · files"
Cohesion: 0.19
Nodes (16): Activity, capture(), Chat, chat_lines(), chat_path(), ChatLine, flush(), forget_world() (+8 more)

### Community 19 - "activity.rs"
Cohesion: 0.12
Nodes (19): plugin_release(), Administration workspaces, Approved HTTPS plugin icon host, Carbon plugin paths and reload, Newer catalog version indicator, Installed plugin version from script metadata, Lazy uMod catalog icons, Local plugin artwork fallback (+11 more)

### Community 20 - "files.rs"
Cohesion: 0.19
Nodes (16): add_to_archive(), backup(), copy_tree(), Entry, extract(), file_action(), list(), preserve_framework_data() (+8 more)

### Community 21 - "RSM API · wipes"
Cohesion: 0.19
Nodes (13): branch_catalog(), BranchOption, build_status(), BuildStatus, CachedCatalog, Catalog, refresh(), response() (+5 more)

### Community 22 - "tauri.conf.json"
Cohesion: 0.28
Nodes (18): applied_message(), apply(), apply_plugin_config(), Change, config_path(), directories(), import_plugin(), install_plugin() (+10 more)

### Community 23 - "Administration workspaces"
Cohesion: 0.24
Nodes (19): plugin_catalog(), Catalog, client(), compatible(), details(), Game, github_json(), github_script() (+11 more)

### Community 24 - "path"
Cohesion: 0.10
Nodes (21): DELETE /api/automations/{id}, GET /api/automation/config, GET /api/automation/log, GET /api/automation-runs, GET /api/automation-runs/{id}, GET /api/automations, GET /api/automations/catalog, GET /api/automations/{id} (+13 more)

### Community 25 - "Local server connection"
Cohesion: 0.22
Nodes (18): boundaries(), duration(), durations, formatNumber(), fullDay(), histogram(), metrics, metricValue() (+10 more)

### Community 26 - "result"
Cohesion: 0.18
Nodes (19): blend(), Field, field(), Bytes, Float, Ignored, Int, line() (+11 more)

### Community 27 - "RustForge"
Cohesion: 0.10
Nodes (20): RSM Web endpoint catalog, DELETE /api/notes/{slug}, GET /api/chat-logs, GET /api/chat-logs/players, GET /api/config, GET /api/installer/settings, GET /api/leaderboard, GET /api/notes (+12 more)

### Community 28 - "Desktop shell and Tauri IPC"
Cohesion: 0.13
Nodes (18): dependencies, lucide@npm:lucide-static@^0.468.0, @tauri-apps/api@^2.0.0, devDependencies, @tauri-apps/cli@^2.0.0, vite@^6.4.0, name, private (+10 more)

### Community 29 - "RSM API · wipes"
Cohesion: 0.12
Nodes (13): Scheduled local world wipe, crates/scheduler, OpenSSH systemd lifecycle, Recurring WebRCON commands, Console and lifecycle controls, One-time, daily or weekly lifecycle jobs, OpenSSH and systemd operations, Scheduled wipes and local world restore (+5 more)

### Community 30 - "plugins/src/lib.rs"
Cohesion: 0.24
Nodes (14): frameworkPanel(), compareVersions(), pluginCard(), pluginControl(), releaseStatus(), mountPlugins(), checkReleases(), drawInstalled() (+6 more)

### Community 31 - "RSM API · discord"
Cohesion: 0.11
Nodes (17): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+9 more)

### Community 32 - "RSM API · server"
Cohesion: 0.13
Nodes (4): Call, Connections, Reply, run_socket()

### Community 33 - "RSM API · demos"
Cohesion: 0.13
Nodes (10): Steam branch metadata, Export server output, Facepunch dedicated server guide, Ferrite new-engine Steam branch, First-line stdout and stderr capture, Dedicated server launch contract, crates/process, RustDedicated direct launch arguments (+2 more)

### Community 34 - "RSM API · dashboard"
Cohesion: 0.23
Nodes (13): configure(), configureMap(), defaultProfile(), fallbackBranches, labels, modes, nextPorts(), openProfileForm() (+5 more)

### Community 35 - "RSM API · dashboard"
Cohesion: 0.22
Nodes (7): error(), claim_due(), Schedule, atomic_write(), forget_secret(), Store, Workspace

### Community 36 - "RSM API · appupdate"
Cohesion: 0.16
Nodes (13): crates/api, Cargo workspace, crates/core, Export console history, crates/metrics, RSM Web HTTPS transport, crates/rcon, Desktop resource limits (+5 more)

### Community 38 - "api/src/lib.rs"
Cohesion: 0.16
Nodes (10): Fight links to historical terrain, Historical maps without live activity, crates/map, Facepunch world map format, Native Rust map and sampled activity, Live map version and session boundary, Open a live player profile from a world-map marker, Generated map and remote HTTPS map sources (+2 more)

### Community 39 - "RSM API · files"
Cohesion: 0.14
Nodes (14): GET /api/files/list, GET /api/files/read, GET /api/files/roots, GET /api/files/tail, POST /api/files/create, POST /api/files/delete, POST /api/files/download-ticket, POST /api/files/extract (+6 more)

### Community 40 - "main.json"
Cohesion: 0.28
Nodes (7): candidates(), map_files(), MapFile, open_fight_map(), render_world(), restore_world(), world_backups()

### Community 41 - "RSM API · notes"
Cohesion: 0.15
Nodes (13): DELETE /api/map-lists/{id}, GET /api/map-lists, GET /api/wipes/forced-schedule, GET /api/wipes/history, GET /api/wipes/schedule, GET /api/wipes/scheduled, POST /api/map-lists, POST /api/wipes/run (+5 more)

### Community 42 - "Profile"
Cohesion: 0.32
Nodes (5): origin(), Profile, Result, slug(), validate_ssh()

### Community 43 - "Expandable overview cards and separate windows"
Cohesion: 0.30
Nodes (4): endpoints(), field(), plain(), shape()

### Community 44 - "Bounded per-instance WebRCON chat journal"
Cohesion: 0.29
Nodes (11): applicable(), description(), getCommands(), mountCompletion(), accept(), paint(), update(), mountReference() (+3 more)

### Community 45 - "RSM API · discord"
Cohesion: 0.35
Nodes (7): downloads(), fetch(), limited(), panel(), panel_client(), PanelResponse, Upload

### Community 46 - "build.rs"
Cohesion: 0.24
Nodes (7): Token, Close, Open, Text, tokens(), RUST_APP_ID, installed_build()

### Community 47 - "steamcmd/src/lib.rs"
Cohesion: 0.22
Nodes (10): crates/plugins, Curated ReMod GitHub catalog, Carbon framework, Carbon Windows installation, Local framework install, switch and repair, Local script lifecycle and configuration, uMod / Oxide framework, Oxide Rust releases (+2 more)

### Community 48 - "RSM API · demos"
Cohesion: 0.40
Nodes (11): rustforge, rustforge-api, rustforge-core, rustforge-map, rustforge-metrics, rustforge-plugins, rustforge-process, rustforge-rcon (+3 more)

### Community 49 - "RSM API · dashboard"
Cohesion: 0.29
Nodes (6): command(), ensure(), install_command(), path(), steam_command(), STEAMCMD_URL

### Community 50 - "RSM API · demos"
Cohesion: 0.31
Nodes (6): download(), Framework, framework_options(), FRAMEWORKS, release(), supports()

### Community 51 - "RSM API · reports"
Cohesion: 0.20
Nodes (7): Build and formatting checks, Remote WebRCON connection, Windows build prerequisites, RSM Web connection, RustForge, Tauri 2, Windows build

### Community 52 - "RSM API · clans"
Cohesion: 0.20
Nodes (10): GET /api/discord/channels, GET /api/discord/config, GET /api/discord/groups, GET /api/discord/members, GET /api/discord/status, POST /api/discord/avatar, POST /api/discord/test-connection, PUT /api/discord/config (+2 more)

### Community 53 - "RSM API · installer"
Cohesion: 0.20
Nodes (10): GET /api/server/history, GET /api/server/metrics-history, GET /api/server/status, POST /api/server/command, POST /api/server/kill, POST /api/server/restart, POST /api/server/save, POST /api/server/start (+2 more)

### Community 54 - "main.json"
Cohesion: 0.22
Nodes (9): DELETE /api/demos/{id}, GET /api/demos, GET /api/demos/status, PATCH /api/demos/{id}, POST /api/demos/download-ticket, POST /api/demos/start, POST /api/demos/stop, PUT /api/demos/auto/{steamId} (+1 more)

### Community 55 - "RSM API · teams"
Cohesion: 0.32
Nodes (7): applyPreferences(), defaultPreferences, preferenceKey, preferences(), savePreferences(), systemDark, setLanguage()

### Community 56 - "RSM API · teams"
Cohesion: 0.33
Nodes (6): DELETE /api/dashboards/{id}, GET /api/dashboards, GET /api/dashboards/{id}, POST /api/dashboards, PUT /api/dashboards/{id}, RSM API · dashboard

### Community 57 - "RSM API · reports"
Cohesion: 0.33
Nodes (6): DELETE /api/reports/{id}, GET /api/reports, GET /api/reports/{id}, GET /api/reports/{id}/image, PATCH /api/reports/{id}, RSM API · reports

### Community 58 - "RSM API · appupdate"
Cohesion: 0.33
Nodes (6): GET /api/app-update/log, GET /api/app-update/status, POST /api/app-update/check, POST /api/app-update/restore, POST /api/app-update/start, RSM API · appupdate

### Community 59 - "build.rs"
Cohesion: 0.33
Nodes (6): GET /api/clans, POST /api/clans/{clanId}/cancel-invite, POST /api/clans/{clanId}/disband, POST /api/clans/{clanId}/kick, POST /api/clans/{clanId}/role, RSM API · clans

### Community 60 - "RSM API · installer"
Cohesion: 0.33
Nodes (6): GET /api/installer/status, GET /api/installer/version, POST /api/installer/reset, POST /api/installer/start, POST /api/installer/stop, RSM API · installer

### Community 61 - "main.json"
Cohesion: 0.40
Nodes (4): identifier, permissions, $schema, windows

### Community 62 - "RSM API · teams"
Cohesion: 0.40
Nodes (5): GET /api/teams, POST /api/teams/{teamId}/disband, POST /api/teams/{teamId}/kick, POST /api/teams/{teamId}/promote, RSM API · teams

## Knowledge Gaps
- **214 isolated node(s):** `Float`, `Ignored`, `Int`, `Close`, `Open` (+209 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 385 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `RSM Web capability comparison` connect `RSM API · mods` to `RSM API · appupdate`, `api/src/lib.rs`, `Server workspaces`, `steamcmd/src/lib.rs`, `Local server connection`, `RustForge`, `RSM API · wipes`?**
  _High betweenness centrality (0.268) - this node is a cross-community bridge._
- **What connects `Float`, `Ignored`, `Int` to the rest of the system?**
  _214 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `RustForgePlayers` be split into smaller, more focused modules?**
  _Cohesion score 0.09023569023569024 - nodes in this community are weakly interconnected._
- **Why does `Overview recent kills and deaths` connect `Server workspaces` to `RSM Web capability comparison`, `Profile`, `activity.rs`?**
  _High betweenness centrality (0.240) - this node is a cross-community bridge._
- **Should `files.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1494949494949495 - nodes in this community are weakly interconnected._
- **Why does `RSM Web endpoint catalog` connect `RustForge` to `RSM API · appupdate`, `RSM API · files`, `RSM API · automation`, `RSM API · notes`, `RSM API · mods`, `RSM API · mods`, `RSM API · reports`, `RSM API · clans`, `RSM API · installer`, `main.json`, `path`, `RSM API · reports`, `RSM API · teams`, `build.rs`, `RSM API · installer`, `RSM API · teams`?**
  _High betweenness centrality (0.238) - this node is a cross-community bridge._
- **Should `RustForgePlayers` be split into smaller, more focused modules?**
  _Cohesion score 0.10520487264673312 - nodes in this community are weakly interconnected._
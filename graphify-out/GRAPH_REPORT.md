# Graph Report - rust-server-manager  (2026-12-12)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1340 nodes · 3377 edges · 65 communities (62 shown, 3 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 170 edges (avg confidence: 0.87)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `95b83882`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- RustForgePlayers
- main.js
- RustForgePlayers
- files.rs
- RustForgePlayers
- esc
- App
- RSM API · mods
- server.rs
- RSM API · automation
- Server workspaces
- icon
- RSM API · mods
- analytics.rs
- activity.rs
- RSM API · mods
- Local server connection
- world.rs
- RSM API · files
- ui.js
- logger
- RSM API · wipes
- path
- catalog.rs
- path
- Local server connection
- result
- RustForge
- Desktop shell and Tauri IPC
- RSM API · wipes
- operations.rs
- RSM API · discord
- tauri.conf.json
- RSM API · demos
- Recovery and data quality
- src-tauri/src/branches.rs
- RSM API · appupdate
- server-tools.js
- profile-form.js
- RSM API · files
- main.json
- rcon/src/lib.rs
- RSM API · files
- Per-instance Analytics workspace
- Bounded per-instance WebRCON chat journal
- RSM API · wipes
- storage/src/lib.rs
- World map
- rustforge
- Overview recent kills and deaths
- rustforge
- RSM API · reports
- RSM API · clans
- RSM API · installer
- Workspace
- RSM API · demos
- RSM API · reports
- RSM API · appupdate
- RSM API · appupdate
- build.rs
- RSM API · appupdate
- main.json
- RSM API · installer
- build.rs

## God Nodes (most connected - your core abstractions)
1. `t()` - 95 edges
2. `App` - 90 edges
3. `Profile` - 83 edges
4. `esc()` - 81 edges
5. `RustForgePlayers` - 38 edges
6. `icon()` - 38 edges
7. `card()` - 35 edges
8. `empty()` - 30 edges
9. `RSM API · players` - 29 edges
10. `title()` - 27 edges

## Surprising Connections (you probably didn't know these)
- `Open a live player profile from a world-map marker` --semantically_similar_to--> `Shared detached player profile window`  [INFERRED] [semantically similar]
  README.md → docs/architecture.md
- `Plugins workspace` --semantically_similar_to--> `Framework installation, switching and repair`  [INFERRED] [semantically similar]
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
- **Persistent local maintenance, recovery and scheduling** — docs_architecture_sqlite_operation_run_journal, docs_architecture_manual_scheduled_restore_recovery_queue, docs_architecture_late_wipe_operator_approval, docs_architecture_durable_wipe_and_restore_rename_plan, docs_architecture_rename_crash_reconciliation_by_paths, docs_architecture_continue_or_rollback_pending_maintenance, docs_architecture_pending_maintenance_startup_gate [EXTRACTED 1.00]
- **WebRCON identity through map markers to a detached player profile** — docs_architecture_marker_steam_id, docs_architecture_live_player_markers, docs_architecture_marker_native_buttons, docs_architecture_player_profile_window_key, docs_architecture_detached_player_profile [EXTRACTED 1.00]
- **Local instance save, installation and launch** — docs_architecture_automatic_local_instance_root, docs_architecture_save_install_start, docs_architecture_installed_framework_marker, docs_architecture_steamcmd_validate_app_258550, docs_architecture_startup_readiness [EXTRACTED 1.00]
- **Local plugin acquisition, management and activation** — docs_architecture_plugin_source_installation, docs_architecture_plugin_provider_tracking, docs_architecture_plugin_disable_retained_script, docs_architecture_plugin_removal_trash, docs_architecture_plugin_activation_confirmation [EXTRACTED 1.00]
- **Prioritized WebRCON snapshots, telemetry gaps and Analytics presentation** — docs_architecture_bounded_control_and_telemetry_queues, docs_architecture_shared_per_instance_server_and_roster_snapshots, docs_architecture_evicted_telemetry_sequence_watermark, docs_architecture_visible_telemetry_data_gap_marker, docs_architecture_async_analytics_widgets_from_shared_snapshot, docs_architecture_analytics_cards_for_empty_instance [EXTRACTED 1.00]
- **Analytics counts and intervals derived from player sessions** — docs_architecture_player_sessions_sqlite, docs_architecture_analytics_visits, docs_architecture_analytics_unique_players, docs_architecture_analytics_returning_players, docs_architecture_analytics_play_time, docs_architecture_analytics_open_session_cutoff, docs_architecture_analytics_completed_sessions, docs_architecture_analytics_peak_concurrency [EXTRACTED 1.00]
- **Analytics snapshot scope and refresh lifecycle** — docs_architecture_analytics_workspace, docs_architecture_player_sessions_sqlite, docs_architecture_analytics_snapshot_period, docs_architecture_analytics_local_days, docs_architecture_analytics_refresh_trigger [EXTRACTED 1.00]
- **RustForge live combat feed** — docs_architecture_rustforge_players_plugin, docs_architecture_ordered_player_journal, docs_architecture_sqlite_combat_journal, docs_architecture_ingested_fight_desktop_event, docs_architecture_overview_recent_activity [EXTRACTED 1.00]
- **Verified and retained local backup scopes** — docs_architecture_world_directory_snapshot, docs_architecture_full_server_data_backup, docs_architecture_backup_shared_archive_limits, docs_architecture_streamed_backup_crc_and_path_validation, docs_architecture_ten_archives_per_scope_and_legacy_retention, docs_architecture_running_backup_save_stop_restart [EXTRACTED 1.00]

## Communities (65 total, 3 thin omitted)

### Community 0 - "RustForgePlayers"
Cohesion: 0.06
Nodes (77): enable_player_telemetry(), install_script(), script_path(), activation(), applied_message(), apply(), apply_plugin_config(), Change (+69 more)

### Community 1 - "main.js"
Cohesion: 0.10
Nodes (47): drawBuild(), activate(), analyticsOptions, buildRequests, call(), checkBuild(), closedNavigation, confirmAction() (+39 more)

### Community 2 - "RustForgePlayers"
Cohesion: 0.10
Nodes (33): Day, DayUsage, player_analytics(), PlayerUsage, read(), Snapshot, Action, duration() (+25 more)

### Community 4 - "RustForgePlayers"
Cohesion: 0.06
Nodes (39): plugin_release(), Administration workspaces, Approved HTTPS plugin icon host, Carbon plugin paths and reload, Newer catalog version indicator, Collapsible desktop navigation groups, Combined command reference index, Console keyboard completion suggestions (+31 more)

### Community 5 - "esc"
Cohesion: 0.15
Nodes (36): actionLabel(), actionNames, actor(), ctl(), detachedPlayerPage(), empty(), fightList(), history() (+28 more)

### Community 6 - "App"
Cohesion: 0.18
Nodes (28): analyticsPage(), boundaries(), duration(), durations, formatNumber(), fullDay(), histogram(), metrics (+20 more)

### Community 7 - "RSM API · mods"
Cohesion: 0.24
Nodes (30): referencePage(), buildCard(), configPage(), preferencesPage(), toolPage(), action(), apiDetail(), apiPage() (+22 more)

### Community 8 - "server.rs"
Cohesion: 0.16
Nodes (19): forget_world(), wipe(), finished(), install(), install_framework(), installed_framework(), maintenance(), reserve() (+11 more)

### Community 9 - "RSM API · automation"
Cohesion: 0.12
Nodes (20): branch_catalog(), BranchOption, build_status(), BuildStatus, CachedCatalog, Catalog, refresh(), response() (+12 more)

### Community 10 - "Server workspaces"
Cohesion: 0.08
Nodes (24): crates/api, Steam branch metadata, Cargo workspace, crates/core, Embedded console after manual lifecycle actions, English and Russian JSON dictionaries, Facepunch dedicated server guide, Ferrite new-engine Steam branch (+16 more)

### Community 11 - "icon"
Cohesion: 0.11
Nodes (25): Analytics cards visible on an empty instance, Asynchronous analytics widgets share one read-only snapshot, Shared 16 GiB expanded size and 25,000-entry ZIP limits, Operator continues or rolls back interrupted maintenance, Persisted wipe and restore rename plan, RustForgePlayers 1.1 evicted journal sequence watermark, Full server-data backup, Independent map render slots (+17 more)

### Community 12 - "RSM API · mods"
Cohesion: 0.07
Nodes (29): DELETE /api/inventory/loadouts/{id}, GET /api/inventory/items, GET /api/inventory/loadouts, GET /api/players, GET /api/players/admin-commands, GET /api/players/auth-changes, GET /api/players/bans, GET /api/players/bans/live (+21 more)

### Community 13 - "analytics.rs"
Cohesion: 0.15
Nodes (19): add_schedule(), console_command(), console_logs(), download_file(), list_files(), manage_file(), open_console(), open_server_window() (+11 more)

### Community 14 - "activity.rs"
Cohesion: 0.14
Nodes (13): downloads(), fetch(), limited(), panel(), panel_client(), PanelResponse, Upload, ensure() (+5 more)

### Community 15 - "RSM API · mods"
Cohesion: 0.10
Nodes (24): RustForge architecture, crates/storage, Rust workspace state, Automatic dedicated roots and save-install-start, RSM Web capability comparison, Rust server.cfg, Facepunch console commands, Facepunch WebRCON (+16 more)

### Community 16 - "Local server connection"
Cohesion: 0.08
Nodes (25): DELETE /api/plugins/{filename}, GET /api/mods/carbon/modules, GET /api/mods/carbon/modules/{name}/config, GET /api/mods/oxide/config, GET /api/mods/oxide/version, GET /api/mods/status, GET /api/plugins/check-updates, GET /api/plugins/codefling/purchased (+17 more)

### Community 17 - "world.rs"
Cohesion: 0.18
Nodes (17): Activity, capture(), Chat, chat_lines(), chat_path(), ChatLine, flush(), Point (+9 more)

### Community 18 - "RSM API · files"
Cohesion: 0.12
Nodes (9): origin(), Result, slug(), validate_ssh(), Connections, Link, run_socket(), Bounded WebRCON control and telemetry queues (+1 more)

### Community 19 - "ui.js"
Cohesion: 0.10
Nodes (17): Export console history, Export server output, First-line stdout and stderr capture, Interrupted and unknown outcomes tracked separately from known failures, crates/metrics, WebRCON capability boundary, Native moderation and inventory via WebRCON, Dispatched WebRCON commands never replayed after timeout (+9 more)

### Community 20 - "logger"
Cohesion: 0.12
Nodes (15): Automatic local instance root, branch_catalog, Branch and installation flow, Installed framework marker, Local server lifecycle, Local save-install-start operation, Facepunch procedural generation configuration, Automatic dedicated folder (+7 more)

### Community 21 - "RSM API · wipes"
Cohesion: 0.11
Nodes (21): Operator approval for wipes more than 60 seconds late, Distinct Local, SSH/WebRCON and RSM Web capabilities, Shared per-instance lane for manual lifecycle, scheduled runs, restores and crash recovery, Missed backup catch-up after reopening the desktop, Deduplication by schedule ID and due timestamp, Removing a schedule cancels queued runs and pending approvals, Schedule advancement skips elapsed repetitions, Scheduled local world wipe (+13 more)

### Community 22 - "path"
Cohesion: 0.15
Nodes (12): candidates(), interrupted_maintenance(), map_files(), MapCache, MapFile, MapSlot, open_fight_map(), recover_maintenance() (+4 more)

### Community 23 - "catalog.rs"
Cohesion: 0.11
Nodes (20): open_player_profile(), Background player collection, Combat hit context before deaths, Shared detached player profile window, IPinfo player network metadata, Two-second journal and eight-second roster polling, Clickable live player markers, Steam ID from the authoritative WebRCON roster (+12 more)

### Community 24 - "path"
Cohesion: 0.15
Nodes (14): frameworks, mountFramework(), drawGameActivity(), applyPreferences(), defaultPreferences, preferenceKey, preferences(), savePreferences() (+6 more)

### Community 25 - "Local server connection"
Cohesion: 0.14
Nodes (8): download(), Framework, framework_options(), FRAMEWORKS, release(), supports(), next_occurrence(), Schedule

### Community 26 - "result"
Cohesion: 0.20
Nodes (14): database(), endpoint_ip(), enrich_player(), player_detail(), player_directory(), player_fights(), player_telemetry_state(), provider() (+6 more)

### Community 27 - "RustForge"
Cohesion: 0.24
Nodes (19): plugin_catalog(), Catalog, client(), compatible(), details(), Game, github_json(), github_script() (+11 more)

### Community 28 - "Desktop shell and Tauri IPC"
Cohesion: 0.14
Nodes (6): CONSOLE_HISTORY, Log, Operation, pipe(), Runtime, shutdown_job()

### Community 29 - "RSM API · wipes"
Cohesion: 0.10
Nodes (21): DELETE /api/automations/{id}, GET /api/automation/config, GET /api/automation/log, GET /api/automation-runs, GET /api/automation-runs/{id}, GET /api/automations, GET /api/automations/catalog, GET /api/automations/{id} (+13 more)

### Community 30 - "operations.rs"
Cohesion: 0.19
Nodes (8): automatic(), decide_operation(), Gate, Journal, manual(), operation_history(), Run, run_queue()

### Community 32 - "tauri.conf.json"
Cohesion: 0.18
Nodes (19): blend(), Field, field(), Bytes, Float, Ignored, Int, line() (+11 more)

### Community 33 - "RSM API · demos"
Cohesion: 0.10
Nodes (20): RSM Web endpoint catalog, GET /api/chat-logs, GET /api/chat-logs/players, GET /api/config, GET /api/installer/settings, GET /api/leaderboard, GET /api/rustmaps/preview, GET /api/teams (+12 more)

### Community 34 - "Recovery and data quality"
Cohesion: 0.13
Nodes (18): dependencies, lucide@npm:lucide-static@^0.468.0, @tauri-apps/api@^2.0.0, devDependencies, @tauri-apps/cli@^2.0.0, vite@^6.4.0, name, private (+10 more)

### Community 35 - "src-tauri/src/branches.rs"
Cohesion: 0.24
Nodes (15): frameworkPanel(), compareVersions(), pluginCard(), pluginControl(), releaseStatus(), mountConfig(), mountPlugins(), checkReleases() (+7 more)

### Community 36 - "RSM API · appupdate"
Cohesion: 0.11
Nodes (17): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+9 more)

### Community 37 - "server-tools.js"
Cohesion: 0.18
Nodes (6): lifecycle(), systemctl(), command(), install_command(), steam_command(), STEAMCMD_URL

### Community 38 - "profile-form.js"
Cohesion: 0.23
Nodes (13): configure(), configureMap(), defaultProfile(), fallbackBranches, labels, modes, nextPorts(), openProfileForm() (+5 more)

### Community 39 - "RSM API · files"
Cohesion: 0.17
Nodes (11): ctl(), mapLayers, mountChat(), mountMap(), choose(), draw(), paintHeat(), mountServerTool() (+3 more)

### Community 40 - "main.json"
Cohesion: 0.13
Nodes (4): stopped(), framework_status(), App, SnapshotSlot

### Community 41 - "rcon/src/lib.rs"
Cohesion: 0.17
Nodes (4): Call, Reply, send_call(), UNKNOWN

### Community 42 - "RSM API · files"
Cohesion: 0.26
Nodes (13): applicable(), common, description(), getCommands(), mountCompletion(), accept(), paint(), update() (+5 more)

### Community 43 - "Per-instance Analytics workspace"
Cohesion: 0.25
Nodes (13): Average and duration distribution of completed sessions started in the period, Local daily boundaries with daylight-saving transitions, Last observation cutoff for open sessions, Peak concurrent players from overlapping session intervals, Play time clipped to the selected period, Returning players with a prior recorded session, Analytics snapshot period, Unique players including sessions in progress at period start (+5 more)

### Community 44 - "Bounded per-instance WebRCON chat journal"
Cohesion: 0.14
Nodes (14): GET /api/files/list, GET /api/files/read, GET /api/files/roots, GET /api/files/tail, POST /api/files/create, POST /api/files/delete, POST /api/files/download-ticket, POST /api/files/extract (+6 more)

### Community 45 - "RSM API · wipes"
Cohesion: 0.33
Nodes (6): recover(), run(), logger(), player_connection(), rcon(), telemetry()

### Community 46 - "storage/src/lib.rs"
Cohesion: 0.15
Nodes (13): DELETE /api/map-lists/{id}, GET /api/map-lists, GET /api/wipes/forced-schedule, GET /api/wipes/history, GET /api/wipes/schedule, GET /api/wipes/scheduled, POST /api/map-lists, POST /api/wipes/run (+5 more)

### Community 47 - "World map"
Cohesion: 0.20
Nodes (9): Fight links to historical terrain, Historical maps without live activity, crates/map, Facepunch world map format, Native Rust map and sampled activity, Live map version and session boundary, Generated map and remote HTTPS map sources, Sampled activity layers (+1 more)

### Community 48 - "rustforge"
Cohesion: 0.40
Nodes (11): rustforge, rustforge-api, rustforge-core, rustforge-map, rustforge-metrics, rustforge-plugins, rustforge-process, rustforge-rcon (+3 more)

### Community 49 - "Overview recent kills and deaths"
Cohesion: 0.22
Nodes (10): Recorded attacker and death cause, Desktop refresh after ingested fight records, Overview recent kills and deaths, Shared backend for main and detached windows, SQLite combat journal, Instance dashboard, Responsive overview workspace, RustForgePlayers live kill and death feed (+2 more)

### Community 50 - "rustforge"
Cohesion: 0.20
Nodes (7): Build and formatting checks, Remote WebRCON connection, Windows build prerequisites, RSM Web connection, RustForge, Tauri 2, Windows build

### Community 51 - "RSM API · reports"
Cohesion: 0.20
Nodes (10): GET /api/discord/channels, GET /api/discord/config, GET /api/discord/groups, GET /api/discord/members, GET /api/discord/status, POST /api/discord/avatar, POST /api/discord/test-connection, PUT /api/discord/config (+2 more)

### Community 52 - "RSM API · clans"
Cohesion: 0.20
Nodes (10): GET /api/server/history, GET /api/server/metrics-history, GET /api/server/status, POST /api/server/command, POST /api/server/kill, POST /api/server/restart, POST /api/server/save, POST /api/server/start (+2 more)

### Community 53 - "RSM API · installer"
Cohesion: 0.22
Nodes (9): DELETE /api/demos/{id}, GET /api/demos, GET /api/demos/status, PATCH /api/demos/{id}, POST /api/demos/download-ticket, POST /api/demos/start, POST /api/demos/stop, PUT /api/demos/auto/{steamId} (+1 more)

### Community 54 - "Workspace"
Cohesion: 0.32
Nodes (3): workspace(), Store, Workspace

### Community 55 - "RSM API · demos"
Cohesion: 0.33
Nodes (6): DELETE /api/dashboards/{id}, GET /api/dashboards, GET /api/dashboards/{id}, POST /api/dashboards, PUT /api/dashboards/{id}, RSM API · dashboard

### Community 56 - "RSM API · reports"
Cohesion: 0.33
Nodes (6): DELETE /api/reports/{id}, GET /api/reports, GET /api/reports/{id}, GET /api/reports/{id}/image, PATCH /api/reports/{id}, RSM API · reports

### Community 57 - "RSM API · appupdate"
Cohesion: 0.33
Nodes (6): GET /api/app-update/log, GET /api/app-update/status, POST /api/app-update/check, POST /api/app-update/restore, POST /api/app-update/start, RSM API · appupdate

### Community 58 - "RSM API · appupdate"
Cohesion: 0.33
Nodes (6): GET /api/clans, POST /api/clans/{clanId}/cancel-invite, POST /api/clans/{clanId}/disband, POST /api/clans/{clanId}/kick, POST /api/clans/{clanId}/role, RSM API · clans

### Community 59 - "build.rs"
Cohesion: 0.33
Nodes (6): GET /api/installer/status, GET /api/installer/version, POST /api/installer/reset, POST /api/installer/start, POST /api/installer/stop, RSM API · installer

### Community 60 - "RSM API · appupdate"
Cohesion: 0.40
Nodes (4): identifier, permissions, $schema, windows

### Community 61 - "main.json"
Cohesion: 0.40
Nodes (5): DELETE /api/notes/{slug}, GET /api/notes, POST /api/notes, PUT /api/notes/{slug}, RSM API · notes

### Community 62 - "RSM API · installer"
Cohesion: 0.50
Nodes (4): remove_profile(), Entry, credential(), forget_secret()

### Community 63 - "build.rs"
Cohesion: 0.83
Nodes (3): collect(), collect_events(), run()

## Knowledge Gaps
- **226 isolated node(s):** `Full`, `World`, `Float`, `Ignored`, `Int` (+221 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 414 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `RSM Web capability comparison` connect `RSM API · mods` to `RSM API · demos`, `RustForgePlayers`, `World map`, `Overview recent kills and deaths`, `ui.js`, `logger`, `RSM API · wipes`?**
  _High betweenness centrality (0.257) - this node is a cross-community bridge._
- **What connects `Full`, `World`, `Float` to the rest of the system?**
  _226 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `RustForgePlayers` be split into smaller, more focused modules?**
  _Cohesion score 0.05881188118811881 - nodes in this community are weakly interconnected._
- **Why does `RSM Web endpoint catalog` connect `RSM API · demos` to `Bounded per-instance WebRCON chat journal`, `RSM API · mods`, `storage/src/lib.rs`, `RSM API · mods`, `Local server connection`, `rustforge`, `RSM API · reports`, `main.json`, `RSM API · installer`, `RSM API · clans`, `RSM API · demos`, `RSM API · reports`, `RSM API · appupdate`, `RSM API · appupdate`, `build.rs`, `RSM API · wipes`?**
  _High betweenness centrality (0.244) - this node is a cross-community bridge._
- **Should `main.js` be split into smaller, more focused modules?**
  _Cohesion score 0.10448979591836735 - nodes in this community are weakly interconnected._
- **Why does `RustForge architecture` connect `RSM API · mods` to `Server workspaces`, `ui.js`, `RustForgePlayers`, `logger`?**
  _High betweenness centrality (0.192) - this node is a cross-community bridge._
- **Should `RustForgePlayers` be split into smaller, more focused modules?**
  _Cohesion score 0.0975177304964539 - nodes in this community are weakly interconnected._
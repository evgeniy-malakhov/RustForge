import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import './style.css';
import { detachedPlayerPage, mountPlayerWorkspace, moderationForm, playerWorkspacePage } from './features/players.js';
import { analyticsPage, mountAnalytics } from './features/analytics.js';
import { openProfileForm, profileSubmission, refreshBranchList } from './features/instances/profile-form.js';
import catalog from './rsm-api.json';
import { t } from './i18n/messages.js';
import { applyPreferences, preferences, preferenceKey, preferencesPage, savePreferences } from './features/preferences.js';
import { mountServerTool, toolNames, toolPage } from './features/server-tools.js';
import { buildCard, configPage, drawBuild, mountConfig, mountPlugins, pluginsPage } from './features/plugin-manager.js';
import { frameworkPanel, mountFramework } from './features/frameworks.js';
import { drawGameActivity } from './features/game-activity.js';
import { mountCompletion, mountReference, referenceButton, referencePage } from './features/console-commands.js';
import { esc, icon, button, badge, select, selectControl, field, empty, fmtBytes, time, date, modeName, valueOf, table, card, title, download } from './ui.js';

const root = document.querySelector('#app');
const queryParams = new URLSearchParams(location.search);
const consoleId = queryParams.get('console');
const requestedTool = queryParams.get('tool');
const tool = ['plugin-config', 'player-profile'].includes(requestedTool) || Object.hasOwn(toolNames, requestedTool) ? requestedTool : null;
const configPlugin = queryParams.get('plugin') || '';
const detachedPlayer = queryParams.get('steam') || '';
const detachedId = consoleId || (tool && queryParams.get('instance'));
const desktop = isTauri();
let disposeTool = () => {};
let pageController;
let refreshPlayers = () => {};
const analyticsOptions = { period:'30', metric:'visits', notify:toast };
let dashboardLayout = {};
try { dashboardLayout = JSON.parse(localStorage.getItem('rustforge-dashboard-layout') || '{}') ?? {}; } catch {}
let closedNavigation = {};
try { closedNavigation = JSON.parse(localStorage.getItem('rustforge-navigation-groups') || '{}') ?? {}; } catch {}
const state = {
  workspace: { profiles: [], jobs: [], notes: {} },
  id: detachedId || localStorage.getItem('rustforge-active') || '',
  page: tool || (consoleId ? 'console' : 'overview'),
  status: new Map(), history: new Map(), panelMetricsAt: new Map(), logs: [], after: 0,
  filter: '', logType: '', logCount: 350, pending: new Set(), path: '', entries: [], edit: null,
  endpoint: catalog[0], modules: '', result: null, detail: '', query: '',
  runtimeError: '', prefs: preferences(), mobileNav: false,
  commandCatalog: new Map(), buildStatus: new Map(),
};

const navigation = [
  ['server', 'Server operations', 'server', [['overview', 'Overview', 'layout-dashboard'], ['console', 'Live console', 'terminal'],
    ['players', 'Players', 'users'], ['analytics', 'Analytics', 'activity'], ['map', 'World map', 'map'], ['chat', 'Chat log', 'list']]],
  ['software', 'Server software', 'package', [['install', 'Install & mods', 'download'], ['plugins', 'Plugins', 'layers'], ['files', 'Files & config', 'folder-tree']]],
  ['management', 'Management', 'settings', [['instances', 'Instances', 'server'], ['maintenance', 'Maintenance', 'archive'], ['automation', 'Automation', 'timer']]],
  ['tools', 'Tools', 'braces', [['commands', 'Command reference', 'list'], ['notes', 'Notes', 'notebook-pen'], ['api', 'RSM Web API', 'braces']]],
];
const pages = { ...Object.fromEntries(navigation.flatMap(([, , , items]) => items.map(([id, name]) => [id, name]))), preferences: 'App settings' };
const profile = () => state.workspace.profiles.find(item => item.id === state.id);
const readStatus = () => state.status.get(state.id);
const action = (label, name, image, style = '', data = '') => button(label, name, image, style, data);
const attr = (key, value) => `data-${key}="${esc(value)}"`;
const connection = status => status?.state === 'Online' ? 'green' : status?.state === 'Stopped' || !status ? 'neutral' : 'amber';
const statusLabel = item => state.status.get(item?.id)?.state ?? (item?.mode === 'panel' ? 'API profile' : 'Idle');
const call = (name, data = {}) => {
  if (!desktop) return Promise.reject('Open RustForge in the Tauri desktop application to use server controls.');
  return invoke(name, data);
};

function render() {
  disposeTool();
  pageController?.abort();
  pageController = new AbortController();
  applyPreferences(state.prefs);
  if (detachedId) {
    root.innerHTML = `<div class="detached"><main>${page()}</main></div><dialog id="dialog"></dialog><div id="toast" role="status"></div>`;
    mountPage();
    return;
  }
  const active = profile();
  const nav = navigation.map(([group, label, image, items]) => {
    const current = items.some(([id]) => id === state.page);
    const open = state.prefs.compact || !(closedNavigation[group] ?? (group === 'tools' && !current));
    return `<details class="nav-group${current ? ' current-group' : ''}" data-nav-group="${group}" ${open ? 'open' : ''}>
      <summary class="nav-label" data-nav-toggle="${group}">${icon(image)}<span>${esc(t(label))}</span>${icon('chevron-down')}</summary><div class="nav-leaves">
      ${items.map(([id, itemLabel, itemImage]) => `<button class="nav-item ${state.page === id ? 'selected' : ''}" data-action="navigate" data-page="${id}" title="${esc(t(itemLabel))}" ${state.page === id ? 'aria-current="page"' : ''}>${icon(itemImage)}<span class="nav-name">${esc(t(itemLabel))}</span>${id === 'instances' ? `<span class="nav-count">${state.workspace.profiles.length}</span>` : ''}</button>`).join('')}</div></details>`;
  }).join('');
  root.innerHTML = `<div class="shell${state.prefs.compact ? ' compact' : ''}${state.mobileNav ? ' drawer-open' : ''}">
    <button type="button" class="sidebar-scrim" data-action="drawer" aria-label="${esc(t('Close navigation'))}"></button><aside class="sidebar">
    <div class="brand"><span class="mark">${icon('flame')}</span><span><strong>RustForge</strong><small>${esc(t('Server manager'))}</small></span></div>
    <div class="workspace-picker"><span class="server-mark">${icon('server')}</span><div><small>${esc(t('Active instance'))}</small>
    ${selectControl('instance', active ? state.workspace.profiles.map(item => [item.id, item.name]) : [['', t('No instance selected')]], state.id, `id="instance" aria-label="${esc(t('Active instance'))}"`, false)}</div></div>
    <nav>${nav}</nav>
    <div class="sidebar-footer"><button class="nav-item ${state.page === 'preferences' ? 'selected' : ''}" data-action="navigate" data-page="preferences" title="${esc(t('App settings'))}">${icon('settings')}<span class="nav-name">${esc(t('App settings'))}</span></button>
    <div class="footer-meta"><span class="dot ${desktop ? 'green' : 'neutral'}"></span>${esc(t(desktop ? 'Desktop ready' : 'Browser preview'))}<span>v0.1.0</span></div></div>
    </aside><div class="work-area"><header class="topbar"><div class="breadcrumb">
    <button class="button quiet nav-toggle" data-action="nav-toggle" aria-label="${esc(t('Toggle navigation'))}" title="${esc(t('Toggle navigation'))}">${icon('menu')}</button>
    <span class="breadcrumb-root">${esc(t('Workspace'))}</span> ${icon('chevron-right')} <strong>${esc(t(pages[state.page]))}</strong></div>
    <div class="actions"><button class="button quiet command-palette" data-action="palette">${icon('search')}<span>${esc(t('Find a page'))}</span><kbd>Ctrl K</kbd></button>
    ${action('Add instance', 'new', 'plus', 'primary')}</div></header>
    <main id="main">${state.runtimeError ? `<div class="notice error">${esc(state.runtimeError)}</div>` : ''}${page()}</main>
    <footer class="status-bar"><span>${icon('shield-check')} ${esc(active ? modeName(active.mode) : t('Workspace initialized'))}</span><span id="footer-status">${esc(t(active ? statusLabel(active) : 'No active instance'))}</span></footer></div></div>
    <dialog id="dialog"></dialog><div id="toast" role="status"></div>`;
  mountPage();
}

function mountPage() {
  const active = profile();
  const signal = pageController.signal;
  if (state.page === 'overview' && !detachedId) drawOverview();
  if (state.page === 'console') {
    drawLogs();
    mountCompletion(root.querySelector('[data-form="command"]'), active, call, state.commandCatalog, signal);
  }
  updateLifecycleControls();
  refreshPlayers = mountPlayerWorkspace(root.querySelector('[data-player-workspace]'), active, call, {
    openModeration: managePlayer, confirm: confirmAction, notice: toast, initialSteam:tool === 'player-profile' ? detachedPlayer : '',
  }, signal);
  mountAnalytics(root.querySelector('[data-analytics]'), active, call, signal, analyticsOptions);
  if (state.page === 'api') endpointList();
  if (state.page === 'install' && active?.mode === 'local') {
    const existing = state.buildStatus.get(active.id);
    if (existing) drawBuild(root.querySelector('[data-build-details]'), existing, date);
    checkBuild(false);
  }
  mountPlugins(root.querySelector('[data-plugin-workspace]'), state.id, call, confirmAction, signal);
  mountFramework(root.querySelector('[data-framework-panel]'), active, call, signal);
  mountConfig(root.querySelector('[data-plugin-editor]'), state.id, configPlugin, call, signal);
  mountReference(root.querySelector('[data-command-reference]'), active, call, state.commandCatalog, name => {
    navigate('console');
    const input = root.querySelector('[data-form="command"] input');
    if (input) { input.value = name + ' '; input.focus(); input.dispatchEvent(new Event('input')); }
  }, signal);
  disposeTool = mountServerTool({ host: root.querySelector('[data-server-tool]'), profile: profile(), call, confirmAction, notify: toast });
}

function page() {
  switch (state.page) {
    case 'console': return consolePage();
    case 'players': return playersPage();
    case 'player-profile': return profile() && /^76561\d{12}$/.test(detachedPlayer) ? detachedPlayerPage(profile()) : unavailable('Player profile');
    case 'analytics': {
      const active = profile();
      if (!active) return unavailable('Analytics');
      if (active.mode === 'panel') return unavailable('Analytics', 'Select a local or direct WebRCON instance.');
      return analyticsPage(active, analyticsOptions.period);
    }
    case 'commands':
      if (!profile()) return unavailable('Command reference');
      return profile().mode === 'panel' ? panelRedirect('Command reference', 'server') : referencePage();
    case 'plugins': return pluginsPage(profile());
    case 'plugin-config': return configPage(configPlugin);
    case 'install': return installPage();
    case 'files': return filesPage();
    case 'automation': return schedulePage();
    case 'instances': return instancesPage();
    case 'notes': return notesPage();
    case 'api': return apiPage();
    case 'map': case 'chat': case 'maintenance': return toolPage(state.page, profile(), Boolean(detachedId));
    case 'preferences': return preferencesPage(state.prefs);
    default: return overview();
  }
}

function unavailable(name, message = 'Create or select an instance to continue.') {
  return title(name, message) + card('Instance required', empty('server', 'No compatible instance selected', message,
    action('Manage instances', 'navigate', 'server', '', 'data-page="instances"')));
}

function overview() {
  const active = profile();
  const operations = canControl(active);
  return title('Server overview', 'Monitor performance, players, and server activity in one place.',
    active ? action('Instance settings', 'settings', 'settings') : action('Add a server', 'new', 'plus')) +
    `<section class="hero"><div class="hero-icon">${icon('server')}</div><div class="hero-copy">
      <div class="eyebrow">${esc(t('Active instance'))}</div><h2>${esc(active?.name || t('Your fleet starts here'))}</h2>
      <p>${active ? esc(`${modeName(active.mode)}${active.mode === 'local' ? ` · ${active.branch} · ${active.framework}` : ''}`) :
        esc(t('Install a Rust server on this machine or connect one you already run.'))}</p></div>
      <div class="hero-actions"><div id="live-state">${badge(active ? statusLabel(active) : 'No instance', connection(readStatus()))}</div>
      ${operations ? serverControls(active) :
        active?.mode === 'panel' ? action('Open API', 'navigate', 'braces', 'primary', 'data-page="api"') :
        active ? action('Open console', 'navigate', 'terminal', 'primary', 'data-page="console"') : action('Create instance', 'new', 'plus', 'primary')}</div>
    </section>
    <div id="maintenance-alert" class="notice error maintenance-alert" hidden><div><strong>${esc(t('Interrupted maintenance'))}</strong>
      <p>${esc(t('Resolve interrupted maintenance before starting the server.'))}</p></div>
      ${action('Review recovery','navigate','archive','','data-page="maintenance"')}</div>
    ${active ? `<div class="server-shortcuts" aria-label="${esc(t('Server tools'))}">${[
      ['map', 'map', 'Terrain and live activity'], ['chat', 'list', 'Messages and channels'],
      ['maintenance', 'archive', 'Wipes, restarts and backups'], ['console', 'terminal', 'Logs and commands'],
    ].map(([key, image, description]) => `<div class="server-shortcut"><button type="button" class="shortcut-main" data-action="navigate" data-page="${key}">
      <span class="fleet-icon">${icon(image)}</span><span><strong>${esc(t(toolNames[key] || 'Live console'))}</strong>
      <small>${esc(t(description))}</small></span></button><button class="button quiet shortcut-popout" type="button"
      data-action="${key === 'console' ? 'detach' : 'open-tool'}" data-tool="${key}" aria-label="${esc(t('Open in window'))}" title="${esc(t('Open in window'))}">${icon('external-link')}</button></div>`).join('')}</div>` : ''}
    <div id="metrics" class="metrics"></div>
    <div class="dashboard-grid">
      ${dashboardCard('performance', 'Server performance', `<div class="chart-body"><div class="chart-heading"><div><span>${esc(t('Server FPS'))}</span><strong id="chart-number">—</strong></div>
      <span class="chart-legend"><span class="dot orange"></span> ${esc(t('Live samples'))}</span></div>
      <div class="chart-wrap"><canvas id="chart" aria-label="${esc(t('Server FPS history'))}"></canvas><div id="chart-empty">${esc(t('Waiting for server telemetry'))}</div></div>
      <div class="chart-axis"><span>${esc(t('Earlier'))}</span><span>${esc(t('Now'))}</span></div></div>`, '', 'activity')}
      ${active && active.mode !== 'panel' ? dashboardCard('recent', 'Recent activity', '<div class="recent-activity" id="recent-activity" aria-live="polite"></div>', action('Player activity', 'navigate', 'users', 'quiet', 'data-page="players"'), 'activity') : ''}
      ${dashboardCard('details', 'Instance details', '<div id="details" class="detail-list"></div>', active ? action('Telemetry', 'telemetry', 'external-link', 'quiet') : '', 'list')}
      ${dashboardCard('fleet', 'Fleet', `<div class="fleet">${state.workspace.profiles.length ? state.workspace.profiles.map(item => `<button data-action="activate" data-id="${esc(item.id)}"><span class="fleet-icon">${icon('server')}</span><span><strong>${esc(item.name)}</strong><small>${esc(modeName(item.mode))}</small></span>${icon('chevron-right')}</button>`).join('') :
        empty('boxes', 'No servers in your fleet', 'Add a local or remote instance to get started.')}</div>`, action('All instances', 'navigate', 'arrow-up-right', 'quiet', 'data-page="instances"'), 'boxes')}
      ${dashboardCard('quick', 'Quick actions', `<div class="quick-list">
        ${quick('terminal', 'Open console', 'Run commands and view live output', 'console')}
        ${quick('package', 'Install & mods', 'Manage the build, branch and framework', 'install')}
        ${quick('users', 'Manage players', 'Review players and assign privileges', 'players')}
      </div>`, '', 'zap')}
    </div>`;
}

function canControl(active) {
  return active?.mode === 'local' || (active?.mode === 'rcon' && active.sshHost);
}

function serverControls(active) {
  return `<div class="tool-row">${action('Start', 'server', 'play', 'primary', 'data-op="start" data-lifecycle')}
    ${action('Stop', 'server', 'square', '', 'data-op="stop" data-lifecycle')}
    ${action('Restart', 'server', 'rotate-cw', '', 'data-op="restart" data-lifecycle')}
    ${active.mode === 'local' && state.page === 'console' ? action('Force stop', 'server', 'power', 'danger', 'data-op="force"') : ''}</div>`;
}

function dashboardCard(key, label, body, actions, image) {
  const { wide, collapsed } = dashboardLayout[key] || {};
  const resize = wide ? 'Reduce card' : 'Expand card';
  const fold = collapsed ? 'Show card' : 'Collapse card';
  const controls = `<button type="button" class="button quiet card-tool" data-action="layout" data-key="${key}" data-kind="wide" title="${esc(t(resize))}" aria-label="${esc(t(resize))}">${icon(wide ? 'minimize' : 'maximize')}</button>
    <button type="button" class="button quiet card-tool" data-action="layout" data-key="${key}" data-kind="collapsed" title="${esc(t(fold))}" aria-label="${esc(t(fold))}" aria-expanded="${!collapsed}">${icon(collapsed ? 'chevron-down' : 'chevron-up')}</button>`;
  return `<div class="dashboard-slot${wide ? ' wide' : ''}${collapsed ? ' collapsed' : ''}">${card(label, body, actions + controls, image)}</div>`;
}

function quick(image, name, desc, target) {
  return `<button data-action="navigate" data-page="${target}"><span class="fleet-icon">${icon(image)}</span><span><strong>${esc(t(name))}</strong><small>${esc(t(desc))}</small></span>${icon('chevron-right')}</button>`;
}

function drawOverview() {
  const status = readStatus();
  const active = profile();
  const info = status?.info;
  const fps = valueOf(info, 'Framerate', 'framerate', 'fps');
  const online = valueOf(info, 'Players', 'players');
  const cap = valueOf(info, 'MaxPlayers', 'maxplayers', 'maxPlayers');
  const metrics = [
    ['Players online', online == null ? '—' : online, cap == null ? 'Connected players' : t('of {count} slots', { count: cap }), 'users', 'orange'],
    ['Server FPS', fps == null ? '—' : Math.round(fps), 'Simulation performance', 'activity', 'green'],
    ['Process CPU', status?.cpu == null ? '—' : `${status.cpu.toFixed(0)}%`, 'Local server process', 'cpu', 'blue'],
    ['Process memory', fmtBytes(status?.memory), 'Resident memory', 'memory-stick', 'violet'],
  ];
  const host = document.querySelector('#metrics');
  if (!host) return;
  document.querySelector('#maintenance-alert').hidden=!status?.maintenancePending;
  host.innerHTML = metrics.map(([name, value, caption, image, color]) =>
    `<section class="card metric"><div><span>${esc(t(name))}</span><span class="metric-icon ${color}">${icon(image)}</span></div><strong>${esc(value)}</strong><small>${esc(t(caption))}</small></section>`).join('');
  document.querySelector('#live-state').innerHTML = badge(active ? statusLabel(active) : 'No instance', connection(status));
  document.querySelector('#footer-status').textContent = t(active ? statusLabel(active) : 'No active instance');
  const displayed = [
    ['Branch', active?.mode === 'local' ? active.branch : '—'],
    ['Game port', active?.mode === 'local' ? active.gamePort : '—'],
    ['Framework', active?.mode === 'local' ? active.framework : '—'],
    ['Queued players', valueOf(info, 'Queued', 'queued') ?? '—'],
    ['Entities', valueOf(info, 'EntityCount', 'entityCount') ?? '—'],
    ['Free disk space', fmtBytes(status?.diskFree)],
    ...(active?.mode === 'panel' ? [
      ['Host CPU', info?.cpuPct == null ? '—' : `${info.cpuPct}%`],
      ['Host memory', info?.usedMB == null ? '—' : `${info.usedMB} / ${info.totalMB} MB`],
      ['Disk used', info?.diskPct == null ? '—' : `${info.diskPct}%`],
      ['Network in / out', info?.netIn == null ? '—' : `${fmtBytes(info.netIn)}/s · ${fmtBytes(info.netOut)}/s`],
    ] : []),
  ];
  document.querySelector('#details').innerHTML = displayed.map(([label, value]) =>
    `<div><span>${esc(t(label))}</span><strong>${esc(value)}</strong></div>`).join('') +
    (status?.connectionError ? `<p class="inline-error">${esc(status.connectionError)}</p>` : '');
  document.querySelector('#chart-number').textContent = fps == null ? '—' : Math.round(fps);
  drawChart();
  updateLifecycleControls();
  pollRecent();
}

function updateLifecycleControls() {
  const sample = readStatus();
  const status = sample?.state;
  const busy = state.pending.has(state.id);
  const remote = profile()?.mode === 'rcon';
  for (const control of root.querySelectorAll('[data-lifecycle]')) {
    const starting = control.dataset.op === 'start';
    control.disabled = busy || (starting ? Boolean(sample?.maintenancePending || (status && !['Stopped', 'Disconnected'].includes(status))) :
      !(['Online', 'Starting'].includes(status) || (remote && status === 'Disconnected')));
  }
}

function drawChart() {
  const canvas = document.querySelector('#chart');
  if (!canvas) return;
  const { width, height } = canvas.getBoundingClientRect();
  if (width <= 0 || height <= 0) return;
  const scale = devicePixelRatio;
  canvas.width = width * scale;
  canvas.height = height * scale;
  const context = canvas.getContext('2d');
  context.scale(scale, scale);
  context.strokeStyle = getComputedStyle(document.documentElement).getPropertyValue('--line');
  context.lineWidth = 1;
  for (let i = 0; i < 5; i++) {
    const y = Math.round(6 + i * (height - 12) / 4) + .5;
    context.beginPath();
    context.moveTo(0, y);
    context.lineTo(width, y);
    context.stroke();
  }
  const samples = state.history.get(state.id) || [];
  document.querySelector('#chart-empty').hidden = samples.length > 0;
  if (!samples.length) return;
  const ceiling = Math.max(30, ...samples) * 1.12;
  const points = samples.map((sample, index) => [samples.length === 1 ? width - 8 : index * (width - 8) / (samples.length - 1),
    height - 6 - sample / ceiling * (height - 12)]);
  const gradient = context.createLinearGradient(0, 0, 0, height);
  const accent = getComputedStyle(document.documentElement).getPropertyValue('--orange').trim();
  gradient.addColorStop(0, accent + '60');
  gradient.addColorStop(1, accent + '00');
  context.beginPath();
  points.forEach(([x, y], index) => index ? context.lineTo(x, y) : context.moveTo(x, y));
  context.lineTo(points.at(-1)[0], height);
  context.lineTo(points[0][0], height);
  context.fillStyle = gradient;
  context.fill();
  context.beginPath();
  points.forEach(([x, y], index) => index ? context.lineTo(x, y) : context.moveTo(x, y));
  context.strokeStyle = accent;
  context.lineWidth = 2;
  context.stroke();
  if (points.length === 1) {
    context.beginPath();
    context.arc(...points[0], 3, 0, Math.PI * 2);
    context.fillStyle = accent;
    context.fill();
  }
}

function consolePage() {
  const active = profile();
  if (!active) return unavailable('Live console');
  if (active.mode === 'panel') return panelRedirect('Live console', 'server');
  return title('Live console', esc(`${active.name} · ${t('Process output and WebRCON')}`),
    consoleId ? '' : referenceButton() + action('Open in window', 'detach', 'external-link')) +
    `<div class="toolbar">${canControl(active) ? serverControls(active) : ''}
      ${action('Save world', 'quick-command', 'save', '', 'data-command="server.save"')}</div>` +
    card('Output', `<div class="console-toolbar"><input id="log-search" type="search" value="${esc(state.filter)}" placeholder="${esc(t('Filter output'))}" aria-label="${esc(t('Filter output'))}">
        ${select('log-type', 'Source', [['', 'All'], ['server', 'Server'], ['launch', 'Launch'], ['error', 'Errors'], ['command', 'Commands'], ['chat', 'Chat'], ['steamcmd', 'SteamCMD']], state.logType)}
        <span id="console-status" role="status"></span></div>
      <div id="log-lines" class="log-lines" aria-live="off"></div>
      <form class="command-line" data-form="command">${icon('terminal')}<input name="command" autocomplete="off" role="combobox" aria-autocomplete="list" aria-controls="console-suggestions" aria-expanded="false" placeholder="${esc(t('Enter a WebRCON command'))}" aria-label="${esc(t('WebRCON command'))}" required><button class="button primary" type="submit">${esc(t('Send'))} ${icon('arrow-up')}</button>
      <div class="command-suggestions" id="console-suggestions" role="listbox" data-command-suggestions hidden></div></form>
      <div id="command-result" class="command-result" ${state.detail ? '' : 'hidden'}>${esc(state.detail)}</div>`,
    (active.mode === 'local' ? action('Export server output', 'export-server-log', 'download', 'quiet') : '') +
    action('Export console history', 'export-log', 'download', 'quiet'), 'terminal');
}

function drawLogs(earlier = false) {
  const host = document.querySelector('#log-lines');
  if (!host) return;
  const pinned = host.scrollHeight - host.scrollTop - host.clientHeight < 50;
  const previousHeight = host.scrollHeight;
  const previousTop = host.scrollTop;
  const filter = state.filter.toLowerCase();
  const matched = state.logs.filter(log => (!state.logType || state.logType === log.source.toLowerCase()) &&
    (!filter || log.text.toLowerCase().includes(filter) || log.source.toLowerCase().includes(filter)));
  const logs = matched.slice(-state.logCount);
  host.innerHTML = logs.length ? (matched.length > logs.length ? action('Show earlier lines', 'log-older', 'arrow-up', 'quiet') : '') + logs.map(log =>
    `<div><time>${time(log.time)}</time><span class="log-source ${log.source.toLowerCase() === 'error' ? 'red' : ''}">${esc(log.source)}</span><span>${esc(log.text)}</span></div>`).join('') :
    `<p class="muted">${esc(t('Waiting for process or WebRCON output.'))}</p>`;
  if (earlier) host.scrollTop = Math.max(0, previousTop + host.scrollHeight - previousHeight);
  else if (pinned) host.scrollTop = host.scrollHeight;
}

function playersPage() {
  const active = profile();
  if (!active) return unavailable('Players');
  if (active.mode === 'panel') return panelRedirect('Players', 'players');
  return playerWorkspacePage(action('Manage by Steam ID', 'player', 'user-cog', 'primary'), active);
}

function installPage() {
  const active = profile();
  if (!active) return unavailable('Install & mods');
  if (active.mode === 'panel') return panelRedirect('Install & mods', 'installer');
  if (active.mode !== 'local') return unavailable('Install & mods', 'Installation requires a local instance or an RSM Web connection.');
  return title('Install & mods', 'Download Rust Dedicated Server, choose a branch, and manage mod frameworks.',
    action('Edit installation settings', 'settings', 'settings')) +
    buildCard() +
    card('Rust Dedicated Server', `<div class="card-pad stack"><div class="install-summary"><div><small>${esc(t('STEAM APP'))}</small><strong>258550</strong></div>
      <div><small>${esc(t('BRANCH'))}</small><strong>${esc(active.branch)}</strong></div><div><small>${esc(t('FRAMEWORK'))}</small><strong>${esc(active.framework)}</strong></div></div>
      <div class="path-label">${icon('folder')}${esc(active.root)}</div>
      <div class="actions">${action('Install / repair', 'server', 'download', 'primary', 'data-op="install"')}
      ${action('Cancel download', 'server', 'x', '', 'data-op="cancel"')}${action('Choose branch', 'settings', 'git-branch')}
      ${action('Open output', 'navigate', 'terminal', '', 'data-page="console"')}</div></div>`, '', 'package') +
    frameworkPanel() +
    card('World maintenance', `<div class="card-pad actions">
      ${action('World snapshot', 'server', 'archive', '', 'data-op="backup"')}
      ${action('Full server data backup', 'server', 'archive', '', 'data-op="backup-full"')}
      ${action('Wipe map', 'server', 'map', 'danger', 'data-op="wipe"')}
      ${action('Wipe map + blueprints', 'server', 'trash-2', 'danger', 'data-op="wipe-blueprints"')}</div>`, '', 'archive');
}

function filesPage() {
  const active = profile();
  if (!active) return unavailable('Files & config');
  if (active.mode === 'panel') return panelRedirect('Files & config', 'files');
  if (active.mode !== 'local') return unavailable('Files & config', 'Choose a local instance or an RSM Web connection.');
  const editor = state.edit;
  return title('Files & config', 'Browse the instance directory and edit server or plugin configuration.',
    action('Open server.cfg', 'read', 'file-code', 'primary', attr('path', `server/${active.identity}/cfg/server.cfg`))) +
    card('Instance files', `<div class="folder-bar"><code>${esc(state.path || '/')}</code><div class="actions">
      ${state.path ? action('Up', 'up', 'arrow-up', 'quiet') : ''}${action('Refresh', 'file-refresh', 'refresh-cw', 'quiet')}
      ${action('New folder', 'file-operation', 'folder-plus', '', 'data-op="mkdir"')}
      ${action('New text file', 'new-file', 'file-plus')}${action('Upload', 'file-operation', 'upload', '', 'data-op="upload"')}</div></div>
      <div id="file-entries">${state.entries.length ? table(['Name', 'Size', 'Actions'], state.entries.map(entry => {
        const path = [state.path, entry.name].filter(Boolean).join('/');
        return [`<button class="inline-button" data-action="${entry.directory ? 'folder' : 'read'}" ${attr('path', path)}>${icon(entry.directory ? 'folder' : 'file')}${esc(entry.name)}</button>`,
          entry.directory ? '—' : fmtBytes(entry.bytes), action('Actions', 'file-actions', 'more-horizontal', 'quiet', attr('path', path))];
      })) : empty('folder-open', 'No files to display', 'Install the server or select another folder.')}</div>`, '', 'folder-tree') +
    (editor ? card(esc(editor.path), `<form data-form="save-file" class="card-pad stack"><textarea class="code-edit" name="content" spellcheck="false" rows="20">${esc(editor.content)}</textarea>
      <div class="actions"><button class="button primary" type="submit">${icon('save')}${esc(t('Save file'))}</button>${action('Close editor', 'close-file', 'x')}</div></form>`, '', 'file-code') : '');
}

function schedulePage() {
  const active = profile();
  if (!active) return unavailable('Automation');
  if (active.mode === 'panel') return panelRedirect('Automation', 'automation');
  const jobs = state.workspace.jobs.filter(job => job.profileId === state.id && (!job.action || job.action === 'command'));
  return title('Automation', 'Run recurring WebRCON commands while RustForge is open.',
    action('New schedule', 'schedule', 'plus', 'primary')) +
    card('Scheduled commands', jobs.length ? table(['Name', 'Command', 'Interval', 'Next run', 'Last result', ''], jobs.map(job => [
      esc(job.title), `<code>${esc(job.command)}</code>`, `${job.minutes} min`, esc(date(job.nextAt)), esc(job.lastResult || '—'),
      action('Remove', 'remove-job', 'trash-2', 'quiet', attr('id', job.id)),
    ])) : empty('timer', 'No scheduled commands', 'Schedule a world save, broadcast, or another WebRCON command.'), '', 'timer');
}

function notesPage() {
  if (!profile()) return unavailable('Notes');
  return title('Notes', 'Keep an operations notebook for this instance.') +
    card('Instance notebook', `<form class="card-pad stack" data-form="note"><textarea name="content" class="code-edit" rows="18" placeholder="${esc(t('Write Markdown notes for this instance…'))}">${esc(state.workspace.notes[state.id] || '')}</textarea>
      <div class="actions"><button class="button primary" type="submit">${icon('save')}${esc(t('Save notes'))}</button>${action('Export Markdown', 'export-note', 'download')}</div></form>`, '', 'notebook-pen');
}

function instancesPage() {
  const entries = state.workspace.profiles;
  const groups = [...new Set(entries.filter(item => item.mode === 'local' && item.group).map(item => item.group))].sort();
  return title('Instances', 'Manage the servers and connections in your RustForge workspace.') + card('Server fleet',
    entries.length ? table(['Instance', 'Connection', 'Group', 'Branch', 'Actions'], entries.map(item => [
      `<strong>${esc(item.name)}</strong>`, esc(modeName(item.mode)), esc(item.group || '—'), esc(item.mode === 'local' ? item.branch : '—'),
      `<div class="actions">${action('Open', 'activate', 'arrow-up-right', '', attr('id', item.id))}${action('Edit', 'settings', 'settings', 'quiet', attr('id', item.id))}${action('Remove', 'remove-profile', 'trash-2', 'quiet', attr('id', item.id))}</div>`,
    ])) : empty('server', 'Add your first instance', 'Choose a local installation, direct WebRCON, or RSM Web.',
      action('Add instance', 'new', 'plus', 'primary')), '', 'server') +
    (groups.length ? card('Local groups', table(['Group', 'Instances', 'Operations'], groups.map(group => [
      esc(group), String(entries.filter(item => item.mode === 'local' && item.group === group).length),
      `<div class="actions">${[['Start', 'start', 'play'], ['Stop', 'stop', 'square'], ['Install / repair', 'install', 'download']].map(([label, op, image]) =>
        action(label, 'group-operation', image, '', `${attr('group', group)} ${attr('op', op)}`)).join('')}</div>`,
    ])), '', 'boxes') : '');
}

const moduleNames = { server: 'Server & console', installer: 'Install', mods: 'Framework & plugins', config: 'Configuration',
  files: 'Files', players: 'Players', automation: 'Automation', metrics: 'Metrics', dashboard: 'Dashboard',
  chatlogs: 'Chat', reports: 'Reports', demos: 'Demos', livemap: 'Live map', leaderboard: 'Leaderboard',
  teams: 'Teams', clans: 'Clans', discord: 'Discord', notes: 'Notes', users: 'Users',
};

function panelRedirect(label, module) {
  return title(label, 'Run operations using the RSM Web API for this instance.') +
    card('RSM Web connection', empty('braces', label, 'Open the endpoint browser to view and run documented operations.',
      action('Browse endpoints', 'panel-module', 'arrow-right', 'primary', attr('module', module))), '', 'braces');
}

function apiPage() {
  const active = profile();
  const modules = [...new Set(catalog.map(endpoint => endpoint.module))].sort();
  return title('RSM Web API', 'Explore the documented endpoints and run operations on an existing RSM Web server.') +
    (!active || active.mode !== 'panel' ? card('RSM Web connection', empty('link', 'Connect an RSM Web instance',
      'Select RSM Web when adding an instance and enter an HTTPS origin and scoped API key.',
      action('Connect RSM Web', 'new-panel', 'plus', 'primary'))) : '') +
    `<div class="api-grid">${card('Endpoints', `<div class="card-pad stack"><input id="endpoint-filter" type="search" value="${esc(state.query)}" placeholder="${esc(t('Filter by route or method'))}" aria-label="${esc(t('Filter endpoints'))}">
      ${select('endpoint-module', 'Module', [['', 'All modules'], ...modules.map(id => [id, moduleNames[id] || id])], state.modules)}</div><div id="endpoints" class="endpoint-list"></div>`, '', 'braces')}
      <div id="api-detail">${apiDetail()}</div></div>`;
}

function endpointList() {
  const host = document.querySelector('#endpoints');
  if (!host) return;
  const query = state.query.toLowerCase();
  host.innerHTML = catalog.map((item, index) => [item, index]).filter(([item]) =>
    (!state.modules || state.modules === item.module) && `${item.method} ${item.route} ${item.module}`.toLowerCase().includes(query))
    .map(([item, index]) => `<button class="${state.endpoint === item ? 'selected' : ''}" data-action="endpoint" data-index="${index}">
      <span class="method ${item.method.toLowerCase()}">${item.method}</span><code>${esc(item.route)}</code></button>`).join('') ||
    `<p class="card-pad muted">${esc(t('No routes match this filter.'))}</p>`;
}

function apiDetail() {
  const item = state.endpoint;
  const args = [...item.route.matchAll(/\{([^}]+)\}/g)].map(match => match[1]);
  return card('Request', `<div class="card-pad stack"><div class="api-route"><span class="method ${item.method.toLowerCase()}">${item.method}</span><code>${esc(item.route)}</code></div>
    <span class="muted">${esc(t(moduleNames[item.module] || item.module))} · ${esc(t(item.level || 'see API reference'))}</span>
    <form class="stack" data-form="api">
      ${args.map(name => field(`path-${name}`, esc(name), '', 'text', 'required')).join('')}
      ${item.query.map(name => field(`query-${name}`, `${esc(name)} (query)`)).join('')}
      <details><summary>${esc(t('Additional query parameters'))}</summary>${field('extraQuery', 'URL query string', '', 'text', 'placeholder="name=value&limit=50"')}</details>
      ${item.multipart ? field('uploadField', 'Multipart field name', 'file') + field('upload', 'Attachment', '', 'file') : ''}
      ${item.method === 'GET' ? '' : `<label>${esc(t('JSON body'))}<textarea name="body" class="code-edit" rows="6" spellcheck="false">${esc(item.body ? JSON.stringify(item.body, null, 2) : '')}</textarea></label>`}
      <div class="actions"><button class="button primary" type="submit" ${profile()?.mode === 'panel' ? '' : 'disabled'}>${icon('send')}${esc(t('Send request'))}</button></div>
    </form></div>`, '', 'send') +
    apiResponse();
}

function apiResponse() {
  return card('Response', state.result ? `<div class="card-pad stack"><strong>HTTP ${state.result.status}</strong>${state.result.body?.bytes ?
      action('Download response', 'panel-download', 'download') : `<pre class="response">${esc(JSON.stringify(state.result.body, null, 2))}</pre>`}</div>` :
      `<p class="card-pad muted">${esc(t('Run a request to view the response.'))}</p>`, '', 'code');
}

function toast(message, type = '') {
  const host = document.querySelector('#toast');
  if (!host) return;
  host.innerHTML = `<div class="toast ${type}">${icon(type === 'error' ? 'circle-alert' : 'info')}${esc(t(message))}</div>`;
  clearTimeout(toast.timer);
  toast.timer = setTimeout(() => host.replaceChildren(), 7000);
}

function dialog(heading, body) {
  let element = document.querySelector('#dialog');
  if (!element) {
    element = document.createElement('dialog');
    element.id = 'dialog';
    root.append(element);
  }
  element.innerHTML = `<header><h2 id="dialog-title">${esc(t(heading))}</h2>${action('Close', 'close-dialog', 'x', 'quiet')}</header><div class="dialog-body">${body}</div>`;
  element.setAttribute('aria-labelledby', 'dialog-title');
  element.classList.toggle('profile-dialog', Boolean(element.querySelector('.profile-form')));
  if (!element.open) element.showModal();
  return element;
}

function confirmAction(heading, message, label, callback, extras = '') {
  const modal = dialog(heading, `<form class="stack" data-form="confirm"><p>${esc(t(message))}</p>${extras}
    <div class="actions"><button class="button danger" type="submit">${esc(t(label))}</button>${action('Cancel', 'close-dialog', 'x')}</div></form>`);
  modal.querySelector('form').addEventListener('submit', event => {
    event.preventDefault();
    const fields = new FormData(event.currentTarget);
    modal.close();
    run(() => callback(fields));
  }, { once: true });
}

function profileDialog(selected, mode = 'local') {
  openProfileForm({ dialog, invoke: call, selected, mode, profiles: state.workspace.profiles });
}

async function managePlayer(id) {
  const profileId = state.id;
  const loadouts = await call('player_loadouts', { id: profileId });
  if (state.id === profileId) return moderationForm(id, loadouts, dialog);
}

function navigate(page) {
  if (!pages[page]) return;
  const group = navigation.find(([, , , items]) => items.some(([id]) => id === page));
  if (group) closedNavigation[group[0]] = false;
  state.page = page;
  state.mobileNav = false;
  state.filter = '';
  state.logCount = 350;
  state.detail = '';
  render();
  if (page === 'files' && profile()?.mode === 'local') run(loadFiles, false);
  if (page === 'console') pollLogs();
  if (page === 'overview' || page === 'console') pollStatus();
}

function activate(id, page = tool || (consoleId ? 'console' : 'overview')) {
  state.id = id;
  localStorage.setItem('rustforge-active', id);
  Object.assign(state, { logs: [], after: 0, path: '', entries: [], edit: null, result: null });
  navigate(page);
}

async function updateWorkspace() {
  state.workspace = await call('workspace');
  if (!profile() && !detachedId) state.id = state.workspace.profiles[0]?.id || '';
}

async function loadFiles(path = state.path) {
  const id = state.id;
  const entries = await call('list_files', { id, path });
  if (state.id !== id || state.page !== 'files') return;
  state.path = path;
  state.entries = entries;
  render();
}

let playerTimer;

let recentBusy = false;
async function pollRecent() {
  const item = profile();
  if (recentBusy || !desktop || document.hidden || state.page !== 'overview' || !item || item.mode === 'panel') return;
  recentBusy = true;
  try {
    const rows = await call('recent_game_events', { id: item.id });
    const host = root.querySelector('#recent-activity');
    if (!host || state.id !== item.id) return;
    drawGameActivity(host, rows);
  } catch { /* keep the most recent successful snapshot */ }
  finally { recentBusy = false; }
}

const buildRequests = new Set();
async function checkBuild(force) {
  const item = profile();
  if (!desktop || !item || item.mode !== 'local' || buildRequests.has(item.id)) return;
  const trigger = root.querySelector('[data-action="check-build"]');
  if (trigger) trigger.disabled = true;
  buildRequests.add(item.id);
  try {
    const data = await call('build_status', { id: item.id, force });
    state.buildStatus.set(item.id, data);
    if (state.id === item.id) drawBuild(root.querySelector('[data-build-details]'), data, date);
  } catch (error) {
    if (state.id === item.id) drawBuild(root.querySelector('[data-build-details]'), { state: 'Update status unknown', warning: String(error) }, date);
  } finally {
    buildRequests.delete(item.id);
    const current = root.querySelector('[data-action="check-build"]');
    if (current && state.id === item.id) current.disabled = false;
  }
}

async function sendCommand(command, modal = false) {
  const id = state.id;
  const response = await call('console_command', { id, command });
  if (id !== state.id) return response;
  if (modal) {
    dialog('Command result', `<pre class="response">${esc(response || 'Command completed.')}</pre>`);
  } else {
    state.detail = response || 'Command completed.';
    const output = document.querySelector('#command-result');
    if (output) {
      output.textContent = state.detail;
      output.hidden = false;
    }
  }
  pollLogs();
  return response;
}

async function run(operation, announce = true) {
  try {
    const message = await operation();
    if (announce && typeof message === 'string' && message) toast(message);
  } catch (error) {
    toast(String(error), 'error');
  }
}

async function serverAction(op, countdown = 0) {
  const id = state.id;
  if (op !== 'cancel' && state.pending.has(id)) throw 'A server operation is already running.';
  if (op !== 'cancel') state.pending.add(id);
  if (!detachedId && ['start', 'restart', 'install'].includes(op) && state.page !== 'console') {
    state.logType = '';
    navigate('console');
  }
  updateLifecycleControls();
  const output = call('server_action', { id, action: op, countdown });
  if (op !== 'cancel') toast(op === 'install' ? 'Installation started.' : 'Server operation started.');
  try {
    return await output;
  } finally {
    if (op !== 'cancel') state.pending.delete(id);
    if (op === 'stop' && state.id === id && ['plugins','install'].includes(state.page)) render();
    updateLifecycleControls();
    pollStatus();
    pollLogs();
  }
}

let statusBusy = false;
async function pollStatus() {
  const item = profile();
  const watching = state.page === 'overview' || state.page === 'console';
  if (statusBusy || !desktop || !item || !watching || document.hidden) return;
  statusBusy = true;
  try {
    if (item.mode === 'panel') {
      const metricsDue = Date.now() - (state.panelMetricsAt.get(item.id) || 0) > 60_000;
      const request = route => call('panel_request', { id: item.id, method: 'GET', route, body: null, upload: null });
      const [reply, metrics] = await Promise.all([request('/api/server/status'),
        metricsDue ? request('/api/server/metrics-history?range=1h') : Promise.resolve(null)]);
      if (reply.status !== 200) throw reply.body?.error || `RSM Web returned HTTP ${reply.status}.`;
      if (metrics) state.panelMetricsAt.set(item.id, Date.now());
      const points = metrics?.body?.points;
      if (Array.isArray(points)) state.history.set(item.id, points.map(point => point.fps).filter(Number.isFinite));
      const info = Array.isArray(points) ? points.at(-1) : state.status.get(item.id)?.info;
      state.status.set(item.id, {
        state: reply.body.running ? (reply.body.rconConnected ? 'Online' : 'Starting') : 'Stopped',
        info: reply.body.running ? info : null,
        cpu: reply.body.running ? info?.procCpuPct : null,
        memory: reply.body.running && info?.procMemMB != null ? info.procMemMB * 1024 ** 2 : null,
      });
      if (state.page === 'overview' && state.id === item.id) drawOverview();
      return;
    }
    const status = await call('server_status', { id: item.id });
    state.status.set(item.id, status);
    const fps = valueOf(status.info, 'Framerate', 'framerate', 'fps');
    if (fps != null && Number.isFinite(Number(fps))) {
      const samples = state.history.get(item.id) || [];
      samples.push(Number(fps));
      if (samples.length > 240) samples.shift();
      state.history.set(item.id, samples);
    }
    if (state.page === 'overview' && state.id === item.id) drawOverview();
  } catch (error) {
    if (state.page === 'overview' && state.id === item.id) {
      state.status.set(item.id, { state: 'Unavailable', connectionError: String(error) });
      drawOverview();
    }
  } finally {
    statusBusy = false;
    const label = root.querySelector('#console-status');
    if (label) label.innerHTML = badge(readStatus()?.state || 'Idle', connection(readStatus()));
    updateLifecycleControls();
  }
}

let logBusy = false;
async function pollLogs() {
  const item = profile();
  if (logBusy || !desktop || !item || item.mode === 'panel' || state.page !== 'console' || document.hidden) return;
  logBusy = true;
  try {
    const logs = await call('console_logs', { id: item.id, after: state.after });
    if (state.id === item.id && logs.length) {
      state.after = logs.at(-1).sequence;
      state.logs = [...state.logs, ...logs].slice(-4000);
      drawLogs();
    }
  } catch (error) {
    toast(String(error), 'error');
  } finally { logBusy = false; }
}

root.addEventListener('click', event => {
  const target = event.target.closest('[data-action]');
  if (!target) return;
  const data = target.dataset;
  run(async () => {
    switch (data.action) {
      case 'navigate': return navigate(data.page);
      case 'activate': return activate(data.id);
      case 'new': return profileDialog();
      case 'new-panel': return profileDialog(undefined, 'panel');
      case 'settings': return profileDialog(state.workspace.profiles.find(item => item.id === (data.id || state.id)));
      case 'nav-toggle':
        if (matchMedia('(max-width: 760px)').matches) {
          state.mobileNav = !state.mobileNav;
          root.querySelector('.shell').classList.toggle('drawer-open', state.mobileNav);
          if (state.mobileNav) root.querySelector('.sidebar .nav-item')?.focus();
          return;
        }
        state.prefs.compact = !state.prefs.compact;
        savePreferences(state.prefs);
        render();
        return root.querySelector('.nav-toggle')?.focus();
      case 'drawer':
        state.mobileNav = false;
        root.querySelector('.shell').classList.remove('drawer-open');
        return root.querySelector('.nav-toggle')?.focus();
      case 'open-tool': return call('open_server_window', { id: state.id, tool: data.tool });
      case 'accent':
        state.prefs.accent = data.value;
        savePreferences(state.prefs);
        render();
        return root.querySelector(`[data-value="${data.value}"]`)?.focus();
      case 'layout': {
        const { key, kind } = data;
        dashboardLayout[key] ??= {};
        dashboardLayout[key][kind] = !dashboardLayout[key][kind];
        localStorage.setItem('rustforge-dashboard-layout', JSON.stringify(dashboardLayout));
        render();
        return root.querySelector(`[data-key="${key}"][data-kind="${kind}"]`)?.focus();
      }
      case 'telemetry': {
        const sample = readStatus();
        return dialog('Latest telemetry', `<pre class="response">${esc(sample ? JSON.stringify(sample, null, 2) : t('Waiting for the first telemetry sample.'))}</pre>`);
      }
      case 'palette': return dialog('Find a page', `<div class="palette">${Object.entries(pages).map(([id, name]) => action(name, 'navigate', 'arrow-right', 'quiet', attr('page', id))).join('')}</div>`);
      case 'close-dialog': return document.querySelector('#dialog')?.close();
      case 'server':
        if (['force', 'wipe', 'wipe-blueprints'].includes(data.op)) {
          return confirmAction('Confirm server operation', data.op === 'force' ? 'Stopping immediately can discard changes made since the last world save.' :
            'The server must be stopped. RustForge will create a backup and move the affected saves into the instance trash.',
          data.op === 'force' ? 'Force stop' : 'Wipe world', () => serverAction(data.op));
        }
        if (data.op === 'restart') return confirmAction('Restart server', 'Send an in-game warning before saving and restarting.', 'Restart',
          fields => serverAction('restart', Number(fields.get('countdown'))), field('countdown', 'Countdown in seconds', 15, 'number', 'min="0" max="120" required'));
        return serverAction(data.op);
      case 'install-framework': {
        const id = state.id;
        return confirmAction('Install framework', 'RustForge validates the server files and installs the selected framework. Plugin scripts and configuration are kept.', 'Download and install', async () => {
          if (state.pending.has(id)) throw 'A server operation is already running.';
          state.pending.add(id);
          const task = call('install_framework', { id, framework:data.framework });
          const area = root.querySelector('[data-framework-panel]');
          if (area) area.innerHTML = `<p role="status">${esc(t('Installation started.'))}</p><div class="actions">${action('Open output','navigate','terminal','','data-page="console"')}${action('Cancel download','server','x','','data-op="cancel"')}</div>`;
          try { return await task; }
          finally {
            state.pending.delete(id);
            await updateWorkspace();
            if (state.id === id && ['plugins','install'].includes(state.page)) render();
            if (state.id === id) { pollStatus(); pollLogs(); }
          }
        });
      }
      case 'focus-framework': {
        const panel = root.querySelector('[data-framework-panel]');
        panel?.scrollIntoView({ block:'nearest' });
        (panel?.querySelector('[data-framework]:not([disabled])') || panel)?.focus({preventScroll:true});
        return;
      }
      case 'refresh-branches': return refreshBranchList(target.closest('form'), true);
      case 'detach': return call('open_console', { id: state.id });
      case 'log-older': state.logCount += 350; return drawLogs(true);
      case 'export-server-log': {
        const bytes = await call('server_output', { id: state.id });
        return download('rustforge-server.log', new Uint8Array(bytes), 'text/plain');
      }
      case 'export-log': return download('rustforge-console.log', state.logs.map(log => `${date(log.time)} [${log.source}] ${log.text}`).join('\n'), 'text/plain');
      case 'quick-command': return sendCommand(data.command, state.page !== 'console').then(() => undefined);
      case 'players-refresh': return refreshPlayers();
      case 'player-telemetry': {
        navigate('players');
        const settings = root.querySelector('.player-settings');
        if (settings) { settings.open = true; settings.querySelector('summary').focus(); }
        return;
      }
      case 'check-build': return checkBuild(true);
      case 'player': return managePlayer(data.steam);
      case 'folder': return loadFiles(data.path);
      case 'file-refresh': return loadFiles();
      case 'up': return loadFiles(state.path.split('/').slice(0, -1).join('/'));
      case 'read': {
        const content = await call('read_file', { id: state.id, path: data.path });
        state.edit = { path: data.path, content, previous: content };
        render();
        return document.querySelector('.code-edit').focus();
      }
      case 'close-file': state.edit = null; return render();
      case 'new-file': return dialog('New text file', `<form data-form="new-file" class="stack">${field('path', 'Path relative to instance', state.path ? `${state.path}/` : '', 'text', 'required')}<button class="button primary">${esc(t('Open editor'))}</button></form>`);
      case 'file-actions': return dialog(data.path, `<div class="actions">${['move', 'copy', 'extract', 'trash'].map(op =>
        action(({ move: 'Move / rename', copy: 'Copy', extract: 'Extract ZIP', trash: 'Move to trash' })[op], 'file-operation', 'folder', '', `${attr('op', op)} ${attr('path', data.path)}`)).join('')}
        ${action('Download file', 'download-file', 'download', '', attr('path', data.path))}</div>`);
      case 'download-file': {
        const bytes = await call('download_file', { id: state.id, path: data.path });
        return download(data.path.split('/').at(-1), new Uint8Array(bytes), 'application/octet-stream');
      }
      case 'file-operation': {
        const upload = data.op === 'upload';
        const target = ['copy', 'move', 'extract'].includes(data.op);
        return dialog('File operation', `<form class="stack" data-form="manage-file" ${attr('op', data.op)}>
          ${field('path', 'Path relative to instance', data.path || (state.path ? `${state.path}/` : ''), 'text', upload ? '' : 'required')}
          ${target ? field('target', 'Destination relative to instance', '', 'text', 'required') : ''}
          ${upload ? field('upload', 'Choose file', '', 'file', 'required') : ''}
          <button class="button ${data.op === 'trash' ? 'danger' : 'primary'}">${esc(t('Apply'))}</button></form>`);
      }
      case 'schedule': return dialog('Schedule a command', `<form class="stack" data-form="schedule">${field('title', 'Name', '', 'text', 'required')}
        ${field('command', 'WebRCON command', 'server.save', 'text', 'required')}
        ${field('minutes', 'Repeat every (minutes)', 60, 'number', 'min="1" max="525600" required')}
        <button class="button primary">${esc(t('Create schedule'))}</button></form>`);
      case 'remove-job': await call('remove_schedule', { id: data.id }); await updateWorkspace(); return render();
      case 'export-note': return download('rustforge-notes.md', document.querySelector('[name="content"]').value, 'text/markdown');
      case 'remove-profile': return confirmAction('Remove instance', 'This removes the RustForge profile, notes, schedules, and stored credentials. Server files stay on disk.', 'Remove profile', async () => {
        await call('remove_profile', { id: data.id });
        await updateWorkspace();
        activate(state.id);
        navigate('instances');
      });
      case 'group-operation': return confirmAction('Run group operation', t('Apply {operation} to every local instance in {group}. Operations run in sequence.', { operation: t(({start: 'Start', stop: 'Stop', install: 'Install / repair'})[data.op]), group: data.group }), 'Run operation', async () => {
        const group = state.workspace.profiles.filter(item => item.mode === 'local' && item.group === data.group);
        const results = [];
        for (const item of group) {
          try { results.push(`${item.name}: ${await call('server_action', { id: item.id, action: data.op, countdown: 0 })}`); }
          catch (error) { results.push(`${item.name}: ${error}`); }
        }
        dialog('Group operation results', `<pre class="response">${esc(results.join('\n'))}</pre>`);
      });
      case 'panel-module': state.modules = data.module; state.endpoint = catalog.find(item => item.module === data.module) || catalog[0]; state.result = null; return navigate('api');
      case 'endpoint':
        state.endpoint = catalog[Number(data.index)]; state.result = null;
        document.querySelector('#api-detail').innerHTML = apiDetail(); return endpointList();
      case 'panel-download':
        return download('rustforge-api-result', new Uint8Array(state.result.body.bytes), state.result.kind);
      default: return undefined;
    }
  });
});

root.addEventListener('submit', event => {
  const form = event.target;
  if (!form.matches('[data-form]') || form.dataset.form === 'confirm') return;
  event.preventDefault();
  const fields = Object.fromEntries(new FormData(form));
  const submit = event.submitter || form.querySelector('button[type="submit"], button:not([type])');
  if (submit?.disabled) return;
  if (submit) submit.disabled = true;
  run(async () => {
    try {
      const id = state.id;
      switch (form.dataset.form) {
        case 'profile': {
          const intent = event.submitter?.dataset.intent;
          const errorBox = form.querySelector('[data-profile-error]');
          errorBox.hidden = true;
          let result;
          try { result = await call('save_profile', profileSubmission(form, fields)); }
          catch (error) { errorBox.textContent = t(String(error)); errorBox.hidden = false; errorBox.focus(); return; }
          await updateWorkspace();
          activate(result.id);
          if (intent === 'install') {
            navigate('console');
            await serverAction('install');
            if (state.id === result.id) return serverAction('start');
            return 'Installation completed.';
          }
          return 'Instance saved.';
        }
        case 'command': {
          const command = fields.command.trim();
          form.commandHistory = [...(form.commandHistory || []), command].slice(-100);
          form.historyPosition = form.commandHistory.length;
          await sendCommand(command);
          form.reset();
          form.elements.command.focus();
          return;
        }
        case 'moderate': {
          const result = await call('moderation_action', { id, action: { ...fields, amount: Number(fields.amount || 1) } });
          form.closest('dialog')?.close();
          refreshPlayers();
          return result || 'Command sent.';
        }
        case 'new-file':
          state.edit = { path: fields.path, content: '', previous: null }; render(); return;
        case 'save-file':
          await call('write_file', { id, path: state.edit.path, previous: state.edit.previous, content: fields.content });
          state.edit = { ...state.edit, content: fields.content, previous: fields.content };
          await loadFiles(); return 'File saved.';
        case 'manage-file': {
          let path = fields.path;
          const upload = fields.upload;
          const target = fields.target || '';
          if (upload?.size > 32 * 1024 * 1024) throw 'Uploads are limited to 32 MiB.';
          if (upload && (!path || path.endsWith('/'))) path += upload.name;
          const bytes = upload ? Array.from(new Uint8Array(await upload.arrayBuffer())) : [];
          await call('manage_file', { id, action: form.dataset.op, path, target, bytes });
          await loadFiles();
          return 'File operation completed.';
        }
        case 'note':
          await call('save_note', { id, content: fields.content }); await updateWorkspace(); return 'Notes saved.';
        case 'schedule':
          await call('add_schedule', { id, title: fields.title, minutes: Number(fields.minutes), command: fields.command });
          await updateWorkspace(); render(); return 'Schedule created.';
        case 'api': {
          const endpoint = state.endpoint;
          const query = new URLSearchParams(fields.extraQuery || '');
          let route = endpoint.route.replace(/\{([^}]+)\}/g, (_, name) => encodeURIComponent(fields[`path-${name}`]));
          for (const [key, value] of Object.entries(fields)) if (key.startsWith('query-') && value) query.append(key.slice(6), value);
          if (query.size) route += `?${query}`;
          const body = fields.body?.trim() ? JSON.parse(fields.body) : null;
          const file = fields.upload;
          if (file?.size > 32 * 1024 * 1024) throw 'Uploads are limited to 32 MiB.';
          const upload = file?.name ? { field: fields.uploadField, name: file.name, bytes: Array.from(new Uint8Array(await file.arrayBuffer())) } : null;
          const response = await call('panel_request', { id, method: endpoint.method, route, body, upload });
          if (state.id === id && state.endpoint === endpoint && state.page === 'api') {
            state.result = response;
            document.querySelector('#api-detail').lastElementChild.outerHTML = apiResponse();
          }
          return `RSM Web replied with HTTP ${response.status}.`;
        }
        default: return undefined;
      }
    } finally { if (submit) submit.disabled = false; }
  });
});

root.addEventListener('input', event => {
  switch (event.target.id) {
    case 'log-search': state.filter = event.target.value; state.logCount = 350; return drawLogs();
    case 'endpoint-filter': state.query = event.target.value; return endpointList();
    default: return undefined;
  }
});

root.addEventListener('change', event => {
  const input = event.target;
  if (input.id === 'instance') {
    if (state.page === 'analytics') activate(input.value, 'analytics');
    else activate(input.value);
  }
  if (input.name === 'log-type') { state.logType = input.value; state.logCount = 350; drawLogs(); }
  if (input.name === 'endpoint-module') { state.modules = input.value; endpointList(); }
  if (input.name === 'app-language' || input.name === 'app-theme') {
    state.prefs[input.name === 'app-language' ? 'language' : 'theme'] = input.value;
    savePreferences(state.prefs);
    render();
    root.querySelector(`[name="${input.name}"]`)?.focus();
  }
});

window.addEventListener('storage', event => {
  if (event.key !== preferenceKey) return;
  const previous = state.prefs;
  state.prefs = preferences();
  applyPreferences(state.prefs);
  if (state.prefs.language !== previous.language && !root.querySelector('dialog[open]')) render();
  root.querySelector('.shell')?.classList.toggle('compact', state.prefs.compact);
});

window.addEventListener('keydown', event => {
  if (state.mobileNav && event.key === 'Escape' && !root.querySelector('dialog[open]')) root.querySelector('.sidebar-scrim')?.click();
  if (!detachedId && (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
    event.preventDefault();
    root.querySelector('[data-action="palette"]')?.click();
  }
  const form = event.target.form;
  if (event.target.name === 'command' && form?.dataset.form === 'command' && form.commandHistory?.length &&
    ['ArrowUp', 'ArrowDown'].includes(event.key)) {
    event.preventDefault();
    form.historyPosition = Math.max(0, Math.min(form.commandHistory.length, form.historyPosition + (event.key === 'ArrowUp' ? -1 : 1)));
    event.target.value = form.commandHistory[form.historyPosition] || '';
  }
});

let resizeTimer;
window.addEventListener('resize', () => { clearTimeout(resizeTimer); resizeTimer = setTimeout(drawChart, 100); });
document.addEventListener('visibilitychange', () => { pollStatus(); pollLogs(); refreshPlayers(); pollRecent(); });
root.addEventListener('click', event => {
  const summary = event.target.closest('[data-nav-toggle]');
  if (!summary) return;
  // The native disclosure toggles after the click handler.
  closedNavigation[summary.dataset.navToggle] = summary.parentElement.open;
  localStorage.setItem('rustforge-navigation-groups', JSON.stringify(closedNavigation));
});

async function start() {
  if (desktop) {
    try {
      await updateWorkspace();
      await listen('close-blocked', event => toast(event.payload, 'error'));
      await listen('game-activity', event => { if (event.payload === state.id) pollRecent(); });
      await listen('players-changed', event => {
        if (event.payload !== state.id) return;
        if (!playerTimer) {
          playerTimer = setTimeout(() => { playerTimer = undefined; refreshPlayers(); pollRecent(); }, 110);
        }
      });
    } catch (error) {
      state.runtimeError = String(error);
    }
  }
  render();
  pollStatus();
  pollLogs();
  if (desktop) {
    setInterval(pollStatus, 5000);
    setInterval(pollLogs, 1250);
    setInterval(() => { if (state.page === 'install' && !document.hidden) checkBuild(false); }, 60_000);
  }
}

start();

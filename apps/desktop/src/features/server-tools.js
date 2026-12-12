import { t } from '../i18n/messages.js';
import { badge, button, card, date, download, empty, esc, field, icon, select, table, title } from '../ui.js';
import './server-tools.css';

export const toolNames = { map: 'World map', chat: 'Chat log', maintenance: 'Maintenance' };
const mapLayers = [
  ['player', 'Players', '#57e2c2'], ['cargo', 'Cargo', '#5fb7ff'],
  ['helicopter', 'Helicopters', '#f6a45d'], ['bradley', 'Bradley', '#ef7d92'],
];
const readableActions = { restart: 'Restart', wipe: 'Map wipe', 'wipe-blueprints': 'Map and blueprint wipe', backup: 'World snapshot', 'backup-full':'Full server data backup', command: 'WebRCON command' };
const ctl = (label, action, image, className = '', extra = '') => button(label, action, image, className, extra);

export function toolPage(page, profile, detached) {
  const name = toolNames[page];
  if (!profile) return title(name, 'Select a server to use this workspace.') +
    card('Instance required', empty('server', 'No active instance', 'Create or select an instance to continue.'));
  if (profile.mode === 'panel') return title(name, 'This profile connects to the RSM Web API.') +
    card('RSM Web connection', empty('braces', 'Available through RSM Web', 'Select a local or direct WebRCON profile for RustForge server tools.'));
  const open = detached ? '' : ctl('Open in window', 'open-tool', 'external-link', '', `data-tool="${page}"`);
  if (page === 'map') return title(name, 'Generated terrain, player activity, and world events.', open) + `
    <section class="card world-card" data-server-tool="map">
      <header class="card-header world-header"><div>${select('world-file', 'Map file', [], '', 'id="world-file"')}</div>
        <div class="tool-row"><button class="button quiet small-square" type="button" data-map-view="out" aria-label="${esc(t('Zoom out'))}">−</button>
        <button class="button quiet small-square" type="button" data-map-view="in" aria-label="${esc(t('Zoom in'))}">+</button>
        <button class="button quiet" type="button" data-map-view="reset">${esc(t('Fit map'))}</button></div>
      </header>
      <div class="world-viewport"><canvas class="world-canvas" aria-label="${esc(t('Rendered Rust terrain'))}"></canvas>
        <div class="world-markers" aria-label="${esc(t('Players on the map'))}"></div><div class="world-empty" role="status">
        ${empty('map', 'Loading terrain', 'Reading the map file from this server.')}</div></div>
      <footer class="world-footer"><div class="tool-row map-layers">
        ${mapLayers.map(([key, label, color]) => `<label><input type="checkbox" data-layer="${key}" checked><i style="background:${color}"></i>${esc(t(label))}</label>`).join('')}
        <label><input type="checkbox" data-layer="heat" checked>${esc(t('Heatmap'))}</label>
        <label><input type="checkbox" data-layer="grid" checked>${esc(t('Grid'))}</label>
        </div><span class="map-status" role="status"></span><output class="map-coordinate">X — · Z —</output></footer>
    </section>`;
  if (page === 'chat') return title(name, 'Search the messages received from this server.', open) +
    card('Server chat', `<div data-server-tool="chat"><div class="tool-filter">
      <input id="chat-filter" type="search" aria-label="${esc(t('Search chat'))}" placeholder="${esc(t('Search chat'))}">
      ${select('chat-channel', 'Channel', [['', 'All']], '')}
      <button class="button quiet" type="button" data-tool-command="export-chat">${icon('download')}${esc(t('Export chat'))}</button>
      </div><div class="chat-rows" role="log" aria-live="off"></div><div class="tool-message chat-status" role="status"></div></div>`, '', 'terminal');
  const local = profile.mode === 'local';
  const ssh = profile.mode === 'rcon' && profile.sshHost;
  return title(name, 'Schedule restarts, back up the world, and manage wipes.', open) +
    `<div data-server-tool="maintenance">${card('Plan a server operation', local || ssh ? scheduleForm(local) :
      empty('timer', 'Remote lifecycle control', 'Configure an SSH host and systemd service to schedule remote restarts.'), '', 'timer')}
    ${card('Upcoming operations', '<div class="schedule-rows"></div>', '', 'list')}
    ${card('Operation history', '<div class="operation-rows"></div>', '', 'activity')}
    ${local ? card('World files', `<div class="card-pad stack"><div class="tool-row">
      ${ctl('World snapshot', 'server', 'archive', '', 'data-op="backup"')}
      ${ctl('Full server data backup', 'server', 'archive', '', 'data-op="backup-full"')}
      ${ctl('Wipe map now', 'server', 'map', 'danger', 'data-op="wipe"')}
      ${ctl('Wipe map and blueprints', 'server', 'trash-2', 'danger', 'data-op="wipe-blueprints"')}
      </div><p class="muted">${esc(t('Backups briefly stop a running server and restart it afterwards. RustForge keeps 10 verified backups of each type. Wipes and restores require a stopped server.'))}</p>
      <div class="notice error" data-recovery hidden></div>
      <div class="restore-controls">${select('backup-archive', 'World backup', [], '')}
      <button class="button" type="button" data-tool-command="verify" disabled>${icon('shield-check')}${esc(t('Verify archive'))}</button>
      <button class="button" type="button" data-tool-command="restore" disabled>${icon('rotate-cw')}${esc(t('Restore backup'))}</button></div>
      </div>`, '', 'archive') : ''}
    <div class="tool-message maintenance-status" role="status"></div></div>`;
}

function scheduleForm(local) {
  const start = new Date(Date.now() + 60 * 60 * 1000);
  const localStart = new Date(start.getTime() - start.getTimezoneOffset() * 60_000).toISOString().slice(0, 16);
  const actions = local ? ['restart', 'wipe', 'wipe-blueprints', 'backup', 'backup-full'] : ['restart'];
  return `<form class="card-pad stack" data-tool-form="maintenance">
    <div class="preference-fields">
      ${select('operation', 'Action', actions.map(key => [key, readableActions[key]]), 'restart')}
      ${field('first', 'First run', localStart, 'datetime-local', 'required')}
      ${select('repeat', 'Repeat', [['0', 'Once'], ['1440', 'Daily'], ['10080', 'Weekly']], '0')}
      ${field('warning', 'Countdown (seconds)', 20, 'number', 'min="0" max="120" required')}
    </div><p class="muted">${esc(t('Schedules use this computer’s time zone and run while RustForge is open.'))}</p>
    <div class="actions"><button class="button primary" type="submit">${icon('plus')}${esc(t('Schedule operation'))}</button></div>
    </form>`;
}

export function mountServerTool({ host, profile, call, confirmAction, notify }) {
  if (!host || !profile) return () => {};
  const controller = new AbortController();
  const signal = controller.signal;
  const options = { signal };
  const id = profile.id;
  const ask = (command, args = {}) => call(command, { id, ...args });
  const on = (element, name, listener) => element?.addEventListener(name, listener, options);
  const timers = [];
  const poll = (callback, interval) => {
    let busy = false;
    async function tick() {
      if (signal.aborted || busy || document.hidden) return;
      busy = true;
      try { await callback(); } finally { busy = false; }
    }
    tick();
    timers.push(setInterval(tick, interval));
  };
  const close = host.dataset.serverTool === 'map' ? mountMap(host, ask, on, poll, signal, notify) :
    host.dataset.serverTool === 'chat' ? mountChat(host, ask, on, poll, signal) :
    mountMaintenance(host, profile, ask, on, poll, signal, confirmAction, notify);
  return () => {
    controller.abort();
    for (const timer of timers) clearInterval(timer);
    close?.();
  };
}

function mountChat(host, ask, on, poll, signal) {
  let rows = [], after = 0;
  const list = host.querySelector('.chat-rows');
  const notice = host.querySelector('.chat-status');
  const filter = host.querySelector('#chat-filter');
  const channel = host.querySelector('[name="chat-channel"]');
  const selected = () => rows.filter(row => (!channel.value || channel.value === row.channel) &&
    (!filter.value || `${row.author} ${row.message}`.toLocaleLowerCase().includes(filter.value.trim().toLocaleLowerCase())));
  function draw() {
    const active = channel.value;
    const channels = [...new Set(rows.map(row => row.channel).filter(Boolean))];
    channel.replaceChildren(new Option(t('All'), ''), ...channels.map(value => new Option(t(value), value)));
    if (channels.includes(active)) channel.value = active;
    const pinned = list.scrollHeight - list.scrollTop - list.clientHeight < 70;
    const visible = selected();
    list.innerHTML = visible.length ? visible.slice(-400).map(row => `<div class="chat-row">
      <time>${esc(date(row.time))}</time><span>${row.channel ? badge(row.channel) : ''}</span>
      <div>${row.author ? `<strong>${esc(row.author)}</strong> ` : ''}${esc(row.message)}</div></div>`).join('') :
      empty('terminal', rows.length ? 'No matching messages' : 'Waiting for chat', rows.length ?
        'Try a different search or channel.' : 'Messages appear when the server sends chat over WebRCON.');
    if (pinned) list.scrollTop = list.scrollHeight;
  }
  on(filter, 'input', draw);
  on(channel, 'change', draw);
  on(host.querySelector('[data-tool-command="export-chat"]'), 'click', () => download('rustforge-chat.log',
    selected().map(row => `${date(row.time)} ${row.channel} ${row.author} ${row.message}`).join('\n'), 'text/plain'));
  draw();
  poll(async () => {
    try {
      const updates = await ask('chat_lines', { after });
      if (signal.aborted) return;
      notice.textContent = '';
      if (updates.length) { after = updates.at(-1).sequence; rows = [...rows, ...updates].slice(-2000); draw(); }
    } catch (error) { if (!signal.aborted) notice.textContent = t(String(error)); }
  }, 2800);
}

function mountMaintenance(host, profile, ask, on, poll, signal, confirmAction, notify) {
  const form = host.querySelector('form');
  const report = host.querySelector('.maintenance-status');
  const archives = host.querySelector('[name="backup-archive"]');
  const restore = host.querySelector('[data-tool-command="restore"]');
  const jobs = host.querySelector('.schedule-rows');
  const history = host.querySelector('.operation-rows');
  const recovery = host.querySelector('[data-recovery]');
  const verify = host.querySelector('[data-tool-command="verify"]');
  let revision = '', backupRevision = '', historyRevision = '', pendingRevision = '', canRestore=false;
  const backupButtons=()=>{if(restore) restore.disabled=!archives.value||!canRestore;if(verify)verify.disabled=!archives.value;};
  async function refresh() {
    try {
      const [state, backups, status, runs, pending] = await Promise.all([ask('workspace'), archives ? ask('world_backups') : [], archives ? ask('server_status') : null,
        ask('operation_history'), recovery ? ask('interrupted_maintenance') : null]);
      if (signal.aborted) return;
      const plan = state.jobs.filter(item => item.profileId === profile.id);
      const nextRevision = JSON.stringify(plan);
      if (revision !== nextRevision) {
        revision = nextRevision;
        jobs.innerHTML = plan.length ? table(['Name', 'Action', 'Next run', 'Last result', ''], plan.map(item => [
          esc(item.title), esc(t(readableActions[item.action || 'command'])), item.nextAt ? esc(date(item.nextAt)) : esc(t('Finished')),
          esc(t(item.lastResult) || '—'), `<button type="button" class="button quiet" data-remove-job="${esc(item.id)}">${esc(t('Remove'))}</button>`,
        ])) : empty('timer', 'No scheduled operations', 'Choose an operation and when it should run.');
      }
      const historyVersion=JSON.stringify(runs);
      if(historyRevision!==historyVersion){
        historyRevision=historyVersion;
        history.innerHTML=runs.length ? table(['Time','Action','Status','Result',''],runs.map(run=>[
          esc(date(run.startedAt||run.dueAt)),esc(t(readableActions[run.title]||run.title)),badge(run.status,run.status==='Completed'?'green':run.status==='Approval required'?'amber':''),esc(t(run.detail)||'—'),
          run.status==='Approval required' ? `<div class="actions"><button type="button" class="button" data-approve-run="${esc(run.id)}">${esc(t('Approve wipe'))}</button><button type="button" class="button quiet" data-cancel-run="${esc(run.id)}">${esc(t('Cancel'))}</button></div>` : '',
        ])) : empty('archive','No operation runs','Manual and scheduled operations appear here.');
      }
      const interrupted = status?.state === 'Stopped' ? pending : null;
      const pendingVersion=JSON.stringify(interrupted);
      if(recovery&&pendingRevision!==pendingVersion){
        pendingRevision=pendingVersion;
        recovery.hidden=!interrupted;
        recovery.innerHTML=interrupted ? `<strong>${esc(t('Interrupted maintenance'))}</strong><p>${esc(t('{action} · Steps completed: {count}',{action:t(pending.action),count:pending.cursor}))}</p>
          <div class="actions"><button type="button" class="button" data-maintenance-recovery="continue">${esc(t(pending.rollingBack?'Continue rollback':'Continue'))}</button>
          ${pending.rollingBack?'':`<button type="button" class="button danger" data-maintenance-recovery="rollback">${esc(t('Roll back'))}</button>`}</div>` : '';
      }
      if (archives && backupRevision !== JSON.stringify(backups)) {
        backupRevision = JSON.stringify(backups);
        const value = archives.value;
        const scopeNames={full:'Full server data backup',world:'World snapshot',legacy:'Legacy world snapshot'};
        archives.replaceChildren(...backups.map(item => new Option(`${t(scopeNames[item.scope])} · ${item.name}`,item.name)));
        if (backups.some(item=>item.name===value)) archives.value = value;
      }
      canRestore=status?.state==='Stopped'&&!pending;
      backupButtons();
    } catch (error) { if (!signal.aborted) report.textContent = t(String(error)); }
  }
  on(form, 'submit', async event => {
    event.preventDefault();
    const submit = event.submitter;
    if (submit?.disabled) return;
    const { operation, first, repeat, warning } = Object.fromEntries(new FormData(form));
    const submitJob = async () => {
      if (submit) submit.disabled = true;
      try {
        await ask('add_schedule', { title: t(readableActions[operation]), command: '', action: operation, minutes: Number(repeat),
          startAt: Math.floor(new Date(first).getTime() / 1000), countdown: Number(warning) });
        report.textContent = t('Schedule created.');
        await refresh();
      } catch (error) { report.textContent = t(String(error)); }
      finally { if (submit) submit.disabled = false; }
    };
    if (operation.startsWith('wipe')) {
      confirmAction('Schedule a wipe', 'At the scheduled time RustForge will stop the server, back up the world and wipe it. A running server will be started again.', 'Schedule wipe', submitJob);
    } else await submitJob();
  });
  on(host, 'click', event => {
    const remove = event.target.closest('[data-remove-job]');
    if (remove) callForRemoval(remove.dataset.removeJob);
    const approve=event.target.closest('[data-approve-run]');
    const cancel=event.target.closest('[data-cancel-run]');
    if(approve) confirmAction('Approve wipe','The queued wipe will run once after this confirmation.','Approve wipe',()=>decide(approve.dataset.approveRun,true));
    if(cancel) decide(cancel.dataset.cancelRun,false);
    const resume=event.target.closest('[data-maintenance-recovery]');
    if(resume){
      const rollback=resume.dataset.maintenanceRecovery==='rollback';
      confirmAction('Interrupted maintenance','RustForge will reconcile completed file moves using the saved plan.',rollback?'Roll back':'Continue',async()=>{
        notify(await ask('recover_maintenance',{rollback})); await refresh();
      });
    }
  });
  async function decide(run,approve){try{await ask('decide_operation',{run,approve});await refresh();}catch(error){report.textContent=t(String(error));}}
  on(archives,'change',backupButtons);
  on(verify,'click',async()=>{
    verify.disabled=true;
    try{report.textContent=t(await ask('verify_world_backup',{archive:archives.value}));}
    catch(error){report.textContent=t(String(error));}
    finally{backupButtons();}
  });
  async function callForRemoval(jobId) {
    try { await ask('remove_schedule', { id: jobId }); await refresh(); }
    catch (error) { report.textContent = t(String(error)); }
  }
  on(restore, 'click', () => {
    const archive = archives.value;
    if (!archive) return;
    confirmAction('Restore backup', 'Restore the data included in the selected archive? RustForge saves a verified backup before replacing existing data.', 'Restore backup', async () => {
      const message = await ask('restore_world', { archive });
      notify(message);
      await refresh();
    });
  });
  poll(refresh, 6000);
}

function mountMap(host, ask, on, poll, signal, notify) {
  const canvas = host.querySelector('.world-canvas');
  const context = canvas.getContext('2d');
  const viewport = host.querySelector('.world-viewport');
  const placeholder = host.querySelector('.world-empty');
  const status = host.querySelector('.map-status');
  const coordinate = host.querySelector('.map-coordinate');
  const selector = host.querySelector('#world-file');
  const markerLayer = host.querySelector('.world-markers');
  const markers = new Map();
  const heat = document.createElement('canvas');
  heat.width = heat.height = 224;
  const layers = new Set([...mapLayers.map(([key]) => key), 'heat', 'grid']);
  let image, mapSize, selectedMap, maps = [], mapRevision = 0, view = { zoom: 1, x: 0, y: 0 };
  let renderedAt = 0;
  let activity = { live: [], history: [], sampled: 0 }, drag, frame = 0, heatDirty = true, requested = '';
  let next = { width: viewport.clientWidth, height: viewport.clientHeight };
  const mapBox = () => {
    const side = Math.min(next.width, next.height) * .94 * view.zoom;
    return { side, left: (next.width - side) / 2 + view.x, top: (next.height - side) / 2 + view.y };
  };
  const project = point => [point.x / mapSize + .5, .5 - point.z / mapSize];
  const query = new URLSearchParams(location.search);
  const focus = query.has('x') && query.has('z') ? { x:Number(query.get('x')), z:Number(query.get('z')),
    seed:Number(query.get('seed')), size:Number(query.get('size')) } : null;
  const matchFocus = file => focus && file && (file.name === 'remote' ||
    file.name.startsWith(`proceduralmap.${focus.size}.${focus.seed}.`) ||
    (file.current && (!file.name.startsWith('proceduralmap.') || focus.size <= 0)));
  const refreshStatus = () => {
    if (!selectedMap) return;
    if (focus) {
      status.textContent = matchFocus(selectedMap) ? t('Combat location') : t('The combat map is unavailable.');
      return;
    }
    status.textContent = selectedMap.current ? (activity.error ? t('Telemetry unavailable') :
      activity.sampled ? t('{count} live markers · {samples} samples', { count: activity.live.length, samples: activity.history.length }) :
      t('Waiting for live activity')) : t('Historical map · live overlays hidden');
  };
  function paintHeat() {
    const brush = heat.getContext('2d');
    brush.clearRect(0, 0, heat.width, heat.height);
    brush.globalCompositeOperation = 'lighter';
    for (const point of activity.history) {
      if (!layers.has(point.kind)) continue;
      const [x, y] = project(point).map(value => value * heat.width);
      if (x < 0 || y < 0 || x > heat.width || y > heat.height) continue;
      const radius = 7;
      const gradient = brush.createRadialGradient(x, y, 0, x, y, radius);
      gradient.addColorStop(0, '#ff69272b');
      gradient.addColorStop(.45, '#ff992c14');
      gradient.addColorStop(1, '#ff992c00');
      brush.fillStyle = gradient;
      brush.fillRect(x - radius, y - radius, radius * 2, radius * 2);
    }
    heatDirty = false;
  }
  function draw() {
    frame = 0;
    const dpr = Math.min(devicePixelRatio, 2);
    canvas.width = next.width * dpr;
    canvas.height = next.height * dpr;
    context.scale(dpr, dpr);
    const visible = new Set();
    if (!image || !mapSize) {
      markerLayer.replaceChildren();
      markers.clear();
      return;
    }
    const { side, left, top } = mapBox();
    context.drawImage(image, left, top, side, side);
    if (layers.has('heat') && selectedMap?.current) {
      if (heatDirty) paintHeat();
      context.drawImage(heat, left, top, side, side);
    }
    context.save();
    context.beginPath();
    context.rect(left, top, side, side);
    context.clip();
    if (layers.has('grid')) {
      const count = Math.max(3, Math.floor(mapSize / 150));
      context.strokeStyle = '#e6ecff3b';
      context.fillStyle = '#f9f5ebc4';
      context.font = '10px system-ui';
      const spacing = side / count;
      for (let i = 1; i < count; i++) {
        context.beginPath();
        context.moveTo(left + i * spacing, top);
        context.lineTo(left + i * spacing, top + side);
        context.moveTo(left, top + i * spacing);
        context.lineTo(left + side, top + i * spacing);
        context.stroke();
      }
      if (spacing > 21) for (let i = 0; i < count; i++) {
        const col = i < 26 ? String.fromCharCode(65 + i) : 'A' + String.fromCharCode(65 + i - 26);
        context.fillText(col, left + i * spacing + 5, top + 13);
        context.fillText(String(i + 1), left + 4, top + i * spacing + 25);
      }
    }
    if (selectedMap?.current && placeholder.hidden) for (const point of activity.live) {
      const layer = mapLayers.find(([key]) => key === point.kind);
      if (!layer || !layers.has(point.kind)) continue;
      const [x, y] = project(point);
      const px = left + x * side, py = top + y * side;
      if (point.kind === 'player' && point.steam && x >= 0 && x <= 1 && y >= 0 && y <= 1 &&
          px >= 0 && px <= next.width && py >= 0 && py <= next.height) {
        visible.add(point.steam);
        let marker = markers.get(point.steam);
        if (!marker) {
          marker = document.createElement('button');
          marker.type = 'button';
          marker.className = 'world-player-marker';
          marker.dataset.steam = point.steam;
          markerLayer.append(marker);
          markers.set(point.steam, marker);
        }
        const label = t('Open profile for {player}', { player:point.name || point.steam });
        marker.title = label;
        marker.setAttribute('aria-label', label);
        marker.style.left = `${px}px`;
        marker.style.top = `${py}px`;
      }
      context.beginPath();
      context.arc(px, py, point.kind === 'player' ? 4 : 6, 0, Math.PI * 2);
      context.fillStyle = layer[2];
      context.strokeStyle = '#121823';
      context.lineWidth = 1.5;
      context.fill();
      context.stroke();
      if (view.zoom >= 1.5 && point.name) {
        context.fillStyle = '#f1f5ff';
        context.font = '11px system-ui';
        context.fillText(point.name, px + 9, py + 4, 125);
      }
    }
    for (const [steam, marker] of markers) if (!visible.has(steam)) {
      marker.remove(); markers.delete(steam);
    }
    if (matchFocus(selectedMap)) {
      const [x, y] = project(focus);
      context.beginPath();
      context.arc(left + x * side, top + y * side, 7, 0, Math.PI * 2);
      context.fillStyle = '#ff635e';
      context.strokeStyle = '#fff7e9';
      context.lineWidth = 2;
      context.fill();
      context.stroke();
    }
    context.restore();
  }
  const request = () => { if (!frame) frame = requestAnimationFrame(draw); };
  const resize = new ResizeObserver(entries => {
    next = { width: entries[0].contentRect.width, height: entries[0].contentRect.height };
    request();
  });
  resize.observe(viewport);
  async function choose(name, keepView = false) {
    selectedMap = maps.find(item => item.name === name);
    if (!selectedMap) return;
    requested = name;
    const generation = ++mapRevision;
    selector.value = name;
    placeholder.hidden = false;
    request();
    placeholder.innerHTML = empty('map', 'Rendering terrain', 'The world remains available while RustForge renders this file.');
    try {
      const bytes = new Uint8Array(await ask('render_world', { name }));
      if (signal.aborted || generation !== mapRevision) return;
      const worldSize = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getUint32(0, true);
      const bitmap = await createImageBitmap(new Blob([bytes.subarray(4)], { type: 'image/png' }));
      if (signal.aborted || generation !== mapRevision) { bitmap.close(); return; }
      image?.close();
      image = bitmap; mapSize = worldSize; placeholder.hidden = true; renderedAt=Date.now();
      if (!keepView) view = { zoom: 1, x: 0, y: 0 };
      heatDirty = true;
      refreshStatus(); request();
    } catch (error) {
      if (signal.aborted || generation !== mapRevision) return;
      image?.close(); image = null; request();
      placeholder.innerHTML = empty('map', 'Could not render the map', String(error));
    }
  }
  on(selector, 'change', () => choose(selector.value));
  on(host, 'change', event => {
    const key = event.target.dataset.layer;
    if (!key) return;
    if (event.target.checked) layers.add(key); else layers.delete(key);
    heatDirty = true; request();
  });
  function zoom(factor) { view.zoom = Math.min(8, Math.max(1, view.zoom * factor)); request(); }
  on(host, 'click', event => {
    const action = event.target.closest('[data-map-view]')?.dataset.mapView;
    if (action === 'reset') { view = { zoom: 1, x: 0, y: 0 }; request(); }
    if (action === 'in') zoom(1.3);
    if (action === 'out') zoom(1 / 1.3);
  });
  on(markerLayer,'click',async event=>{
    const marker = event.target.closest('.world-player-marker');
    if (!marker || marker.disabled) return;
    marker.disabled = true;
    try { await ask('open_player_profile', { steam:marker.dataset.steam }); }
    catch (error) { if (!signal.aborted) notify(String(error),'error'); }
    finally { marker.disabled = false; }
  });
  viewport.addEventListener('wheel', event => { if (image) { event.preventDefault(); zoom(Math.exp(-event.deltaY * .0018)); } }, { passive: false, signal });
  on(canvas, 'pointerdown', event => {
    if (!image || event.button !== 0) return;
    drag = { x: event.clientX - view.x, y: event.clientY - view.y };
    canvas.setPointerCapture(event.pointerId);
  });
  on(canvas, 'pointermove', event => {
    if (!image) return;
    if (drag) { view.x = event.clientX - drag.x; view.y = event.clientY - drag.y; request(); }
    const rect = canvas.getBoundingClientRect(), box = mapBox();
    const x = (event.clientX - rect.left - box.left) / box.side - .5;
    const z = .5 - (event.clientY - rect.top - box.top) / box.side;
    coordinate.value = `X ${Math.round(x * mapSize)} · Z ${Math.round(z * mapSize)}`;
  });
  on(canvas, 'pointerup', () => { drag = null; });
  on(canvas, 'lostpointercapture', () => { drag = null; });
  poll(async () => {
    try {
      const list = await ask('map_files');
      if (signal.aborted) return;
      const selection = list.find(item => item.name === requested) || list.find(matchFocus) || list[0];
      if (JSON.stringify(maps) !== JSON.stringify(list)) {
        maps = list;
        selector.replaceChildren(...maps.map(item => new Option(item.name === 'remote' ? t('Remote map') : item.name, item.name)));
        if (selection?.name === requested) { selector.value = requested; selectedMap = selection; }
      }
      selector.disabled = !selection;
      if (!selection) {
        requested = ''; selectedMap = null;
        image?.close(); image = null; request();
        placeholder.hidden = false;
        placeholder.innerHTML = empty('map', 'No map file yet', 'Start a local server to generate its world, or set a remote HTTPS map URL.');
      } else if (selection.name !== requested) {
        await choose(selection.name);
      } else if (selection.name==='remote' && Date.now()-renderedAt>600000) {
        await choose(selection.name,true);
      }
      if (signal.aborted || !selectedMap?.current) { refreshStatus(); return; }
      const samples = await ask('world_activity', { after: activity.sampled || 0 });
      if (signal.aborted) return;
      const cutoff = Date.now() / 1000 - 3600;
      const history = samples.sampled < activity.sampled ? samples.history :
        [...activity.history, ...samples.history].filter(point => point.time > cutoff).slice(-6000);
      if (samples.sampled !== activity.sampled || history.length !== activity.history.length) heatDirty = true;
      activity = { ...samples, history };
      refreshStatus(); request();
    } catch (error) { if (!signal.aborted) status.textContent = t(String(error)); }
  }, 8400);
  return () => { resize.disconnect(); cancelAnimationFrame(frame); image?.close(); };
}

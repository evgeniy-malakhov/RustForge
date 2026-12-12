import { t } from '../i18n/messages.js';
import { badge, button, card, date, esc, field, icon, select, table, title } from '../ui.js';
import './players.css';

const phases = [['', 'Everyone'], ['online', 'Online'], ['offline', 'Offline'], ['loading', 'Loading in'], ['queue', 'Queue']];
const tabs = [['directory', 'Directory'], ['combat', 'Fights'], ['active', 'Active sanctions'], ['history', 'Moderation history'], ['staff', 'Staff actions']];
const tabIcons = ['users', 'zap', 'ban', 'list', 'shield-check'];
const scopes = [['wipe', 'This wipe'], ['', 'All time'], ['custom', 'Custom period']];
const names = Object.fromEntries([...phases, ...tabs]);
const when = value => value ? date(value) : '—';
const number = value => Number.isFinite(value) ? String(Math.round(value * 100) / 100) : '—';
const ctl = (label, command, other = '', image = '', style = '') => `<button type="button" class="button ${style}" data-player-command="${command}" ${other}>${image ? icon(image) : ''}${esc(t(label))}</button>`;
const empty = label => `<p class="muted player-empty">${esc(t(label))}</p>`;
const actor = row => row.actorName ? `${row.actorName} · ${row.actor}` : row.actor;
const actionNames = {
  kick:'Kick', ban:'Ban', banid:'Ban', unban:'Unban', mute:'Mute', unmute:'Unmute', teleport:'Teleport',
  ownerid:'Grant owner', moderatorid:'Grant moderator', removeowner:'Revoke owner', removemoderator:'Revoke moderator',
  give:'Give item', loadout:'Give loadout', 'oxide.grant':'Grant plugin permission', 'oxide.revoke':'Revoke plugin permission',
  'oxide.usergroup add':'Add to plugin group', 'oxide.usergroup remove':'Remove from plugin group',
  'demo.record':'Start demo', 'demo.stop':'Stop demo'
};
const actionLabel = row => t(actionNames[row.action?.replace(/^global\./, '')] || row.action || row.kind || '');

export function playerWorkspacePage(actions, profile) {
  const telemetry = profile.mode !== 'local' ? `<p class="muted">${esc(t('On a remote server, install RustForgePlayers on the host and enable background activity collection.'))}</p>` :
    profile.framework === 'vanilla' ? button('Install Oxide or Carbon', 'navigate', 'layers', 'primary', 'data-page="plugins"') :
      ctl('Install player telemetry', 'telemetry', '', 'download');
  return title('Players', 'Review player profiles, combat and moderation.', actions) +
    `<section data-player-workspace class="player-workspace">
      <div class="player-toolbar" aria-label="${esc(t('Players'))}">
      ${tabs.map(([id, label], index) => ctl(label, 'tab', `data-tab="${id}" aria-controls="player-page" aria-pressed="${id === 'directory'}"`, tabIcons[index], 'quiet')).join('')}
      </div><div class="player-layout"><div class="stack" id="player-page" data-player-page></div><aside class="card player-drawer" data-player-drawer aria-labelledby="player-drawer-title" hidden></aside></div>
      <details class="card player-settings"><summary>${esc(t('Telemetry and data providers'))}</summary>
        <div class="stack card-pad"><p class="muted">${esc(t('Install RustForgePlayers on Oxide or Carbon to capture combat, chat, demos and in-game staff actions.'))}</p>
        <div class="actions">${telemetry}<span data-telemetry-status></span></div>
        <p class="muted">${esc(t('A player lookup sends their Steam ID to Steam and their IP address to IPinfo when those keys are configured.'))}</p>
        <form data-provider class="form-grid">${select('provider','Provider',[['steam','Steam'],['ipinfo','IPinfo']])}
          ${field('key','API key','','password','autocomplete="new-password"')}<div class="actions"><button class="button primary">${esc(t('Save key'))}</button>
          ${ctl('Remove key','remove-key')}</div></form>
        <form data-loadout class="stack">${field('name','Loadout name','','text','required maxlength="64"')}
          <label>${esc(t('Item short name and quantity per line'))}<textarea name="items" placeholder="scrap 100" rows="3" required></textarea></label>
          <button class="button" type="submit">${esc(t('Save loadout'))}</button></form>
      </div></details><p class="player-notice" data-player-notice role="status"></p>
    </section>`;
}

export function detachedPlayerPage(profile) {
  return title('Player profile', esc(profile.name)) + `<section data-player-workspace class="player-workspace standalone-player">
    <div class="player-layout"><div class="stack" id="player-page" data-player-page hidden></div>
    <aside class="card player-drawer" data-player-drawer aria-labelledby="player-drawer-title" hidden></aside></div>
    <p class="player-notice" data-player-notice role="status"></p></section>`;
}

function periodFields(scope = 'wipe') {
  return `${select('scope','Period',scopes,scope)}${field('from','From','','datetime-local')}${field('to','To','','datetime-local')}`;
}
const seconds = text => text ? Math.floor(new Date(text).getTime() / 1000) || 0 : 0;
function period(form) {
  const fields = form.elements;
  return fields.scope.value === 'custom' ? { scope:'custom', from:seconds(fields.from.value), to:seconds(fields.to.value) } :
    { scope:fields.scope.value };
}
function syncPeriod(form) {
  if (!form?.elements.scope) return;
  const custom = form.elements.scope.value === 'custom';
  for (const name of ['from', 'to']) {
    form.elements[name].disabled = !custom;
    form.elements[name].closest('label').hidden = !custom;
  }
}

function tags(player) {
  const info = player.enrichment || {};
  return [
    player.banned && badge('Banned','amber'), player.muted && badge('Muted','amber'),
    info.vpn === true && badge('VPN','amber'), info.vac === true && badge('VAC','amber'),
    info.gameBans > 0 && badge(t('Game bans ({count})',{count:info.gameBans}),'amber'),
    info.communityBan === true && badge('Community ban','amber')
  ].filter(Boolean).join(' ') || '—';
}

function history(rows) {
  return rows.length ? table(['Time', 'Steam ID', 'Action', 'Operator', 'Reason', 'Expires'], rows.map(row => [
    esc(when(row.at)), esc(row.steam || '—'), esc(actionLabel(row)), esc(actor(row) || '—'),
    esc([row.text, row.error].filter(Boolean).join(' · ') || '—'), esc(when(row.expires))
  ])) : empty('No recorded actions');
}

function stats({player, stats, weapons, rivals, timeline, sessions, seconds}) {
  const signals = player.enrichment || {};
  const rates = stats.kills ? `${number(stats.headshots * 100 / stats.kills)}%` : '—';
  const metrics = [
    ['Kills', stats.kills], ['Deaths', stats.deaths], ['Kill / death ratio', stats.kd],
    ['Fatal headshots', stats.headshots], ['Fatal headshot rate', rates],
    ['Server fatal headshot rate', stats.serverHeadshotRate == null ? '—' : `${number(stats.serverHeadshotRate)}%`],
    ['Server average kills', stats.serverKillsAverage], ['Server average deaths', stats.serverDeathsAverage],
    ['Server K/D', stats.serverKd], ['Average kill distance', stats.averageDistance],
    ['Longest kill distance', stats.maxDistance], ['Time on server (hours)', seconds / 3600]
  ];
  const profile = [
    ['Steam ID', player.steam], ['IP address', player.ip], ['Country', signals.country || signals.steamCountry],
    ['System', player.system], ['Hours in Rust', signals.rustMinutes == null ? null : number(signals.rustMinutes / 60)],
    ['First seen', when(player.firstSeen)], ['Last seen', when(player.lastSeen)]
  ];
  const mini = rows => rows.length ? `<ul>${rows.map(row => `<li>${esc(row.name)} · ${esc(row.count)}</li>`).join('')}</ul>` : empty('No samples');
  return `<dl class="player-fields">${profile.map(([key, value]) => `<div><dt>${esc(t(key))}</dt><dd>${esc(value || '—')}</dd></div>`).join('')}</dl>
    <details class="player-disclosure" open><summary>${esc(t('Combat statistics'))}</summary>
      <dl class="player-fields player-metrics">${metrics.map(([key, value]) => `<div><dt>${esc(t(key))}</dt><dd>${esc(typeof value === 'number' ? number(value) : value ?? '—')}</dd></div>`).join('')}</dl>
      <div class="player-breakdown"><section><h3>${esc(t('Favourite weapons'))}</h3>${mini(weapons)}</section><section><h3>${esc(t('Rivals'))}</h3>${mini(rivals)}</section></div></details>
    <details class="player-disclosure"><summary>${esc(t('Sessions'))} · ${sessions.length}</summary>${sessions.length ? table(['From','To'],sessions.map(row=>[esc(when(row.from)),esc(when(row.to))])) : empty('No samples')}</details>
    <details class="player-disclosure"><summary>${esc(t('Player history'))} · ${timeline.length}</summary>
      ${timeline.length ? timeline.map(row=>`<div class="player-event"><time>${esc(when(row.at))}</time><strong>${esc(actionLabel(row))}</strong>
       <span>${esc([actor(row), row.text, row.error].filter(Boolean).join(' · '))}</span></div>`).join('') : empty('No recorded actions')}</details>`;
}

function fightList(rows) {
  return rows.length ? rows.map(row => `<details class="fight-row">
    <summary><span>${esc(row.name || row.steam || row.npc || t(row.cause || 'Environment'))} → ${esc(row.opponentName || row.other)}</span><small>${esc(when(row.at))}${row.weapon ? ` · ${esc(row.weapon)}` : ''}${Number.isFinite(row.distance) ? ` · ${esc(number(row.distance))} m` : ''}</small>
      ${row.headshot ? badge('Headshot','amber') : ''}</summary>
    <div class="actions">${row.steam ? ctl('Attacker profile','profile',`data-steam="${esc(row.steam)}"`) : ''}
      ${ctl('Victim profile','profile',`data-steam="${esc(row.other)}"`)}
      ${Number.isFinite(row.x) && Number.isFinite(row.z) ? ctl('Show on map','fight-map',`data-event="${esc(row.id)}"`) : ''}</div>
    ${row.hits?.length ? table(['Time','Player','Weapon','Distance','Damage','Headshot'],row.hits.map(hit => [
      esc(when(hit.at)),esc(hit.name || hit.steam),esc(hit.weapon || '—'),esc(number(hit.distance)),esc(number(hit.damage)),esc(hit.headshot ? t('Yes') : '—')
    ])) : empty('No preceding hits recorded')}</details>`).join('') : empty('No fights recorded for this period');
}

export function mountPlayerWorkspace(host, profile, call, options, signal) {
  if (!host || !profile) return () => {};
  const { openModeration, confirm, notice, initialSteam } = options;
  const page = host.querySelector('[data-player-page]');
  const drawer = host.querySelector('[data-player-drawer]');
  const message = host.querySelector('[data-player-notice]');
  const ask = (cmd, data = {}) => call(cmd, { id: profile.id, ...data });
  const fail = error => { if (!signal.aborted) message.textContent = t(String(error)); };
  let tab = 'directory', steam = '', offset = 0, next = null, before = null, request = 0, detailRequest = 0;
  let records = [], lastResponse = '', refreshing = false, rerun = false, previousFocus;
  const setMsg = value => { message.textContent = value; };
  function renderPage() {
    next = before = null;
    offset = 0;
    lastResponse = '';
    const directory = card('Player directory', `<form class="card-pad player-filter" data-directory-filter>
        ${field('search','Search name or Steam ID','','search')}${select('phase','Connection status',phases,'')}
        <span data-roster-state role="status"></span></form><div data-player-results></div>
        <div class="actions card-pad">${ctl('Previous page','previous')}${ctl('Next page','next')}</div>`);
    const fights = card('Fights', `<form class="form-grid card-pad" data-combat-filter>
      ${periodFields()}${field('player','Player Steam ID','','text','pattern="[0-9]{17}"')}
      ${field('opponent','Opponent Steam ID','','text','pattern="[0-9]{17}"')}
      ${field('weapon','Weapon')}${field('minimum','Minimum distance','','number','min="0" step="any"')}
      ${field('maximum','Maximum distance','','number','min="0" step="any"')}
      <label class="player-check"><input type="checkbox" name="headshots">${esc(t('Headshots only'))}</label>
      <div class="actions"><button class="button primary">${esc(t('Apply filters'))}</button>${ctl('Latest fights','latest')}</div>
      </form><div class="card-pad" data-player-results></div><div class="card-pad">${ctl('Older fights','older')}</div>`);
    const nav = `<div class="actions card-pad">${ctl('Previous page','previous')}${ctl('Next page','next')}</div>`;
    page.hidden = false;
    page.innerHTML = (initialSteam ? `<div class="actions">${ctl('Back to player profile','profile',`data-steam="${esc(initialSteam)}"`,'arrow-right','quiet')}</div>` : '') +
      (tab === 'directory' ? directory : tab === 'combat' ? fights : card(names[tab], '<div data-player-results></div>' + nav));
    syncPeriod(page.querySelector('form'));
    host.querySelectorAll('[data-tab]').forEach(button => button.setAttribute('aria-pressed', String(button.dataset.tab === tab)));
    refresh();
  }
  async function refresh() {
    if (signal.aborted || document.hidden) return;
    const revision = ++request, view = tab;
    const target = page.querySelector('[data-player-results]');
    if (!target) return;
    try {
      let data;
      if (view === 'directory') {
        const form = page.querySelector('form');
        data = await ask('player_directory', { search: form.elements.search.value.trim(), phase: form.elements.phase.value, offset });
      } else if (view === 'combat') {
        const form = page.querySelector('form');
        if (!form.checkValidity()) return;
        const f = form.elements;
        data = await ask('player_fights', { filter: { ...period(form), player:f.player.value.trim(), opponent:f.opponent.value.trim(),
          weapon:f.weapon.value.trim(), minimum:f.minimum.value ? Number(f.minimum.value) : null, maximum:f.maximum.value ? Number(f.maximum.value) : null,
          headshots:f.headshots.checked, before } });
      } else data = await ask('moderation_history', { active: view === 'active', staff: view === 'staff', offset });
      if (signal.aborted || revision !== request) return;
      const version = JSON.stringify(data, function(key, value) {
        return key === 'lastSeen' && this.phase === 'online' ? null : value;
      });
      if (version !== lastResponse) {
        lastResponse = version;
        if (view === 'directory') {
          const focused = target.contains(document.activeElement) && document.activeElement.dataset.steam;
          target.innerHTML = data.players.length ? table(['Player', 'Steam ID', 'Status', 'Worth knowing', 'Ping', 'Last seen'], data.players.map(player=>[
            ctl(player.name || player.steam, 'profile', `data-steam="${esc(player.steam)}"`, 'user-cog', 'quiet player-name'), `<code>${esc(player.steam)}</code>`,
            badge(names[player.phase] || 'Offline', player.phase === 'online' ? 'green' : ''), tags(player), esc(player.ping ?? '—'),
            esc(player.phase === 'online' ? t('Now') : when(player.lastSeen))
          ])) : empty('No matching players');
          if (focused) {
            const restored = [...target.querySelectorAll('[data-steam]')].find(button => button.dataset.steam === focused);
            restored?.focus({ preventScroll:true });
          }
        } else if (view === 'combat') {
          records = data.fights;
          const expanded = [...target.querySelectorAll('details[open]')].map(row => row.querySelector('[data-event]')?.dataset.event).filter(Boolean);
          target.innerHTML = fightList(records);
          for (const row of target.querySelectorAll('details')) if (expanded.includes(row.querySelector('[data-event]')?.dataset.event)) row.open = true;
        } else target.innerHTML = history(data.slice(0, 200));
      }
      if (view === 'directory') {
        page.querySelector('[data-player-command="previous"]').disabled = offset === 0;
        page.querySelector('[data-player-command="next"]').disabled = !data.more;
      }
      if (view !== 'directory' && view !== 'combat') {
        page.querySelector('[data-player-command="previous"]').disabled = offset === 0;
        page.querySelector('[data-player-command="next"]').disabled = data.length <= 200;
      }
      if (view === 'combat') {
        next = data.next;
        page.querySelector('[data-player-command="older"]').disabled = !next;
      }
    } catch (error) { if (revision === request) fail(error); }
  }
  async function live() {
    if (signal.aborted || document.hidden || tab !== 'directory') return;
    if (refreshing) { rerun = true; return; }
    refreshing = true;
    try {
      await ask('player_list');
      const state = page.querySelector('[data-roster-state]');
      if (state) state.innerHTML = badge('Live updates','green');
    } catch {
      const state = page.querySelector('[data-roster-state]');
      if (state) state.innerHTML = badge('Waiting for WebRCON','amber');
    } finally {
      refreshing = false;
      refresh();
      if (rerun) { rerun = false; live(); }
    }
  }
  async function loadDetail() {
    if (!steam || drawer.hidden) return;
    const revision = ++detailRequest;
    const target = drawer.querySelector('[data-detail-results]');
    try {
      const data = await ask('player_detail',{steam,filter:period(drawer.querySelector('form'))});
      if (signal.aborted || revision !== detailRequest) return;
      const name = drawer.querySelector('h2');
      name.textContent = data.player.name || steam;
      const opened = [...target.querySelectorAll('details')].map(element => element.open);
      target.innerHTML = badge(names[data.player.phase] || 'Offline', data.player.phase === 'online' ? 'green' : 'neutral') + stats(data);
      if (opened.length) target.querySelectorAll('details').forEach((element, index) => { element.open = opened[index]; });
    } catch (error) {
      if (!signal.aborted && revision === detailRequest) {
        target.textContent = t(String(error));
        fail(error);
      }
    }
  }
  function openDetail(id, trigger) {
    if (drawer.hidden) previousFocus = trigger;
    steam = id;
    if (initialSteam) page.hidden = true;
    drawer.hidden = false;
    drawer.innerHTML = `<header class="card-header"><h2 id="player-drawer-title">${esc(id)}</h2>${initialSteam ? '' : ctl('Close','close','','x','quiet')}</header>
      <div class="card-pad stack"><div class="actions">${ctl('Moderate','moderate','','shield','primary')}${ctl('Look up player','enrich','','search')}${ctl('Player fights','player-fights','','zap')}</div>
      <form class="form-grid" data-profile-filter>${periodFields()}<button class="button" type="submit">${esc(t('Apply filters'))}</button></form>
      <div class="stack" data-detail-results>${empty('Loading player…')}</div></div>`;
    syncPeriod(drawer.querySelector('form'));
    drawer.querySelector('button')?.focus();
    loadDetail();
  }
  function closeDetail() {
    steam = '';
    detailRequest++;
    drawer.hidden = true;
    (previousFocus?.isConnected ? previousFocus : host.querySelector('[data-tab][aria-pressed="true"]'))?.focus();
  }
  async function telemetry() {
    const state = await ask('player_telemetry_state');
    if (!signal.aborted) host.querySelector('[data-telemetry-status]').textContent =
      [state.installed ? t('Telemetry installed') : '', state.gapDetected ? t('Player telemetry history has a gap.') : '', state.steamConfigured ? 'Steam' : '', state.ipConfigured ? 'IPinfo' : ''].filter(Boolean).join(' · ');
  }
  host.addEventListener('click', async event => {
    const item = event.target.closest('[data-player-command]');
    if (!item) return;
    try {
      switch (item.dataset.playerCommand) {
        case 'tab': tab = item.dataset.tab; renderPage(); if (tab === 'directory') live(); break;
        case 'profile': openDetail(item.dataset.steam, item); break;
        case 'close': closeDetail(); break;
        case 'moderate': await openModeration(steam); break;
        case 'previous': offset = Math.max(0,offset-(tab==='directory'?100:200)); await refresh(); break;
        case 'next': offset += tab==='directory'?100:200; await refresh(); break;
        case 'older': before = next; await refresh(); break;
        case 'latest': before = null; await refresh(); break;
        case 'player-fights': {
          const id = steam;
          tab='combat'; closeDetail(); renderPage();
          const field = page.querySelector('form').elements.player;
          field.value = id; field.focus(); await refresh(); break;
        }
        case 'fight-map': {
          const row = records.find(row=>String(row.id) === item.dataset.event);
          if (row) await ask('open_fight_map',{x:row.x,z:row.z,seed:row.seed ?? null,worldSize:row.worldSize ?? null});
          break;
        }
        case 'enrich': {
          item.disabled=true;
          try {
            const result = await ask('enrich_player',{steam});
            setMsg(result.warnings.join(' · ')); await loadDetail(); await refresh();
          } finally { item.disabled=false; }
          break;
        }
        case 'telemetry':
          confirm('Install player telemetry','Install RustForgePlayers to start collecting player telemetry on this server?','Install',async()=>{
            notice(await ask('enable_player_telemetry')); await telemetry();
          });
          break;
        case 'remove-key': {
          const provider = item.closest('form').elements.provider.value;
          await ask('set_player_provider',{provider,key:''}); await telemetry(); break;
        }
      }
    } catch (error) { fail(error); }
  },{signal});
  let searchTimer;
  host.addEventListener('change',event=>{
    if (event.target.name === 'scope') syncPeriod(event.target.form);
  },{signal});
  host.addEventListener('input',event=>{
    if (!event.target.closest('[data-directory-filter]')) return;
    offset=0;
    clearTimeout(searchTimer);
    searchTimer=setTimeout(refresh,160);
  },{signal});
  host.addEventListener('submit',async event=>{
    const form=event.target;
    if (!form.closest('[data-player-workspace]')) return;
    event.preventDefault();
    const input=Object.fromEntries(new FormData(form));
    try {
      if (form.matches('[data-combat-filter]')) { before=null; await refresh(); }
      if (form.matches('[data-directory-filter]')) { offset=0; await refresh(); }
      if (form.matches('[data-profile-filter]')) await loadDetail();
      if (form.matches('[data-provider]')) { await ask('set_player_provider',input); form.elements.key.value=''; await telemetry(); notice(t('Key saved')); }
      if (form.matches('[data-loadout]')) {
        const items=input.items.split(/\r?\n/).map(line=>line.trim()).filter(Boolean).map(line=>{
          const matches=/^([\w.-]+)\s+(\d+)$/.exec(line);
          if (!matches) throw 'Enter one item short name and quantity per line.';
          return { name:matches[1],amount:Number(matches[2]) };
        });
        await ask('save_loadout',{name:input.name,items}); notice(t('Loadout saved'));
      }
    } catch (error) { fail(error); }
  },{signal});
  host.addEventListener('keydown',event=>{
    if (!initialSteam && event.key==='Escape' && !document.querySelector('dialog[open]') && !drawer.hidden) {
      closeDetail();
    }
  },{signal});
  if (initialSteam) {
    openDetail(initialSteam);
    return loadDetail;
  }
  renderPage();
  live();
  telemetry().catch(fail);
  const timer=setInterval(()=>tab==='directory'?live():tab==='combat' && before!=null?undefined:refresh(),3000);
  signal.addEventListener('abort',()=>{clearInterval(timer);clearTimeout(searchTimer);});
  return live;
}

export async function moderationForm(steam, loadouts, modal) {
  const rows = Object.entries(actionNames).filter(([key]) => key !== 'ban');
  const nameList = loadouts.map(name=>`<option value="${esc(name)}"></option>`).join('');
  const element = modal('Player moderation', `<form class="stack" data-form="moderate">
    ${field('steam','Steam ID',steam || '','text','inputmode="numeric" pattern="[0-9]{17}" required')}
    ${select('operation','Action',rows)}
    <div data-action-field hidden>${field('argument','Argument','','text','list="moderation-loadouts"')}</div>
    <datalist id="moderation-loadouts">${nameList}</datalist>
    <div data-action-quantity hidden>${field('amount','Quantity',1,'number','min="1" max="10000"')}</div>
    <div data-action-duration hidden>${field('duration','Duration (e.g. 7d or 2h30m)','','text','maxlength="32"')}</div>
    ${field('reason','Reason','','text','maxlength="180"')}
    ${field('actor','Operator','','text','maxlength="80"')}
    <button class="button primary" type="submit">${esc(t('Apply action'))}</button>
  </form>`);
  const form=element.querySelector('form');
  const change=()=>{
    const op=form.elements.operation.value;
    const argument={teleport:'Destination Steam ID',give:'Item short name',loadout:'Loadout name'}[op] || (op.startsWith('oxide.')?'Permission or group':'');
    const row=form.querySelector('[data-action-field]');
    row.hidden=!argument;
    row.querySelector('label').firstChild.textContent=t(argument);
    form.elements.argument.required=Boolean(argument);
    form.elements.argument.disabled=!argument;
    if (op==='loadout') form.elements.argument.setAttribute('list','moderation-loadouts'); else form.elements.argument.removeAttribute('list');
    form.querySelector('[data-action-quantity]').hidden=op!=='give';
    const duration=form.querySelector('[data-action-duration]');
    duration.hidden=!['banid','mute'].includes(op);
    form.elements.duration.disabled=duration.hidden;
  };
  form.elements.operation.addEventListener('change',change);
  change();
}

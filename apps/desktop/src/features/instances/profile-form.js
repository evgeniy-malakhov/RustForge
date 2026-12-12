import { button, esc, field, icon, select } from '../../ui.js';
import { t, languageTag } from '../../i18n/messages.js';
import './profile-form.css';

const CUSTOM = ':custom';
const modes = [['local', 'Local server'], ['rcon', 'Remote WebRCON'], ['panel', 'RSM Web API']];
const fallbackBranches = [{ name: 'public' }, { name: 'staging' }];
const labels = { public: 'Public · Stable', staging: 'Staging · Preview' };
const states = new WeakMap();

function nextPorts(profiles) {
  const local = profiles.filter(profile => profile.mode === 'local');
  const udp = new Set(local.flatMap(profile => [profile.gamePort, profile.queryPort]));
  const tcp = new Set(local.map(profile => Number(new URL(profile.rconEndpoint).port)));
  let game = 28015;
  while (udp.has(game) || udp.has(game + 2) || tcp.has(game + 1)) game += 10;
  return { gamePort: game, queryPort: game + 2, rconEndpoint: `ws://127.0.0.1:${game + 1}` };
}

function defaultProfile(mode, profiles) {
  return {
    id: '', mode, name: '', root: '', identity: 'rustforge', branch: 'public', steamcmd: '',
    framework: 'vanilla', ...nextPorts(profiles), panelUrl: '', panelCa: '', maxPlayers: 100,
    worldSize: 3500, seed: 12345, mapUrl: '', mapPreset: '', bindIp: '', group: '',
    sshHost: '', sshService: '', recoverAfterCrash: false, collectActivity: false,
  };
}

export function openProfileForm({ dialog, invoke, selected, mode = 'local', profiles }) {
  const profile = selected || defaultProfile(mode, profiles);
  const modal = dialog(selected ? 'Edit instance' : 'Create an instance', `
    <form data-form="profile" class="profile-form">
      <div class="profile-fields">
      <section class="profile-section">
        <h3>${esc(t('Instance'))}</h3>
        <div class="form-grid">
          ${field('name', 'Instance name', profile.name, 'text', 'required maxlength="120" autofocus')}
          ${select('mode', 'Connection type', modes, profile.mode)}
          ${field('group', 'Group (optional)', profile.group)}
        </div>
      </section>
      <section class="profile-section" data-mode="local">
        <h3>${esc(t('Installation'))}</h3>
        ${field('root', 'Dedicated server directory', profile.root, 'text', `placeholder="${esc(t('Automatic folder'))}"`)}
        <p class="profile-hint">${esc(t('Leave the directory blank to create a separate folder automatically.'))}</p>
        <div class="form-grid profile-software">
          ${select('branchChoice', 'Steam branch', [], '', 'aria-describedby="branch-summary"')}
          ${select('framework', 'Mod framework', [], '', 'aria-describedby="framework-summary"')}
          <div id="custom-branch">${field('customBranch', 'Exact Steam branch name', '', 'text', 'maxlength="120" pattern="[A-Za-z0-9_\\-]+" placeholder="my-private-branch"')}</div>
          <div id="branch-secret">${field('branchSecret', 'Branch password (if required)', '', 'password', 'autocomplete="new-password"')}</div>
        </div>
        <p class="profile-hint" id="branch-summary"></p>
        <p class="profile-hint" id="framework-summary" hidden></p>
        <div class="profile-refresh">
          ${button('Refresh from Steam', 'refresh-branches', 'refresh-cw')}
          <span id="branch-source" role="status"></span>
        </div>
        <details class="profile-advanced"><summary>${esc(t('SteamCMD settings'))}</summary>
          ${field('steamcmd', 'SteamCMD executable (optional on Windows)', profile.steamcmd)}
        </details>
      </section>
      <section class="profile-section" data-mode="local">
        <h3>${esc(t('World'))}</h3>
        <div class="form-grid">
          ${field('identity', 'Server identity', profile.identity, 'text', 'required pattern="[A-Za-z0-9_\\-]+" maxlength="120"')}
          ${field('maxPlayers', 'Maximum players', profile.maxPlayers, 'number', 'required min="1" max="65535"')}
        </div>
        ${select('mapKind', 'Map type', [['procedural', 'Vanilla procedural'], ['sparse', 'Procedural · sparse infrastructure'], ['custom', 'Custom map URL']], profile.mode === 'local' && profile.mapUrl ? 'custom' : profile.mapPreset === 'sparse' ? 'sparse' : 'procedural')}
        <div class="form-grid" data-map="procedural">
          ${field('worldSize', 'World size', profile.worldSize, 'number', 'required min="1000" max="6000"')}
          ${field('seed', 'Map seed', profile.seed, 'number', 'required min="0" max="2147483647"')}
        </div>
        <div data-map="custom">${field('mapUrl', 'Direct .map URL', profile.mapUrl, 'url', 'required placeholder="https://example.com/island.map"')}</div>
        <p class="profile-hint" id="generation-hint" hidden>${esc(t('Uses Rust’s world configuration to reduce roads and rails. Use a new seed or wipe the old world before changing presets.'))}</p>
      </section>
      <section class="profile-section">
        <h3>${esc(t('Connection'))}</h3>
        <div class="form-grid" data-mode="local">
          ${field('gamePort', 'Game port (UDP)', profile.gamePort, 'number', 'required min="1" max="65535"')}
          ${field('queryPort', 'Query port (UDP)', profile.queryPort, 'number', 'required min="1" max="65535"')}
          ${field('bindIp', 'Bind IPv4 address (optional)', profile.bindIp, 'text', `placeholder="${esc(t('localhost example'))}"`)}
        </div>
        <div data-mode="local rcon">${field('rconEndpoint', 'WebRCON origin', profile.rconEndpoint, 'text', 'required placeholder="wss://server.example.com:28016"')}</div>
        <div class="stack" data-mode="rcon">
          ${field('remoteMapUrl', 'Remote map HTTPS URL (optional)', profile.mode === 'rcon' ? profile.mapUrl : '', 'url')}
          <details class="profile-advanced">
            <summary>${esc(t('Remote lifecycle via SSH'))}</summary>
            <div class="form-grid">
              ${field('sshHost', 'OpenSSH destination', profile.sshHost, 'text', 'placeholder="rust@server.example.com"')}
              ${field('sshService', 'Systemd unit', profile.sshService, 'text', 'placeholder="rust.service"')}
            </div><p class="profile-hint">${esc(t('Uses your existing SSH key and known host. Allow the login to manage this unit with non-interactive sudo.'))}</p>
          </details>
        </div>
        <div class="stack" data-mode="panel">
          ${field('panelUrl', 'RSM Web HTTPS origin', profile.panelUrl, 'url', 'required placeholder="https://rust.example.com:9865"')}
          <label>${esc(t('Trusted CA certificate (PEM, optional)'))}<textarea name="panelCa" class="code-edit" rows="3" spellcheck="false">${esc(profile.panelCa)}</textarea></label>
        </div>
        <div id="credential-label">${field('access', 'WebRCON password', '', 'password', 'autocomplete="new-password"')}</div>
        <p class="profile-hint" id="credential-hint"></p>
      </section>
      <section class="profile-section" data-mode="local rcon">
        <h3>${esc(t('Monitoring'))}</h3>
        <label class="profile-check"><input type="checkbox" name="collectActivity" ${profile.collectActivity ? 'checked' : ''}>
          <span>${esc(t('Collect chat and map activity in the background'))}</span></label>
        <label class="profile-check" data-mode="local"><input type="checkbox" name="recoverAfterCrash" ${profile.recoverAfterCrash ? 'checked' : ''}>
          <span>${esc(t('Restart after an unexpected exit'))}</span></label>
      </section>
      </div>
      <div class="actions profile-footer">
        <p class="notice error" data-profile-error role="alert" tabindex="-1" hidden></p>
        <button class="button primary" type="submit">${icon('check')}${esc(t('Save instance'))}</button>
        ${selected ? '' : `<button class="button" type="submit" data-intent="install" data-mode="local">${icon('download')}${esc(t('Save, install and start'))}</button>`}
      </div>
    </form>`);
  const form = modal.querySelector('form');
  const state = { profile, modal, invoke, catalog: null, loading: false, enteredBranch: '',
    selectedBranch: profile.branch, framework: profile.framework };
  states.set(form, state);
  form.addEventListener('change', event => {
    if (event.target.name === 'mode') {
      configure(form);
      if (form.elements.mode.value === 'local' && !state.catalog && !state.loading) refreshBranchList(form);
    }
    if (event.target.name === 'branchChoice') {
      state.selectedBranch = event.target.value;
      if (state.selectedBranch === CUSTOM && !state.enteredBranch) {
        state.enteredBranch = '';
        form.elements.customBranch.value = '';
      }
      form.elements.branchSecret.value = '';
      syncBranch(form);
      if (state.selectedBranch === CUSTOM) form.elements.customBranch.focus();
    }
    if (event.target.name === 'framework') state.framework = event.target.value;
    if (event.target.name === 'mapKind') configureMap(form);
  });
  form.elements.customBranch.addEventListener('input', event => {
    state.enteredBranch = event.target.value;
    form.elements.branchSecret.value = '';
    syncBranch(form);
  });
  configure(form);
  if (profile.mode === 'local') refreshBranchList(form);
}

function configure(form) {
  const { profile } = states.get(form);
  const mode = form.elements.mode.value;
  for (const section of form.querySelectorAll('[data-mode]')) {
    const active = section.dataset.mode.split(' ').includes(mode);
    section.hidden = !active;
    const controls = section.matches('button') ? [section] : section.querySelectorAll('input, select, textarea, button');
    for (const control of controls) control.disabled = !active;
  }
  form.querySelector('#credential-label label').firstChild.textContent = t(mode === 'panel' ? 'RSM Web API key' : 'WebRCON password');
  form.elements.access.required = mode !== 'local' && (!profile.id || profile.mode !== mode);
  form.querySelector('#credential-hint').textContent = t(mode === 'local'
    ? 'Leave the WebRCON password blank to keep the stored value or generate one for this instance.'
    : 'Credentials are stored in the operating system credential store.');
  form.querySelector('[data-action="refresh-branches"]').disabled = states.get(form).loading || mode !== 'local';
  configureMap(form);
  if (mode === 'local') syncBranch(form);
}

function configureMap(form) {
  const local = form.elements.mode.value === 'local';
  const kind = form.elements.mapKind.value;
  for (const section of form.querySelectorAll('[data-map]')) {
    const active = local && (kind === section.dataset.map || (kind === 'sparse' && section.dataset.map === 'procedural'));
    section.hidden = !active;
    for (const input of section.querySelectorAll('input')) input.disabled = !active;
  }
  form.querySelector('#generation-hint').hidden = !local || kind !== 'sparse';
}

function setOptions(control, options, value) {
  control.replaceChildren(...options.map(([id, text, disabled]) => {
    const option = new Option(text, id);
    option.disabled = Boolean(disabled);
    return option;
  }));
  control.value = value;
}

function syncBranch(form) {
  const state = states.get(form);
  const { catalog, profile } = state;
  const options = catalog?.branches || fallbackBranches;
  const branch = state.selectedBranch === CUSTOM ? state.enteredBranch.trim() : state.selectedBranch;
  const known = options.find(item => item.name === branch);
  const entries = options.map(item => [item.name, (labels[item.name] ? t(labels[item.name]) : item.name) + (item.passwordRequired ? ` · ${t('Password required')}` : '')]);
  if (profile.id && !entries.some(([name]) => name === profile.branch)) entries.push([profile.branch, `${profile.branch} · Saved branch`]);
  if (state.selectedBranch !== CUSTOM && !entries.some(([name]) => name === state.selectedBranch)) {
    entries.push([state.selectedBranch, `${state.selectedBranch} · Not in current Steam list`]);
  }
  entries.push([CUSTOM, t('Enter a custom or private branch…')]);
  const select = form.elements.branchChoice;
  const signature = JSON.stringify(entries);
  if (select.dataset.options !== signature) {
    setOptions(select, entries, state.selectedBranch);
    select.dataset.options = signature;
  }

  const custom = state.selectedBranch === CUSTOM;
  form.querySelector('#custom-branch').hidden = !custom;
  form.elements.customBranch.disabled = !custom;
  form.elements.customBranch.required = custom;
  const password = branch !== '' && branch !== 'public';
  form.querySelector('#branch-secret').hidden = !password;
  form.elements.branchSecret.disabled = !password;
  const stored = profile.id && profile.mode === 'local' && profile.branch === branch
    && (profile.branchPasswordFor == null || profile.branchPasswordFor === branch);
  form.elements.branchSecret.required = password && Boolean(known?.passwordRequired) && !stored;
  const description = [known?.description, known?.buildId && t('Build {id}', { id: known.buildId }),
    known?.updatedAt && t('Updated {date}', { date: new Date(known.updatedAt * 1000).toLocaleDateString(languageTag()) })].filter(Boolean);
  form.querySelector('#branch-summary').textContent = description.join(' · ') ||
    t(custom ? 'Enter the exact branch name. Private branches may require a Steam beta password.' : 'Steam app 258550 · Rust Dedicated Server');

  const available = known?.frameworks || ['vanilla'];
  const frameworks = catalog?.frameworks || [{ id: 'vanilla', name: 'Vanilla' }];
  const keepSaved = profile.id && profile.branch === branch && profile.framework === state.framework;
  const allowed = id => available.includes(id) || (keepSaved && id === profile.framework);
  const hint = form.querySelector('#framework-summary');
  const reset = !allowed(state.framework);
  if (reset && catalog) state.framework = 'vanilla';
  hint.hidden = !reset || !catalog;
  hint.textContent = reset ? t('RustForge selected Vanilla because the previous framework has no built-in package for this branch.') : '';
  const choices = frameworks.map(item => [item.id,
    allowed(item.id) ? item.name : `${item.name} · ${t('Unavailable for this branch')}`, !allowed(item.id)]);
  if (!catalog && profile.framework !== 'vanilla' && keepSaved) choices.push([profile.framework, profile.framework]);
  const framework = form.elements.framework;
  const frameworkSignature = JSON.stringify(choices);
  if (framework.dataset.options !== frameworkSignature) {
    setOptions(framework, choices, catalog || keepSaved ? state.framework : 'vanilla');
    framework.dataset.options = frameworkSignature;
  } else if (catalog) framework.value = state.framework;
}

export async function refreshBranchList(form, live = false) {
  const state = states.get(form);
  if (!state || state.loading) return;
  const source = form.querySelector('#branch-source');
  const steamcmd = form.elements.steamcmd.value.trim();
  const active = () => form.isConnected && state.modal.open;
  state.loading = true;
  configure(form);
  source.textContent = t(live ? 'Reading Steam branch metadata…' : 'Loading cached branch metadata…');
  try {
    const catalog = await state.invoke('branch_catalog', { steamcmd, refreshFromSteam: live });
    if (!active()) return;
    state.catalog = catalog;
    source.textContent = catalog.warning
      ? `${catalog.warning} ${catalog.source === 'cache' ? t('Showing the cached list.') : catalog.source === 'built-in' ? t('Showing built-in choices.') : ''}`.trim()
      : t(({ steam: 'Updated from Steam', cache: 'Cached Steam branch list', 'built-in': 'Built-in choices. Refresh to see all published branches.' })[catalog.source]);
  } catch (error) {
    if (active()) source.textContent = `${t('Showing built-in choices.')} ${error}`;
  } finally {
    state.loading = false;
    if (active()) configure(form);
  }
}

export function profileSubmission(form, fields) {
  const { profile, selectedBranch, enteredBranch } = states.get(form);
  const { access, branchSecret, branchChoice, customBranch, mapKind, remoteMapUrl, ...values } = fields;
  const clean = { ...profile, ...values, name: fields.name.trim() };
  clean.collectActivity = Boolean(fields.collectActivity);
  clean.recoverAfterCrash = clean.mode === 'local' && Boolean(fields.recoverAfterCrash);
  if (clean.mode === 'local') {
    clean.branch = selectedBranch === CUSTOM ? enteredBranch.trim() : selectedBranch;
    for (const key of ['gamePort', 'queryPort', 'maxPlayers', 'worldSize', 'seed']) clean[key] = Number(clean[key]);
    for (const key of ['root', 'steamcmd', 'rconEndpoint']) clean[key] = clean[key].trim();
    clean.mapUrl = mapKind === 'custom' ? fields.mapUrl.trim() : '';
    clean.mapPreset = mapKind === 'sparse' ? 'sparse' : '';
    clean.bindIp = fields.bindIp.trim() || null;
  }
  if (clean.mode === 'rcon') {
    clean.mapUrl = remoteMapUrl.trim();
    clean.sshHost = (fields.sshHost || '').trim();
    clean.sshService = (fields.sshService || '').trim();
  }
  return { profile: clean, access, branchSecret: branchSecret || '' };
}

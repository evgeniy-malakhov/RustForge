import { t } from '../i18n/messages.js';
import { badge, button, card, empty, esc, field, icon, select, title } from '../ui.js';
import './administration.css';

import { frameworkPanel } from './frameworks.js';
import { pluginCard, pluginControl as control, releaseStatus } from './plugin-cards.js';

const pluginLayoutKey = 'rustforge-plugin-layout';
const releases = new Map();

export function pluginsPage(profile) {
  const heading = title('Plugins', 'Browse compatible plugins, install them and manage the scripts on this server.');
  if (!profile || profile.mode !== 'local') {
    return heading + card('Local plugin management', empty('layers', 'Select a local instance.',
      'RSM Web instances manage plugins through their connected panel.'));
  }
  return heading + frameworkPanel() + `<section class="stack plugin-manager" data-plugin-workspace>
    <div class="plugin-toolbar"><div class="plugin-tabs" aria-label="${esc(t('Plugins'))}">
      ${control('Browse catalog', 'view', 'search', 'browse', 'quiet')}
      ${control('Installed plugins', 'view', 'package', 'installed', 'quiet')}
      ${control('Import plugin', 'view', 'upload', 'import', 'quiet')}
    </div><div class="plugin-layout-switch" aria-label="${esc(t('Plugin layout'))}">
      ${control('Grid view','layout','layout-dashboard','grid','quiet',true)}${control('List view','layout','list','list','quiet',true)}
    </div></div>
    <div data-plugin-status role="status" class="plugin-notice"></div>
    <div data-plugin-access role="status" class="plugin-access" hidden></div>
    <div data-plugin-view="browse">${card('Plugin catalog', `<div class="card-pad stack"><form class="catalog-search" data-catalog-search>
      ${select('provider', 'Source', [['umod', 'uMod'], ['remod', 'ReMod · GitHub']], 'umod')}
      ${field('query', 'Search plugins', '', 'search')}
      <button class="button primary" type="submit">${icon('search')}${esc(t('Search'))}</button></form>
      <div class="plugin-collection" data-catalog-results></div><div class="catalog-nav">${control('Previous page','page','',-1,'quiet')}<span data-catalog-position></span>
      ${control('Next page','page','',1,'quiet')}</div></div>`, '', 'search')}</div>
    <div data-plugin-view="installed" hidden>${card('Installed plugins', '<div class="card-pad plugin-collection" data-installed-plugins></div>',
      control('Refresh','refresh','refresh-cw','','quiet'), 'package')}</div>
    <div data-plugin-view="import" hidden>${card('Import plugin', `<div class="card-pad plugin-import">
      <form class="stack" data-plugin-import="github">${field('link','Public GitHub .cs link','','url','required placeholder="https://github.com/…"')}
        <button class="button primary" type="submit" disabled>${icon('download')}${esc(t('Install from GitHub'))}</button></form>
      <form class="stack" data-plugin-import="file"><label>${esc(t('C# plugin file'))}<input type="file" accept=".cs" name="file" required></label>
        <button class="button primary" type="submit" disabled>${icon('upload')}${esc(t('Install from file'))}</button></form>
    </div>`, '', 'upload')}</div>
  </section>`;
}

export function mountPlugins(host, id, call, confirmAction, signal) {
  if (!host) return;
  const installed = host.querySelector('[data-installed-plugins]');
  const results = host.querySelector('[data-catalog-results]');
  const form = host.querySelector('[data-catalog-search]');
  const position = host.querySelector('[data-catalog-position]');
  const notice = host.querySelector('[data-plugin-status]');
  let page = 1, last = 1, revision = 0, working = false, ready = false, rows = [], checking = false;
  const setNotice = (message, severity = '') => { notice.textContent = message; notice.dataset.severity = severity; };
  const pagination = loading => {
    host.querySelector('[data-value="-1"]').disabled = loading || page <= 1;
    host.querySelector('[data-value="1"]').disabled = loading || page >= last || page >= 250;
  };
  function view(name) {
    for (const section of host.querySelectorAll('[data-plugin-view]')) section.hidden = section.dataset.pluginView !== name;
    for (const tab of host.querySelectorAll('[data-plugin-command="view"]')) tab.setAttribute('aria-pressed', String(tab.dataset.value === name));
    if (name === 'installed') checkReleases();
  }
  function layout(mode) {
    host.dataset.layout = mode;
    for (const item of host.querySelectorAll('[data-plugin-command="layout"]')) item.setAttribute('aria-pressed', String(item.dataset.value === mode));
  }
  function drawInstalled() {
    const focused = installed.contains(document.activeElement) ? { ...document.activeElement.dataset } : null;
    installed.innerHTML = rows.length ? rows.map(plugin => {
      const release = plugin.origin?.provider === 'umod' ? releases.get(plugin.origin.reference)?.plugin : null;
      const action = (label, command, image, style) => control(label, command, image, plugin.name, style, true);
      const actions = (plugin.config ? action('Config','config','file-json') : '') +
        (releaseStatus(plugin, release).update ? action('Update','update','download','primary') : '') +
        (plugin.origin && !release ? action('Reinstall from source','update','download') : '') +
        (plugin.rollback ? action('Roll back','rollback','rotate-cw') : '') +
        (plugin.enabled ? action('Reload','reload','rotate-cw') + action('Disable','disable','square') : action('Enable','enable','play')) +
        action('Remove','remove','trash-2','danger');
      return pluginCard({ current:plugin, release, title:release?.title || plugin.name, publisher:release?.author || plugin.origin?.provider, actions });
    }).join('') : empty('package', 'No plugins installed', ready ? 'Choose a plugin from the catalog to install it.' : 'Install a compatible framework to manage plugins.');
    if (focused) [...installed.querySelectorAll('[data-plugin-command]')]
      .find(item => item.dataset.pluginCommand === focused.pluginCommand && item.dataset.value === focused.value)?.focus({preventScroll:true});
  }
  async function checkReleases(force = false) {
    if (checking || signal.aborted) return;
    const slugs = [...new Set(rows.filter(row => row.origin?.provider === 'umod').map(row => row.origin.reference))]
      .filter(slug => force || Date.now() - (releases.get(slug)?.time ?? 0) > 300_000);
    if (!slugs.length) return;
    checking = true;
    try {
      for (let offset = 0; offset < slugs.length && !signal.aborted; offset += 4) {
        await Promise.all(slugs.slice(offset,offset+4).map(async slug => {
          try { releases.set(slug,{plugin:await call('plugin_release',{slug}),time:Date.now()}); }
          catch { if (!releases.has(slug)) releases.set(slug,{time:Date.now()}); }
        }));
      }
      if (!signal.aborted) drawInstalled();
    } finally { checking = false; }
  }
  async function refreshInstalled() {
    rows = ready ? await call('installed_plugins', { id }) : [];
    if (!signal.aborted) drawInstalled();
  }
  async function search() {
    const request = ++revision;
    pagination(true);
    results.textContent = t('Loading plugins…');
    try {
      const provider = form.elements.provider.value;
      const catalog = await call('plugin_catalog', { provider, query: form.elements.query.value.trim(), page });
      if (signal.aborted || request !== revision) return;
      page = catalog.current_page;
      last = catalog.last_page;
      position.textContent = t('Page {page} of {total}', { page, total: last });
      results.innerHTML = catalog.data.length ? catalog.data.map(plugin => {
        if (provider === 'umod') releases.set(plugin.slug, {plugin,time:Date.now()});
        const current = rows.find(row => (row.origin?.provider === provider && row.origin.reference === plugin.slug) ||
          (!row.origin && plugin.script_name && row.name.toLowerCase() === plugin.script_name.toLowerCase()));
        const available = releaseStatus(current,plugin).update;
        const actions = (ready && (!current || available) ? control(current ? 'Update' : 'Install','install','download',plugin.slug,'primary',true) : '') +
          (ready && current ? control('Remove','remove','trash-2',current.name,'danger',true) : '');
        return pluginCard({ current, release:plugin, title:plugin.title || plugin.slug, publisher:plugin.author, actions });
      }).join('') : empty('search', 'No plugins found', 'Try a different search.');
    } catch (error) {
      if (!signal.aborted && request === revision) results.textContent = t(String(error));
    } finally {
      if (!signal.aborted && request === revision) pagination(false);
    }
  }
  async function operate(button, request) {
    if (working || !ready) return;
    working = true;
    button.disabled = true;
    setNotice(t('Working…'));
    try {
      const change = await request();
      if (signal.aborted) return;
      setNotice([t(change.state), change.detail].filter(Boolean).join(' · '),
        /unconfirmed|failed|requested/.test(change.state) ? 'warning' : '');
      await refreshInstalled();
      if (host.querySelector('[data-plugin-view="browse"]').hidden === false) await search();
      else checkReleases();
    } catch (error) { if (!signal.aborted) setNotice(t(String(error)), 'error'); }
    finally { working = false; button.disabled = false; }
  }
  form.addEventListener('submit', event => { event.preventDefault(); page = 1; search(); }, { signal });
  form.elements.provider.addEventListener('change', () => { page = 1; search(); }, { signal });
  host.addEventListener('submit', event => {
    const input = event.target;
    const kind = input.dataset.pluginImport;
    if (!kind) return;
    event.preventDefault();
    operate(event.submitter || input.querySelector('button'), async () => {
      if (kind === 'github') return call('install_plugin', { id, provider:'github', slug:input.elements.link.value.trim() });
      const file = input.elements.file.files[0];
      if (!file || file.size > 4 * 1024 * 1024) throw 'Plugins are limited to 4 MiB.';
      return call('import_plugin', { id, filename:file.name, content:await file.text() });
    });
  }, { signal });
  host.addEventListener('click', async event => {
    const button = event.target.closest('[data-plugin-command]');
    if (!button) return;
    const { pluginCommand:command, value } = button.dataset;
    try {
      if (command === 'view') return view(value);
      if (command === 'layout') { layout(value); localStorage.setItem(pluginLayoutKey,value); return; }
      if (command === 'page') { page += Number(value); return search(); }
      if (command === 'refresh') { await refreshInstalled(); return checkReleases(true); }
      if (command === 'config') return await call('open_plugin_config', { id, plugin:value });
      if (command === 'install') return operate(button, () => call('install_plugin', { id, slug:value, provider:form.elements.provider.value }));
      if (command === 'update') {
        const origin = rows.find(row => row.name === value)?.origin;
        if (origin) return operate(button, () => call('install_plugin', { id, slug:origin.reference, provider:origin.provider }));
        return;
      }
      const modify = () => operate(button, () => call('manage_plugin', { id, plugin:value, operation:command }));
      if (command === 'remove') return confirmAction('Remove plugin', 'Move the script to the instance trash and keep its configuration.', 'Remove', modify);
      if (command === 'rollback') return confirmAction('Roll back plugin','Restore the previous script and configuration.','Roll back',modify);
      return modify();
    } catch (error) { if (!signal.aborted) setNotice(t(String(error)), 'error'); }
  }, { signal });
  host.addEventListener('error', event => { if (event.target.matches?.('.plugin-tile-art img')) event.target.remove(); }, {capture:true,signal});
  layout(localStorage.getItem(pluginLayoutKey) === 'list' ? 'list' : 'grid');
  view('browse');
  call('framework_status', { id }).then(async status => {
    if (signal.aborted) return;
    ready = ['oxide','carbon'].includes(status.installed) && status.installed === status.selected;
    for (const submit of host.querySelectorAll('[data-plugin-import] button')) submit.disabled = !ready;
    const access = host.querySelector('[data-plugin-access]');
    access.hidden = ready;
    if (!ready) {
      const vanilla = status.installed === 'vanilla' || (status.installed == null && status.selected === 'vanilla');
      const supported = status.available.some(id => id !== 'vanilla');
      access.innerHTML = `<div><strong>${esc(t(vanilla ? 'Vanilla cannot load C# plugins' : 'A mod framework must be installed'))}</strong>
        <p>${esc(t(supported ? 'You can browse the catalog. Install Oxide or Carbon above to enable plugin installation and import.' : 'This Steam branch has no supported mod framework. Choose a compatible branch to install plugins.'))}</p></div>
        ${supported ? button('Choose framework','focus-framework','layers') : button('Choose branch','settings','git-branch')}`;
    }
    await refreshInstalled();
    await search();
  }).catch(error => { if (!signal.aborted) setNotice(t(String(error)), 'error'); });
}
export function configPage(plugin) {
  return title('Plugin configuration', esc(plugin ? `${plugin}.json` : '')) +
    card('Configuration', `<form class="card-pad stack" data-plugin-editor>
      <label>${esc(t('JSON configuration'))}<textarea name="content" class="code-edit plugin-editor" spellcheck="false" disabled></textarea></label>
      <div class="actions"><button type="submit" class="button primary" disabled>${icon('save')}${esc(t('Save and apply'))}</button>
      <button type="button" class="button" data-config-format disabled>${esc(t('Format JSON'))}</button></div>
      <div data-config-status role="status">${esc(t('Loading configuration…'))}</div>
    </form>`, '', 'file-json');
}

export function mountConfig(form, id, plugin, call, signal) {
  if (!form) return;
  const editor = form.elements.content;
  const submit = form.querySelector('[type="submit"]');
  const format = form.querySelector('[data-config-format]');
  const notice = form.querySelector('[data-config-status]');
  let previous;
  call('plugin_config', { id, plugin }).then(text => {
    if (signal.aborted) return;
    previous = text;
    editor.value = text;
    editor.disabled = submit.disabled = format.disabled = false;
    notice.textContent = '';
  }, error => { if (!signal.aborted) notice.textContent = t(String(error)); });
  format.addEventListener('click', () => {
    try { editor.value = JSON.stringify(JSON.parse(editor.value), null, 2) + '\n'; notice.textContent = ''; }
    catch (error) { notice.textContent = error.message; }
  }, { signal });
  form.addEventListener('submit', async event => {
    event.preventDefault();
    if (submit.disabled || previous == null) return;
    const content = editor.value;
    submit.disabled = true;
    try {
      JSON.parse(content);
      const change = await call('apply_plugin_config', { id, plugin, previous, content });
      previous = content;
      notice.textContent = [t(change.state), change.detail].filter(Boolean).join(' · ');
    } catch (error) { notice.textContent = t(String(error)); }
    finally { submit.disabled = false; }
  }, { signal });
}

export function buildCard() {
  return card('Server build', `<div data-build-details class="card-pad">${badge('Checking Steam…', 'amber')}</div>`,
    button('Check for updates', 'check-build', 'refresh-cw', 'quiet'), 'git-branch');
}

export function drawBuild(host, data, date) {
  if (!host) return;
  host.innerHTML = `<div class="build-state">${badge(data.state, data.state === 'Up to date' ? 'green' : 'amber')}
    <dl><div><dt>${esc(t('Installed build'))}</dt><dd>${esc(data.installed ?? '—')}</dd></div>
    <div><dt>${esc(t('Latest Steam build'))}</dt><dd>${esc(data.latest ?? '—')}</dd></div>
    <div><dt>${esc(t('Last checked'))}</dt><dd>${esc(data.checkedAt ? date(data.checkedAt) : '—')}</dd></div></dl></div>
    ${data.warning ? `<p class="muted">${esc(t(data.warning))}</p>` : ''}`;
}

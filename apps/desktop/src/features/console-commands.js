import { t } from '../i18n/messages.js';
import { button, card, empty, esc, icon, title } from '../ui.js';

// The offline index covers common server operations. The live index reflects the active build and framework.
const common = [
  ['find', '<text>', 'Search commands and variables.'],
  ['status', '', 'Show the server and connected players.'],
  ['playerlist', '', 'List connected players in JSON format.'],
  ['serverinfo', '', 'Show server statistics in JSON format.'],
  ['version', '', 'Show the current engine and protocol versions.'],
  ['server.save', '', 'Save the current world.'],
  ['server.writecfg', '', 'Write server settings and roles to disk.'],
  ['server.hostname', '<name>', 'Set the name shown in the server browser.'],
  ['server.description', '<text>', 'Set the description shown to players.'],
  ['server.maxplayers', '<number>', 'Set the connection limit.', ['25', '50', '100', '150']],
  ['say', '<message>', 'Broadcast a message to the server.'],
  ['kick', '<Steam ID> [reason]', 'Disconnect a player.', 'players'],
  ['banid', '<Steam ID> [reason]', 'Ban a Steam account.', 'players'],
  ['unban', '<Steam ID>', 'Remove an account ban.'],
  ['banlistex', '', 'List banned accounts.'],
  ['ownerid', '<Steam ID>', 'Grant owner permissions.', 'players'],
  ['removeowner', '<Steam ID>', 'Revoke owner permissions.', 'players'],
  ['moderatorid', '<Steam ID>', 'Grant moderator permissions.', 'players'],
  ['removemoderator', '<Steam ID>', 'Revoke moderator permissions.', 'players'],
  ['printpos', '<Steam ID>', 'Show a player’s position.', 'players'],
  ['env.time', '<hour>', 'Set the in-game time.', ['0', '6', '12', '18']],
  ['weather.report', '', 'Show the current conditions.'],
  ['weather.load', '<preset>', 'Load a weather preset.'],
  ['world.rendermap', '', 'Render the world map on the server.'],
  ['oxide.plugins', '', 'List loaded Oxide plugins.'],
  ['oxide.reload', '<plugin>', 'Reload a named Oxide plugin.', 'plugins'],
  ['oxide.grant', 'user <Steam ID> <permission>', 'Grant an Oxide permission.', ['user', 'group']],
  ['oxide.revoke', 'user <Steam ID> <permission>', 'Revoke an Oxide permission.', ['user', 'group']],
  ['c.plugins', '', 'List loaded Carbon plugins.'],
  ['c.reload', '<plugin>', 'Reload a named Carbon plugin.', 'plugins'],
  ['quit', '', 'Save and stop the server.'],
].map(([name, usage, description, args]) => ({ name, usage, description, args, curated: true }));

function applicable(framework) {
  return common.filter(entry => (!entry.name.startsWith('oxide.') || framework === 'oxide') &&
    (!entry.name.startsWith('c.') || framework === 'carbon'));
}

function parseCatalog(text) {
  const entries = new Map();
  let commands = false;
  for (const line of text.split(/\r?\n/)) {
    if (line.trim() === 'Commands:') { commands = true; continue; }
    if (line.trim() === 'Variables:') { commands = false; continue; }
    const match = /^\s*["']?([a-z_][a-z0-9_-]*(?:\.[a-z0-9_-]+)+)["']?\s*(.*?)\s*$/i.exec(line);
    if (!match) continue;
    const [, name, rest] = match;
    const signature = commands ? /^\(\s*([^)]*?)\s*\)\s*(.*)$/.exec(rest) : null;
    const details = (signature?.[2] || rest).replace(/^(?:\(Generated\)\s*|=\s*"[^"]*"\s*|[-:>\s]+)+/, '');
    const description = /password|token|secret|api[_.-]?key/i.test(name) ? '' :
      (commands ? details : details.replace(/(?:^|\s)\([^()]*\)$/, '')).trim();
    entries.set(name.toLowerCase(), { name, description, usage: signature?.[1] || '' });
  }
  return [...entries.values()];
}

export async function getCommands(profile, call, cache, force = false) {
  const stored = cache.get(profile.id);
  if (!force && stored && Date.now() - stored.at < 600000) return stored;
  try {
    const listing = await call('console_command', { id: profile.id, command: 'find .' });
    const live = parseCatalog(listing);
    if (!live.length) throw 'The server did not return a command index.';
    const combined = new Map(live.map(entry => [entry.name.toLowerCase(), entry]));
    for (const entry of applicable(profile.framework)) combined.set(entry.name, entry);
    const values = { entries: [...combined.values()].sort((a, b) => a.name.localeCompare(b.name)), count: live.length, at: Date.now() };
    cache.set(profile.id, values);
    return values;
  } catch (error) {
    return stored ? { ...stored, error: String(error) } : { entries: applicable(profile.framework), count: 0, error: String(error) };
  }
}

export function referencePage() {
  return title('Command reference', 'Browse the commands and variables available on the selected server. Insert a command to edit it before sending.') +
    card('Commands', `<div data-command-reference class="card-pad stack">
      <div class="catalog-search"><input type="search" aria-label="${esc(t('Search commands'))}" placeholder="${esc(t('Search commands'))}">
      <button class="button" type="button" data-command-refresh>${icon('refresh-cw')}${esc(t('Load from server'))}</button></div>
      <div data-command-summary role="status"></div><div class="command-reference-list" data-command-results></div>
      <button type="button" class="button quiet" data-command-more hidden>${esc(t('Show more commands'))}</button></div>`, '', 'terminal');
}

export function mountReference(host, profile, call, cache, insert, signal) {
  if (!host || !profile) return;
  const search = host.querySelector('input');
  const refresh = host.querySelector('[data-command-refresh]');
  const summary = host.querySelector('[data-command-summary]');
  const results = host.querySelector('[data-command-results]');
  const more = host.querySelector('[data-command-more]');
  let records = applicable(profile.framework), shown = 60;
  function draw() {
    const filter = search.value.toLowerCase().trim();
    const matches = records.filter(entry => `${entry.name} ${description(entry)}`.toLowerCase().includes(filter));
    results.innerHTML = matches.length ? matches.slice(0, shown).map(entry => `<article class="plugin-row"><div><code>${esc(entry.name)}${entry.usage ? ` ${esc(entry.usage)}` : ''}</code>
      <small>${esc(description(entry))}</small></div><button type="button" class="button quiet" data-insert-command="${esc(entry.name)}">${esc(t('Insert'))}</button></article>`).join('') :
      empty('search', 'No commands found', 'Try a different search.');
    more.hidden = matches.length <= shown;
  }
  async function load(force) {
    refresh.disabled = true;
    summary.textContent = t('Loading commands…');
    const result = await getCommands(profile, call, cache, force);
    if (signal.aborted) return;
    records = result.entries;
    summary.textContent = result.count ? t('{count} entries from the server', { count: result.count }) : t('Built-in command reference');
    if (result.error && force) summary.textContent += ` · ${t(result.error)}`;
    refresh.disabled = false;
    draw();
  }
  search.addEventListener('input', () => { shown = 60; draw(); }, { signal });
  refresh.addEventListener('click', () => load(true), { signal });
  more.addEventListener('click', () => { shown += 60; draw(); }, { signal });
  results.addEventListener('click', event => {
    const name = event.target.closest('[data-insert-command]')?.dataset.insertCommand;
    if (name) insert(name);
  }, { signal });
  draw();
  load(false);
}

const description = entry => (entry.curated ? t(entry.description) : entry.description) || t('No description provided by the server.');

export function mountCompletion(form, profile, call, cache, signal) {
  if (!form || !profile) return;
  const field = form.elements.command;
  const panel = form.querySelector('[data-command-suggestions]');
  let records = cache.get(profile.id)?.entries || applicable(profile.framework);
  let suggestions = [], selected = 0, playerValues = [], pluginValues = [];
  let requestedPlayers = false, requestedPlugins = false;
  const key = value => value.toLowerCase();

  function update() {
    const [command = '', ...args] = field.value.trimStart().split(/\s+/);
    const space = /\s/.test(field.value.trimStart());
    const entry = records.find(row => key(row.name) === key(command));
    if (space && entry?.args === 'players' && !requestedPlayers) {
      requestedPlayers = true;
      call('player_list', { id: profile.id }).then(rows => {
        if (signal.aborted) return;
        playerValues = rows.map(row => ({ value: String(row.SteamID ?? row.SteamId ?? row.steamId ?? row.UserID ?? ''), label: row.DisplayName ?? row.Name ?? '' }))
          .filter(row => /^\d{17}$/.test(row.value));
        if (document.activeElement === field) update();
      }).catch(() => {});
    }
    if (space && entry?.args === 'plugins' && !requestedPlugins) {
      requestedPlugins = true;
      call('installed_plugins', { id: profile.id }).then(rows => {
        if (signal.aborted) return;
        pluginValues = rows.map(row => ({ value: row.name, label: '' }));
        if (document.activeElement === field) update();
      }).catch(() => {});
    }
    if (space) {
      const values = entry?.args === 'players' ? playerValues : entry?.args === 'plugins' ? pluginValues :
        Array.isArray(entry?.args) ? entry.args.map(value => ({ value, label: '' })) : [];
      const prefix = key(args[0] || '');
      suggestions = args.length > 1 ? [] : values.filter(row => key(row.value).startsWith(prefix) || key(row.label).includes(prefix))
        .map(row => ({ value: `${command} ${row.value}`, title: row.value, detail: row.label || entry.usage }));
    } else {
      const query = key(command);
      const priority = row => (key(row.name) === query ? 100 : key(row.name).startsWith(query) ? 10 : 0) + Number(Boolean(row.curated));
      suggestions = command ? records.filter(row => key(row.name).includes(query))
        .sort((a, b) => priority(b) - priority(a))
        .map(row => ({ value: row.name, title: row.name, detail: description(row) })) : [];
    }
    suggestions = suggestions.slice(0, 7);
    selected = Math.min(selected, Math.max(0, suggestions.length - 1));
    paint();
  }
  function paint() {
    panel.hidden = !suggestions.length;
    field.setAttribute('aria-expanded', String(suggestions.length > 0));
    field.removeAttribute('aria-activedescendant');
    if (suggestions.length) field.setAttribute('aria-activedescendant', `command-option-${selected}`);
    panel.innerHTML = suggestions.map((row, index) => `<div role="option" id="command-option-${index}" data-command-option="${index}"
      aria-selected="${index === selected}"><code>${esc(row.title)}</code><small>${esc(row.detail)}</small></div>`).join('');
  }
  function accept(index) {
    const row = suggestions[index];
    if (!row) return;
    field.value = row.value + ' ';
    selected = 0;
    suggestions = [];
    paint();
    field.focus();
  }
  field.addEventListener('input', () => { selected = 0; update(); }, { signal });
  field.addEventListener('keydown', event => {
    if (!suggestions.length) return;
    if (!['Tab', 'Escape', 'ArrowDown', 'ArrowUp'].includes(event.key) || (event.key === 'Tab' && event.shiftKey)) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === 'Tab') return accept(selected);
    if (event.key === 'Escape') suggestions = [];
    else selected = (selected + suggestions.length + (event.key === 'ArrowDown' ? 1 : -1)) % suggestions.length;
    paint();
  }, { signal });
  panel.addEventListener('mousedown', event => {
    const option = event.target.closest('[data-command-option]');
    if (option) { event.preventDefault(); accept(Number(option.dataset.commandOption)); }
  }, { signal });
  field.addEventListener('blur', () => { suggestions = []; paint(); }, { signal });
  form.addEventListener('submit', () => { suggestions = []; paint(); }, { signal });
  field.addEventListener('focus', () => {
    update();
    getCommands(profile, call, cache).then(data => {
      if (signal.aborted) return;
      records = data.entries;
      if (document.activeElement === field) update();
    });
  }, { signal, once: true });
}

export function referenceButton() {
  return button('Command reference', 'navigate', 'list', '', 'data-page="commands"');
}

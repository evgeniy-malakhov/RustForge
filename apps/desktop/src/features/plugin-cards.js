import { t } from '../i18n/messages.js';
import { badge, esc, icon } from '../ui.js';

export function pluginControl(label, command, image, value = '', style = '', compact = false) {
  const text = esc(t(label));
  return `<button type="button" class="button ${style}${compact ? ' plugin-action' : ''}" data-plugin-command="${command}" data-value="${esc(value)}"
    ${compact ? `aria-label="${text}" title="${text}"` : ''}>${image ? icon(image) : ''}${compact ? '' : text}</button>`;
}

function compareVersions(installed, published) {
  const parse = value => /^v?(\d+(?:\.\d+)*)(?:-([\w.-]+))?(?:\+[\w.-]+)?$/i.exec(value?.trim());
  const a = parse(installed), b = parse(published);
  if (!a || !b) return null;
  const left = a[1].split('.').map(Number), right = b[1].split('.').map(Number);
  for (let index = 0; index < Math.max(left.length, right.length); index++) {
    const difference = (left[index] ?? 0) - (right[index] ?? 0);
    if (difference) return Math.sign(difference);
  }
  if (a[2] === b[2]) return 0;
  if (!a[2] || !b[2]) return a[2] ? -1 : 1;
  const first = a[2].split('.'), second = b[2].split('.');
  for (let index = 0; index < Math.max(first.length, second.length); index++) {
    const x = first[index], y = second[index];
    if (x === y) continue;
    if (x == null || y == null) return x == null ? -1 : 1;
    const numeric = /^\d+$/;
    if (numeric.test(x) && numeric.test(y)) return Math.sign(Number(x) - Number(y));
    if (numeric.test(x) !== numeric.test(y)) return numeric.test(x) ? -1 : 1;
    return x < y ? -1 : 1;
  }
  return 0;
}

export function releaseStatus(current, release) {
  const latest = release?.latest_release_version;
  if (!current) return { latest, state: '', tone: '' };
  if (!latest || !current.version) return { latest, state: 'Version unavailable', tone: '' };
  const order = current.version === latest ? 0 : compareVersions(current.version, latest);
  if (order === -1) return { latest, state: 'Update available', tone: 'amber', update: true };
  if (order === 1) return { latest, state: 'Installed version is newer', tone: 'amber' };
  if (order === 0) return { latest, state: 'Up to date', tone: 'green' };
  return { latest, state: 'Versions differ', tone: 'amber' };
}

export function pluginCard({ current, release, title, publisher, actions }) {
  const { latest, state, tone, update } = releaseStatus(current, release);
  const versions = [current?.version && [t('Installed'), current.version], latest && [t('Catalog version'), latest]].filter(Boolean);
  return `<article class="plugin-tile${update ? ' plugin-update' : ''}">
    <div class="plugin-tile-art" aria-hidden="true">${icon('package')}${release?.icon_url ?
      `<img src="${esc(release.icon_url)}" alt="" loading="lazy" decoding="async" referrerpolicy="no-referrer">` : ''}</div>
    <div class="plugin-tile-body"><h3>${esc(title)}</h3>${publisher ? `<small>${esc(publisher)}</small>` : ''}
      ${release?.description ? `<p>${esc(release.description)}</p>` : ''}
      ${versions.length ? `<dl>${versions.map(([label,value])=>`<div><dt>${esc(label)}</dt><dd>${esc(value)}</dd></div>`).join('')}</dl>` : ''}</div>
    <div class="plugin-tile-footer"><div class="plugin-tile-state">${state && badge(state,tone)}
      ${current && !current.enabled ? badge('Disabled','neutral') : ''}
      ${current?.activation ? badge(current.activation,current.activation==='Plugin applied'?'green':'amber') : ''}</div>
      ${current?.loaded != null ? badge(current.loaded?'Loaded on server':'Not loaded on server',current.loaded?'green':'amber') : ''}
      <div class="actions plugin-tile-actions">${actions}</div></div></article>`;
}

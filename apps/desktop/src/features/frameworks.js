import { t } from '../i18n/messages.js';
import { badge, button, card, esc, icon } from '../ui.js';
import './administration.css';

const frameworks = [
  ['vanilla', 'Vanilla', 'Official Rust server files without a C# plugin loader.', 'box'],
  ['oxide', 'uMod / Oxide', 'C# plugins and permissions.', 'layers'],
  ['carbon', 'Carbon', 'Oxide-compatible plugin runtime.', 'flame'],
];
export function frameworkPanel() {
  return card('Mod framework', '<div class="card-pad stack" data-framework-panel tabindex="-1"></div>', '', 'layers');
}

export function mountFramework(host, profile, call, signal) {
  if (!host || !profile) return;
  call('framework_status', { id: profile.id }).then(status => {
    if (signal.aborted) return;
    host.innerHTML = `<div class="frameworks">${frameworks.map(([id, label, description, image]) => {
      const available = status.available.includes(id);
      const installed = status.installed === id;
      return `<article class="${installed ? 'active' : ''}">
        <div class="framework-title">${icon(image)}<strong>${esc(t(label))}</strong>${installed ? badge('Installed', 'green') : ''}</div>
        <span>${esc(t(description))}</span>
        ${available ? button(installed ? 'Repair framework' : id === 'vanilla' ? 'Switch to Vanilla' : 'Download and install',
          'install-framework', 'download', installed ? '' : 'primary',
          `data-framework="${id}" ${status.running || status.busy || (!status.ready && id === 'vanilla') ? 'disabled' : ''}`) : badge('Unavailable for this branch', 'amber')}
      </article>`;
    }).join('')}</div>
    ${status.running ? `<p class="muted">${esc(t('Stop the server to change its framework.'))}</p>` : ''}
    ${status.available.length === 1 ? `<div class="plugin-access"><p>${esc(t('This Steam branch has no supported mod framework. Choose a compatible branch to install plugins.'))}</p>${button('Choose branch','settings','git-branch')}</div>` : ''}
    ${status.busy ? `<p class="muted">${esc(t('Installation started.'))}</p>` : ''}
    <div class="actions">${status.running ? button('Stop', 'server', 'square', '', 'data-op="stop"') :
      status.ready && !status.busy ? button('Start server', 'server', 'play', '', 'data-op="start"') : ''}
      ${status.busy ? button('Cancel download', 'server', 'x', '', 'data-op="cancel"') : ''}
      ${button('Open output', 'navigate', 'terminal', 'quiet', 'data-page="console"')}</div>`;
  }).catch(error => { if (!signal.aborted) host.textContent = t(String(error)); });
}


import { t } from '../i18n/messages.js';
import { button, empty, esc, icon, time } from '../ui.js';

export function drawGameActivity(host, rows) {
  const version = rows.map(row => row.id).join(',');
  if (host.dataset.version === version) return;
  host.dataset.version = version;
  host.innerHTML = rows.length ? rows.map(row => {
    const player = row.opponentName || row.other;
    const cause = row.npc || (row.cause ? t(row.cause) : t('Unknown cause'));
    const kill = row.steam && row.steam !== row.other;
    const message = kill ? t('{attacker} killed {player}', { attacker: row.name || row.steam, player }) :
      t('{player} died · {cause}', { player, cause });
    const details = [row.weapon, row.distance > 0 ? `${Math.round(row.distance)} m` : '', row.headshot ? t('Headshot') : ''].filter(Boolean);
    return `<div class="activity-death">${icon(kill ? 'zap' : 'activity')}<div><strong>${esc(message)}</strong>${details.length ? `<small>${esc(details.join(' · '))}</small>` : ''}</div><time>${time(row.at)}</time></div>`;
  }).join('') : empty('activity', 'No gameplay events yet', 'Kills and deaths appear when RustForgePlayers is collecting telemetry.',
    button('Manage telemetry', 'player-telemetry', 'layers', 'quiet'));
}

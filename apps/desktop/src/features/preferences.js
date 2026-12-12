import { t, setLanguage } from '../i18n/messages.js';
import { card, title, select, esc, button } from '../ui.js';

export const preferenceKey = 'rustforge-preferences';
const defaultPreferences = { language: 'en', theme: 'dark', accent: 'ember', compact: false };
const systemDark = matchMedia('(prefers-color-scheme: dark)');

export function preferences() {
  try {
    return { ...defaultPreferences, theme: localStorage.getItem('rustforge-theme') || 'dark',
      ...JSON.parse(localStorage.getItem(preferenceKey) || '{}') };
  } catch { return { ...defaultPreferences }; }
}

export function applyPreferences(values) {
  setLanguage(values.language);
  document.documentElement.dataset.theme = values.theme === 'system' ? (systemDark.matches ? 'dark' : 'light') : values.theme;
  document.documentElement.dataset.accent = values.accent;
}

systemDark.addEventListener('change', () => applyPreferences(preferences()));

export function savePreferences(values) {
  localStorage.setItem(preferenceKey, JSON.stringify(values));
  applyPreferences(values);
}

export function preferencesPage(settings) {
  const accents = [['ember', 'Ember'], ['mint', 'Mint'], ['azure', 'Azure'], ['orchid', 'Orchid']];
  return title('App settings', 'Appearance and language on this computer.') +
    card('Appearance', `<div class="card-pad stack"><div class="preference-fields">
      ${select('app-theme', 'Theme', [['dark', 'Dark'], ['light', 'Light'], ['system', 'Follow system']], settings.theme)}
      ${select('app-language', 'Language', [['en', 'English'], ['ru', 'Русский']], settings.language)}
    </div><div><h3 class="sub-heading">${esc(t('Accent color'))}</h3><div class="swatches">
      ${accents.map(([value, label]) => button(label, 'accent', '', settings.accent === value ? 'swatch active' : 'swatch',
          `data-value="${value}" aria-pressed="${settings.accent === value}"`)).join('')}
    </div></div></div>`, '', 'settings');
}

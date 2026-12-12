import en from './locales/en.json';
import ru from './locales/ru.json';

const dictionaries = { en, ru };
let language = 'en';

export function setLanguage(value) {
  language = Object.hasOwn(dictionaries, value) ? value : 'en';
  document.documentElement.lang = language;
}

export function t(key, values = {}) {
  if (key == null) return '';
  const message = dictionaries[language][key] ?? en[key] ?? String(key);
  return message.replace(/\{([a-z]+)\}/gi, (whole, name) => values[name] ?? whole);
}

export function languageTag() {
  return language === 'ru' ? 'ru-RU' : 'en-GB';
}

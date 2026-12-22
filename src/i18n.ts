(function (root) {
  const catalogs = new Map<string, any>([['en', { name: 'English', messages: {} }]]);
  let language = 'en';

  // `messages` is an object, or a function that returns it: generated
  // locales pass a function, so only the language in use builds its table
  // (faster start, GarlicTransfer Enhanced).
  function register(locale, name, messages) {
    let table = typeof messages === 'function' ? null : messages;
    const pending = [];
    catalogs.set(locale, {
      name,
      get messages() {
        if (!table) {
          table = messages();
          for (const extra of pending.splice(0)) Object.assign(table, extra);
        }
        return table;
      },
      extend(extra) {
        if (table) Object.assign(table, extra);
        else pending.push(extra);
      },
    });
  }

  // Add messages to a registered language (used by locale add-ons).
  function extend(locale, messages) {
    const catalog: any = catalogs.get(locale);
    if (!catalog) return false;
    catalog.extend(messages);
    return true;
  }

  function preference(value) {
    return catalogs.has(value) ? value : 'auto';
  }

  // System language tags that name a catalog under another code.
  const ALIASES = {
    no: 'nb', nn: 'nb', 'nb-no': 'nb', in: 'id',
    'zh-hant': 'zh-TW', 'zh-hk': 'zh-TW', 'zh-mo': 'zh-TW', 'zh-hans': 'zh-CN', 'zh-sg': 'zh-CN',
  };

  function resolve(value, systemLanguages = []) {
    const selected = preference(value);
    if (selected !== 'auto') return selected;
    const supported = [...catalogs.keys()];
    for (const candidate of systemLanguages) {
      let locale = candidate.toLowerCase().replace(/_/g, '-');
      const alias = ALIASES[locale] || ALIASES[locale.split('-').slice(0, 2).join('-')] || ALIASES[locale.split('-')[0]];
      if (alias && catalogs.has(alias)) locale = alias.toLowerCase();
      const exact = supported.find(key => key.toLowerCase() === locale);
      if (exact) return exact;
      const base = locale.split('-')[0];
      const match = supported.find(key => key.toLowerCase() === base)
        || supported.find(key => key.toLowerCase().split('-')[0] === base);
      if (match) return match;
    }
    return 'en';
  }

  function setLanguage(locale) {
    language = catalogs.has(locale) ? locale : 'en';
  }

  // Accept plain English text or a tagged template. Values remain separate
  // from the catalog key so names, paths, IDs and raw errors are preserved.
  function t(source, ...values) {
    const template = typeof source !== 'string';
    const key = template
      ? source.map((part, index) => index ? `{${index - 1}}${part}` : part).join('')
      : source;
    const messages = catalogs.get(language).messages;
    const translated = Object.hasOwn(messages, key) ? messages[key] : key;
    return template ? translated.replace(/\{(\d+)\}/g, (match, index) => (
      index < values.length ? String(values[index]) : match
    )) : translated;
  }

  function localizeDocument(document) {
    document.documentElement.lang = language;
    const select = document.getElementById('uiLanguage');
    // English first, then the other languages by their own name.
    const entries = [...catalogs].sort(([a, x], [b, y]) => {
      if (a === 'en' || b === 'en') return a === 'en' ? -1 : 1;
      return x.name.localeCompare(y.name, 'en');
    });
    for (const [locale, { name }] of entries) {
      select.add(new document.defaultView.Option(name, locale));
    }
    if (language === 'en') return;
    // Translate only text and accessibility copy in the initial HTML, before
    // any controls are populated with user data. Keep nested markup intact.
    const walker = document.createTreeWalker(document.body, document.defaultView.NodeFilter.SHOW_TEXT);
    while (walker.nextNode()) {
      const node = walker.currentNode;
      if (node.parentElement.closest('script, style, textarea, [data-i18n-skip]')) continue;
      const source = node.nodeValue.trim();
      if (source) node.nodeValue = node.nodeValue.replace(source, () => t(source));
    }
    const attrs = ['placeholder', 'title', 'aria-label', 'alt'];
    for (const element of document.querySelectorAll(attrs.map(attr => `[${attr}]`).join(','))) {
      if (element.closest('[data-i18n-skip]')) continue;
      for (const attr of attrs) {
        if (element.hasAttribute(attr)) element.setAttribute(attr, t(element.getAttribute(attr)));
      }
    }
  }

  const api = { register, extend, preference, resolve, setLanguage, t, localizeDocument };
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicI18n = api;
})(globalThis);

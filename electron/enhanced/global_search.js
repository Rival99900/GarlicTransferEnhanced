// Search everywhere (Ctrl+K). Added by GarlicTransfer Enhanced 0.5.0.
//
// One box over the Library, the PS5 list, the History, the Settings and the
// Help. It reads what the pages already show, so it never goes stale; picking
// a result opens its page and brings the item into view.
(function (root, factory) {
  const api = factory(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicGlobalSearch = api;
})(typeof window !== 'undefined' ? window : globalThis, function (root) {
  'use strict';

  const LIMIT = 12;
  // Plain strings and templates, translated through the interface catalogs.
  const t = (source, ...values) => {
    if (root.GarlicI18n?.t) return root.GarlicI18n.t(source, ...values);
    return typeof source === 'string' ? source
      : source.reduce((text, part, index) => text + part + (index < values.length ? values[index] : ''), '');
  };
  const clean = text => String(text || '').replace(/\s+/g, ' ').trim();
  // The words of an element, with a space between its parts.
  function words(element) {
    const parts = [];
    const walker = element.ownerDocument.createTreeWalker(element, 4);
    for (let node = walker.nextNode(); node; node = walker.nextNode()) parts.push(node.nodeValue);
    return clean(parts.join(' '));
  }

  function openPage(page) {
    document.querySelector(`.nav-item[data-page="${page}"]`)?.click();
  }

  function reveal(element) {
    for (let parent = element.parentElement; parent; parent = parent.parentElement) {
      if (parent.tagName === 'DETAILS') parent.open = true;
    }
    element.scrollIntoView?.({ block: 'center' });
    const control = element.matches?.('input, select, textarea, button') ? element
      : element.querySelector?.('input, select, textarea, button');
    control?.focus?.({ preventScroll: true });
  }

  // Function = Sources
  // Every place the search reads, as { group, label, open }.
  function items(doc = document) {
    const list = [];
    for (const option of doc.querySelectorAll('#consoleSelect option')) {
      if (!option.value) continue;
      list.push({ group: t('PS5'), label: clean(option.textContent), open: () => openPage('console') });
    }
    for (const row of doc.querySelectorAll('#historyList > li')) {
      list.push({ group: t('History'), label: words(row).slice(0, 140), open: () => { openPage('history'); reveal(row); } });
    }
    for (const node of doc.querySelectorAll('#settingsPage h3, #settingsPage label')) {
      const label = clean(node.childNodes[0]?.textContent || node.textContent);
      if (label) list.push({ group: t('Settings'), label, open: () => { openPage('settings'); reveal(node); } });
    }
    for (const summary of doc.querySelectorAll('#helpPage summary')) {
      list.push({ group: t('Help'), label: clean(summary.textContent), open: () => { openPage('help'); reveal(summary); } });
    }
    return list;
  }

  // Function = Search
  // Results whose label holds every word of the query; the Library search
  // comes first, since saves live in its own list.
  function search(query, doc = document) {
    const words = clean(query).toLowerCase().split(' ').filter(Boolean);
    if (!words.length) return [];
    const results = [{
      group: t('Library'), label: t`Search the Library for “${clean(query)}”`,
      open: () => {
        openPage('library');
        const box = doc.getElementById('mySavesSearch');
        if (box) {
          box.value = clean(query);
          box.dispatchEvent(new Event('input', { bubbles: true }));
          box.focus();
        }
      },
    }];
    const seen = new Set();
    for (const item of items(doc)) {
      const text = item.label.toLowerCase();
      const key = `${item.group}|${text}`;
      if (seen.has(key) || !words.every(word => text.includes(word))) continue;
      seen.add(key);
      results.push(item);
      if (results.length > LIMIT) break;
    }
    return results;
  }

  // Function = Wire
  function wire(doc = document) {
    const dialog = doc.getElementById('globalSearchDialog');
    const input = doc.getElementById('globalSearchInput');
    const list = doc.getElementById('globalSearchResults');
    if (!dialog || !input || !list || dialog.dataset.wired) return false;
    dialog.dataset.wired = '1';
    let results = [];
    let active = 0;
    const paint = () => {
      list.replaceChildren(...results.map((result, index) => {
        const item = doc.createElement('li');
        item.setAttribute('role', 'option');
        item.id = `globalSearchResult${index}`;
        item.setAttribute('aria-selected', String(index === active));
        const group = doc.createElement('span');
        group.className = 'global-search-group';
        group.textContent = result.group;
        item.append(group, doc.createTextNode(` ${result.label}`));
        item.addEventListener('mousedown', event => { event.preventDefault(); choose(index); });
        return item;
      }));
      if (results.length) input.setAttribute('aria-activedescendant', `globalSearchResult${active}`);
      else input.removeAttribute('aria-activedescendant');
    };
    const choose = index => {
      const result = results[index];
      dialog.close();
      result?.open();
    };
    input.addEventListener('input', () => {
      results = search(input.value, doc);
      active = 0;
      paint();
    });
    input.addEventListener('keydown', event => {
      if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
        event.preventDefault();
        if (!results.length) return;
        active = (active + (event.key === 'ArrowDown' ? 1 : results.length - 1)) % results.length;
        paint();
        list.children[active]?.scrollIntoView?.({ block: 'nearest' });
      } else if (event.key === 'Enter') {
        event.preventDefault();
        choose(active);
      } else if (event.key === 'Escape') {
        // A search box would only clear its text on the first Esc.
        event.preventDefault();
        dialog.close();
      }
    });
    doc.addEventListener('keydown', event => {
      const command = event.ctrlKey || event.metaKey;
      if (!command || event.altKey || event.shiftKey || event.key.toLowerCase() !== 'k') return;
      if (doc.querySelector('dialog[open]') && !dialog.open) return;
      event.preventDefault();
      if (dialog.open) { dialog.close(); return; }
      input.value = '';
      results = [];
      paint();
      dialog.showModal();
      input.focus();
    });
    doc.getElementById('globalSearchBtn')?.addEventListener('click', () => {
      input.value = '';
      results = [];
      paint();
      dialog.showModal();
      input.focus();
    });
    return true;
  }

  return { search, items, wire };
});

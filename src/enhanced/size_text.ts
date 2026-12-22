// File sizes in the interface language ("1,5 Mo" in French, "1.5 MB" in
// English). Added by GarlicTransfer Enhanced.
(function expose(root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicSize = api;
})(typeof window === 'object' ? window : globalThis, function build(root) {
  const UNITS = ['byte', 'kilobyte', 'megabyte', 'gigabyte'];
  const FALLBACK = ['B', 'KB', 'MB', 'GB'];

  // Function = Language
  function language() {
    return root.document?.documentElement?.lang || 'en';
  }

  // Function = Format
  // bytes: a number of bytes (1024 per step). perSecond: a transfer rate.
  function format(bytes, { perSecond = false, lang = language() }: any = {}) {
    let value = Math.max(0, Number(bytes) || 0);
    let step = 0;
    while (value >= 1024 && step < UNITS.length - 1) {
      value /= 1024;
      step++;
    }
    const digits = step ? 1 : 0;
    try {
      if (!step && !perSecond && /^en\b/i.test(lang)) return `${value} B`;
      return new Intl.NumberFormat(lang, {
        style: 'unit',
        unit: perSecond ? `${UNITS[step]}-per-second` : UNITS[step],
        unitDisplay: 'short',
        minimumFractionDigits: digits,
        maximumFractionDigits: digits,
      }).format(value);
    } catch {
      return `${value.toFixed(digits)} ${FALLBACK[step]}${perSecond ? '/s' : ''}`;
    }
  }

  return { format };
});

# Interface translations

English is the fallback and is written in the HTML and renderer source. Every
other language has its own file in this folder. GarlicTransfer Enhanced ships
25 languages:

| Code | Language | Code | Language | Code | Language |
| --- | --- | --- | --- | --- | --- |
| `en` | English (built in) | `it` | Italiano | `ro` | Română |
| `cs` | Čeština | `ja` | 日本語 | `ru` | Русский |
| `da` | Dansk | `ko` | 한국어 | `sv` | Svenska |
| `de` | Deutsch | `nb` | Norsk bokmål | `tr` | Türkçe |
| `el` | Ελληνικά | `nl` | Nederlands | `uk` | Українська |
| `es` | Español | `pl` | Polski | `zh-CN` | 简体中文 |
| `fi` | Suomi | `pt-BR` | Português (Brasil) | `zh-TW` | 繁體中文（台灣） |
| `fr` | Français | `pt-PT` | Português (Portugal) | | |
| `hu` | Magyar | `id` | Bahasa Indonesia | | |

`zh-CN.js` comes from upstream GarlicTransfer. The texts added by this fork are
kept in `zh-CN.enhanced.js` so upstream updates merge cleanly.

## Files

- `source.json`: every English text the interface shows. It is generated; do
  not edit it by hand.
- `<code>.js`: one language. Generated from a numbered text file (see below).
- `all.cjs`: loads every language in the main process. `../index.html` loads
  the same files with `<script>` tags.

## Update the texts after a code change

1. `node scripts/i18n-keys.cjs --write` rebuilds `source.json` from the HTML,
   the renderer code, the support links and the backend texts
   (`../backend_text.js`: status lines and errors that reach the interface
   through a variable).
2. `node scripts/i18n-build.cjs --missing <code>` lists what a language lacks.
3. `node scripts/i18n-build.cjs --merge <code> <file.json>` adds
   `{"English text": "translation"}` pairs to `<code>.js` and keeps its other
   translations. Simplified Chinese additions go to `zh-CN.enhanced.js`.
4. `npm test` fails while any language misses a text or a placeholder
   (`tests/node/locales.test.cjs`).

## Add or rebuild a language

1. Write a text file with one line per entry of `source.json`, in the same
   order: `number<TAB>translation`. Numbers start at 1. Use `=` to keep the
   English text (brand names, IDs, URLs) and `\n` for a line break.
2. `node scripts/i18n-build.cjs <code> "<native name>" <file.txt>` checks the
   numbers and placeholders and writes `<code>.js`.
3. Add the file to `../index.html` (after `zh-CN.enhanced.js`) and to
   `all.cjs`, then run `npm test` and check the language in the app.

## Writing rules

- For static copy, the keys are the trimmed English text nodes and
  `placeholder`, `title`, `aria-label` and `alt` values from the initial HTML.
  Keep each sentence in one text node: inline markup such as `<strong>` splits
  it into fragments that cannot be translated well.
- For dynamic copy, use `uiText('English source')` or a tagged template such
  as `` uiText`Could not open ${filename}: ${error.message}` ``. The latter
  looks up `Could not open {0}: {1}`, then inserts the original values.
  Placeholders may be reordered. Write singular and plural forms as two
  separate texts.
- Keep protocol strings, paths, names and raw diagnostic output out of
  interface copy.
- Use the PS5 menu names of each language for the console steps
  (for example “Data Transfer”).

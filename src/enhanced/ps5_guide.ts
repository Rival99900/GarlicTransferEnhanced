// What to do on the PS5, shown with moving pictures instead of a sentence.
//
// Every element with data-ps5-guide="download", "upload" or "pair" becomes a
// small film: one picture per step (enhanced/guides/*.webp, drawn by
// tools/guide-pictures), the words of the PS5 menus written over it in the
// language of the app, and the steps under it. A step can be clicked.
(function (root) {
  const document = root.document;
  if (!document) return;
  const uiText = (source, ...values) => (root.GarlicI18n ? root.GarlicI18n.t(source, ...values) : source);
  const SVG = 'http://www.w3.org/2000/svg';

  // Seconds of each picture: a step stays for one turn of its picture.
  const SECONDS = { home: 3.6, press: 3.2, release: 3.6, path: 6, choose: 3.6, start: 4.4, wait: 5, expected: 4.2 };

  /** The names of the menus, as the PS5 writes them in this language. */
  const menus = () => String(uiText('Settings → System → System Software → Data Transfer')).split('→').map(name => name.trim());
  const path = () => ({ picture: 'path', text: uiText('On the PS5, open “Settings → System → System Software → Data Transfer”.'),
    words: menus().map((text, line) => ({ text, x: 162, y: 74.2 + line * 60.3, size: 21, room: 300 })) });
  const choose = (text, name) => ({ picture: 'choose', text, words: [{ text: name, x: 178, y: 174, size: 22, room: 285 }] });

  const GUIDES = {
    download: () => [
      { picture: 'home', text: uiText('Go to the home screen of your PS5.') },
      { picture: 'press', text: uiText('Press the power button of the PS5 until it beeps.') },
      { picture: 'release', text: uiText('Let go. The app does the rest.') },
    ],
    upload: () => [
      path(),
      choose(uiText('Press “Continue”, then choose “GarlicTransfer”.'), 'GarlicTransfer'),
      { picture: 'start', text: `${uiText('Leave “Copy Console Settings” unticked on the PS5: tick only the saves.')} ${uiText('Select “Start transfer”.')}`, words: [{ text: uiText('Start transfer'), x: 420, y: 197, size: 21, room: 236, middle: true, dark: true }] },
      { picture: 'wait', text: uiText('Leave both on until the PS5 says that the transfer is complete.') },
    ],
    pair: () => [
      path(),
      choose(uiText('Select “GarlicTransfer Pairing” when it appears.'), 'GarlicTransfer Pairing'),
      { picture: 'expected', text: uiText('"Can\'t transfer data" is expected. Wait here while pairing completes.'), words: [{ text: uiText("Can't transfer data"), x: 248, y: 172, size: 21, room: 270, middle: true }] },
    ],
  };

  const make = (tag, name, parent) => {
    const element = document.createElement(tag);
    element.className = name;
    parent.append(element);
    return element;
  };

  /** Words over the picture, made smaller when they are too long for their place. */
  function write(layer, words = []) {
    layer.replaceChildren(...words.map(word => {
      const line = document.createElementNS(SVG, 'text');
      const wide = [...word.text].reduce((sum, letter) => sum + (letter.codePointAt(0) > 0x2e80 ? 1 : 0.56), 0);
      line.setAttribute('x', word.x);
      line.setAttribute('y', word.y);
      line.setAttribute('font-size', Math.min(word.size, word.room / wide).toFixed(1));
      line.setAttribute('fill', word.dark ? '#122c57' : '#fff');
      if (word.middle) line.setAttribute('text-anchor', 'middle');
      line.textContent = word.text;
      return line;
    }));
  }

  function build(box) {
    const steps = GUIDES[box.dataset.ps5Guide]?.();
    if (!steps) return null;
    box.classList.add('ps5-guide');
    box.replaceChildren();
    const stage = make('div', 'ps5-guide-stage', box);
    stage.setAttribute('aria-hidden', 'true');
    const picture = make('picture', 'ps5-guide-picture', stage);
    const still = document.createElement('source');
    still.media = '(prefers-reduced-motion: reduce)';
    const image = document.createElement('img');
    image.alt = '';
    picture.append(still, image);
    const layer = document.createElementNS(SVG, 'svg');
    layer.setAttribute('viewBox', '0 0 640 360');
    stage.append(layer);
    const list = make('ol', 'ps5-guide-steps', box);
    const buttons = steps.map((step, index) => {
      const button = make('button', 'ps5-guide-step', make('li', '', list));
      button.type = 'button';
      button.style.setProperty('--ps5-guide-time', `${SECONDS[step.picture]}s`);
      make('span', 'ps5-guide-number', button).textContent = String(index + 1);
      make('span', 'ps5-guide-text', button).textContent = step.text;
      button.addEventListener('click', () => { held = true; show(index); });
      return button;
    });

    let timer = null;
    let held = false;
    let playing = false;
    function show(index) {
      clearTimeout(timer);
      const step = steps[index];
      still.srcset = `enhanced/guides/${step.picture}-still.webp`;
      image.src = `enhanced/guides/${step.picture}.webp`;
      write(layer, step.words);
      buttons.forEach((button, line) => {
        if (line === index) button.setAttribute('aria-current', 'step'); else button.removeAttribute('aria-current');
      });
      box.dataset.held = String(held);
      if (playing && !held) timer = setTimeout(() => show((index + 1) % steps.length), SECONDS[step.picture] * 1000);
    }
    return {
      play() { if (playing) return; playing = true; held = false; show(0); },
      // Nothing moves while nobody looks.
      stop() { playing = false; clearTimeout(timer); image.removeAttribute('src'); still.removeAttribute('srcset'); },
    };
  }

  function start() {
    const films = new Map();
    for (const box of document.querySelectorAll<HTMLElement>('[data-ps5-guide]')) {
      const film = build(box);
      if (film) films.set(box, film);
    }
    if (typeof root.IntersectionObserver !== 'function') return;
    const watcher = new root.IntersectionObserver(entries => {
      for (const entry of entries) {
        const film = films.get(entry.target);
        if (entry.isIntersecting) film.play(); else film.stop();
      }
    });
    for (const box of films.keys()) watcher.observe(box);
  }
  start();
})(window);

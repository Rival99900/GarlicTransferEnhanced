// GarlicTransfer Enhanced 0.7.4: the Map page of the GTA trilogy.
//
// What the save says nobody picked up yet, on a plan of the city. The plan is ours:
// the parts of the city and the parked cars the save keeps, and no picture of the game.
//
// It changes the `found` of the form: { [number of the pickup]: true }.
(function expose(root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorMap = api;
})(typeof window !== 'undefined' ? window : null, function (root) {
  const items = root?.GarlicSaveEditorItems || require('./save_editor_items.js');
  const icons = root?.GarlicSaveEditorIcons || require('./save_editor_icons.js');
  const { el, button, matching } = items;
  const SVG = 'http://www.w3.org/2000/svg';
  const EDGE = 120;
  const CLOSEST = 420;
  const STEP = 1.5;
  const DRAG = 4;
  const FLATTEST = 0.62;

  // Function = Collect Map
  function collectMap(character, form) {
    return (character.map?.marks || []).filter(mark => form.found?.[mark.id]).map(mark => mark.id);
  }

  // Function = List Map
  function listMap(character, form) {
    return (character.map?.marks || []).filter(mark => form.found?.[mark.id])
      .map(mark => ({ text: `${mark.name} in ${mark.zone}: found`, icon: 'map', undo: now => { delete now.found[mark.id]; } }));
  }

  // Function = Whole City
  // The frame around every part of the city and everything left in it. North is up, so y goes the other way.
  function wholeCity(map) {
    const xs = [...map.zones.flatMap(zone => [zone.box[0], zone.box[2]]), ...map.marks.map(mark => mark.x)];
    const ys = [...map.zones.flatMap(zone => [zone.box[1], zone.box[3]]), ...map.marks.map(mark => mark.y)];
    const [left, right, low, high] = [Math.min(...xs) - EDGE, Math.max(...xs) + EDGE, Math.min(...ys) - EDGE, Math.max(...ys) + EDGE];
    const size = Math.max(right - left, high - low);
    const ratio = Math.max(FLATTEST, Math.min(1, (high - low) / size));
    return { x: (left + right - size) / 2, y: -(low + high + size * ratio) / 2, size, ratio };
  }

  // Function = Zoomed
  // The same view closer (or further), around one of its points.
  function zoomed(view, whole, by, x = view.x + view.size / 2, y = view.y + view.size * view.ratio / 2) {
    const size = Math.min(whole.size, Math.max(CLOSEST, view.size / by));
    const part = size / view.size;
    return kept({ x: x - (x - view.x) * part, y: y - (y - view.y) * part, size, ratio: view.ratio }, whole);
  }

  // Function = Kept
  function kept(view, whole) {
    const inside = (value, from, room) => Math.min(Math.max(value, from), from + room);
    const room = whole.size - view.size;
    return { x: inside(view.x, whole.x, room), y: inside(view.y, whole.y, room * whole.ratio), size: view.size, ratio: whole.ratio };
  }

  // Function = Map View
  function mapView(document, ctx) {
    const map = ctx.character.map;
    const whole = wholeCity(map);
    const view = ctx.view.map ||= { at: whole, mark: null, filter: '' };
    const numbers = new Map<any, number>(map.marks.map((mark, index) => [mark.id, index + 1]));
    const box = el(document, 'section', 'se-map');
    const plan = el(document, 'section', 'card se-map-plan');
    const side = el(document, 'aside', 'card se-map-list');
    const found = id => Boolean(ctx.form.found?.[id]);
    const left = () => map.marks.filter(mark => !found(mark.id));

    const make = (tag, attributes: any = {}, text = '') => {
      const node = document.createElementNS(SVG, tag);
      for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, String(value));
      if (text) node.textContent = text;
      return node;
    };

    const mark = (ids, name) => ctx.act(name, form => { form.found ||= {}; for (const [id, on] of ids) if (on) form.found[id] = true; else delete form.found[id]; });

    function choose(id, move = false) {
      view.mark = view.mark === id && !move ? null : id;
      const one = map.marks.find(other => other.id === id);
      if (move && one) { const size = Math.min(view.at.size, whole.size / 3); view.at = kept({ x: one.x - size / 2, y: -one.y - size * whole.ratio / 2, size }, whole); }
      draw();
      side.querySelector('[aria-pressed="true"]')?.scrollIntoView?.({ block: 'nearest' });
    }

    function city() {
      const { x, y, size, ratio } = view.at;
      const unit = size / 100;
      const svg = make('svg', { viewBox: `${x} ${y} ${size} ${size * ratio}`, class: 'se-map-city', role: 'img', 'aria-label': `${left().length} still to find` });
      const lines = make('g', { class: 'se-map-grid', 'stroke-width': unit / 12 });
      for (let at = Math.ceil(whole.x / 250) * 250; at < whole.x + whole.size; at += 250) lines.append(make('path', { d: `M${at} ${whole.y}v${whole.size * whole.ratio}` }));
      for (let at = Math.ceil(whole.y / 250) * 250; at < whole.y + whole.size * whole.ratio; at += 250) lines.append(make('path', { d: `M${whole.x} ${at}h${whole.size}` }));
      const land = make('g', { class: 'se-map-land', 'stroke-width': unit / 5 });
      const names = make('g', { class: 'se-map-names', 'font-size': unit * 2.1 });
      const taken: number[][] = [];
      for (const { name, box: [west, south, east, north] } of map.zones) {
        land.append(make('rect', { x: west, y: -north, width: east - west, height: north - south, rx: unit }));
        // A name starts in the corner of its part; one that would cover another moves down a line.
        const wide = name.length * unit * 1.15;
        let line = -north + unit * 2.6;
        while (taken.some(([other, height, room]) => west < other + room && other < west + wide && Math.abs(height - line) < unit * 2.2)) line += unit * 2.3;
        taken.push([west, line, wide]);
        names.append(make('text', { x: west + unit * 0.9, y: line, 'stroke-width': unit * 0.7 }, name));
      }
      const cars = make('g', { class: 'se-map-cars' });
      for (const [east, north] of map.streets) cars.append(make('circle', { cx: east, cy: -north, r: unit * 0.35 }));
      svg.append(lines, land, cars, names);
      for (const one of [...map.marks].sort((a, b) => Number(a.id === view.mark) - Number(b.id === view.mark))) {
        const chosen = one.id === view.mark;
        const pin = make('g', { class: `se-map-pin${chosen ? ' se-chosen' : ''}${found(one.id) ? ' se-found' : ''}`, transform: `translate(${one.x} ${-one.y})`, 'data-mark': one.id });
        const r = unit * (chosen ? 2.1 : 1.45);
        pin.append(make('circle', { r, 'stroke-width': unit / 4 }), make('text', { 'font-size': r * 1.05, dy: r * 0.37 }, String(numbers.get(one.id))));
        pin.append(make('title', {}, `${one.name} ${numbers.get(one.id)}, ${one.zone}`));
        svg.append(pin);
      }
      follow(svg);
      return svg;
    }

    // Drag to move, wheel to zoom, click a pin to choose it.
    function follow(svg) {
      let from: any = null;
      const scale = () => { const frame = svg.getBoundingClientRect(); return Math.max(view.at.size / (frame.width || 1), view.at.size * view.at.ratio / (frame.height || 1)); };
      const show = () => svg.setAttribute('viewBox', `${view.at.x} ${view.at.y} ${view.at.size} ${view.at.size * view.at.ratio}`);
      svg.addEventListener('pointerdown', event => { from = { x: event.clientX, y: event.clientY, at: view.at, moved: false, pin: event.target.closest?.('[data-mark]')?.getAttribute('data-mark') }; svg.setPointerCapture?.(event.pointerId); });
      svg.addEventListener('pointermove', event => {
        if (!from) return;
        const [across, down] = [event.clientX - from.x, event.clientY - from.y];
        from.moved ||= Math.hypot(across, down) > DRAG;
        if (from.moved) { view.at = kept({ x: from.at.x - across * scale(), y: from.at.y - down * scale(), size: from.at.size }, whole); show(); }
      });
      svg.addEventListener('pointerup', () => { const last = from; from = null; if (last && !last.moved && last.pin) choose(map.marks.find(one => String(one.id) === last.pin).id); });
      svg.addEventListener('pointercancel', () => { from = null; });
      svg.addEventListener('wheel', event => {
        event.preventDefault();
        const frame = svg.getBoundingClientRect();
        view.at = zoomed(view.at, whole, event.deltaY < 0 ? 1.25 : 0.8, view.at.x + view.at.size / 2 + (event.clientX - frame.left - frame.width / 2) * scale(), view.at.y + view.at.size * view.at.ratio / 2 + (event.clientY - frame.top - frame.height / 2) * scale());
        drawPlan();
      }, { passive: false });
    }

    function drawPlan() {
      const head = el(document, 'header', 'se-pane-head');
      const near = (text, title, by) => Object.assign(button(document, text, () => { view.at = by ? zoomed(view.at, whole, by) : whole; drawPlan(); }, 'se-small'), { title });
      head.append(icons.icon(document, 'map'), el(document, 'h4', '', map.title), el(document, 'span', 'se-pane-count', `${left().length} left`), near('+', 'Closer', STEP), near('−', 'Further', 1 / STEP), near('Whole city', 'The whole city', 0));
      plan.replaceChildren(head, city(), el(document, 'p', 'se-muted', map.note));
    }

    function drawList() {
      const scroll = side.querySelector('.se-scroll')?.scrollTop || 0;
      const head = el(document, 'header', 'se-pane-head');
      head.append(icons.icon(document, 'trophy'), el(document, 'h4', '', 'Still to find'), el(document, 'span', 'se-pane-count', `${left().length} of ${map.marks.length}`));
      if (!map.marks.length) { side.replaceChildren(head, el(document, 'p', /^Nothing/.test(map.empty || 'Nothing') ? 'se-done' : 'card-hint', map.empty || 'Nothing is left: this save has them all.')); return; }
      const rows = matching(map.marks.map(one => ({ ...one, group: one.zone, note: numbers.get(one.id) })), view.filter);
      const search = el(document, 'input', 'se-search');
      Object.assign(search, { type: 'search', placeholder: 'Search a place', value: view.filter });
      search.addEventListener('input', () => { view.filter = search.value; drawList(); const next = side.querySelector('.se-search'); next.focus(); next.setSelectionRange?.(view.filter.length, view.filter.length); });
      const list = el(document, 'div', 'se-scroll se-map-marks');
      for (const one of rows) {
        const row = el(document, 'div', 'se-map-mark');
        row.classList.toggle('se-found', found(one.id));
        const go = button(document, '', () => choose(one.id, true), 'se-map-go');
        go.setAttribute('aria-pressed', String(view.mark === one.id));
        const text = el(document, 'span', 'se-map-text');
        text.append(el(document, 'strong', '', one.zone), el(document, 'span', 'se-muted', `${one.name}, x ${Math.round(one.x)}, y ${Math.round(one.y)}, height ${Math.round(one.z)}`));
        go.append(el(document, 'span', 'se-map-number', String(numbers.get(one.id))), text);
        const tick = button(document, found(one.id) ? 'Undo' : 'Found', () => mark([[one.id, !found(one.id)]], found(one.id) ? 'Put back' : 'Mark as found'), 'se-small');
        tick.title = found(one.id) ? 'Leave it in the city' : 'Take it out of the city, as if you had picked it up';
        row.append(go, tick);
        list.append(row);
      }
      // One is left on purpose: the trophy comes when the game counts the last one.
      const others = left().slice(0, -1);
      const most = button(document, 'All but one', () => mark(others.map(one => [one.id, true]), 'All but one found'));
      most.disabled = !others.length;
      most.title = 'Pick up the last one in the game: that is when the trophy comes';
      side.replaceChildren(head, search, list, most);
      list.scrollTop = scroll;
    }

    function draw() { drawPlan(); drawList(); }

    box.append(plan, side);
    draw();
    return Object.assign(box, { redraw: draw });
  }

  return { mapView, collectMap, listMap, wholeCity, zoomed };
});

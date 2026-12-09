import { edges, groups, routes, terms } from './terms.js';
import { termEvidence } from '../archives/catalog.js';
import { openInterfaceTour } from '../guide/interface.js';

const dialog = document.getElementById('glossary');
const stage = document.getElementById('glossary-map');
const mapViewport = stage.parentElement;
const canvas = stage.querySelector('canvas');
const nodeLayer = stage.querySelector('.gloss-nodes');
const detail = document.getElementById('glossary-detail');
const query = document.getElementById('glossary-search');
const filters = document.getElementById('glossary-filters');
const progress = document.getElementById('glossary-progress');
const resultCount = document.getElementById('glossary-result');
const incidentTerms = document.getElementById('glossary-context');
const note = document.getElementById('glossary-note');
const scene = document.getElementById('modal');
const launch = document.getElementById('glossary-launch');
const locations = new Map([
  ['签押房', 'office'], ['堤顶', 'crest'], ['仓粮', 'grain'], ['米价', 'market'],
  ['疫气', 'plague'], ['民心', 'morale'], ['朝誉', 'court'], ['合龙', 'breach'],
]);
const noteLocation = note.querySelector('[data-gloss-locate]');

const byName = new Map(terms.map(term => [term.name, term]));
const byGroup = new Map(groups.map(group => [group.id, group]));
const aliases = new Map(terms.flatMap(term =>
  [term.name, ...term.aliases].map(word => [word, term.name])));
const wordPattern = new RegExp(
  [...aliases.keys()].sort((a, b) => b.length - a.length)
    .map(word => word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|'),
  'gu',
);
const offsets = [
  [0, 10], [103, -9], [207, 9], [302, -2], [44, 74],
  [151, 64], [248, 85], [5, 146], [110, 148], [214, 150], [315, 145], [340, 77],
];
const termsByGroup = groups.map(group => terms.filter(term => term.group === group.id));
const groupRows = [termsByGroup.slice(0, 2), termsByGroup.slice(2)];
const rowSpace = groupRows.map(clusters => {
  const mostTerms = Math.max(...clusters.map(cluster => cluster.length));
  return 66 * Math.max(0, Math.ceil((mostTerms - offsets.length) / 4));
});
const layout = { width: 920, height: 566 + rowSpace[0] + rowSpace[1] };
const routeLayout = { width: 720, height: 220 };
const nearLayout = { width: 620, height: 310 };
const origins = [[77, 87], [527, 87], [77, 350 + rowSpace[0]], [527, 350 + rowSpace[0]]];
const points = new Map();
const clusters = [];
const readKey = 'bairiyu.glossary.read.v1';
const encounterKey = 'bairiyu.glossary.encounters.v1';
const litKey = 'bairiyu.glossary.lit.v3';


let activeGroup = 'all';
let activeRoute;
let nearby = false;
let chart = layout;
let selected = '';
let openingControl;
let noteTrigger;
let noteTerm = '';
let shown = new Set();
let incidentSignature = '';
let sceneSignature = '';
let logSignature = '';
let orderSignature = '';
let statsSignature = '';

function loadTerms(key) {
  try {
    const value = JSON.parse(localStorage.getItem(key) || '[]');
    if (Array.isArray(value)) return new Set(value.filter(name => byName.has(name)));
  } catch {
    // The map also works when browser storage is unavailable.
  }
  return new Set();
}

function saveTerms(key, names) {
  try {
    localStorage.setItem(key, JSON.stringify([...names]));
  } catch {
    // A blocked storage write does not interrupt play.
  }
}

const reads = loadTerms(readKey);
const encountered = loadTerms(encounterKey);
const lit = loadTerms(litKey);

function node(tag, className, label) {
  const element = document.createElement(tag);
  if (className) element.className = className;
  if (label) element.textContent = label;
  if (tag === 'button') element.type = 'button';
  return element;
}

function chip(name, caption = name) {
  const button = node('button', 'gloss-chip', caption);
  button.dataset.glossTerm = name;
  button.title = byName.get(name).meaning;
  button.setAttribute('aria-label', `查看${caption}的释义`);
  return button;
}

const routeMenu = node('nav', 'gloss-routes');
routeMenu.setAttribute('aria-label', '沿星图查看一件事');
const recent = node('div', 'gloss-recent');
recent.setAttribute('aria-label', '最近在游戏里见到的词');
const legend = node('div', 'gloss-legend');
const statusMarks = [['is-unseen', '未遇见'], ['is-encountered', '游戏中遇见'], ['is-read', '已读释义']];
for (const [className, label] of statusMarks) {
  const item = node('span', `gloss-mark ${className}`, label);
  legend.append(item);
}

function place(element, x, y, dimensions = layout) {
  element.style.left = `${x / dimensions.width * 100}%`;
  element.style.top = `${y / dimensions.height * 100}%`;
}

function buildMap() {
  const controls = filters.parentElement;
  const navigation = node('div', 'gloss-navigation');
  for (const route of routes) {
    const button = node('button', 'gloss-route', route.title);
    button.dataset.glossRoute = route.id;
    routeMenu.append(button);
  }
  navigation.append(routeMenu, recent);
  controls.before(navigation);
  mapViewport.before(legend);
  for (const group of [{ id: 'nearby', title: '当前关联' }, { id: 'all', title: '全图' }, ...groups]) {
    const button = node('button', 'gloss-filter', group.title);
    button.dataset.glossFilter = group.id;
    filters.append(button);
  }
  for (const [index, group] of groups.entries()) {
    const [originX, originY] = origins[index];
    const label = node('span', 'gloss-cluster', group.title);
    label.style.setProperty('--term-color', group.color);
    label.setAttribute('aria-hidden', 'true');
    place(label, originX - 33, originY - 49);
    clusters.push(label);
    nodeLayer.append(label);
    for (const [slot, term] of termsByGroup[index].entries()) {
      const extraSlot = slot - offsets.length;
      const [dx, dy] = offsets[slot] ?? [12 + (extraSlot % 4) * 102, 216 + Math.floor(extraSlot / 4) * 66];
      const x = originX + dx;
      const y = originY + dy;
      const button = node('button', 'gloss-node');
      button.dataset.glossTerm = term.name;
      button.style.setProperty('--term-color', group.color);
      button.title = term.name;
      const orb = node('span', 'gloss-orb');
      orb.setAttribute('aria-hidden', 'true');
      button.append(orb, node('span', 'gloss-label', term.name));
      place(button, x, y);
      points.set(term.name, { homeX: x, homeY: y, x, y, button });
      nodeLayer.append(button);
    }
  }
}

function layoutMap() {
  chart = activeRoute ? routeLayout : nearby ? nearLayout : layout;
  const neighbours = nearby ? [...shown].filter(name => name !== selected) : [];
  stage.classList.toggle('is-route', Boolean(activeRoute));
  stage.classList.toggle('is-nearby', nearby);
  stage.style.aspectRatio = `${chart.width} / ${chart.height}`;
  for (const label of clusters) label.hidden = Boolean(activeRoute) || nearby;
  for (const [name, point] of points) {
    const step = activeRoute?.terms.indexOf(name) ?? -1;
    if (step >= 0) {
      point.x = chart.width / activeRoute.terms.length * (step + .5);
      point.y = step % 2 ? 136 : 82;
    } else if (nearby && shown.has(name)) {
      const index = neighbours.indexOf(name);
      const angle = (index / Math.max(neighbours.length, 1)) * Math.PI * 2 - Math.PI / 2;
      point.x = chart.width / 2 + (index < 0 ? 0 : Math.cos(angle) * 204);
      point.y = chart.height / 2 + (index < 0 ? 0 : Math.sin(angle) * 101);
    } else {
      point.x = point.homeX;
      point.y = point.homeY;
    }
    place(point.button, point.x, point.y, chart);
  }
}

function drawMap() {
  if (!dialog.open) return;
  const box = stage.getBoundingClientRect();
  if (box.width < 1 || box.height < 1) return;
  const scale = Math.min(window.devicePixelRatio || 1, 2);
  canvas.width = Math.round(box.width * scale);
  canvas.height = Math.round(box.height * scale);
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  ctx.scale(canvas.width / chart.width, canvas.height / chart.height);
  for (let i = 0; i < 90; i += 1) {
    const x = (i * 193 + 54) % chart.width;
    const y = (i * i * 61 + 13) % chart.height;
    ctx.fillStyle = i % 11 === 0 ? '#b7ded27c' : '#a9c9d340';
    ctx.beginPath();
    ctx.arc(x, y, i % 11 === 0 ? 1.5 : .8, 0, Math.PI * 2);
    ctx.fill();
  }
  const connections = activeRoute
    ? activeRoute.terms.slice(1).map((name, index) => [activeRoute.terms[index], name])
    : nearby ? edges.filter(edge => edge.includes(selected)) : edges;
  const yOffset = 8.5 * chart.height / box.height;
  for (const [from, to] of connections) {
    if (!shown.has(from) || !shown.has(to)) continue;
    const a = points.get(from);
    const b = points.get(to);
    const highlighted = selected === from || selected === to;
    const sameGroup = byName.get(from).group === byName.get(to).group;
    const routeEdge = Boolean(activeRoute);
    ctx.strokeStyle = highlighted ? '#f9df9c' : routeEdge ? '#9bc2c0b0' : sameGroup ? '#9abeb16b' : '#99b2be41';
    ctx.lineWidth = highlighted ? 2.25 : routeEdge ? 1.7 : 1.05;
    const continuous = routeEdge ? activeRoute.id !== 'flood' : sameGroup || highlighted;
    ctx.setLineDash(continuous ? [] : [4, 6]);
    ctx.beginPath();
    ctx.moveTo(a.x, a.y - yOffset);
    ctx.lineTo(b.x, b.y - yOffset);
    ctx.stroke();
    if (routeEdge) {
      const x = (a.x + b.x) / 2;
      const y = (a.y + b.y) / 2 - yOffset;
      const angle = Math.atan2(b.y - a.y, b.x - a.x);
      ctx.save();
      ctx.translate(x, y);
      ctx.rotate(angle);
      ctx.setLineDash([]);
      ctx.lineWidth = 2.5;
      ctx.beginPath();
      ctx.moveTo(-5, -6);
      ctx.lineTo(3, 0);
      ctx.lineTo(-5, 6);
      ctx.stroke();
      ctx.restore();
    }
  }
}

function reveal(name) {
  const point = points.get(name);
  if (!point) return;
  if (mapViewport.clientWidth < stage.clientWidth) {
    mapViewport.scrollLeft = point.x / chart.width * stage.clientWidth - mapViewport.clientWidth / 2;
  }
  if (mapViewport.clientHeight < stage.clientHeight) {
    mapViewport.scrollTop = point.y / chart.height * stage.clientHeight - mapViewport.clientHeight / 2;
  }
}

function disclosure(title, ...paragraphs) {
  const section = node('details', 'gloss-source');
  section.append(node('summary', '', title));
  for (const paragraph of paragraphs) {
    if (paragraph) section.append(node('p', 'gloss-muted', paragraph));
  }
  return section;
}

function renderDetail() {
  const term = byName.get(selected);
  detail.replaceChildren();
  if (!term) {
    detail.style.removeProperty('--term-color');
    if (shown.size) detail.append(node('p', 'gloss-empty', '点一颗星看词义。'));
    else detail.append(node('p', 'gloss-empty', '没有匹配的词。'));
    return;
  }
  const group = byGroup.get(term.group);
  detail.style.setProperty('--term-color', group.color);
  const heading = node('h3', '', term.name);
  heading.tabIndex = -1;
  detail.append(heading);
  const status = encountered.has(selected) ? '游戏中遇见' : '';
  detail.append(node('p', 'gloss-muted gloss-reading', [term.pronunciation, group.title, status].filter(Boolean).join(' · ')));
  detail.append(node('p', '', term.meaning));
  if (activeRoute) {
    const index = activeRoute.terms.indexOf(selected);
    detail.append(node('p', 'gloss-route-step', activeRoute.steps[index]));
    const adjacent = node('div', 'gloss-route-adjacent');
    const previous = activeRoute.terms[index - 1];
    const next = activeRoute.terms[index + 1];
    if (previous) adjacent.append(chip(previous, `‹ ${previous}`));
    if (next) adjacent.append(chip(next, `${next} ›`));
    detail.append(adjacent, disclosure('这条线的史料', activeRoute.evidence, activeRoute.citation));
  } else {
    const example = node('section');
    example.append(node('h4', '', '在游戏里'), node('p', '', term.inGame));
    detail.append(example);
  }
  const ids = termEvidence[term.name] || [];
  if (ids.length) {
    const reading = node('section');
    reading.append(node('h4', '', '到史料志核对'));
    const links = node('div', 'gloss-evidence');
    for (const id of ids) {
      const button = node('button', 'gloss-chip', id);
      button.type = 'button';
      button.dataset.archive = id;
      button.setAttribute('aria-label', `在史料志查看 ${id}`);
      links.append(button);
    }
    reading.append(links);
    detail.append(reading);
  }
  const connected = activeRoute ? [] : edges.filter(edge => edge[0] === selected || edge[1] === selected);
  if (connected.length) {
    const section = node('section');
    section.append(node('h4', '', '相连的词'));
    const list = node('ul');
    for (const [a, b, note] of connected) {
      const item = node('li');
      item.append(chip(a === selected ? b : a), node('span', 'gloss-muted', note));
      list.append(item);
    }
    section.append(list);
    detail.append(section);
  }
  const source = disclosure('词条出处', term.source.citation, term.source.workbook);
  if (term.source.url) {
    const link = node('a', 'gloss-source-link', '查看出处原文');
    link.href = term.source.url;
    link.target = '_blank';
    link.rel = 'noopener noreferrer';
    source.append(link);
  }
  detail.append(source);
}

function renderRecent() {
  const names = [...encountered].slice(-4).reverse();
  recent.replaceChildren();
  recent.hidden = names.length === 0;
  if (names.length) recent.append(node('span', 'gloss-muted', '最近遇见'));
  for (const name of names) {
    const button = chip(name);
    button.classList.add('gloss-mark', reads.has(name) ? 'is-read' : 'is-encountered');
    recent.append(button);
  }
}

function renderStars() {
  for (const [name, { button }] of points) {
    const status = reads.has(name) ? 2 : encountered.has(name) ? 1 : 0;
    const [state, label] = statusMarks[status];
    button.hidden = !shown.has(name);
    for (const [className] of statusMarks) button.classList.toggle(className, className === state);
    button.setAttribute('aria-pressed', String(name === selected));
    button.setAttribute('aria-label', `${name}，${label}`);
  }
  progress.textContent = `已读 ${reads.size}/${terms.length} · 已点亮 ${lit.size}`;
}

function refresh() {
  const keyword = query.value.trim().toLowerCase();
  const adjacent = nearby && selected ? edges.filter(edge => edge.includes(selected))
    .map(([a, b]) => selected === a ? b : a) : [];
  shown = activeRoute ? new Set(activeRoute.terms) : nearby ? new Set([selected, ...adjacent.slice(0, 7)]) : new Set(terms.filter(term =>
    (activeGroup === 'all' || term.group === activeGroup)
    && [term.name, term.pronunciation, ...term.aliases].some(text => text.toLowerCase().includes(keyword)),
  ).map(term => term.name));
  if (!shown.has(selected)) selected = '';
  layoutMap();
  renderStars();
  for (const button of routeMenu.children) {
    button.setAttribute('aria-pressed', String(button.dataset.glossRoute === activeRoute?.id));
  }
  for (const button of filters.children) {
    button.setAttribute('aria-pressed', String(nearby ? button.dataset.glossFilter === 'nearby'
      : !activeRoute && button.dataset.glossFilter === activeGroup));
  }
  resultCount.textContent = keyword ? `${shown.size} 条` : '';
  renderRecent();
  renderDetail();
  drawMap();
}

function markRead(name) {
  if (reads.has(name)) return;
  reads.add(name);
  saveTerms(readKey, reads);
  renderStars();
  renderRecent();
}

function select(name, focusDetail = false, scrollDetail = true) {
  if (!byName.has(name)) return;
  const outsideView = activeRoute ? !activeRoute.terms.includes(name) : !shown.has(name);
  if (outsideView) {
    query.value = '';
    activeGroup = 'all';
    activeRoute = undefined;
  }
  selected = name;
  markRead(name);
  refresh();
  detail.scrollTop = 0;
  reveal(name);
  if (focusDetail) detail.querySelector('h3')?.focus({ preventScroll: true });
  if (scrollDetail && window.matchMedia('(max-width: 850px)').matches) {
    detail.scrollIntoView({ block: 'nearest' });
  }
}

function openMap(trigger, name = '') {
  const clock = document.getElementById('auto-time');
  if (clock.getAttribute('aria-pressed') === 'true') clock.click();
  if (!dialog.open) openingControl = trigger;
  launch.classList.remove('has-new-stars');
  launch.removeAttribute('aria-description');
  activeRoute = undefined;
  activeGroup = 'all';
  query.value = '';
  nearby = true;
  selected = (byName.has(name) && name) || [...encountered].at(-1) || '志桩';
  if (!dialog.open) dialog.showModal();
  if (name) select(name, true);
  else refresh();
}

function closeNote(restoreFocus = false) {
  const trigger = noteTrigger;
  noteTrigger = undefined;
  noteTerm = '';
  trigger?.removeAttribute('aria-expanded');
  if (typeof note.hidePopover === 'function') note.hidePopover();
  note.hidden = true;
  if (restoreFocus && trigger?.isConnected) trigger.focus({ preventScroll: true });
}

function openNote(trigger, name) {
  if (noteTrigger === trigger) {
    closeNote(true);
    return;
  }
  closeNote();
  const term = byName.get(name);
  if (!term) return;
  recordEncounters([name], false);
  if (typeof note.showPopover !== 'function') {
    openMap(trigger, name);
    return;
  }
  noteTrigger = trigger;
  noteTerm = name;
  markRead(name);
  trigger.setAttribute('aria-controls', note.id);
  trigger.setAttribute('aria-expanded', 'true');
  note.querySelector('h3').textContent = [term.name, term.pronunciation].filter(Boolean).join('　');
  note.querySelector('#glossary-note-meaning').textContent = term.meaning;
  const context = note.querySelector('#glossary-note-context');
  context.textContent = term.inGame;
  context.hidden = !term.inGame;
  noteLocation.hidden = !locations.has(name);
  note.querySelector('[data-gloss-expand]').textContent = '看星图';
  const anchor = trigger.getBoundingClientRect();
  note.hidden = false;
  note.showPopover();
  const x = Math.min(Math.max(anchor.left, 12), window.innerWidth - note.offsetWidth - 12);
  const y = anchor.bottom + note.offsetHeight + 20 < window.innerHeight
    ? anchor.bottom + 7 : Math.max(12, anchor.top - note.offsetHeight - 7);
  note.style.left = `${Math.max(12, x)}px`;
  note.style.top = `${y}px`;
  note.querySelector('h3').focus({ preventScroll: true });
}

dialog.addEventListener('click', event => {
  const button = event.target.closest('button');
  if (!button) return;
  if (button.classList.contains('gloss-close')) {
    dialog.close();
  } else if (button.dataset.glossRoute) {
    nearby = false;
    activeRoute = routes.find(route => route.id === button.dataset.glossRoute);
    query.value = '';
    select(activeRoute.terms[0], false, false);
  } else if (button.dataset.glossFilter) {
    activeRoute = undefined;
    nearby = button.dataset.glossFilter === 'nearby';
    activeGroup = nearby ? 'all' : button.dataset.glossFilter;
    if (nearby) {
      query.value = '';
      selected ||= [...encountered].at(-1) || '志桩';
    }
    refresh();
    reveal(shown.values().next().value);
  } else if (button.dataset.glossTerm) {
    select(button.dataset.glossTerm, !button.classList.contains('gloss-node'));
  }
});

dialog.addEventListener('close', () => {
  if (openingControl?.isConnected) openingControl.focus({ preventScroll: true });
  else if (!document.getElementById('modal').classList.contains('hidden')) {
    document.querySelector('#m-opts button:not(:disabled)')?.focus({ preventScroll: true });
  } else {
    document.getElementById('glossary-launch').focus({ preventScroll: true });
  }
});

query.addEventListener('input', () => {
  nearby = false;
  if (activeRoute) {
    activeGroup = 'all';
    activeRoute = undefined;
  }
  refresh();
});
query.addEventListener('keydown', event => {
  if (event.key === 'Enter' && !event.isComposing && shown.size === 1) {
    event.preventDefault();
    select(shown.values().next().value, true);
  }
});

document.addEventListener('click', event => {
  const target = event.target;
  if (dialog.contains(target)) return;
  const mapLink = target.closest('[data-gloss-launch]');
  if (mapLink && (!dialog.open || mapLink.dataset.glossName)) {
    closeNote();
    openMap(mapLink, mapLink.dataset.glossName);
    return;
  }
  if (dialog.open) return;
  if (note.contains(target)) {
    if (target.closest('[data-gloss-locate]')) {
      const trigger = noteTrigger;
      const location = locations.get(noteTerm);
      closeNote();
      if (location) openInterfaceTour(location, trigger);
    } else if (target.closest('[data-gloss-expand]')) {
      const trigger = noteTrigger;
      const name = noteTerm;
      closeNote();
      openMap(trigger, name);
    } else if (target.closest('[data-gloss-dismiss]')) closeNote(true);
    return;
  }
  const trigger = target.closest('[data-gloss-term]');
  if (trigger) {
    openNote(trigger, trigger.dataset.glossTerm);
  } else if (noteTrigger) {
    closeNote();
  }
});

document.addEventListener('keydown', event => {
  if (event.key === 'Escape' && noteTrigger) {
    event.preventDefault();
    closeNote(true);
  }
});
window.addEventListener('resize', () => { if (noteTrigger) closeNote(); });

function findTerms(text) {
  return [...new Set([...text.matchAll(wordPattern)].map(match => aliases.get(match[0])))];
}

function recordEncounters(names, indicate = true) {
  if (!names.length) return;
  for (const name of names) {
    encountered.delete(name);
    encountered.add(name);
  }
  saveTerms(encounterKey, encountered);
  const newTerms = names.filter(name => !lit.has(name));
  if (newTerms.length) {
    newTerms.forEach(name => lit.add(name));
    saveTerms(litKey, lit);
  }
  if (indicate && newTerms.length) {
    launch.classList.add('has-new-stars');
    launch.setAttribute('aria-description', `刚遇见 ${newTerms.slice(0, 3).join('、')}`);
  }
  renderStars();
  renderRecent();
}

function annotate(root) {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
    acceptNode: text => text.parentElement.closest('button, a, cite, .d')
      ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT,
  });
  const textNodes = [];
  while (walker.nextNode()) textNodes.push(walker.currentNode);
  const used = new Set([...root.querySelectorAll('.gloss-inline')].map(button => button.dataset.glossTerm));
  for (const text of textNodes) {
    const matches = [...text.data.matchAll(wordPattern)];
    if (!matches.length) continue;
    const parts = document.createDocumentFragment();
    let offset = 0;
    for (const match of matches) {
      const word = match[0];
      const name = aliases.get(word);
      if (used.has(name)) continue;
      parts.append(text.data.slice(offset, match.index));
      const button = chip(name, word);
      button.className = 'gloss-inline';
      parts.append(button);
      offset = match.index + word.length;
      used.add(name);
    }
    if (offset) {
      parts.append(text.data.slice(offset));
      text.replaceWith(parts);
    }
  }
}

const annotatedRoots = '#m-kicker, #m-title, #m-body, #m-dlg p, #m-dlg .who, #m-dlg .cast-role, #m-dlg .cast-line, #m-stage, #m-brief, #log .li, #pcr-sub, #river-signal, #mouth-state, #stats .stat, #stats .market, #stats .ultimatum, #roll-to, #orders .dispatch-context, #order-draft-title, #orders .dispatch-effect, #weather, #lead-current, #field-guide, #cast-inner, #county-leads';
const watchedRoots = [...document.querySelectorAll('#m-kicker, #m-title, #m-stage, #m-body, #m-brief, #m-dlg, #m-opts, #log, #pcr-sub, #river-signal, #mouth-state, #stats, #roll-to, #orders, #weather, #lead-current, #field-guide, #cast-inner, #county-leads')];
const observer = new MutationObserver(updateTerms);

function updateTerms() {
  observer.disconnect();
  try {
    for (const root of document.querySelectorAll(annotatedRoots)) annotate(root);
    for (const order of document.querySelectorAll('#orders .order-line')) {
      const name = findTerms(order.querySelector('.order-name')?.textContent || '')[0];
      if (name && !order.hasAttribute('title')) order.title = byName.get(name).meaning;
    }
    const options = document.getElementById('m-opts');
    const sceneVisible = !scene.classList.contains('hidden');
    const available = sceneVisible ? findTerms(options.textContent).slice(0, 5) : [];
    const signature = available.join('|');
    if (signature !== incidentSignature) {
      incidentSignature = signature;
      incidentTerms.replaceChildren();
      incidentTerms.hidden = available.length === 0;
      if (available.length) {
        incidentTerms.append(node('span', 'gloss-context-label', '选项里的词'), ...available.map(name => chip(name)));
      }
    }
    const names = [];
    const latestLog = document.querySelector('#log .li:last-child')?.textContent || '';
    if (latestLog !== logSignature) {
      logSignature = latestLog;
      names.push(...findTerms(latestLog));
    }
    const draftTitle = document.querySelector('#order-draft-title');
    const currentOrder = draftTitle && !draftTitle.closest('.hidden') ? draftTitle.textContent : '';
    if (currentOrder !== orderSignature) {
      orderSignature = currentOrder;
      names.push(...findTerms(currentOrder));
    }
    const sceneText = sceneVisible ? [...scene.querySelectorAll('#m-kicker, #m-title, #m-stage, #m-body, #m-dlg .dlg:not(.past) p, #m-dlg .cast-beat:not(.past), #m-brief, #m-opts')]
      .filter(element => !element.closest('.hidden')).map(element => element.textContent).join('\n') : '';
    if (sceneText !== sceneSignature) {
      sceneSignature = sceneText;
      names.push(...findTerms(sceneText));
    }
    const statsText = document.getElementById('stats')?.textContent || '';
    if (statsText !== statsSignature) {
      statsSignature = statsText;
      names.push(...findTerms(statsText));
    }
    const veil = document.getElementById('veil');
    if (!veil || veil.classList.contains('hidden')) recordEncounters(names);
    if (noteTrigger && !noteTrigger.isConnected) closeNote();
  } finally {
    for (const root of watchedRoots) {
      observer.observe(root, { childList: true, characterData: true, subtree: true });
    }
    observer.observe(scene, { attributes: true, attributeFilter: ['class'] });
  }
}

buildMap();
refresh();
updateTerms();
new ResizeObserver(drawMap).observe(stage);

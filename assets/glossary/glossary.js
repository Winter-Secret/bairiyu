import { edges, glossaryNames as aliases, groups, pathsByCase, pathsByScene, routes, terms } from './terms.js';
import { events } from '../archives/catalog-data.js';
import { auditedSources, auditedTerms, records } from '../archives/source-index.js';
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
const noteHome = note.parentElement;
const scene = document.getElementById('modal');
const eventLaunch = document.getElementById('event-glossary-launch');
const launch = document.getElementById('glossary-launch');
const countyCase = document.getElementById('county-case');
const sceneTabs = document.getElementById('places');
const fieldTerms = document.getElementById('field-terms');
const fieldRoute = document.getElementById('field-route');
const fieldReadings = [
  { route: 'flood', names: ['漫顶', '决口', '夺溜'] },
  { route: 'report', names: ['签押房', '塘报', '勘灾'] },
  { route: 'shelter', names: ['粥厂', '户书', '平粜'] },
];
const locations = new Map([
  ['签押房', 'office'], ['堤顶', 'crest'], ['仓粮', 'grain'], ['米价', 'market'],
  ['疫气', 'plague'], ['民心', 'morale'], ['朝誉', 'court'], ['合龙', 'breach'],
]);
const relatedMechanism = new Map([
  ['商税', 'tax'], ['短收', 'tax'], ['库银', 'silver'], ['仓粮', 'grain'], ['高仓', 'reserve'],
  ['平粜', 'stock'], ['周转粮', 'stock'], ['米价', 'price'], ['粮行', 'factions'],
  ['病坊', 'clinic'], ['候诊', 'clinic'], ['疫气', 'plague'], ['分棚', 'clinic'], ['夫役', 'labor'],
  ['塘报', 'report'], ['漫顶', 'margin'], ['堤顶', 'margin'], ['浸透', 'wet'], ['决口', 'breach'],
  ['合龙', 'mouth'], ['验漏', 'mouth'], ['朝誉', 'court'], ['报灾请赈', 'relief'],
  ['输粟助漕', 'tribute'], ['覆函', 'neighbors'], ['会防', 'neighbors'], ['销约', 'accord'],
]);
const noteLocation = note.querySelector('[data-gloss-locate]');
const noteEvidence = note.querySelector('[data-gloss-evidence]');

const byName = new Map(terms.map(term => [term.name, term]));
const byGroup = new Map(groups.map(group => [group.id, group]));
const byRoute = new Map(routes.map(route => [route.id, route]));
const byEvidence = new Map(records.map(record => [record.id, record]));
const byCase = new Map(events.map(entry => [entry.id, entry]));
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
let openingScope;
let noteTrigger;
let noteTerm = '';
let shown = new Set();
let incidentSignature = '';
let sceneSignature = '';
let countySignature = '';
let fieldPlace;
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

function jumpChip(name) {
  const button = node('button', 'gloss-inline', name);
  button.dataset.glossTerm = name;
  button.title = byName.get(name).meaning;
  button.setAttribute('aria-label', `查看${name}的释义`);
  button.dataset.glossJump = '';
  button.setAttribute('aria-haspopup', 'dialog');
  return button;
}

function updateFieldReading() {
  const place = Number(sceneTabs.querySelector('[aria-pressed="true"]')?.dataset.i ?? 0);
  if (fieldPlace === place) return;
  const reading = fieldReadings[place];
  if (!reading) return;
  const route = routes.find(value => value.id === reading.route);
  fieldPlace = place;
  fieldTerms.replaceChildren(...reading.names.map(jumpChip));
  fieldRoute.dataset.glossOpenRoute = route.id;
  fieldRoute.textContent = route.title;
  fieldRoute.setAttribute('aria-label', '沿星图查看' + route.title);
}

const routeMenu = node('nav', 'gloss-routes');
routeMenu.setAttribute('aria-label', '按主题查词');
const casePaths = node('details', 'gloss-case-paths');
const caseMenu = node('nav', 'gloss-routes');
caseMenu.setAttribute('aria-label', '按案情查词');
casePaths.append(node('summary', '', '沿案情看星图'), caseMenu);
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
    (route.cases ? caseMenu : routeMenu).append(button);
  }
  const routeGroup = node('div', 'gloss-route-group');
  routeGroup.append(node('span', 'gloss-section-name', '沿专题查读'), routeMenu);
  navigation.append(routeGroup, casePaths, recent);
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

function evidenceLinks(ids) {
  const links = node('div', 'gloss-evidence');
  for (const id of ids) {
    const record = byEvidence.get(id);
    if (!record) continue;
    const button = node('button', 'gloss-proof');
    button.dataset.archive = id;
    button.append(node('strong', '', id), node('span', '', record.anchor || record.locator || record.title));
    button.setAttribute('aria-label', `在史料志查看 ${id}`);
    links.append(button);
  }
  return links;
}

function termSources(term) {
  const { reviews } = auditedTerms[term.name];
  const result = node('section', 'gloss-term-sources');
  if (!reviews.length) return result;
  result.append(node('h4', '', '怎样核对这个词'));
  const sections = new Map();
  for (const ref of reviews) {
    if (!sections.has(ref.role)) {
      const group = disclosure(ref.role);
      sections.set(ref.role, group);
      group.open = sections.size === 1;
      result.append(group);
    }
    const source = auditedSources.get(ref.id);
    const row = node('div', 'gloss-term-reference');
    const link = node('button', 'gloss-proof');
    link.type = 'button';
    link.dataset.archive = ref.id;
    link.dataset.archiveTerm = term.name;
    link.append(node('strong', '', ref.id), node('span', '', source.title));
    row.append(link, node('small', 'gloss-review-stamp', source.materialLabel), node('p', 'gloss-muted', ref.note));
    sections.get(ref.role).append(row);
  }
  return result;
}

function routeReading(route) {
  const cases = node('section', 'gloss-route-stories');
  const caseLinks = node('div', 'gloss-case-links');
  for (const id of route.cases ?? []) {
    const entry = byCase.get(id);
    if (!entry) continue;
    const button = node('button', 'gloss-chip', entry.name);
    button.type = 'button';
    button.dataset.archive = id;
    button.setAttribute('aria-label', '读游戏剧情「' + entry.name + '」');
    caseLinks.append(button);
  }
  if (caseLinks.childElementCount) {
    cases.append(node('h4', '', '相关游戏剧情'), caseLinks);
    detail.append(cases);
  }
  if (route.atlas) {
    const [id, label] = route.atlas;
    const button = node('button', 'gloss-chip', label);
    button.type = 'button';
    button.dataset.atlasOpen = id;
    button.setAttribute('aria-haspopup', 'dialog');
    detail.append(button);
  }
  const source = disclosure('取材史料与改编说明', route.evidence, route.boundary, route.citation);
  if (route.sources?.length) source.append(evidenceLinks(route.sources));
  detail.append(source);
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
  detail.append(node('p', 'gloss-review-stamp', auditedTerms[term.name].status));
  detail.append(node('p', '', term.meaning));
  const mechanism = relatedMechanism.get(term.name);
  if (mechanism) {
    const button = node('button', 'gloss-chip gloss-mechanism', '看本局机制');
    button.dataset.mechanismOpen = mechanism;
    button.setAttribute('aria-haspopup', 'dialog');
    detail.append(button);
  }
  if (activeRoute) {
    const index = activeRoute.terms.indexOf(selected);
    detail.append(node('p', 'gloss-muted gloss-route-index', activeRoute.title + ' · ' + (index + 1) + '/' + activeRoute.terms.length));
    detail.append(node('p', 'gloss-route-step', activeRoute.steps[index]));
    const adjacent = node('div', 'gloss-route-adjacent');
    const previous = activeRoute.terms[index - 1];
    const next = activeRoute.terms[index + 1];
    if (previous) adjacent.append(chip(previous, `‹ ${previous}`));
    if (next) adjacent.append(chip(next, `${next} ›`));
    detail.append(adjacent);
    routeReading(activeRoute);
  } else {
    const example = node('section');
    example.append(node('h4', '', '在游戏里'), node('p', '', term.inGame));
    detail.append(example);
  }
  detail.append(termSources(term));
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
  const source = disclosure('原登记出处', term.source.citation, term.source.workbook);
  if (term.source.url) {
    const link = node('a', 'gloss-source-link', '打开原登记链接');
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
  for (const button of [...routeMenu.children, ...caseMenu.children]) {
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

function openMap(trigger, name = '', routeId = '') {
  const termName = aliases.get(name);
  if (name && !termName && !byRoute.has(routeId)) return;
  if (!dialog.open) {
    openingControl = trigger;
    openingScope = trigger?.closest('dialog, #cast-pop, #modal, #order-glossary, #orders, #log, #stats, #personal-board, #gate-operation, #campaign-risk-list, #river-board');
    dialog.querySelector('.gloss-close').textContent = trigger?.id === 'glossary-launch' ? '回到游戏' : '返回原处';
  }
  for (const id of ['auto-time', 'gate-flow']) {
    const clock = document.getElementById(id);
    if (clock?.getAttribute('aria-pressed') === 'true') clock.click();
  }
  launch.classList.remove('has-new-stars');
  launch.removeAttribute('aria-description');
  activeRoute = byRoute.get(routeId);
  casePaths.open = Boolean(activeRoute?.cases);
  activeGroup = 'all';
  query.value = '';
  nearby = !activeRoute;
  selected = activeRoute?.terms[0] || termName || [...encountered].at(-1) || '志桩';
  if (!dialog.open) dialog.showModal();
  if (activeRoute) select(selected, false, false);
  else if (termName) select(termName, true);
  else refresh();
}

function closeNote(restoreFocus = false) {
  const trigger = noteTrigger;
  noteTrigger = undefined;
  noteTerm = '';
  trigger?.removeAttribute('aria-expanded');
  if (typeof note.hidePopover === 'function') note.hidePopover();
  note.hidden = true;
  if (note.parentElement !== noteHome) noteHome.append(note);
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
  const activeDialog = trigger.closest('dialog[open]');
  if (activeDialog) activeDialog.append(note);
  note.toggleAttribute('data-book-note', activeDialog === countyCase);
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
  const ref = auditedTerms[name]?.reviews[0];
  noteEvidence.hidden = !ref;
  if (ref) {
    noteEvidence.dataset.archive = ref.id;
    noteEvidence.dataset.archiveTerm = name;
    noteEvidence.textContent = ref.role === '释义依据' ? '查释义出处' : ref.role === '原文用例' ? '看原文用例' : '查史料背景';
  }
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
    activeRoute = byRoute.get(button.dataset.glossRoute);
    if (activeRoute.cases) casePaths.open = true;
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
  else if (openingScope?.isConnected) {
    const name = openingControl?.dataset.glossTerm;
    const replacement = [...openingScope.querySelectorAll('[data-gloss-term]')].find(button => button.dataset.glossTerm === name);
    (replacement || openingScope.querySelector('button:not(:disabled)'))?.focus({ preventScroll: true });
  }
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
  if (mapLink && (!dialog.open || mapLink.dataset.glossName || mapLink.dataset.glossOpenRoute)) {
    closeNote();
    if (dialog.open) mapLink.closest('dialog[open]')?.close();
    openMap(mapLink, mapLink.dataset.glossName, mapLink.dataset.glossOpenRoute);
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
    if (trigger.matches('.gloss-inline, [data-gloss-jump]')) {
      closeNote();
      openMap(trigger, trigger.dataset.glossTerm);
    } else openNote(trigger, trigger.dataset.glossTerm);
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
document.addEventListener('scroll', event => {
  if (noteTrigger && event.target.contains?.(noteTrigger)) closeNote();
}, true);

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
    acceptNode: text => text.parentElement.closest('button, a, cite, .d, [data-gloss-stable]')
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
      button.setAttribute('aria-haspopup', 'dialog');
      button.removeAttribute('title');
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

const annotatedRoots = [
  '#m-kicker', '#m-body', '#m-dlg p', '#m-dlg .who', '#m-dlg .cast-role', '#m-dlg .cast-line',
  '#m-documents dd', '#m-brief', '#log .report-copy', '#pcr-sub', '#river-signal',
  '#mouth-state', '#mouth-guide', '#stats .stat', '#stats .market p', '#stats .ultimatum', '#stats .livelihood-reading small',
  '#roll-to', '#orders :is(.dispatch-context, .dispatch-effect, .dispatch-warning, .nb-river-intro p, .nb-card p)',
  '#order-draft-title', '#weather', '#accounts-tax-summary p', '#accounts-entries li p',
  '#personal-note', '#gate-report', '#gate-help', '#mechanism-origin-note', '#mechanism-reading-note',
  '#mechanism-rule', '#mechanism-action', '#mechanism-action-list li span', '#verification-trial-next',
].join(', ');
const countyTerms = '.county-setup, .story-thread-context, .county-scene blockquote p, .county-finding, .case-decision, .county-work-papers dd, .folio-receipt section p';
const watchedRoots = [...document.querySelectorAll(
  '#m-kicker, #m-title, #m-story-trail, #m-documents, #m-body, #m-brief, #m-dlg, #m-opts, #log, #pcr-sub, #river-signal, #mouth-state, #mouth-guide, #stats, #roll-to, #orders, #weather, #accounts-tax-summary, #accounts-entries, #personal-note, #gate-report, #handbook-mechanisms, #verification-trial-next')];
const observer = new MutationObserver(updateTerms);

function surfaceTerms(container, names) {
  if (!container) return;
  const key = names.join('|');
  if (container.dataset.terms === key) return;
  container.dataset.terms = key;
  container.hidden = names.length === 0;
  container.replaceChildren(...names.length ? [node('span', 'gloss-context-label', '词义'), ...names.map(jumpChip)] : []);
}

function setScenePath(button, route, generic = false) {
  if (!button) return;
  button.hidden = !route && !generic;
  if (route) button.dataset.glossOpenRoute = route.id;
  else delete button.dataset.glossOpenRoute;
  const label = route ? '星图 · ' + route.title : '星图';
  if (button.textContent !== label) button.textContent = label;
}

function updateTerms() {
  observer.disconnect();
  try {
    if (noteTrigger && (!noteTrigger.isConnected || noteTrigger.closest('dialog:not([open])'))) closeNote();
    updateFieldReading();
    setScenePath(eventLaunch, byRoute.get(pathsByScene.get(scene.dataset.glossScene)), true);
    const countyLink = countyCase.open && countyCase.querySelector('[data-gloss-case]');
    if (countyLink) setScenePath(countyLink, pathsByCase.get(countyLink.dataset.glossCase));
    for (const root of document.querySelectorAll(annotatedRoots)) annotate(root);
    const countyText = countyCase.open
      ? [...countyCase.querySelectorAll(countyTerms + ', .story-trail li p')].map(root => root.textContent).join('\n') : '';
    if (countyCase.open) for (const root of countyCase.querySelectorAll(countyTerms)) annotate(root);
    const countyOrders = countyCase.open && countyCase.querySelector('.county-orders');
    if (countyOrders) {
      let keywords = countyOrders.querySelector('.gloss-surface-terms');
      if (!keywords) {
        keywords = node('div', 'gloss-surface-terms');
        countyOrders.querySelector('h3')?.after(keywords);
      }
      const labels = [...countyOrders.querySelectorAll('button[data-act]')].map(button => button.textContent).join('\n');
      surfaceTerms(keywords, findTerms(labels).slice(0, 5));
    }
    const orders = [...document.querySelectorAll('#orders :is(.order-name, #order-draft-title, .nb-card h3, .nb-card button[data-act])')];
    surfaceTerms(document.getElementById('order-glossary'), findTerms(orders.map(element => element.textContent).join('\n')).slice(0, 6));
    const options = document.getElementById('m-opts');
    const sceneVisible = !scene.classList.contains('hidden');
    const available = sceneVisible ? findTerms(options.textContent).slice(0, 5) : [];
    const signature = available.join('|');
    if (signature !== incidentSignature) {
      incidentSignature = signature;
      incidentTerms.replaceChildren();
      incidentTerms.hidden = available.length === 0;
      if (available.length) {
        incidentTerms.append(node('span', 'gloss-context-label', '选项里的词'), ...available.map(jumpChip));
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
    const sceneText = sceneVisible ? [...scene.querySelectorAll('#m-kicker, #m-title, #m-story-trail, #m-body, #m-dlg .dlg:not(.past) p, #m-documents dd, #m-brief, #m-opts')]
      .filter(element => !element.closest('.hidden, [hidden]')).map(element => element.textContent).join('\n') : '';
    if (sceneText !== sceneSignature) {
      sceneSignature = sceneText;
      names.push(...findTerms(sceneText));
    }
    if (countyText !== countySignature) {
      countySignature = countyText;
      names.push(...findTerms(countyText));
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
    observer.observe(scene, { attributes: true, attributeFilter: ['class', 'data-gloss-scene'] });
    observer.observe(sceneTabs, { subtree: true, attributes: true, attributeFilter: ['aria-pressed'] });
    observer.observe(countyCase, { childList: true, subtree: true, attributes: true, attributeFilter: ['open'] });
  }
}

buildMap();
refresh();
updateTerms();
new ResizeObserver(drawMap).observe(stage);

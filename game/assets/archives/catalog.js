import { events, people, provenance, records } from './catalog-data.js';
import { pathsByCase } from '../glossary/terms.js';

const dialog = document.getElementById('archive-dialog');
const list = document.getElementById('archive-index');
const detail = document.getElementById('archive-entry');
const search = document.getElementById('archive-search');
const scope = document.getElementById('archive-scope');
const count = document.getElementById('archive-count');
const tabs = [...dialog.querySelectorAll('[data-archive-tab]')];
const all = new Map([...records, ...people, ...events].map(entry => [entry.id, entry]));
const views = { records, people, events };
const scopes = { local: '道光开封与祥符', regional: '河南地区材料', comparison: '异地史例与制度参照' };
const places = { 堤上: 'river', 衙内: 'papers', 市井: 'market' };
const readingRooms = [
  { id: 'R062', art: 'boat', title: '谁来募船救人', credit: '宣防局与舟人' },
  { id: 'R005', art: 'guard', title: '护城堤为何散工', credit: '民夫与省司库' },
  { id: 'R023', art: 'papers', title: '灾册经谁的手', credit: '户书、保正与甲长' },
];

export const termEvidence = {
  宣防局: ['R062', 'R063'], 长铲夫: ['R061'], 户书: ['R023', 'R024'],
  保甲: ['R023', 'R043'], 河厅: ['R011', 'R073'], 工估: ['R011'], 会验: ['R011'], 查勘: ['R011'],
  河兵: ['R014', 'R015'], 堡夫: ['R014', 'R015'], 勘灾: ['R022', 'R023', 'R048'],
  输赈: ['R067'], 义渡: ['R069'], 煮赈: ['R026', 'R066'], 粥厂: ['R026', 'R066'],
  平粜: ['R018', 'R055'], 籴粮: ['R018', 'R055'], 罢市: ['R058'],
  工值: ['R005', 'R059'], 司库: ['R005', 'R063'], 门军: ['R064'],
  合龙: ['H05', 'R013'], 漫顶: ['H02'], 夺溜: ['H02'], 决口: ['H01', 'H02'],
  回水: ['H03'], 南薰门: ['H03'], 堵门: ['H03'], 借居: ['R023'], 面验: ['R023', 'R048'],
  病棚: ['R028'], 分棚: ['R029'], 施药: ['R032', 'R028'],
};

const termsFor = new Map();
for (const [term, ids] of Object.entries(termEvidence)) {
  for (const id of ids) termsFor.set(id, [...(termsFor.get(id) || []), term]);
}
const viewFor = id => id.startsWith('P') ? 'people' : id.startsWith('E') ? 'events' : 'records';
const heading = entry => entry.name || entry.anchor || entry.title;
let view = 'records';
let selected = 'R062';
let openedFrom;

function node(tag, className, text) {
  const element = document.createElement(tag);
  if (className) element.className = className;
  if (text) element.textContent = text;
  return element;
}

function action(label, className, id) {
  const button = node('button', className, label);
  button.type = 'button';
  if (id) button.dataset.archive = id;
  return button;
}

function image(art) {
  const picture = node('img', 'archive-illustration');
  picture.src = `./assets/art/folio/${art}.webp`;
  picture.alt = '';
  return picture;
}

function textBlock(title, text) {
  const block = node('section', 'archive-text');
  block.append(node('h4', '', title), node('p', '', text));
  return block;
}

function connections(title, ids) {
  const entries = ids.map(id => all.get(id)).filter(Boolean);
  if (!entries.length) return null;
  const section = node('section', 'archive-text archive-connections');
  const buttons = node('div');
  for (const entry of entries) {
    buttons.append(action(`${entry.id} · ${heading(entry)}`, 'archive-link', entry.id));
  }
  section.append(node('h4', '', title), buttons);
  return section;
}

function addConnections(title, ids) {
  const section = connections(title, ids);
  if (section) detail.append(section);
}

function showFacsimiles(entry) {
  if (!entry.facsimiles?.length) return;
  const fold = node('details', 'archive-text archive-facsimiles');
  fold.append(node('summary', '', '查看影印节录'));
  for (const scan of entry.facsimiles) {
    const figure = node('figure');
    const caption = node('figcaption', '', `${scan.record} · 书页 ${scan.page} · PDF ${scan.scan}`);
    const image = node('img');
    const src = `./assets/archives/facsimiles/${scan.image}`;
    image.src = src;
    image.alt = `原书节录：${scan.record}，印刷第 ${scan.page} 页`;
    image.loading = 'lazy';
    const imageLink = node('a');
    imageLink.href = src;
    imageLink.target = '_blank';
    imageLink.rel = 'noopener';
    imageLink.setAttribute('aria-label', '打开原书节录大图');
    imageLink.append(image);
    figure.append(caption, imageLink, node('blockquote', 'archive-quote', scan.excerpt),
      node('p', 'archive-facsimile-reading', scan.reading));
    fold.append(figure);
  }
  detail.append(fold);
}

function showRecord(entry) {
  const meta = [entry.year, entry.era, entry.place].filter(Boolean).join(' · ');
  detail.append(node('p', 'archive-entry-meta', [meta, entry.category].filter(Boolean).join(' / ')));
  if (entry.anchor) detail.append(node('blockquote', 'archive-quote', `「${entry.anchor}」`));
  if (entry.actor) {
    detail.append(textBlock('当事方', `${entry.actor} ↔ ${entry.other}`));
    const spread = node('div', 'archive-spread');
    spread.append(textBlock('行动与压力', entry.action), textBlock('回应与结果', entry.response));
    detail.append(spread);
  }
  detail.append(textBlock(entry.actor ? '证据边界' : '取材说明', entry.boundary));
  const citation = node('section', 'archive-text archive-citation');
  citation.append(
    node('h4', '', '如何核对'),
    node('p', '', entry.title),
    node('p', '', entry.locator),
    node('small', 'archive-muted', [entry.access, entry.code, entry.actor ? provenance.workbook : provenance.cards].filter(Boolean).join(' · ')),
  );
  if (entry.url && /^https?:\/\//.test(entry.url)) {
    const catalog = entry.url.includes('ci.nii.ac.jp');
    const link = node('a', 'archive-link', catalog ? '查看馆藏书目 ↗' : '打开来源页 ↗');
    link.href = entry.url;
    link.target = '_blank';
    link.rel = 'noopener noreferrer';
    citation.append(link);
  }
  detail.append(citation);
  showFacsimiles(entry);
  addConnections('据此取材的游戏事件', events.filter(item => item.evidence.includes(entry.id)).map(item => item.id));
  addConnections('据此取材的游戏人物', people.filter(item => item.evidence.includes(entry.id)).map(item => item.id));
  const terms = termsFor.get(entry.id);
  if (terms) {
    const section = node('section', 'archive-text archive-connections');
    const buttons = node('div');
    for (const name of terms) {
      const button = action(name, 'archive-link');
      button.dataset.glossLaunch = '';
      button.dataset.glossName = name;
      buttons.append(button);
    }
    section.append(node('h4', '', '去星图查词'), buttons);
    detail.append(section);
  }
}

function showPerson(entry) {
  const portraits = {
    顾衡: ['xiangfu', '2'], 老杜: ['xiangfu', '0'], 许三娘: ['xiangfu', '1'],
    叶嫂: ['xiangfu', '3'], 郭二成: ['xiangfu', '4'], 顾石娘: ['xiangfu', '5'],
    唐户书: ['xiangfu', '6'], 赵五: ['xiangfu', '7'], 马守义: ['xiangfu', '8'],
    师爷: ['main', '1'], 王里正: ['main', '4'], 钱掌柜: ['main', '5'], 沈敬之: ['main', '6'],
    裴婆婆: ['west', '0'], 孙禾: ['west', '1'], 急脚: ['support', '2'], 陆县丞: ['lu', '0'],
    方医者: ['county', '0'], 薛委员: ['county', '1'], 何长铲: ['county', '2'],
    郑门军: ['county', '3'], 范司事: ['county', '4'], 卞四: ['county', '5'], 净照: ['county', '6'],
  };
  detail.append(node('p', 'archive-entry-meta', entry.role));
  const profile = node('div', 'archive-profile');
  const art = portraits[entry.name];
  if (art) {
    const portrait = node('span', 'painted-portrait');
    [portrait.dataset.portraitSet, portrait.dataset.portrait] = art;
    portrait.setAttribute('aria-hidden', 'true');
    profile.append(portrait);
  }
  const writing = node('div');
  writing.append(textBlock('此刻想办成的事', entry.goal), textBlock('在剧情中怎么看出来', entry.action));
  profile.append(writing);
  detail.append(profile);
  addConnections('人物关系', entry.links);
  addConnections('登场事件', events.filter(item => item.people.includes(entry.id)).map(item => item.id));
  addConnections('身份与处境取材', entry.evidence);
}

function showEvent(entry) {
  const [start, end] = entry.days;
  const window = start === end ? `第 ${start} 日` : `第 ${start}–${end} 日`;
  detail.append(node('p', 'archive-entry-meta', `${entry.place} · ${window}可遇见`));
  detail.append(image(places[entry.place]));
  detail.append(textBlock('来报', entry.notice), textBlock('如何改编', entry.boundary));
  const path = pathsByCase.get(entry.id);
  if (path) {
    const button = action(`星图 · ${path.title}`, 'archive-link');
    button.dataset.glossLaunch = '';
    button.dataset.glossOpenRoute = path.id;
    button.setAttribute('aria-haspopup', 'dialog');
    detail.append(button);
  }
  addConnections('在场人物', entry.people);
  addConnections('可核对的史料', entry.evidence);
  addConnections('相连案情', entry.links);
}

function renderDetail() {
  detail.replaceChildren();
  const entry = all.get(selected);
  if (!entry) {
    detail.append(node('p', 'archive-empty', '试试地名、人物、原文锚词或编号。'));
    return;
  }
  const kind = { records: '史料', people: '游戏人物', events: '游戏事件' };
  detail.append(node('p', 'archive-kicker', `${entry.id} · ${kind[view]}`));
  const title = node('h3', '', heading(entry));
  title.tabIndex = -1;
  detail.append(title);
  if (view === 'records') showRecord(entry);
  if (view === 'people') showPerson(entry);
  if (view === 'events') showEvent(entry);
  detail.scrollTop = 0;
}

function renderIndex(focus = false) {
  const words = search.value.toLowerCase().trim().split(/\s+/).filter(Boolean);
  const current = views[view].filter(entry => {
    if (view === 'records' && scope.value !== 'all' && entry.scope !== scope.value) return false;
    const text = Object.values(entry).join(' ').toLowerCase();
    return words.every(word => text.includes(word));
  });
  if (!current.some(entry => entry.id === selected)) selected = current[0]?.id;
  list.replaceChildren();
  for (const entry of current) {
    const button = action('', 'archive-index-item');
    button.dataset.archiveEntry = entry.id;
    if (entry.id === selected) button.setAttribute('aria-current', 'true');
    button.append(node('small', '', entry.id), node('b', '', heading(entry)));
    if (entry.place || entry.role) button.append(node('span', '', entry.place || entry.role));
    list.append(button);
  }
  count.textContent = `${current.length} 条`;
  scope.hidden = view !== 'records';
  for (const tab of tabs) tab.setAttribute('aria-pressed', String(tab.dataset.archiveTab === view));
  renderDetail();
  if (focus) detail.querySelector('h3')?.focus({ preventScroll: true });
  list.querySelector('[aria-current]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
}

function switchView(next, id) {
  view = next;
  selected = id;
  search.value = '';
  scope.value = 'all';
  renderIndex(Boolean(id));
}

function openArchive(trigger, id) {
  if (!dialog.open) {
    const clock = document.getElementById('auto-time');
    const glossary = document.getElementById('glossary');
    if (!glossary.open && clock.getAttribute('aria-pressed') === 'true') clock.click();
    openedFrom = trigger;
    dialog.showModal();
  } else if (trigger?.closest('#glossary') && !openedFrom?.closest('#glossary')) {
    document.getElementById('glossary').close();
  }
  if (all.has(id)) switchView(viewFor(id), id);
  else renderIndex();
}

for (const room of readingRooms) {
  const button = action('', 'archive-feature', room.id);
  const label = node('span');
  label.append(node('b', '', room.title), node('small', '', room.credit));
  button.append(image(room.art), label);
  document.getElementById('archive-reading-rooms').append(button);
}

document.addEventListener('click', event => {
  const button = event.target.closest('[data-archive]');
  if (button) {
    openArchive(button, button.dataset.archive);
    return;
  }
  if (!dialog.contains(event.target)) return;
  const tab = event.target.closest('[data-archive-tab]');
  const entry = event.target.closest('[data-archive-entry]');
  if (tab) switchView(tab.dataset.archiveTab);
  if (entry) {
    selected = entry.dataset.archiveEntry;
    list.querySelector('[aria-current]')?.removeAttribute('aria-current');
    entry.setAttribute('aria-current', 'true');
    renderDetail();
    detail.querySelector('h3')?.focus({ preventScroll: true });
  }
});
search.addEventListener('input', () => renderIndex());
scope.addEventListener('change', () => renderIndex());
dialog.querySelector('[data-archive-close]').addEventListener('click', () => dialog.close());
dialog.addEventListener('close', () => {
  openedFrom?.focus({ preventScroll: true });
  openedFrom = undefined;
});
dialog.addEventListener('click', event => {
  const term = event.target.closest('[data-gloss-launch]');
  if (term && openedFrom?.closest('#glossary')) dialog.close();
});

import { events as countyCards, people, provenance } from './catalog-data.js';
import { auditedSources, auditedTerms, records, unindexedPlots } from './source-index.js';
import { pathsByCase, terms as glossaryTerms } from '../glossary/terms.js';
import { documentSources } from '../atlas/atlas.js';
import { eventCardGuide, families, mountStoryMap, storyCards, styles } from './story-map.js';

const dialog = document.getElementById('archive-dialog');
const list = document.getElementById('archive-index');
const detail = document.getElementById('archive-entry');
const search = document.getElementById('archive-search');
const scope = document.getElementById('archive-scope');
const groups = document.getElementById('archive-event-group');
const stylesFilter = document.getElementById('archive-event-style');
const count = document.getElementById('archive-count');
const title = document.getElementById('archive-title');
const references = document.getElementById('archive-references');
const back = dialog.querySelector('[data-archive-back]');
const tabBar = dialog.querySelector('.archive-controls nav');
const tabs = [...dialog.querySelectorAll('[data-archive-tab]')];
const counties = new Map(countyCards.map(card => [card.id, card]));
const events = storyCards.map(card => ({ ...counties.get(card.id), ...card }));
const eventIds = new Set(events.map(entry => entry.id));
const all = new Map([...records, ...people, ...events].map(entry => [entry.id, entry]));
const views = { records, people, events };
const scopes = { local: '道光开封与祥符', regional: '河南地区材料', comparison: '异地史例与制度参照' };
const places = { 堤上: 'river', 衙内: 'papers', 市井: 'market' };
const readingRooms = [
  { id: 'R062', art: 'boat', title: '谁来募船救人', credit: '宣防局与舟人' },
  { id: 'R005', art: 'guard', title: '护城堤为何散工', credit: '民夫与省司库' },
  { id: 'R023', art: 'papers', title: '灾册经谁的手', credit: '户书、保正与甲长' },
];

const termsFor = new Map();
for (const [term, { reviews }] of Object.entries(auditedTerms)) {
  for (const ref of reviews) termsFor.set(ref.id, [...(termsFor.get(ref.id) || []), term]);
}
const viewFor = id => eventIds.has(id) ? 'events' : id.startsWith('P') ? 'people' : 'records';
const isPlot = page => page === 'map' || page === 'events';
const pageNames = { map: '因果图', events: '事件卡', records: '史料条目', people: '人物小传', references: '取材旁引' };
const heading = entry => entry.name || entry.anchor || entry.title;
let view = 'records';
let selected = 'R062';
let openedFrom;
let storyAnchor;
let missingId;
let readingTerm;
const readingHistory = [];
const storyMap = mountStoryMap(document.getElementById('archive-story-map'), id => switchView('events', id));
for (const group of families.values()) groups.add(new Option(group.title, group.id));
for (const [value, [label]] of Object.entries(styles)) stylesFilter.add(new Option(label, value));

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

const externalUrl = url => /^https?:\/\//.test(url || '');
function externalLink(label, url) {
  const link = node('a', 'archive-link', label);
  link.href = url;
  link.target = '_blank';
  link.rel = 'noopener noreferrer';
  return link;
}

function comparableUrl(url) {
  return decodeURI(url).replace('/zh/book/', '/book/').split('#')[0].replace(/\/$/, '');
}

function renderReferences() {
  const atlas = node('section', 'archive-reference-group');
  atlas.append(node('h3', '', '祥符舆图的底本与研究'),
    node('p', '', '馆藏原图、地方志和水报研究用于读图。游戏线路和行程另有设定。'));
  const atlasList = node('ul');
  for (const [label, url] of documentSources) {
    const item = node('li');
    item.append(externalLink(label + ' ↗', url));
    atlasList.append(item);
  }
  const local = node('p', 'archive-reference-local');
  local.append('地图涉及的奏报可在志内查：');
  for (const [id, label] of [['H08', '上游来水'], ['H03', '南门冲漏'], ['H02', '三十一堡漫顶']]) {
    local.append(action(label, 'archive-link', id));
  }
  atlas.append(atlasList, local);

  const indexed = new Set([...auditedSources.values()].flatMap(source => [source.url, source.catalogUrl])
    .filter(externalUrl).map(comparableUrl));
  const byUrl = new Map();
  for (const term of glossaryTerms) {
    const { url } = term.source;
    if (!externalUrl(url) || indexed.has(comparableUrl(url))) continue;
    const key = decodeURI(url);
    if (!byUrl.has(key)) byUrl.set(key, { url, terms: [] });
    byUrl.get(key).terms.push(term);
  }
  const terms = node('section', 'archive-reference-group');
  terms.append(node('h3', '', '河防星图的原有旁引'),
    node('p', '', '以下链接保留星图原有的出处。各条所能支持的释义，以已经对读的编号史料和词条说明为准。'));
  const termList = node('ul');
  for (const { url, terms } of byUrl.values()) {
    const item = node('li');
    const label = terms.map(term => term.name).join('、');
    const notes = [...new Set(terms.map(term => term.source.citation))].filter(Boolean);
    item.append(externalLink(label + ' · 核对出处 ↗', url), node('p', 'archive-muted', notes.join(' / ')));
    termList.append(item);
  }
  terms.append(termList);

  const plotNotes = node('section', 'archive-reference-group');
  plotNotes.append(node('h3', '', '剧情中的原题引与背景'),
    node('p', '', '这些出处记在旧剧情稿里。下列取材说明标出已能读到的背景及仍待定位之处。'));
  const plotList = node('ul');
  for (const [id, citation] of Object.entries(unindexedPlots)) {
    if (!citation.credit || !eventIds.has(id)) continue;
    const item = node('li');
    const status = citation.status.replace(/^纯拟构｜/, '');
    item.append(action(heading(all.get(id)), 'archive-link', id),
      node('p', 'archive-muted', status.includes(citation.credit) ? status : citation.credit + ' · ' + status));
    plotList.append(item);
  }
  plotNotes.append(plotList);
  references.replaceChildren(atlas, terms, plotNotes);
  count.textContent = `舆图 ${documentSources.length} 项 · 词条 ${byUrl.size} 项 · 剧情 ${plotList.childElementCount} 项`;
}

function image(art) {
  const picture = node('img', 'archive-illustration');
  picture.src = art === 'stakes' ? './assets/art/broken-stakes.webp' : art === 'gate' ? './assets/art/south-gate.webp'
    : art === 'westwall' ? './assets/art/folio/westwall-impact.jpg' : `./assets/art/folio/${art}.webp`;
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
    const label = eventIds.has(entry.id) ? heading(entry) : `${entry.id} · ${heading(entry)}`;
    buttons.append(action(label, 'archive-link', entry.id));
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
  const source = auditedSources.get(entry.id);
  const meta = [entry.year, entry.era, entry.place].filter(Boolean).join(' · ');
  detail.append(node('p', 'archive-entry-meta', [meta, entry.category].filter(Boolean).join(' / ')));
  const ref = auditedTerms[readingTerm]?.reviews.find(ref => ref.id === entry.id);
  if (ref) {
    const focus = textBlock(`${ref.role} · ${readingTerm}`, ref.note);
    focus.classList.add('archive-term-proof');
    if (ref.wordContext) focus.append(node('small', 'archive-muted', ref.wordContext.position),
      node('blockquote', 'archive-quote', ref.wordContext.text));
    detail.append(focus);
  }
  if (entry.anchor) detail.append(node('blockquote', 'archive-quote', `「${entry.anchor}」`));
  if (source?.readingFact?.fact) detail.append(textBlock('原文可说明什么', source.readingFact.fact));
  if (entry.actor) {
    detail.append(textBlock('当事方', `${entry.actor} ↔ ${entry.other}`));
    const spread = node('div', 'archive-spread');
    spread.append(textBlock('行动与压力', entry.action), textBlock('回应与结果', entry.response));
    detail.append(spread);
  }
  detail.append(textBlock('证据边界', source?.boundary || entry.boundary));
  const citation = node('section', 'archive-text archive-citation');
  citation.append(
    node('h4', '', '如何核对'),
    node('p', '', source?.docTitle || entry.title),
    node('p', '', source?.locator || entry.locator),
    node('small', 'archive-muted', [source?.status || entry.access, entry.code, entry.actor ? provenance.workbook : ''].filter(Boolean).join(' · ')),
  );
  if (source?.query) citation.append(node('p', '', `定位词 · ${source.query}`));
  const url = source?.url || source?.catalogUrl || entry.url;
  if (externalUrl(url)) {
    const label = url.includes('ci.nii.ac.jp') ? '查看馆藏书目 ↗'
      : url.includes('shidianguji.com') ? '打开识典对应篇卷 ↗' : '打开来源页 ↗';
    citation.append(externalLink(label, url));
  }
  detail.append(citation);
  if (source?.excerpts.length && !entry.facsimiles?.length) {
    const excerpts = node('details', 'archive-text archive-excerpts');
    excerpts.append(node('summary', '', '读原文节录'));
    for (const part of source.excerpts) {
      excerpts.append(node('small', 'archive-muted', part.position),
        node('blockquote', 'archive-quote', part.text));
    }
    detail.append(excerpts);
  }
  showFacsimiles(entry);
  addConnections('参照这条史料的事件卡', events.filter(item => item.evidence.includes(entry.id)).map(item => item.id));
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
    section.append(node('h4', '', '河防星图中的相关词'), buttons);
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
  const [style, reason] = styles[entry.style];
  detail.append(node('p', 'archive-entry-meta', [families.get(entry.family).title, entry.place,
    entry.main ? '' : '补充记录'].filter(Boolean).join(' · ')));
  const format = node('div', 'archive-card-style');
  format.dataset.style = entry.style;
  format.append(node('strong', '', style), node('span', '', reason));
  detail.append(format);
  if (entry.style === 'field' || entry.style === 'chapter') {
    const picture = image(entry.id === 'E01' ? 'stakes' : entry.art || places[entry.place] || 'river');
    picture.classList.add('archive-event-picture');
    const figure = node('figure', 'archive-event-figure');
    figure.append(picture, node('figcaption', '', '剧情绘景'));
    detail.append(figure);
  }
  if (entry.notice) detail.append(textBlock('发生了什么', entry.notice));
  if (entry.excerpt) {
    const extract = node('figure', 'archive-card-excerpt');
    extract.dataset.style = entry.style;
    extract.append(node('figcaption', '', entry.excerpt[0]),
      node(entry.style === 'voices' ? 'blockquote' : 'p', '', entry.excerpt[1]));
    detail.append(extract);
  }
  if (entry.decision) detail.append(textBlock('此刻的取舍', entry.decision));
  const mapButton = action('看这幕的前后剧情', 'archive-link');
  mapButton.dataset.storyMap = entry.id;
  detail.append(mapButton);
  if (entry.uses.length) {
    const fold = node('details', 'archive-text');
    fold.append(node('summary', '', '查看本幕选项与后果'));
    const items = node('ul', 'archive-event-choices');
    for (const option of entry.uses) {
      const li = node('li');
      if (option.label) li.append(node('b', '', option.label));
      li.append(node('p', '', option.result));
      items.append(li);
    }
    fold.append(items);
    detail.append(fold);
  }
  if (entry.window[1] || entry.boundary) {
    const notes = node('details', 'archive-text');
    notes.append(node('summary', '', '查阅出场与取材说明'));
    if (entry.window[1]) notes.append(textBlock(entry.window[0], entry.window[1]));
    if (entry.boundary) notes.append(textBlock('如何改编', entry.boundary));
    detail.append(notes);
  }
  const path = pathsByCase.get(entry.id);
  if (path) {
    const button = action(`查词 · ${path.title}`, 'archive-link');
    button.dataset.glossLaunch = '';
    button.dataset.glossOpenRoute = path.id;
    button.setAttribute('aria-haspopup', 'dialog');
    detail.append(button);
  }
  addConnections('在场人物', entry.people || []);
  if (entry.evidence.length) addConnections('本幕参照的史料', entry.evidence);
  else {
    const citation = unindexedPlots[entry.id];
    const status = citation?.status?.replace(/^纯拟构｜/, '');
    detail.append(textBlock(citation?.credit ? '旧稿题引与背景' : '取材状态',
      status || '这幕目前没有可定位的编号史料。'));
  }
}

function renderDetail() {
  detail.replaceChildren();
  if (missingId) {
    detail.append(node('p', 'archive-empty', `出处 ${missingId} 尚未在这册中定位。`));
    return;
  }
  const entry = all.get(selected);
  if (!entry) {
    detail.append(node('p', 'archive-empty', '试试地名、人物、原文锚词或编号。'));
    return;
  }
  const kind = { records: '史料', people: '游戏人物', events: '游戏事件' };
  const stamp = node('p', 'archive-kicker', `${entry.id} · ${kind[view]}`);
  const material = view === 'records' && auditedSources.get(entry.id)?.materialLabel;
  if (material) stamp.append(node('span', 'archive-material', material));
  detail.append(stamp);
  const title = node('h3', '', heading(entry));
  title.tabIndex = -1;
  detail.append(title);
  if (view === 'records') showRecord(entry);
  if (view === 'people') showPerson(entry);
  if (view === 'events') showEvent(entry);
  detail.scrollTop = 0;
}

function renderIndex(focus = false) {
  const showStars = view === 'map';
  const showReferences = view === 'references';
  const plot = isPlot(view);
  dialog.dataset.view = view;
  title.textContent = plot ? '剧情星图' : '史料志';
  tabBar.setAttribute('aria-label', plot ? '剧情星图视图' : '史料志分卷');
  back.hidden = !readingHistory.length;
  if (readingHistory.length) back.textContent = '返回' + pageNames[readingHistory.at(-1).view];
  document.getElementById('archive-story-map').hidden = !showStars;
  references.hidden = !showReferences;
  dialog.querySelector('.archive-body').hidden = showStars || showReferences;
  document.getElementById('archive-reading-rooms').hidden = view !== 'records';
  search.hidden = showStars || showReferences;
  scope.hidden = view !== 'records';
  groups.hidden = stylesFilter.hidden = view !== 'events';
  for (const tab of tabs) {
    tab.hidden = isPlot(tab.dataset.archiveTab) !== plot;
    tab.setAttribute('aria-pressed', String(tab.dataset.archiveTab === view));
  }
  if (showStars) {
    count.textContent = '';
    storyMap.open(storyAnchor);
    storyAnchor = undefined;
    return;
  }
  if (showReferences) {
    renderReferences();
    return;
  }
  const words = search.value.toLowerCase().trim().split(/\s+/).filter(Boolean);
  const current = views[view].filter(entry => {
    if (view === 'records' && scope.value !== 'all' && (entry.scope || 'comparison') !== scope.value) return false;
    if (view === 'events' && ((groups.value && entry.family !== groups.value) || (stylesFilter.value && entry.style !== stylesFilter.value))) return false;
    const source = view === 'records' ? auditedSources.get(entry.id) : null;
    const text = [Object.values(entry).join(' '), families.get(entry.family)?.title,
      styles[entry.style]?.[0], source?.docTitle, source?.locator, source?.query].join(' ').toLowerCase();
    return words.every(word => text.includes(word));
  });
  if (!missingId && !current.some(entry => entry.id === selected)) selected = current[0]?.id;
  list.replaceChildren();
  if (view === 'events') {
    const guide = eventCardGuide();
    const normal = events.filter(entry => entry.main).length;
    guide.append(node('p', '', `目录收录 ${normal} 幕正局剧情与 ${events.length - normal} 条开场、试演、联呈和结局记录。`));
    list.append(guide);
  }
  for (const entry of current) {
    const button = action('', 'archive-index-item');
    button.dataset.archiveEntry = entry.id;
    if (entry.id === selected) button.setAttribute('aria-current', 'true');
    button.append(node('small', '', view === 'events' ? styles[entry.style][0] : entry.id), node('b', '', heading(entry)));
    if (entry.family || entry.place || entry.role) button.append(node('span', '', families.get(entry.family)?.title || entry.place || entry.role));
    list.append(button);
  }
  count.textContent = view === 'events' ? `${current.length} 张事件卡` : `${current.length} 条`;
  renderDetail();
  if (focus) detail.querySelector('h3')?.focus({ preventScroll: true });
  list.querySelector('[aria-current]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
}

function switchView(next, id, term) {
  view = next;
  selected = id;
  readingTerm = term;
  missingId = id && next === 'records' && !all.has(id) ? id : undefined;
  search.value = '';
  scope.value = 'all';
  groups.value = '';
  stylesFilter.value = '';
  if (next === 'map') storyAnchor = id;
  renderIndex(Boolean(id));
}

function openArchive(trigger, next, id) {
  if (!dialog.open) {
    const clock = document.getElementById('auto-time');
    const glossary = document.getElementById('glossary');
    if (!glossary.open && clock.getAttribute('aria-pressed') === 'true') clock.click();
    openedFrom = trigger;
    readingHistory.length = 0;
    dialog.showModal();
  } else {
    if (trigger?.closest('#glossary') && !openedFrom?.closest('#glossary')) {
      document.getElementById('glossary').close();
    }
    if (isPlot(view) !== isPlot(next)) {
      readingHistory.push({
        view, id: missingId || selected, readingTerm, search: search.value, scope: scope.value,
        group: groups.value, style: stylesFilter.value, indexTop: list.scrollTop, detailTop: detail.scrollTop,
        referencesTop: references.scrollTop, openDetails: [...detail.querySelectorAll('details')].map(fold => fold.open),
      });
    }
  }
  switchView(next, id, trigger?.dataset.archiveTerm);
}

for (const room of readingRooms) {
  const button = action('', 'archive-feature', room.id);
  const label = node('span');
  label.append(node('b', '', room.title), node('small', '', room.credit));
  button.append(image(room.art), label);
  document.getElementById('archive-reading-rooms').append(button);
}

document.addEventListener('click', event => {
  const plot = event.target.closest('[data-story-map]');
  if (plot) {
    openArchive(plot, 'map', plot.dataset.storyMap);
    return;
  }
  const button = event.target.closest('[data-archive]');
  if (button) {
    const id = button.dataset.archive;
    openArchive(button, all.has(id) ? viewFor(id) : 'records', id || 'R062');
    return;
  }
  if (!dialog.contains(event.target)) return;
  const tab = event.target.closest('[data-archive-tab]');
  const entry = event.target.closest('[data-archive-entry]');
  if (tab) switchView(tab.dataset.archiveTab);
  if (entry) {
    missingId = undefined;
    readingTerm = undefined;
    selected = entry.dataset.archiveEntry;
    list.querySelector('[aria-current]')?.removeAttribute('aria-current');
    entry.setAttribute('aria-current', 'true');
    renderDetail();
    detail.querySelector('h3')?.focus({ preventScroll: true });
  }
});
back.addEventListener('click', () => {
  const page = readingHistory.pop();
  if (!page) return;
  view = page.view;
  selected = page.id;
  readingTerm = page.readingTerm;
  missingId = page.id && view === 'records' && !all.has(page.id) ? page.id : undefined;
  search.value = page.search;
  scope.value = page.scope;
  groups.value = page.group;
  stylesFilter.value = page.style;
  renderIndex(true);
  detail.querySelectorAll('details').forEach((fold, index) => { fold.open = Boolean(page.openDetails[index]); });
  list.scrollTop = page.indexTop;
  detail.scrollTop = page.detailTop;
  references.scrollTop = page.referencesTop;
  if (view === 'map' || view === 'references') tabBar.querySelector('[aria-pressed="true"]').focus();
});
search.addEventListener('input', () => {
  missingId = undefined;
  renderIndex();
});
scope.addEventListener('change', () => renderIndex());
groups.addEventListener('change', () => renderIndex());
stylesFilter.addEventListener('change', () => renderIndex());
dialog.querySelector('[data-archive-close]').addEventListener('click', () => dialog.close());
dialog.addEventListener('close', () => {
  openedFrom?.focus({ preventScroll: true });
  openedFrom = undefined;
});
dialog.addEventListener('click', event => {
  const term = event.target.closest('[data-gloss-launch]');
  if (term && openedFrom?.closest('#glossary')) dialog.close();
});

import { positionWaterPoint, waterPoints, waterScene } from './flows.js';

const atlas = document.getElementById('atlas');
const title = document.getElementById('atlas-title');
const kicker = document.getElementById('atlas-kicker');
const navigation = document.getElementById('atlas-tabs');
const content = document.getElementById('atlas-content');

const catalog = 'https://www.loc.gov/item/gm71002474/';
const sheet = 'https://commons.wikimedia.org/wiki/File:Liu_sheng_Huang_He_sao_ba_he_dao_quan_tu._LOC_gm71002474-3.jpg';
const documentSources = [
  ['《六省黄河埽坝河道全图》馆藏著录', catalog],
  ['第三幅高清原图与公版说明', sheet],
  ['庄宏忠等《清代志桩及黄河“水报”制度运作初探》', 'https://qsyj.ruc.edu.cn/CN/Y2012/V0/I1/87'],
  ['《续行水金鉴》卷十五 · 沁河、洛河汇入大河', 'https://www.shidianguji.com/zh/book/CADAL02033745/chapter/1l6vtzyf6lrff'],
  ['《清实录·宣宗实录》卷三五五 · 三十一堡', 'https://zh.wikisource.org/zh-hant/宣宗成皇帝實錄/卷355'],
  ['光绪《祥符县志》卷五 · 疆域与南向驿道', 'https://www.shidianguji.com/zh/book/NLG312001066346/chapter/1lg7ykwl4vnea'],
  ['周维强《大工告成》 · 祥符大工与河工图', 'https://www.npm.gov.tw/NewChineseArtDownload.ashx?bid=2950'],
];

const topics = {
  opening: ['签押房案上的河工图', 'xiangfu', 'city'],
  waters: ['两路来水', 'basin'],
  names: ['三十一堡与张家湾', 'county', 'breach'],
  floodtrace: ['三十一堡来水前后', 'county', 'breach'],
  supply: ['从祥符往朱仙镇', 'county', 'town'],
  gate: ['水从哪里进南门', 'county', 'gate'],
  westwall: ['洪势冲向城墙西北角', 'county', 'corner'],
  westlow: ['从西洼回城', 'county', 'lowland'],
};

const westPlaces = {
  corner: ['corner', '城墙西北角', 54.73, 42.1, '三十一堡决口在城西北方向。牛鉴报称，9 月 3 日起主流合成一股，直冲城墙西北角。', '《清代黄河流域洪涝档案史料》1841—21，第 628 页。图中动线突出受冲方位。', 'right'],
  lowland: ['lowland', '西洼 · 剧情地点', 49, 57.5, '西洼是本作设置的城西低地。板道把地势低、积水未退的住处接回城边，水退后才可下田查勘。', '住处与板道为拟构。退水迟、泥沙压田须分别查勘，参照档案 1886—21，第 742 页。', 'below'],
};

const plates = {
  basin: {
    tab: '两路来水',
    caption: '来水方向示意 · 山形为插画',
    alt: '万锦滩的黄河来水从西向东，武陟木栾店所报的沁河来水从北汇入黄河，再向祥符上游河段推进。祥符城在黄河以南。',
    places: [
      ['wan', '陕州万锦滩', '黄河干流上的报水点，今三门峡一带。', '据《清代黄河流域洪涝档案史料》1841—12、13及《清史研究》水报研究表 1。'],
      ['qin', '武陟木栾店', '沁河沿岸的报水点，今焦作武陟一带。', '1841—13 记武陟县报沁河涨水。木栾店据《续行水金鉴》卷十五和《清史研究》水报研究表 1 补注。'],
      ['join', '沁河入黄', '从北来的沁河汇进黄河，两路来水可能叠加。', '据《续行水金鉴》卷十五。位置概化，动画只表示流向。'],
      ['city', '开封府城 · 祥符', '城在黄河南侧，须防上游来水。', '据馆藏第三幅祥符段及《祥符县志》卷五。'],
    ],
  },
  county: {
    tab: '祥符城与南路',
    caption: '读档图 · 北上南下 · 点位示相对方位。虚线为县志所记南向驿道，城形为符号。',
    alt: '方位图。黄河在开封城北，三十一堡在城西北，南门通向朱仙镇所在的南路。',
    places: [
      ['breach', '三十一堡 · 张家湾', 33.55, 33.12, '报灾文书里这两个叫法指向同一处，约在开封府城西北。于 1841 年 8 月 2 日先漫堤冲塌，后续涨水使水流改变。', '据《清实录》卷三五五及《清代黄河流域洪涝档案史料》1841—27，第 629 页。'],
      ['city', '开封府城 · 祥符', 59.09, 50, '祥符县附开封府郭。河工古卷着重描述堤坝与河道，城符只是定位标志。', '据馆藏第三幅祥符段及《祥符县志》卷五。'],
      ['gate', '南薰门 · 南门', 59.09, 58.75, '南薰门在城南。牛鉴报称五门曾堵闭，地势低的南门后来冲漏。抢险局里的柳树埠、北坡、十八位居民和时限属于剧情改编。', '据《祥符县志》卷五及《清代黄河流域洪涝档案史料》1841—14，第 626 页。', 'right'],
      ['town', '朱仙镇', 47.82, 88.33, '从县城南薰门出发，经过芦花堤、仙人庄、老范店，再到朱仙镇一带。《祥符县志》把这条路列为南向驿道。', '据光绪《祥符县志》卷五。游戏里的料船、装货点和脚程为改编。', 'right'],
    ],
  },
  xiangfu: {
    tab: '馆藏原图 · 祥符',
    caption: '美国国会图书馆地图部藏《六省黄河埽坝河道全图》第三幅局部 · 南上北下，西右东左。图钉为本作标注。',
    alt: '道光黄河古卷。开封府祥符县城符在画面上方，浅赭色黄河居中，封邱县城符在下方。',
    original: true,
    places: [
      ['city', '開封府 · 祥符縣', 32.5, 9.1, '原图用同一城符标注开封府和祥符县。城在南岸，所以在这幅南朝上的古图里，城画在河道上方。', '美国国会图书馆地图部藏，索书号 G7822.Y4N22 1825 .L5，第三幅。', 'right'],
      ['works', '原图所绘河工', 43.1, 40.0, '赭黄宽带是黄河，朱褐色线条沿岸延伸，标注堤工与各堡。城旁一带画有多个坝工。原卷可用于认识当地河防与地名，个别坝工的年代仍需与档案互证。', '馆藏目录将全卷系为 1824–1825 年。本作未把所绘的单项工程移作 1841 年开场现场。', 'right'],
      ['feng', '封邱縣', 54.9, 94.6, '原图所写封邱县即今封丘一带。它在祥符对岸，用来辨认两岸。古图城符之间的间距不能换算为现代距离。', '同一馆藏图幅，第三幅。'],
    ],
  },
  wuzhi: {
    tab: '馆藏原图 · 武陟',
    caption: '美国国会图书馆地图部藏，同卷第三幅局部 · 保持原图方向。画面保留荥泽段和对岸的武陟、荥泽汛界标识。',
    alt: '道光古卷的荥泽与武陟河段。河工界标在画面下半部，河道居中。',
    original: true,
    places: [
      ['edge', '武陟 · 荥泽汛界', 40.7, 86.2, '古卷在河防线上写有武陟、荥泽汛界，可用于把武陟放回上游河段。木栾店的报水站位置另据文字史料。', '美国国会图书馆地图部藏，同卷第三幅。', 'right'],
    ],
  },
};

let opener;
let active = 'xiangfu';
let activePoint = '';
let pinsVisible = true;
let storyPoint = '';
let floodTrace = false;
let openedTitle = '';
let traceObserver;

const floodStages = [
  ['overtop', '8月2日 · 漫堤', '三十一堡漫堤，冲塌的这一段还未牵动主流。', 'breach'],
  ['diversion', '8月8日 · 改向', '再涨之后，大溜转入东北大沟，故道下游断流。箭头标来向，沟线未作精确定位。', 'breach'],
  ['corner', '9月3日后 · 逼城', '大溜来逼开封西北城角。箭头连接险情所及方位。', 'corner'],
];

function node(tag, className, text) {
  const element = document.createElement(tag);
  if (className) element.className = className;
  if (text) element.textContent = text;
  if (tag === 'button') element.type = 'button';
  return element;
}

function sourceLinks(entries) {
  const list = node('ul', 'atlas-sources');
  for (const [caption, href] of entries) {
    const li = node('li');
    const anchor = node('a', '', caption);
    anchor.href = href;
    anchor.target = '_blank';
    anchor.rel = 'noopener noreferrer';
    li.append(anchor);
    list.append(li);
  }
  return list;
}

function renderSources() {
  const notes = node('div', 'atlas-method');
  const points = [
    ['原图的年代和读法', '馆藏目录将《六省黄河埽坝河道全图》系于道光四至五年（1824–1825）。本作展示第三幅的两处裁切，未旋转、未描补。全卷为传统河工长卷，南上北下、西右东左。局部坝工与游戏开场的先后仍要另查。'],
    ['两张读档图怎样画', '以清代报水点、沁河入黄、府城与三十一堡的方位、县志的南向驿道为依据。读档图北上南下，河线经过概化。来水图只突出本幕的黄河与沁河，山形为生成插画，动画表示流向。距离、流速与洪水抵达时刻没有从图上推算。'],
    ['档案与剧情', '据《清代黄河流域洪涝档案史料》1841—12、13（第 626–627 页）读上游来水，据 1841—14（第 626 页）读南门冲漏，据 1841—27（第 629 页）读三十一堡漫顶与后续主流改变。第几天送来塘报、开场东堤失桩、柳树埠抢险线路和游戏四段堤为改编。'],
  ];
  for (const [heading, text] of points) notes.append(node('h3', '', heading), node('p', '', text));
  notes.append(sourceLinks(documentSources));
  content.append(notes);
}

function selectPoint(id) {
  const place = (active === 'county' && (id === storyPoint || floodTrace && id === 'corner') ? westPlaces[id] : null)
    || plates[active]?.places.find(item => item[0] === id);
  const side = document.getElementById('atlas-point-detail');
  if (!place || !side) return;
  activePoint = id;
  if (active === 'basin') {
    const citation = node('details', 'water-citation');
    citation.append(node('summary', '', '出处'), node('p', 'atlas-citation', place[3]));
    side.replaceChildren(node('h3', '', place[1]), node('p', '', place[2]), citation);
    side.hidden = false;
  } else {
    side.replaceChildren(node('h3', '', place[1]), node('p', '', place[4]), node('p', 'atlas-citation', place[5]));
  }
  for (const button of content.querySelectorAll('[data-atlas-point]')) {
    button.setAttribute('aria-pressed', String(button.dataset.atlasPoint === id));
  }
}

function renderView(view, point) {
  active = view;
  traceObserver?.disconnect();
  content.replaceChildren();
  for (const button of navigation.children) {
    const key = view === 'county' && floodTrace ? 'water1841' : view;
    button.setAttribute('aria-pressed', String(button.dataset.atlasView === key));
  }
  if (view === 'sources') { renderSources(); return; }
  const plate = plates[view];
  if (view === 'basin') { renderWaterPlate(plate); return; }
  const featured = view === 'county' ? westPlaces[storyPoint] : null;
  const places = view === 'county' && floodTrace
    ? [...plate.places.filter(([id]) => id === 'breach' || id === 'city'), westPlaces.corner]
    : featured ? [featured, ...plate.places.filter(([id]) =>
      storyPoint === 'corner' ? id === 'breach' || id === 'city' : id === 'city' || id === 'gate')] : plate.places;
  const layout = node('div', 'atlas-layout');
  const figure = node('figure', 'atlas-figure');
  const tools = node('div', 'atlas-tools');
  const zoom = node('button', '', '放大图版');
  zoom.setAttribute('aria-pressed', 'false');
  const pins = node('button', '', '图上标注');
  pins.setAttribute('aria-pressed', String(pinsVisible));
  tools.append(zoom, pins);
  if (plate.original) {
    const full = node('a', '', '看完整图幅');
    full.href = sheet;
    full.target = '_blank';
    full.rel = 'noopener noreferrer';
    tools.append(full);
  }
  const scroller = node('div', 'atlas-scroller');
  const canvas = node('div', 'atlas-plate');
  const image = node('img');
  image.src = `./assets/atlas/${view}.webp`;
  image.alt = plate.alt;
  const markerLayer = node('div', 'atlas-markers');
  markerLayer.hidden = !pinsVisible;
  let updateTrace;
  if (view === 'county' && floodTrace) {
    const trace = node('div', 'atlas-flood-line');
    trace.setAttribute('aria-hidden', 'true');
    markerLayer.append(trace);
    updateTrace = () => {
      const source = plate.places.find(([id]) => id === 'breach');
      const target = canvas.dataset.floodStage === 'corner' ? westPlaces.corner
        : canvas.dataset.floodStage === 'diversion' ? [null, null, 50, 18]
          : [null, null, 40, 39];
      const x = canvas.clientWidth * (target[2] - source[2]) / 100;
      const y = canvas.clientHeight * (target[3] - source[3]) / 100;
      trace.style.width = `${Math.hypot(x, y)}px`;
      trace.style.transform = `rotate(${Math.atan2(y, x)}rad)`;
    };
    traceObserver = new ResizeObserver(updateTrace);
    traceObserver.observe(canvas);
  }
  if (featured) {
    const trace = node('div', `atlas-story-trace atlas-story-${storyPoint}`);
    trace.setAttribute('aria-hidden', 'true');
    markerLayer.append(trace);
  }
  for (const [id, caption, x, y, , , align] of places) {
    const marker = node('button', 'atlas-point');
    marker.dataset.atlasPoint = id;
    marker.dataset.align = align || 'above';
    marker.style.left = `${x}%`;
    marker.style.top = `${y}%`;
    marker.append(node('span', '', caption));
    marker.addEventListener('click', () => selectPoint(id));
    markerLayer.append(marker);
  }
  canvas.append(image, markerLayer);
  scroller.append(canvas);
  zoom.addEventListener('click', () => {
    const enlarged = canvas.classList.toggle('enlarged');
    zoom.textContent = enlarged ? '恢复大小' : '放大图版';
    zoom.setAttribute('aria-pressed', String(enlarged));
  });
  pins.addEventListener('click', () => {
    pinsVisible = !pinsVisible;
    markerLayer.hidden = !pinsVisible;
    pins.setAttribute('aria-pressed', String(pinsVisible));
  });
  const caption = storyPoint === 'corner' && featured ? '读档图 · 洪水逼近方向据牛鉴奏折转绘'
    : storyPoint === 'lowland' && featured ? '剧情示意 · 西洼与板道为游戏场景' : plate.caption;
  figure.append(node('figcaption', '', view === 'county' && floodTrace ? '1841年水情读档 · 奏档1841—27、1841—21 · 箭头只示大致方向' : caption), tools);
  if (view === 'county' && floodTrace) {
    const chronology = node('div', 'atlas-chronology');
    chronology.setAttribute('aria-label', '来水时序');
    const description = node('p', 'atlas-phase-note', floodStages[0][2]);
    description.setAttribute('aria-live', 'polite');
    canvas.dataset.floodStage = floodStages[0][0];
    for (const [phase, label, descriptionText, location] of floodStages) {
      const tab = node('button', '', label);
      tab.dataset.stage = phase;
      tab.setAttribute('aria-pressed', String(phase === floodStages[0][0]));
      tab.addEventListener('click', () => {
        canvas.dataset.floodStage = phase;
        updateTrace?.();
        description.textContent = descriptionText;
        for (const child of chronology.children) child.setAttribute('aria-pressed', String(child.dataset.stage === phase));
        selectPoint(location);
      });
      chronology.append(tab);
    }
    figure.append(chronology, description);
  }
  figure.append(scroller);
  const side = node('div', 'atlas-side');
  const key = node('div', 'atlas-place-list');
  for (const [id, caption] of places) {
    const button = node('button', '', caption);
    button.dataset.atlasPoint = id;
    button.addEventListener('click', () => selectPoint(id));
    key.append(button);
  }
  const detail = node('div');
  detail.id = 'atlas-point-detail';
  detail.setAttribute('aria-live', 'polite');
  side.append(key, detail);
  layout.append(figure, side);
  content.append(layout);
  selectPoint(places.some(item => item[0] === point) ? point : places[0][0]);
}

function renderWaterPlate(plate) {
  activePoint = '';
  const figure = node('figure', 'water-figure');
  const scene = waterScene(plate.alt);
  for (const point of waterPoints) {
    const marker = node('button', 'atlas-point water-marker');
    marker.dataset.atlasPoint = point.id;
    marker.setAttribute('aria-pressed', 'false');
    positionWaterPoint(marker, point);
    marker.append(node('span', '', point.name));
    marker.addEventListener('click', () => selectPoint(point.id));
    scene.append(marker);
  }
  const caption = node('figcaption', '', plate.caption);
  const detail = node('div', 'water-detail');
  detail.id = 'atlas-point-detail';
  detail.hidden = true;
  detail.setAttribute('aria-live', 'polite');
  figure.append(scene, caption, detail);
  content.append(figure);
}

for (const [id, plate] of [...Object.entries(plates), ['water1841', { tab: '1841 年水情' }], ['sources', { tab: '如何考据' }]]) {
  const item = node('button', '', plate.tab);
  item.dataset.atlasView = id;
  item.addEventListener('click', () => {
    floodTrace = id === 'water1841';
    if (floodTrace) storyPoint = '';
    title.textContent = floodTrace ? topics.floodtrace[0] : openedTitle;
    renderView(floodTrace ? 'county' : id, floodTrace ? 'breach' : activePoint);
  });
  navigation.append(item);
}

document.addEventListener('click', event => {
  const trigger = event.target.closest('[data-atlas-open]');
  if (!trigger || atlas.open) return;
  const [heading, view, point] = topics[trigger.dataset.atlasOpen] || topics.opening;
  floodTrace = trigger.dataset.atlasOpen === 'floodtrace';
  storyPoint = Object.hasOwn(westPlaces, point) ? point : '';
  for (const timer of document.querySelectorAll('#auto-time[aria-pressed="true"], #gate-flow[aria-pressed="true"]')) timer.click();
  opener = trigger;
  pinsVisible = true;
  openedTitle = heading;
  title.textContent = heading;
  kicker.textContent = '祥符舆图与档案';
  renderView(view, point);
  atlas.showModal();
  atlas.scrollTop = 0;
});

atlas.addEventListener('keydown', event => {
  if (event.key === 'Enter' || event.key === ' ') event.stopPropagation();
});
atlas.addEventListener('close', () => {
  traceObserver?.disconnect();
  opener?.focus({ preventScroll: true });
});

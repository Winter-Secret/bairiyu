import { positionWaterPoint, waterPoints, waterScene } from './flows.js';

const atlas = document.getElementById('atlas');
const title = document.getElementById('atlas-title');
const kicker = document.getElementById('atlas-kicker');
const navigation = document.getElementById('atlas-tabs');
const content = document.getElementById('atlas-content');
const svgNamespace = 'http://www.w3.org/2000/svg';

const catalog = 'https://www.loc.gov/item/gm71002474/';
const sheet = 'https://commons.wikimedia.org/wiki/File:Liu_sheng_Huang_He_sao_ba_he_dao_quan_tu._LOC_gm71002474-3.jpg';
export const documentSources = [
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
  gate: ['南薰门与城外驿道', 'county', 'gate'],
  westwall: ['洪势冲向城墙西北角', 'county', 'corner'],
  westlow: ['从西洼回城', 'county', 'lowland'],
  neighbors: ['祥符与三邻县', 'neighbors', 'city'],
  'county-east': ['陈留与东路', 'neighbors', 'chenliu'],
  'county-north': ['封丘与北岸', 'neighbors', 'fengqiu'],
  'county-west': ['中牟与西路', 'neighbors', 'zhongmou'],
};

const westPlaces = {
  corner: ['corner', '西北城角', 52.7, 39.5, '三十一堡决口在城西北方向。牛鉴报称，9 月 3 日起主流合成一股，直冲城墙西北角。', '《清代黄河流域洪涝档案史料》1841—21，第 628 页。图上标出的是受冲方位。', 'above'],
  lowland: ['lowland', '西洼 · 剧情地点', 39.5, 54.5, '西洼是本作设置的城西低地。板道把地势低、积水未退的住处接回城边，水退后才可下田查勘。', '住处与板道为拟构。退水迟、泥沙压田须分别查勘，参照档案 1886—21，第 742 页。', 'below'],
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
    image: 'county-reading.jpg',
    caption: '方位绘景 · 点位依县志与奏档概化 · 地貌与建筑为绘景',
    alt: '方位图。黄河在开封城北，三十一堡在城西北，南门通向朱仙镇所在的南路。',
    places: [
      ['breach', '三十一堡 · 张家湾', 32.7, 33.4, '报灾文书里的三十一堡和张家湾指向同一处，在开封府城西北。1841 年 8 月 2 日先漫堤冲塌，后续涨水使水流改变。', '同地除见光绪《祥符县志》卷八，还见《清代黄河流域洪涝档案史料》附编第 935 页。漫堤与水流改向另见 1841—27，第 629 页。'],
      ['city', '开封府城 · 祥符', 59.4, 47.5, '祥符县治在开封府城内。黄河在城北，三十一堡位于西北方向。', '据馆藏第三幅祥符段及《祥符县志》卷五。'],
      ['gate', '南薰门 · 南门', 59.6, 58.2, '南薰门是城墙南侧的门，也是南向驿道的起点。牛鉴报称五门曾堵闭，地势低的南门后来冲漏。抢险局里的柳树埠、北坡、十八位居民和时限属于剧情改编。', '据《祥符县志》卷五、卷八及《清代黄河流域洪涝档案史料》1841—14，第 626 页。', 'right'],
      ['town', '朱仙镇', 41.4, 86, '从县城南薰门出发，按县志所载依次经过芦花堤、仙人庄、老范店，再到朱仙镇。游戏里可用这条方向理解粮料从何处来。', '据光绪《祥符县志》卷五。路形与脚程作了概化。', 'right'],
    ],
  },
  neighbors: {
    tab: '邻县方向',
    image: 'neighbors-reading.jpg',
    caption: '邻县方位绘景 · 据《祥符县志》卷五疆域 · 城镇与河形为绘景',
    alt: '以开封府祥符为中心，陈留在东、封丘在北、中牟在西。朱仙镇在府城南面的驿道上。',
    places: [
      ['city', '开封府 · 祥符', 60.2, 53.1, '这里是行文、筹料和发差的起点。图上线条用来辨别往来方向。', '《祥符县志》卷五〈疆域〉。'],
      ['chenliu', '东 · 陈留方向', 83.4, 53.3, '牛鉴奏报说漫水向东，下游陈留等邑可能受淹、路阻报迟；陈留自己的县志也记了当年城被水围。', '《祥符县志》卷五、卷八；《陈留县志》卷三十九。', 'below'],
      ['fengqiu', '北 · 封邱方向', 60.1, 16.9, '封丘在府城北面。游戏中的北岸来函要隔河看方向；封邱县志也记有北河同知驻防和河厅沿革。', '《祥符县志》卷五；《封邱县志》卷五。', 'right'],
      ['zhongmou', '西 · 中牟方向', 17.1, 53.5, '祥符西抵中牟。道光二十一年，中牟知县带长铲夫来协办城西南泄水；二十三年的中牟决口是另一场水灾。', '《祥符县志》卷五、卷八；故宫院藏河工图考释。', 'below'],
    ],
  },
  xiangfu: {
    tab: '馆藏原图 · 祥符',
    caption: '《六省黄河埽坝河道全图》第三幅局部 · 美国国会图书馆藏 · 约 1824–1825 年',
    alt: '道光黄河古卷。开封府祥符县城符在画面上方，浅赭色黄河居中，封邱县城符在下方。',
    original: true,
    places: [
      ['city', '開封府 · 祥符縣', 32.5, 9.1, '图上两个地名共用一个城符。县志记祥符为附郭县，意思是县治设在开封府城内。游戏里，知县就在这里接来报、发差。', '馆藏第三幅，《祥符县志》卷五〈疆域〉。', 'right'],
      ['works', '堤坝与河堡', 43.1, 40.0, '看朱褐色细线旁的堤工和「某堡」地名。中间浅赭色的宽带是黄河。来报里若提到某一堡，可沿堤寻找它大致在哪一段。', '馆藏第三幅。1841 年哪一段先漫决，需对读当年奏报。', 'right'],
      ['feng', '封邱縣', 54.9, 94.6, '「封邱」是原图写法，今作封丘。它在祥符北面，因原图南朝上，县城画在黄河下方。从这里可以辨认北岸的邻县。', '馆藏第三幅，《祥符县志》卷五〈疆域〉。'],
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

const originalReadings = {
  xiangfu: {
    city: { summary: '府县同城', next: ['county', 'city', '看城与南路'] },
    works: { summary: '沿河堤线和堡名', next: ['water1841', 'breach', '看 1841 年来水'] },
    feng: { summary: '北岸邻县', next: ['neighbors', 'fengqiu', '看封丘的方位'] },
  },
  wuzhi: {
    edge: { summary: '两处河防的管守界线', next: ['basin', 'qin', '看沁河来水'] },
  },
};

let opener;
let active = 'xiangfu';
let activePoint = '';
let pinsVisible = true;
let storyPoint = '';
let floodTrace = false;
let openingTopic = '';

const mapPurposes = {
  basin: ['报水从哪来', '沿赭色黄河和青色沁河找到汇流处，再看两路来水怎样接近祥符。'],
  county: ['认城门、险段和运粮方向', '先认城北的黄河，再找城西北的三十一堡和南薰门外通往朱仙镇的驿道。'],
  gate: ['南门为何是抢险要点', '先找南墙上的门。城外人从这里进出，堵门与接人的先后要回到抢险现场权衡。'],
  supply: ['粮料从城南何处来', '沿南向驿道认朱仙镇和南薰门的方位。此图据县志标驿道，情节中的舟运靠点须另行查验。'],
  names: ['来报里的张家湾在哪里', '先点三十一堡图钉，认出它在府城西北的河堤上，再看 1841 年的来水变化。'],
  water1841: ['看水势如何从堤段转到府城', '依次切换三个日期，比较局部溢水、主流转向和西北城角受冲。箭头表示方向。'],
  corner: ['这次水打到哪段城墙', '从三十一堡往城西北角看。准备抢险时要分清决口处和受到水冲的城墙。'],
  lowland: ['低地居民从哪边回城', '青色范围标出剧情中的西洼，虚线提示接应方向。'],
  neighbors: ['这封信从哪边来', '以祥符为中心，比较陈留东路、封丘北岸和中牟西路。点县名可看本作取材的往来背景。'],
};

function showMapPurpose(view) {
  const caseTopic = view === 'county' && ['gate', 'supply', 'names'].includes(openingTopic) ? openingTopic : view;
  const key = view === 'county' ? (floodTrace ? 'water1841' : storyPoint || caseTopic) : view;
  const purpose = mapPurposes[key];
  if (!purpose) return;
  const guide = node('section', 'atlas-purpose');
  guide.append(node('h3', '', purpose[0]), node('p', '', purpose[1]));
  content.append(guide);
}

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
    ['档案与剧情', '据《清代黄河流域洪涝档案史料》1841—12、13（第 626 页）读上游来水，据 1841—14（第 626 页）读南门冲漏，据 1841—27（第 629 页）读三十一堡漫顶与后续主流改变。第几天送来塘报、开场东堤失桩、柳树埠抢险线路和游戏四段堤为改编。'],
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
  const canvas = content.querySelector('.atlas-plate');
  if (canvas) canvas.dataset.activePoint = id;
  const isBasin = active === 'basin';
  const citation = node('details', 'atlas-point-source');
  citation.append(node('summary', '', '出处与读图边界'), node('p', 'atlas-citation', place[isBasin ? 3 : 5]));
  if (plates[active].original) {
    citation.append(sourceLinks([['核对馆藏图第三幅', sheet]]));
  } else if (active === 'county' && ['city', 'gate', 'town'].includes(id)) {
    citation.append(sourceLinks([['《祥符县志》卷五 · 疆域与南向驿道', 'https://www.shidianguji.com/zh/book/NLG312001066346/chapter/1lg7ykwl4vnea']]));
  } else if (active === 'county' && id === 'breach') {
    citation.append(sourceLinks([['《清实录·宣宗实录》卷三五五', 'https://zh.wikisource.org/zh-hans/宣宗成皇帝实录/卷355']]));
  }
  side.replaceChildren(node('h3', '', place[1]), node('p', '', place[isBasin ? 2 : 4]));
  const next = originalReadings[active]?.[id]?.next;
  if (next) {
    const [view, point, label] = next;
    const button = node('button', 'atlas-read-next', label);
    button.addEventListener('click', () => switchView(view, point));
    side.append(button);
  }
  side.append(citation);
  for (const button of content.querySelectorAll('[data-atlas-point]')) {
    button.setAttribute('aria-pressed', String(button.dataset.atlasPoint === id));
  }
}

function chooseMapPoint(id) {
  selectPoint(id);
  const detail = document.getElementById('atlas-point-detail');
  const top = atlas.querySelector('.atlas-head').getBoundingClientRect().bottom;
  const bottom = atlas.getBoundingClientRect().bottom;
  const reading = detail.querySelector('h3')?.getBoundingClientRect();
  if (reading && (reading.top < top || reading.bottom > bottom)) {
    detail.scrollIntoView({ block: 'nearest' });
  }
}

function addPinNumber(element, number) {
  const mark = node('b', 'atlas-pin-number', String(number));
  mark.setAttribute('aria-hidden', 'true');
  element.append(mark);
}

function revealSelectedPin() {
  const scroller = content.querySelector('.atlas-scroller');
  const marker = content.querySelector('.atlas-point[aria-pressed="true"]');
  if (!scroller || !marker?.getClientRects().length) return;
  const frame = scroller.getBoundingClientRect();
  const spot = marker.getBoundingClientRect();
  if (spot.left < frame.left || spot.right > frame.right || spot.top < frame.top || spot.bottom > frame.bottom) {
    scroller.scrollTo({
      left: scroller.scrollLeft + spot.left - frame.left - (frame.width - spot.width) / 2,
      top: scroller.scrollTop + spot.top - frame.top - (frame.height - spot.height) / 2,
    });
  }
}

function pointReader(places) {
  const side = node('aside', 'atlas-side');
  const key = node('div', 'atlas-place-list');
  const readings = originalReadings[active];
  key.setAttribute('role', 'group');
  key.setAttribute('aria-label', '可在图上对照的地点');
  places.forEach(([id, caption], index) => {
    const button = node('button');
    button.dataset.atlasPoint = id;
    if (readings) addPinNumber(button, index + 1);
    const label = node('span');
    label.append(node('strong', '', caption));
    if (readings) label.append(node('small', '', readings[id].summary));
    button.append(label);
    button.addEventListener('click', () => {
      selectPoint(id);
      revealSelectedPin();
    });
    key.append(button);
  });
  const detail = node('div');
  detail.id = 'atlas-point-detail';
  detail.setAttribute('aria-live', 'polite');
  side.append(node('h3', 'atlas-reader-title', '图钉导读'), key, detail);
  return side;
}

function addMapKey(figure, entries) {
  const key = node('ul', 'atlas-map-key');
  key.setAttribute('aria-label', '读图图例');
  for (const [color, label] of entries) {
    const item = node('li', '', label);
    item.dataset.symbol = color;
    key.append(item);
  }
  figure.append(key);
}

function svg(name, attributes) {
  const element = document.createElementNS(svgNamespace, name);
  for (const [key, value] of Object.entries(attributes)) element.setAttribute(key, value);
  return element;
}

const postRoad = 'M59.6 58.2C59 63 61 64.5 56 67.3S54.5 72.7 52.6 74S46.2 77.2 45.5 81.1L43.8 84L41.4 86';
const floodToCorner = 'M32.7 33.4Q41 37 46 37T52.7 39.5';
const lowlandPath = 'M39.5 54.5Q45 60.5 52.7 54';

// Same map geometry as the full plate, with a viewport chosen for the case.
const countyPreviews = {
  gate: { frame: '382 185 380 177', path: postRoad, pins: [['gate', '南门', 14, 12]] },
  names: { frame: '239 91 425 198', pins: [['breach', '三十一堡', -3, -21], ['city', '祥符', -23, 46]] },
  floodtrace: { frame: '237 85 425 198', path: floodToCorner, pins: [['breach', '三十一堡', -3, -21], ['corner', '西北角', 5, -21]], flow: true },
  westwall: { frame: '250 82 425 198', path: floodToCorner, pins: [['breach', '来水', -20, -21], ['corner', '西北角', 5, -21]], flow: true },
  supply: { frame: '319 207 430 200', path: postRoad, pins: [['gate', '南门', 15, 4], ['town', '朱仙镇', -50, -18]] },
  westlow: { frame: '302 149 400 186', path: lowlandPath, pins: [['lowland', '西洼', -18, -18], ['city', '祥符', -17, -19]] },
};

customElements.define('county-map-preview', class extends HTMLElement {
  connectedCallback() {
    const entry = countyPreviews[this.dataset.topic];
    if (!entry || this.firstChild) return;
    const county = plates.county;
    const plate = svg('svg', { viewBox: entry.frame, focusable: 'false' });
    plate.append(svg('image', { href: './assets/atlas/' + county.image, width: 1000, height: 444, preserveAspectRatio: 'none' }));
    if (entry.path) {
      const layer = svg('svg', { viewBox: '0 0 100 100', width: 1000, height: 444, preserveAspectRatio: 'none' });
      layer.append(
        svg('path', { class: 'preview-path-outline', d: entry.path }),
        svg('path', { class: entry.flow ? 'preview-path preview-flow' : 'preview-path', d: entry.path }),
      );
      plate.append(layer);
      if (entry.flow) {
        const arrow = 'M451 158l11 7-12 5';
        plate.append(
          svg('path', { class: 'preview-path-outline', d: arrow }),
          svg('path', { class: 'preview-path preview-flow-head', d: arrow }),
        );
      }
    }
    for (const [id, label, dx, dy] of entry.pins) {
      const [, , x, y] = westPlaces[id] || county.places.find(place => place[0] === id);
      plate.append(svg('circle', { class: 'preview-pin', cx: x * 10, cy: y * 4.44, r: 9 }));
      const text = svg('text', { x: x * 10 + dx, y: y * 4.44 + dy, class: 'preview-label' });
      text.textContent = label;
      plate.append(text);
    }
    this.append(plate);
  }
});

function mapArtwork(view, places) {
  const lines = svg('svg', { class: 'atlas-annotations', viewBox: '0 0 100 100', preserveAspectRatio: 'none', 'aria-hidden': 'true' });
  if (view === 'neighbors') {
    const [, , cityX, cityY] = places[0];
    for (const [id, , x, y] of places.slice(1)) {
      lines.append(svg('path', { class: 'atlas-contact-line', 'data-contact': id, d: 'M'+cityX+' '+cityY+'L'+x+' '+y }));
    }
    return lines;
  }
  if (view !== 'county') return null;
  if (floodTrace || storyPoint === 'corner') {
    const arrow = svg('marker', { id: 'atlas-water-head', viewBox: '0 0 10 10', refX: 8, refY: 5, markerWidth: 4, markerHeight: 4, orient: 'auto' });
    arrow.append(svg('path', { d: 'M0 0L10 5L0 10Z', fill: '#fff2c6' }));
    const defs = svg('defs', {});
    defs.append(arrow);
    lines.append(defs);
    const movements = [
      ['overtop', 'M32.7 33.4Q33 38 36.5 43'],
      ['diversion', 'M32.7 33.4Q38 29 43 25T51 17'],
      ['corner', floodToCorner],
    ];
    for (const [phase, d] of movements) {
      if (floodTrace || phase === 'corner') {
        lines.append(svg('path', { class: 'atlas-flood-track', 'data-phase': phase, d, 'marker-end': 'url(#atlas-water-head)' }));
      }
    }
  } else if (storyPoint === 'lowland') {
    lines.append(
      svg('ellipse', { class: 'atlas-lowland-area', cx: 39.5, cy: 54.5, rx: 6, ry: 7 }),
      svg('path', { class: 'atlas-relief-route', d: lowlandPath }),
    );
  } else {
    lines.append(svg('path', { class: 'atlas-post-road', d: postRoad }));
  }
  return lines;
}

function renderView(view, point) {
  active = view;
  content.replaceChildren();
  content.dataset.atlasPlate = view;
  for (const button of navigation.children) {
    const key = view === 'county' && floodTrace ? 'water1841' : view;
    button.setAttribute('aria-pressed', String(button.dataset.atlasView === key));
  }
  if (view === 'sources') { renderSources(); return; }
  showMapPurpose(view);
  const plate = plates[view];
  if (view === 'basin') { renderWaterPlate(plate, point); return; }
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
  const pins = node('button', '', '显示图钉');
  pins.setAttribute('aria-pressed', String(pinsVisible));
  tools.append(zoom, pins);
  if (plate.original) {
    const full = node('a', '', '看完整图幅');
    full.href = sheet;
    full.target = '_blank';
    full.rel = 'noopener noreferrer';
    tools.append(full);
  } else if (view === 'county' && (openingTopic === 'supply' || storyPoint === 'corner')) {
    const original = node('button', '', '对照馆藏祥符图');
    original.addEventListener('click', () => switchView('xiangfu', 'city'));
    tools.append(original);
  }
  const scroller = node('div', 'atlas-scroller');
  const canvas = node('div', 'atlas-plate');
  const image = node('img');
  image.src = `./assets/atlas/${plate.image || view + '.webp'}`;
  image.alt = plate.alt;
  const markerLayer = node('div', 'atlas-markers');
  markerLayer.hidden = !pinsVisible;
  for (const [index, [id, caption, x, y, , , align]] of places.entries()) {
    const marker = node('button', 'atlas-point');
    marker.dataset.atlasPoint = id;
    marker.dataset.align = id === 'city' && (floodTrace || storyPoint === 'corner') ? 'below' : align || 'above';
    marker.style.left = `${x}%`;
    marker.style.top = `${y}%`;
    if (plate.original) addPinNumber(marker, index + 1);
    marker.append(node('span', '', caption));
    marker.addEventListener('click', () => chooseMapPoint(id));
    markerLayer.append(marker);
  }
  canvas.append(image);
  const artwork = mapArtwork(view, places);
  if (artwork) canvas.append(artwork);
  canvas.append(markerLayer);
  scroller.append(canvas);
  zoom.addEventListener('click', () => {
    const enlarged = canvas.classList.toggle('enlarged');
    zoom.textContent = enlarged ? '恢复大小' : '放大图版';
    zoom.setAttribute('aria-pressed', String(enlarged));
    revealSelectedPin();
  });
  pins.addEventListener('click', () => {
    pinsVisible = !pinsVisible;
    markerLayer.hidden = !pinsVisible;
    pins.setAttribute('aria-pressed', String(pinsVisible));
  });
  const caption = storyPoint === 'corner' && featured ? '读档图 · 洪水逼近方向据牛鉴奏折转绘'
    : storyPoint === 'lowland' && featured ? '剧情示意 · 西洼与板道为游戏场景' : plate.caption;
  figure.append(node('figcaption', '', view === 'county' && floodTrace ? '1841年水情读档 · 奏档1841—27、1841—21 · 箭头只示大致方向' : caption), tools);
  if (plate.original) {
    addMapKey(figure, [['direction', '南 ↑　北 ↓　东 ←　西 →'], ['pin', '图钉为游戏标注']]);
  } else if (view === 'neighbors') {
    addMapKey(figure, [['direction', '北 ↑'], ['dash', '虚线指往来方向']]);
  } else if (floodTrace || featured) {
    addMapKey(figure, [['direction', '北 ↑'], ['flow', floodTrace || storyPoint === 'corner' ? '箭头指来水方向' : '青色圈示西洼低地']]);
  } else {
    addMapKey(figure, [['direction', '北 ↑'], ['yellow', '赭色水面 · 黄河'], ['dash', '浅色虚线 · 南向驿道']]);
  }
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
        description.textContent = descriptionText;
        for (const child of chronology.children) child.setAttribute('aria-pressed', String(child.dataset.stage === phase));
        selectPoint(location);
      });
      chronology.append(tab);
    }
    figure.append(chronology, description);
  }
  if (view === 'county' && !floodTrace && !featured) {
    figure.append(node('p', 'atlas-itinerary', '县志记载的站序　南薰门 → 芦花堤 → 仙人庄 → 老范店 → 朱仙镇'));
  }
  figure.append(scroller);
  layout.append(pointReader(places), figure);
  content.append(layout);
  selectPoint(places.some(item => item[0] === point) ? point : places[0][0]);
}

function renderWaterPlate(plate, initialPoint) {
  const layout = node('div', 'atlas-layout');
  const figure = node('figure', 'atlas-figure water-figure');
  const scene = waterScene(plate.alt);
  for (const point of waterPoints) {
    const marker = node('button', 'atlas-point water-marker');
    marker.dataset.atlasPoint = point.id;
    marker.setAttribute('aria-pressed', 'false');
    positionWaterPoint(marker, point);
    marker.append(node('span', '', point.name));
    marker.addEventListener('click', () => chooseMapPoint(point.id));
    scene.append(marker);
  }
  const caption = node('figcaption', '', plate.caption);
  figure.append(caption);
  addMapKey(figure, [['yellow', '赭色 · 黄河'], ['flow', '青色 · 沁河'], ['direction', '箭头指流向']]);
  figure.append(scene);
  layout.append(pointReader(plate.places), figure);
  content.append(layout);
  selectPoint(plate.places.some(([id]) => id === initialPoint) ? initialPoint : plate.places[0][0]);
}

function switchView(id, point) {
  floodTrace = id === 'water1841';
  storyPoint = '';
  openingTopic = '';
  title.textContent = floodTrace ? topics.floodtrace[0] : plates[id]?.tab || '舆图如何考据';
  renderView(floodTrace ? 'county' : id, point || (floodTrace ? 'breach' : activePoint));
}

for (const [id, plate] of [...Object.entries(plates), ['water1841', { tab: '1841 年水情' }], ['sources', { tab: '如何考据' }]]) {
  const item = node('button', '', plate.tab);
  item.dataset.atlasView = id;
  item.addEventListener('click', () => switchView(id));
  navigation.append(item);
}

document.addEventListener('click', event => {
  const trigger = event.target.closest('[data-atlas-open]');
  if (!trigger || atlas.open) return;
  const [heading, view, point] = topics[trigger.dataset.atlasOpen] || topics.opening;
  openingTopic = trigger.dataset.atlasOpen;
  floodTrace = trigger.dataset.atlasOpen === 'floodtrace';
  storyPoint = Object.hasOwn(westPlaces, point) ? point : '';
  for (const timer of document.querySelectorAll('#auto-time[aria-pressed="true"], #gate-flow[aria-pressed="true"]')) timer.click();
  opener = trigger;
  pinsVisible = true;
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
  opener?.focus({ preventScroll: true });
});

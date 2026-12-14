const WIDTH = 1100;
const HEIGHT = 480;

export const waterPoints = [
  { id: 'wan', name: '万锦滩', x: 153, y: 281, align: 'above', color: 'yellow' },
  { id: 'qin', name: '木栾店', x: 479, y: 122, align: 'right', color: 'jade' },
  { id: 'join', name: '汇流', x: 600, y: 249, align: 'above', color: 'joined' },
  { id: 'city', name: '祥符', x: 920, y: 370, align: 'below', color: 'target' },
];

const streams = [
  ['yellow', 'M-14 278 C48 264 95 271 153 281 S271 305 320 291 C375 275 431 302 479 282 C525 266 562 252 600 249'],
  ['jade', 'M386 -12 C391 39 453 61 473 107 C490 141 491 146 507 167 C528 196 568 219 600 249'],
  ['joined', 'M600 249 C675 242 706 284 762 281 S846 251 900 250 C968 246 1037 273 1113 260'],
];

const staticArrows = [
  [235, 294, 6, 'yellow'], [376, 287, 2, 'yellow'], [536, 263, -16, 'yellow'],
  [450, 73, 51, 'jade'], [511, 174, 54, 'jade'], [568, 226, 35, 'jade'],
  [691, 267, 20, 'joined'], [812, 267, -17, 'joined'], [980, 254, 9, 'joined'],
];

function svgElement(name, attributes) {
  const element = document.createElementNS('http://www.w3.org/2000/svg', name);
  for (const [key, value] of Object.entries(attributes)) element.setAttribute(key, value);
  return element;
}

export function positionWaterPoint(element, point) {
  element.style.left = `${point.x / WIDTH * 100}%`;
  element.style.top = `${point.y / HEIGHT * 100}%`;
  element.dataset.align = point.align;
  element.dataset.waterColor = point.color;
}

export function waterScene(description = '') {
  const scene = document.createElement('div');
  scene.className = 'water-scene';
  const terrain = document.createElement('img');
  terrain.className = 'water-terrain';
  terrain.src = './assets/atlas/water-terrain.webp';
  terrain.alt = description;
  const water = svgElement('svg', {
    class: 'water-motion', viewBox: `0 0 ${WIDTH} ${HEIGHT}`,
    preserveAspectRatio: 'none', 'aria-hidden': 'true',
  });

  for (const [group, d] of streams) {
    water.append(
      svgElement('path', { d, 'data-water': group, class: 'channel-edge' }),
      svgElement('path', { d, 'data-water': group, class: 'channel-body' }),
      svgElement('path', { d, 'data-water': group, class: 'channel-current', pathLength: '100' }),
    );
  }
  for (const [x, y, angle, color] of staticArrows) {
    water.append(svgElement('path', {
      'data-water': color, class: 'channel-arrow', d: 'M -8 -7 L 1 0 L -8 7',
      transform: `translate(${x} ${y}) rotate(${angle})`,
    }));
  }
  water.append(svgElement('path', { class: 'city-leader', d: 'M920 254 V337' }));
  water.append(svgElement('path', {
    class: 'city-symbol', d: 'M901 340 H908 V336 H932 V340 H939 V364 H932 V369 H908 V364 H901 Z M915 369 V361 H925 V369',
  }));

  scene.append(terrain, water);
  for (const [text, x, y, className] of [
    ['黄河干流', 232, 355, 'river-yellow'],
    ['沁河', 366, 90, 'river-jade'],
    ['↑ 北', 1010, 65, 'water-north'],
  ]) {
    const label = document.createElement('span');
    label.className = `water-name ${className}`;
    label.textContent = text;
    positionWaterPoint(label, { x, y, align: 'above', color: '' });
    scene.append(label);
  }
  return scene;
}

function mountPreview(root) {
  if (!root || root.querySelector('.water-scene')) return;
  const scene = waterScene();
  scene.setAttribute('aria-hidden', 'true');
  for (const point of waterPoints) {
    const marker = document.createElement('span');
    marker.className = 'water-preview-point';
    positionWaterPoint(marker, point);
    const label = document.createElement('span');
    label.textContent = point.name;
    marker.append(label);
    scene.append(marker);
  }
  root.prepend(scene);
}

const storyMap = document.getElementById('m-atlas');
const findWaterPreview = () => mountPreview(storyMap.querySelector('[data-water-preview]'));
new MutationObserver(findWaterPreview).observe(storyMap, { childList: true });
findWaterPreview();

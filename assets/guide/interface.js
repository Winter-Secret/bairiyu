const topics = [
  { key: 'orders', name: '差令', target: '#apbox', position: '顶栏 · 可发几差',
    copy: '这里是今天还能发几道差令。普通差务落签后扣一差；亲自点仓、勘堤用的是知县的时间。', read: '#ap', prefix: '今日还可发', suffix: '差' },
  { key: 'watch', name: '衙门时牌', target: '#work-lines', position: '顶栏下 · 四班差务',
    copy: '河工、渡船、差房和知县各有一行。有人在办事时，这一行会显示差事和还要几小时。同一班人要等回报才能接下一道。' },
  { key: 'wait', name: '候至有事', target: '#endday', position: '顶栏 · 时辰按钮',
    copy: '让时间走到来报、差事办完或子正。只想走一个小时，可以点旁边的「候一小时」。', read: '#hour-label', prefix: '现在是' },
  { key: 'personal', name: '知县亲办', target: '#personal-fold > summary', position: '衙门时牌右边 · 亲办折页',
    copy: '展开后能亲自查仓、勘堤或走访粥棚。办事选项会随去处变，知县同一时段只能亲办一件。' },
  { key: 'crest', name: '汛峰余量', target: '#gauges .cc-out', position: '汛情 · 下一场汛峰',
    copy: '看预测峰顶的水位离最险堤段还差几尺。余量越少，越要提前备料、留人；水头超过堤顶就会漫过去。', read: '#gauges .cc-out' },
  { key: 'places', name: '四段堤入口', target: '#river-board .banks', position: '堤上 · 堤段调度盘',
    fallback: '#place-0', alternate: '先点这里去堤上。堤段调度盘上有西、北、东、南四段。',
    copy: '点一段堤，会先看到加筑的工料、风险和回报时间。看完再决定是否落签。' },
  { key: 'office', name: '签押房', target: '#place-1', position: '城景上方 · 衙内',
    copy: '点「衙内」到签押房。这里是批文、发差的地方，可以购塘报、报灾请赈，也可以打开「知县亲办」清点仓粮。' },
  { key: 'grain', name: '仓粮', target: '#stats [data-stat="仓粮"]', expand: true, position: '城中明细 · 备汛',
    copy: '主仓供全城每日口粮，也要支出赈粮。粮移到高仓后会单独留存，要另发亲办差事取回。', read: '#stats [data-stat="仓粮"] b', prefix: '主仓' },
  { key: 'market', name: '米价', target: '#stats .market', expand: true, position: '城中明细 · 米价',
    copy: '米价高时，每日晚间会损民心。开仓平粜能压价，但会少一批仓粮。邻境购粮靠渡船，等船回才入仓。', read: '#stats .market b', prefix: '米价', suffix: '两／石' },
  { key: 'plague', name: '疫气', target: '#stats [data-stat="疫势"]', expand: true, position: '城中明细 · 疫势',
    copy: '这里用「疫势」显示城里疫气的轻重。超过 48，夜间结算会出现病亡。可到市井施药，或亲自去粥棚分队。', read: '#stats [data-stat="疫势"] b', prefix: '当前疫势' },
  { key: 'morale', name: '民心', target: '#mood', position: '顶栏 · 民心',
    copy: '民心反映全城还能不能安定下来。米贵、缺粮、疫情都会让它下降；低于 34 后，逢人口变动时可能有人离城。', read: '#moodv', prefix: '当前民心' },
  { key: 'court', name: '朝誉', target: '#court', position: '顶栏 · 朝誉',
    copy: '这是朝廷对知县的评价。达到 45 才能请赈；65 起可获较多赈项。低于 15 会因弹劾去职。', read: '#courtv', prefix: '当前朝誉' },
  { key: 'council', name: '五方议事', target: '#council-launch', position: '顶栏 · 五方议事',
    copy: '这里能看城内五方各自的要求和能给的帮助。立约前记下县里要办成什么、何时到期。差事有回报，才算销约。' },
  { key: 'neighbors', name: '邻县来信', target: '#neighbors-launch', position: '顶栏 · 邻县',
    copy: '有来信时，这里会显示待回的封数。翻开后先比全应、半应要用多少夫役或钱粮，再看末尾的期限。' },
  { key: 'receipts', name: '来报与回执', target: '#county-book-launch', position: '衙门时牌下 · 回执',
    fallback: '#watchboard .watch-head', alternate: '回到视事后，这一栏下方会出现「各处来报」，右侧就是「回执」。',
    copy: '来报等你看证物和批示。接差的人回来之后，点「回执」可比对原批、实际回报与工料花费。' },
  { key: 'breach', name: '堵口工序', target: '#mouth-steps', position: '堤段调度盘下 · 堵口工序',
    fallback: '#place-0', alternate: '堵口工序在决口后出现。回到堤上，在堤段调度盘下方查看。',
    copy: '定好河势后，按挂缆、巡堤验漏、填漏压实办理。每次等回报，再发下一道。缺秸料可从这里查看买料拟批。' },
  { key: 'glossary', name: '河防星图', target: '#glossary-launch', position: '顶栏 · 星图',
    copy: '正文里的划线词可以当场点开。星图可以沿关联词继续查，带史料编号的词还能跳到史料志核对。' },
];

const find = selector => document.querySelector(selector);
const dialog = find('#interface-tour');
const frame = find('#interface-tour-frame');
const panel = find('#interface-tour-card');
const title = find('#interface-tour-title');
const topicSelect = find('#interface-tour-topic');
const position = find('#interface-tour-position');
const copy = find('#interface-tour-copy');
const observed = find('#interface-tour-observed');
const pointer = find('#interface-tour-pointer');
const previous = find('#interface-tour-prev');
const next = find('#interface-tour-next');
const scrollPositions = new Map();
let currentTarget;
let details;
let startControl;
let index = 0;
let animationFrame;

for (const topic of topics) {
  const option = document.createElement('option');
  option.value = topic.key;
  option.textContent = topic.name;
  topicSelect.append(option);
}

function visible(element) {
  return element && element.getClientRects().length && getComputedStyle(element).visibility === 'visible';
}

function clamp(value, low, high) {
  return Math.min(Math.max(value, low), Math.max(low, high));
}

function paint() {
  animationFrame = undefined;
  if (!dialog.open) return;
  const width = dialog.clientWidth;
  const height = dialog.clientHeight;
  const panelWidth = panel.offsetWidth;
  const panelHeight = panel.offsetHeight;
  const rect = currentTarget?.isConnected && visible(currentTarget) ? currentTarget.getBoundingClientRect() : undefined;
  const hasLocation = rect && rect.bottom > 0 && rect.right > 0 && rect.top < height && rect.left < width;
  frame.hidden = !hasLocation;
  pointer.hidden = !hasLocation;
  if (!hasLocation) {
    panel.style.left = `${(width - panelWidth) / 2}px`;
    panel.style.top = `${(height - panelHeight) / 2}px`;
    return;
  }
  const border = 7;
  const left = Math.max(2, rect.left - border);
  const top = Math.max(2, rect.top - border);
  const right = Math.min(width - 2, rect.right + border);
  const bottom = Math.min(height - 2, rect.bottom + border);
  Object.assign(frame.style, {
    left: `${left}px`, top: `${top}px`, width: `${right - left}px`, height: `${bottom - top}px`,
  });

  const pad = 12;
  const gap = 22;
  const middleX = (left + right) / 2;
  const middleY = (top + bottom) / 2;
  const x = clamp(middleX - panelWidth / 2, pad, width - panelWidth - pad);
  const y = clamp(middleY - panelHeight / 2, pad, height - panelHeight - pad);
  const candidates = [
    { x, y: bottom + gap, points: [middleX, bottom, clamp(middleX, x + pad, x + panelWidth - pad), bottom + gap] },
    { x, y: top - gap - panelHeight, points: [middleX, top, clamp(middleX, x + pad, x + panelWidth - pad), top - gap] },
    { x: right + gap, y, points: [right, middleY, right + gap, clamp(middleY, y + pad, y + panelHeight - pad)] },
    { x: left - gap - panelWidth, y, points: [left, middleY, left - gap, clamp(middleY, y + pad, y + panelHeight - pad)] },
  ];
  const fit = candidates.find(c => c.x >= pad && c.y >= pad && c.x + panelWidth <= width - pad && c.y + panelHeight <= height - pad);
  const box = fit || { x, y: top > height / 2 ? pad : height - panelHeight - pad };
  panel.style.left = `${box.x}px`;
  panel.style.top = `${Math.max(pad, box.y)}px`;
  pointer.hidden = !fit;
  if (fit) {
    const [x1, y1, x2, y2] = fit.points;
    for (const [attribute, value] of Object.entries({ x1, y1, x2, y2 })) {
      pointer.querySelector('line').setAttribute(attribute, value);
    }
    pointer.querySelector('circle').setAttribute('cx', x1);
    pointer.querySelector('circle').setAttribute('cy', y1);
  }
}

function layout() {
  if (dialog.open && animationFrame === undefined) animationFrame = requestAnimationFrame(paint);
}

function showTopic(newIndex) {
  index = clamp(newIndex, 0, topics.length - 1);
  const topic = topics[index];
  const target = find(topic.target);
  const fold = topic.expand ? target?.closest('details') : undefined;
  if (details && details !== fold) {
    details.open = false;
    details = undefined;
  }
  if (fold && !fold.open) {
    fold.open = true;
    details = fold;
  }
  const fallback = !visible(target);
  currentTarget = fallback ? (topic.fallback && find(topic.fallback)) : target;
  topicSelect.value = topic.key;
  title.textContent = topic.name;
  position.textContent = fallback ? (topic.alternate ? '入口位置' : '当前未显示') : topic.position;
  copy.textContent = fallback && topic.alternate ? topic.alternate : topic.copy;
  const value = !fallback && topic.read && find(topic.read)?.textContent.trim();
  observed.hidden = !value;
  observed.textContent = value
    ? [topic.prefix, value, topic.suffix].filter(Boolean).join(' ')
    : '';
  previous.disabled = index === 0;
  next.textContent = index === topics.length - 1 ? '完成' : '下一步';

  if (visible(currentTarget)) {
    const keep = element => {
      if (element && !scrollPositions.has(element)) scrollPositions.set(element, [element.scrollLeft, element.scrollTop]);
    };
    for (let ancestor = currentTarget.parentElement; ancestor; ancestor = ancestor.parentElement) keep(ancestor);
    keep(document.scrollingElement);
    currentTarget.scrollIntoView({ block: 'center', inline: 'nearest', behavior: 'instant' });
  }
  paint();
}

export function openInterfaceTour(key, trigger) {
  if (dialog.open) return;
  const clock = find('#auto-time');
  if (clock.getAttribute('aria-pressed') === 'true') clock.click();
  startControl = trigger;
  document.documentElement.dataset.interfaceTour = '';
  dialog.showModal();
  showTopic(Math.max(0, topics.findIndex(topic => topic.key === key)));
}

dialog.addEventListener('close', () => {
  delete document.documentElement.dataset.interfaceTour;
  if (details) details.open = false;
  details = undefined;
  for (const [element, [left, top]] of scrollPositions) element.scrollTo({ left, top, behavior: 'instant' });
  scrollPositions.clear();
  startControl?.focus({ preventScroll: true });
});

document.addEventListener('click', event => {
  const trigger = event.target.closest('[data-tour-open]');
  if (trigger) openInterfaceTour(trigger.dataset.tourOpen, trigger);
});
find('#interface-tour-manual').addEventListener('click', event => {
  if (!find('#tut').classList.contains('hidden')) event.stopPropagation();
  dialog.close();
});
find('#interface-tour-close').addEventListener('click', () => dialog.close());
topicSelect.addEventListener('change', () => showTopic(topics.findIndex(topic => topic.key === topicSelect.value)));
previous.addEventListener('click', () => showTopic(index - 1));
next.addEventListener('click', () => {
  if (index === topics.length - 1) dialog.close();
  else showTopic(index + 1);
});
dialog.addEventListener('keydown', event => {
  if (event.target === topicSelect || !['ArrowLeft', 'ArrowRight'].includes(event.key)) return;
  event.preventDefault();
  showTopic(index + (event.key === 'ArrowLeft' ? -1 : 1));
});
new ResizeObserver(layout).observe(panel);
window.addEventListener('resize', layout);
document.addEventListener('scroll', layout, { capture: true, passive: true });

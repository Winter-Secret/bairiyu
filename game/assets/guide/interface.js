import { chapters } from './curriculum.js';

const topics = chapters.flatMap(chapter => chapter.topics);
const progressKey = 'bairiyu.guide.observed.v1';

const find = selector => document.querySelector(selector);
const dialog = find('#interface-tour');
const frame = find('#interface-tour-frame');
const panel = find('#interface-tour-card');
const title = find('#interface-tour-title');
const topicSelect = find('#interface-tour-topic');
const position = find('#interface-tour-position');
const copy = find('#interface-tour-copy');
const observed = find('#interface-tour-observed');
const availability = find('#interface-tour-availability');
const nextButton = find('#interface-tour-next');
const goButton = find('#interface-tour-go');
const trialLink = find('#interface-tour-trial');
const pointer = find('#interface-tour-pointer');
const leadDialog = find('#lead-dialog');
const accountsDialog = find('#accounts-dialog');
const verificationDialog = find('#verification-dialog');
const scrollPositions = new Map();
let currentTarget;
let details = [];
let startControl;
let animationFrame;
let currentTopic;
let currentOpen;
let activeChapter = chapters[0];
let leadTrigger;
let mechanismReturn;
let handbookPage = 'intro';

function readProgress() {
  try {
    const saved = JSON.parse(localStorage.getItem(progressKey) || '[]');
    return new Set(Array.isArray(saved) ? saved.filter(key => topics.some(topic => topic.key === key)) : []);
  } catch {
    return new Set();
  }
}

const seen = readProgress();

function markSeen(topic) {
  seen.add(topic.key);
  try { localStorage.setItem(progressKey, JSON.stringify([...seen])); } catch { /* Session progress remains usable. */ }
}

for (const chapter of chapters) {
  const group = document.createElement('optgroup');
  group.label = chapter.name;
  for (const topic of chapter.topics) {
    const option = document.createElement('option');
    option.value = topic.key;
    option.textContent = topic.name;
    group.append(option);
  }
  topicSelect.append(group);
}

function topicButton(topic) {
  const button = document.createElement('button');
  button.type = 'button';
  button.dataset.tourOpen = topic.key;
  button.textContent = topic.name;
  return button;
}

function renderLead() {
  const nav = find('#lead-chapters');
  nav.replaceChildren();
  for (const chapter of chapters) {
    const button = document.createElement('button');
    button.type = 'button';
    button.dataset.leadChapter = chapter.key;
    button.setAttribute('aria-pressed', String(chapter === activeChapter));
    button.textContent = chapter.name;
    nav.append(button);
  }
  const read = activeChapter.topics.filter(topic => seen.has(topic.key)).length;
  find('#lead-chapter-title').textContent = activeChapter.name;
  find('#lead-chapter-status').textContent = activeChapter.when + ' · 已看 ' + read + '/' + activeChapter.topics.length;
  const upcoming = activeChapter.topics.find(topic => !seen.has(topic.key));
  const continueArea = find('#lead-continue');
  continueArea.replaceChildren();
  if (upcoming) {
    const go = topicButton(upcoming);
    go.textContent = '下一项 · ' + upcoming.name;
    continueArea.append(go);
  }
  const list = find('#lead-observations');
  list.replaceChildren();
  for (const topic of activeChapter.topics) {
    const item = document.createElement('li');
    const button = topicButton(topic);
    const status = document.createElement('span');
    status.textContent = seen.has(topic.key) ? '已看' : '去观察';
    button.append(status);
    item.append(button);
    list.append(item);
  }
}

function pauseForReading() {
  for (const selector of ['#auto-time', '#gate-flow']) {
    const clock = find(selector);
    if (clock?.getAttribute('aria-pressed') === 'true') clock.click();
  }
}

function showHandbookPage(page) {
  handbookPage = page;
  for (const tab of leadDialog.querySelectorAll('[data-handbook-page]')) {
    const active = tab.dataset.handbookPage === page;
    tab.setAttribute('aria-pressed', String(active));
    document.getElementById(tab.getAttribute('aria-controls')).hidden = !active;
  }
  leadDialog.scrollTop = 0;
}

function openLead(trigger) {
  if (leadDialog.open) return;
  pauseForReading();
  if (trigger && !dialog.contains(trigger)) leadTrigger = trigger;
  if (dialog.open) dialog.close();
  renderLead();
  leadDialog.returnValue = "";
  leadDialog.showModal();
  showHandbookPage(handbookPage);
  leadDialog.querySelector('[data-handbook-page][aria-pressed="true"]').focus({ preventScroll: true });
}

export function openMechanismPage(trigger) {
  handbookPage = 'mechanisms';
  if (leadDialog.open) {
    showHandbookPage(handbookPage);
    return;
  }
  const positions = [];
  for (let node = trigger.parentElement; node; node = node.parentElement) {
    if (node.scrollHeight > node.clientHeight || node.scrollWidth > node.clientWidth)
      positions.push([node, node.scrollLeft, node.scrollTop]);
  }
  const reading = trigger.dataset.mechanismOpen;
  const local = trigger.closest("#stats");
  const row = trigger.closest("[data-alert]");
  mechanismReturn = {
    positions,
    selector: trigger.id ? "#" + CSS.escape(trigger.id) :
      row ? `#campaign-risk-list [data-alert="${CSS.escape(row.dataset.alert)}"] [data-mechanism-open]` :
      local && reading ? `#stats [data-mechanism-open="${CSS.escape(reading)}"]` : "",
  };
  openLead(trigger);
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
  const index = clamp(newIndex, 0, topics.length - 1);
  const topic = topics[index];
  currentTopic = topic;
  document.documentElement.dataset.interfaceTour = topic.key;
  const chapter = chapters.find(group => group.topics.includes(topic));
  activeChapter = chapter;
  const last = topic === chapter.topics.at(-1);
  const home = find('#veil.home-veil:not(.hidden)');
  const target = home ? null : find(topic.target);
  const wanted = [];
  if (topic.expand) {
    for (let node = target?.closest('details'); node; node = node.parentElement.closest('details')) {
      wanted.push(node);
    }
  }
  for (const fold of details) {
    if (!wanted.includes(fold)) fold.open = false;
  }
  details = details.filter(fold => wanted.includes(fold));
  for (const fold of wanted.reverse()) {
    if (!fold.open) {
      fold.open = true;
      details.push(fold);
    }
  }
  const fallback = !visible(target);
  const fallbackTarget = !home && topic.fallback && find(topic.fallback);
  const leaveGuide = !home && !topic.trial && fallback && !visible(fallbackTarget) && find('#ui[data-arrival] .arrival-skip');
  currentTarget = fallback ? (visible(fallbackTarget) ? fallbackTarget : leaveGuide || null) : target;
  topicSelect.value = topic.key;
  title.textContent = topic.name;
  position.textContent = topic.position;
  const currentRules = find('#handbook-mechanisms').dataset.readings?.includes('livelihood-balance\tfalse') !== true;
  const versionCopy = currentRules ? topic.currentRule : topic.previousRule;
  copy.textContent = [topic.copy, versionCopy].filter(Boolean).join(' ');
  availability.hidden = !fallback;
  availability.textContent = home ? '入城后可在这里圈出实际位置；已开的试玩入口可先进去练。' : topic.unavailable || (leaveGuide ? '东堤第一案结束后，这处入口会展开。'
    : visible(fallbackTarget) ? '已圈出入口。打开它，先看当前条件和下一步能办什么。'
      : '有关场景现在还没出现，可以先了解怎么判断。');
  const value = !fallback && topic.read && find(topic.read)?.innerText?.trim().replace(/\s+/g, ' ');
  observed.hidden = !value;
  observed.textContent = value
    ? [topic.prefix, value, topic.suffix].filter(Boolean).join(' ')
    : '';
  const open = !home && topic.open && find(topic.open);
  currentOpen = visible(open) && !open.closest('[inert]') && !open.disabled
    && open.getAttribute('aria-pressed') !== 'true' ? open : null;
  goButton.hidden = !currentOpen;
  trialLink.hidden = !(fallback && topic.trial);
  if (!trialLink.hidden) {
    const url = new URL(window.location.href);
    url.search = 'guide-trial=' + topic.trial;
    url.hash = '';
    trialLink.href = url.href;
    trialLink.textContent = topic.trialLabel;
  }
  nextButton.textContent = last ? '看完，回手册' : '看完，下一项';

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
  pauseForReading();
  const fromLead = leadDialog.open;
  if (fromLead) leadDialog.close();
  startControl = fromLead ? leadTrigger : trigger;
  dialog.showModal();
  const index = topics.findIndex(topic => topic.key === (key || 'receipts'));
  showTopic(index);
  requestAnimationFrame(() => {
    if (dialog.open && currentTarget && !currentTarget.isConnected) showTopic(index);
  });
}

dialog.addEventListener('close', () => {
  delete document.documentElement.dataset.interfaceTour;
  for (const fold of details) fold.open = false;
  details = [];
  for (const [element, [left, top]] of scrollPositions) element.scrollTo({ left, top, behavior: 'instant' });
  scrollPositions.clear();
  startControl?.focus({ preventScroll: true });
});

document.addEventListener('click', event => {
  const lead = event.target.closest('[data-lead-open]');
  if (lead) openLead(lead);
  if (event.target.closest('[data-verification-open]') && !verificationDialog.open) {
    pauseForReading();
    verificationDialog.showModal();
    verificationDialog.scrollTop = 0;
  }
  const trigger = event.target.closest('[data-tour-open]');
  if (trigger) openInterfaceTour(trigger.dataset.tourOpen, trigger);
  if (event.target.closest('[data-accounts-open]') && !accountsDialog.open) accountsDialog.showModal();
});
leadDialog.addEventListener('click', event => {
  const bookmark = event.target.closest('[data-handbook-page]');
  if (bookmark) showHandbookPage(bookmark.dataset.handbookPage);
  const jump = event.target.closest('[data-handbook-jump]');
  if (jump) {
    showHandbookPage(jump.dataset.handbookJump);
    leadDialog.querySelector('[data-handbook-page][aria-pressed="true"]').focus({ preventScroll: true });
  }
  const tab = event.target.closest('[data-lead-chapter]');
  if (tab) {
    activeChapter = chapters.find(chapter => chapter.key === tab.dataset.leadChapter);
    renderLead();
    find('[data-lead-chapter="' + activeChapter.key + '"]').focus();
  }
  if (event.target.closest('[data-act="lead-go"], [data-act="field-guide"]')) leadDialog.close();
  const answer = event.target.closest('[data-audit-answer]');
  if (!answer) return;
  const result = find('#practice-audit-result');
  result.hidden = false;
  result.textContent = answer.dataset.auditAnswer === 'verify'
    ? '陆县丞把缺画押的原件另封。到正局里，可找领款人和见证人按笔核对。查得实的照办，仍有争议的留在交接簿。'
    : '回文能说明准支哪笔。要写进实发账，还得找到领款人和对应的领据。先把这几联放在待核处。';
});
verificationDialog.addEventListener('click', event => {
  const section = event.target.closest('[data-verification-section]');
  if (section) document.getElementById(section.dataset.verificationSection).scrollIntoView({ block: 'start' });
});
leadDialog.addEventListener('close', () => {
  const returning = mechanismReturn;
  mechanismReturn = undefined;
  if (dialog.open || leadDialog.returnValue === "dispatch") return;
  for (const [node, left, top] of returning?.positions || []) {
    if (node.isConnected && (node.scrollLeft !== left || node.scrollTop !== top))
      node.scrollTo({left, top, behavior: "instant"});
  }
  const target = visible(leadTrigger) ? leadTrigger : returning?.selector ? find(returning.selector) : null;
  target?.focus({ preventScroll: true });
});
find('#interface-tour-close').addEventListener('click', () => dialog.close());
topicSelect.addEventListener('change', () => showTopic(topics.findIndex(topic => topic.key === topicSelect.value)));
nextButton.addEventListener('click', () => {
  if (!currentTopic) return;
  markSeen(currentTopic);
  const index = activeChapter.topics.indexOf(currentTopic);
  const following = activeChapter.topics[index + 1];
  if (following) showTopic(topics.indexOf(following));
  else openLead();
});
goButton.addEventListener('click', () => {
  if (!currentOpen) return;
  const control = currentOpen;
  dialog.close();
  control.click();
});
new ResizeObserver(layout).observe(panel);
window.addEventListener('resize', layout);
document.addEventListener('scroll', layout, { capture: true, passive: true });

import { groups, nodes, edges, ruleVersionNote } from './mechanism-rules.js';
import { openMechanismPage } from './interface.js';

const panel = document.getElementById('handbook-mechanisms');
const find = id => panel.querySelector('#mechanism-' + id);
const topics = Object.fromEntries(Object.entries(nodes).flatMap(([group, entries]) =>
  Object.entries(entries).map(([id, [name, timing, rule, action, guide]]) =>
    [id, { name, timing, rule, action, guide, group }])));
const bankNodes = new Set(['margin', 'height', 'head', 'wet', 'seep']);
const banks = ['西堤', '北堤', '东堤', '南堤'];
const focus = panel.querySelector('.mechanism-focus');
const nodePicker = find('node');
const bankPicker = find('bank');
const history = [];
let selected = 'margin';
let origin;

const actionNames = {
  medicine: '施药问疾', granary: '开仓平粜', porridge: '煮粥赈饥', buygrain: '邻境购粮',
  report: '购塘报', inspect: '巡堤查险', canal: '开渠分洪', dike: '加筑堤埽',
  buyfascines: '购秸料', relief: '报灾请赈', tribute: '输粟助漕',
  conscript: '征夫护堤', relocate: '迁民高阜', levy: '劝分富户',
  visit: '走访粥棚', queue: '分棚错队', reserve: '启封高仓',
};
const relevantActions = {
  margin: ['dike', 'inspect', 'canal'], height: ['dike', 'inspect'], head: ['inspect', 'canal'],
  water: ['canal', 'report'], crest: ['report', 'dike', 'canal'], wet: ['inspect'], seep: ['inspect'],
  flood: ['visit', 'granary', 'medicine'], breach: ['buyfascines', 'relocate'], mouth: ['buyfascines', 'inspect', 'canal'],
  bundles: ['buyfascines'], shelter: ['visit', 'queue', 'porridge'], population: ['relocate', 'porridge', 'medicine'],
  stock: ['granary', 'buygrain', 'porridge'], shortage: ['granary', 'porridge'], crowd: ['porridge', 'granary'],
  price: ['granary', 'buygrain'], grain: ['reserve', 'buygrain', 'relief'], rations: ['reserve', 'buygrain', 'relief'],
  clinic: ['medicine', 'visit', 'queue'], plague: ['medicine', 'visit', 'queue'], porridge: ['porridge', 'visit', 'queue'],
  labor: ['conscript', 'medicine'], tax: ['granary', 'medicine', 'relief'], silver: ['relief', 'levy', 'granary'],
  morale: ['porridge', 'medicine'], court: ['tribute', 'relief'], relief: ['relief', 'tribute'],
  tribute: ['tribute'], report: ['report'], reserve: ['reserve'],
};
const nightNodes = new Set(['tax', 'stock', 'shortage', 'crowd', 'grain', 'rations', 'clinic', 'plague', 'porridge']);
const actualCauses = {
  tax: {
    flood: /街市积水 [−-]/, price: /米贵缺货 [−-]/, stock: /米贵缺货 [−-]/, plague: /疫势波及市面 [−-]/,
    factions: /粮行离心 [−-]|粮行协助收税 \+|士绅把持征收 [−-]/,
    morale: /民心与市面 [-+−]/, coalition: /粮行罢市 [−-]/,
  },
  clinic: {
    flood: /街巷积水 \+\d/, shelter: /高地安置拥挤 \+\d/, rain: /连雨棚地湿冷 \+\d/,
    population: /接纳灾户 \+\d/, rations: /当夜口粮不足 \+\d/, price: /米贵缺货 \+\d/, plague: /已有疫势 \+\d/,
  },
  stock: { flood: /街市积水 [-−]/, rain: /连雨阻航 [-−]/, coalition: /粮行罢市 [-−]/, factions: /粮行配合项 [-+−]/ },
};

for (const [group, entries] of Object.entries(nodes)) {
  const options = document.createElement('optgroup');
  options.label = groups[group];
  for (const id of Object.keys(entries)) {
    const option = document.createElement('option');
    option.value = id;
    option.textContent = topics[id].name;
    options.append(option);
  }
  nodePicker.append(options);
}

function branch(list, neighbors, readings, bank, evidence = '') {
  const isCause = id => Boolean(actualCauses[selected]?.[id]?.test(evidence));
  neighbors.sort(([a], [b]) => Number(isCause(b)) - Number(isCause(a)));
  const items = neighbors.map(([id, reason]) => {
    const item = document.createElement('li');
    const button = document.createElement('button');
    button.type = 'button';
    button.dataset.mechanismNode = id;
    if (isCause(id)) button.dataset.actualCause = 'true';
    const name = document.createElement('span');
    name.className = 'mechanism-node-name';
    name.textContent = topics[id].name;
    const value = document.createElement('strong');
    value.className = 'mechanism-node-value';
    value.textContent = bankNodes.has(id) ? readings[id + '-' + bank] || '' : readings[id] || '';
    const link = document.createElement('small');
    link.textContent = reason;
    button.append(name, value, link);
    item.append(button);
    return item;
  });
  if (!items.length) {
    const note = document.createElement('li');
    note.className = 'mechanism-no-edge';
    note.textContent = list.id.endsWith('causes') ? '从这里进入本局结算' : '结果写入县政账册';
    items.push(note);
  }
  list.replaceChildren(...items);
  list.scrollTop = 0;
}

function renderActions(readings) {
  const ids = (relevantActions[selected] || []).filter(id => readings['action-' + id]);
  find('live-actions').hidden = ids.length === 0;
  find('jump-actions').hidden = !ids.length;
  const now = Number(readings.now);
  const namedDue = origin?.node === selected && Number(origin.due) > now ? Number(origin.due) : 0;
  const due = namedDue || (nightNodes.has(selected) ? Number(readings['night-due']) : 0);
  const end = Number(readings['ending-due']);
  const items = ids.map(id => {
    const [finish, status] = readings['action-' + id].split('|');
    const item = document.createElement('li');
    const label = document.createElement('b');
    label.textContent = actionNames[id];
    const note = document.createElement('span');
    const after = Number(finish) > end ? ' · 晚于百日交接' : due && Number(finish) > due
      ? (namedDue ? ' · 晚于这条预警的时点' : ' · 晚于今夜结算') : '';
    if (after) item.dataset.late = 'true';
    note.textContent = status + after;
    item.append(label, note);
    return item;
  });
  find('action-list').replaceChildren(...items);
}

find('jump-actions').addEventListener('click', () => {
  find('live-actions').querySelector('h4').focus({preventScroll: true});
  find('live-actions').scrollIntoView({block: 'nearest'});
});

function render() {
  if (panel.hidden) return;
  const entries = panel.dataset.readings?.trimEnd().split('\n').map(line => line.split('\t')) || [];
  const readings = Object.fromEntries(entries);
  const live = Boolean(readings.clock);
  const bank = bankPicker.value === 'auto' ? Number(readings.tightest ?? 2) : Number(bankPicker.value);
  const node = topics[selected];
  const isBank = bankNodes.has(selected);
  const reading = isBank ? readings[selected + '-' + bank] : readings[selected];
  const clock = find('clock');
  clock.textContent = live ? '本局 · ' + readings.clock : '开局前 · 规则导览';
  clock.dataset.live = String(live);
  const legacy = find('legacy');
  const versionNote = ruleVersionNote(selected, readings);
  legacy.hidden = !versionNote;
  legacy.textContent = versionNote;
  nodePicker.value = selected;
  find('back').disabled = history.length === 0;
  find('root').disabled = selected === 'margin';
  find('topic').textContent = isBank ? groups[node.group] + ' · ' + banks[bank] : groups[node.group];
  find('focus-title').textContent = node.name;
  find('value').textContent = reading || (live ? '本局暂无读数' : '入城后读取');
  find('bank-control').hidden = !isBank;
  const incident = origin?.node === selected && origin.evidence ? origin : null;
  const detail = find('reading-note');
  const math = selected === 'margin' && live
    ? `堤顶 ${readings['height-' + bank]} − 迎水 ${readings['head-' + bank]}`
    : incident?.kind === 'actual' && readings[selected + '-now-detail'] ? readings[selected + '-now-detail'] : readings[selected + '-detail'];
  detail.textContent = math || '';
  detail.hidden = !math;
  find('origin').hidden = !incident;
  if (incident) {
    find('origin-title').textContent = (incident.kind === 'forecast' ? '这条预警' : '这笔来报') + ' · ' + incident.title;
    find('origin-time').textContent = incident.kind === 'forecast' ? '预估时点 · ' + incident.when : incident.when;
    find('origin-note').textContent = incident.evidence;
  }
  find('rule').textContent = node.rule;
  find('timing').textContent = node.timing;
  find('action').textContent = readings[selected + '-now-action'] || node.action;
  find('locate').dataset.tourOpen = node.guide;
  find('locate').hidden = !live;
  branch(find('causes'), edges.filter(([, effect]) => effect === selected).map(([cause, , reason]) => [cause, reason]), readings, bank,
    (incident?.kind === 'actual' ? incident.evidence : !incident ? math : '') || '');
  branch(find('effects'), edges.filter(([cause]) => cause === selected).map(([, effect, reason]) => [effect, reason]), readings, bank);
  renderActions(readings);
}

function select(id) {
  if (!topics[id] || id === selected) return;
  history.push(selected);
  selected = id;
  render();
}

nodePicker.addEventListener('change', () => select(nodePicker.value));
bankPicker.addEventListener('change', render);
find('back').addEventListener('click', () => {
  if (!history.length) return;
  selected = history.pop();
  render();
  focus.focus({ preventScroll: true });
});
find('root').addEventListener('click', () => {
  origin = undefined;
  bankPicker.value = 'auto';
  select('margin');
  focus.focus({ preventScroll: true });
});
panel.addEventListener('click', event => {
  const node = event.target.closest('[data-mechanism-node]');
  if (!node) return;
  select(node.dataset.mechanismNode);
  focus.focus({ preventScroll: true });
});
document.addEventListener('click', event => {
  const trigger = event.target.closest('[data-mechanism-open]');
  if (!trigger || trigger.disabled || !topics[trigger.dataset.mechanismOpen]) return;
  const data = trigger.dataset;
  origin = {
    node: data.mechanismOpen, title: data.mechanismTitle, evidence: data.mechanismEvidence,
    when: data.mechanismWhen, kind: data.mechanismKind, due: data.mechanismDue,
  };
  if (['0', '1', '2', '3'].includes(data.mechanismBank)) bankPicker.value = data.mechanismBank;
  else if (bankNodes.has(origin.node)) bankPicker.value = 'auto';
  openMechanismPage(trigger);
  select(origin.node);
  render();
});
new MutationObserver(render).observe(panel, { attributes: true, attributeFilter: ['hidden', 'data-readings'] });

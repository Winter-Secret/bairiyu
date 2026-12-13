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

const externalInputs = {
  rain: '由百日汛期的天气曲线和本局随机变化决定。',
  gate: '固定第 12 日入夜，按运砖与救援进度逐时结算。',
  strategy: '来自知县落签。查过堤况和钱粮后可议。',
  neighbors: '由各县的灾情、往来关系和本县河务进度决定；有些也可主动开议。',
  case: '来自县案的日窗、前案和水情、灾情等条件；来报后才有本局期限。',
};

const actionNames = {
  medicine: '施药问疾', granary: '开仓平粜', porridge: '煮粥赈饥', buygrain: '邻境购粮',
  report: '购塘报', inspect: '巡堤查险', dredge: '束水攻沙', canal: '开渠分洪', dike: '加筑堤埽',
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
  price: ['granary', 'buygrain', 'porridge'], grain: ['reserve', 'buygrain', 'relief'], rations: ['reserve', 'buygrain', 'relief'],
  clinic: ['medicine', 'visit', 'queue'], plague: ['medicine', 'visit', 'queue'], porridge: ['porridge', 'visit', 'queue'],
  labor: ['conscript', 'medicine'], tax: ['granary', 'medicine', 'relief'], silver: ['relief', 'levy', 'granary'],
  morale: ['porridge', 'medicine'], court: ['tribute', 'relief'], relief: ['relief', 'tribute'],
  tribute: ['tribute'], report: ['report'], reserve: ['reserve'],
  conscript: ['conscript'], levy: ['levy'], patrol: ['inspect'], diversion: ['dredge', 'canal'],
};
const nightNodes = new Set(['tax', 'stock', 'shortage', 'crowd', 'grain', 'rations', 'clinic', 'plague', 'porridge', 'tilt']);
const draftRoutes = {
  granary: ['guide-order', 'granary', 2], buygrain: ['guide-order', 'buygrain', 2],
  porridge: ['guide-order', 'porridge', 2], medicine: ['guide-order', 'medicine', 2],
  relief: ['guide-order', 'relief', 1], visit: ['guide-personal', 'visit', 2],
  queue: ['field-guide', 'queue', 0], reserve: ['field-guide', 'release', 0],
  inspect: ['guide-order', 'inspect', 0], dredge: ['guide-order', 'dredge', 0], canal: ['guide-order', 'canal', 0],
  conscript: ['guide-order', 'conscript', 1], levy: ['guide-order', 'levy', 1], tribute: ['guide-order', 'tribute', 1],
};
const actionEffects = {
  granary: '用主仓 1,400 石压价、补粮铺周转。',
  buygrain: '回船补主仓 2,200 石。有在期商约才另补粮铺。',
  porridge: '用 800 石让买不起米的人先领粥。',
  medicine: '最多加诊 32 人，疫势最多减 20 点。',
  visit: '取回棚户口报，核对是否能分棚。',
  queue: '先降疫势 3 点，之后三夜少添病家。',
  relief: '拨付档位取决于回报时的朝誉。',
  inspect: '四段浸透最多各减 12，暗患降至原先四分之一。',
  conscript: '落签先扣民心 8，回报按农户信任与抗役状态增加夫役。',
  levy: '按士绅信任与已劝分次数结算银粮。',
};
const actualCauses = {
  tax: {
    flood: /街市积水 [−-]/, price: /米贵缺货 [−-]/, stock: /米贵缺货 [−-]/, plague: /疫势波及市面 [−-]/,
    factions: /粮行离心 [−-]|粮行协助收税 \+|士绅把持征收 [−-]/,
    morale: /民心与市面 [-+−]/, coalition: /粮行罢市 [−-]/,
  },
  clinic: {
    flood: /街巷积水/, shelter: /高地安置拥挤|高地安置超过全城人口/, rain: /棚地湿冷/,
    population: /接纳灾户/, rations: /当夜口粮不足/, price: /米贵缺货 \+\d|买不起米的病家/, plague: /已有疫势|原有疫势偏高/,
  },
  stock: { flood: /街市积水/, rain: /连雨阻航/, coalition: /粮行罢市/, factions: /粮行配合项 [-+−]/ },
  plague: {
    flood: /街巷积水 \+/, shelter: /安置拥挤 \+/, rations: /当夜口粮不足 \+/,
    clinic: /候诊积压 \+/, factions: /棚户配合 \+/, porridge: /且未分棚 \+/,
  },
  price: { stock: /到粮仍不足|届时估剩 0\.\d 日/ },
  grain: { rations: /每夜约发|官仓没能发够/ },
  rations: { grain: /官仓没能发够|主仓现存/ },
  coalition: { conscript: /征夫已办|停征|点役册/, factions: /信任|受损/, rations: /缺供|新来的几棚/, price: /米价/ },
  tilt: { factions: /信任|势盛|受压/ },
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

function branch(list, neighbors, readings, bank, evidence = '', forecast = false) {
  const isCause = id => Boolean(actualCauses[selected]?.[id]?.test(evidence));
  neighbors.sort(([a], [b]) => Number(isCause(b)) - Number(isCause(a)));
  const items = neighbors.map(([id, reason]) => {
    const item = document.createElement('li');
    const button = document.createElement('button');
    button.type = 'button';
    button.dataset.mechanismNode = id;
    if (isCause(id)) button.dataset.actualCause = forecast ? 'forecast' : 'true';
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
    note.textContent = list.id.endsWith('causes')
      ? (externalInputs[selected] || '从这里进入本局结算')
      : (selected === 'ending' ? '本局在此结算，已办和未了的差事写入交接。' : '结果写入县政账册');
    items.push(note);
  }
  list.replaceChildren(...items);
  list.scrollTop = 0;
}

function repairRows(readings, prefix) {
  const rows = [];
  for (let i = 0; readings[prefix + '-repair-' + i]; i++) {
    const [name, status, effect, act, id, index, caption] = readings[prefix + '-repair-' + i].split('|');
    const row = document.createElement('li');
    row.dataset.action = act || 'estimate';
    const title = document.createElement('b');
    title.textContent = name;
    const time = document.createElement('span');
    time.textContent = status;
    const change = document.createElement('small');
    change.className = 'mechanism-action-effect';
    change.textContent = effect;
    row.append(title, time, change);
    if (act) {
      const button = document.createElement('button');
      button.type = 'button';
      Object.assign(button.dataset, {mechanismDispatch: 'repair', act, id, i: index});
      button.textContent = caption;
      row.append(button);
    }
    rows.push(row);
  }
  return rows;
}

function renderActions(readings, bank) {
  const summary = find('repair-summary');
  const alertKey = origin?.node === selected ? origin.alert : undefined;
  const fromBank = bankNodes.has(selected);
  const prefix = fromBank ? 'bank-' + bank
    : alertKey && readings['alert-' + alertKey + '-repair-summary'] ? 'alert-' + alertKey : selected;
  summary.textContent = readings[prefix + '-repair-summary'] || '';
  summary.hidden = !summary.textContent;
  if (!summary.hidden) {
    find('live-actions').hidden = false;
    find('jump-actions').hidden = false;
    find('action-list').replaceChildren(...repairRows(readings, prefix));
    return;
  }
  const ids = (readings[selected + '-orders']?.split(',') || relevantActions[selected] || []).filter(id => readings['action-' + id]);
  find('live-actions').hidden = ids.length === 0;
  find('jump-actions').hidden = !ids.length;
  const now = Number(readings.now);
  const namedDue = origin?.node === selected && origin.kind === 'forecast' ? Number(origin.due) || 0 : 0;
  const nightDue = nightNodes.has(selected) ? Number(readings['night-due']) : 0;
  const conflictDue = selected === 'tilt' ? Number(readings['tilt-conflict-due']) : 0;
  const beforeConflict = !namedDue && conflictDue > now && conflictDue < nightDue;
  const due = namedDue || (beforeConflict ? conflictDue : nightDue);
  const end = Number(readings['ending-due']);
  const items = ids.map(id => {
    const [finish, status] = readings['action-' + id].split('|');
    const item = document.createElement('li');
    const label = document.createElement('b');
    label.textContent = actionNames[id];
    const note = document.createElement('span');
    const done = Number(finish);
    const after = done > end ? ' · 晚于百日交接' : due && done > due
      ? (namedDue ? ' · 赶不上这条预警的结算' : beforeConflict ? ' · 赶不上下一次午时检查' : ' · 赶不上今夜结算') : '';
    const ready = readings['ready-' + id] === 'true';
    item.dataset.action = id;
    item.dataset.state = after ? 'late' : ready ? 'ready' : done > now ? 'waiting' : 'unavailable';
    if (after) item.dataset.late = 'true';
    note.textContent = status + after;
    item.append(label, note);
    if (id === 'reserve' || actionEffects[id]) {
      const effect = document.createElement('small');
      effect.className = 'mechanism-action-effect';
      effect.textContent = id === 'reserve'
        ? (Number(String(readings['reserve-available']).replaceAll(',', '')) > 0
          ? '差房 1 小时，把现有 ' + readings['reserve-available'] + ' 石拨回主仓。' : '高仓有存粮时，启封后 1 小时拨回主仓。')
        : actionEffects[id];
      item.append(effect);
    }
    if (ready && !after && draftRoutes[id]) {
      const [act, order, place] = draftRoutes[id];
      const button = document.createElement('button');
      button.type = 'button';
      button.dataset.mechanismDispatch = id;
      button.dataset.act = act;
      button.dataset.id = order;
      button.dataset.i = String(place);
      button.textContent = id === 'visit' ? '去走访' : '查看拟批';
      button.setAttribute('aria-label', button.textContent + ' · ' + actionNames[id]);
      item.append(button);
    }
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
  const math = isBank
    ? readings[selected + '-detail-' + bank]
    : incident?.kind === 'actual' && readings[selected + '-now-detail'] ? readings[selected + '-now-detail'] : readings[selected + '-detail'];
  detail.textContent = math || '';
  detail.hidden = !math || Boolean(incident?.evidence.includes(math));
  find('origin').hidden = !incident;
  if (incident) {
    find('origin-title').textContent = ({ forecast: '这条预警', reading: '当前险情' }[incident.kind] || '这笔来报') + ' · ' + incident.title;
    find('origin-time').textContent = incident.kind === 'forecast' ? '预估时点 · ' + incident.when : incident.when;
    find('origin-note').textContent = incident.evidence;
  }
  find('rule').textContent = node.rule;
  find('timing').textContent = node.timing;
  find('action').textContent = readings[selected + '-now-action'] || node.action;
  const council = find('council');
  council.hidden = readings[selected + '-council'] === undefined;
  council.dataset.i = readings[selected + '-council'] || '0';
  find('locate').dataset.tourOpen = node.guide;
  find('locate').hidden = !live;
  branch(find('causes'), edges.filter(([, effect]) => effect === selected).map(([cause, , reason]) => [cause, reason]), readings, bank,
    incident?.evidence || math || '', incident?.kind === 'forecast');
  branch(find('effects'), edges.filter(([cause]) => cause === selected).map(([, effect, reason]) => [effect, reason]), readings, bank);
  renderActions(readings, bank);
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
  const dispatch = event.target.closest('[data-mechanism-dispatch]');
  if (dispatch) {
    document.getElementById('lead-dialog').close('dispatch');
    return;
  }
  const node = event.target.closest('[data-mechanism-node]');
  if (!node) return;
  select(node.dataset.mechanismNode);
  focus.focus({ preventScroll: true });
});
document.addEventListener('click', event => {
  const trigger = event.target.closest('[data-mechanism-open]:not([data-reading-risk])');
  if (!trigger || trigger.disabled || !topics[trigger.dataset.mechanismOpen]) return;
  const data = trigger.querySelector(':scope > [data-reading-risk]')?.dataset || trigger.dataset;
  origin = {
    node: data.mechanismOpen, title: data.mechanismTitle, evidence: data.mechanismEvidence,
    when: data.mechanismWhen, kind: data.mechanismKind, due: data.mechanismDue, alert: data.mechanismAlert,
  };
  if (['0', '1', '2', '3'].includes(data.mechanismBank)) bankPicker.value = data.mechanismBank;
  else if (bankNodes.has(origin.node)) bankPicker.value = 'auto';
  openMechanismPage(trigger);
  select(origin.node);
  render();
});
new MutationObserver(render).observe(panel, { attributes: true, attributeFilter: ['hidden', 'data-readings'] });

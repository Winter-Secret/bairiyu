import map from './story-map-data.js';

export const storyCards = map.cards;
export const families = new Map(map.families.map(group => [group.id, group]));
export const styles = {
  field: ['现场勘看', '图画和舆图优先。先看人、来水和可走的路。'],
  papers: ['文书核对', '把来文、册页、签领或现场拿到的凭据摊开对照。'],
  voices: ['听取陈述', '以对白和小像为重。先听谁在求助、谁能出力。'],
  chapter: ['全城决策', '用总览与宽画面看此时的几处局势和全城取舍。'],
};
const kinds = {
  reply: '选择留下回报',
  timing: '影响开案时机',
  context: '承接前案凭据',
  impact: '改变局中处境',
};
const cards = new Map(storyCards.map(card => [card.id, card]));
const focusThread = 'flood-watch/2';

export function eventCardGuide() {
  const guide = el('details', 'archive-style-guide');
  guide.append(el('summary', '', '为什么各幕的版式不一样'));
  const grid = el('dl', 'archive-style-grid');
  for (const [label, copy] of Object.values(styles)) {
    const pair = el('div');
    pair.append(el('dt', '', label), el('dd', '', copy));
    grid.append(pair);
  }
  guide.append(grid, el('p', '', '版式提示先看什么。急件、要件和常件的印记另提示这幕有多紧要。'));
  return guide;
}

function el(tag, cls = '', value = '') {
  const node = document.createElement(tag);
  node.className = cls;
  if (value) node.textContent = value;
  return node;
}

function action(copy, cls, handler) {
  const button = el('button', cls, copy);
  button.type = 'button';
  button.addEventListener('click', handler);
  return button;
}

export function mountStoryMap(root, showCard) {
  let thread = map.threads.find(item => item.id === focusThread);
  let focus = 'E01';

  function select(id) {
    if (!cards.has(id)) return;
    if (!thread?.cards.includes(id)) thread = map.threads.find(item => item.cards.includes(id));
    focus = id;
    render(true);
  }

  function render(moveFocus = false) {
    const card = cards.get(focus);
    const family = families.get(thread?.family || card.family);
    const shell = el('div', 'story-map-layout');
    const navigation = el('nav', 'story-map-routes');
    navigation.setAttribute('aria-label', '剧情线索');
    navigation.append(el('h3', '', '剧情线索'));
    for (const group of families.values()) {
      const threads = map.threads.filter(item => item.family === group.id);
      if (!threads.length) continue;
      const fold = el('details');
      fold.open = group.id === family.id;
      fold.append(el('summary', '', group.title));
      for (const item of threads) {
        const button = action(item.title, 'story-route-option', () => {
          thread = item;
          focus = item.cards.find(id => map.edges.some(edge => edge.start === id && item.cards.includes(edge.end))) || item.cards[0];
          render(true);
        });
        if (item === thread) button.setAttribute('aria-current', 'true');
        fold.append(button);
      }
      navigation.append(fold);
    }

    const page = el('section', 'story-map-page');
    const header = el('header', 'story-map-title');
    header.append(el('small', '', family.title), el('h3', '', thread?.title || '这幕的前后剧情'));
    if (thread) header.append(el('p', '', thread.intro));
    page.append(header);

    const chart = el('div', 'story-constellation');
    chart.setAttribute('role', 'group');
    chart.setAttribute('aria-label', '当前事件的已知联系');
    const relevant = map.edges.filter(edge => edge.start === focus || edge.end === focus);
    const linksBy = (direction, title) => {
      const column = el('section', 'star-branch star-' + direction);
      const list = el('ul');
      column.append(el('h4', '', title), list);
      const grouped = new Map();
      for (const edge of relevant.filter(edge => edge[direction] === focus)) {
        const other = direction === 'end' ? edge.start : edge.end;
        if (!grouped.has(other)) grouped.set(other, []);
        grouped.get(other).push(edge);
      }
      for (const [id, edges] of grouped) {
        const item = el('li');
        const button = action(cards.get(id).name, 'story-star', () => select(id));
        button.append(el('small', '', edges.map(edge => kinds[edge.kind]).join(' · ')));
        button.dataset.relation = edges[0].kind;
        item.append(button);
        list.append(item);
      }
      column.hidden = grouped.size === 0;
      return column;
    };
    const core = el('div', 'story-star-core');
    const heading = el('h4', '', card.name);
    heading.tabIndex = -1;
    core.append(el('span', 'central-star'), el('small', '', styles[card.style][0]), heading);
    chart.append(linksBy('end', '从何而来'), core, linksBy('start', '会影响什么'));
    page.append(chart);

    if (relevant.length) {
      const notes = el('div', 'story-map-connections');
      for (const edge of relevant) {
        const section = el('section', 'story-connection');
        const other = cards.get(edge.start === focus ? edge.end : edge.start);
        section.append(el('h4', '', kinds[edge.kind] + ' · ' + other.name), el('p', '', edge.why));
        notes.append(section);
      }
      page.append(notes);
    } else {
      page.append(el('p', 'story-map-note', '这幕没有已核实的前后连线。它仍可在自己的局势或日程下发生。'));
    }
    page.append(action('读《' + card.name + '》事件卡', 'archive-link story-to-card', () => showCard(focus)));
    if (thread) {
      const elsewhere = thread.cards.filter(id => id !== focus && !relevant.some(edge => edge.start === id || edge.end === id));
      if (elsewhere.length) {
        const section = el('section', 'story-map-peers');
        section.append(el('h4', '', '同一线索的其他场景'));
        const buttons = el('div');
        for (const id of elsewhere) buttons.append(action(cards.get(id).name, 'story-peer', () => select(id)));
        section.append(buttons);
        page.append(section);
      }
    }
    shell.append(navigation, page);
    root.replaceChildren(shell);
    if (moveFocus) heading.focus({ preventScroll: true });
  }
  return { open: id => id && cards.has(id) ? select(id) : render() };
}

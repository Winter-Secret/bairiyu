const find = (selector, root = document) => root.querySelector(selector);
const text = (element) => element?.textContent.trim().replace(/\s+/g, " ") || "";
const shown = (element) => {
  if (!element || element.closest(".hidden, [hidden]") || !element.getClientRects().length) return false;
  const fold = element.closest("details:not([open])");
  return !fold || fold === element || find(":scope > summary", fold)?.contains(element);
};
const ready = (button) => shown(button) && !button.disabled;

const ui = find("#ui");
const board = find("#county-board");
const latest = find("#folio-latest");
const drawer = find("#case-desk");
const drawerToggle = find("#case-desk > summary");
const tabs = [...drawer.querySelectorAll("[data-desk-tab]")];
const pending = find("#desk-other-pending");
const riskFilters = find("#risk-filters");
const leadDialog = find("#lead-dialog");
let riskFilter = "all";
const localGroups = new Map();
const markedReadings = new Map();
const strip = document.createElement("section");
strip.className = "attention-brief";
strip.setAttribute("aria-label", "眼下优先");
strip.hidden = true;
strip.innerHTML = `
  <div role="status"><span class="attention-tag"></span><strong class="attention-title"></strong><button type="button" class="attention-why mechanism-report-link" aria-haspopup="dialog" hidden><span></span> <small class="risk-link-caption">看原因与补救 ↗</small></button><span class="attention-detail"></span></div>
  <button type="button" class="attention-primary"><span></span><span class="attention-arrow" aria-hidden="true">›</span></button>
  <button type="button" class="attention-alternate" hidden></button>`;
find("#county-priority").append(strip);

const actionButton = find(".attention-primary", strip);
const alternateButton = find(".attention-alternate", strip);
let current;
let alternate;
let unread = shown(latest) && latest.hasAttribute("title");
let frame;
let marked = new Map();
const hintSelect = find("#campaign-hint-level");
const hintCopy = {
  frequent: "有关读数会标出推算风险。可提前办理的差务列在案头。新急险会截停行时。",
  balanced: "标出急险、限期公文和最需留意的一段堤。其余可到签押案头的预警页查阅。",
  less: "主动提示已发生的危机、来报和明确的期限。数值详解与预警页仍可随时查阅。",
};
const hintKey = "bairiyu.hint-level.v1";
let hintLevel = "balanced";
let seenUrgent = new Set();
function setHintLevel(level) {
  hintLevel = Object.hasOwn(hintCopy, level) ? level : "balanced";
  document.documentElement.dataset.campaignHints = hintLevel;
  hintSelect.value = hintLevel;
  find("#campaign-hint-description").textContent = hintCopy[hintLevel];
  schedule();
}

function follow(button) {
  if (ready(button)) button.click();
}

function selectDesk(tab) {
  for (const item of tabs) {
    const active = item.dataset.deskTab === tab;
    item.setAttribute("aria-selected", String(active));
    item.tabIndex = active ? 0 : -1;
    find("#" + item.getAttribute("aria-controls")).hidden = !active;
  }
}

function reveal(selector, place) {
  if (place && place.getAttribute("aria-pressed") !== "true") follow(place);
  requestAnimationFrame(() => requestAnimationFrame(() => {
    const target = find(selector);
    if (target?.closest("#river-chart")) find("#river-chart").open = true;
    if (!shown(target)) return;
    target.scrollIntoView({ block: "nearest", inline: "nearest" });
    if (!target.matches("button")) target.setAttribute("tabindex", "-1");
    target.focus({ preventScroll: true });
  }));
}

const revealRiver = (selector) => reveal(selector, find("#place-0"));

function caseHint(button) {
  if (!button) return;
  const level = button.classList.contains("urgent") ? "urgent" : "watch";
  const where = text(find(":scope > span:not(.case-seal)", button));
  const place = ["堤上", "衙内", "市井"].indexOf(where.split(" · ")[0]);
  return {
    level, tag: level === "urgent" ? "急报" : "待批",
    destination: "county-open:" + button.dataset.i,
    title: text(find("strong", button)), detail: [where, text(find("small", button))].filter(Boolean).join(" · "),
    button: "看原来报",
    go: () => find("#" + button.id + ":not([disabled])")?.click(),
    place: place >= 0 ? find("#place-" + place) : null,
  };
}

function riverHint(row) {
  if (!row) return;
  const button = row;
  const pin = find("#bank-" + button.dataset.i);
  const target = ready(button) ? button : find("#place-0");
  const bank = text(find(".bank-name", row));
  const margin = text(find(".bank-margin", row));
  const index = button.dataset.i;
  const showBank = () => revealRiver(`#river-compare button[data-i="${index}"]`);
  const mechanism = (node, title, evidence) => ({
    mechanismOpen: node, mechanismTitle: title, mechanismEvidence: evidence,
    mechanismKind: "reading", mechanismBank: index,
    mechanismWhen: [text(find("#day")), text(find("#hour-label"))].filter(Boolean).join(" · "),
  });
  switch (row.dataset.risk) {
    case "breach": {
      const blockedOnSupplies = find("#mouth-buy:not(.hidden):not([disabled])");
      return {
        level: "urgent", tag: "决口", title: bank + "口门未合",
        detail: text(find("#mouth-guide")),
        mechanism: mechanism("mouth", bank + "口门未合", text(find("#mouth-guide")) || "堤口敞开，须按工序合龙。"),
        button: blockedOnSupplies ? "看买料拟批" : "看堵口工序",
        go: () => blockedOnSupplies ? blockedOnSupplies.click() : revealRiver("#mouth-controls"),
        target: find("#place-0"), pin,
      };
    }
    case "over":
      return {
        level: "urgent", tag: "漫顶", title: bank + "已漫顶", detail: margin + " · 看本段水线和可用工料。",
        mechanism: mechanism("margin", bank + "已漫顶", margin + "。先判断还能否压住水势，也可及时转移居民。"),
        button: "定位险堤", go: showBank, target, pin,
      };
    case "close":
      return {
        level: "watch", tag: "堤情", title: bank + "水逼堤顶", detail: margin + " · 先核水线，再安排工料。",
        button: "定位险堤", go: showBank, target, pin,
      };
    case "unstable":
      return {
        level: "watch", tag: "堤情", title: bank + "堤身待验",
        detail: margin + " · 综合险度升高，宜先巡查渗水和裂缝。",
        button: "看堤段", go: () => revealRiver("#bank-" + button.dataset.i),
        target: find("#place-0"), pin,
      };
    case "soaked":
      return {
        level: "watch", tag: "堤情", title: bank + "堤身浸透偏深",
        detail: "先巡查堤脚，留意渗水和松动。",
        button: "看堤段", go: () => revealRiver("#bank-" + button.dataset.i),
        target: find("#place-0"), pin,
      };
  }
}

function linkedHint(selector, level, tag, title, label, reason) {
  const button = find(selector);
  if (!ready(button)) return;
  return {
    level, tag, title, detail: reason ?? button.title,
    button: label, go: () => follow(button), target: button,
  };
}

function forecastHints() {
  const items = [...document.querySelectorAll("#campaign-risk-list li[data-alert]")];
  return items.map((row) => {
    const button = find("button[data-act]", row);
    const link = find("[data-mechanism-open]", row);
    const marker = find(row.dataset.mark);
    const river = marker?.id.startsWith("bank-");
    return {
      row, key: row.dataset.alert, level: row.dataset.level, tag: row.dataset.topic,
      balanced: row.dataset.balanced === "true", limited: row.dataset.limited === "true",
      river: row.dataset.alert.startsWith("bank-") || ["口门", "堤防"].includes(row.dataset.topic),
      opening: row.dataset.topic === "备办" || row.dataset.alert === "shelter-food",
      destination: [button.dataset.act, button.dataset.id || button.dataset.i || "", row.dataset.reveal]
        .filter(Boolean).join(":"),
      title: link?.dataset.mechanismTitle || text(find("strong", row)), detail: row.dataset.short, button: text(button),
      mechanism: link?.dataset,
      target: river && !shown(marker) ? find("#river-chart > summary") : marker, place: river ? find("#place-0") : null,
      go: () => {
        button.click();
        if (row.dataset.reveal) reveal(row.dataset.reveal);
      },
    };
  });
}

function setMechanismData(button, mechanism) {
  for (const key of ["mechanismOpen", "mechanismTitle", "mechanismEvidence", "mechanismWhen", "mechanismKind", "mechanismDue", "mechanismBank", "mechanismAlert"]) {
    const value = mechanism?.[key];
    if (value) {
      if (button.dataset[key] !== value) button.dataset[key] = value;
    } else if (key in button.dataset) delete button.dataset[key];
  }
}

const localReadings = {
  grain: ["#art-grain", "粮仓警情"],
  silver: ["#art-silver", "库银吃紧"], labor: ["#art-labor", "夫役不足"],
  bundles: ["#art-bundles", "工料告急"],
  tax: ["#tax-last", "今夜预计短收"],
  clinic: ['#stats [data-mechanism-open="clinic"]', "病坊积压"],
  plague: ['#stats [data-mechanism-open="plague"]', "疫势升高"],
  stock: ['#stats [data-mechanism-open="stock"]', "粮市吃紧"],
  price: ['#stats [data-mechanism-open="price"]', "米价异常"],
  tilt: ['#stats [data-mechanism-open="tilt"]', "五方势倾"],
  coalition: ['#stats [data-mechanism-open="coalition"]', "联呈待办"],
  factions: ['#council-launch', "关系失衡"], accord: ['#council-launch', "约定将到期"],
  neighbors: ["#neighbors-launch", "来函待覆"],
  morale: ['#mood .mechanism-metric', "民心走低"], court: ['#court .mechanism-metric', "朝誉有变"],
  audit: ['#court .mechanism-metric', "御史核查"], gate: ["#river-risk-local", "南门待办"],
  case: ["#city-risk-local", "县案待办"], reserve: ["#art-grain", "可留高仓粮"],
  shelter: ["#city-risk-local", "安置待核"], porridge: ["#city-risk-local", "赈棚需补给"],
  population: ["#city-risk-local", "居民有变"],
  mouth: ["#river-risk-local", "口门未合"], diversion: ["#river-risk-local", "比较退水办法"],
  seep: ["#river-risk-local", "堤脚待查"], report: ["#river-risk-local", "可提前购塘报"],
};

function renderLocalRisks(hints) {
  const groups = new Map();
  const readings = new Map();
  for (const hint of hints.filter(item => item?.mechanism && !item.opening)) {
    const key = hint.key;
    const bank = hint.mechanism.mechanismBank;
    const byBank = key.startsWith("bank-");
    const [selector, label] = byBank
      ? ["#river-risk-local", ["西堤", "北堤", "东堤", "南堤"][Number(bank)] + (hint.level === "urgent" ? "有险" : "应留意")]
      : localReadings[hint.mechanism.mechanismOpen] || ["#city-risk-local", hint.tag];
    const anchor = find(selector);
    const target = anchor?.matches(".local-risks") || shown(anchor) ? anchor :
      find(hint.river ? "#river-risk-local" : "#city-risk-local");
    const specific = ({
      "relief-budget": "粮药争银",
      "clinic-observed": "病坊已积压",
    })[key];
    const availableLabel = key === "clinic" && anchor?.dataset.backlog !== "true" ? "病坊预警" : label;
    const item = { ...hint, label: hint.localLabel || specific || availableLabel };
    if (target.dataset.mechanismOpen === hint.mechanism.mechanismOpen) {
      if (!readings.has(target)) readings.set(target, item);
      continue;
    }
    const items = groups.get(target) || [];
    if (!items.some(other => other.mechanism.mechanismOpen === hint.mechanism.mechanismOpen &&
      other.mechanism.mechanismBank === hint.mechanism.mechanismBank)) items.push(item);
    groups.set(target, items);
  }
  for (const [reading, badge] of markedReadings) {
    if (readings.has(reading) && reading.contains(badge)) continue;
    badge.remove();
    reading.removeAttribute("data-reading-warning");
    reading.removeAttribute("aria-describedby");
    markedReadings.delete(reading);
  }
  for (const [reading, item] of readings) {
    let badge = markedReadings.get(reading);
    if (!badge) {
      badge = document.createElement("span");
      badge.className = "reading-risk";
      badge.dataset.readingRisk = "";
      badge.id = "reading-risk-" + item.mechanism.mechanismOpen;
      reading.append(badge);
      reading.setAttribute("aria-describedby", badge.id);
      markedReadings.set(reading, badge);
    }
    if (badge.textContent !== item.label) badge.textContent = item.label;
    if (reading.dataset.readingWarning !== item.level) reading.dataset.readingWarning = item.level;
    setMechanismData(badge, item.mechanism);
  }
  for (const [anchor, group] of localGroups) {
    if (groups.has(anchor)) continue;
    if (anchor === group) { group.replaceChildren(); group.hidden = true; }
    else group.remove();
    localGroups.delete(anchor);
  }
  for (const [anchor, items] of groups) {
    let group = localGroups.get(anchor);
    if (!group) {
      group = anchor;
      if (!anchor.matches(".local-risks")) {
        group = document.createElement("span");
        group.className = "local-risks local-risks-inline";
        anchor.after(group);
      }
      localGroups.set(anchor, group);
    }
    group.hidden = false;
    const keep = new Set();
    for (const item of items) {
      const id = "risk-entry-" + item.key;
      let chip = [...group.children].find(child => child.id === id);
      if (!chip) {
        chip = document.createElement("button");
        chip.type = "button";
        chip.id = id;
        chip.className = "local-risk";
        chip.setAttribute("aria-haspopup", "dialog");
        group.append(chip);
      }
      keep.add(chip);
      if (chip.textContent !== item.label) chip.textContent = item.label;
      if (chip.dataset.level !== item.level) chip.dataset.level = item.level;
      if (chip.title !== item.title) {
        chip.title = item.title;
        chip.setAttribute("aria-label", item.title + "，查看原因与补救");
      }
      setMechanismData(chip, item.mechanism);
    }
    for (const chip of group.children.length > keep.size ? [...group.children] : []) {
      if (!keep.has(chip)) chip.remove();
    }
  }
}

function renderRiskList(hints) {
  for (const {row, level} of hints) {
    row.hidden = riskFilter !== "all" && riskFilter !== level;
  }
  const count = hints.filter(({row}) => !row.hidden).length;
  find("#desk-risk-empty").hidden = count > 0;
  find("#desk-risk-empty").textContent = hints.length ? "这一栏暂时没有来报。" : "眼下没有预警。";
  for (const button of riskFilters.children) {
    const filter = button.dataset.riskFilter;
    const levelCount = hints.filter(item => item.level === filter).length;
    const title = ({all: "全部", urgent: "紧急", watch: "留意", opportunity: "可备办"})[filter];
    const label = filter === "all" ? title : title + " " + levelCount;
    if (button.textContent !== label) button.textContent = label;
    button.setAttribute("aria-pressed", String(riskFilter === filter));
  }
}

riskFilters.addEventListener("click", event => {
  const button = event.target.closest("[data-risk-filter]");
  if (!button) return;
  riskFilter = button.dataset.riskFilter;
  schedule();
});

function setBrief(hint, other) {
  current = hint;
  alternate = other;
  alternateButton.hidden = !other;
  const alternateContext = other?.opening ? null : other?.mechanism;
  setMechanismData(alternateButton, alternateContext);
  if (alternateContext) {
    if (!alternateButton.hasAttribute("aria-haspopup")) alternateButton.setAttribute("aria-haspopup", "dialog");
  } else if (alternateButton.hasAttribute("aria-haspopup")) alternateButton.removeAttribute("aria-haspopup");
  if (other) {
    const label = `另外可看 · ${other.title}`;
    const priority = other.level === "urgent" ? `另有紧要 · ${other.title}` : label;
    const caption = alternateContext ? priority + " ↗" : priority;
    if (alternateButton.textContent !== caption) alternateButton.textContent = caption;
    if (alternateButton.title !== (other.detail || "")) alternateButton.title = other.detail || "";
    if (alternateButton.dataset.level !== other.level) alternateButton.dataset.level = other.level;
  }
  strip.hidden = !hint;
  if (!hint) return;
  const why = find(".attention-why", strip);
  const explainHere = Boolean(hint.mechanism) && !hint.opening && ![...markedReadings.values()]
    .some(badge => badge.dataset.mechanismAlert && badge.dataset.mechanismAlert === hint.mechanism.mechanismAlert);
  why.hidden = !explainHere;
  find(".attention-title", strip).hidden = explainHere;
  setMechanismData(why, explainHere ? hint.mechanism : null);
  strip.dataset.level = hint.level;
  for (const [selector, value] of [
    [".attention-tag", hint.tag], [".attention-title", hint.title], [".attention-why > span", hint.title],
    [".attention-detail", hint.detail || ""], [".attention-primary > span", hint.button],
  ]) {
    const element = find(selector, strip);
    if (element.textContent !== value) element.textContent = value;
  }
}

function applyMarks(next) {
  for (const [element, attributes] of marked) {
    for (const name of Object.keys(attributes)) {
      if (!next.get(element)?.[name]) element.removeAttribute(name);
    }
  }
  for (const [element, attributes] of next) {
    for (const [name, value] of Object.entries(attributes)) {
      if (element.getAttribute(name) !== value) element.setAttribute(name, value);
    }
  }
  marked = next;
}

function refresh() {
  frame = undefined;
  const marks = new Map();
  const mark = (element, kind, level = "watch") => {
    if (!ready(element)) return;
    const attr = "data-attention-" + kind;
    const old = marks.get(element);
    if (old?.[attr] !== "urgent") marks.set(element, { ...old, [attr]: level });
  };
  let first;
  let second;
  const gate = find("#gate-operation");
  if (shown(gate)) {
    if (hintLevel === "frequent") {
      mark(find("#gate-place-1"), "focus", "urgent");
      mark(find("#gate-place-0"), "focus");
      mark(find("#gate-place-2"), "dot");
    }
    mark(find("#gate-folio"), "focus", "read");
  } else if (ui.matches("[data-arrival], [data-desk-intro]")) {
    mark(find("#field-guide .arrival-next"), "focus");
  } else if (shown(board)) {
    const openCase = find(".county-lead", board);
    const urgentCase = find(".county-lead.urgent", board);
    const neighbors = linkedHint("#neighbors-launch[data-concern='true']", "watch", "待回", "邻县有来信", "翻邻县簿");
    const council = linkedHint("#council-launch[data-concern='true']", "watch", "议事", "五方有事待议", "看各方诉求");
    const accountButton = find("#account-alert:not(.hidden)");
    const account = accountButton && { level: "read", tag: "待核", title: text(accountButton), button: "核对钱粮账",
      go: () => follow(find("#accounts-launch")), mechanism: accountButton.dataset.mechanismOpen ? accountButton.dataset : null };
    const routes = [neighbors && ["#neighbors-launch", "邻县来函"], council && ["#council-launch", "五方议事待办"]].filter(Boolean);
    const routeMarkup = routes.map(([selector, label]) => `<button type="button" class="county-archive" data-desk-route="${selector}">${label}</button>`).join("");
    if (pending.innerHTML !== routeMarkup) pending.innerHTML = routeMarkup;
    const allForecasts = forecastHints();
    const availableForecasts = allForecasts.filter(item => hintLevel === "frequent" ||
      (hintLevel === "balanced" ? item.balanced : item.limited));
    const taxButton = find('#tax-last[data-tax-posted="true"]');
    const postedTax = taxButton && { key: "tax-posted", level: "read", tag: "商税",
      title: "昨夜商税短收 · " + text(find("#tax-last-label")), localLabel: "昨夜短收",
      mechanism: taxButton.dataset };
    const clinicButton = find('#stats [data-mechanism-open="clinic"][data-overload="true"]');
    const clinic = clinicButton && !availableForecasts.some(item => item.key === "clinic") && {
      key: "clinic-observed", level: "read", tag: "病坊", title: text(clinicButton), mechanism: clinicButton.dataset,
    };
    renderLocalRisks([...availableForecasts, postedTax, clinic]);
    renderRiskList(allForecasts);
    const forecastCount = allForecasts.filter(item => item.level !== "opportunity").length;
    const urgentCount = allForecasts.filter(item => item.level === "urgent").length;
    const activeCount = document.querySelectorAll("#county-leads .county-lead").length + routes.length;
    const showForecasts = hintLevel !== "less" && forecastCount > 0;
    const showUrgent = hintLevel !== "less" && urgentCount > 0;
    const count = find("#desk-count");
    const urgentCountBadge = find("#desk-urgent-count");
    const label = showForecasts ? `预警 ${forecastCount}` : activeCount ? `待办 ${activeCount}` : "";
    count.hidden = !label;
    count.dataset.kind = showForecasts ? "forecast" : "pending";
    if (count.textContent !== label) count.textContent = label;
    urgentCountBadge.hidden = !showUrgent;
    if (showUrgent && urgentCountBadge.textContent !== `紧急 ${urgentCount}`)
      urgentCountBadge.textContent = `紧急 ${urgentCount}`;
    find("#desk-risk-tab").classList.toggle("has-urgent", showUrgent);
    const riskCounter = allForecasts.length ? String(allForecasts.length) : "";
    if (find("#campaign-risk-count").textContent !== riskCounter) find("#campaign-risk-count").textContent = riskCounter;
    for (const item of [neighbors, council, account]) {
      if (item) mark(item.target, "dot", item.level);
    }
    if (unread) mark(latest, "dot", "read");
    const playDesk = !find("#orders :is(.dispatch-draft, [data-act='nb-close'], [data-act='council-close'])")
      && !shown(find("#modal")) && !shown(find("#veil"));
    if (playDesk) {
      const rows = [...document.querySelectorAll("#river-compare button[data-risk]")];
      const impact = find("#river-board").dataset.impact;
      rows.sort((a, b) => Number(b.dataset.i === impact) - Number(a.dataset.i === impact));
      const active = ["breach", "over", "close", "unstable", "soaked"].flatMap(risk =>
        rows.filter(row => row.dataset.risk === risk).map(riverHint));
      const critical = active.find(hint => hint.level === "urgent");
      const forecast = availableForecasts;
      const urgent = forecast.filter(item => item.level === "urgent");
      const autoTime = find('#auto-time[aria-pressed="true"]');
      if (autoTime && hintLevel !== "less" && urgent.some(item => !seenUrgent.has(item.key))) follow(autoTime);
      seenUrgent = new Set(urgent.map(item => item.key));
      for (const item of forecast.filter(item => item.river)) mark(item.place, "dot", item.level);
      const waterEmergency = critical && { ...critical, river: true };
      const cases = [caseHint(urgentCase || openCase), neighbors, council].filter(Boolean);
      if (hintLevel === "less") {
        first = waterEmergency || urgent[0] || cases[0] || forecast[0] || account;
      } else {
        const actualCase = urgentCase && caseHint(urgentCase);
        const queue = [waterEmergency, ...urgent, actualCase,
          ...forecast.filter(item => item.level === "watch"), account, ...cases,
          ...forecast.filter(item => item.opening)].filter(Boolean);
        first = queue[0];
        const alternatives = queue.filter(item => item !== first && item.title !== first.title &&
          !(item.destination && item.destination === first.destination) &&
          !(first === waterEmergency && item.level === "urgent" && item.river));
        second = alternatives.find(item => item.level === "urgent" && item.tag !== first.tag)
          || alternatives.find(item => item.level === "urgent")
          || alternatives.find(item => item.tag !== first.tag);
      }
    }
    if (first) {
      mark(first.target, "focus", first.level);
      mark(first.pin, "focus", first.level);
      mark(first.place, "dot", first.level);
    }
  }
  applyMarks(marks);
  setBrief(first, second);
}

function schedule() {
  if (frame === undefined) frame = requestAnimationFrame(refresh);
}

actionButton.addEventListener("click", () => {
  drawer.open = false;
  current?.go();
});
alternateButton.addEventListener("click", () => {
  if (alternateButton.hasAttribute("data-mechanism-open")) return;
  drawer.open = false;
  alternate?.go();
});
for (const tab of tabs) {
  tab.addEventListener("click", () => selectDesk(tab.dataset.deskTab));
  tab.addEventListener("keydown", (event) => {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const next = tabs[(tabs.indexOf(tab) + step + tabs.length) % tabs.length];
    selectDesk(next.dataset.deskTab);
    next.focus();
  });
}
drawer.addEventListener("keydown", (event) => {
  if (event.key === "Escape" && drawer.open) {
    event.preventDefault();
    drawer.open = false;
    drawerToggle.focus();
  }
});
drawer.addEventListener("click", (event) => {
  const button = event.target.closest("button");
  if (button?.dataset.deskRoute) follow(find(button.dataset.deskRoute));
  if (button?.matches("[data-act], [data-desk-route]")) drawer.open = false;
});
find("#campaign-risk-list").addEventListener("click", (event) => {
  const row = event.target.closest("li[data-reveal]");
  if (event.target.closest("button[data-act]") && row?.dataset.reveal) reveal(row.dataset.reveal);
});
document.addEventListener("click", (event) => {
  const opensDetails = event.target.closest('[data-mechanism-open], [data-lead-open], [data-gloss-term], #lead-dialog');
  if (drawer.open && !drawer.contains(event.target) && !opensDetails && !leadDialog.open) drawer.open = false;
  if (event.target.closest('#folio-latest')) {
    unread = false;
    schedule();
  }
}, true);

new MutationObserver(() => {
  unread = true;
  schedule();
}).observe(latest, { attributes: true, attributeFilter: ["data-record"] });

const state = new MutationObserver((records) => {
  if (records.some(({ target }) => !strip.contains(target) &&
      !target.parentElement?.closest(".local-risks, #risk-filters, #desk-risk-empty") &&
      !target.matches?.(".local-risks, #risk-filters, #desk-risk-empty"))) schedule();
});
for (const selector of ["#ui", "#modal", "#veil", "#gate-operation"]) {
  const element = find(selector);
  if (!element) continue;
  state.observe(element, {
    subtree: true, childList: true, characterData: true, attributes: true,
    attributeFilter: ["class", "disabled", "open", "data-arrival", "data-desk-intro", "data-concern", "data-risk"],
  });
}
window.addEventListener("resize", schedule);
try { hintLevel = localStorage.getItem(hintKey) || "balanced"; } catch {}
setHintLevel(hintLevel);
hintSelect.addEventListener("change", () => {
  setHintLevel(hintSelect.value);
  try { localStorage.setItem(hintKey, hintLevel); } catch {}
});

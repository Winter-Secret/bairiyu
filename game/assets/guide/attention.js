const find = (selector, root = document) => root.querySelector(selector);
const text = (element) => element?.textContent.trim().replace(/\s+/g, " ") || "";
const shown = (element) => Boolean(element && !element.closest(".hidden, [hidden]") && element.getClientRects().length);
const ready = (button) => shown(button) && !button.disabled;

const ui = find("#ui");
const board = find("#county-board");
const latest = find("#folio-latest");
const drawer = find("#case-desk");
const drawerToggle = find("#case-desk > summary");
const tabs = [...drawer.querySelectorAll("[data-desk-tab]")];
const pending = find("#desk-other-pending");
const strip = document.createElement("section");
strip.className = "attention-brief";
strip.setAttribute("aria-label", "眼下优先");
strip.hidden = true;
strip.innerHTML = `
  <div role="status"><span class="attention-tag"></span><strong class="attention-title"></strong><button type="button" class="attention-why mechanism-report-link" aria-haspopup="dialog" hidden></button><span class="attention-detail"></span></div>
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
  frequent: "预警尚未发生的险情，给出按现状推算的时间、后果和补救入口。新急险会截停「行时」和「候至有事」。",
  balanced: "显示紧要风险、已来的限期公文和少量开局建议。急险会截停「行时」和「候至有事」。",
  less: "只标出已收到的来报、急案和抢险进度。",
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
  const openDraft = () => {
    find(`#river-compare button[data-i="${index}"]:not([disabled])`)?.click();
  };
  switch (row.dataset.risk) {
    case "breach": {
      const blockedOnSupplies = find("#mouth-buy:not(.hidden):not([disabled])");
      return {
        level: "urgent", tag: "决口", title: bank + "口门未合",
        detail: text(find("#mouth-guide")),
        button: blockedOnSupplies ? "看买料拟批" : "看堵口工序",
        go: () => blockedOnSupplies ? blockedOnSupplies.click() : revealRiver("#mouth-controls"),
        target: find("#place-0"), pin,
      };
    }
    case "over":
      return {
        level: "urgent", tag: "漫顶", title: bank + "已漫顶", detail: margin + " · 看本段水线和可用工料。",
        button: "看本段拟批", go: openDraft, target, pin,
      };
    case "close":
      return {
        level: "watch", tag: "堤情", title: bank + "水逼堤顶", detail: margin + " · 先核水线，再安排工料。",
        button: "看本段拟批", go: openDraft, target, pin,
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
      key: row.dataset.alert, level: row.dataset.level, tag: row.dataset.topic,
      river: row.dataset.alert.startsWith("bank-") || ["口门", "堤防"].includes(row.dataset.topic),
      opening: row.dataset.topic === "备办" || row.dataset.alert === "shelter-food",
      title: text(find("strong", row)), detail: row.dataset.short, button: text(button),
      mechanism: link?.dataset,
      target: river && !shown(marker) ? find("#river-chart > summary") : marker, place: river ? find("#place-0") : null,
      go: () => {
        button.click();
        if (row.dataset.reveal) reveal(row.dataset.reveal);
      },
    };
  });
}

function setBrief(hint, other) {
  current = hint;
  alternate = other;
  alternateButton.hidden = !other;
  if (other) {
    const label = `另外可看 · ${other.title}`;
    const caption = other.level === "urgent" ? `另有紧要 · ${other.title}` : label;
    if (alternateButton.textContent !== caption) alternateButton.textContent = caption;
    if (alternateButton.title !== (other.detail || "")) alternateButton.title = other.detail || "";
    if (alternateButton.dataset.level !== other.level) alternateButton.dataset.level = other.level;
  }
  strip.hidden = !hint;
  if (!hint) return;
  const why = find(".attention-why", strip);
  why.hidden = !hint.mechanism;
  find(".attention-title", strip).hidden = Boolean(hint.mechanism);
  for (const key of ["mechanismOpen", "mechanismTitle", "mechanismEvidence", "mechanismWhen", "mechanismKind", "mechanismDue", "mechanismBank"]) {
    const value = hint.mechanism?.[key];
    if (value) {
      if (why.dataset[key] !== value) why.dataset[key] = value;
    } else delete why.dataset[key];
  }
  strip.dataset.level = hint.level;
  for (const [selector, value] of [
    [".attention-tag", hint.tag], [".attention-title", hint.title], [".attention-why", hint.title],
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
    const report = unread && !latest.classList.contains("hidden") && {
      level: "read", tag: "回执", title: latest.title.replace(/^最新回执 · /, ""), button: "看回报", go: () => latest.click(),
    };
    const routes = [neighbors && ["#neighbors-launch", "邻县来函"], council && ["#council-launch", "五方议事待办"]].filter(Boolean);
    const routeMarkup = routes.map(([selector, label]) => `<button type="button" class="county-archive" data-desk-route="${selector}">${label}</button>`).join("");
    if (pending.innerHTML !== routeMarkup) pending.innerHTML = routeMarkup;
    const availableForecasts = hintLevel === "less" ? [] : forecastHints().filter(item =>
      hintLevel === "frequent" || item.level === "urgent" || item.opening);
    const urgentCount = availableForecasts.filter(item => item.level === "urgent").length;
    const activeCount = document.querySelectorAll("#county-leads .county-lead").length + routes.length;
    const shortCount = [activeCount ? `待办 ${activeCount}` : "", urgentCount ? `紧要 ${urgentCount}` : ""].filter(Boolean).join(" · ");
    if (find("#desk-count").textContent !== shortCount) find("#desk-count").textContent = shortCount;
    find("#desk-risk-empty").hidden = availableForecasts.length > 0;
    const riskCounter = availableForecasts.length ? String(availableForecasts.length) : "";
    if (find("#campaign-risk-count").textContent !== riskCounter) find("#campaign-risk-count").textContent = riskCounter;
    for (const item of [neighbors, council, account, hintLevel === "frequent" && report]) {
      if (item) mark(item.target, "dot", item.level);
    }
    const playDesk = !find("#orders :is(.dispatch-draft, [data-act='nb-close'], [data-act='council-close'])")
      && !shown(find("#modal")) && !shown(find("#veil"));
    if (playDesk) {
      const rows = [...document.querySelectorAll("#river-compare button[data-risk]")];
      const impact = find("#river-board").dataset.impact;
      rows.sort((a, b) => Number(b.dataset.i === impact) - Number(a.dataset.i === impact));
      const active = ["breach", "over", "close", "soaked"].flatMap(risk =>
        rows.filter(row => row.dataset.risk === risk).map(riverHint));
      const critical = active.find(hint => hint.level === "urgent");
      const forecast = availableForecasts;
      const urgent = forecast.filter(item => item.level === "urgent");
      const autoTime = find('#auto-time[aria-pressed="true"]');
      if (autoTime && urgent.some(item => !seenUrgent.has(item.key))) follow(autoTime);
      seenUrgent = new Set(urgent.map(item => item.key));
      for (const item of forecast) {
        mark(item.target, "dot", item.level);
        mark(item.place, "dot", item.level);
      }
      const waterEmergency = critical && { ...critical, river: true };
      const cases = [caseHint(urgentCase || openCase), neighbors, council].filter(Boolean);
      if (hintLevel === "less") {
        first = waterEmergency || cases[0] || report;
      } else {
        const otherWork = [account, ...forecast.filter(item => !item.river && !item.opening),
          ...cases, ...forecast.filter(item => item.opening)].filter(Boolean);
        const riverWork = forecast.find(item => item.river);
        first = waterEmergency || urgent[0] || otherWork[0] || riverWork
          || (hintLevel === "frequent" ? report : undefined);
        if (first?.river) {
          second = urgent.find(item => !item.river) || otherWork[0];
        } else if (first) {
          second = urgent.find(item => item !== first)
            || otherWork.find(item => item.opening && item !== first)
            || riverWork;
        }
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
  if (drawer.open && !drawer.contains(event.target)) drawer.open = false;
  if (event.target.closest("#folio-latest")) {
    unread = false;
    schedule();
  }
}, true);

new MutationObserver(() => {
  unread = true;
  schedule();
}).observe(latest, { attributes: true, attributeFilter: ["data-record"] });

const state = new MutationObserver((records) => {
  if (records.some(({ target }) => !strip.contains(target))) schedule();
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

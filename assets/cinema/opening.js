const asset = (name) => new URL(name, import.meta.url).href;
const duration = 34_200;
const shots = [
  { name: "desk", at: 0, hold: 4740, rain: 0.18, zoom: [1.04, 1.12], move: ["0%", "1.4%"], focus: "48% 49%" },
  { name: "doze", at: 4740, hold: 2210, rain: 0.12, zoom: [1.035, 1.09], move: ["0%", "0%"], focus: "48% 49%" },
  { name: "order", at: 6950, hold: 4750, rain: 0, zoom: [1.10, 1.04], move: ["-1.4%", "0%"] },
  { name: "breach", at: 11700, hold: 4800, rain: 1, fog: true, zoom: [1.03, 1.12], move: ["0%", "-1.4%"], focus: "52% 54%" },
  { name: "flight", at: 16500, hold: 5100, rain: 0.83, fog: true, zoom: [1.09, 1.03], move: ["1.5%", "0%"], focus: "50% 54%" },
  { name: "wake", at: 21600, hold: 7950, rain: 0.12, zoom: [1.08, 1.035], move: ["-1.3%", "0%"], focus: "53% 48%" },
  { name: "door", at: 29550, hold: 4650, rain: 0.55, zoom: [1.04, 1.10], move: ["0%", "0%"], focus: "50% 54%" },
];
const captions = [
  { from: 7170, to: 11300, speaker: "顾衡", text: "撤一班河工去运粮。堤脚，明早再查。" },
  { from: 18200, to: 20900, speaker: "顾衡", text: "那张批……是我签的。" },
  { from: 22000, to: 24620, speaker: "师爷", text: "大人，您做噩梦了。" },
  { from: 24620, to: 29480, speaker: "师爷", text: "老杜刚从东堤回来，说有件堤上的事，要当面禀您。" },
];

const dialog = document.createElement("dialog");
dialog.className = "bairiyu-opening";
dialog.setAttribute("aria-label", "百日雨·黄河治水模拟器开场动画");
dialog.innerHTML = `
  <div class="opening-screen" aria-hidden="true">
    <canvas class="opening-weather"></canvas>
    <div class="opening-tone"></div>
    <div class="opening-blink"></div>
  </div>
  <div class="opening-location" hidden></div>
  <p class="opening-title" hidden>百日雨<span class="opening-title-sub">·黄河治水模拟器</span></p>
  <div class="opening-subtitles" aria-live="polite"></div>
  <div class="opening-actions">
    <button type="button" data-opening-mute aria-pressed="false">静音</button>
    <button type="button" data-opening-skip autofocus>跳过开场</button>
  </div>
  <div class="opening-progress" aria-hidden="true"><i></i></div>`;
document.body.append(dialog);

const screen = dialog.querySelector(".opening-screen");
const canvas = dialog.querySelector("canvas");
const ctx = canvas.getContext("2d");
const locationLabel = dialog.querySelector(".opening-location");
const title = dialog.querySelector(".opening-title");
const subtitles = dialog.querySelector(".opening-subtitles");
const muteButton = dialog.querySelector("[data-opening-mute]");
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
const drops = Array.from({ length: 175 }, () => ({
  x: Math.random(), y: Math.random(), speed: 0.35 + Math.random() * 0.73,
  length: 8 + Math.random() * 26, alpha: 0.06 + Math.random() * 0.16,
}));
for (const shot of shots) {
  const img = new Image();
  img.className = "opening-shot";
  img.alt = "";
  img.decoding = "async";
  img.style.setProperty("--hold", `${shot.hold}ms`);
  img.style.setProperty("--from-zoom", shot.zoom[0]);
  img.style.setProperty("--to-zoom", shot.zoom[1]);
  img.style.setProperty("--from-x", shot.move[0]);
  img.style.setProperty("--to-x", shot.move[1]);
  if (shot.focus) img.style.setProperty("--focus", shot.focus);
  img.src = asset(`${shot.name}.jpg`);
  screen.insertBefore(img, canvas);
  shot.image = img;
}

function soundscape(muted) {
  const Audio = window.AudioContext || window.webkitAudioContext;
  if (!Audio) return { update() {}, mute() {}, close() {} };
  let audio;
  try { audio = new Audio(); } catch { return { update() {}, mute() {}, close() {} }; }
  const master = audio.createGain();
  master.gain.value = muted ? 0 : 0.82;
  master.connect(audio.destination);
  const weather = audio.createGain();
  weather.gain.value = 0.10;
  const filter = audio.createBiquadFilter();
  filter.type = "lowpass";
  filter.frequency.value = 1100;
  const white = audio.createBuffer(1, audio.sampleRate * 3, audio.sampleRate);
  const data = white.getChannelData(0);
  for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
  const rain = audio.createBufferSource();
  rain.buffer = white;
  rain.loop = true;
  rain.connect(filter).connect(weather).connect(master);
  rain.start();
  audio.resume().catch(() => {});

  let closed = false;
  const voice = {};
  for (const name of ["order", "wake", "regret"]) {
    fetch(asset(`${name}.mp3`))
      .then((response) => response.arrayBuffer())
      .then((bytes) => closed ? null : audio.decodeAudioData(bytes))
      .then((buffer) => { if (buffer) voice[name] = buffer; })
      .catch(() => {});
  }

  function pulse(volume, frequency, length) {
    const time = audio.currentTime;
    const body = audio.createOscillator();
    const tail = audio.createGain();
    body.type = "sine";
    body.frequency.setValueAtTime(frequency, time);
    body.frequency.exponentialRampToValueAtTime(frequency * 0.64, time + length);
    tail.gain.setValueAtTime(0.001, time);
    tail.gain.exponentialRampToValueAtTime(volume, time + 0.026);
    tail.gain.exponentialRampToValueAtTime(0.001, time + length);
    body.connect(tail).connect(master);
    body.start(time);
    body.stop(time + length);
  }

  const cues = [
    { at: 5670, play: () => pulse(0.12, 58, 0.52) },
    { at: 6260, play: () => pulse(0.09, 56, 0.38) },
    { at: 7020, play: () => pulse(0.17, 142, 0.22) },
    { at: 7170, line: "order" },
    { at: 11700, play: () => pulse(0.31, 62, 2.6) },
    { at: 18200, line: "regret" },
    { at: 20300, play: () => pulse(0.11, 52, 0.56) },
    { at: 21600, play: () => pulse(0.12, 83, 0.38) },
    { at: 22000, line: "wake" },
    ...[30300, 30620, 30960].map((at) => ({ at, play: () => pulse(0.125, 158, 0.15) })),
  ];
  let nextCue = 0;
  let lastShot;
  return {
    update(elapsed, name) {
      if (name !== lastShot) {
        const levels = { desk: 0.10, doze: 0.07, order: 0.045, breach: 0.43, flight: 0.28, wake: 0.065, door: 0.16 };
        const cutoffs = { desk: 1250, doze: 730, order: 540, breach: 2100, flight: 1700, wake: 940, door: 2000 };
        weather.gain.setTargetAtTime(levels[name], audio.currentTime, 0.16);
        filter.frequency.setTargetAtTime(cutoffs[name], audio.currentTime, 0.16);
        lastShot = name;
      }
      while (nextCue < cues.length && elapsed >= cues[nextCue].at) {
        const cue = cues[nextCue];
        if (cue.line) {
          const buffer = voice[cue.line];
          if (!buffer && elapsed - cue.at < 380) return;
          if (buffer && elapsed - cue.at < buffer.duration * 1000) {
            const source = audio.createBufferSource();
            source.buffer = buffer;
            if (cue.line === "regret") {
              const delay = audio.createDelay(0.5);
              const echo = audio.createGain();
              delay.delayTime.value = 0.16;
              echo.gain.value = 0.20;
              source.connect(delay).connect(echo).connect(master);
            }
            source.connect(master);
            source.start(0, (elapsed - cue.at) / 1000);
          }
        } else if (elapsed - cue.at < 180) {
          cue.play();
        }
        nextCue++;
      }
    },
    mute(value) { master.gain.setTargetAtTime(value ? 0 : 0.82, audio.currentTime, 0.05); },
    pause() { audio.suspend().catch(() => {}); },
    resume() { audio.resume().catch(() => {}); },
    close() { closed = true; audio.close().catch(() => {}); },
  };
}

function drawWeather(elapsed, shot) {
  if (!ctx || reducedMotion.matches) return;
  const width = screen.clientWidth;
  const height = screen.clientHeight;
  if (canvas.width !== width || canvas.height !== height) {
    canvas.width = width;
    canvas.height = height;
  }
  ctx.clearRect(0, 0, width, height);
  if (shot.fog && width > 0) {
    const travel = (Math.sin(elapsed / 1500) + 1) / 2;
    const x = width * (0.24 + travel * 0.52);
    const y = height * 0.72;
    const mist = ctx.createRadialGradient(x, y, 0, x, y, width * 0.38);
    mist.addColorStop(0, shot.name === "breach" ? "#d6c5a62b" : "#c3c4bd18");
    mist.addColorStop(1, "#c3c4bd00");
    ctx.fillStyle = mist;
    ctx.fillRect(0, height * 0.29, width, height * 0.71);
  }
  for (let i = 0; i < drops.length * shot.rain; i++) {
    const drop = drops[i];
    const x = width * ((drop.x - elapsed * drop.speed / 16000 % 1 + 1) % 1);
    const y = height * ((drop.y + elapsed * drop.speed / 1250) % 1);
    ctx.strokeStyle = `rgba(221,226,211,${drop.alpha * (shot.rain > 0.5 ? 1 : 0.62)})`;
    ctx.lineWidth = i % 6 === 0 ? 1.1 : 0.55;
    ctx.beginPath();
    ctx.moveTo(x, y);
    ctx.lineTo(x - drop.length * 0.26, y + drop.length);
    ctx.stroke();
  }
}

let playing = null;
let bypass = null;
let muted = false;

function finish() {
  if (!playing) return;
  const { frame, sound, next } = playing;
  playing = null;
  cancelAnimationFrame(frame);
  sound.close();
  dialog.close();
  if (!next?.isConnected) return;
  bypass = next;
  try { next.click(); } finally { bypass = null; }
}

function tick(time) {
  if (!playing) return;
  const elapsed = time - playing.started;
  if (elapsed >= duration) {
    finish();
    return;
  }

  const shot = shots.findLast(({ at }) => elapsed >= at) || shots[0];
  if (shot !== playing.shot) {
    playing.shot?.image.classList.remove("is-current");
    shot.image.classList.add("is-current");
    playing.shot = shot;
    locationLabel.hidden = !["desk", "doze", "order"].includes(shot.name);
    locationLabel.textContent = shot.name === "order" ? "梦中" : "祥符县署 · 连雨数日";
    title.hidden = shot.name !== "door";
  }
  const blink = elapsed >= 5470 && elapsed < 6950 ? "doze"
    : elapsed >= 21600 && elapsed < 22150 ? "wake" : "";
  if (dialog.dataset.blink !== blink) dialog.dataset.blink = blink;

  const caption = captions.find(({ from, to }) => elapsed >= from && elapsed < to);
  if (caption !== playing.caption) {
    playing.caption = caption;
    subtitles.replaceChildren();
    if (caption) {
      const speaker = document.createElement("span");
      const line = document.createElement("span");
      speaker.className = "opening-speaker";
      line.className = "opening-line";
      speaker.textContent = caption.speaker;
      line.textContent = caption.text;
      subtitles.append(speaker, line);
    }
  }

  playing.sound.update(elapsed, shot.name);
  drawWeather(elapsed, shot);
  dialog.style.setProperty("--progress", elapsed / duration);
  playing.frame = requestAnimationFrame(tick);
}

function start(next) {
  dialog.dataset.blink = "";
  title.hidden = true;
  subtitles.replaceChildren();
  for (const { image } of shots) image.classList.remove("is-current");
  dialog.showModal();
  playing = { started: performance.now(), next, sound: soundscape(muted) };
  tick(playing.started);
}

muteButton.addEventListener("click", () => {
  muted = !muted;
  muteButton.setAttribute("aria-pressed", String(muted));
  muteButton.textContent = muted ? "恢复声音" : "静音";
  playing?.sound.mute(muted);
});
dialog.querySelector("[data-opening-skip]").addEventListener("click", finish);
dialog.addEventListener("cancel", (event) => {
  event.preventDefault();
  finish();
});

document.addEventListener("visibilitychange", () => {
  if (!playing) return;
  if (document.hidden) {
    playing.pausedAt = performance.now();
    cancelAnimationFrame(playing.frame);
    for (const { image } of shots) image.style.animationPlayState = "paused";
    playing.sound.pause?.();
  } else if (playing.pausedAt !== undefined) {
    const now = performance.now();
    playing.started += now - playing.pausedAt;
    delete playing.pausedAt;
    for (const { image } of shots) image.style.animationPlayState = "";
    playing.sound.resume?.();
    tick(now);
  }
});

document.addEventListener("click", (event) => {
  const button = event.target.closest?.("button");
  if (!button || button === bypass || typeof dialog.showModal !== "function") return;
  const replay = button.hasAttribute("data-opening-replay");
  const action = button.dataset.act;
  const newGame = button.closest("#veil .home-actions") &&
    (action === "new-run" || (action === "start" && !button.classList.contains("trial")));
  if (!replay && !newGame) return;
  event.preventDefault();
  event.stopImmediatePropagation();
  if (!playing) start(replay ? null : button);
}, true);

const home = document.querySelector("#veil-inner");
function addReplay() {
  const nav = home?.querySelector(".home-reading");
  if (!nav || nav.querySelector("[data-opening-replay]") || typeof dialog.showModal !== "function") return;
  const button = document.createElement("button");
  button.type = "button";
  button.dataset.openingReplay = "";
  button.setAttribute("aria-haspopup", "dialog");
  button.textContent = "观看开场";
  nav.append(button);
}
if (home) {
  const observer = new MutationObserver(addReplay);
  observer.observe(home, { childList: true });
  addReplay();
}

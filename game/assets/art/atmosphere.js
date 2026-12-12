// 画面上的雨、水光和灯色由游戏状态驱动。图像按地点整幅换景。
const scenes = [
  {
    file: "river.jpg",
    water: [[0, .445], [1, .455], [1, .765], [.69, .755], [.47, .89], [.28, .735], [.14, .62], [0, .53]],
  },
  {
    file: "office.jpg",
    window: [[.297, .269], [.391, .306], [.39, .543], [.297, .557]],
    lights: [[.728, .592, .115]],
  },
  {
    file: "street.jpg",
    water: [[.55, .572], [.90, .576], [1, .59], [1, 1], [0, 1], [0, .81], [.34, .686]],
    lights: [[.124, .332, .071], [.953, .456, .05]],
    runoff: [[.164, .284, .47], [.255, .343, .38], [.376, .384, .31], [.474, .411, .21], [.902, .42, .25]],
  },
];

function loadArt(file) {
  const image = new Image();
  image.src = new URL(`./assets/art/${file}`, document.baseURI).href;
  return image;
}

for (const scene of scenes) {
  scene.image = loadArt(scene.file);
}
const dryStreet = loadArt("street-dry.jpg");
const recededStreet = loadArt("street-receded.webp");
const reliefStreet = loadArt("street-relief.webp");
const cargoSkiff = loadArt("relief-skiff.webp");

const fract = (v) => v - Math.floor(v);
const hash = (v) => fract(Math.sin(v * 27.119 + 138.77) * 43758.5453);
const between = (a, b, ratio) => a + (b - a) * ratio;
const unit = (value) => Math.min(1, Math.max(0, value));
const smooth = (value) => value * value * (3 - 2 * value);
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
const incoming = document.createElement("canvas");
let surface;
let context;
let incomingContext;
let lastFrame = -1;
let lastScene = -1;
let streetWater;
let streetRelief;
let observedRun;
let sawStreetFlood = false;
let pavement;

function cover(image, w, h, offsetX, offsetY) {
  const scale = Math.max(w / image.naturalWidth, h / image.naturalHeight) * 1.014;
  const width = image.naturalWidth * scale;
  const height = image.naturalHeight * scale;
  return [(w - width) / 2 + offsetX, (h - height) / 2 + offsetY, width, height];
}

function clip(ctx, frame, path) {
  const [x, y, w, h] = frame;
  ctx.beginPath();
  path.forEach(([u, v], i) => i ? ctx.lineTo(x + u * w, y + v * h) : ctx.moveTo(x + u * w, y + v * h));
  ctx.closePath();
  ctx.clip();
}

function rain(ctx, w, h, time, strength) {
  const count = Math.round(240 * unit(strength) ** .62);
  const slant = .14 + .14 * strength;
  for (let layer = 0; layer < 2; layer++) {
    ctx.beginPath();
    for (let i = 0; i < count / (layer + 1); i++) {
      const depth = hash(i + layer * 193);
      const length = h * (.012 + depth * .018);
      const x = fract(hash(i + layer * 373 + .7) - time * .032 * (1 + depth)) * w;
      const y = fract(hash(i + layer * 251 + 22.7) + time * (.29 + depth * .5)) * (h + 2 * length) - length;
      ctx.moveTo(x, y);
      ctx.lineTo(x - length * slant, y + length);
    }
    ctx.strokeStyle = layer ? "rgba(237,240,224,.20)" : "rgba(210,226,220,.22)";
    ctx.lineWidth = Math.max(0.6, h * (layer ? .0013 : .00085));
    ctx.stroke();
  }
}

function surfaceWater(ctx, scene, frame, time, level, wet, coverage = 1, shift = 0, distortion = 1) {
  const [x, y, w, h] = frame;
  const river = scene === scenes[0];
  ctx.save();
  clip(ctx, frame, scene.water);
  const count = river ? 18 : 13;
  const first = river ? .445 : .57;
  const last = river ? .92 : 1;
  const step = (last - first) / count;
  const drift = river ? between(.053 + .055 * level, -.124, shift) : .021;
  const image = scene.image;
  ctx.globalAlpha = (river ? .34 : .21) * coverage * distortion;
  for (let band = 0; distortion > .01 && band < count; band++) {
    const v = first + step * band;
    const n = Math.sin(time * 1.7 + v * 48) + Math.sin(time * 2.9 - v * 31);
    const displacement = n * w * (.0007 + level * .0009) * ((v - first) / (last - first));
    ctx.drawImage(image, 0, v * image.naturalHeight, image.naturalWidth,
      step * image.naturalHeight, x + displacement, y + v * h, w, step * h + .55);
  }
  ctx.globalAlpha = 1;
  ctx.lineWidth = Math.max(.55, h * .00095);
  for (let i = 0; i < 67; i++) {
    const depth = hash(i + 58.3);
    const phase = fract(time * (.47 + depth * .27) + hash(i + .36));
    const yy = y + h * between(first, last, depth);
    const xx = x + w * fract(hash(i + 191.3) + time * drift * (depth + .3));
    const span = w * (.006 + depth * .021) * (.4 + phase * .6);
    ctx.strokeStyle = `rgba(237,224,177,${coverage * (0.046 + wet * .10 + level * .055) * Math.sin(Math.PI * phase)})`;
    ctx.beginPath();
    ctx.moveTo(xx - span, yy);
    ctx.quadraticCurveTo(xx, yy - span * .15, xx + span, yy);
    ctx.stroke();
  }
  for (let i = 0; i < Math.round(14 + 34 * wet); i++) {
    const depth = hash(i + 212);
    const age = fract(time * (.63 + hash(i + 7) * .22) + hash(i + 192));
    const cycle = Math.floor(time * (.63 + hash(i + 7) * .22) + hash(i + 192));
    const yy = y + h * between(first + .04, last, depth);
    const xx = x + w * hash(i + cycle * 67.2 + 473);
    const radius = h * (.001 + depth * .018) * (.12 + age);
    ctx.strokeStyle = `rgba(247,232,195,${coverage * wet * .29 * (1 - age)})`;
    ctx.beginPath();
    ctx.ellipse(xx, yy, radius, radius * (.18 + .17 * depth), 0, 0, 2 * Math.PI);
    ctx.stroke();
  }
  ctx.restore();
}

function glow(ctx, x, y, radius, color, alpha) {
  const glow = ctx.createRadialGradient(x, y, 0, x, y, radius);
  glow.addColorStop(0, `rgba(${color},${alpha})`);
  glow.addColorStop(1, `rgba(${color},0)`);
  ctx.fillStyle = glow;
  ctx.fillRect(x - radius, y - radius, radius * 2, radius * 2);
}

function eaveRunoff(ctx, frame, edges, time, strength) {
  const [x, y, w, h] = frame;
  ctx.lineWidth = Math.max(.65, h * .00115);
  edges.forEach(([u, v, fall], i) => {
    const phase = time * (1.7 + hash(i + 8));
    for (let drop = 0; drop < 6; drop++) {
      const age = fract(phase + drop / 6);
      const distance = age * age * h * fall;
      const xx = x + u * w + (hash(drop + i * 55) - .5) * w * .009 - distance * .016;
      const yy = y + v * h + distance;
      ctx.strokeStyle = `rgba(226,225,200,${strength * (.18 + age * .28)})`;
      ctx.beginPath();
      ctx.moveTo(xx, yy);
      ctx.lineTo(xx - h * .0006, yy + h * (.006 + age * .018));
      ctx.stroke();
    }
  });
}

function lanternWater(ctx, scene, frame, time, darkness, coverage) {
  const [x, y, w, h] = frame;
  ctx.save();
  clip(ctx, frame, scene.water);
  ctx.globalCompositeOperation = "screen";
  ctx.lineWidth = Math.max(.8, h * .0025);
  for (const [u, , radius] of scene.lights) {
    for (let i = 0; i < 18; i++) {
      const depth = i / 18;
      const xx = x + u * w + h * .011 * Math.sin(time * 2.6 + depth * 31);
      const yy = y + (.71 + depth * .27) * h;
      const length = radius * h * (.04 + .18 * hash(i + 21.3));
      const glint = .4 + .6 * Math.sin(time * 3.1 + depth * 60) ** 2;
      ctx.strokeStyle = `rgba(243,166,70,${coverage * (.055 + darkness * .26) * glint * (1 - depth * .8)})`;
      ctx.beginPath();
      ctx.moveTo(xx - length, yy);
      ctx.lineTo(xx + length, yy);
      ctx.stroke();
    }
  }
  ctx.restore();
}

function skiff(ctx, frame, progress, time) {
  const [x, y, w, h] = frame;
  const scale = (h / 930) * between(1, .64, progress);
  ctx.save();
  ctx.translate(x + w * between(.26, .79, progress), y + h * between(.63, .51, progress) + Math.sin(time * 3) * scale * 1.7);
  ctx.scale(scale, scale);
  ctx.strokeStyle = "rgba(234,204,152,.42)";
  ctx.lineWidth = 1.15;
  for (let i = 0; i < 3; i++) {
    const age = fract(time * .58 + i / 3);
    ctx.globalAlpha = (1 - age) * .72;
    ctx.beginPath();
    ctx.ellipse(-38 - age * 39, 2, 28 + age * 20, 2 + 5 * age, 0, 0, Math.PI);
    ctx.stroke();
  }
  ctx.globalAlpha = 1;
  if (cargoSkiff.naturalWidth) {
    const boatWidth = 114;
    const boatHeight = boatWidth * cargoSkiff.naturalHeight / cargoSkiff.naturalWidth;
    ctx.drawImage(cargoSkiff, -boatWidth / 2, 2 - boatHeight, boatWidth, boatHeight);
  } else {
    ctx.fillStyle = "#362b20";
    ctx.beginPath();
    ctx.moveTo(-28, -2); ctx.quadraticCurveTo(0, 1, 28, -5);
    ctx.quadraticCurveTo(18, 9, -22, 6); ctx.closePath(); ctx.fill();
    ctx.fillStyle = "#9b744a";
    ctx.fillRect(-11, -7, 18, 6);
  }
  ctx.restore();
}

function drawScene(ctx, id, w, h, time, level, strength, darkness, flash, boat, shake, shift, breach) {
  const scene = scenes[id];
  const street = id === 2;
  const relief = street && reliefStreet.naturalWidth ? streetRelief : 0;
  const image = street && streetWater < .998 ? pavement : scene.image;
  const frame = cover(image, w, h, Math.sin(time * .17) * w * .003 + shake * w * .002 * Math.sin(time * 57),
    Math.cos(time * .13) * h * .002 + shake * h * .002 * Math.cos(time * 50));
  const [x, y, width, height] = frame;
  ctx.drawImage(relief > .998 ? reliefStreet : image, ...frame);
  if (id === 0) {
    surfaceWater(ctx, scene, frame, time, level, strength, 1, shift);
    if (breach > 0) {
      ctx.save(); clip(ctx, frame, scene.water);
      glow(ctx, x + width * .65, y + height * .51, height * .23, "221,178,119", breach * .27);
      ctx.restore();
    }
  }
  if (street && streetWater > .002) {
    if (image === pavement && relief < .998) {
      ctx.globalAlpha = streetWater;
      ctx.drawImage(scene.image, ...frame);
    }
    if (relief > .002 && relief <= .998) {
      ctx.globalAlpha = relief;
      ctx.drawImage(reliefStreet, ...frame);
    }
    ctx.globalAlpha = 1;
    surfaceWater(ctx, scene, frame, time, level, strength, streetWater, 0, 1 - relief);
  }
  if (id === 0 && boat > .01) skiff(ctx, frame, boat, time);

  ctx.fillStyle = `rgba(19,31,42,${darkness * (id === 1 ? .32 : .48)})`;
  ctx.fillRect(0, 0, w, h);
  if (street && streetWater > .002) lanternWater(ctx, scene, frame, time, darkness, streetWater);
  if (scene.lights) {
    for (const [u, v, r] of scene.lights) {
      const light = .12 + .12 * darkness + .035 * Math.sin(time * 3.7 + u * 40) + .017 * Math.cos(time * 6.7);
      glow(ctx, x + u * width, y + v * height, r * height, "255,169,67", light);
    }
  }
  if (scene.window) {
    ctx.save(); clip(ctx, frame, scene.window); rain(ctx, w, h, time, strength); ctx.restore();
  } else {
    glow(ctx, x + (.28 + .15 * Math.sin(time * .085)) * width, y + .43 * height, .42 * height, "217,224,208", .12);
    rain(ctx, w, h, time, strength);
    if (scene.runoff) eaveRunoff(ctx, frame, scene.runoff, time, strength);
    if (flash > 0) {
      ctx.fillStyle = `rgba(209,224,234,${flash * .13})`;
      ctx.fillRect(0, 0, w, h);
    }
  }
}

export function paintWorld(time, from, to, transition, strength, level, darkness, flash, boat, shake, flood, shift, breach, run) {
  if (!surface) {
    surface = document.getElementById("painted-scene");
    if (!surface) return false;
    context = surface.getContext("2d", { alpha: false });
    incomingContext = incoming.getContext("2d", { alpha: false });
  }
  if (!context || !incomingContext) return false;
  if (run !== observedRun) {
    observedRun = run;
    sawStreetFlood = false;
    streetWater = undefined;
    streetRelief = undefined;
  }
  if (flood > 0) sawStreetFlood = true;
  const receded = sawStreetFlood && flood <= 0 && recededStreet.naturalWidth > 0;
  pavement = receded ? recededStreet : dryStreet;
  const target = Math.min(2, Math.max(0, Math.round(to)));
  const origin = Math.min(2, Math.max(0, Math.round(from)));
  const blend = smooth(unit(transition));
  const changing = origin !== target && blend < .997;
  const hasStreet = target === 2 || (changing && origin === 2);
  if (!scenes[target].image.naturalWidth || (changing && !scenes[origin].image.naturalWidth)
      || (hasStreet && !dryStreet.naturalWidth)) {
    surface.hidden = true;
    return false;
  }
  const dpi = Math.min(1.4, window.devicePixelRatio || 1);
  const w = Math.max(1, Math.round(document.documentElement.clientWidth * dpi));
  const h = Math.max(1, Math.round(document.documentElement.clientHeight * dpi));
  const resized = surface.width !== w || surface.height !== h;
  if (!resized && lastScene === target && !surface.hidden && time - lastFrame < .031) return true;
  if (resized) {
    surface.width = w;
    surface.height = h;
  }
  if (changing && (incoming.width !== w || incoming.height !== h)) {
    incoming.width = w;
    incoming.height = h;
  }
  // flood 记录街巷尚待退水的日数，用来渐显同一路段的积水和舟援。
  const wet = flood > 0 ? .63 + .37 * unit(flood / 4) : 0;
  const relief = smooth(unit((flood - 1) / 3));
  const ease = streetWater === undefined || reducedMotion.matches ? 1 : unit((time - lastFrame) * 3.8);
  streetWater = between(streetWater ?? wet, wet, ease);
  streetRelief = between(streetRelief ?? relief, relief, ease);
  surface.dataset.streetWater = streetWater > .5 ? "high" : "low";
  surface.dataset.streetState = flood > 0 ? "inundated" : receded ? "receded" : "before";
  surface.dataset.streetRelief = reliefStreet.naturalWidth && streetRelief > .5 ? "active" : "clear";
  surface.dataset.scene = String(target);
  lastScene = target;
  lastFrame = time;
  const clock = reducedMotion.matches ? 0 : time;
  const stormFlash = reducedMotion.matches ? 0 : flash;
  const vibration = reducedMotion.matches ? 0 : shake;
  const breachLight = reducedMotion.matches ? 0 : breach;
  context.globalAlpha = 1;
  drawScene(context, changing ? origin : target, w, h, clock, level, strength, darkness, stormFlash, boat, vibration, shift, breachLight);
  if (changing) {
    drawScene(incomingContext, target, w, h, clock, level, strength, darkness, stormFlash, boat, vibration, shift, breachLight);
    context.globalAlpha = blend;
    context.drawImage(incoming, 0, 0);
    context.globalAlpha = 1;
  }
  if (surface.hidden) surface.hidden = false;
  return true;
}

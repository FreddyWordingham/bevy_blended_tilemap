import { Editor, TERRAINS, DEFAULTS } from './editor.mjs';
import { createViewport } from './viewport.mjs';
import { icon } from './icons.mjs';

const $ = id => document.getElementById(id);
const randomSeed = () => crypto.getRandomValues(new Uint32Array(1))[0];
const editor = new Editor(randomSeed());
const settings = { ...DEFAULTS };
const ranges = {};
const viewport = createViewport(editor, updateMap, selectTerrain);
let renderer, tool, grid = false;

for (const element of document.querySelectorAll('[data-icon]')) {
  element.insertAdjacentHTML('afterbegin', icon(element.dataset.icon));
}

function updateMap() {
  renderer?.set_tiles(editor.tiles);
  $('undo').disabled = !editor.past.length;
  $('redo').disabled = !editor.future.length;
  $('island').textContent = 'Island seed ' + editor.seed;
  viewport.draw();
}

function updateSettings() {
  $('enabled').checked = settings.enabled;
  $('noise').checked = settings.noise;
  $('noise').disabled = !settings.enabled;
  $('seed').value = settings.seed;
  const muted = !settings.enabled || !settings.noise;
  for (const name of ['width', 'amplitude', 'frequency', 'octaves']) {
    ranges[name].display(settings[name], name === 'width' ? !settings.enabled : muted);
  }
  $('seed').disabled = $('roll').disabled = muted;
  $('seed').closest('.seed-row').classList.toggle('inactive', muted);
  renderer?.configure(settings.enabled, settings.width, muted ? 0 : settings.amplitude,
    settings.frequency, settings.octaves, settings.seed);
}

function setGrid(visible) {
  grid = visible;
  $('grid').setAttribute('aria-pressed', grid);
  viewport.setGrid(grid);
}

function reset() {
  Object.assign(settings, DEFAULTS);
  setGrid(false);
  updateSettings();
}

function range(parent, name, label, min, max, step, precision) {
  const group = document.createElement('div');
  group.className = 'range';
  const brush = name === 'brush';
  // A square-root scale gives finer control at low noise frequencies.
  const frequency = name === 'frequency';
  group.innerHTML = `<div class="range-top"><label for="${name}">${label}</label>
    ${brush ? '<output for="brush"></output>' :
      `<input type="number" aria-label="${label} value" min="${min}" max="${max}" step="${step}">`}
    </div><input type="range" id="${name}" min="${min}" max="${frequency ? 800 : max}" step="${frequency ? 1 : step}">`;
  $(parent).append(group);
  const slider = $(name);
  const value = group.querySelector('input[type=number],output');
  function display(n, disabled) {
    const text = brush ? n + (n === 1 ? ' tile' : ' tiles') : n.toFixed(precision);
    value.value = text;
    slider.value = frequency ? Math.sqrt(n) * 100 : n;
    slider.setAttribute('aria-valuetext', text);
    slider.style.setProperty('--progress', (slider.value - min) / (slider.max - min) * 100 + '%');
    slider.disabled = value.disabled = disabled;
    group.classList.toggle('inactive', disabled);
  }
  function set(n) {
    n = Number(Math.max(min, Math.min(max, n)).toFixed(precision));
    if (brush) {
      display(n, tool !== 'brush');
      viewport.setBrush(n);
    } else {
      settings[name] = n;
      updateSettings();
    }
  }
  slider.oninput = () => set(frequency ? (slider.valueAsNumber / 100) ** 2 : slider.valueAsNumber);
  if (!brush) value.onchange = () => set(Number.isFinite(value.valueAsNumber) ? value.valueAsNumber : settings[name]);
  ranges[name] = { display, set };
}

range('width-control', 'width', 'Blend width', 0, 1, 0.01, 2);
range('noise-controls', 'amplitude', 'Amplitude', 0, 0.49, 0.01, 2);
range('noise-controls', 'frequency', 'Frequency', 0, 64, 0.1, 1);
range('noise-controls', 'octaves', 'Octaves', 1, 6, 1, 0);
range('brush-control', 'brush', 'Brush size', 1, 9, 2, 0);

function setSeed(value) {
  settings.seed = Math.max(0, Math.min(0xffffffff, Math.round(value)));
  updateSettings();
}
$('enabled').onchange = () => { settings.enabled = $('enabled').checked; updateSettings(); };
$('noise').onchange = () => { settings.noise = $('noise').checked; updateSettings(); };
$('seed').onchange = () => setSeed(Number($('seed').value));
$('roll').onclick = () => setSeed(randomSeed());
$('reset').onclick = reset;
$('grid').onclick = () => setGrid(!grid);

function selectTool(name) {
  tool = name;
  for (const button of document.querySelectorAll('button[data-tool]')) {
    button.setAttribute('aria-pressed', button.dataset.tool === name);
  }
  viewport.setTool(name);
  ranges.brush.display($('brush').valueAsNumber, name !== 'brush');
}

function selectTerrain(id) {
  viewport.setTerrain(id);
  [...$('palette').children].forEach((b, i) => b.setAttribute('aria-pressed', i === id));
  if (tool !== 'fill') selectTool('brush');
}

for (const button of document.querySelectorAll('button[data-tool]')) {
  button.onclick = () => selectTool(tool === 'pan' && button.id === 'pan' ? 'brush' : button.dataset.tool);
}
TERRAINS.forEach((name, i) => {
  const button = document.createElement('button');
  button.setAttribute('aria-label', name);
  button.title = name + ' (' + (i + 1) + ')';
  button.style.setProperty('--layer', i);
  button.innerHTML = `<span class="sample"></span>${name}<kbd>${i + 1}</kbd>${icon('check')}`;
  button.onclick = () => selectTerrain(i);
  $('palette').append(button);
});

function regenerate(seed) {
  editor.regenerate(seed);
  viewport.fit();
  updateMap();
}

$('new').onclick = () => regenerate(randomSeed());
$('undo').onclick = () => { editor.undo(); updateMap(); };
$('redo').onclick = () => { editor.redo(); updateMap(); };
$('island').onclick = () => {
  $('map-seed').value = editor.seed;
  $('generator').showModal();
  $('map-seed').select();
};
$('generator').querySelector('form').onsubmit = event => {
  event.preventDefault();
  regenerate($('map-seed').valueAsNumber);
  $('generator').close();
};
$('shortcuts').onclick = () => $('help').showModal();
for (const button of document.querySelectorAll('.close')) {
  button.onclick = () => button.closest('dialog').close();
}
for (const button of document.querySelectorAll('[data-panel]')) {
  button.onclick = () => {
    document.querySelector('main').classList.toggle('tuning', button.dataset.panel === 'settings');
    for (const tab of document.querySelectorAll('[data-panel]')) tab.setAttribute('aria-pressed', tab === button);
  };
}

const adjustments = [
  ['q', 'a', 'width', .05], ['w', 's', 'amplitude', .01], ['e', 'd', 'frequency', .1],
  ['r', 'f', 'octaves', 1], ['t', 'h', 'seed', 1], [']', '[', 'brush', 2],
];
const shortcuts = {
  ' ': 'enabled', n: 'noise', g: 'grid', backspace: 'reset', '?': 'shortcuts',
  '+': 'in', '=': 'in', '-': 'out', '0': 'fit', p: 'pan',
};

window.addEventListener('keydown', event => {
  if (document.querySelector('dialog[open]') || viewport.busy() || event.altKey) return;
  if (event.target.type === 'number') {
    if (event.key === 'Enter') event.target.blur();
    return;
  }
  const key = event.key.toLowerCase();
  if (event.ctrlKey || event.metaKey) {
    if (key !== 'z' && key !== 'y') return;
    event.preventDefault();
    $(key === 'y' || event.shiftKey ? 'redo' : 'undo').click();
    return;
  }
  if (event.target.matches('input[type=range]') && key.startsWith('arrow')) {
    // A single native step can be smaller than the precision of the nonlinear slider.
    if (event.target.id === 'frequency') {
      event.preventDefault();
      ranges.frequency.set(settings.frequency + (['arrowup', 'arrowright'].includes(key) ? .1 : -.1));
    }
    return;
  }
  if (key === 'enter' && event.target.matches('button,a,input')) return;
  if (key === ' ' && event.target.matches('button:focus-visible,input[type=checkbox]:focus-visible')) return;
  if (Object.hasOwn(shortcuts, key)) {
    event.preventDefault();
    if (!event.repeat || ['-', '=', '+'].includes(key)) $(shortcuts[key]).click();
  } else if (/^[1-6]$/.test(key)) {
    selectTerrain(Number(key) - 1);
  } else if (['b','k','i'].includes(key)) {
    selectTool({ b: 'brush', k: 'fill', i: 'pick' }[key]);
  } else {
    for (const [plus, minus, name, step] of adjustments) {
      if (key !== plus && key !== minus) continue;
      if ($(name).disabled) return;
      const delta = key === plus ? step : -step;
      if (name === 'seed') setSeed(settings.seed + delta);
      else ranges[name].set((name === 'brush' ? $('brush').valueAsNumber : settings[name]) + delta);
      return;
    }
    viewport.key(event);
  }
});

selectTerrain(3);
ranges.brush.set(1);
reset();
updateMap();

function failed(error) {
  console.error(error);
  $('view').classList.remove('ready');
  $('loading').hidden = false;
  $('progress').textContent = 'Could not start the renderer. Check that WebGL 2 is enabled, then reload the page.';
  document.querySelector('.loader').hidden = true;
}

async function run() {
  $('map').addEventListener('webglcontextlost', failed);
  const wasm = await import('./tilemap.js');
  await wasm.default();
  $('progress').textContent = 'Preparing terrain…';
  renderer = wasm;
  updateSettings();
  updateMap();
  renderer.start();
  const start = performance.now();
  function check() {
    if (renderer.ready()) {
      $('view').classList.add('ready');
      $('loading').hidden = true;
    } else if (performance.now() - start > 30000) {
      failed(new Error('Tilemap pipeline did not become ready'));
    } else requestAnimationFrame(check);
  }
  requestAnimationFrame(check);
}

run().catch(failed);

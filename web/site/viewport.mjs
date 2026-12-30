import { footprint, paint, fill, SIDE, TERRAINS } from './editor.mjs';

const clamp = (n, max) => Math.max(-max, Math.min(max, n));

export function createViewport(editor, updateMap, selectTerrain) {
  const view = document.querySelector('#view');
  const plane = document.querySelector('#plane');
  const surface = document.querySelector('#overlay');
  const position = document.querySelector('#position');
  const ctx = surface.getContext('2d');
  const cell = surface.width / SIDE;
  let brush = 1, terrain = 3, tool = 'brush', grid = false;
  let hover, drag;
  let zoom = 1, offsetX = 0, offsetY = 0;
  let extent;

  function draw() {
    ctx.clearRect(0, 0, surface.width, surface.height);
    ctx.lineWidth = Math.max(1, surface.width / extent);
    if (grid) {
      ctx.beginPath();
      for (let i = 1; i < SIDE; i++) {
        ctx.moveTo(i * cell, 0);
        ctx.lineTo(i * cell, surface.height);
        ctx.moveTo(0, i * cell);
        ctx.lineTo(surface.width, i * cell);
      }
      ctx.strokeStyle = 'rgba(12, 26, 36, .46)';
      ctx.stroke();
    }
    position.textContent = '';
    if (!hover || tool === 'pan') return;
    const { x, y } = hover;
    position.textContent = 'X ' + x + '   Y ' + (SIDE - y - 1) + '   ·   ' + TERRAINS[editor.tiles[y * SIDE + x]];
    const indices = footprint(hover, tool === 'brush' ? brush : 1);
    ctx.fillStyle = 'rgba(255,255,255,.28)';
    ctx.strokeStyle = '#142434';
    for (const index of indices) {
      const left = index % SIDE * cell, top = Math.floor(index / SIDE) * cell;
      ctx.strokeRect(left, top, cell, cell);
      ctx.fillRect(left, top, cell, cell);
    }
    ctx.strokeStyle = 'white';
    const inset = ctx.lineWidth;
    ctx.strokeRect(x * cell + inset, y * cell + inset, cell - 2 * inset, cell - 2 * inset);
  }

  function layout() {
    const {clientWidth: w, clientHeight: h} = view;
    extent = Math.min(w, h) * zoom;
    offsetX = clamp(offsetX, Math.max(0, (extent - w) / 2));
    offsetY = clamp(offsetY, Math.max(0, (extent - h) / 2));
    // Keep the GPU surface at native atlas resolution, including on Retina displays.
    const size = surface.width / window.devicePixelRatio;
    plane.style.width = plane.style.height = size + 'px';
    plane.style.transform = `translate(-50%,-50%) translate(${offsetX}px,${offsetY}px) scale(${extent / size})`;
    document.querySelector('#percent').textContent = Math.round(zoom * 100) + '%';
    document.querySelector('#out').disabled = zoom <= 0.5;
    document.querySelector('#in').disabled = zoom >= 4;
    draw();
  }
  new ResizeObserver(layout).observe(view);
  layout();

  function setZoom(target, x = 0, y = 0) {
    const next = Math.max(0.5, Math.min(4, target));
    offsetX = x - (x - offsetX) * next / zoom;
    offsetY = y - (y - offsetY) * next / zoom;
    zoom = next;
    hover = null;
    layout();
  }
  function fit() { setZoom(1); }
  document.querySelector('#out').onclick = () => setZoom(zoom - .25);
  document.querySelector('#in').onclick = () => setZoom(zoom + .25);
  document.querySelector('#percent').onclick = document.querySelector('#fit').onclick = fit;
  view.addEventListener('wheel', event => {
    event.preventDefault();
    if (drag) return;
    const bounds = view.getBoundingClientRect();
    setZoom(zoom * Math.exp(-clamp(event.deltaY, 100) * .002),
      event.clientX - bounds.left - bounds.width / 2,
      event.clientY - bounds.top - bounds.height / 2);
  }, { passive: false });

  function locate(event) {
    const bounds = surface.getBoundingClientRect();
    const x = Math.floor(SIDE * (event.clientX - bounds.left) / bounds.width);
    const y = Math.floor(SIDE * (event.clientY - bounds.top) / bounds.height);
    return x >= 0 && x < SIDE && y >= 0 && y < SIDE ? {x, y} : null;
  }

  function apply(point, mode) {
    if (mode === 'pick') {
      selectTerrain(editor.tiles[point.y * SIDE + point.x]);
      return;
    }
    const before = editor.snapshot();
    if (mode === 'fill') fill(editor.tiles, point, terrain);
    else paint(editor.tiles, point, point, brush, terrain);
    editor.commit(before);
    updateMap();
  }

  view.oncontextmenu = event => event.preventDefault();
  view.onpointerdown = event => {
    if (drag || !event.isPrimary || !view.classList.contains('ready')) return;
    event.preventDefault();
    surface.focus({ preventScroll: true });
    const point = locate(event);
    if (event.button === 1 || (tool === 'pan' && event.button === 0)) {
      view.classList.add('drag');
      drag = { id: event.pointerId, x: event.clientX - offsetX, y: event.clientY - offsetY };
    } else if (!point) return;
    else if (event.button === 2 || tool === 'pick' || tool === 'fill') {
      apply(point, event.button === 2 ? 'pick' : tool);
    } else {
      drag = { id: event.pointerId, before: editor.snapshot(), last: point };
      paint(editor.tiles, point, point, brush, terrain);
      updateMap();
    }
    if (drag) view.setPointerCapture(event.pointerId);
    hover = event.pointerType === 'touch' ? null : point;
    draw();
  };

  view.onpointermove = event => {
    if (!event.isPrimary || (drag && event.pointerId !== drag.id)) return;
    if (drag && !drag.before) {
      offsetX = event.clientX - drag.x;
      offsetY = event.clientY - drag.y;
      layout();
      return;
    }
    const point = locate(event);
    if (point?.x === hover?.x && point?.y === hover?.y) return;
    hover = point;
    if (drag) {
      if (point) {
        paint(editor.tiles, drag.last ?? point, point, brush, terrain);
        updateMap();
      }
      drag.last = point;
    }
    draw();
  };
  view.onpointerleave = () => { hover = null; draw(); };
  view.onlostpointercapture = event => {
    if (drag?.id !== event.pointerId) return;
    if (drag.before) {
      editor.commit(drag.before);
      updateMap();
    }
    drag = null;
    view.classList.remove('drag');
    if (event.pointerType === 'touch') hover = null;
    draw();
  };

  // Keyboard navigation mirrors the top-down grid used by pointer input.
  function key(event) {
    if (drag || !view.classList.contains('ready')) return;
    const moves = { ArrowUp: [0,-1], ArrowDown: [0,1], ArrowLeft: [-1,0], ArrowRight: [1,0] };
    const delta = moves[event.key];
    if (!delta && event.key !== 'Enter') return;
    event.preventDefault();
    hover ??= {x: SIDE / 2, y: SIDE / 2};
    if (delta) {
      hover.x = Math.max(0, Math.min(SIDE - 1, hover.x + delta[0]));
      hover.y = Math.max(0, Math.min(SIDE - 1, hover.y + delta[1]));
      if (tool === 'pan') {
        offsetX -= delta[0] * extent / SIDE;
        offsetY -= delta[1] * extent / SIDE;
        layout();
      }
    } else if (tool !== 'pan') apply(hover, tool);
    draw();
  }
  return {
    draw, fit, key,
    busy: () => !!drag,
    setGrid(value) { grid = value; draw(); },
    setBrush(value) { brush = value; draw(); },
    setTerrain(value) { terrain = value; },
    setTool(value) { tool = view.dataset.tool = value; draw(); },
  };
}

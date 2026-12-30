// All controls use the same 24-unit stroke grid.
const paths = {
  shuffle: '<path d="M3 6h2c5 0 8 12 13 12h3m-4-4 4 4-4 4M3 18h2c2.5 0 3.5-2 5-4m4-5c1.3-2 2.5-3 4-3h3m-4-4 4 4-4 4"/>',
  git: '<path fill="currentColor" stroke="none" d="M12 .7a11.6 11.6 0 0 0-3.7 22.6c.6.1.8-.2.8-.6v-2.2c-3.4.7-4.1-1.4-4.1-1.4-.5-1.4-1.3-1.7-1.3-1.7-1.1-.7.1-.7.1-.7 1.2.1 1.8 1.2 1.8 1.2 1 1.8 2.7 1.3 3.5 1 .1-.8.4-1.3.8-1.6-2.7-.3-5.5-1.3-5.5-6a4.6 4.6 0 0 1 1.2-3.2 4.2 4.2 0 0 1 .1-3.2s1-.3 3.3 1.2a11.3 11.3 0 0 1 6 0c2.3-1.5 3.3-1.2 3.3-1.2.6 1.6.2 2.9.1 3.2a4.6 4.6 0 0 1 1.2 3.2c0 4.7-2.8 5.7-5.5 6 .5.4.8 1.2.8 2.3v3.1c0 .4.2.7.8.6A11.6 11.6 0 0 0 12 .7Z"/>',
  book: '<path d="M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14"/>',
  compare: '<rect x="2" y="4" width="20" height="16" rx="2"/><path d="M12 2v20M8 10l-2 2 2 2m8-4 2 2-2 2"/>',
  settings: '<path d="M3 6h4m4 0h10M3 12h10m4 0h4M3 18h4m4 0h10"/><circle cx="9" cy="6" r="2"/><circle cx="15" cy="12" r="2"/><circle cx="9" cy="18" r="2"/>',
  reset: '<path d="M3 4v6h6M3 10a9 9 0 1 1 1 7"/>',
  dice: '<rect x="3" y="3" width="18" height="18" rx="4"/><path stroke-width="3" d="M8 8h.01m4 4h.01m4 4h.01"/>',
  terrain: '<path d="m2 19 8-15 5 9 3-5 5 11zM6 12l4 1 3-3"/>',
  brush: '<path d="M8 14 18 3q2-2 3 0 1 1-1 3L11 16M9 14c-7-2-3 5-7 6 8 3 12-3 7-6Z"/>',
  fill: '<path d="m4 3 8 8M9 4l10 10-8 8L1 12zM2 12h15M21 16q-4 6 0 6t0-6Z"/>',
  pick: '<path d="m14 6 4-4a3 3 0 0 1 4 4l-4 4m-7-5 8 8M13 7 3 17l-1 5 5-1 10-10"/>',
  pan: '<path d="M6 13V7a1.7 1.7 0 0 1 3.4 0v4-7a1.7 1.7 0 0 1 3.4 0v7-6a1.7 1.7 0 0 1 3.4 0v7-4a1.8 1.8 0 0 1 3.6 0v7a7 7 0 0 1-7 7h-1q-4 0-6-4l-3.6-6a1.8 1.8 0 0 1 3-2L6 11"/>',
  undo: '<path d="m8 4-5 5 5 5M3 9h12a6 6 0 0 1 0 12h-4"/>',
  redo: '<path d="m16 4 5 5-5 5m5-5H9a6 6 0 0 0 0 12h4"/>',
  grid: '<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M9 3v18m6 0V3M3 9h18m0 6H3"/>',
  fit: '<path d="M3 9V4h5m8 0h5v5m0 6v5h-5m-8 0H3v-5"/>',
  plus: '<path d="M5 12h14M12 5v14"/>',
  minus: '<path d="M5 12h14"/>',
  check: '<path d="m4 12 5 5L20 6" stroke-width="3"/>',
  key: '<rect x="1" y="5" width="22" height="15" rx="3"/><path d="M5 9h.1m3.4 0h.1m3.4 0h.1m3.4 0h.1m3.4 0h.1M5 12.5h.1m3.4 0h.1m3.4 0h.1m3.4 0h.1m3.4 0h.1M8 16h8"/>',
  close: '<path d="M5 5 19 19M19 5 5 19"/>',
  tile: '<path d="m2 12 10-6 10 6-10 6z"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 16v-5m0-3h.01"/>',
};

export function icon(name) {
  return `<svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round">${paths[name]}</svg>`;
}

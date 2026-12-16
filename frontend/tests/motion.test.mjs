// Menus grow from the click that opened them; magnetic buttons lean toward the pointer and let go.
import assert from 'node:assert/strict';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { loadBundled } from './bundle.mjs';

const { startMotion } = await loadBundled(`export * from './src/motion.ts';`);

test('a menu takes its origin from the click, a magnetic button leans and lets go', async () => {
  const dom = new JSDOM(`<body><button id="b" data-magnetic><span>Go</span></button><p id="p">x</p></body>`);
  const w = dom.window;
  Object.assign(globalThis, { MutationObserver: w.MutationObserver, Element: w.Element, HTMLElement: w.HTMLElement });
  const doc = w.document;
  w.HTMLElement.prototype.getBoundingClientRect = () => ({ left: 100, top: 50, width: 200, height: 40 });
  startMotion(doc);

  const click = new w.MouseEvent('pointerdown', { clientX: 130, clientY: 60, bubbles: true });
  doc.body.dispatchEvent(click);
  const menu = doc.createElement('div');
  menu.setAttribute('role', 'menu');
  doc.body.append(menu);
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(menu.style.getPropertyValue('--kw-origin'), '30px 10px');

  const b = doc.getElementById('b');
  const move = (target, x) => {
    const e = new w.MouseEvent('pointermove', { clientX: x, clientY: 70, bubbles: true });
    Object.defineProperty(e, 'pointerType', { value: 'mouse' });
    target.dispatchEvent(e);
  };
  move(b.firstChild, 300);
  assert.equal(b.style.getPropertyValue('--kw-mx'), '3.0px');
  move(doc.getElementById('p'), 300);
  assert.equal(b.style.getPropertyValue('--kw-mx'), '');
});

// Runs Uiua programs off the main thread, so the page stays responsive and Stop can end any program.
importScripts('uiua.js');
let buf = '', last = 0;
function flush() {
  if (buf) { postMessage({ t: 'e', k: 'out', s: buf }); buf = ''; }
  last = performance.now();
}
self.uiuaEmit = (k, s, b) => {
  if (k === 'out') {
    buf += s;
    if (buf.length > 8192 || performance.now() - last > 60) flush();
    return;
  }
  flush();
  if (b && b.length) { const c = b.slice(); postMessage({ t: 'e', k, s, b: c }, [c.buffer]); }
  else postMessage({ t: 'e', k, s });
};
let ready = null;
onmessage = async (e) => {
  const m = e.data;
  if (m.t === 'init') { ready = wasm_bindgen({ module_or_path: m.module }); return; }
  if (m.t === 'run') {
    let ok = false;
    try {
      await ready;
      last = performance.now();
      ok = wasm_bindgen.run(m.code, m.name, JSON.stringify(m.files), m.stdin);
    } catch (x) {
      flush();
      postMessage({ t: 'e', k: 'err', s: 'Uiua stopped unexpectedly: ' + (x && x.message || x) + '\n' });
    }
    flush();
    postMessage({ t: 'done', ok });
  }
};

// Bingr voor Windows, build 235: is bingr.online online? (ui/probe.js). Draaien: node tools/probe_test.js
'use strict';
const assert = require('assert');
const { classify, probe } = require('../ui/probe.js');
let n = 0; const eq = (a, b, m) => { assert.deepStrictEqual(a, b, m); n++; };

eq([200, 204, 301, 304, 403, 404, 429].map(classify), Array(7).fill('online'), '2xx-4xx is online');
eq([500, 502, 503, 504, 520, 599].map(classify), Array(6).fill('down'), '5xx is niet online');
eq([0, -1, NaN, null, undefined, 'x'].map(classify), Array(6).fill('down'), 'geen status = niet online');

const modes = [];
const mk = (handlers) => (u, init) => { modes.push(init.mode); const h = handlers[init.mode]; return h ? h(u, init) : Promise.reject(new TypeError('Failed to fetch')); };

(async () => {
  modes.length = 0;
  eq(await probe(mk({ cors: () => Promise.resolve({ status: 200 }) }), 'https://x/manifest.json'), true, '200 via CORS: online'); eq(modes, ['cors'], 'één aanvraag');
  modes.length = 0;
  eq(await probe(mk({ cors: () => Promise.resolve({ status: 503 }) }), 'https://x/manifest.json'), false, '503 via CORS: niet online'); eq(modes, ['cors'], 'geen terugval bij 5xx');
  modes.length = 0;
  eq(await probe(mk({ cors: () => Promise.resolve({ status: 404 }) }), 'https://x/manifest.json'), true, '404 is een antwoord: online');
  // CORS-kop ontbreekt: cors faalt, no-cors lukt (opaque, status 0) -> bereikbaar
  modes.length = 0;
  eq(await probe(mk({ 'no-cors': () => Promise.resolve({ type: 'opaque', status: 0 }) }), 'https://x/manifest.json'), true, 'zonder CORS-kop: no-cors bereikbaar'); eq(modes, ['cors', 'no-cors'], 'terugval op no-cors');
  // geen verbinding of TLS-fout: beide weigeren
  modes.length = 0;
  eq(await probe(mk({}), 'https://x/manifest.json'), false, 'geen verbinding / TLS-fout: niet online'); eq(modes, ['cors', 'no-cors'], 'beide geprobeerd');
  // query wordt netjes toegevoegd
  let seen = '';
  await probe((u, i) => { seen = u; return Promise.resolve({ status: 200 }); }, 'https://x/a.json?v=1');
  assert.ok(/a\.json\?v=1&t=\d+$/.test(seen), 'query aan bestaande query'); n++;
  console.log('probe: ' + n + ' controles ok');
})().catch((e) => { console.error(e); process.exit(1); });

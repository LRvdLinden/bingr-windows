'use strict';
// Build 200: de offline-melding (ui/app.js) moet in alle talen staan, met 3 teksten per taal. Draaien: node tools/check_strings.js
const fs = require('fs'), path = require('path');
const src = fs.readFileSync(path.join(__dirname, '../ui/app.js'), 'utf8');
const m = /var STR = (\{[\s\S]*?\n  \});/.exec(src);
if (!m) { console.log('STR niet gevonden'); process.exit(1); }
const STR = JSON.parse(m[1]);
let bad = 0;
for (const lg of ['ar', 'de', 'en', 'es', 'fr', 'it', 'nl', 'pl', 'pt', 'tr', 'zh-Hans']) {
  const t = STR[lg];
  const ok = Array.isArray(t) && t.length === 3 && t.every((x) => typeof x === 'string' && x.trim());
  console.log(lg + ': ' + (ok ? 'ok' : 'ONTBREEKT'));
  if (!ok) bad++;
}
process.exit(bad ? 1 : 0);

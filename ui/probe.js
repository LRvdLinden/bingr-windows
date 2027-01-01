/*
 * Bingr voor Windows: is bingr.online echt online? (build 235)
 * Een 5xx-antwoord (storing bij de server of hoster) telt NIET als online: dan blijft de offline-pagina staan en probeert het
 * opnieuw. TLS-/certificaatfouten en geen verbinding (fetch weigert) ook niet. Eerst een gewone (CORS-)aanvraag, want alleen
 * daarvan is de statuscode te lezen (bingr.online/web/manifest.json zet daarvoor Access-Control-Allow-Origin voor de app).
 * Staat die kop (nog) niet, dan weigert fetch ook en valt de probe terug op no-cors: alleen "is de server bereikbaar"; een 5xx
 * wordt dan na het laden door de schil (main.rs, NavigationCompleted + HTTP-statuscode) alsnog naar de offline-pagina gestuurd.
 * Los van de pagina zodat het te testen is (tools/probe_test.js).
 */
(function (root) {
  'use strict';

  /** Uitkomst van een aanvraag met leesbare status: 'online' (2xx-4xx), 'down' (5xx) of 'down' bij elke andere status. */
  function classify(status) {
    var s = Number(status);
    if (!isFinite(s) || s <= 0) return 'down';
    return s >= 500 ? 'down' : 'online';
  }

  /**
   * probe(fetchFn, url, timeoutMs) -> Promise<boolean> (true = online).
   * fetchFn(url, init) is fetch; init.signal wordt gezet als AbortController bestaat.
   */
  function probe(fetchFn, url, timeoutMs) {
    function attempt(mode) {
      var ctl = typeof AbortController === 'function' ? new AbortController() : null;
      var t = setTimeout(function () { if (ctl) ctl.abort(); }, timeoutMs || 8000);
      var init = { mode: mode, cache: 'no-store' };
      if (ctl) init.signal = ctl.signal;
      return Promise.resolve().then(function () { return fetchFn(url + (url.indexOf('?') < 0 ? '?' : '&') + 't=' + Date.now(), init); })
        .then(function (r) { clearTimeout(t); return r; }, function (e) { clearTimeout(t); throw e; });
    }
    return attempt('cors').then(function (r) {
      return classify(r && r.status) === 'online';
    }, function () {
      // geen leesbaar antwoord: offline, TLS-fout of ontbrekende CORS-kop; no-cors laat alleen bereikbaarheid zien
      return attempt('no-cors').then(function (r) { return !!r; }, function () { return false; });
    });
  }

  var api = { classify: classify, probe: probe };
  if (typeof module !== 'undefined' && module.exports) module.exports = api; else root.BingrProbe = api;
})(typeof window !== 'undefined' ? window : globalThis);

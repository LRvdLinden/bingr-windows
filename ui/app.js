/*
 * Bingr voor Windows: startpagina in de app (lokaal, ui/). Gaat door naar de webspeler op bingr.online zodra die
 * bereikbaar is; anders een offline-melding die het elke 10 seconden (en bij 'online') opnieuw probeert.
 * Ook het doel van main.rs als het laden van bingr.online later mislukt (?offline=1).
 */
(function () {
  'use strict';
  var PLAYER = 'https://bingr.online/web/';
  var PROBE = 'https://bingr.online/web/manifest.json';
  // alle talen van Bingr (build 200); de taal volgt het systeem, anders Engels
  var STR = {
    "nl": [
      "Geen verbinding",
      "Bingr heeft internet nodig om je zenders, films en series te laden. Controleer je verbinding; Bingr probeert het vanzelf opnieuw.",
      "Opnieuw proberen"
    ],
    "en": [
      "No connection",
      "Bingr needs the internet to load your channels, movies and series. Check your connection; Bingr will try again by itself.",
      "Try again"
    ],
    "ar": [
      "لا يوجد اتصال",
      "يحتاج Bingr إلى الإنترنت لتحميل قنواتك وأفلامك ومسلسلاتك. تحقق من اتصالك؛ سيعيد Bingr المحاولة تلقائيًا.",
      "حاول مجددًا"
    ],
    "de": [
      "Keine Verbindung",
      "Bingr braucht das Internet, um deine Sender, Filme und Serien zu laden. Prüfe deine Verbindung; Bingr versucht es von selbst erneut.",
      "Erneut versuchen"
    ],
    "es": [
      "Sin conexión",
      "Bingr necesita internet para cargar tus canales, películas y series. Comprueba tu conexión; Bingr lo intentará de nuevo por sí solo.",
      "Reintentar"
    ],
    "fr": [
      "Pas de connexion",
      "Bingr a besoin d'internet pour charger tes chaînes, films et séries. Vérifie ta connexion ; Bingr réessaiera tout seul.",
      "Réessayer"
    ],
    "it": [
      "Nessuna connessione",
      "Bingr ha bisogno di internet per caricare i tuoi canali, film e serie. Controlla la connessione; Bingr riproverà da solo.",
      "Riprova"
    ],
    "pl": [
      "Brak połączenia",
      "Bingr potrzebuje internetu, aby załadować Twoje kanały, filmy i seriale. Sprawdź połączenie; Bingr spróbuje ponownie samodzielnie.",
      "Spróbuj ponownie"
    ],
    "pt": [
      "Sem ligação",
      "O Bingr precisa de internet para carregar os teus canais, filmes e séries. Verifica a tua ligação; o Bingr tenta de novo sozinho.",
      "Tentar de novo"
    ],
    "tr": [
      "Bağlantı yok",
      "Bingr'in kanallarını, filmlerini ve dizilerini yüklemek için internete ihtiyacı var. Bağlantını kontrol et; Bingr kendiliğinden tekrar deneyecek.",
      "Tekrar dene"
    ],
    "zh-Hans": [
      "无网络连接",
      "Bingr 需要联网才能加载你的频道、电影和剧集。请检查网络连接；Bingr 会自动重试。",
      "重试"
    ]
  };
  function pick() {
    var l = String(navigator.language || 'en'), low = l.toLowerCase();
    if (/^zh/.test(low)) return STR['zh-Hans'];
    return STR[low.split('-')[0]] || STR.en;
  }
  var tx = pick();
  document.documentElement.lang = String(navigator.language || 'en').split('-')[0];
  document.documentElement.dir = /^ar/i.test(navigator.language || '') ? 'rtl' : 'ltr';
  document.getElementById('t-title').textContent = tx[0];
  document.getElementById('t-body').textContent = tx[1];
  document.getElementById('retry').textContent = tx[2];
  var spin = document.getElementById('spin'), off = document.getElementById('off');
  var busy = false, timer = null;

  function offline() {
    spin.hidden = true; off.hidden = false;
    clearTimeout(timer); timer = setTimeout(tryOpen, 10000);
  }
  function tryOpen() {
    if (busy) return;
    busy = true; spin.hidden = false;
    var ctl = typeof AbortController === 'function' ? new AbortController() : null;
    var t = setTimeout(function () { if (ctl) ctl.abort(); }, 8000);
    // no-cors: alleen "is de server bereikbaar"; het antwoord zelf is niet nodig
    fetch(PROBE + '?t=' + Date.now(), { mode: 'no-cors', cache: 'no-store', signal: ctl ? ctl.signal : undefined })
      .then(function () { location.replace(PLAYER); })
      .catch(function () { busy = false; offline(); })
      .then(function () { clearTimeout(t); });
  }
  document.getElementById('retry').addEventListener('click', function () { busy = false; tryOpen(); });
  window.addEventListener('online', function () { busy = false; tryOpen(); });
  if (/[?&]offline=1/.test(location.search)) offline(); else tryOpen();
})();

# Ontwerp: automatische updates voor Bingr voor Windows

Status: ontwerp (build 235). **Niet gebouwd**, omdat er nog geen ondertekeningssleutel voor updates bestaat. Zonder sleutel kan
de app een update niet controleren, en een updater zonder controle is een gat (wie de feed kan wijzigen, installeert dan code bij
alle gebruikers). Deze notitie legt vast hoe het moet, zodat het bouwen daarna klein is.

## Wat er nu is

- De schil is licht; de webspeler (`bingr.online/web/`) ververst zichzelf. Alleen de schil zelf (venster, mediatoetsen, installer)
  heeft een update nodig.
- De installer staat als nieuwste testversie op `https://beheer.bingr.online/dl.php?app=windows` (ook `bingr.online/windows`). De
  workflow *Build* levert versleuteld aan bij de privé repo `bingr-inbox`; de workflow *Builds* van bingr-beheer zet hem op de server.
- Authenticode-ondertekening (Azure Artifact Signing of een `.pfx`) is iets anders dan updater-ondertekening; beide zijn nodig.

## Ontwerp

1. **Plugin**: `tauri-plugin-updater` (v2), alleen voor Windows. `tauri.conf.json`: `bundle.createUpdaterArtifacts: true`,
   `plugins.updater.pubkey` (de **publieke** minisign-sleutel; die mag in de repo), `plugins.updater.endpoints` met één https-adres,
   `plugins.updater.windows.installMode: "passive"`. Tauri weigert http-feeds in release-builds.
2. **Sleutelpaar**: eenmalig `npx tauri signer generate -w <bestand>` op een vertrouwde computer. De privé-sleutel en het wachtwoord
   komen alleen als GitHub-secrets (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`) in bingr-windows, nooit in de
   repo of een log. Een offline back-up bij Léon is verplicht: **raakt de sleutel kwijt, dan kan geen bestaande installatie meer
   updaten** (opnieuw installeren is dan de enige weg). Sleutelwissel: eerst een build die beide sleutels vertrouwt, pas daarna de oude
   intrekken.
3. **Build**: de workflow *Build* maakt naast de installer een `.sig` (Tauri levert bij NSIS de installer zelf als update-artefact
   plus handtekening). Beide gaan versleuteld naar `bingr-inbox` (`tools/seal_build.sh`, zelfde route als nu); nooit als artefact of
   release op GitHub.
4. **Feed** (bingr-beheer, niet in deze repo): de workflow *Builds* schrijft bij een nieuwe Windows-build een `latest.json` in
   `builds/windows/` met `version`, `notes` (uit de sectie `Build <n>` van `CHANGELOG.md`), `pub_date` en
   `platforms["windows-x86_64"] = { signature, url }`. `dl.php` serveert dat als `?app=windows-update` (net als de openbare
   testinstaller: alleen de nieuwste, geen persoonsgegevens, geen teller die iets herleidbaars opslaat). `url` wijst naar
   `dl.php?app=windows`. Gefaseerd uitrollen kan in `dl.php` (bijvoorbeeld 10 % van de aanvragen krijgt de nieuwe versie eerst); de
   feed geeft anders "204 geen update".
5. **Waar de controle draait**: in Rust (`main.rs`), **niet** vanuit de pagina. De app heeft bewust geen IPC en geen capabilities; de
   updater hoort daar geen uitzondering op te maken. De schil controleert bij het starten en daarna elke 24 uur (`app.updater()?.check()`),
   en toont de melding zelf (`tauri-plugin-dialog`, of een regel op de offline-/startpagina van `ui/`): "Bingr x.y.z is beschikbaar" met
   *Nu bijwerken* / *Later*. Nooit stil installeren midden in het kijken: alleen als er niets speelt (zie `media.rs`, `PLAYING`) of na
   bevestiging. Taal volgt Windows (nl/en, later alle talen van `ui/app.js`).
6. **Veiligheid**: versie moet hoger zijn dan de huidige (geen downgrade); de handtekening wordt door de plugin gecontroleerd tegen
   `pubkey` voor er iets start; de installer is bovendien Authenticode-ondertekend (SmartScreen). Feed en download alleen via https
   van `beheer.bingr.online`. In de CSP van `ui/` is geen extra `connect-src` nodig omdat de controle in Rust loopt.
7. **Test**: `cargo test` voor de versievergelijking en het bericht (los van Tauri, zoals `navtest`); op de runner een rooktest met
   een lokale feed (oude installer installeren, feed met nieuwe versie, controleren dat de update wordt gevonden en de versie daarna
   omhoog is). Een tweede test met een **ongeldige handtekening** moet falen.

## Wat er nodig is van Léon

- Akkoord op het sleutelpaar en de back-up; daarna maakt iemand het paar aan en zet de twee secrets.
- Beslissen of updates stil mogen (alleen buiten het afspelen) of altijd met bevestiging.
- bingr-beheer: `latest.json` schrijven in *Builds* en `?app=windows-update` in `dl.php` (aparte repo, aparte agent).

## Risico's

- Verloren of gelekte privé-sleutel (zie boven).
- Een kapotte update op alle gebruikers: daarom gefaseerd uitrollen en de vorige installer blijven aanbieden op `?app=windows`.
- De updater voegt een netwerkverbinding toe naar `beheer.bingr.online`; dat staat in de privacytekst (geen account- of
  apparaatgegevens in de aanvraag, alleen versie en platform).

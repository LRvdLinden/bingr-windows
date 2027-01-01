# Ontwerp: externe speler (MPV/VLC) als terugval in Bingr voor Windows

Status: ontwerp (build 235). **Niet gebouwd.** De redenen staan onder "Waarom niet nu"; de kern is dat dit een keuze over
wachtwoorden in opdrachtregels en een nieuw contract met de webspeler vraagt, en dat de koppeling met een QR-code nog niet
eenduidig is.

## Doel

Speelt de webspeler een stream niet (codec of container die WebView2 niet kent, zoals MKV met DTS/AC-3 of HEVC zonder
hardware-ondersteuning, of MPEG-TS-problemen), dan kan de gebruiker hem openen in MPV of VLC op dezelfde pc. Alleen als terugval,
nooit als standaard.

## Aanpak zonder nieuwe rechten (mogelijk)

Tauri-rechten (capabilities) zijn niet nodig: de schil kan zelf een proces starten met `std::process::Command`, net als
`open_external` nu de standaardbrowser opent. De pagina krijgt geen IPC. Het signaal loopt via een navigatie die de schil al
onderschept (`on_navigation` / `on_new_window` in `main.rs`):

1. De webspeler toont (alleen als `<html data-bingr-app="windows">`) bij een afspeelfout de knop *Openen in externe speler*.
2. Die knop navigeert naar een eigen schema, `bingr-ext://play?u=<https-url>&t=<titel>` (nieuw in `nav.rs`: herkennen, niet
   doorsturen naar de browser).
3. De schil valideert (`nav::external_player_request`, met unit-tests): alleen `https`, geen `file:`/`javascript:`/`-`-opties,
   URL-lengte begrensd, titel begrensd en zonder stuurtekens. De URL gaat als **los argument** naar het proces (geen shell, geen
   string-plakken), voorafgegaan door `--` waar de speler dat kent.
4. De speler wordt gezocht op vaste plekken: `HKLM/HKCU\Software\VideoLAN\VLC`, `%ProgramFiles%\VideoLAN\VLC\vlc.exe`, `mpv.exe`
   naast Bingr of in `PATH`. Niet gevonden: uitleg met downloadlink, niets uitvoeren.

## Waarom niet nu

- **Inloggegevens in de opdrachtregel.** Xtream-adressen bevatten gebruikersnaam en wachtwoord in het pad. Een argument van een
  proces is voor andere processen van dezelfde gebruiker zichtbaar (taakbeheer, WMI). Oplossingen: een tijdelijk afspeellijstbestand
  (`.m3u`) met beperkte rechten dat direct na het starten wordt gewist, of via de web-proxy (`web-proxy`) een kortlevende link
  zonder wachtwoord. Dat is een beslissing, geen detail.
- **Contract met de webspeler** (repo bingr-website): knop, foutdetectie, schema en teksten in alle talen; dat hoort in een
  web-build en in de changelog daarvan.
- **QR-code koppelen.** Onduidelijk wat er gekoppeld wordt. Mogelijkheden: (a) de stream doorsturen naar een speler op een
  telefoon of tv via de bestaande koppelcode van `bingr.online/koppelen`; (b) de pc koppelen aan MPV/VLC op een andere computer.
  Beide zijn een aparte feature met een backend-deel (`device-auth`) en vallen buiten de schil.
- **Geen Windows-build op deze plek om het te proberen.** Het starten van een extern proces, het zoeken in het register en het
  gedrag van MPV/VLC met deze argumenten is alleen op Windows te controleren; de CI-rooktest heeft geen MPV/VLC.

## Besluit nodig

1. Hoe blijven wachtwoorden uit de opdrachtregel (tijdelijk bestand of proxy-link)?
2. Wat betekent "koppelen met QR-code" precies (a of b hierboven)?
3. Welke spelers: alleen MPV en VLC, of ook een zelfgekozen programma (dat laatste niet doen zonder bevestigingsvenster)?

Daarna: `nav.rs` (schema + validatie, testbaar op Linux met `tools/navtest`), `main.rs` (zoeken en starten), webspeler-knop in
bingr-website, en een rooktest met een neppe `vlc.exe`.

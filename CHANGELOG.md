# Changelog · Windows

Alle versies van Bingr voor Windows (installer voor Windows 10 en 11). De app toont de webspeler van bingr.online: verbeteringen daaraan staan bij de website op [bingr.online/changelog](https://bingr.online/changelog/). iPhone, iPad, Apple TV en Mac: [iptv-ios-appletv](https://github.com/LRvdLinden/iptv-ios-appletv/blob/main/CHANGELOG.md) · Android en Android TV: [bingr-android](https://github.com/LRvdLinden/bingr-android/blob/main/CHANGELOG.md).

Per versie (met het nieuwste buildnummer van die versie), ingedeeld per apparaatsoort: **Nieuw**, **Verbeterd** en **Opgelost**.

## Versie 1.1.13 · Build 235
_1 januari 2027_

### iOS, iPadOS, tvOS, macOS, Android, Android TV, Website en Server

**Opgelost**

- Een stream blijft niet meer bezet nadat je stopt: de app meldt zich altijd af, ook bij een wegvallende verbinding of een fout. Een vastgelopen apparaat geeft zijn plek sneller vrij, zodat je niet ten onrechte "geen vrije plekken" ziet.

### Windows

**Verbeterd**

- Mediatoetsen blijven vrij voor andere apps zoals Spotify, tenzij Bingr focus heeft of afspeelt. Bij een serverstoring of certificaatfout toont Bingr de offline-pagina.

### Server

**Verbeterd**

- Minder dubbele pushmeldingen.

**Opgelost**

- Synchronisatie van Mijn lijst en BingrTV-keuzes verliest geen wijzigingen meer als je tegelijk op meerdere apparaten werkt.

## Versie 1.1.9 · Build 231
_9 december 2026_

### Alle apps, de website en de server

**Nieuw**

- BingrTV: eigen video's van Bingr in een eigen categorie in Live TV én in Series, met het BingrTV-logo in de categoriebalk en een watermerk tijdens het afspelen. In Live TV is elke video een extra tv-programma; in Series staan ze als series met seizoenen en afleveringen. Je ziet BingrTV zodra je een server hebt toegevoegd, niet in kinderprofielen, en je kunt het uitzetten in de instellingen. Nieuwe video's komen er vanzelf bij.

### Alle apps en de website

**Nieuw**

- BingrTV onthoudt waar je gebleven was: hervatten, Verder kijken en Mijn lijst, alleen op dit apparaat.

**Verbeterd**

- Verversen is lichter: heeft je aanbieder niets veranderd, dan worden zenders, films en series niet opnieuw verwerkt en getekend en wordt alleen de tv-gids bijgewerkt.
- Een veranderde lijst verschijnt pas als je niet in Live TV, de tv-gids of de speler zit, zodat de app niet hapert tijdens het bijwerken.

## Versie 1.1.8 · Build 224
_8 december 2026_

### Alle apps en de website

**Nieuw**

- Wissel van server direct vanuit het profielmenu: bij twee of meer servers staan al je servers in de lijst, met een vinkje bij de actieve. Zonder eerst naar Instellingen te gaan.

## Versie 1.1.5 · Build 210
_1 december 2026_

### Alle apps en de website

**Nieuw**

- Nieuw: is een stream op een server bezet (het maximale aantal verbindingen van de provider is bereikt), dan zoekt Bingr dezelfde zender, film of aflevering automatisch op je andere servers en speelt die daar af, met een korte melding. Zijn alle streams van alle servers bezet, dan krijg je de melding Alle streams bezet. Wat je al kijkt, blijft gewoon doorspelen.

## Versie 1.1.4 · Build 207
_30 november 2026_

### iOS, iPadOS, tvOS, macOS en Server

**Verbeterd**

- TestFlight: een nieuw account krijgt 3 dagen volledige toegang, daarna kies je een plan. De 48 uur zonder plan gaan pas na die 3 dagen lopen.

### Windows

**Verbeterd**

- Trakt: wat je kijkt in de webspeler komt betrouwbaarder in je Trakt-geschiedenis, ook bij opnieuw kijken en bij een haperende verbinding.
- Versie 1.1.4, gelijk aan de andere Bingr-apps.

### Server

**Opgelost**

- De Trakt-koppeling in je account blijft behouden als meerdere apparaten tegelijk verversen.

## Versie 1.1.3 · Build 201
_29 november 2026_

### Alle apps en de website

**Nieuw**

- Een rode banner "Nieuwe aflevering(en)" op de cover in Verder kijken en Mijn lijst.
- Live TV heeft nu een eigen categorie Terugkijken met alle zenders waarvan je kunt terugkijken. Heeft een zender zelf geen terugkijken, maar een gelijke zender op dezelfde server wel, dan kijk je via die zender terug (klokje en Vanaf het begin kijken in alle categorieën).

**Verbeterd**

- Bekeken geldt over al je servers: dezelfde film of serie op een andere server telt ook als bekeken (en het aantal bekeken afleveringen klopt), ook als die titel daar geen jaar of een ander jaar heeft.
- Live TV-gids opgeruimd: één menuknop met Alle zenders (kies een andere categorie), Radio, Multiview en Lijstweergave, een aparte zoekknop, alleen de gekozen dag als pil en alleen de dagen waarvan terugkijk-historie is. Programmategels tonen een afbeelding van het programma waar de gids die meegeeft.
- Nergens meer emoji's: pictogrammen in de app zijn nu echte iconen.
- Verder kijken: de tegel Nieuwe aflevering werkt nu voor alle series in je lijst op al je servers, ook als je een eerdere aflevering hebt overgeslagen, en wordt elke 2 uur ververst.

**Opgelost**

- Terugkijken uit de gids: je kunt nu spoelen (balk slepen, 10 seconden terug of vooruit, naar een tijdstip), ook bij zenders waarvan de server geen duur meegeeft

### tvOS, Android, Android TV, Windows en Website

**Verbeterd**

- Live TV-gids, weergave Nu: heeft de gids zelf geen afbeelding bij een programma, dan toont Bingr een passende afbeelding van de serie of film (nooit bij nieuws, weer en sport). Het Nu-programma wordt elke minuut bijgewerkt.

### Android, Android TV, Windows en Website

**Verbeterd**

- Serie-detailpagina opgeruimd: één voortgang naast de seizoenknop ("4 van 6 bekeken") met één dunne balk in plaats van twee, het percentage van de hele serie als kleine grijze regel, en een seizoenkeuze met per seizoen de status (Alles bekeken, N van M bekeken, Nog niet gekeken).

**Opgelost**

- Een serie krijgt het vinkje "bekeken" niet meer (of niet meer terug) als er een nieuwe, onbekeken aflevering is. Zodra er een aflevering bijkomt, staat de serie weer als niet bekeken en komt de teller "N bekeken" terug.
- Alle teksten van de nieuwste builds staan nu in alle talen van Bingr (Arabisch, Chinees, Duits, Frans, Italiaans, Nederlands, Pools, Portugees, Spaans, Turks en Engels), ook de foutmeldingen, het afspeelvenster en de meldingen bij andere servers.
- Verder kijken: een tegel "Nieuwe aflevering" speelt nu altijd de nieuwe aflevering af, vanaf het begin en via de server waar de serie vandaan komt, zonder van server te wisselen. Lukt dat niet, dan opent de seriepagina in plaats van dat er niets gebeurt. Op het web opende de tegel alleen de seriepagina; nu start de aflevering meteen.

### Server

**Nieuw**

- Een account dat een plan nodig heeft maar er nog geen heeft, krijgt een herinnering om een plan te kiezen (na 24 uur) en een laatste waarschuwing (na 40 uur). Is er na 48 uur nog steeds geen plan gekozen, dan wordt het account met alles erin verwijderd. Met een abonnement krijg je 3 dagen gratis proberen.

**Verbeterd**

- De nieuwsbrief met nieuwe en populaire films en series komt nu één keer per week, op zondag, in plaats van op woensdag en zondag. Een zondag die al is verstuurd, gaat niet nog een keer. De tekst in de welkomstmail is aangepast.
- Intro overslaan: Bingr vraagt naast TheIntroDB nu ook introdb.app als de intro-tijden van een aflevering daar ontbreken (bijvoorbeeld bij nieuwere series).

**Opgelost**

- Geen Chinese, Japanse, Koreaanse of andere niet-Latijnse tekens meer in de nieuwsbrief en het maandoverzicht: een titel met zulke tekens wordt vervangen door de originele Latijnse titel of overgeslagen, en omschrijvingen en genres met zulke tekens blijven weg.
- Een account zonder plan kan ook niet meer via de server een nieuwe server toevoegen of een tv koppelen (foutmelding activation_required), zoals de apps al niets konden zonder plan.

## Versie 1.0.4 · Build 163
_2 november 2026_

### iOS, iPadOS, macOS, Android, Windows en Website

**Nieuw**

- Onderaan in Instellingen staat nu de kaart Meer apps van de ontwikkelaar, die lrvdlinden.app opent

## Versie 1.0.3 · Build 159
_1 november 2026_

### Alle apps, de website en de server

**Verbeterd**

- Met Gratis kun je op 2 apparaten ingelogd zijn; zijn het er meer, dan blijven de 2 apparaten ingelogd die je het laatst gebruikte
- Verder kijken, kinderprofielen en ondertitels via OpenSubtitles horen nu bij Lifetime; Mijn lijst en profielen blijven gratis

### Alle apps en de website

**Nieuw**

- Gezien geldt nu op al je servers: dezelfde film of aflevering staat overal als gezien, en wat je al gezien had gaat mee
- Een serie waarvan je alle uitgezonden afleveringen hebt gezien, staat als gezien

**Verbeterd**

- Met Gratis wordt je voortgang wel bewaard en blijft hervatten werken, zodat Verder kijken er na het upgraden meteen is; bestaande kinderprofielen blijven beschermd en ondertitels uit de stream blijven gratis
- Gezien en niet-gezien gaan via een wachtrij naar Trakt en komen er ook aan na een netwerkstoring of herstart, met dezelfde grens voor gezien als in Bingr
- Trakt-vinkjes kloppen beter: koppelen via het TMDB-nummer van je server en IMDb, ook titels zonder IMDb-nummer, en zoeken gebruikt alleen een treffer met de juiste titel en het juiste jaar
- Wijzigingen in Trakt komen sneller binnen: elke 15 minuten en bij terugkeer naar de app

**Opgelost**

- Trakt blijft gekoppeld: de koppeling wordt alleen vernieuwd als het nodig is en een mislukte vernieuwing logt je niet meer op al je apparaten uit
- Titels als NCIS: Hawaii, Blade Runner 2049 en Sub Zero worden niet meer ingekort

### Windows en Website

**Opgelost**

- Profielen met veel bekeken titels vullen de opslag van de browser niet meer, zodat je ingelogd blijft en je apparaat niet opnieuw meetelt

### Website en Server

**Nieuw**

- Bij de downloadknoppen zie je nu in een rode badge welke versie live staat en welke bèta het nieuwst is

### Server

**Nieuw**

- Maandrecap "Jouw maand op Bingr" voor Lifetime: op de 1e van de maand om 20:00 je kijkmaand per mail, met je toptitels, je eerste en laatste titel en de volgende aflevering
- Maandoverzicht per e-mail: op de laatste dag van de maand om 18:00 wat er de volgende maand nieuw komt in de bioscoop, op streaming en digitaal en aan nieuwe series en seizoenen

**Verbeterd**

- Een pushmelding die even niet lukt, wordt later automatisch opnieuw verstuurd
- E-mails worden betrouwbaarder verstuurd; een tijdelijke storing bij de mailserver laat geen mails meer wegvallen

**Opgelost**

- Pushmeldingen naar iPhone, iPad en Mac komen weer allemaal aan; Apple weigerde er veel omdat de server te vaak opnieuw inlogde

## Versie 1.0.2 · Build 153
_30 oktober 2026_

### Alle apps en de website

**Nieuw**

- Nieuwe rij Nu in de bioscoop op Home: de populairste films die nu in de bioscoop draaien, meteen af te spelen als ze op je server staan

**Opgelost**

- Landaanduidingen tussen streepjes zoals ┃NL┃, ｜DE｜, |4K| en | MULTI / LINGO | staan nergens meer: niet in zendernamen, categorieën, titels, afleveringen, de tv-gids, de speler, zoeken of meldingen

### Windows, Website en Server

**Opgelost**

- Servers laden weer in de webspeler, en lukt het niet, dan zie je een duidelijke melding in plaats van http_502

### Website en Server

**Verbeterd**

- Samsung TV en LG-tv worden niet meer ondersteund en staan niet meer op de website, de supportsite en de statuspagina

### Server

**Nieuw**

- De nieuwsbrief heeft de secties Top 10 deze week en Populair, met IMDb-score; een klik opent de titel in Bingr

**Verbeterd**

- Nieuwsbrief overzichtelijker: per onderwerp maximaal 6 titels in rijen van 3, alle covers even groot met titel, jaar, genre en score eronder, de Top 10 doorlopend genummerd en geen titel meer twee keer in dezelfde mail

**Opgelost**

- De statuspagina meldt geen onterechte storing meer bij Apple

## Versie 1.0.1 · Build 151
_25 oktober 2026_

### Alle apps en de website

**Nieuw**

- Nieuwe rij Zenders op Home met de logo's van je eigen zenders: je recente zenders en favorieten eerst, met het programma van nu eronder; klikken start de zender meteen
- Op Home een rij Ontdek categorieën met posters, een gekleurde balk en het logo van de streamingdienst
- Support in de app (Instellingen → Support): je tickets in Open, In behandeling en Gesloten bekijken, reageren, sluiten en een nieuw ticket maken, met een badge bij een nieuw antwoord
- Diagnose in Instellingen: startdiagnose en app-diagnose met je apparaat, systeem, netwerk, opslag en geheugen, zonder persoonsgegevens met één knop naar support te sturen
- Servers vernieuwen in het profielmenu, boven Wissel profiel
- Na het kiezen van een profiel vraagt Bingr of je je servers nu wilt bijwerken (Nu bijwerken of Later); je bewaarde lijst staat meteen klaar
- Nieuwe instelling Servers laden bij openen: Vragen, Altijd of Nooit, alleen handmatig (per apparaat)

**Verbeterd**

- Een titel of zender die op meerdere servers staat, staat maar één keer in de rijen op Home, uit de bron in je taal; de andere servers kies je op de detailpagina
- Categorieën met dezelfde naam worden één categorie, zonder dubbele titels en met de talen als label; aan- en uitzetten geldt voor alle bronnen tegelijk
- Zoeken vindt meer: losse woorden in elke volgorde, zonder accenten en voorvoegsels en met een kleine typefout
- Zoeken doorzoekt ook de catalogi van Stremio-add-ons
- Een heel grote catalogus wordt in kleine stukjes ingelezen en toegepast, zodat de app blijft reageren en minder geheugen gebruikt
- Diagnose in de taal van de app, met de langste hapering, het bijwerken per server, geleverd naast zichtbaar en haperingen tijdens het afspelen
- De startdiagnose toont bovenaan of de start goed, traag of vastgelopen was, met app-tijd los van wachten op jou en de vorige start
- Bij vastlopen legt de diagnose vast welke taak het was en of de app op de voorgrond stond
- De diagnose toont per server of zenders, films en series geleverd zijn, leeg waren, mislukten of allemaal verborgen zijn, plus de soort verbinding en de opslag als één totaal
- Een diagnose naar support bevat altijd de startdiagnose van deze en de vorige start
- Instellingen opnieuw ingedeeld in tabs: Algemeen, Afspelen, Taal en ondertitels, Servers, Profielen en kinderslot, Account, Koppelingen, Support, Diagnose en Over
- De tv-gids wordt samen met je servers bijgewerkt; is hij verlopen, dan zie je een melding met Bijwerken
- Windows-apparaten heten Windows, met een eigen icoon, in de apparatenlijst en bij Wie kijkt er nu
- Geen automatisch verversen op tijd meer: de vernieuwtermijn (elke dag, week enz.) is vervallen; je kiest zelf wanneer, of vernieuwt handmatig
- Bijwerken gaat één server tegelijk op de achtergrond, de open server eerst, en nooit tijdens het afspelen
- Nieuw op Bingr staat op de plek van Nieuw toegevoegd, met Film of Serie op elke tegel
- Verder kijken toont de cover van de film of serie

**Opgelost**

- Taal-, land- en kwaliteitsaanduidingen zoals "| NL |", "MULTI / LINGO", "[EN]" of "4K" verdwijnen overal uit de namen van categorieën, en namen in hoofdletters krijgen nette hoofdletters
- Ontdek categorieën toont Netflix niet meer twee keer en toont de logo's van streamingdiensten weer
- Geen haperingen meer bij sync toepassen en bewaren: datums worden niet meer per item opnieuw opgemaakt
- Na het starten loopt Bingr niet meer vast bij een grote bibliotheek: zwaar werk zoals sorteren, filteren, Mijn lijst, de tv-gids, opslaan en pincodes gebeurt op de achtergrond of in kleine stukjes
- Titels die je na zoeken aan Mijn lijst toevoegt (ook van een andere server of een aanbeveling) staan er meteen in, ook op je andere apparaten

### Alle apps, de website en de server

**Verbeterd**

- Pincodes worden alleen nog als beveiligde hash bewaard en gesynchroniseerd en zijn niet meer terug te lezen
- Profielen synchroniseren versleuteld via de Bingr-server
- Inloggen is beter beschermd tegen raden, met een duidelijke melding bij te veel pogingen
- Een nieuw wachtwoord moet minstens 8 tekens hebben

### iOS, iPadOS, tvOS, macOS, Windows en Website

**Verbeterd**

- Zoeken toont ook treffers uit verborgen categorieën, onderaan

**Opgelost**

- Series en films van grote of trage Xtream-servers worden los van elkaar opgehaald, met meer tijd en een nieuwe poging; een trage serieslijst houdt films en zenders niet meer op

### iOS, iPadOS, macOS, Android, Windows en Website

**Nieuw**

- Pushmelding bij een antwoord van support; tikken opent het ticket

### Android, Android TV, Windows en Website

**Verbeterd**

- Grote servers laden sneller en met veel minder geheugen; verborgen categorieën worden niet meer ingelezen

### Windows

**Nieuw**

- Bingr voor Windows: Installeer Bingr op je Windows 10- of 11-pc en kijk je zenders, films en series in een eigen venster, met volledig scherm, mediatoetsen en je Bingr-account (inloggen met e-mail of koppelcode)

**Verbeterd**

- De Windows-app meldt zich bij je account als Windows

### Windows en Website

**Verbeterd**

- Synchroniseren van Mijn lijst, voortgang en geschiedenis gebeurt op de achtergrond, zonder haperingen, ook bij een groot profiel
- Na 5 foute pincodes geldt ook in de webspeler een oplopende wachttijd
- De webspeler is strenger beveiligd: alle scripts komen van Bingr zelf

### Website en Server

**Verbeterd**

- Statuspagina: een mislukte build geeft niet meer meteen een grote storing; alleen de echte build telt, en pas na twee mislukte builds op rij (of na 2 uur) is het een storing
- Een supportticket koppel je aan je account en is alleen voor jou zichtbaar

### Server

**Verbeterd**

- Een diagnose bij een supportvraag laat nu zien waar de app bij het starten en bijwerken op wacht, hoeveel van je catalogus verborgen is en of het afspelen haperde
- Mails van Bingr: de afbeelding staat niet meer in een donker kader en een afbeelding die niet laadt geeft geen groot leeg vlak meer
- Support: de diagnose uit de app is uitgebreider en adressen en servernamen worden er beter uit gehaald
- Kijkgeschiedenis, statistieken en supportberichten staan versleuteld opgeslagen
- De webproxy werkt alleen nog voor je eigen servers, met limieten per account

**Opgelost**

- Profielfoto's zijn beter afgeschermd per account
- Mails aan support@bingr.online worden weer altijd een ticket, ook als ze al gelezen waren; reacties komen in het bestaande ticket en niets wordt dubbel geïmporteerd

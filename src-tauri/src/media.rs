// Wanneer houdt Bingr de globale mediatoetsen vast? Alleen als het venster focus heeft of er een video/audio speelt
// (WebView2 IsDocumentPlayingAudio). Anders gaan ze naar de app die er iets mee doet (Spotify e.d.); een globale
// sneltoets is exclusief en verdringt die anders zolang Bingr open staat. Los van Tauri, zodat dit te testen is
// (tools/navtest, ook in de workflow Build).

/// Wat te doen met de sneltoetsen na een verandering van focus of afspelen.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Step {
    Register,
    Unregister,
    Keep,
}

/// Moeten de mediatoetsen nu bij Bingr liggen?
pub fn wanted(focused: bool, playing: bool) -> bool {
    focused || playing
}

/// Volgende stap, gegeven of ze nu geregistreerd zijn.
pub fn step(registered: bool, focused: bool, playing: bool) -> Step {
    match (registered, wanted(focused, playing)) {
        (false, true) => Step::Register,
        (true, false) => Step::Unregister,
        _ => Step::Keep,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_of_afspelen_houdt_de_toetsen() {
        assert!(wanted(true, false) && wanted(false, true) && wanted(true, true));
        assert!(!wanted(false, false));
    }

    #[test]
    fn stappen() {
        // start: venster heeft focus, nog niets geregistreerd
        assert_eq!(step(false, true, false), Step::Register);
        // focus kwijt en niets aan het afspelen: vrijgeven voor Spotify e.d.
        assert_eq!(step(true, false, false), Step::Unregister);
        // focus kwijt maar er speelt iets (ander venster ervoor, geminimaliseerd): houden
        assert_eq!(step(true, false, true), Step::Keep);
        // stopt met spelen zonder focus: vrijgeven
        assert_eq!(step(true, false, false), Step::Unregister);
        // niets te doen
        assert_eq!(step(false, false, false), Step::Keep);
        assert_eq!(step(true, true, true), Step::Keep);
        // speelt op de achtergrond terwijl ze vrij waren (focus was al weg): weer vastleggen
        assert_eq!(step(false, false, true), Step::Register);
    }
}

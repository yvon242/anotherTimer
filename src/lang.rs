//! Every text shown to the user, in each language.
//!
//! To add a language: add a variant to [`Language`] and let the compiler point
//! at what is missing. The fonts in use cover the Latin, Greek and Cyrillic
//! scripts.

use crate::dnd;
use serde::{Deserialize, Serialize};
use windows::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "en")]
    English,
    #[serde(rename = "fr")]
    French,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "it")]
    Italian,
}

impl Language {
    pub const ALL: [Self; 5] = [
        Self::English,
        Self::French,
        Self::German,
        Self::Spanish,
        Self::Italian,
    ];

    /// The language Windows is displayed in, or English if we do not have it.
    pub fn of_system() -> Self {
        // SAFETY: takes no argument and cannot fail.
        Self::from_windows_id(unsafe { GetUserDefaultUILanguage() })
    }

    fn from_windows_id(id: u16) -> Self {
        // The low 10 bits are the language, the others the country.
        match id & 0x3FF {
            0x07 => Self::German,
            0x0A => Self::Spanish,
            0x0C => Self::French,
            0x10 => Self::Italian,
            _ => Self::English,
        }
    }

    /// Short label of the button that selects the language.
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "EN",
            Self::French => "FR",
            Self::German => "DE",
            Self::Spanish => "ES",
            Self::Italian => "IT",
        }
    }

    /// In the language itself, so that its speakers recognise it.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::French => "Français",
            Self::German => "Deutsch",
            Self::Spanish => "Español",
            Self::Italian => "Italiano",
        }
    }

    pub fn texts(self) -> &'static Texts {
        match self {
            Self::English => &ENGLISH,
            Self::French => &FRENCH,
            Self::German => &GERMAN,
            Self::Spanish => &SPANISH,
            Self::Italian => &ITALIAN,
        }
    }
}

pub struct Texts {
    // Header
    pub settings: &'static str,
    pub keep_on_top: &'static str,
    pub close: &'static str,
    // Settings screen
    pub play_sound: &'static str,
    pub mute_during_focus: &'static str,
    pub auto_breaks: &'static str,
    pub close_to_tray: &'static str,
    pub language: &'static str,
    pub done: &'static str,
    // Tabs
    pub timer: &'static str,
    pub stopwatch: &'static str,
    pub focus: &'static str,
    // Buttons
    pub start: &'static str,
    pub pause: &'static str,
    pub resume: &'static str,
    pub reset: &'static str,
    /// Button, and name of each lap in the list.
    pub lap: &'static str,
    // Columns of the list of laps
    pub lap_time: &'static str,
    pub lap_total: &'static str,
    // Above the digits
    pub label_countdown: &'static str,
    pub label_elapsed: &'static str,
    pub label_time_up: &'static str,
    pub label_focus: &'static str,
    pub label_short_break: &'static str,
    pub label_long_break: &'static str,
    pub label_muted: &'static str,
    pub label_mute_failed: &'static str,
    // Notification area
    pub open: &'static str,
    pub quit: &'static str,
    pub countdown: &'static str,
    pub on_break: &'static str,
    pub stopwatch_running: &'static str,
    /// Between a name and its value: French puts a space before the colon.
    pub colon: &'static str,
    // Errors
    pub error_ignored: &'static str,
    pub error_reverted: &'static str,
    pub error_no_profile: &'static str,
}

impl Texts {
    pub fn error<'a>(&'a self, error: &'a dnd::Error) -> &'a str {
        match error {
            dnd::Error::Ignored => self.error_ignored,
            dnd::Error::Reverted => self.error_reverted,
            dnd::Error::NoProfile => self.error_no_profile,
            dnd::Error::System(message) => message,
        }
    }
}

static ENGLISH: Texts = Texts {
    settings: "Settings",
    keep_on_top: "Keep on top",
    close: "Close",
    play_sound: "Play a sound when time is up",
    mute_during_focus: "Mute all notifications during Focus",
    auto_breaks: "Chain focus sessions and breaks",
    close_to_tray: "Keep running in the notification area when closed",
    language: "Language",
    done: "Done",
    timer: "Timer",
    stopwatch: "Stopwatch",
    focus: "Focus",
    start: "Start",
    pause: "Pause",
    resume: "Resume",
    reset: "Reset",
    lap: "Lap",
    lap_time: "Time",
    lap_total: "Total",
    label_countdown: "COUNTDOWN",
    label_elapsed: "ELAPSED",
    label_time_up: "TIME'S UP",
    label_focus: "FOCUS",
    label_short_break: "SHORT BREAK",
    label_long_break: "LONG BREAK",
    label_muted: "NOTIFICATIONS OFF",
    label_mute_failed: "NOTIFICATION SETTING FAILED",
    open: "Open",
    quit: "Quit",
    countdown: "Countdown",
    on_break: "Break",
    stopwatch_running: "Stopwatch running",
    colon: ": ",
    error_ignored: "Windows ignored the request",
    error_reverted: "Windows keeps reverting the notification mode",
    error_no_profile: "Windows returned no notification profile",
};

static FRENCH: Texts = Texts {
    settings: "Réglages",
    keep_on_top: "Garder au premier plan",
    close: "Fermer",
    play_sound: "Jouer un son à la fin du temps",
    mute_during_focus: "Couper toutes les notifications pendant le Focus",
    auto_breaks: "Enchaîner les sessions de focus et les pauses",
    close_to_tray: "Rester dans la zone de notification à la fermeture",
    language: "Langue",
    done: "Terminé",
    timer: "Minuteur",
    stopwatch: "Chronomètre",
    focus: "Focus",
    start: "Démarrer",
    pause: "Pause",
    resume: "Reprendre",
    reset: "Réinitialiser",
    lap: "Tour",
    lap_time: "Temps",
    lap_total: "Total",
    label_countdown: "COMPTE À REBOURS",
    label_elapsed: "TEMPS ÉCOULÉ",
    label_time_up: "C'EST TERMINÉ",
    label_focus: "FOCUS",
    label_short_break: "PAUSE COURTE",
    label_long_break: "PAUSE LONGUE",
    label_muted: "NOTIFICATIONS COUPÉES",
    label_mute_failed: "ÉCHEC DU RÉGLAGE DES NOTIFICATIONS",
    open: "Ouvrir",
    quit: "Quitter",
    countdown: "Compte à rebours",
    on_break: "Pause",
    stopwatch_running: "Chronomètre en cours",
    colon: "\u{a0}: ",
    error_ignored: "Windows a ignoré la demande",
    error_reverted: "Windows annule sans cesse le changement du mode de notification",
    error_no_profile: "Windows n'a renvoyé aucun profil de notification",
};

static GERMAN: Texts = Texts {
    settings: "Einstellungen",
    keep_on_top: "Im Vordergrund halten",
    close: "Schließen",
    play_sound: "Ton abspielen, wenn die Zeit abgelaufen ist",
    mute_during_focus: "Alle Benachrichtigungen im Fokus stummschalten",
    auto_breaks: "Fokussitzungen und Pausen automatisch abwechseln",
    close_to_tray: "Beim Schließen im Infobereich weiterlaufen",
    language: "Sprache",
    done: "Fertig",
    timer: "Timer",
    stopwatch: "Stoppuhr",
    focus: "Fokus",
    start: "Starten",
    pause: "Pause",
    resume: "Fortsetzen",
    reset: "Zurücksetzen",
    lap: "Runde",
    lap_time: "Zeit",
    lap_total: "Gesamt",
    label_countdown: "COUNTDOWN",
    label_elapsed: "VERSTRICHEN",
    label_time_up: "ZEIT ABGELAUFEN",
    label_focus: "FOKUS",
    label_short_break: "KURZE PAUSE",
    label_long_break: "LANGE PAUSE",
    label_muted: "BENACHRICHTIGUNGEN AUS",
    label_mute_failed: "STUMMSCHALTUNG FEHLGESCHLAGEN",
    open: "Öffnen",
    quit: "Beenden",
    countdown: "Countdown",
    on_break: "Pause",
    stopwatch_running: "Stoppuhr läuft",
    colon: ": ",
    error_ignored: "Windows hat die Anfrage ignoriert",
    error_reverted: "Windows setzt den Benachrichtigungsmodus immer wieder zurück",
    error_no_profile: "Windows hat kein Benachrichtigungsprofil zurückgegeben",
};

static SPANISH: Texts = Texts {
    settings: "Ajustes",
    keep_on_top: "Mantener en primer plano",
    close: "Cerrar",
    play_sound: "Reproducir un sonido al acabar el tiempo",
    mute_during_focus: "Silenciar las notificaciones durante el enfoque",
    auto_breaks: "Encadenar sesiones de enfoque y descansos",
    close_to_tray: "Seguir en el área de notificación al cerrar",
    language: "Idioma",
    done: "Listo",
    timer: "Temporizador",
    stopwatch: "Cronómetro",
    focus: "Enfoque",
    start: "Iniciar",
    pause: "Pausar",
    resume: "Reanudar",
    reset: "Restablecer",
    lap: "Vuelta",
    lap_time: "Tiempo",
    lap_total: "Total",
    label_countdown: "CUENTA ATRÁS",
    label_elapsed: "TRANSCURRIDO",
    label_time_up: "SE ACABÓ EL TIEMPO",
    label_focus: "ENFOQUE",
    label_short_break: "DESCANSO CORTO",
    label_long_break: "DESCANSO LARGO",
    label_muted: "NOTIFICACIONES SILENCIADAS",
    label_mute_failed: "ERROR AL AJUSTAR LAS NOTIFICACIONES",
    open: "Abrir",
    quit: "Salir",
    countdown: "Cuenta atrás",
    on_break: "Descanso",
    stopwatch_running: "Cronómetro en marcha",
    colon: ": ",
    error_ignored: "Windows ha ignorado la solicitud",
    error_reverted: "Windows revierte continuamente el modo de notificación",
    error_no_profile: "Windows no ha devuelto ningún perfil de notificación",
};

static ITALIAN: Texts = Texts {
    settings: "Impostazioni",
    keep_on_top: "Mantieni in primo piano",
    close: "Chiudi",
    play_sound: "Riproduci un suono allo scadere del tempo",
    mute_during_focus: "Silenzia tutte le notifiche durante il Focus",
    auto_breaks: "Alterna automaticamente sessioni di focus e pause",
    close_to_tray: "Resta nell'area di notifica alla chiusura",
    language: "Lingua",
    done: "Fine",
    timer: "Timer",
    stopwatch: "Cronometro",
    focus: "Focus",
    start: "Avvia",
    pause: "Pausa",
    resume: "Riprendi",
    reset: "Reimposta",
    lap: "Giro",
    lap_time: "Tempo",
    lap_total: "Totale",
    label_countdown: "CONTO ALLA ROVESCIA",
    label_elapsed: "TEMPO TRASCORSO",
    label_time_up: "TEMPO SCADUTO",
    label_focus: "FOCUS",
    label_short_break: "PAUSA BREVE",
    label_long_break: "PAUSA LUNGA",
    label_muted: "NOTIFICHE DISATTIVATE",
    label_mute_failed: "IMPOSTAZIONE NOTIFICHE NON RIUSCITA",
    open: "Apri",
    quit: "Esci",
    countdown: "Conto alla rovescia",
    on_break: "Pausa",
    stopwatch_running: "Cronometro in corso",
    colon: ": ",
    error_ignored: "Windows ha ignorato la richiesta",
    error_reverted: "Windows continua ad annullare la modalità di notifica",
    error_no_profile: "Windows non ha restituito alcun profilo di notifica",
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn recognises_the_windows_language_whatever_the_country() {
        for (id, language) in [
            (0x0409, Language::English), // United States
            (0x040C, Language::French),  // France
            (0x0C0C, Language::French),  // Canada
            (0x0807, Language::German),  // Switzerland
            (0x0C0A, Language::Spanish), // Spain
            (0x0410, Language::Italian), // Italy
            (0x0411, Language::English), // Japanese: not available
        ] {
            assert_eq!(Language::from_windows_id(id), language, "{id:#06x}");
        }
    }

    /// egui tells the controls apart by their text (see `widgets.rs`).
    #[test]
    fn controls_shown_together_have_different_texts() {
        for language in Language::ALL {
            let t = language.texts();
            let header = [t.settings, t.keep_on_top, t.close];
            let settings = [
                t.play_sound,
                t.mute_during_focus,
                t.auto_breaks,
                t.close_to_tray,
                t.done,
            ];
            let main = [
                t.timer,
                t.stopwatch,
                t.focus,
                t.start,
                t.pause,
                t.resume,
                t.reset,
                t.lap,
            ];
            for screen in [&settings[..], &main[..]] {
                let mut seen = HashSet::new();
                for text in header.iter().chain(screen) {
                    assert!(seen.insert(text), "{language:?}: {text}");
                }
            }
        }
    }
}

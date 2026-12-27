#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    De,
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::De => "de",
            Lang::En => "en",
        }
    }
    pub fn from_code(s: &str) -> Lang {
        if s.eq_ignore_ascii_case("en") {
            Lang::En
        } else {
            Lang::De
        }
    }
}

pub struct Tr {
    pub app_title: &'static str,
    pub menu: &'static str,
    // Actions
    pub act_shutdown: &'static str,
    pub act_sleep: &'static str,
    pub act_screen: &'static str,
    pub desc_shutdown: &'static str,
    pub desc_sleep: &'static str,
    pub desc_screen: &'static str,
    // Main
    pub now_label: &'static str,
    pub action_label: &'static str,
    pub countdown: &'static str,
    pub timer1: &'static str,
    pub timer2: &'static str,
    pub timer: &'static str,
    pub min: &'static str,
    pub sec: &'static str,
    pub reoff_label: &'static str,
    pub reoff_1: &'static str,
    pub reoff_2: &'static str,
    pub reoff_5: &'static str,
    pub reoff_custom: &'static str,
    pub custom_min_label: &'static str,
    pub t1_restart: &'static str,
    pub t1_restart_tip: &'static str,
    pub start_btn: &'static str,
    pub cancel_btn: &'static str,
    pub timer1_prefix: &'static str,
    pub timer_prefix: &'static str,
    pub countdown_prefix: &'static str,
    pub timer2_prefix: &'static str,
    pub screen_off_wakes: &'static str,
    pub closing_programs: &'static str,
    pub program_singular: &'static str,
    pub program_plural: &'static str,
    // Common
    pub is_de: bool,
    pub ok: &'static str,
    // Settings
    pub settings_title: &'static str,
    pub sec_security: &'static str,
    pub opt_confirm_start: &'static str,
    pub opt_confirm_cancel: &'static str,
    pub sec_tray: &'static str,
    pub sec_defaults: &'static str,
    pub opt_show_tray: &'static str,
    pub close_action_label: &'static str,
    pub close_quit: &'static str,
    pub close_tray: &'static str,
    pub opt_remember_pos: &'static str,
    pub defaults_hint: &'static str,
    // Confirms
    pub confirm_start_title: &'static str,
    pub confirm_yes: &'static str,
    pub confirm_no: &'static str,
    pub confirm_start_body_shutdown: &'static str,
    pub confirm_start_body_sleep: &'static str,
    pub confirm_start_body_screen: &'static str,
    pub confirm_cancel_title: &'static str,
    pub confirm_cancel_body: &'static str,
    pub confirm_quit_title: &'static str,
    pub confirm_quit_body: &'static str,
    // Programs
    pub programs_title: &'static str,
    pub programs_hint: &'static str,
    pub running: &'static str,
    pub not_running: &'static str,
    pub kill_now: &'static str,
    pub remove: &'static str,
    pub add_program: &'static str,
    pub from_running: &'static str,
    pub no_programs: &'static str,
    pub filter_exe: &'static str,
    pub add_dialog_title: &'static str,
    pub running_title: &'static str,
    pub running_hint: &'static str,
    pub added: &'static str,
    pub add: &'static str,
    pub refresh: &'static str,
    pub no_running: &'static str,
    // About / command line / help
    pub about_title: &'static str,
    pub about_version: &'static str,
    pub about_desc: &'static str,
    pub cmdline_title: &'static str,
    pub help_title: &'static str,
    // Menu
    pub m_file: &'static str,
    pub m_settings: &'static str,
    pub m_open_profile: &'static str,
    pub m_open_autostart: &'static str,
    pub m_quit: &'static str,
    pub m_view: &'static str,
    pub m_always_top: &'static str,
    pub m_dark: &'static str,
    pub m_light: &'static str,
    pub m_language: &'static str,
    pub m_help: &'static str,
    pub m_about: &'static str,
    pub m_cmdline: &'static str,
    pub m_help_item: &'static str,
    // Tray
    pub tray_open: &'static str,
    pub tray_cancel: &'static str,
    pub tray_quit: &'static str,
    pub tray_tip_idle: &'static str,
}

pub fn tr(lang: Lang) -> &'static Tr {
    match lang {
        Lang::De => &DE,
        Lang::En => &EN,
    }
}

impl Tr {
    pub fn programs_button(&self, n: usize) -> String {
        if n == 1 {
            format!("{} (1 {})", self.programs_title, self.program_singular)
        } else {
            format!("{} ({} {})", self.programs_title, n, self.program_plural)
        }
    }
    pub fn timer1_running(&self, t: &str) -> String {
        format!("{}{}", self.timer1_prefix, t)
    }
    pub fn timer_running(&self, t: &str) -> String {
        format!("{}{}", self.timer_prefix, t)
    }
    pub fn countdown_running(&self, t: &str) -> String {
        format!("{}{}", self.countdown_prefix, t)
    }
    pub fn timer2_running(&self, t: &str) -> String {
        format!("{}{}", self.timer2_prefix, t)
    }
    pub fn confirm_start_body(&self, action_key: &str) -> &'static str {
        match action_key {
            "sleep" => self.confirm_start_body_sleep,
            "screen" => self.confirm_start_body_screen,
            _ => self.confirm_start_body_shutdown,
        }
    }
    pub fn weekday(&self, idx: usize) -> &'static str {
        let names = if self.is_de { &DE_WEEKDAYS } else { &EN_WEEKDAYS };
        names[idx % 7]
    }
}

const DE_WEEKDAYS: [&'static str; 7] = [
    "Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag",
];
const EN_WEEKDAYS: [&'static str; 7] = [
    "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday",
];

impl Tr {
    pub fn about_lines(&self) -> &'static [&'static str] {
        if self.is_de {
            &[
                "Drei Aktionen mit frei wählbaren Timern",
                "Programme nach Ablauf des Timers automatisch schließen",
                "Bildschirm nach neuer Eingabe erneut ausschalten",
                "Tray-Symbol, Profile und Kommandozeile",
            ]
        } else {
            &[
                "Three actions with freely selectable timers",
                "Automatically close programs when the timer ends",
                "Turn the screen off again after new input",
                "Tray icon, profiles and command line",
            ]
        }
    }

    pub fn cmdline_sections(&self) -> &'static [(&'static str, &'static str)] {
        if self.is_de {
            &[
                (
                    "--minimized",
                    "Startet SleepyRust minimiert im Tray. Laufende Timer arbeiten weiter.",
                ),
                (
                    "--profile <datei>",
                    "Verwendet die angegebene Datei als Konfiguration. Ohne diese Option gilt %APPDATA%\\SleepyRust\\config.json.",
                ),
                (
                    "Beispiel",
                    "SleepyRust.exe --minimized --profile \"C:\\Timer\\nacht.json\"",
                ),
            ]
        } else {
            &[
                (
                    "--minimized",
                    "Starts SleepyRust minimized in the tray. Running timers keep working.",
                ),
                (
                    "--profile <file>",
                    "Uses the given file as configuration. Without this option %APPDATA%\\SleepyRust\\config.json is used.",
                ),
                (
                    "Example",
                    "SleepyRust.exe --minimized --profile \"C:\\Timers\\night.json\"",
                ),
            ]
        }
    }

    pub fn help_sections(&self) -> &'static [(&'static str, &'static str)] {
        if self.is_de {
            &[
                (
                    "Herunterfahren",
                    "Startet einen Countdown. Läuft er ab, wird der PC heruntergefahren. Der Fortschritt erscheint in der Taskleiste.",
                ),
                (
                    "Sleep Mode",
                    "Nach Timer 1 werden die aktiven Programme geschlossen, der Bildschirm ausgeschaltet und Timer 2 gestartet. Nach Timer 2 wird der PC heruntergefahren.",
                ),
                (
                    "Timer 1 neu starten",
                    "Im Sleep Mode startet „Neu starten“ bei Timer 1 den Timer 1 neu. Nach Ablauf werden die Programme erneut geschlossen und der Bildschirm wieder ausgeschaltet. Timer 2 bleibt unverändert und fährt den PC zur festen Zeit herunter.",
                ),
                (
                    "Sleep Mode (nur Bildschirm aus)",
                    "Nach Ablauf des Timers werden die aktiven Programme geschlossen und der Bildschirm ausgeschaltet. Der PC bleibt an.",
                ),
                (
                    "Bildschirm wieder aus",
                    "Im Sleep Mode wartet SleepyRust nach dem Ausschalten auf eine neue Eingabe. Danach schaltet es den Bildschirm nach der gewählten Zeit erneut aus. Ist das Intervall länger als die restliche Timer-2-Zeit, entfällt das erneute Ausschalten.",
                ),
                (
                    "Abbrechen",
                    "Abbrechen stoppt den Timer und alle weiteren Schritte. Der Bildschirmzustand bleibt unverändert.",
                ),
                (
                    "Programme",
                    "Programme werden über ihren Exe-Dateinamen erkannt. „sofort beenden“ beendet ein Programm direkt, ohne vorher WM_CLOSE zu senden.",
                ),
            ]
        } else {
            &[
                (
                    "Shut down",
                    "Starts a countdown. When it ends, the PC shuts down. Progress is shown in the taskbar.",
                ),
                (
                    "Sleep mode",
                    "After Timer 1 the active programs are closed, the screen turns off and Timer 2 starts. After Timer 2 the PC shuts down.",
                ),
                (
                    "Restart Timer 1",
                    "In sleep mode, “Restart” next to Timer 1 starts Timer 1 again. When it ends, the programs are closed again and the screen turns off again. Timer 2 stays unchanged and shuts the PC down at its fixed time.",
                ),
                (
                    "Sleep mode (screen off only)",
                    "When the timer ends, the active programs are closed and the screen turns off. The PC stays on.",
                ),
                (
                    "Screen off again",
                    "In sleep mode, after the screen is turned off, SleepyRust waits for new input. Then it turns the screen off again after the selected time. If the interval is longer than the remaining Timer 2 time, the screen is not turned off again.",
                ),
                (
                    "Cancel",
                    "Cancel stops the timer and all further steps. The screen state stays unchanged.",
                ),
                (
                    "Programs",
                    "Programs are matched by their exe file name. “kill now” ends a program directly without sending WM_CLOSE first.",
                ),
            ]
        }
    }
}

static DE: Tr = Tr {
    app_title: "SleepyRust",
    menu: "Menü",
    act_shutdown: "Herunterfahren",
    act_sleep: "Sleep Mode",
    act_screen: "Sleep Mode (nur Bildschirm aus)",
    desc_shutdown: "Countdown, dann PC herunterfahren",
    desc_sleep: "Timer 1, Programme schließen, Bildschirm aus, Timer 2",
    desc_screen: "Timer, Programme beenden, Bildschirm aus",
    now_label: "Jetzt:",
    action_label: "Aktion:",
    countdown: "Countdown",
    timer1: "Timer 1",
    timer2: "Timer 2",
    timer: "Timer",
    min: "Min",
    sec: "Sek",
    reoff_label: "Bildschirm wieder aus nach",
    reoff_1: "1 Minute",
    reoff_2: "2 Minuten",
    reoff_5: "5 Minuten",
    reoff_custom: "Eigene",
    custom_min_label: "Eigene Minuten",
    t1_restart: "Neu starten",
    t1_restart_tip: "Startet Timer 1 neu. Timer 2 bleibt unverändert.",
    start_btn: "Countdown starten",
    cancel_btn: "Abbrechen",
    timer1_prefix: "Timer 1 läuft – ",
    timer_prefix: "Timer läuft – ",
    countdown_prefix: "Countdown läuft – ",
    timer2_prefix: "Timer 2 läuft – ",
    screen_off_wakes: "Bildschirm aus – Eingabe weckt",
    closing_programs: "Programme werden beendet …",
    program_singular: "Programm",
    program_plural: "Programme",
    is_de: true,
    ok: "OK",
    settings_title: "Einstellungen",
    sec_security: "Sicherheit",
    opt_confirm_start: "Sicherheitsabfrage vor dem Start",
    opt_confirm_cancel: "Sicherheitsabfrage vor dem Abbruch",
    sec_tray: "Tray und Fenster",
    sec_defaults: "Standardwerte",
    opt_show_tray: "Tray-Symbol anzeigen",
    close_action_label: "Beim Klick auf X:",
    close_quit: "Beenden",
    close_tray: "In den Tray",
    opt_remember_pos: "Fensterposition merken",
    defaults_hint: "Aktion, Timer, Programmliste und Bildschirm-aus-Zeit werden automatisch aus dem Hauptfenster übernommen und in der Konfiguration gespeichert.",
    confirm_start_title: "Aktion starten?",
    confirm_start_body_shutdown: "Der PC wird nach Ablauf des Countdowns heruntergefahren.",
    confirm_start_body_sleep: "Nach Timer 1 werden die aktiven Programme geschlossen und der Bildschirm ausgeschaltet. Nach Timer 2 wird der PC heruntergefahren.",
    confirm_start_body_screen: "Nach Ablauf des Timers werden die aktiven Programme geschlossen und der Bildschirm ausgeschaltet. Der PC bleibt an.",
    confirm_cancel_title: "Vorgang abbrechen?",
    confirm_cancel_body: "Der laufende Timer wird gestoppt.",
    confirm_yes: "Ja",
    confirm_no: "Nein",
    confirm_quit_title: "Timer läuft noch – wirklich beenden?",
    confirm_quit_body: "Der laufende Timer wird gestoppt und SleepyRust beendet.",
    programs_title: "Programme auswählen",
    programs_hint: "Diese Programme werden nach Ablauf des Timers geschlossen. Programme werden über ihren Exe-Dateinamen erkannt.",
    running: "läuft",
    not_running: "läuft nicht",
    kill_now: "sofort beenden",
    remove: "Entfernen",
    add_program: "Programm hinzufügen …",
    from_running: "Aus laufenden Programmen …",
    no_programs: "Noch keine Programme hinzugefügt.",
    filter_exe: "Programme (*.exe)",
    add_dialog_title: "Programm auswählen",
    running_title: "Aus laufenden Programmen",
    running_hint: "Auf ein Programm klicken, um es hinzuzufügen.",
    added: "Hinzugefügt",
    add: "Hinzufügen",
    refresh: "Aktualisieren",
    no_running: "Keine laufenden Programme gefunden.",
    about_title: "Über SleepyRust",
    about_version: "Version 1.0.0",
    about_desc: "Shutdown, Sleep Mode und Bildschirm-Aus mit Timer – schlank, schnell und ohne Installation.",
    cmdline_title: "Kommandozeile",
    help_title: "Hilfe",
    m_file: "Datei",
    m_settings: "Einstellungen",
    m_open_profile: "Profilordner öffnen",
    m_open_autostart: "Autostart-Ordner öffnen",
    m_quit: "SleepyRust beenden",
    m_view: "Ansicht",
    m_always_top: "Immer im Vordergrund",
    m_dark: "Dunkel",
    m_light: "Hell",
    m_language: "Sprache",
    m_help: "Hilfe",
    m_about: "Über",
    m_cmdline: "Kommandozeile",
    m_help_item: "Hilfe",
    tray_open: "Öffnen",
    tray_cancel: "Abbrechen",
    tray_quit: "Beenden",
    tray_tip_idle: "SleepyRust 1.0.0",
};

static EN: Tr = Tr {
    app_title: "SleepyRust",
    menu: "Menu",
    act_shutdown: "Shut down",
    act_sleep: "Sleep mode",
    act_screen: "Sleep mode (screen off only)",
    desc_shutdown: "Countdown, then shut down the PC",
    desc_sleep: "Timer 1, close programs, screen off, Timer 2",
    desc_screen: "Timer, close programs, screen off",
    now_label: "Now:",
    action_label: "Action:",
    countdown: "Countdown",
    timer1: "Timer 1",
    timer2: "Timer 2",
    timer: "Timer",
    min: "Min",
    sec: "Sec",
    reoff_label: "Screen off again after",
    reoff_1: "1 minute",
    reoff_2: "2 minutes",
    reoff_5: "5 minutes",
    reoff_custom: "Custom",
    custom_min_label: "Custom minutes",
    t1_restart: "Restart",
    t1_restart_tip: "Restarts Timer 1. Timer 2 stays unchanged.",
    start_btn: "Start countdown",
    cancel_btn: "Cancel",
    timer1_prefix: "Timer 1 running – ",
    timer_prefix: "Timer running – ",
    countdown_prefix: "Countdown running – ",
    timer2_prefix: "Timer 2 running – ",
    screen_off_wakes: "Screen off – input wakes",
    closing_programs: "Closing programs …",
    program_singular: "program",
    program_plural: "programs",
    is_de: false,
    ok: "OK",
    settings_title: "Settings",
    sec_security: "Security",
    opt_confirm_start: "Confirmation prompt before start",
    opt_confirm_cancel: "Confirmation prompt before cancel",
    sec_tray: "Tray and window",
    sec_defaults: "Default values",
    opt_show_tray: "Show tray icon",
    close_action_label: "When clicking X:",
    close_quit: "Quit",
    close_tray: "To tray",
    opt_remember_pos: "Remember window position",
    defaults_hint: "Action, timers, program list and screen-off time are taken over automatically from the main window and saved in the configuration.",
    confirm_start_title: "Start action?",
    confirm_start_body_shutdown: "The PC will shut down when the countdown ends.",
    confirm_start_body_sleep: "After Timer 1 the active programs are closed and the screen turns off. After Timer 2 the PC shuts down.",
    confirm_start_body_screen: "When the timer ends, the active programs are closed and the screen turns off. The PC stays on.",
    confirm_cancel_title: "Cancel process?",
    confirm_cancel_body: "The running timer will be stopped.",
    confirm_yes: "Yes",
    confirm_no: "No",
    confirm_quit_title: "Timer still running – really exit?",
    confirm_quit_body: "The running timer will be stopped and SleepyRust will exit.",
    programs_title: "Select programs",
    programs_hint: "These programs are closed when the timer ends. Programs are matched by their exe file name.",
    running: "running",
    not_running: "not running",
    kill_now: "kill now",
    remove: "Remove",
    add_program: "Add program …",
    from_running: "From running programs …",
    no_programs: "No programs added yet.",
    filter_exe: "Programs (*.exe)",
    add_dialog_title: "Select program",
    running_title: "From running programs",
    running_hint: "Click a program to add it.",
    added: "Added",
    add: "Add",
    refresh: "Refresh",
    no_running: "No running programs found.",
    about_title: "About SleepyRust",
    about_version: "Version 1.0.0",
    about_desc: "Shut down, sleep mode and screen-off with timers – small, fast and portable.",
    cmdline_title: "Command line",
    help_title: "Help",
    m_file: "File",
    m_settings: "Settings",
    m_open_profile: "Open profile folder",
    m_open_autostart: "Open startup folder",
    m_quit: "Exit SleepyRust",
    m_view: "View",
    m_always_top: "Always on top",
    m_dark: "Dark",
    m_light: "Light",
    m_language: "Language",
    m_help: "Help",
    m_about: "About",
    m_cmdline: "Command line",
    m_help_item: "Help",
    tray_open: "Open",
    tray_cancel: "Cancel",
    tray_quit: "Exit",
    tray_tip_idle: "SleepyRust 1.0.0",
};

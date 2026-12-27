# SleepyRust

**English** | [Deutsch](#deutsch)

<img src="assets/screenshot-en.png" alt="SleepyRust main window (English, dark theme, Sleep mode selected)" width="320">

SleepyRust is a small, portable Windows tool for shutting down the PC, closing programs and turning off the screen on a timer. It has a compact window (320 px wide), a tray icon, a German and English interface and a command line. Version 1.0.0.

## Actions

- **Shut down** – counts down, then shuts down the PC. The progress is shown on the taskbar button.
- **Sleep mode** – after Timer 1 the selected programs are closed, the screen turns off and Timer 2 starts. When Timer 2 ends, the PC shuts down.
- **Sleep mode (screen off only)** – one timer. When it ends, the selected programs are closed and the screen turns off. The PC stays on.

### How Sleep mode works

1. **Timer 1** runs. While it runs, the screen is not turned off.
2. When Timer 1 ends, the enabled programs are closed. Programs get `WM_CLOSE` first and are ended after about 2 seconds if they are still running. With "kill now" a program is ended directly.
3. The screen turns off and **Timer 2** starts.
4. After the screen is turned off, SleepyRust waits for new input (keyboard or mouse). When the screen wakes up, it turns the screen off again after the chosen time: 1, 2, 5 or a custom number of minutes. This is skipped if the interval is longer than the remaining Timer 2 time. "Screen off again" is only active in Sleep mode.
5. When Timer 2 ends, the PC shuts down.

**Restart Timer 1:** While Sleep mode runs, the Timer 1 row is a button. Click **Restart** (or anywhere on the row) to start Timer 1 again from its full duration. When it ends, the programs are closed again and the screen turns off again. Timer 2 stays unchanged: if Timer 2 is already running, it keeps its end time and the PC shuts down at that time. If Timer 2 has not started yet, it starts after Timer 1 ends as usual.

In **Sleep mode (screen off only)** steps 1 to 3 run without Timer 2: after the programs are closed and the screen is off, the process ends. The PC stays on.

**Cancel** stops the timer and all further steps. The screen state stays unchanged. A confirmation can be turned on in the settings.

## Programs

The program list is matched by exe file name. Each entry has:

- an **checkbox** to enable or disable it,
- **"kill now"** to end the program directly without `WM_CLOSE`,
- a **Remove** button.

Programs can be added with a file dialog or picked from the list of running programs. A green dot shows if a program is currently running.

## Tray and window

- Left click on the tray icon shows or focuses the window. The tooltip shows the current status.
- The tray menu can open the window, cancel a running timer and exit SleepyRust.
- In the settings you choose whether clicking **X** quits SleepyRust or hides the window to the tray. With "In the tray", timers keep running in the background. If the tray icon is turned off, X quits SleepyRust.
- Only one SleepyRust runs per configuration file. Starting the exe again shows the running window and ends the second process at once. With `--minimized` the second start stays hidden.

## Settings

- Confirmation prompt before start and before cancel
- Show tray icon
- X behavior: quit or minimize to tray
- Remember window position

The menu contains: settings, open profile folder, open autostart folder, exit; always on top, dark/light; language Deutsch/English; About, command line and help.

## Command line

```text
SleepyRust.exe --minimized
SleepyRust.exe --profile "C:\Timer\night.json"
SleepyRust.exe --minimized --profile "C:\Timer\night.json"
```

- `--minimized` – starts SleepyRust minimized in the tray. Running timers keep working.
- `--profile <file>` – uses the given file as configuration instead of `%APPDATA%\SleepyRust\config.json`.

## Configuration

SleepyRust stores its settings in `%APPDATA%\SleepyRust\config.json`. Changes in the window are saved automatically. If this file does not exist yet, an old configuration from `%APPDATA%\SleepTimerUltimate\config.json` is copied once.

## Build

Requirements: Windows and a Rust toolchain with the `x86_64-pc-windows-gnu` target:

```text
rustup target add x86_64-pc-windows-gnu
cargo build --release
```

The repository contains `.cargo/config.toml`. It selects this target, links the C runtime statically (`+crt-static`) and uses `rust-lld`. The release build has no console window. The app icon is embedded from `assets/icon.ico`.

The binary is written to `target/x86_64-pc-windows-gnu/release/SleepyRust.exe`. Run the unit tests with `cargo test`.

Built with Rust, [eframe/egui](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon) and [rfd](https://github.com/PolyMeilex/rfd).

## Author

P4yn3 – <https://github.com/P4yn3>

## License

MIT License. See [LICENSE](LICENSE). Copyright (c) 2026 P4yn3.

---

# Deutsch

[English](#sleepyrust) | **Deutsch**

SleepyRust ist ein kleines, tragbares Windows-Programm, um den PC, Programme und den Bildschirm per Timer zu steuern. Es hat ein kompaktes Fenster (320 px breit), ein Tray-Symbol, eine deutsche und englische Oberfläche und eine Kommandozeile. Version 1.0.0.

## Aktionen

- **Herunterfahren** – zählt herunter und fährt dann den PC herunter. Der Fortschritt erscheint auf dem Taskleisten-Button.
- **Sleep Mode** – nach Timer 1 werden die ausgewählten Programme geschlossen, der Bildschirm wird ausgeschaltet und Timer 2 startet. Nach Timer 2 wird der PC heruntergefahren.
- **Sleep Mode (nur Bildschirm aus)** – ein Timer. Nach Ablauf werden die ausgewählten Programme geschlossen und der Bildschirm ausgeschaltet. Der PC bleibt an.

### Ablauf des Sleep Mode

1. **Timer 1** läuft. Währenddessen wird der Bildschirm nicht ausgeschaltet.
2. Nach Timer 1 werden die aktivierten Programme geschlossen. Programme erhalten zuerst `WM_CLOSE` und werden nach etwa 2 Sekunden beendet, wenn sie noch laufen. Mit „sofort beenden“ wird ein Programm direkt beendet.
3. Der Bildschirm wird ausgeschaltet und **Timer 2** startet.
4. Nach dem Ausschalten wartet SleepyRust auf eine neue Eingabe (Tastatur oder Maus). Nach dem Aufwachen schaltet es den Bildschirm nach der gewählten Zeit erneut aus: 1, 2, 5 oder eine eigene Zahl von Minuten. Das entfällt, wenn das Intervall länger ist als die restliche Timer-2-Zeit. „Bildschirm wieder aus“ ist nur im Sleep Mode aktiv.
5. Nach Timer 2 wird der PC heruntergefahren.

**Timer 1 neu starten:** Während der Sleep Mode läuft, ist die Timer-1-Zeile ein Knopf. Ein Klick auf **Neu starten** (oder auf die Zeile) startet Timer 1 neu mit der vollen Dauer. Nach Ablauf werden die Programme erneut geschlossen und der Bildschirm wieder ausgeschaltet. Timer 2 bleibt unverändert: Läuft Timer 2 schon, behält er seine Endzeit und der PC fährt zu dieser Zeit herunter. Hat Timer 2 noch nicht begonnen, startet er nach Timer 1 wie gewohnt.

Im **Sleep Mode (nur Bildschirm aus)** laufen die Schritte 1 bis 3 ohne Timer 2: Nach dem Schließen der Programme und dem Ausschalten des Bildschirms endet der Vorgang. Der PC bleibt an.

**Abbrechen** stoppt den Timer und alle weiteren Schritte. Der Bildschirmzustand bleibt unverändert. Eine Sicherheitsabfrage kann in den Einstellungen eingeschaltet werden.

## Programme

Die Programmliste wird über den Exe-Dateinamen abgeglichen. Jeder Eintrag hat:

- ein **Kästchen** zum Aktivieren oder Deaktivieren,
- **„sofort beenden“**, um das Programm direkt ohne `WM_CLOSE` zu beenden,
- einen Button **Entfernen**.

Programme können über einen Dateidialog hinzugefügt oder aus den laufenden Programmen gewählt werden. Ein grüner Punkt zeigt, ob ein Programm gerade läuft.

## Tray und Fenster

- Ein Linksklick auf das Tray-Symbol zeigt das Fenster oder holt es nach vorn. Der Tooltip zeigt den aktuellen Status.
- Das Tray-Menü kann das Fenster öffnen, einen laufenden Timer abbrechen und SleepyRust beenden.
- In den Einstellungen wählst du, ob ein Klick auf **X** SleepyRust beendet oder das Fenster in den Tray legt. Bei „In den Tray“ laufen Timer im Hintergrund weiter. Ist das Tray-Symbol ausgeschaltet, beendet X SleepyRust.
- Pro Konfigurationsdatei läuft nur ein SleepyRust. Ein erneuter Start der Exe zeigt das laufende Fenster und beendet den zweiten Prozess sofort. Mit `--minimized` bleibt der zweite Start verborgen.

## Einstellungen

- Sicherheitsabfrage vor dem Start und vor dem Abbruch
- Tray-Symbol anzeigen
- Verhalten von X: Beenden oder in den Tray
- Fensterposition merken

Das Menü enthält: Einstellungen, Profilordner öffnen, Autostart-Ordner öffnen, Beenden; Immer im Vordergrund, Dunkel/Hell; Sprache Deutsch/English; Über, Kommandozeile und Hilfe.

## Kommandozeile

```text
SleepyRust.exe --minimized
SleepyRust.exe --profile "C:\Timer\nacht.json"
SleepyRust.exe --minimized --profile "C:\Timer\nacht.json"
```

- `--minimized` – startet SleepyRust minimiert im Tray. Laufende Timer arbeiten weiter.
- `--profile <datei>` – verwendet die angegebene Datei als Konfiguration statt `%APPDATA%\SleepyRust\config.json`.

## Konfiguration

SleepyRust speichert die Einstellungen in `%APPDATA%\SleepyRust\config.json`. Änderungen im Fenster werden automatisch gespeichert. Wenn diese Datei noch nicht existiert, wird eine alte Konfiguration aus `%APPDATA%\SleepTimerUltimate\config.json` einmal kopiert.

## Bauen

Voraussetzungen: Windows und eine Rust-Toolchain mit dem Ziel `x86_64-pc-windows-gnu`:

```text
rustup target add x86_64-pc-windows-gnu
cargo build --release
```

Das Repository enthält `.cargo/config.toml`. Die Datei wählt dieses Ziel, bindet die C-Laufzeit statisch ein (`+crt-static`) und nutzt `rust-lld`. Der Release-Build hat kein Konsolenfenster. Das Programmsymbol wird aus `assets/icon.ico` eingebettet.

Die Exe liegt danach unter `target/x86_64-pc-windows-gnu/release/SleepyRust.exe`. Die Unit-Tests startest du mit `cargo test`.

Gebaut mit Rust, [eframe/egui](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon) und [rfd](https://github.com/PolyMeilex/rfd).

## Autor

P4yn3 – <https://github.com/P4yn3>

## Lizenz

MIT-Lizenz. Siehe [LICENSE](LICENSE). Copyright (c) 2026 P4yn3.

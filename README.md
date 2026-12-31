# anotherTimer

A timer, stopwatch and focus app for Windows, written in Rust with
[egui](https://github.com/emilk/egui). A Focus session mutes Windows
notifications, then restores them when you pause, finish or quit.

![The Focus tab during a session](docs/focus.png)

- **Automatic breaks**: focus sessions and breaks follow one another, with a long
  break every 4 sessions. Can be turned off in the settings.
- **Notification area**: the close button hides the window and the app keeps running.
  Left-click the icon to bring the window back, or right-click and choose "Quit" to
  exit. Launching the app again also brings the window back. Can be turned off in the
  settings.
- **Laps**: the stopwatch keeps a numbered list of laps, with the time of each one and
  the total.
- **Languages**: English, French, German, Spanish and Italian. The app follows the
  language of Windows until you choose another one in the settings.
- The last durations you chose are remembered.

## Installation

1. Download the `.zip` file of the
   [latest release](https://github.com/yvon242/anotherTimer/releases/latest).
2. Extract it and run `another-timer.exe`. There is nothing else to install.

The executable is not signed, so Windows may show a warning the first time you run
it. Click "More info", then "Run anyway".

Tested on 64-bit Windows 11.

## Building from source

You need [Rust](https://rustup.rs) and the Visual Studio C++ build tools.

| Command | Effect |
| --- | --- |
| `cargo run` | builds and starts the app |
| `cargo test` | runs the tests |
| `cargo test -- --ignored` | tests the real notification switch (changes the setting for a few seconds) |
| `cargo clippy --all-targets` | checks the code |
| `cargo build --release` | creates `target/release/another-timer.exe` |

## Project structure

| File | Role |
| --- | --- |
| `src/main.rs` | entry point: creates the window |
| `src/app.rs` | application state and screens |
| `src/timer.rs` | timing logic, with no UI or system calls |
| `src/pomodoro.rs` | sequence of sessions and breaks, on the same principle |
| `src/dnd/mod.rs` | "do not disturb" rules |
| `src/dnd/windows.rs` | Windows calls that mute notifications |
| `src/widgets.rs`, `src/theme.rs` | custom-drawn buttons, colours, fonts |
| `src/lang.rs` | every text shown to the user, in each language |
| `src/tray.rs` | icon in the notification area |
| `src/instance.rs` | allows a single running instance |
| `src/icon.rs`, `build.rs` | draws the icon and embeds it in the `.exe` |
| `src/settings.rs`, `src/sound.rs` | preferences, end sound |

Preferences are stored in `%APPDATA%\another-timer\settings.json`. To change the
length of the breaks, close the app and edit `short_break_minutes` and
`long_break_minutes` in that file. Set the `ANOTHER_TIMER_DIR` environment variable to
use another folder, for a test run for example.

## Known limitations

- Microsoft provides no public API for "Do not disturb". The app relies on an
  undocumented interface that a Windows update may break; the Focus tab then shows
  an error.
- If the app is killed during a session, notifications stay muted until it is next
  launched, which restores them.

## License

[MIT](LICENSE). The licenses of the libraries used are included with the executable
in the `.zip`.

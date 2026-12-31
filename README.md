# anotherTimer

Minuteur, chronomètre et sessions de concentration pour Windows, en Rust avec
[egui](https://github.com/emilk/egui). Une session « Focus » coupe les
notifications de Windows et les rétablit à la pause, à la fin ou à la fermeture.

![L'onglet Focus pendant une session](docs/focus.png)

- **Pauses automatiques** : focus et pauses s'enchaînent, avec une pause longue
  toutes les 4 sessions. Désactivable dans les réglages.
- **Zone de notification** : la croix masque la fenêtre et l'application continue.
  Clic gauche sur l'icône pour la rouvrir, clic droit puis « Quit » pour quitter.
  Relancer l'application rouvre aussi la fenêtre. Désactivable dans les réglages.
- Les dernières durées choisies sont mémorisées.

## Installation

1. Télécharger le fichier `.zip` de la
   [dernière version](https://github.com/yvon242/anotherTimer/releases/latest).
2. L'extraire, puis lancer `another-timer.exe`. Il n'y a rien d'autre à installer.

L'exécutable n'est pas signé : au premier lancement, Windows peut afficher un
avertissement. Cliquer alors sur « Informations complémentaires », puis
« Exécuter quand même ».

Testé sous Windows 11, 64 bits.

## Compiler soi-même

Il faut [Rust](https://rustup.rs) et les outils de compilation C++ de Visual Studio.

| Commande | Effet |
| --- | --- |
| `cargo run` | compile et lance l'application |
| `cargo test` | lance les tests |
| `cargo test -- --ignored` | teste le vrai basculement des notifications (modifie le réglage quelques secondes) |
| `cargo clippy --all-targets` | analyse le code |
| `cargo build --release` | produit `target/release/another-timer.exe` |

## Organisation

| Fichier | Rôle |
| --- | --- |
| `src/main.rs` | point d'entrée : création de la fenêtre |
| `src/app.rs` | état de l'application et écrans |
| `src/timer.rs` | logique du temps, sans interface ni appel système |
| `src/pomodoro.rs` | enchaînement des sessions et des pauses, même principe |
| `src/dnd/mod.rs` | règles « ne pas déranger » |
| `src/dnd/windows.rs` | appels à Windows pour couper les notifications |
| `src/widgets.rs`, `src/theme.rs` | boutons dessinés à la main, couleurs, polices |
| `src/tray.rs` | icône de la zone de notification |
| `src/instance.rs` | une seule instance à la fois |
| `src/icon.rs`, `build.rs` | dessin de l'icône, et son intégration au `.exe` |
| `src/settings.rs`, `src/sound.rs` | préférences, son de fin |

Les préférences sont dans `%APPDATA%\another-timer\settings.json`. La durée des
pauses (`short_break_minutes`, `long_break_minutes`) se change dans ce fichier,
application fermée. La variable `ANOTHER_TIMER_DIR` permet d'utiliser un autre dossier,
pour un essai par exemple.

## Limites connues

- Microsoft ne fournit pas d'API publique pour « Ne pas déranger ». L'application
  passe par une interface non documentée, qu'une mise à jour de Windows peut
  casser ; l'onglet Focus affiche alors une erreur.
- Si l'application est tuée pendant une session, les notifications restent
  coupées jusqu'à son prochain lancement, qui les rétablit.

## Licence

[MIT](LICENSE). Les licences des bibliothèques utilisées accompagnent
l'exécutable dans le `.zip`.

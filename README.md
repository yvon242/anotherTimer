# rust-timer

Minuteur, chronomètre et sessions de concentration pour Windows, en Rust avec
[egui](https://github.com/emilk/egui). Une session « Focus » coupe les
notifications de Windows et les rétablit à la pause, à la fin ou à la fermeture.

## Commandes

| Commande | Effet |
| --- | --- |
| `cargo run` | compile et lance l'application |
| `cargo test` | lance les tests |
| `cargo test -- --ignored` | teste le vrai basculement des notifications (modifie le réglage quelques secondes) |
| `cargo clippy --all-targets` | analyse le code |
| `cargo build --release` | produit `target/release/rust-timer.exe` |

## Organisation

| Fichier | Rôle |
| --- | --- |
| `src/main.rs` | point d'entrée : fenêtre, instance unique |
| `src/app.rs` | état de l'application et écrans |
| `src/timer.rs` | logique du temps, sans interface ni appel système |
| `src/dnd/mod.rs` | règles « ne pas déranger » |
| `src/dnd/windows.rs` | appels à Windows pour couper les notifications |
| `src/widgets.rs`, `src/theme.rs` | boutons dessinés à la main, couleurs, polices |
| `src/settings.rs`, `src/sound.rs` | préférences, son de fin |

Les préférences sont dans `%APPDATA%\rust-timer`.

## Limites connues

- Microsoft ne fournit pas d'API publique pour « Ne pas déranger ». L'application
  passe par une interface non documentée, qu'une mise à jour de Windows peut
  casser ; l'onglet Focus affiche alors une erreur.
- Si l'application est tuée pendant une session, les notifications restent
  coupées jusqu'à son prochain lancement, qui les rétablit.

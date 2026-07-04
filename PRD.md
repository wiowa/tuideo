# Prompt — tuideo

## Projet

Crée un projet Rust open source appelé **tuideo** : un lecteur vidéo ASCII dans le terminal.

tuideo lit n'importe quel fichier vidéo et le rend en temps réel dans le terminal en utilisant des caractères ASCII, Unicode braille, ou block characters, avec support optionnel des couleurs ANSI et de l'audio. C'est un projet conçu pour être visuellement impressionnant, techniquement intéressant, et viral sur GitHub/Reddit.

C'est un premier projet open source — la qualité du repo, la documentation, et l'expérience "wow" du README comptent énormément.

## Stack technique

- **Rust** (edition 2021, MSRV 1.75+)
- **ffmpeg-next** (bindings Rust pour libav/FFmpeg) — décodage vidéo tous formats
- **image** crate — resize et traitement des frames
- **ratatui** + **crossterm** — rendu terminal
- **rodio** — lecture audio synchronisée
- **clap** — parsing des arguments CLI

## Architecture

```
src/
├── main.rs                # Entry point, parsing args, setup
├── player/
│   ├── mod.rs
│   ├── engine.rs          # Boucle principale : décode, rend, synchronise
│   └── controls.rs        # Pause, seek, volume, quit (inputs clavier)
├── video/
│   ├── mod.rs
│   ├── decoder.rs         # FFmpeg decoder : extrait les frames en RGB
│   └── frame.rs           # Struct Frame (pixels, dimensions, timestamp)
├── render/
│   ├── mod.rs
│   ├── ascii.rs           # Conversion pixels → caractères ASCII
│   ├── braille.rs         # Conversion pixels → Unicode braille (haute résolution)
│   ├── block.rs           # Conversion pixels → block characters (▄▀█)
│   ├── color.rs           # Mapping couleurs → ANSI 256 / truecolor
│   └── canvas.rs          # Buffer de rendu + adaptation taille terminal
├── audio/
│   ├── mod.rs
│   └── player.rs          # Décodage et lecture audio via rodio, sync avec vidéo
└── config.rs              # Struct Config depuis les args CLI
```

## Pipeline de rendu

Le cœur du projet est le pipeline frame-by-frame :

```
Fichier vidéo
  → FFmpeg decode (frame RGB brute)
  → Resize à la taille du terminal (en pixels-par-caractère)
  → Pour chaque "cellule" de caractère :
      → Calculer luminosité moyenne (grayscale)
      → Mapper vers caractère ASCII/braille/block
      → Optionnel : extraire couleur dominante → ANSI color
  → Assembler le buffer texte
  → Rendre via ratatui
  → Synchroniser avec le timestamp de la frame (maintenir le FPS natif)
```

### Mapping ASCII

Utiliser une rampe de luminosité classique, du plus sombre au plus clair :

```
" .:-=+*#%@"
```

Ou en mode détaillé :

```
" .'`^\",:;Il!i><~+_-?][}{1)(|/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$"
```

### Mapping Braille

Chaque caractère braille Unicode (U+2800-U+28FF) encode une matrice 2×4 de points.
Un caractère braille = 2 pixels de large × 4 pixels de haut → résolution 4x supérieure à l'ASCII.
Seuiller chaque pixel (luminosité > threshold → point activé).

### Mapping Block

Utiliser les demi-blocs Unicode (▄ ▀ █ ░ ▒ ▓) pour un rendu à mi-chemin entre ASCII et braille.
Chaque caractère = 2 pixels de haut (haut/bas), avec couleur foreground/background séparée → double la résolution verticale avec support couleur.

## Fonctionnalités MVP (v0.1.0)

### Lecture

- Lire n'importe quel format vidéo supporté par FFmpeg (mp4, mkv, avi, webm, mov...)
- Maintenir le framerate natif de la vidéo (synchronisation temporelle)
- S'adapter dynamiquement à la taille du terminal (resize en live)

### Modes de rendu

- `--mode ascii` — rendu ASCII classique (défaut)
- `--mode braille` — rendu Unicode braille haute résolution
- `--mode block` — rendu demi-blocs Unicode

### Couleurs

- `--color` — activer les couleurs ANSI (truecolor 24-bit si supporté, fallback 256 couleurs)
- Sans flag : rendu monochrome (noir et blanc)

### Audio

- Lecture audio synchronisée avec la vidéo par défaut
- `--no-audio` — désactiver l'audio
- Contrôle du volume avec `+`/`-`

### Contrôles clavier pendant la lecture

- `Espace` — pause/reprise
- `q` / `Esc` — quitter
- `←`/`→` — seek -10s / +10s
- `+`/`-` — volume up/down
- `m` — changer de mode de rendu en live (ascii → braille → block → ascii)
- `c` — toggle couleurs on/off

### CLI

```
tuideo <fichier_video> [options]

Options:
  -m, --mode <MODE>       Mode de rendu : ascii, braille, block [défaut: ascii]
  -c, --color             Activer les couleurs
      --no-audio          Désactiver l'audio
  -w, --width <COLS>      Forcer une largeur (sinon : auto-détection terminal)
      --fps <FPS>         Forcer un framerate (sinon : natif de la vidéo)
      --charset <CHARS>   Rampe de caractères ASCII personnalisée
  -h, --help              Aide
  -V, --version           Version
```

## Synchronisation audio/vidéo

C'est le point technique le plus délicat. L'approche :

1. L'audio est le "master clock" — il tourne en continu via rodio dans un thread séparé
2. Chaque frame vidéo a un PTS (Presentation Time Stamp)
3. La boucle de rendu compare le PTS de la prochaine frame avec le temps audio écoulé :
   - Si la frame est en avance → sleep jusqu'au bon moment
   - Si la frame est en retard → skip (drop frame) pour rattraper
4. En mode `--no-audio`, utiliser `std::time::Instant` comme horloge

## Performance

Objectif : rendu fluide à 24-30 fps dans un terminal de 200×50 caractères.

Stratégies :

- Décoder les frames dans un thread séparé avec un buffer (channel mpsc, ~5 frames d'avance)
- Le rendu ne redessine que si la frame a changé
- Éviter les allocations dans la boucle chaude (réutiliser les buffers)
- Utiliser `crossterm` en mode raw avec alternate screen pour un rendu propre

## Qualité open source

### README.md

- **Hero GIF** en haut — un GIF animé montrant tuideo en action (placeholder au début, à enregistrer avec `vhs` ou `asciinema` + `agg`)
- Tagline accrocheuse : "Watch videos in your terminal. Yes, really." (le nom tuideo = TUI + video)
- Badges : CI, crates.io, license, downloads
- Section installation : `cargo install tuideo`, `brew install <user>/tuideo/tuideo`, et binaires pré-compilés
- Section usage avec exemples visuels
- Section "Rendering Modes" avec comparaison ASCII vs braille vs block
- Section contributing
- License MIT

### Repo setup

- `.github/workflows/ci.yml` — CI GitHub Actions : `cargo check`, `cargo test`, `cargo clippy`, `cargo fmt --check`
- `.github/workflows/release.yml` — Build et release automatique de binaires macOS (Intel + Apple Silicon) + Linux (x86_64) sur tag. Utiliser `cross` pour le cross-compile si besoin. Le workflow doit aussi trigger la mise à jour automatique de la formula Homebrew (voir section Homebrew tap).
- `CHANGELOG.md` — format Keep a Changelog

### Homebrew tap

Créer un repo séparé `homebrew-tuideo` contenant une formula Ruby pour l'installation via Homebrew.

Structure du repo `homebrew-tuideo` :

```
homebrew-tuideo/
├── Formula/
│   └── tuideo.rb
└── README.md
```

Formula `tuideo.rb` :

```ruby
class Rideo < Formula
  desc "Watch videos as ASCII art in your terminal"
  homepage "https://github.com/<user>/tuideo"
  version "<VERSION>"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/<user>/tuideo/releases/download/v#{version}/tuideo-aarch64-apple-darwin.tar.gz"
      sha256 "<SHA256>"
    else
      url "https://github.com/<user>/tuideo/releases/download/v#{version}/tuideo-x86_64-apple-darwin.tar.gz"
      sha256 "<SHA256>"
    end
  end

  on_linux do
    url "https://github.com/<user>/tuideo/releases/download/v#{version}/tuideo-x86_64-unknown-linux-gnu.tar.gz"
    sha256 "<SHA256>"
  end

  depends_on "ffmpeg"

  def install
    bin.install "tuideo"
  end

  test do
    assert_match "tuideo", shell_output("#{bin}/tuideo --version")
  end
end
```

Le `release.yml` dans le repo principal doit, après avoir buildé et uploadé les binaires :

1. Calculer les SHA256 de chaque tarball
2. Ouvrir une PR automatique (ou push direct) sur le repo `homebrew-tuideo` pour mettre à jour la version et les SHA256 dans la formula

Utiliser une GitHub Action comme `mislav/bump-homebrew-formula-action` ou un script bash custom pour automatiser cette mise à jour.

Installation utilisateur :

```bash
brew tap <user>/tuideo
brew install tuideo
```

- `CONTRIBUTING.md` — guide de contribution avec instructions pour installer les dépendances FFmpeg
- `.gitignore` adapté Rust
- `LICENSE` — MIT
- `Cargo.toml` avec metadata complètes (description, repository, license, keywords: ["video", "ascii", "terminal", "tui", "braille"], categories: ["command-line-utilities", "multimedia::video"])

### Code quality

- `clippy` clean
- `rustfmt` partout
- Gestion d'erreurs propre avec `color-eyre` ou `anyhow`, pas de `.unwrap()` dans le code de production
- Pas de `unsafe` (sauf si les bindings FFmpeg l'imposent, dans ce cas isolé et commenté)
- Doc comments (`///`) sur les structs, traits et fonctions publiques
- Tests unitaires pour les modules `render/` (conversion pixel → caractère)
- Un exemple de commande dans `examples/` ou dans le README

## Dépendances système

tuideo nécessite FFmpeg installé sur le système :

```
# macOS
brew install ffmpeg

# Ubuntu/Debian
apt install libavcodec-dev libavformat-dev libavutil-dev libswscale-dev libavdevice-dev

# Arch
pacman -S ffmpeg
```

Documenter clairement dans le README et le CONTRIBUTING.md.

## Ce qu'il ne faut PAS faire

- Pas de streaming réseau (URL YouTube etc.) dans le MVP — fichiers locaux uniquement
- Pas de sous-titres
- Pas de playlists
- Pas de GUI ou de config file
- Pas de conversion/export (c'est un lecteur, pas un convertisseur)
- Pas d'intégration avec des services externes
- Ne pas essayer de supporter Windows dans le MVP (macOS + Linux seulement)

## Stretch goals post-MVP (ne pas implémenter maintenant, juste documenter dans les issues GitHub)

- Support des URLs (YouTube via yt-dlp pipe)
- Mode `--loop` pour boucler la vidéo
- Mode `--pipe` pour lire depuis stdin (`curl ... | tuideo -`)
- Export en GIF ASCII
- Thèmes de caractères prédéfinis
- Support webcam (`tuideo --camera`)
- Mode diaporama pour les images (pas que vidéo)
- Soumission à **homebrew-core** pour `brew install tuideo` sans tap (nécessite notoriété suffisante)

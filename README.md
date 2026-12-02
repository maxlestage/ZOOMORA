<div align="center">

![ZOOMORA](public/assets/og-image.png)

# 🏃 ZOOMORA

**Run fast. Explore more. Be ZOOMORA.**

Le site de présentation de ZOOMORA, le jeu de course infini aux héros adorables.
Écrit **uniquement en Rust** avec [Paquets](https://github.com/maxlestage/Paquets).

**Français** · [English](#english) · [Español](#español)

[![Deploy to Heroku](https://www.herokucdn.com/deploy/button.svg)](https://heroku.com/deploy?template=https://github.com/maxlestage/ZOOMORA)

</div>

---

## Ce que contient le site

- **10 pages × 3 langues** (français, anglais, espagnol) : accueil, héros, mondes, gameplay,
  originalités, version 1, FAQ, presse, confidentialité, mentions légales, et une page 404.
- **Mobile first** : tout est pensé pour un téléphone, puis élargi. Aucun défilement horizontal,
  vérifié de 320 px à 1280 px sur toutes les pages.
- **2D et animations partout** : les 8 héros dessinés en SVG par le code Rust, avec 6
  animations chacun (repos, course, saut, glissade, chute, victoire), des mondes animés
  (neige, bulles, lucioles, néons, météores, chauves-souris…), un titre qui rebondit, des
  apparitions au défilement, des compteurs, de la parallaxe, des cartes qui s'inclinent,
  des étincelles à chaque toucher, une poursuite de boss, un footer qui court…
- **De la vraie 3D** avec le moteur `paquets::scene` (WebGL 2), écrite en Rust : un diorama
  où un héros joue tout seul en tête de page, un explorateur des 8 mondes en 3D (ville,
  bonbons, forêt, neige, plage, galaxie, Halloween, sous-marin), et un podium où l'on fait
  tourner son héros du doigt. Repli automatique en 2D si le navigateur n'a pas WebGL 2.
- **Une démo jouable** : un mini ZOOMORA en 2D sur un canvas, logique et rendu en Rust
  compilés en WebAssembly. Glisser sur l'écran, flèches du clavier ou boutons tactiles.
- **PWA** : installable sur l'écran d'accueil, fonctionne hors ligne (manifeste par langue,
  service worker, icônes).
- **Footer complet** : liens du jeu, de l'univers, ressources, légal, héros, langues,
  badges, boutons des stores, installation de l'app, retour en haut.
- La partie iOS du jeu est en **Swift** ; ce dépôt ne contient que le site.

## Comment c'est fait

| | |
|---|---|
| `src/content.rs` | Tous les textes, en trois langues |
| `src/art.rs` | Les héros et le logo, dessinés en SVG |
| `src/game.rs` | La logique de la démo jouable (testée) |
| `src/client/world3d.rs` | La 3D : héros en volume, mondes, caméra |
| `src/client/stage.rs` | Le diorama, l'explorateur (pilote automatique) et le podium |
| `src/islands.rs` | Les îlots interactifs : la démo, le vestiaire des héros, l'installation |
| `src/client/` | Le code du navigateur (WebAssembly) : animations, démo sur canvas, PWA |
| `src/server/` | Le serveur Paquets, les pages et l'export statique |
| `public/zoomora.css` | Le style et les animations |

Les pages sont rendues par le serveur (SEO, Open Graph, `hreflang`, sitemap) ; seules les
parties interactives sont envoyées en WebAssembly.

## Déployer depuis un téléphone

Tout se fait depuis le navigateur du téléphone, sans ordinateur.

### GitHub Pages

1. GitHub → ce dépôt → **Settings → Pages** → *Source* : **GitHub Actions**.
2. Chaque push sur `master` lance [`pages.yml`](.github/workflows/pages.yml), qui compile le
   site et le publie sur `https://maxlestage.github.io/ZOOMORA/`.
3. Pour relancer à la main : **Actions → GitHub Pages → Run workflow**.

### Heroku (buildpack `emk/rust`)

- **En un appui** : le bouton *Deploy to Heroku* ci-dessus. Heroku lit [`app.json`](app.json),
  installe Rust avec le [buildpack emk/rust](https://elements.heroku.com/buildpacks/emk/heroku-buildpack-rust)
  sur la pile `heroku-26` ([`RustConfig`](RustConfig)), puis [`heroku-build.sh`](heroku-build.sh)
  compile le serveur et le WebAssembly, et le [`Procfile`](Procfile) démarre le site.
- **À chaque fusion sur `master`** : dans GitHub, *Settings → Secrets and variables →
  Actions*, ajoutez le secret `HEROKU_API_KEY` (Heroku → *Account settings* → *API Key*) et la
  variable `HEROKU_APP_NAME` (ex. `zoomora`). [`heroku.yml`](.github/workflows/heroku.yml)
  déploie alors automatiquement, par l'API Heroku.

### Fusion automatique sur `master`

[`ci.yml`](.github/workflows/ci.yml) vérifie chaque push (format, clippy serveur et
navigateur, tests, WebAssembly, export statique). Quand tout est vert, la branche est
**fusionnée automatiquement dans `master`**, puis GitHub Pages et Heroku sont déployés.
Les branches `wip/...` ne sont pas fusionnées.

## Lancer en local

```sh
rustup target add wasm32-unknown-unknown
./heroku-build.sh          # le serveur et le bundle WebAssembly (pkg/)
./target/release/zoomora     # http://localhost:3000
cargo test                 # les tests
cargo run -- export dist   # le site statique dans dist/
```

---

## English

The presentation website of ZOOMORA, the endless runner with adorable heroes, written
**only in Rust** with Paquets: server-rendered pages in French, English and Spanish, a
playable 2D demo compiled to WebAssembly, eight hand-drawn animated heroes, animated
worlds, a PWA that works offline, and a complete footer. Mobile first, with no horizontal
scrolling. The iOS game itself is written in Swift.

- **GitHub Pages**: Settings → Pages → Source: GitHub Actions; every push to `master` publishes.
- **Heroku**: the *Deploy to Heroku* button (emk/rust buildpack, heroku-26), or the
  `HEROKU_API_KEY` secret and `HEROKU_APP_NAME` variable for automatic deployments.
- **Auto-merge**: every green branch is merged into `master` by `ci.yml`.

## Español

El sitio de presentación de ZOOMORA, el juego de carreras infinitas con héroes adorables,
escrito **solo en Rust** con Paquets: páginas renderizadas en el servidor en francés,
inglés y español, una demo jugable en 2D compilada a WebAssembly, ocho héroes animados
dibujados en código, mundos animados, una PWA que funciona sin conexión y un pie de página
completo. Pensado para móvil, sin desplazamiento horizontal. El juego iOS está escrito en
Swift.

- **GitHub Pages**: Settings → Pages → Source: GitHub Actions; cada push a `master` publica.
- **Heroku**: el botón *Deploy to Heroku* (buildpack emk/rust, heroku-26), o el secreto
  `HEROKU_API_KEY` y la variable `HEROKU_APP_NAME` para desplegar automáticamente.
- **Fusión automática**: cada rama en verde se fusiona en `master` mediante `ci.yml`.

---

© ZOOMORA. Tous droits réservés.

# JellyH pour Ubuntu

Client Jellyfin indépendant en **Rust** (fenêtre GTK + WebKitGTK) pour **Ubuntu 24.04 et ultérieurs (x86_64)** et **RISC-V 64 bits (Banana Pi BPI-F3 / Armbian Noble & Trixie)**, aligné sur JellyH TV 0.5.0 : interface modernisée et fluide 60 fps, **autorisation Connexion rapide**, accueil à bandeau compact, fond anthracite en option, médiathèques et fiches, **distribution** sur les fiches (photo, nom, rôle), navigation **série → saisons → épisodes → fiche d'épisode**, badge **lu / non lu interactif** qui lit et met à jour la valeur réelle du serveur, et **tirer pour actualiser**. Le lecteur est celui de Jellyfin Web. Aucun serveur ni identifiant n'est préconfiguré. Pas de Chromecast.

## Aperçu de l’interface

![Accueil JellyH Linux](docs/screenshots/accueil.jpg)

| Fiche film & distribution cliquable | Fiche acteur & filmographie |
| :---: | :---: |
| ![Fiche film JellyH Linux](docs/screenshots/fiche-film.jpg) | ![Fiche acteur JellyH Linux](docs/screenshots/fiche-acteur.jpg) |

| Médiathèque paginée & filtres de tri | Autorisation Connexion rapide (Quick Connect) |
| :---: | :---: |
| ![Médiathèque JellyH Linux](docs/screenshots/mediatheque.jpg) | ![Connexion rapide JellyH Linux](docs/screenshots/connexion-rapide.jpg) |

## Nouveauté 0.2.5 — fiches acteurs cliquables avec filmographie (Ubuntu & RISC-V)

- Cliquer ou valider une vignette d’acteur dans la « Distribution » d’un film ou d’un épisode ouvre sa fiche complète : portrait, dates et lieu de naissance, biographie extensible, et grilles **Films** et **Séries** (`amd64` et `riscv64`, bundle TV **0.5.6**).

## Nouveauté 0.2.4 — correction des épisodes orphelins (Ubuntu & RISC-V)

- Plus d’épisodes de séries aléatoires ni de file de lecture polluée pour les fichiers vidéo isolés dans un dossier temporaire (`amd64` et `riscv64`, bundle TV **0.5.4**).

## Nouveauté 0.2.3 — correction effective des tuiles séries en doublon (Ubuntu & RISC-V)

- Intègre le bundle web régénéré (**0.5.3**) corrigeant définitivement les tuiles séries en doublon et la navigation sur l’accueil (`amd64` et `riscv64`).

## Nouveauté 0.2.2 — correction des tuiles séries en doublon (Ubuntu & RISC-V)

- **Plus de tuiles série en double ni de blocage de navigation** dans « Ajouts récents » et les médiathèques (paquets `amd64` et `riscv64`, bundle TV **0.5.2**).

## Nouveauté 0.2.1 — résumé complet sur les fiches film et épisode (Ubuntu & RISC-V)

- **Résumé complet sur les fiches Film et Épisode** : aperçu élargi jusqu’à 5 lignes et, dès qu’un résumé est tronqué, bouton **« Résumé complet »** (ou clic direct sur le texte) ouvrant une fenêtre de lecture défilable (molette ou flèches Haut/Bas, fermeture via `Échap`).
- **Accueil et médiathèques inchangés**. Paquets `amd64` et `riscv64` construits avec le bundle JellyH TV **0.5.1** ; smoke test WebKitGTK validé.

## Nouveauté 0.2.0 — interface modernisée, navigation fluide et Connexion rapide (Ubuntu & RISC-V)

- **Navigation fluide 60 fps (*smooth*)** : défilement animé `cubic ease-out` interruptible sur l’accueil (rangées horizontales et étagère verticale), les médiathèques, les fiches (épisodes et distribution), la recherche et le rail latéral.
- **Interface modernisée (identité JellyH préservée)** : zoom subtil et halo cyan lumineux au survol/focus, surbrillance de la rangée active, crossfade cinématique des décors avec pré-décodage asynchrone (`img.decode()`), dégradés Hero adoucis, note (`★`) et durée ajoutées au bandeau Hero, barres de progression et badges « Vu » affinés, badge de version **`v0.2.0`** pilule sous le logo.
- **Autorisation Connexion rapide (Quick Connect)** : bouton « **Connexion rapide** » en bas du rail latéral pour saisir le code à 6 chiffres affiché sur un autre appareil (TV Samsung, téléphone, navigateur…) et l’autoriser en un clic (`POST /QuickConnect/Authorize`), avec sélecteur de compte pour les administrateurs et avertissement si désactivé côté serveur (`GET /QuickConnect/Enabled`).
- **Intégration GTK sombre** : thème sombre GTK préféré pour la barre de titre, fond WebKitGTK `#0b1118` sans flash blanc au démarrage, pilule « Tirer pour actualiser » en verre dépoli.
- **Paquets `amd64` (Ubuntu) et `riscv64` (Banana Pi BPI-F3 / Armbian)** construits depuis le même bundle **JellyH TV 0.5.0** ; smoke test WebKitGTK (xvfb) validé sur `amd64`.

## Nouveauté 0.1.16 — infos média et suppression selon les droits

- **Bouton « Infos média »** sur les fiches film/épisode : conteneur, taille, débit, pistes vidéo/audio/sous-titres, chemin du fichier (si le serveur l'expose).
- **Bouton « Supprimer »** affiché seulement si le compte y est autorisé côté serveur ; avec le droit approprié, option d'effacer aussi le fichier sur le disque.
- Bundle JellyH TV **0.4.22**. Smoke test (WebKitGTK, xvfb) repassé pendant la construction.

## Nouveauté 0.1.15 — un clic ouvre la fiche, jamais la lecture

- Cliquer une affiche sur l'accueil (y compris « Reprendre la lecture ») ouvre **la fiche** du film ou de l'épisode au lieu de lancer la vidéo ; lecture via les boutons « Lire » / « Reprendre ». Bundle JellyH TV **0.4.21**. Smoke test (WebKitGTK, xvfb) repassé pendant la construction.

## Nouveauté 0.1.14 — recherche au clavier physique

- La page **Rechercher** accepte le **clavier réel** : frappe directe (lettres, chiffres, ponctuation, espace, retour arrière), résultats lancés après une courte pause. Le clavier virtuel reste utilisable à la souris.
- Bundle JellyH TV **0.4.19**. Smoke test (WebKitGTK, xvfb) repassé pendant la construction.

## Nouveauté 0.1.13 — titres supprimés : plus d'écran vide

- **Clic sur un titre disparu** (effacé du serveur mais encore proposé par l'accueil) : au lieu d'une page blanche en apparence figée, la fiche affiche « **Titre indisponible** » avec un bouton Retour actif.
- Fiche robuste : saisons, épisodes et distribution ne peuvent plus faire échouer toute la page si le serveur les refuse.
- Bundle JellyH TV **0.4.18**. Smoke test (WebKitGTK, xvfb) repassé pendant la construction.

## Nouveauté 0.1.12 — médiathèques paginées et lecture des séries corrigée

- **Les médiathèques chargent les titres par pages de 48** au lieu de tout charger d'un coup : ouverture plus rapide, mémoire maîtrisée, et accès à l'intégralité du catalogue via les boutons « Page précédente / suivante » (plus de plafond à 1 000 titres).
- **Une erreur réseau** affiche un message et un bouton **Réessayer** au lieu d'une médiathèque vide ; un catalogue qui rétrécit se recale sur la dernière page valide.
- **Bouton « Lecture » d'une fiche série** : la recherche du prochain épisode non vu utilisait un paramètre que le serveur ignore silencieusement — un contenu d'une autre médiathèque pouvait démarrer. Utilise désormais l'endpoint officiel `/Shows/NextUp`, avec repli sur le premier épisode.
- **Retour de fiche** : l'affiche ouverte retrouve exactement le focus, même si une page arrivait en retard.
- Bundle JellyH TV **0.4.17**.

## Nouveauté 0.1.11 — loupe souris et sortie de recherche

- **Loupe à la souris / au pavé tactile** : le geste est désormais reconnu en `pointerup` / `touchend` (plus seulement `click`), avec anti-rebond — la loupe en haut à droite fonctionne enfin proprement à la souris.
- **Sortie de la recherche débloquée** : quitter la recherche (touche Retour, `Échap`, flèche gauche) ne gèle plus la navigation — la route React émet l'événement `viewshow` attendu et le retour utilise l'historique brut. La flèche gauche depuis la première colonne du clavier virtuel ramène au rail.
- Bundle JellyH TV **0.4.15**.

## Nouveauté 0.1.10 — loupe de recherche

- Une petite **loupe** ronde apparaît en haut à droite de l'accueil, des médiathèques, des fiches et de la recherche : un clic ouvre directement la recherche.
- La recherche propose des filtres **Tout / Films / Séries / Épisodes**, et retient le choix (localStorage, il survit au rechargement de la vue).
- À la souris ou au pavé : cliquer la loupe ouvre la recherche ; le parcours aux flèches reste identique à celui de la TV.

## Nouveauté 0.1.9 — numéro de version

- Le numéro de version s'affiche en petit sous le logo, dans le rail de gauche (accueil, médiathèques, fiches, recherche). Bundle JellyH TV 0.4.12.

## Nouveauté 0.1.8 — vraies affiches (captures d'épisodes exclues)

- Cause trouvée dans les données du serveur : l'image « Primary » d'un épisode est une capture de scène (paysage). Les cartes d'accueil affichent désormais l'affiche de la saison, sinon de la série — plus jamais une capture déguisée. Bundle JellyH TV 0.4.11.

## Nouveauté 0.1.7 — affiche de la série en secours

- Épisodes en accueil : affiche de la saison, sinon affiche de la série (cas « Dexter : Resurrection »), jamais de fond d'écran. Chaîne d'images identique au client officiel. Bundle JellyH TV 0.4.10.

## Nouveauté 0.1.6 — affiches réelles uniquement

- L'accueil n'affiche plus que de vraies affiches verticales (affiche propre ou affiche de la série pour un épisode). Les fonds d'écran ne sont jamais déguisés en affiches ; un contenu sans affiche obtient un placeholder soigné (dégradé + initiales). Bundle JellyH TV 0.4.9.

## Nouveauté 0.1.5 — accueil tout en affiches

- Fini le mélange affiches / fonds d'écran sur l'accueil : toutes les vignettes sont des affiches verticales, les épisodes (« À suivre », « Reprendre ») affichent l'affiche de leur série. Bundle JellyH TV 0.4.8.

## Nouveauté 0.1.4 — tri séries par date d'ajout du dernier épisode

- Nouvelle option « Date d'ajout du dernier épisode » pour les séries : c'est elle qui remonte une série quand un épisode vient d'arriver (la date du dossier Série ne bouge pas). L'ancien « Date d'ajout » devient « Date d'ajout de la série ». Bundle JellyH TV 0.4.7.

## Nouveauté 0.1.3 — tris par type de médiathèque

- Films : nouvelle option « Date de sortie ». Séries : nouvelle option « Sortie du dernier épisode » (date du dernier épisode diffusé), comme le client web officiel. Bundle JellyH TV 0.4.6.

## Nouveauté 0.1.2 — tri mémorisé

- Le tri choisi dans une médiathèque (ex. « Date d'ajout ») survit désormais au rechargement provoqué par le scan « tirer pour actualiser » : il était auparavant remis à « Titre ▲ » à chaque scan. Bundle JellyH TV 0.4.5.

## Nouveauté 0.1.1 — flèche de retour

- Une petite flèche « ← » discrète apparaît sur les **fiches**, dans les **médiathèques** et en tête de l'**écran de recherche** : elle ramène à la page précédente (historique) ou à l'accueil si l'on est arrivé par un lien direct.
- Bundle synchronisé sur JellyH TV 0.4.4 (mêmes écrans que macOS 0.2.4).

## Installation

```bash
sudo apt install ./jellyh_0.1.9-1_amd64.deb
```

Puis lancez **JellyH** depuis le menu des applications, ajoutez l'adresse de votre serveur Jellyfin dans l'application.

Les machines **RISC-V 64 bits** (Banana Pi BPI-F3, Armbian Noble/Trixie) utilisent le paquet `jellyh_<version>-1_riscv64.deb`, interface identique. Attention : pas de décodage vidéo matériel sur ces cartes — le H.264 1080p est décodé par le CPU, et le 4K/HEVC passe par un transcodage côté serveur Jellyfin.

Le fichier `SHA256SUMS.txt` permet de vérifier l'intégrité du paquet :

```bash
sha256sum -c SHA256SUMS.txt
```

### Codecs

Pour une lecture fluide du H.264/AAC (la plupart des films), installez les plugins GStreamer recommandés :

```bash
sudo apt install gstreamer1.0-libav gstreamer1.0-plugins-ugly gstreamer1.0-plugins-bad
```

Sans eux, Jellyfin transcode à la volée dans un format accepté par WebKitGTK (plus coûteux côté serveur).

## Raccourcis clavier

| Touche | Action |
| --- | --- |
| `Ctrl` + `R` ou `F5` | Recharger la page |
| `F11` | Plein écran |
| `Ctrl` + `+` / `−` / `0` | Zoom avant / arrière / remise à 100 % |
| `Ctrl` + `Q` ou `W` | Fermer |

## Reproduction du build

1. Télécharger le WGT non signé de [JellyH TV 0.4.3](https://github.com/gringo1er-rgb/jellyh-tv/releases/tag/v0.4.3) et vérifier `SHA256SUMS.txt`.
2. `python3 prepare_web.py /chemin/JellyH-TV-0.4.3-unsigned.wgt` génère `assets/` (bundle desktop, sans le shell Samsung ni son API native).
3. `./build.sh` construit dans un conteneur **Ubuntu 24.04** (compatibilité LTS), exécute le smoke test headless puis produit `out/jellyh_<version>-1_amd64.deb`.
4. Le smoke test (`tests/run_smoke.sh`) démarre un faux serveur Jellyfin (`tests/fixture.cjs`), lance l'app sous Xvfb et rejoue le parcours complet : connexion LAN, accueil compact, fond désactivable, tirer-pour-actualiser (accueil, fiche, médiathèque, série/saison/épisode, refus serveur), distribution, badge lu/non lu POST/DELETE. Il ne valide ni la lecture réelle d'un film ni le décodage matériel.
5. Build croisé **riscv64** : sysroot Ubuntu 24.04 riscv64 (debootstrap + extraction manuelle des `.deb`), toolchain `gcc-riscv64-linux-gnu`, cible `riscv64gc-unknown-linux-gnu`, puis `ARCH=riscv64 bash packaging/build_deb.sh`. Produit `out/jellyh_<version>-1_riscv64.deb` (glibc ≥ 2.34).

## Licences des composants

Le code d'adaptation Linux est sous GPL-2.0. Les textes d'origine de [Jellyfin Web](LICENSE-jellyfin-web) et de la [base JellyH TV / jellyfin-tizen](LICENSE-jellyfin-tizen) sont conservés ici et dans le paquet. Le bundle web embarqué provient de JellyH TV 0.4.3 (Jellyfin Web 12.4), adapté au desktop par `prepare_web.py`.

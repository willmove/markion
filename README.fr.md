<p align="center"><img src="assets/markion-logo.svg" width="80" height="80" alt="Markion"></p>
<h1 align="center">Markion</h1>
<p align="center"><strong>Écrivez naturellement. Restez maître de votre Markdown.</strong><br>Un éditeur Markdown natif et rapide conçu avec Rust + GPUI — sans Electron ni WebView intégrée, des notes quotidiennes jusqu’à la publication.</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <strong>Français</strong> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a></p>

<p align="center">
  <a href="https://github.com/willmove/markion/releases/latest"><img src="https://img.shields.io/github/v/release/willmove/markion?color=168a86" alt="Release"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-536878" alt="Windows, macOS, Linux">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/willmove/markion?color=168a86" alt="MIT"></a>
</p>

<p align="center"><a href="#install"><strong>Télécharger</strong></a> · <a href="#highlights">Points forts</a> · <a href="#performance">Performances</a> · <a href="#recent-updates">Mises à jour récentes</a> · <a href="docs/user-guide.md">Guide</a></p>

![Markion sous Windows : Markdown rendu, tâches et tableau entre les fichiers et le plan indépendant à droite](docs/images/markion-workspace-windows.png)

<p align="center"><sub>Capture réelle sous Windows, version de développement v0.6.0 · <a href="docs/images/README.md">Captures et espace de démonstration</a></sub></p>

<a id="highlights"></a>

## Pourquoi Markion

| ⚡ Vitesse native Rust + GPUI | ✍️ Vraie édition visuelle, 4 modes fluides | 📁 Local d’abord, Markdown pur toujours |
| --- | --- | --- |
| Application native accélérée par GPU, sans Electron ni WebView. Les mises à jour incrémentales locales maintiennent l’édition à **0,64 ms P50** sur 100 KiB et restent réactives jusqu’à **1 MiB**. | Modifiez directement dans le Markdown rendu — tableaux, blocs de code, formules LaTeX, diagrammes Mermaid, tâches, commandes `/` et menus de bloc — ou basculez vers Source, Aperçu partagé ou Lecture sans perdre curseur ni historique d’annulation. | De simples fichiers `.md` locaux, sans compte ni enfermement. Un **Plan** indépendant et redimensionnable à droite à côté de l’**Arborescence**, le support texte brut, fichiers de configuration, JSON/YAML/TOML et code source, et une galerie intégrée **Exemples et modèles**. |

| 📄 Import Word, HTML, ODT, EPUB et export multi-format intégré | 🎨 Pensé pour la concentration et le confort | 🔒 Extensions facultatives respectueuses de la vie privée |
| --- | --- | --- |
| Importez vos `.docx` localement en préservant structure, listes, tableaux, mise en forme et équations Word converties en LaTeX, et ouvrez les documents `.html`, `.odt` et `.epub` comme brouillons Markdown ; exportez en **PDF, Word (DOCX), HTML, LaTeX et PNG/JPEG** sans convertisseur externe, ou ouvrez l’espace local **MarkNice** pour WeChat. | Thèmes intégrés et personnalisés, polices par surface et espacements dans **Préférences → Apparence**, modes Concentration et Machine à écrire, raccourcis personnalisés et **8 langues d’interface**. | **Sauvegarde et synchronisation Git** intégrées avec historique et résolution de conflits, plus un **AI Agent** facultatif avec votre propre clé API ou des modèles locaux (**désactivé par défaut**). |

<a id="install"></a>

## Téléchargez et commencez à écrire

| Plateforme | Téléchargements v0.8.3 |
| --- | --- |
| **Windows x64** | [Installateur](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-setup.exe) · [ZIP portable](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-portable.zip) |
| **macOS 11+** | [Apple Silicon](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_aarch64.dmg) · [Intel](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_x64.dmg) |
| **Linux x86_64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_amd64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.rpm) · [pacman (Arch/Omarchy)](https://github.com/willmove/markion/releases/download/v0.8.3/markion-0.8.3-1-x86_64.pkg.tar.zst) |
| **Linux ARM64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_arm64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.rpm) |

Si `uname -m` affiche `aarch64`, choisissez un paquet Linux ARM64.

[Toutes les versions et vérifications](https://github.com/willmove/markion/releases)

- **Windows :** lancez l’installateur ou décompressez le ZIP. Pas encore de signature Authenticode ; SmartScreen peut demander **Informations complémentaires → Exécuter quand même**.
- **macOS :** ouvrez le DMG Apple Silicon ou Intel adapté à votre Mac, glissez Markion dans Applications puis double-cliquez dessus. Les deux DMG sont signés avec Developer ID et notarisés par Apple. [Premier lancement](docs/user-guide.md#install).
- **Linux :** rendez l’AppImage exécutable (`chmod +x markion*.AppImage`) puis lancez-la, ou installez le DEB/RPM/pacman. Sous Arch Linux et Omarchy, exécutez `sudo pacman -U markion-0.8.3-1-x86_64.pkg.tar.zst`. Sans FUSE, utilisez `--appimage-extract-and-run`.

Ouvrez un fichier ou dossier Markdown, ou parcourez **Aide → Exemples et modèles** directement dans l’application. Avant de modifier le dossier d’exemples sur disque, **copiez tout le dossier examples, images comprises**. [Premiers pas et modèles](assets/examples/README.md).

## Un document, quatre façons de travailler

| Mode | Usage |
| --- | --- |
| **Édition visuelle** · par défaut | Écrivez dans le Markdown rendu et modifiez directement texte, tableaux, blocs de code, formules et diagrammes. |
| **Source** | Contrôle complet et précis de toute la syntaxe Markdown. |
| **Aperçu partagé** | Source et aperçu côte à côte, avec défilement synchronisé facultatif. |
| **Lecture** | Un affichage épuré et sans distraction, sans édition. |

Changez de mode en conservant curseur, sélection et historique d’annulation. [Raccourcis](docs/keyboard-shortcuts.md).

Dans l’éditeur visuel, les marqueurs de titre, de liste, de citation et de mise en forme restent masqués pendant la sélection et la copie. Pour les voir au niveau du curseur, activez **Afficher les marqueurs de syntaxe pendant la saisie** dans les préférences. Survolez les icônes du [menu de bloc](docs/verification/visual-writing/images/grip.png) pour voir le nom des actions.

<p align="center"><img src="docs/images/markion-block-menu-windows.png" width="760" alt="Menu de bloc réel dans Markion : titres, listes, actions de bloc et mise en forme en ligne"></p>
<p align="center"><sub>Menu de bloc en édition visuelle · capture réelle sous Windows, v0.6.0</sub></p>

| Du brouillon au document final | Fonctions incluses |
| --- | --- |
| **Rédaction technique et académique** | Tableaux GFM avec égalisation de colonnes et collage matriciel, coloration du code avec repli et formatage facultatifs, formules LaTeX, diagrammes Mermaid, notes de bas de page, encadrés et plan navigable. |
| **Reprendre un travail existant** | Import DOCX local (structure, styles et formules préservés), import HTML/ODT/EPUB en brouillons Markdown, et collage enrichi depuis Word, Google Docs ou le Web. [Import Word](docs/word-import.md) |
| **Exporter et publier** | Markdown, HTML avec/sans styles, LaTeX, DOCX, PDF, PNG/JPEG et espace MarkNice local pour WeChat. [Publication](docs/marknice-workspace.md) |
| **Images et ressources** | Collage, glisser-déposer, organisation/copie/téléchargement local ou envoi via PicGo et commandes personnalisées. [Images](docs/image-handling.md) |
| **À votre goût** | Thèmes, polices par surface, espacements et options de blocs de code dans **Préférences → Apparence** ; modes concentration/machine à écrire et raccourcis personnalisés. |
| **Connexions facultatives** | Sauvegarde et synchronisation Git avec historique des fichiers ; AI Agent avec votre clé ou des modèles locaux (**désactivé par défaut**). [Synchronisation](docs/git-sync.md) · [IA](docs/ai-agent-guide.md) |

<a id="performance"></a>

## Des performances vérifiables

**Mesures historiques sous Windows, compilation release · 2026-11-11.** Intel Core Ultra 5 225U, ~31 GiB de RAM ; 100 modifications locales par taille. Comparaison du **traitement du modèle**, hors disposition/paint de l’interface et présentation GPU.

| Markdown mixte | Construction initiale | Édition P50 | Édition P95 |
| --- | ---: | ---: | ---: |
| 100 KiB | 10.77 ms | **0.64 ms** | 1.21 ms |
| 300 KiB | 28.67 ms | **2.55 ms** | 3.69 ms |
| 600 KiB | 55.03 ms | **5.81 ms** | 6.86 ms |
| 1 MiB | 96.84 ms | **10.33 ms** | 11.24 ms |

Lors d’un essai distinct de **1080 événements clavier système** sur 1 MiB, le délai rappel d’entrée de l’application → paint du curseur était de **26.63 ms P50 / 33.14 ms P95**. Le transport matériel/OS et la présentation GPU sont exclus. Ces mesures datent d’avant la sortie de la v0.7.2. [Méthode, données brutes et reproduction](docs/performance.md).

## À savoir avant de commencer

- Markdown reste la source de vérité. Les syntaxes non prises en charge ou ambiguës au niveau des octets utilisent une édition source prudente. Pas de cellules fusionnées GFM ni de recadrage d’image au pixel. [Couverture et limites](docs/visual-editing-quality.md).
- Les exports PDF/DOCX intégrés n’exigent aucun convertisseur externe ; Pandoc est facultatif, avec repli intégré en cas d’échec. La fidélité dépend du format. L’espace MarkNice dans le navigateur suit l’apparence de son éditeur épinglé. L’import Word reste dans la session, sans écriture dans Markion : utilisez **Copy MD** ou enregistrez explicitement le Markdown pour le récupérer. Ses exports Word et PDF par impression thémée diffèrent des exports natifs ; cet espace ne propose ni import Markdown/PDF/image ni actions sur des exemples.
- Le titre natif de la fenêtre affiche le nom du fichier actif après la marque Markion. Les installations Windows, les bundles macOS `.app` installés, les AppImage Linux et les paquets Linux DEB/RPM/pacman (via `pkexec`) prennent en charge les mises à jour intégrées vérifiées par Minisign ; les autres cas ouvrent un téléchargement. Cette vérification est distincte de la signature du système.
- **README et interface en 8 langues** : anglais, chinois simplifié/traditionnel, japonais, coréen, français, allemand et espagnol. Choisissez votre langue dans **Préférences → Général**.

<a id="recent-updates"></a><a id="new-in-v060"></a><a id="new-in-v061"></a><a id="new-in-v063"></a><a id="new-in-v064"></a><a id="new-in-v065"></a><a id="new-in-v070"></a><a id="new-in-v071"></a><a id="new-in-v072"></a>

## Mises à jour récentes

Points forts de la dernière version publiée (**v0.8.3**)

| Nouveauté | Pour votre écriture |
| --- | --- |
| **Menu du langage de code** | Recherchez et choisissez le langage des blocs en édition visuelle (dont Texte brut et Mermaid), ou saisissez une étiquette personnalisée ; seul l’identifiant de langage change. |
| **Source Mermaid** | Étiquetez les blocs `mmd` ou `mermaid-source` pour afficher le code coloré au lieu du diagramme. Quatre accents graves externes incluent les délimiteurs internes à la copie. |
| **Retour à la ligne du code en ligne** | Le code en ligne avec tirets garde un fond continu et un espacement naturel sur chaque ligne, sans marge ni coupure interne aux tirets. |

[Notes de version v0.8.3](docs/release-notes/release-notes-v0.8.3.md) · [Toutes les versions](https://github.com/willmove/markion/releases) · [État du projet et vérifications](docs/project-status.md)

## Compiler et contribuer

Le code source de Markion utilise GPUI 0.3.0 et `gpui_platform`, publiés par le projet GPUI indépendant. [GPUI](https://gpui.rs) · [zed-industries/gpui](https://github.com/zed-industries/gpui)

Installez Rustup et les outils de compilation natifs de votre plateforme, puis exécutez les commandes suivantes à la racine du dépôt. Rustup utilise la version indiquée dans `rust-toolchain.toml`. [Recettes CI](.github/workflows/release.yml)

```powershell
cargo run
cargo test --workspace
pwsh ./scripts/check-quality.ps1
```

[Guide / 使用指南](docs/user-guide.md) · [FAQ](docs/faq.md) · [Signaler un problème](https://github.com/willmove/markion/issues) · [Publication des versions](docs/release-process.md) · [Licence MIT](LICENSE)

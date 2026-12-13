<p align="center"><img src="assets/logo.svg" width="112" alt="Logo de Stacklog"></p>

<h1 align="center">Stacklog</h1>

<p align="center">Un catalogue rapide de votre collection physique, qui fonctionne hors ligne : CD, DVD / Blu-ray et livres.</p>

<p align="center"><a href="README.md">English</a> | <a href="README.ru.md">Русский</a> | <a href="README.es.md">Español</a> | <a href="README.de.md">Deutsch</a> | Français</p>

<p align="center"><a href="../../releases/latest"><b>Télécharger la dernière version</b></a></p>

---

Stacklog garde la trace de ce qui est déjà sur vos étagères et de ce que vous voulez encore acheter, avec les prix, les liens vers les boutiques et de grandes jaquettes. Tout reste sur votre ordinateur : pas de compte, pas de cloud, pas de publicité.

<p align="center"><img src="assets/screenshots/list.png" alt="Liste de livres avec grandes jaquettes, prix et statut"></p>
<p align="center"><img src="assets/screenshots/grid-spent.png" width="49%" alt="Vue en grille avec la fenêtre des dépenses"> <img src="assets/screenshots/edit.png" width="49%" alt="Formulaire de modification avec recherche Open Library"></p>

## Fonctionnalités

**Collection**
- Trois sections qui fonctionnent pareil : **CD** (musique), **DVD / Blu-ray / 4K UHD** (films et séries) et **livres** (relié, broché).
- Chaque élément est soit **Possédé**, soit **Souhaité**, avec prix, devise, lien vers la boutique, code-barres ou ISBN, année, label / studio / éditeur et notes.
- Jaquettes depuis un fichier ou une URL (PNG, JPEG), enregistrées localement pour rester visibles hors ligne.

**Recherche automatique**
- Musique depuis **MusicBrainz** par code-barres ou titre, avec la jaquette du **Cover Art Archive**.
- Films et séries depuis **TMDB** par titre (il faut votre propre clé API gratuite).
- Livres depuis **Open Library** par ISBN ou par titre et auteur (sans clé).
- La bonne édition se choisit dans les résultats d'un seul clic. La saisie manuelle fonctionne toujours.
- **Scanner des codes-barres avec le téléphone** : photographiez un code-barres et la fiche se préremplit sur le PC (voir [Scanner avec le téléphone](#scanner-avec-le-téléphone)).

**Navigation**
- **Liste** avec de grandes jaquettes ou **grille** de jaquettes, en mode **aéré** ou **compact**.
- Recherche dans le titre, l'artiste / le réalisateur / l'auteur, le label, le code-barres / l'ISBN et les notes.
- Tri par date d'ajout, titre, prix ou année. Filtre : Tous / Possédé / Souhaité.

**Argent**
- La fenêtre **« Dépenses »** montre combien a été dépensé pour chaque section et pour toute la collection, ainsi que le coût total de la liste de souhaits.
- Plusieurs devises côte à côte, jamais mélangées ni converties. Les éléments sans prix sont comptés à part, pour que les totaux ne paraissent pas plus précis qu'ils ne le sont.

**Sauvegarde**
- Exportez toute la bibliothèque avec les jaquettes dans un seul fichier ZIP et réimportez-la sur n'importe quel ordinateur.
- L'import ne fait qu'ajouter des éléments et ignore ceux que vous avez déjà, le relancer est donc sans risque.

**Apparence**
- Thème noir pur OLED avec des couleurs d'accent sobres pour chaque section.
- Cinq langues : English, Русский, Español, Deutsch, Français.
- Mémorise l'onglet, le filtre, la vue, la densité, le tri et la langue.

## Installation

Sur la page [Releases](../../releases/latest), il y a deux fichiers pour Windows (x64) :

| Fichier | Ce que c'est |
|---|---|
| `stacklog-v<version>-windows-x64-setup.exe` | Programme d'installation. Pas besoin de droits administrateur. Demande la langue, le dossier des données (par défaut `Documents\Stacklog`) et la devise par défaut. La désinstallation ne supprime jamais vos données. |
| `stacklog-v<version>-windows-x64.exe` | Version portable. Placez-la dans n'importe quel dossier : la bibliothèque est enregistrée juste à côté. |

Les fichiers ne sont pas signés numériquement, Windows SmartScreen peut donc avertir d'un éditeur inconnu au premier lancement.

### Clé TMDB (films uniquement)

La recherche de films passe par TMDB, qui exige une clé API personnelle. Créez un compte gratuit sur [themoviedb.org](https://www.themoviedb.org), demandez une clé API dans les paramètres du compte et collez-la dans Stacklog : ouvrez le formulaire d'ajout dans l'onglet DVD / BLU-RAY et cliquez sur **Clé API**. La clé est stockée uniquement dans votre dossier de données (`settings.json`) et ne quitte l'ordinateur que dans les requêtes vers TMDB.

## Scanner avec le téléphone

Stacklog peut lire les codes-barres de photos prises avec votre téléphone. Rien à installer sur le téléphone : le PC sert une petite page web que le téléphone ouvre dans son navigateur.

1. Connectez le téléphone et le PC au **même Wi-Fi**.
2. Dans Stacklog, cliquez sur **Scanner** dans la barre du haut. Une fenêtre avec un QR code apparaît.
3. Scannez le QR code avec l'appareil photo du téléphone et ouvrez le lien. Touchez **Scanner le code-barres** et photographiez le code : de près, à plat, le code entier dans le cadre, sans reflets.
4. Le code apparaît dans la fenêtre de Stacklog. À côté :
   - pour un livre (ISBN) il y a **Ajouter le livre** ;
   - pour tout autre code, choisissez **CD** ou **DVD / Blu-ray**, car un code-barres n'indique pas de quel type de disque il s'agit.
5. Le formulaire s'ouvre avec le code-barres déjà saisi. Pour les CD et les livres, la recherche en ligne (MusicBrainz, Open Library) démarre toute seule : choisissez le résultat avec **Utiliser**, vérifiez les champs et cliquez sur **Enregistrer**. Rien n'est enregistré tant que vous ne le faites pas. Pour les DVD / Blu-ray, seul le code-barres est rempli, car TMDB ne sait pas chercher par code-barres : saisissez le titre et utilisez la recherche.
6. Après **Enregistrer** (ou Échap) vous revenez à la fenêtre du scanner pour la fiche suivante. Fermez la fenêtre pour arrêter le scanner.

Si le code est déjà dans votre bibliothèque, la fenêtre affiche **Déjà dans la bibliothèque** avec le titre.

Bon à savoir :
- La connexion n'est **pas chiffrée** : utilisez-la uniquement sur votre réseau domestique. L'adresse contient un secret aléatoire et le scanner ne fonctionne que tant que sa fenêtre est ouverte. La photo va uniquement vers votre PC, pas vers internet.
- Si la page ne s'ouvre pas sur le téléphone, Windows la bloque probablement : mettez le type de réseau de ce PC sur **Privé** et autorisez Stacklog dans le pare-feu quand Windows le demande. La fenêtre affiche aussi le résultat d'un autotest.
- Les codes EAN-13 (y compris ISBN), UPC-A et EAN-8 sont lus. Les codes courts UPC-E ne sont pas pris en charge. La page du téléphone utilise la langue de l'application.
- Testé sur Android. Pas testé sur iPhone.

## Raccourcis

| Touches | Action |
|---|---|
| Ctrl+N | Ajouter un élément |
| Ctrl+F | Aller à la recherche |
| Échap ou un clic en dehors de la fenêtre | Fermer la fenêtre ouverte (sans enregistrer) |

## Vos données

Le dossier des données contient la bibliothèque (`stacklog.db`, SQLite), le dossier `covers` et `settings.json`. Pour la version portable, c'est le dossier de l'exe ; pour la version installée, le dossier choisi dans l'installateur. Pour passer à un autre ordinateur, utilisez **Sauvegarde → Exporter** et **Importer**, ou copiez simplement le dossier des données.

## Compiler depuis les sources

    cargo run --release

Les versions Windows sont produites par GitHub Actions : chaque compilation réussie de `main` est publiée comme version « Stacklog v<version> », la version venant de `Cargo.toml` (`x.y.z`, avec un suffixe facultatif comme `-1`). Pousser à nouveau la même version remplace les fichiers de cette publication.

Le programme d'installation est un script Inno Setup 6 :

    cargo build --release
    iscc /DAppVersion=0.1.9 /DAppNumVersion=0.1.9 installer\stacklog.iss

Le fichier d'installation est écrit dans `dist\`. Les textes de l'interface se trouvent dans `src/i18n.rs`.

Réalisé avec Rust, [egui](https://github.com/emilk/egui) et SQLite.

## Licence

[PolyForm Noncommercial License 1.0.0](LICENSE.md). Gratuit pour un usage personnel et tout autre usage non commercial ; un usage commercial nécessite une autorisation distincte de l'auteur. C'est une licence « source-available », pas une licence open source.

## Crédits

This product uses TMDB and the TMDB APIs but is not endorsed, certified, or otherwise approved by TMDB.

Données musicales de [MusicBrainz](https://musicbrainz.org), jaquettes du [Cover Art Archive](https://coverartarchive.org). Les données et couvertures des livres proviennent d'[Open Library](https://openlibrary.org).

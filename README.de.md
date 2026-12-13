<p align="center"><img src="assets/logo.svg" width="112" alt="Stacklog-Logo"></p>

<h1 align="center">Stacklog</h1>

<p align="center">Ein schneller Katalog für deine physische Sammlung, der auch offline funktioniert: CDs, DVD / Blu-ray und Bücher.</p>

<p align="center"><a href="README.md">English</a> | <a href="README.ru.md">Русский</a> | <a href="README.es.md">Español</a> | Deutsch | <a href="README.fr.md">Français</a></p>

<p align="center"><a href="../../releases/latest"><b>Neueste Version herunterladen</b></a></p>

---

Stacklog behält im Blick, was schon im Regal steht und was du noch kaufen willst, mit Preisen, Shop-Links und großen Covern. Alles bleibt auf deinem Computer: kein Konto, keine Cloud, keine Werbung.

<p align="center"><img src="assets/screenshots/list.png" alt="Bücherliste mit großen Covern, Preisen und Status"></p>
<p align="center"><img src="assets/screenshots/grid-spent.png" width="49%" alt="Rasteransicht mit dem Fenster „Ausgaben“"> <img src="assets/screenshots/edit.png" width="49%" alt="Bearbeitungsformular mit Suche in Open Library"></p>

## Funktionen

**Sammlung**
- Drei Bereiche mit demselben Ablauf: **CD** (Musik), **DVD / Blu-ray / 4K UHD** (Filme und Serien) und **Bücher** (gebundene Ausgabe, Taschenbuch).
- Jeder Eintrag ist entweder **Im Besitz** oder auf der **Wunschliste**, mit Preis, Währung, Shop-Link, Barcode oder ISBN, Jahr, Label / Studio / Verlag und Notizen.
- Cover aus einer Datei oder einer URL (PNG, JPEG), lokal gespeichert und damit auch offline sichtbar.

**Automatische Suche**
- Musik aus **MusicBrainz** per Barcode oder Titel, das Cover aus dem **Cover Art Archive**.
- Filme und Serien aus **TMDB** per Titel (dafür brauchst du deinen eigenen kostenlosen API-Schlüssel).
- Bücher aus **Open Library** per ISBN oder Titel und Autor (ohne Schlüssel).
- Die passende Ausgabe wählst du mit einem Klick aus den Ergebnissen. Die manuelle Eingabe funktioniert immer.
- **Strichcodes mit dem Handy scannen**: Strichcode fotografieren, und der Eintrag wird am PC vorausgefüllt (siehe [Scannen mit dem Handy](#scannen-mit-dem-handy)).

**Ansicht**
- **Liste** mit großen Covern oder **Raster** aus Covern, **geräumig** oder **kompakt**.
- Suche in Titel, Interpret / Regie / Autor, Label, Barcode / ISBN und Notizen.
- Sortierung nach Hinzufügedatum, Titel, Preis oder Jahr. Filter: Alle / Im Besitz / Wunschliste.

**Geld**
- Das Fenster **„Ausgaben“** zeigt, wie viel in jeden Bereich und in die ganze Sammlung geflossen ist, dazu den Gesamtwert der Wunschliste.
- Mehrere Währungen nebeneinander, nie vermischt oder umgerechnet. Einträge ohne Preis werden gesondert gezählt, damit die Summen nicht genauer wirken, als sie sind.

**Sicherung**
- Die ganze Bibliothek samt Covern in eine ZIP-Datei exportieren und auf jedem Computer wieder importieren.
- Der Import fügt nur Einträge hinzu und überspringt vorhandene, ein zweiter Durchlauf schadet also nicht.

**Optik**
- Tiefschwarzes OLED-Design mit ruhigen Akzentfarben je Bereich.
- Fünf Sprachen: English, Русский, Español, Deutsch, Français.
- Merkt sich Tab, Filter, Ansicht, Dichte, Sortierung und Sprache.

## Installation

Auf der Seite [Releases](../../releases/latest) gibt es zwei Dateien für Windows (x64):

| Datei | Was es ist |
|---|---|
| `stacklog-v<Version>-windows-x64-setup.exe` | Installer. Keine Administratorrechte nötig. Fragt nach Sprache, Datenordner (Standard: `Dokumente\Stacklog`) und Standardwährung. Beim Deinstallieren bleiben deine Daten erhalten. |
| `stacklog-v<Version>-windows-x64.exe` | Portable Version. In einen beliebigen Ordner legen: Die Bibliothek wird direkt daneben gespeichert. |

Die Dateien sind nicht signiert, daher kann Windows SmartScreen beim ersten Start vor einem unbekannten Herausgeber warnen.

### TMDB-Schlüssel (nur für Filme)

Die Filmsuche nutzt TMDB, das einen persönlichen API-Schlüssel verlangt. Lege ein kostenloses Konto auf [themoviedb.org](https://www.themoviedb.org) an, beantrage in den Kontoeinstellungen einen API-Schlüssel und füge ihn in Stacklog ein: Öffne das Formular zum Hinzufügen im Tab DVD / BLU-RAY und klicke auf **API-Schlüssel**. Der Schlüssel liegt nur in deinem Datenordner (`settings.json`) und verlässt den Computer nur in Anfragen an TMDB.

## Scannen mit dem Handy

Stacklog kann Strichcodes aus Fotos lesen, die du mit dem Handy aufnimmst. Auf dem Handy muss nichts installiert werden: Der PC stellt eine kleine Webseite bereit, die das Handy im Browser öffnet.

1. Verbinde Handy und PC mit **demselben WLAN**.
2. Drücke in Stacklog oben auf **Scanner**. Ein Fenster mit einem QR-Code erscheint.
3. Scanne den QR-Code mit der Handykamera und öffne den Link. Tippe auf **Strichcode scannen** und fotografiere den Strichcode: aus der Nähe, gerade, der ganze Code im Bild, ohne Spiegelungen.
4. Der Code erscheint im Stacklog-Fenster. Daneben:
   - bei einem Buch (ISBN) gibt es **Buch hinzufügen**;
   - bei jedem anderen Code wählst du **CD** oder **DVD / Blu-ray**, weil der Strichcode nicht verrät, um welche Disc es sich handelt.
5. Das Formular öffnet sich mit eingetragenem Strichcode. Bei CDs und Büchern startet die Online-Suche (MusicBrainz, Open Library) von selbst: Wähle das Ergebnis mit **Übernehmen**, prüfe die Felder und drücke **Speichern**. Bis du das tust, wird nichts gespeichert. Bei DVD / Blu-ray wird nur der Strichcode eingetragen, weil TMDB nicht nach Strichcode suchen kann: Gib den Titel ein und nutze die Suche.
6. Nach **Speichern** (oder Esc) bist du zurück im Scanner-Fenster für den nächsten Eintrag. Schließe das Fenster, um den Scanner zu beenden.

Ist der Code schon in deiner Bibliothek, zeigt das Fenster **Schon in der Bibliothek** mit dem Titel.

Gut zu wissen:
- Die Verbindung ist **nicht verschlüsselt**: Nutze sie nur im Heimnetzwerk. Die Adresse enthält ein zufälliges Geheimnis, und der Scanner läuft nur, solange sein Fenster geöffnet ist. Das Foto geht nur an deinen PC, nicht ins Internet.
- Öffnet sich die Seite am Handy nicht, blockiert sie meist Windows: Stelle den Netzwerktyp dieses PCs auf **Privat** und erlaube Stacklog in der Firewall, wenn Windows fragt. Das Fenster zeigt außerdem das Ergebnis eines Selbsttests.
- Gelesen werden EAN-13 (auch ISBN), UPC-A und EAN-8. Kurze UPC-E-Codes werden nicht unterstützt. Die Handyseite verwendet die Sprache der App.
- Auf Android getestet. Auf dem iPhone nicht getestet.

## Tastenkürzel

| Tasten | Aktion |
|---|---|
| Strg+N | Eintrag hinzufügen |
| Strg+F | Zur Suche springen |
| Esc oder Klick außerhalb des Fensters | Offenes Fenster schließen (ohne Speichern) |

## Deine Daten

Im Datenordner liegen die Bibliothek (`stacklog.db`, SQLite), der Ordner `covers` und `settings.json`. Bei der portablen Version ist das der Ordner der exe, bei der installierten der im Installer gewählte Ordner. Für den Umzug auf einen anderen Computer nutze **Sicherung → Exportieren** und **Importieren** oder kopiere einfach den Datenordner.

## Aus dem Quellcode bauen

    cargo run --release

Die Windows-Builds kommen aus GitHub Actions: Jeder erfolgreiche Build von `main` wird als Release „Stacklog v<Version>“ veröffentlicht, die Version stammt aus `Cargo.toml` (`x.y.z`, optional mit Suffix wie `-1`). Ein erneuter Push derselben Version ersetzt die Dateien dieses Releases.

Der Installer ist ein Inno-Setup-6-Skript:

    cargo build --release
    iscc /DAppVersion=0.1.9 /DAppNumVersion=0.1.9 installer\stacklog.iss

Die Setup-Datei landet in `dist\`. Die Texte der Oberfläche stehen in `src/i18n.rs`.

Gebaut mit Rust, [egui](https://github.com/emilk/egui) und SQLite.

## Lizenz

[PolyForm Noncommercial License 1.0.0](LICENSE.md). Kostenlos für private und andere nichtkommerzielle Nutzung; für kommerzielle Nutzung ist eine gesonderte Erlaubnis des Autors nötig. Das ist eine Source-available-Lizenz, keine Open-Source-Lizenz.

## Danksagung

This product uses TMDB and the TMDB APIs but is not endorsed, certified, or otherwise approved by TMDB.

Musikdaten von [MusicBrainz](https://musicbrainz.org), Cover aus dem [Cover Art Archive](https://coverartarchive.org). Buchdaten und Cover stammen von [Open Library](https://openlibrary.org).

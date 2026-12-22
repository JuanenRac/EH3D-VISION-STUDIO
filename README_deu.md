<!-- =============================================================================
EH3D-VISION-STUDIO
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-VISION-STUDIO banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-VISION-STUDIO
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | 🇩🇪 <b>Deutsch</b> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Passmarken in einem Kamerabild: Marken, Maßstab und Korrektur einer Platine

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%246.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.1.9-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Ehrlichkeitscheck - was heute wirklich läuft:** eine Rust-Bibliothek und ein Kommandozeilenprogramm (`eh3d-vision`) mit 974 Tests, die auf einem Computer laufen: findet runde Passmarken in einem Bild, wandelt Pixel in Millimeter um und berechnet Drehung und Verschiebung, die eine Platine dorthin bringen, wo ihr Entwurf sie haben will. Es hat ein Fenster (mit `--features gui` gebaut, das Programm `eh3d-vision-gui`), das ein Bild öffnet, die Marken mit ihren Koordinaten zeigt, den Maßstab setzt, die Verzeichnung des Objektivs aus einem Raster bestimmt, am Entwurf ausrichtet und die Optionen für ISOCAM exportiert, aber das Fenster wurde noch nicht auf einem Bildschirm angesehen; es wurde an keiner Maschine ausprobiert und nicht an einer Sammlung echter Dateien geprüft.

---

> **Sicherheitsstatus:** Dieses Programm steuert keine Maschine und ist kein Sicherheitssystem. Was es erzeugt, muss ein Mensch prüfen, bevor etwas an einer Maschine läuft; nichts davon lief auf echter Hardware.


## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.1.9` |
| Reifegrad | Funktionsfähig |
| Tests | 974 |
| Technologie-Stack | Rust |
| Auf echter Hardware | Nicht erprobt: nichts davon lief an einer Maschine |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur](#-struktur-des-repositorys) · [Verwandte](#-verwandte-projekte)

## 🚦 Projektstatus

Jede Zeile ist ein Teil dieses Repositorys, und die Ampel sagt, wie weit er heute ist. Sie beruht auf dem, was das Repository zeigen kann (Tests, Builds, Läufe), nicht auf dem, was geplant ist.

🟢 Fertig und überprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht überprüft · 🔴 Nicht gemacht oder funktioniert nicht

| Bereich | Stand | Was das hier bedeutet |
|---|---|---|
| Kern | 🟡 | findet runde Passmarken in einem Bild, wandelt Pixel in Millimeter um und berechnet Drehung und Verschiebung, die eine Platine dorthin bringen, wo ihr Entwurf sie haben will; am Computer mit normalen und beschädigten Eingaben getestet, nicht mit einer Sammlung echter Dateien. |
| Kommandozeile | 🟡 | `eh3d-vision` führt dieselben Funktionen wie die Bibliothek aus und gibt das Ergebnis aus; jeder Fehler kommt als Meldung mit einem Exit-Code ungleich null zurück. |
| Tests | 🟡 | 974 Tests bestehen (`cargo test`), mit Normalfällen, Grenzfällen und beschädigten Eingaben sowie einer simulierten Kamera über einer Platine, die Rauschen, falsche Belichtung, ein totes oder fehlendes Bild, wie eine Marke aussehenden Staub oder eine abgeschnittene Bilddatei hinzufügt und erneut abgefragt wird. |
| Sicherheit | 🟡 | Reines sicheres Rust (`forbid(unsafe_code)`; ein kleiner unsafe-Rand nur in den Kamera-Backends mit eigenem Feature): nichts gerät bei den übergebenen Dateien in Panik und ein schlechter Wert ist ein Fehler mit Begründung; keine unabhängige Prüfung. |
| Fenster | 🟠 | Geschrieben (egui, `--features gui`, das Programm `eh3d-vision-gui`): ein Bild öffnen oder ablegen, die Marken mit ihren Koordinaten sehen, den Maßstab mit einer Marke bekannter Größe setzen, die Verzeichnung des Objektivs aus einem Raster bestimmen, an einem CSV-Entwurf ausrichten und die Optionen für ISOCAM exportieren; die Logik ist getestet, aber das Fenster wurde noch nicht gebaut oder auf einem Bildschirm angesehen. |
| Live-Kamera | 🟠 | Kameraschicht, Kalibriermuster und Ausrichtung einer Platine sind geschrieben und an einer simulierten Kamera und einem simulierten Tisch getestet; die Backends für Windows, V4L2 und libcamera sind Gerüste, und nichts lief an einer echten Kamera, Linse oder Platine. |
| Echte Hardware | 🔴 | Nicht erprobt: nichts davon wurde an einer Maschine ausgeführt. |
| Dokumentation | 🟡 | README in acht Sprachen, das Changelog und die zwei aus `docs/` gezeichneten Bilder. |

## 🎯 Überblick

* **Die Marken** (`src/fiducial.rs`): Das Bild wird mit der Otsu-Schwelle in dunkel und hell geteilt, die zusammenhängenden Flecken werden vermessen, und die, die Scheiben der erwarteten Größe sind (Fläche, Füllung des umschließenden Kreises und Elongation), sind die Marken, die besten zuerst; ein vom Bildrand abgeschnittener Fleck bleibt draußen, weil sein Mittelpunkt nicht vertrauenswürdig ist, und die Marken können dunkel auf hell oder hell auf dunkel sein.
* **Maßstab und Objektiv** (`src/scale.rs`): Die Millimeter eines Pixels kommen von einer Marke bekannter Größe, die Maschinenachsen gehen nach oben, während das Bild nach unten geht, und die radiale Verzeichnung des Objektivs wird mit kleinsten Quadraten aus einem Raster von Marken gewonnen und korrigiert.
* **Die Platine** (`src/align.rs`): Aus zwei oder mehr Passmarken des Entwurfs und denselben, wie die Kamera sie fand, werden Drehung, Verschiebung und (wenn erlaubt) Größe mit kleinsten Quadraten berechnet, samt Restfehler in Millimetern; eine Transformation mit zu großem Rest (eine falsche Marke) oder abweichender Größe (eine gedehnte Platine) wird nicht akzeptiert.

## 🧩 Rolle in EH3D

EH3D-VISION-STUDIO ist ein Programm der EH3D Fabrication Suite. Es arbeitet als Bibliothek und Kommandozeile und, mit `--features gui` gebaut, als Fenster im gemeinsamen Aussehen der Suite. Es liest und schreibt einfache Dateien und lässt sich allein oder zwischen den anderen Programmen nutzen.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-VISION-STUDIO: wer es nutzt, was es enthält und wovon es abhängt" width="100%">
</p>


Wie die Teile dieses Repositorys zusammenpassen: wer es nutzt, was es enthält und wovon es abhängt. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/vision-studio-01-window.png" alt="Das Fenster mit dem Beispielbild und dem Beispielentwurf" width="100%">
</p>

<p align="center"><em>Das Fenster mit dem Beispielbild und dem Beispielentwurf: die beiden gefundenen Marken, jede mit ihrem Mittelpunkt und ihrer Nummer, und links die Einstellungen der Suche.</em></p>

## ✨ Funktionen

* **Bibliothek und Kommandozeile:** Jeder Befehl von `eh3d-vision` ist eine Funktion der Bibliothek, sodass ein anderes Programm der Suite ihn ohne Prozessstart aufrufen kann.
* **Strenge Kommandozeile:** Eine falsch geschriebene Option (`--powr`) oder ein überzähliges Wort ist ein Fehler, der sie nennt, und wird nicht ignoriert; sonst würde das Programm seine Ausgabe mit den Standardwerten erzeugen.
* **Tests mit beschädigten Eingaben:** Die Tests füttern auch leere Dateien, Datenmüll, riesige Zahlen und abgeschnittene Dateien; keiner darf in Panik geraten.
* **Kein Raten:** Ein unsinniger Wert ist ein Fehler, der sagt welcher und warum, nie ein Ergebnis, das nur richtig aussieht.
* **Größenlimit für gelesene Dateien:** Die Kommandozeile liest ein Bild oder eine Punktdatei nur, wenn sie nicht größer ist als `max_file_mib` in `vision.cfg` (standardmäßig 64 MiB); eine größere Datei wird mit dem Code `file_too_large` und ihrem Namen abgelehnt, eine nicht lesbare mit `file_unreadable` und eine Punktdatei, die kein Text ist, mit `file_not_text`; es wird nichts geladen.
* **Kein unsafe-Code im Standard-Build:** `#![forbid(unsafe_code)]` in Bibliothek und Programm; nur die Backends für Live-Kameras, mit ihrem eigenen Feature gebaut, haben einen kleinen unsafe-Rand (wenige Aufrufe, deren Strukturgrößen beim Bauen geprüft werden).
* **Die Marken für ISOCAM:** `align --isocam-args` gibt jedes Markenpaar als Option `--fiducial ENTWURF_X,ENTWURF_Y,GEMESSEN_X,GEMESSEN_Y` von `eh3d-isocam` aus.
* **Ein Fenster:** mit `--features gui` gebaut als Programm `eh3d-vision-gui` (unter Windows öffnet es sich ohne Konsole): es öffnet ein PNG- oder PGM-Bild mit Zoom und Verschieben, findet die Marken mit editierbaren Werten, zeichnet sie mit ihren Koordinaten, setzt den Maßstab mit einer Marke bekannter Größe, bestimmt die Verzeichnung des Objektivs aus einem Raster von Marken, richtet an einem Entwurf aus einer CSV-Datei aus (die Marken werden ihm nach ihrer Lage zugeordnet, die Reihenfolge ist also egal) und exportiert die Optionen `--fiducial` für ISOCAM nur, wenn die Ausrichtung angenommen wird. Es spricht die acht Sprachen und braucht kein Netzwerk.
* **Eine Konfigurationsdatei:** `vision.cfg` enthält jeden abgestimmten Wert (wie eine Marke aussieht, das Raster der Vorlage, die Grenzen einer angenommenen Ausrichtung, die größte gelesene Datei); ein Fehler darin wird mit seiner Zeile abgelehnt, und `examples/vision.cfg` listet alle auf.
* **Das Zentrum auf Bruchteile eines Pixels, mit einer Zuverlässigkeit:** `find --refine` (oder `refine_subpixel` in `vision.cfg`) gewichtet die grauen Pixel am Rand jeder Marke, sodass ihr Zentrum auf Bruchteile eines Pixels gefunden wird, und gibt eine Zuverlässigkeit aus, die sinkt, wenn sich die Marke kaum von der Platine abhebt.
* **Ungleichmäßiges Licht:** `--flatten PX` (oder `flatten_window`) teilt das Bild vor der Suche durch das Licht um jedes Pixel, damit eine Lampe, die über der Platine nachlässt, oder ein Schatten die Marken auf der dunklen Seite nicht verdeckt.
* **Kreuzförmige Marken:** `eh3d-vision crosses BILD` findet Pluszeichen, deren Arme entlang der Bildachsen liegen (quadratischer Rahmen, zwei Arme gleicher Breite, leere Ecken); Scheiben und Quadrate werden ausgelassen, und `--turned` findet Kreuze in jedem Winkel (siehe unten).
* **Der Maßstab aus dem Raster eines Targets:** `eh3d-vision calibrate BILD --pitch-mm D` nimmt den Median der Abstände benachbarter Marken eines Rasters, weist ein Target ab, das nicht frontal gesehen wird, und gibt die Zeile `mm_per_px = ...` für `vision.cfg` aus.
* **Teile für andere Programme, als einfache Dateien:** `eh3d-vision measure BILD --mm-per-px V` liefert zu jedem Teil Mitte (mm von der Bildmitte, x nach rechts, y nach oben), Drehung (von -90 ausgeschlossen bis 90 Grad), Länge, Breite und Fläche als CSV (`index,x_mm,y_mm,angle_deg,length_mm,width_mm,area_mm2`) oder als JSON (`--format json`: `format` `eh3d-vision-parts`, `version` 1, `unit`, `image_width_px`, `image_height_px`, `mm_per_px`, `parts`); mit dem lesenden Programm wird sonst nichts geteilt. `--output DATEI` überschreibt nie eine Datei ohne `--replace` und nie einen Link.
* **Ein Ordner auf einmal:** `eh3d-vision batch ORDNER --report DATEI.csv` liest jedes PNG- und PGM-Bild innerhalb der Größengrenze (höchstens `batch_max_files`) und schreibt je eine Zeile (`file,status,marks,mean_score,min_score,mean_diameter_px,detail`) mit dem Status `ok`, `no_marks`, `picture_unreadable` oder dem Code der Ablehnung; ein Dateiname, den eine Tabellenkalkulation als Formel ausführen würde, wird mit einem Anführungszeichen davor geschrieben.
* **Quadrate und Kreuze in jedem Winkel:** `eh3d-vision squares BILD` findet quadratische Marken in jedem Drehwinkel (Mitte, Seite und der Winkel gegen den Uhrzeigersinn, wie ihn die Maschine sieht, von -45 ausgeschlossen bis 45 Grad) und `eh3d-vision crosses BILD --turned` findet Kreuze, deren Arme nicht entlang der Achsen liegen; die Mindestfüllung eines Quadrats und die Mindestpunktzahl eines Kreuzes (`square_min_fill`, `cross_min_score`) stehen in `vision.cfg`.
* **Ringmarken in einer oder zwei Größen:** `eh3d-vision rings BILD` findet runde Marken mit Loch (Donuts): jede hat ihren Mittelpunkt, ihren Außen- und Innendurchmesser, die Punktzahl ihrer Form, ein Vertrauen (die Punktzahl, gesenkt, wenn sich der Ring nur wenig vom Untergrund abhebt, `full_contrast`) und, wenn die Ringe in zwei Größen vorkommen, ob sie klein oder groß ist (`--split PX` oder `ring_split` gibt den Durchmesser an, der sie trennt, sonst wird er dort gefunden, wo die Durchmesser in zwei Gruppen mit einer Lücke von mindestens `ring_size_gap` fallen). Eine Scheibe, ein Ring mit Lücke, ein vom Rand abgeschnittener Ring, ein nicht runder und einer mit zu kleinem oder zu großem Loch (`ring_min_ratio`, `ring_max_ratio`) werden ausgelassen. Das Fenster hat dafür einen Bereich, der den äußeren und den inneren Kreis in einer Farbe je Größe zeichnet.
* **Wo ein aufgenommenes Teil gehalten wird:** `eh3d-vision offset BILD --package NAME` nimmt ein Bild eines von unten gesehenen Teils (ein Teil darin), misst es wie `measure`, vergleicht seine Größe mit dem Körper seines Gehäuses wie `inspect` und gibt seinen Versatz zur Achse der Düse (`--nozzle-x`, `--nozzle-y` oder `nozzle_x_mm`, `nozzle_y_mm`, Millimeter ab Bildmitte, x nach rechts und y nach oben), seine Drehung gegenüber der Soll-Haltung (`--nominal-angle`; ein Teil, das so lang wie breit ist, wird auf dem kurzen Weg innerhalb einer Vierteldrehung gedreht, jedes andere innerhalb einer halben Drehung) und die Korrektur, die es dorthin bringt, wo die Düse es haben möchte: dieselben Strecken und Drehung andersherum. CSV oder JSON, nie ohne `--replace` über eine Datei geschrieben; der Exitcode ist 1, wenn das Teil die falsche Größe hat, weiter als `--max-offset` (`pick_max_offset_mm`) entfernt gehalten oder um mehr als `--max-turn` (`pick_max_turn_deg`) gedreht ist, nachdem die Datei geschrieben wurde; ein Bild ohne Teil oder mit mehr als einem Teil wird abgelehnt (`no_parts`, `parts_count`). Es ist Geometrie auf einem Bild: Kamera, Düse oder Maschine wurden nicht benutzt.
* **Eine Korrekturtabelle für ein Tablett und ein Fensterbereich dafür:** `eh3d-vision offset BILD --package NAME --each` nimmt jedes Teil des Bildes (ein Tablett), jedes für sich, und schreibt eine Tabelle mit der Spalte `part` (die Nummer des Teils, ab 1) und danach den Spalten von `offset`, eine Zeile je Teil; der Exitcode ist 1, wenn ein Teil durchfällt. Das Fenster hat dafür einen Bereich (`nozzle_x_mm`, `nozzle_y_mm`, `nominal_angle_deg`, `pick_max_offset_mm`, `pick_max_turn_deg`): er berechnet die Tabelle für das offene Bild, listet die Korrektur jedes Teils in der Sprache des Fensters und speichert sie als `<Bild>-offsets.csv`. `nominal_angle_deg` ist die Drehung eines richtig gehaltenen Teils, auch in `vision.cfg`.
* **Eine gespiegelte Kamera und die Düsenachse:** `--mirror` (`pick_mirror`) ist für eine Kamera, die die Teile von links nach rechts gespiegelt sieht: x und Drehung jedes Teils wechseln das Vorzeichen. `eh3d-vision nozzle BILD BILD... --package NAME` nimmt Bilder von Teilen, die mit derselben Düse aufgenommen wurden (je ein Teil, mindestens zwei Bilder), und schreibt die Zeilen `nozzle_x_mm` und `nozzle_y_mm` für `vision.cfg`, den mittleren Ort der Teile (er hängt nicht von der Achse ab, die beim Messen galt); auf der Fehlerausgabe nennt er die Streuung der Teile (Standardabweichung in x und y, das entfernteste Teil und die mittlere Drehung). Ein Teil, dessen Länge oder Breite nicht die des Gehäuses ist (ein Schmutzkorn, ein Nachbar), hält den Befehl an, damit es die Achse nicht verschiebt.
* **Taugt das Bild zum Messen:** `eh3d-vision quality BILD` gibt Schärfe (Varianz des Laplace-Filters), Kontrast (Standardabweichung der Grauwerte) und mittleren Grauwert eines Bildes als CSV oder JSON aus und lehnt es ab (Exitcode 1, nachdem die Datei geschrieben ist) als `flat`, `dark`, `bright` oder, wenn `--min-sharpness` über 0 liegt, `blurry`; die Mindestwerte sind `--min-contrast`, `--min-mean`, `--max-mean` und `--min-sharpness` oder die Schlüssel von `vision.cfg`. Mit `quality_check = yes` lehnen `offset`, `nozzle` und das Fenster ein schlechtes Bild (`poor_picture`) ab, bevor sie ein Teil daraus messen, und das Fenster hat einen Bereich, der das Bild prüft und seine Zahlen zeigt. Die Werte hängen von Kamera und Objektiv ab, deshalb stehen sie in der Konfigurationsdatei und die Schärfe ist zunächst aus; nichts davon wurde mit einer echten Kamera erprobt.
* **Das Objektiv mit zwei Faktoren, abgelehnt, wenn es nicht passt:** `eh3d-vision lens BILD` berechnet `k1` und `k2` der radialen Verzeichnung aus einem Raster von Marken und gibt die Zeilen `lens_k1 = ...` und `lens_k2 = ...` für `vision.cfg` aus; es lehnt eine Anpassung ab, die die Marken weiter als `lens_max_rms` Pixel von ihrem Gitter lässt (`lens_residual_too_large`), oder einen Faktor über 0,5 (`lens_out_of_range`), und `find --undistort` entzerrt die Orte damit.
* **Ein Urteil für jedes Teil:** `eh3d-vision inspect BILD --package NAME --table packages.csv` misst die Teile eines Bildes und vergleicht jedes mit dem Körper seiner Bauform (`package`, `body_long_mm`, `body_short_mm`, auf Wunsch `tolerance_mm`, in einer CSV-Datei; `examples/packages.csv` enthält einige): `pass` oder `fail` mit dem Grund (`length`, `width`, `angle`) als CSV oder JSON, der Exit-Code ist 1, wenn ein Teil durchfällt; die Toleranz und die größte Drehung (`inspect_tolerance`, `inspect_max_angle`) stehen in `vision.cfg`.
* **Ein HTML-Bericht über den Ordner:** `eh3d-vision batch ORDNER --html bericht.html` schreibt eine Seite, die für sich allein steht (kein Skript, kein Link, keine weitere Datei): eine Tabelle der Bilder, eine kleine Zeichnung jedes Bildes mit einem Kreis um jede gefundene Marke und die Warnungen (ein Bild, das nicht genutzt werden konnte, ohne Marken oder mit einer Punktzahl unter `report_low_score`), in der Sprache von `--lang` oder `vision.cfg`.
* **Die neuen Werkzeuge im Fenster:** Die Seitenleiste bietet die Mitte auf einen Bruchteil eines Pixels mit dem Vertrauen jeder Marke, das Lichtfenster, Quadrate und Kreuze in jedem Winkel (auf das Bild gezeichnet), die Teile in Millimetern (gespeichert als `<Bild>-parts.csv`), den Bericht über den Ordner, in einem eigenen Thread mit Fortschrittsbalken und Abbrechen-Knopf gelesen (`eh3d-vision-report.html`, nie ohne `replace_output` über eine vorhandene Datei geschrieben) und den Maßstab aus dem Abstand eines Rasters, mit den Texten in den acht Sprachen und den Werten in `vision.cfg`; auf einem Bildschirm wurde es noch nicht angesehen.
* **Das Objektiv im Fenster, mit beiden Faktoren:** Die Schaltfläche des Rasters bestimmt `k1` und `k2` wie `eh3d-vision lens` (abgelehnt über `lens_max_rms`, einem Feld des Bereichs); das Fenster zeichnet die Stellen, an die das bestimmte Objektiv das Gitter des Rasters legt, zum Vergleich mit den gefundenen Marken (`show_lens_grid`), übernimmt die Faktoren aus `lens_k1` und `lens_k2` der `vision.cfg` ohne Raster und speichert sie als `<Bild>-lens.cfg`.
* **Teile gegen ihr Gehäuse und die Bilder eines großen Teils, im Fenster:** Die Seitenleiste liest die Gehäusetabelle (`package_table`), beurteilt die gemessenen Teile gegen das Gehäuse `inspect_package` (grüne oder rote Zeile je Teil, mit dem Grund des Durchfallens; `inspect_tolerance` und `inspect_max_angle` sind Felder des Bereichs) und speichert die Urteile als `<Bild>-inspection.csv`, die Datei von `eh3d-vision inspect`; sie plant außerdem die Bilder, die ein Teil braucht, das größer als das Feld ist (das Feld ist das Bild in Millimetern, das Teil ist `shots_part_width` mal `shots_part_height` oder der Körper des Gehäuses, mit `shots_overlap` und `shots_margin`), listet, wohin die Kamera fährt, und speichert `<Bild>-shots.csv`, die Datei von `eh3d-vision shots`. Die Kommandozeile nimmt dieselben zwei neuen Schlüssel, wenn weder `--package` noch die Größe des Teils angegeben ist.
* **Die Bilder eines großen Teils, geplant:** `eh3d-vision shots --package NAME --fov-w MM --fov-h MM` (oder `--body-long` und `--body-short`) listet als CSV die Orte der Kamera auf, in Millimetern von der Mitte des Teils, die ein Teil sehen, das größer als das Feld ist, wobei benachbarte Bilder um `shots_overlap` überlappen und ein Rand von `shots_margin` bleibt; es braucht keine Kamera.
* **Marken durch Korrelation:** `eh3d-vision correlate BILD --diameter PX` schiebt eine Scheibe dieses Durchmessers über das Bild und berechnet an jeder Stelle die normierte Korrelation (sie ändert sich nicht, wenn das Licht heller oder der Kontrast geringer ist); so wird eine Marke gefunden, die der Schwellenwert bei ungleichmäßigem Licht verliert. Die Stellen werden auf einen Bruchteil eines Pixels genau mit der Bewertung angegeben, die beste zuerst, keine näher als ein Durchmesser an einer besseren. Sie braucht den Durchmesser (`correlate_diameter`, `correlate_min_score`) und ist langsamer als die Suche per Schwellenwert, daher wird ein Bild abgelehnt, das zu lange dauern würde (`correlate_too_big`).
* **Perspektive korrigiert:** `eh3d-vision rectify BILD --corners X1,Y1,...,X4,Y4 --output DATEI.pgm` zeichnet das Bild neu, wie es von direkt oben aussähe, aus den vier Ecken eines Rechtecks darin (eine Homographie mit bilinearer Abtastung); Ecken, die kein konvexes Viereck bilden, werden abgelehnt (`bad_corners`), die längste Seite ist `rectify_max_side`.
* **Eine Reihe von Pads:** `eh3d-vision pads BILD --mm-per-px V` nimmt die Teile des Bildes als Pads und gibt den Abstand (der Median entlang der Ausgleichsgeraden), seine Schwankung, die Abweichung eines Pads von der Reihe und ihre mittlere Größe als CSV oder JSON an; das Urteil ist `fail` mit den Gründen `pitch`, `row` und `expected` (`--expect-pitch`), gemessen an `pads_tolerance`, und der Exit-Code ist 1.
* **Vorher und nachher:** `eh3d-vision diff VORHER NACHHER` vergleicht zwei Bilder gleicher Größe: die Pixel, deren Grauwert um mehr als `diff_threshold` abweicht, ihren Anteil, die mittlere und die größte Abweichung, den Kasten um sie und die Gebiete aus mindestens `diff_min_area` Pixeln; `--mask DATEI.pgm` schreibt das Bild der Änderungen, und der Exit-Code ist 1, wenn mehr als `diff_max_changed` geändert ist.
* **Wie ein Bauteil gehalten wird:** `eh3d-vision orientation BILD --mm-per-px V` findet das Bauteil (was sich von der Platine unterscheidet) und die Markierung darauf (das Band einer Diode, der Punkt an Pin 1: was sich innen vom Körper unterscheidet, auch wenn es wie die Platine aussieht) und gibt die Richtung von der Mitte des Bauteils zur Markierung an (Grad gegen den Uhrzeigersinn von der x-Achse, y nach oben), den nächsten Viertelkreis und den Abstand davon sowie mit `--expect-deg` den Abstand zur gewünschten Richtung. Das Bauteil wird abgelehnt (Exit-Code 1, nach dem Schreiben der Datei) als `no_mark`, `centred`, `mark_big`, `wrong_way` oder, ohne gewünschte Richtung, `skewed`.
* **Der Fußabdruck der Pads:** `eh3d-vision footprint BILD --pad-length MM --pad-width MM` misst jedes Pad und beurteilt jedes einzeln gegen den Entwurf mit einer Toleranz in Millimetern (`--tolerance`, `footprint_tolerance_mm`): eine Zeile je Pad, von der obersten Reihe abwärts und von links nach rechts, mit den Abweichungen und den Gründen `length` und `width`; `--count` prüft auch die Zahl der Pads (`count`), und der Exit-Code ist 1, wenn ein Pad abweicht.
* **Eine Karte, wo das Bild scharf ist:** `eh3d-vision sharpmap BILD --cells N` teilt das Bild in ein Raster und gibt die Schärfe jeder Zelle an (die Varianz des Laplace-Operators), den Median, die schwächste Zelle, die Neigung der Schärfe entlang x und y und die schwachen Zellen (unter `--min-share` des Medians); eine Zelle fast ohne Kontrast ist `empty` und wird nicht beurteilt. `--heat DATEI.pgm` schreibt das Bild der Karte, dunkel, wo das Bild unscharf ist, und der Exit-Code ist 1, wenn eine Zelle schwach ist (`uneven`).
* **Der Maßstab von einem Brett aus Quadraten, mit Bericht:** `eh3d-vision board BILD --pitch-mm D --square-mm S` findet die Quadrate, berechnet die Drehung des Bretts und den Abstand der Nachbarn entlang jeder Achse und gibt die Millimeter eines Pixels entlang x, entlang y und von der Seite an, mit der Quadratizität der Pixel (`aspect`) und der Abweichung der Abstände (`spread`); `--report DATEI.txt` schreibt den Bericht für Menschen mit der Zeile `mm_per_px = ...` für `vision.cfg`. Abgelehnt wird (Exit-Code 1), wenn die Pixel nicht quadratisch sind (`aspect`), die Abstände abweichen (`spread`) oder Seite und Raster nicht zusammenpassen (`disagree`).
* **Vier weitere Bereiche im Fenster:** Die Seitenleiste hat die Suche per Korrelation (die gefundenen Marken werden mit Ort und Wert aufgelistet), das aus den vier gefundenen Marken entzerrte Bild (gespeichert als `<Bild>-rectified.pgm`), die aus den gemessenen Teilen beurteilte Pad-Reihe (gespeichert als `<Bild>-pads.csv`) und den Vergleich des geöffneten Bildes mit einem anderen (gespeichert als `<Bild>-diff.csv` und `<Bild>-changes.pgm`); ihre Werte sind Felder der Bereiche (`correlate_diameter`, `correlate_min_score`, `rectify_max_side`, `pads_tolerance`, `diff_threshold`, `diff_min_area`, `diff_max_changed`) und ihre Texte gibt es in acht Sprachen. Ihre Logik ist getestet; das Fenster wurde nicht auf einem Bildschirm angesehen.
* **Der Server der Maschine:** `eh3d-vision server health|config|discover|check|detect|send` benutzt dieselben Schlüssel wie die anderen Programme der Suite (`server_address`, `server_token`, `server_machine`, `server_timeout_s`, `server_retries`, `server_mdns`) über den gemeinsamen Client der Suite (`eh3d-serverclient` aus EH3D-COMMON): `config` liest die Werte von `vision.cfg`, die der Server für die Maschine hält (das neueste Artefakt `vision-<machine>.cfg` im Format `text/x-eh3d-vision-config`, geschrieben als Zeilen der Datei oder als JSON-Objekt; alles oder nichts; die Schlüssel der Verbindung werden nie vom Server übernommen), und schreibt sie als Zeilen für die Datei; `send quality|offset|pads|diff|orientation|footprint|sharpmap|board` legt das JSON-Ergebnis dieses Befehls als Artefakt `vision-<kind>.json` auf dem Server ab (`POST /api/v1/artifacts`, mit Maschine und Art in den Parametern). Die Wiederholungen und der Zustand der Verbindung sind die des gemeinsamen Clients (eine Anfrage, die angekommen sein könnte, wird nie zweimal gesendet), die Ablehnungen des Servers lassen sich mit ihrem Code in acht Sprachen sagen, das Token wird nie ausgegeben, und vor einem Token, das per Klartext-HTTP an eine nicht lokale Adresse ginge, wird gewarnt. Der Server hat ein Plugin `vision`, daher werden Ergebnisse auch in seiner Konvention abgelegt (die folgenden Punkte); getestet wird gegen einen Server im Speicher (`server::SimServer`) und einen Socket auf dem Loopback, nicht gegen den echten Server.
* **Ergebnisse in der Konvention des Servers:** `eh3d-vision server send fiducials|focus|blobs BILD` legt ein Ergebnis in der Form ab, die das Plugin `vision` von EH3D-SERVER und die Programme, die durch eine Kamera schauen, teilen: eine Datei `vision-<Art>.json` im Format `application/json` mit dem Schema `eh3d.vision.result/1`, mit Größe und SHA-256 des Bildes, den Funden der Art (`fiducials` `{x, y, radius_px, score}`, `focus` `{score, sharp}`, `blobs` `{x, y, area_px}`; `barcode` wird geprüft, aber nie erzeugt, da hier nichts Codes liest), den Einheiten (`px`) und dem Nachweis (`picture`, sofern `--evidence camera|simulator` nichts anderes sagt: das Programm kann nicht wissen, dass eine Datei von einer Kamera stammt). `server check DATEI.json` sagt, ob ein Dokument die Konvention einhält, und nennt den Teil, der es nicht tut; ein Dokument, das sie nicht einhält, wird vor dem Senden abgelehnt. Die Punktzahl einer Fokusprüfung ist 50, wenn die Schärfe `focus_reference` ist.
* **Die simulierte Station des Servers:** `eh3d-vision server detect fiducials|barcode|focus|blobs BILD [--seed N] [--artifact]` fragt das Plugin `vision` des Servers (`POST /api/v1/work/jobs`, gestartet und gelesen, bis es endet) nach dem Ergebnis, das es aus Größe und Hash des Bildes und dem Seed erfindet, jedes Mal dasselbe (`evidence: simulator`), in der Ansicht des Auftrags oder als Artefakt abgelegt. `station::simulate` ist eine Portierung des Plugins, mit der der Server im Speicher antwortet; so wird die ganze Kette aus Auftrag, Ergebnis und Artefakt hier ohne Netzwerk getestet. Gegen den echten Server wurde es nicht ausgeführt.
* **Die Suche nach dem Server im Netzwerk als echter Schalter:** `eh3d-vision server discover` listet `Host:Port` der Server, die im lokalen Netzwerk auf `_eh3d._tcp` antworten. Es tut nichts, solange `server_mdns` aus ist (Standard), und das Programm muss mit `--features mdns` gebaut sein (die Release-Programme sind es), um den Resolver des gemeinsamen Clients zu haben. Was es findet, sind Kandidaten zur Auswahl durch die Person; es verbindet sich nie von selbst, da jedes Gerät im Netzwerk antworten kann.
* **Aus einem Beispiel trainierte Marken, eine stark gedrehte Platine und eine sichere Serverliste:** `eh3d-vision train BILD --rect X,Y,W,H --output DATEI` speichert den Mittelwert von Rechtecken um eine Marke als Datei einer Marke (nie über eine vorhandene Datei geschrieben, außer mit `--replace`), und `eh3d-vision locate --mark DATEI BILD` findet sie per Korrelation wieder, auf Wunsch schrittweise gedreht, mit Lage, Winkel und Wertung (die Schlüssel `train_*` von `vision.cfg`); `eh3d-vision pair ENTWURF.csv GEMESSEN.csv --any-turn` ordnet die Marken dem Entwurf zu, gleich wie die Platine gedreht ist, mit fehlender oder zusätzlicher Marke, und lehnt ab, was zwei Wege gleich gut erklären (die Schlüssel `pair_*`); `discovery` macht aus den Antworten im Netz wenige wohlgeformte lokale Kandidaten (die Schlüssel `find_server_*`), und `server discover` und das Fenster listen nur diese. Die Befehle antworten in der Sprache von `vision.cfg` oder `--lang`, geben mit `--json` JSON aus und enden mit dem Exit-Code 0 (erledigt), 1 (konnte nicht ausgeführt werden) oder 2 (ausgeführt, aber die Prüfung wurde nicht bestanden: Beispiele, die nicht übereinstimmen, eine Marke, die sich von ihren Nachbarn nicht unterscheiden lässt, eine nicht gefundene Marke, nicht zuordenbare Marken). Alles wird an gezeichneten Bildern mit der Wahrheit erprobt, die sie gezeichnet hat; die Schleife aus Ansehen, Bewegen und erneut Ansehen ordnet weiter nach Lage zu, und das Fenster trainiert noch keine Marken.
* **Ein Leser für Motion-JPEG-Frames, eine Punktkarte zum Drucken, das Licht eines Bildes und die Löcher eines Gurts:** `eh3d-vision jpeg FRAME` liest einen Baseline-JPEG-Frame bis zur Helligkeit innerhalb von `mjpeg_max_bytes` und `mjpeg_max_pixels`, und ein abgeschnittener Frame, ein Marker, wo keiner sein kann, eine unmögliche Tabelle oder eine Größe von Milliarden Pixeln wird mit einem gleichbleibenden Code abgelehnt (`jpeg_truncated`, `jpeg_bad_marker`, `jpeg_bad_table`, `jpeg_bad_size`, `jpeg_unsupported`, `jpeg_bad_data`), nie mit einer Panik; `eh3d-vision calib-card` zeichnet eine Karte aus runden Punkten in Millimetern zum Drucken bei 100 %, jedes Mal gleich und abgelehnt, wenn sie nicht auf ihre Seite passt (die Schlüssel `card_*`); `eh3d-vision light-check BILD` sagt, ob das Licht eines Bildes gut ist (Mittel, überbelichteter Anteil, Zonen, Neigung; die Schlüssel `light_*`) und warum nicht, mit dem Exit-Code 2, wenn nicht; `eh3d-vision tape-locate BILD` findet die Löcher eines Bauteilgurts, die Teilung gegen die Teilung des Gurts und die Fächer (die Schlüssel `tape_*`). Alles wird an gezeichneten Bildern und Frames mit festem Seed erprobt: Es wurde keine Kamera benutzt, keine Karte gedruckt und kein Gurt fotografiert.
* **Eine Kante auf einen Bruchteil eines Pixels, mit ihrer Unsicherheit:** `eh3d-vision edge BILD --from X,Y --to X,Y` liest das Bild entlang einer Linie quer über eine Kante (bilinear, im Abstand `edge_step_px`), nimmt die beiden Enden der Linie als die beiden ebenen Flächen, findet, wo das Profil den Pegel in der Mitte zwischen ihnen kreuzt, und liefert die Lage entlang der Linie und im Bild, den Kontrast, die Breite des Übergangs und die Unsicherheit (eine Standardabweichung: das Rauschen der Flächen, mit der Rundung auf 8 Bit hinzugerechnet, geteilt durch die Steigung an der Kreuzung). Der Exit-Code ist 1, wenn die Unsicherheit über `edge_max_uncertainty_px` liegt; eine Linie ohne Kante ist `edge_flat`. Eine Kante, die schärfer als ein Pixel ist, kann bis zu 0,05 px abweichen.
* **Das Histogramm und der automatische Schwellwert:** `eh3d-vision histogram BILD --bins N` liefert die Graustufen in 8 bis 256 Gruppen und die Schnitte nach Otsu (der, den die Suche nach Marken verwendet), Isodata und dem Dreiecksverfahren, wie viel der Varianz die beiden Otsu-Gruppen erklären, den Anteil schwarzer und weißer Pixel und ob die drei Schnitte übereinstimmen (innerhalb von 8 Stufen); wenn nicht, sollten Beleuchtung oder `threshold` in `vision.cfg` geprüft werden.
* **Ein Bild gegen eine Referenz, durch eine Toleranzmaske:** `eh3d-vision refcheck REFERENZ BILD --tolerance MASKE.pgm` vergleicht zwei gleich große Bilder, bei denen sich die erlaubte Abweichung von Stelle zu Stelle ändern darf: ein Maskenpixel bei 0 behält den allgemeinen `diff_threshold`, von 1 bis 254 erlaubt so viele Graustufen mehr, und 255 wird nicht betrachtet. Es liefert die Pixel außerhalb der Toleranz, wie weit sie darüber liegen, in wie vielen Regionen (`diff_min_area`) und wo; `--map DATEI.pgm` schreibt sie als Bild, und der Exit-Code ist 1 oberhalb von `diff_max_changed`.
* **Die Residuen des Objektivs, Marke für Marke:** `eh3d-vision lens BILD --residuals` schreibt für jede Marke des Gitters, wie weit sie vor und nach der Korrektur von ihrem Platz liegt, die am weitesten entfernte Marke, die drei Bänder des Abstands von der Mitte und das Verhältnis des äußeren zum inneren Band: ein Verhältnis weit über 1 zeigt, dass zwei radiale Terme für das Objektiv nicht reichen (oder dass das Ziel nicht eben ist).
* **Mehr im Fenster:** das Seitenfeld hat die Einstellungen des Servers (das Feld der Suite aus `eh3d-view`: Adresse, Token, Maschine, Wiederholungen, den Schalter der Suche im Netzwerk, Anmeldung und Sitzungen), den Zustand der Verbindung in der Ecke, die Suche nach Servern (nur bei eingeschaltetem Schalter, in einem Thread, mit Kandidaten zur Auswahl), ein Histogramm mit den drei Schnitten, die Kante entlang einer Linie aus vier Zahlen, die Prüfung gegen eine Referenz mit Toleranzmaske und eine eingeklappte Hilfezeile unter den Überschriften der Felder, in den acht Sprachen. Das Fenster wurde noch nicht auf einem Bildschirm angesehen.
* **Tests mit festem Startwert:** `tests/fuzz.rs` füttert Bilder beliebiger Größe, Ecken irgendwo, Pads beliebiger Größe, Quadrate an beliebigen Stellen sowie beschädigte Konfigurationsdateien, JSON, Base64 und HTTP-Antworten aus einem Generator, der keine Uhr liest; nichts darf abstürzen, und was herauskommt, muss Sinn ergeben; die Bereiche des Fensters durchlaufen zufällige Bilder genauso. `tests/fuzz_camera.rs` tut dasselbe für eine Kante entlang beliebiger Linien beliebiger Bilder, das Histogramm, ein Bild gegen eine Referenz durch beliebige Masken, die Residuen beliebiger Marken und Dokumente der Konvention, die abgeschnitten, verändert oder mit Müll gefüllt sind.
* **Eine Live-Kamera hinter einem Trait, nur mit einer simulierten erprobt (`src/capture/`):** Die Kameras werden mit Namen und einem gleichbleibenden Schlüssel (`vendor:product:serial@port`) aufgelistet, mit einem Format (YUYV, Motion-JPEG, RGB, Grau) geöffnet und liefern Bilder mit Zähler und Originalbytes; jede der 13 Eigenschaften hat ihren Bereich oder die Kamera sagt, dass sie sie nicht hat. Die Last eines USB-Busses (`capture_usb_mbps`), schwarze, eingefrorene, verlorene und abgeschnittene Bilder und das Flackern des Lichts werden erkannt, auf neue Bilder wird nach Anzahl statt nach Sekunden gewartet, und das Protokoll geht an eine Funktion. Die simulierte Kamera fällt absichtlich aus; die Backends für Windows, V4L2 und libcamera sind Gerüste hinter den Features `mfoundation`, `v4l2` und `libcamera` (standardmäßig aus) und wurden an keiner echten Kamera ausgeführt, Motion-JPEG-Bilder werden geprüft, aber noch nicht dekodiert.
* **Ein Kalibriermuster mit nummerierten Markern (`src/charuco/`):** `eh3d-vision charuco card` zeichnet ein Schachbrett, dessen weiße Felder Marker tragen, in Millimetern zum Drucken mit 100 %; `eh3d-vision charuco calibrate IMAGE` liest die Marker, findet die Ecken auf Bruchteile eines Pixels bei jeder Drehung und passt die Abbildung von Pixeln auf Millimeter auf drei Arten an (Homographie, affin, Ähnlichkeit). Sie wird abgelehnt, wenn an den Ecken zu viel bleibt (`calib_max_residual_px`), die Verfahren die Ecken zu weit auseinander legen (`calib_max_method_gap`) oder sie nicht zum mit dem Lineal gemessenen Abstand zwischen den beiden äußeren Ecken einer Reihe passt (`calib_check_mm`); ohne Lineal wird sie nur mit `calib_allow_unchecked` verwendet. Der einzige Versatz ist der aus `camera_offset_x_mm`, `camera_offset_y_mm` und `camera_offset_deg`; eine Kalibrierung aus simulierten Bildern wird für eine echte Kamera abgelehnt.
* **Eine Platine durch Schauen, Bewegen und erneutes Schauen an ihren Platz bringen (`src/boardaim.rs`):** Die Fiducials werden aus einer unveränderten Pose betrachtet, Drehung und Verschiebung berechnet und der Tisch bewegt die Platine um das Gegenteil (nie mehr als `align_max_step_mm` und `align_max_step_deg` pro Schritt, nie mehr als `align_max_total_mm` insgesamt); nach dem Warten auf Bilder, die nach der Bewegung aufgenommen wurden, wird erneut geschaut, bis die Platine innerhalb von `align_tolerance_mm` und `align_tolerance_deg` liegt. Bei jeder Störung geht es nur zum sichersten Zustand hin (ganze Schritte, halbe Schritte, Halten, Abbruch): ein wachsender Fehler halbiert den Schritt und stoppt dann, und fehlende Marken, schwarze oder wiederholte Bilder, eine Grenze oder ein Fehler des Tisches stoppen die Bewegungen. Es lief nur gegen einen simulierten Tisch.

## 🔒 Sicherheit und Schutz

| Bedrohung | Schutz |
|---|---|
| Eine beschädigte, abgeschnittene oder leere Datei | keine Panik: die Tests schneiden gültige Eingaben an jeder Stelle ab und füttern Datenmüll |
| Eine unsinnige Zahl (negativ, nicht endlich, absurd groß) | wird mit einem Fehler abgelehnt, der den Wert nennt; nichts wird zu etwas Plausiblem gerundet |
| Ein Bericht oder eine Messdatei, die eine andere Datei überschreiben würde | geschrieben wird nur, wo keine Datei ist; zum Überschreiben braucht es `--replace`, und durch einen Link wird nie geschrieben |
| Unsichere Speichernutzung | reines sicheres Rust mit `forbid(unsafe_code)`; ein kleiner unsafe-Rand nur in den Kamera-Backends mit eigenem Feature |
| Ein Token, das gezeigt oder gesendet wird, wo es nicht soll | das Token wird nie ausgegeben oder in ein Ergebnis geschrieben; die Werte, die ein Server sendet, werden ganz oder gar nicht übernommen, und die Schlüssel der Verbindung (`server_*`) nie von ihm; vor einem Token, das per Klartext-HTTP an eine nicht lokale Adresse ginge, wird gewarnt |

**Was nicht abgesichert ist:** Ein fehlerfrei erzeugtes Ergebnis ist kein geprüftes Ergebnis. Nichts hier kennt die Grenzen einer Maschine, und das Programm hatte keine unabhängige Prüfung. Eine Schwachstelle bitte privat melden (siehe [SECURITY.md](SECURITY.md)).

## 🔌 Schnittstellen

Die Bibliothek ist `eh3d_vision_studio` (`use eh3d_vision_studio::...`); die Kommandozeile ist `eh3d-vision`. Die Befehle sind diese; jeder gibt sein Ergebnis auf der Standardausgabe aus und meldet einen Fehler auf der Fehlerausgabe mit einem Exit-Code ungleich null. Nur der Befehl `server` nutzt das Netzwerk (Klartext-HTTP zum Server der Maschine, der in `vision.cfg` steht); alle anderen Befehle arbeiten mit lokalen Dateien.

```text
eh3d-vision find IMAGE [--light] [--min-diam PX] [--max-diam PX] [--known-mm D] [--refine] [--undistort] [--flatten PX]   the round marks found (--known-mm gives millimetres, --refine the centre to a fraction of a pixel with a confidence, --undistort straightens the places with lens_k1 and lens_k2 of vision.cfg, --flatten takes uneven light out first)
eh3d-vision align DESIGN.csv MEASURED.csv [--scale] [--pair-nearest] [--isocam-args] [--max-rms 0.1] [--max-stretch 0.01]
eh3d-vision crosses IMAGE [--turned] [--light] [--min-size PX] [--max-size PX] [--flatten PX]   the cross-shaped marks found (plus signs; with --turned the arms may have any angle and the angle is printed)
eh3d-vision inspect IMAGE --package NAME [--table FILE] [--mm-per-px V] [--tolerance MM] [--max-angle DEG] [--light] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   each part of a picture compared with the body of its package from a table (CSV with package, body_long_mm, body_short_mm), one verdict per part; exit 1 when a part fails
eh3d-vision shots (--package NAME [--table FILE] | --body-long MM --body-short MM) --fov-w MM --fov-h MM [--overlap F] [--margin MM] [--output FILE] [--replace]   the places of the camera that cover a part bigger than its field (millimetres from the centre of the part), row after row, as CSV; no camera is needed
eh3d-vision lens IMAGE [--columns C] [--rows R] [--max-rms PX] [--light] [--flatten PX] [--residuals] [--format csv|json] [--output FILE] [--replace]   the two radial factors of the lens from a grid of marks (columns and rows as grid_columns and grid_rows), refused when the marks stay farther than --max-rms pixels from their lattice; --residuals writes, mark by mark, how far each lies from its place before and after the correction, the farthest mark, three bands of distance from the centre and the ratio of the outer band to the inner one (a ratio well above 1: two radial terms are not enough)
eh3d-vision squares IMAGE [--light] [--min-size PX] [--max-size PX] [--flatten PX]   the square marks found, turned by any angle (centre, side and angle)
eh3d-vision rings IMAGE [--light] [--min-size PX] [--max-size PX] [--split PX] [--flatten PX]   the ring marks found (donuts: a round mark with a hole), with the outer and inner diameter, the size class when the rings are of two sizes (--split gives the diameter that tells small from large, else it is found from the diameters), the score of the shape and a confidence
eh3d-vision offset IMAGE --package NAME [--table FILE] [--mm-per-px V] [--nozzle-x MM] [--nozzle-y MM] [--nominal-angle DEG] [--tolerance MM] [--max-offset MM] [--max-turn DEG] [--mirror] [--each] [--light] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   where a picked part is held, from a picture of it taken from below (one part in it): its offset from the axis of the nozzle and its turn from the way it should be held, the correction that puts it right, its size against the body of the package; --mirror when the camera sees the part turned over left to right; --each takes every part of the picture (a tray) and writes a table of corrections, one row for each; exit 1 when a part is the wrong size, too far off or turned too much
eh3d-vision nozzle IMAGE IMAGE... --package NAME [--table FILE] [--mm-per-px V] [--mirror] [--light] [--flatten PX] [--output FILE] [--replace]   where the axis of the nozzle is, from pictures of parts picked with it (one part in each, at least two pictures): the lines nozzle_x_mm and nozzle_y_mm for vision.cfg, with how spread the parts are
eh3d-vision quality IMAGE [--min-contrast V] [--min-mean V] [--max-mean V] [--min-sharpness V] [--format csv|json] [--output FILE] [--replace]   whether a picture is good enough to measure from: its sharpness, contrast and mean grey level, and why it is refused (flat, dark, bright or blurry); exit 1 when it is refused
eh3d-vision calibrate IMAGE --pitch-mm D [--light] [--tolerance 0.05] [--flatten PX]   the millimetres of a pixel from a target whose neighbouring marks are D millimetres apart
eh3d-vision measure IMAGE [--mm-per-px V] [--light] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   the parts of a picture: centre, turn, length, width and area in millimetres, as a CSV or JSON file
eh3d-vision batch FOLDER [--light] [--flatten PX] [--report FILE.csv] [--html FILE.html] [--lang CODE] [--replace]   every PNG and PGM picture of a folder: marks, scores and diameters, or the code of what went wrong, one line each; --html writes a page that stands alone, with a drawing of each picture and the warnings, in the language of --lang or of vision.cfg
eh3d-vision correlate IMAGE [--diameter PX] [--min-score S] [--light] [--flatten PX]   the round marks found by sliding a disc of that diameter over the picture and working out the correlation at every place (a mark that the search by threshold loses on uneven light), with the place to a fraction of a pixel and the score
eh3d-vision rectify IMAGE --corners X1,Y1,X2,Y2,X3,Y3,X4,Y4 --output FILE.pgm [--size WxH] [--fill V] [--replace]   the picture drawn again as seen from straight above, from the four corners of a rectangle in it (top left, top right, bottom right, bottom left, in pixels)
eh3d-vision pads IMAGE [--mm-per-px V] [--expect-pitch MM] [--tolerance F] [--light] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   a row of pads: the pitch, how much it varies, how far the pads lie from the row and their size; exit 1 when the pitch varies, a pad is off the row or the pitch is not the one asked for
eh3d-vision diff BEFORE AFTER [--threshold V] [--min-area PX] [--max-changed F] [--mask FILE.pgm] [--format csv|json] [--output FILE] [--replace]   two pictures of the same size compared: how many pixels changed, how much, where and in how many regions; exit 1 when more than --max-changed of the pixels changed
eh3d-vision orientation IMAGE [--expect-deg D] [--tolerance DEG] [--body-contrast V] [--mark-contrast V] [--min-mark-px N] [--mm-per-px V] [--format csv|json] [--output FILE] [--replace]   which way a part with a mark on it (the band of a diode, the dot of pin 1) is held: the direction from the middle of the part to the mark, the quarter of a turn it is nearest to and how far from it, and how far from the wanted direction; exit 1 when there is no mark, it is in the middle, or it points off the wanted direction (or off a quarter of a turn when none is asked for)
eh3d-vision footprint IMAGE --pad-length MM --pad-width MM [--tolerance MM] [--count N] [--mm-per-px V] [--light] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   each pad of a picture judged on its own against the size of the design, with a tolerance in millimetres: one line per pad with the differences; exit 1 when a pad is off or the count is not the one asked for
eh3d-vision sharpmap IMAGE [--cells N] [--min-share F] [--heat FILE.pgm] [--format csv|json] [--output FILE] [--replace]   a map of where the picture is sharp: a grid of cells with the sharpness of each, the weak ones, the tilt along x and y and (with --heat) a picture of the map; exit 1 when a cell is much less sharp than the median
eh3d-vision board IMAGE [--square-mm D] [--pitch-mm D] [--max-aspect F] [--max-spread F] [--light] [--flatten PX] [--format csv|json] [--output FILE] [--report FILE.txt] [--replace]   the millimetres of a pixel from a board of squares (D is the side or the distance between centres), along x, along y and from the side, with a report; exit 1 when the pixels are not square, the distances between neighbours differ or the side and the pitch do not agree
eh3d-vision edge IMAGE --from X,Y --to X,Y [--step PX] [--max-uncertainty PX] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   where an edge is, to a fraction of a pixel, along a line laid across it (from a point on one side to a point on the other, both inside the picture), with the uncertainty of the position (one standard deviation, from the noise of the two flat grounds and the slope of the edge), the contrast and the width of the transition; exit 1 when the uncertainty is above the limit
eh3d-vision histogram IMAGE [--bins N] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   the histogram of the grey levels in 8 to 256 groups and the thresholds that Otsu, isodata and the triangle method pick, how much of the variance two groups explain and whether the three agree (the value for `threshold` of vision.cfg when the automatic one is not good)
eh3d-vision refcheck REFERENCE PICTURE [--tolerance MASK.pgm] [--threshold V] [--min-area PX] [--max-changed F] [--map FILE.pgm] [--format csv|json] [--output FILE] [--replace]   a picture compared with a reference of the same size through a mask of tolerance (a mask pixel at 0 keeps the general threshold, 1 to 254 allows that many levels more, 255 is not looked at): the pixels outside the tolerance, how much they pass it, in how many regions and where; --map writes them as a picture; exit 1 when the share is above the limit
eh3d-vision charuco card [--lang CODE] [--output FILE.svg] [--replace]   the board of calibration (squares and markers, calib_squares_x, calib_squares_y, calib_square_mm and calib_marker_seed of vision.cfg) as a drawing in millimetres to print at 100 %, with the guide in the language
eh3d-vision charuco calibrate IMAGE [--check-mm D] [--allow-unchecked] [--output FILE.cal] [--replace]   the calibration of the camera from a picture of that board: the markers are read, the corners found, the map from pixels to millimetres fitted three ways and refused when the residual, the gap between the methods or the distance D measured with a ruler between the two outer corners of a row (calib_check_mm) do not hold; without D the calibration is refused unless --allow-unchecked or calib_allow_unchecked
eh3d-vision train IMAGE --rect X,Y,W,H [--rect X,Y,W,H ...] --output FILE [--replace|--overwrite|--create] [--flatten PX] [--json]   a mark that is none of the known shapes, trained from one or more rectangles cut around it (all of the same size, from train_min_side to train_max_side): their average is kept in a file of a mark (the first line is EH3DMARK 1); a file that exists is never written over unless --replace (--overwrite says the same, --create asks for a new file, the default); exit 2 when the examples do not look like each other, have no contrast, or the mark looks like itself a few pixels away (it could not be told from its neighbours)
eh3d-vision locate --mark FILE IMAGE [--turn DEG] [--min-score S] [--flatten PX] [--json]   the places of the picture that look like a trained mark, with the angle and the score of each (--turn lets the search turn the mark up to DEG each way, 180 is every angle; train_turn_max_deg of vision.cfg when it is not given); exit 2 when the mark is not found, is ambiguous or is found more times than max_parts
eh3d-vision pair DESIGN.csv MEASURED.csv [--any-turn] [--max-turn DEG] [--tolerance MM] [--min-marks N] [--json]   which mark found goes with which mark of the design: by place by default (the same number of marks, the board nearly where it should be), or with --any-turn whatever the turn of the board, up to --max-turn (pair_max_turn_deg of vision.cfg), with a mark missing or an extra one told apart, and the turn, the shift and what is left over; exit 2 when the pairing is ambiguous (a design that looks the same when turned: narrow --max-turn), none is found or fewer marks than --min-marks are paired
eh3d-vision light-check IMAGE [--cells N] [--max-saturated F] [--max-uneven F] [--max-tilt F] [--format text|json|csv] [--output FILE] [--replace]   whether the light of a picture is good to measure from: its mean, the share burnt out, how much the zones differ and the tilt from one side to the other, and why not when it is not (light_* of vision.cfg); exit 2 when the light is not good
eh3d-vision tape-locate IMAGE [--mm-per-px V] [--light] [--pitch-mm MM] [--hole-mm MM] [--format text|json] [--output FILE] [--replace]   the holes along the edge of a tape of parts, the pitch measured against the pitch of the tape, how far the holes lie from their line, the pockets and the one nearest to the centre of the picture, where a part would be picked (tape_* of vision.cfg); exit 2 when there are too few holes, one is missing or off the line, or the pitch or the size is not right
eh3d-vision calib-card [--columns N] [--rows N] [--pitch-mm MM] [--lang CODE] [--output FILE.svg] [--replace]   the card of calibration of round dots (card_* of vision.cfg) as a drawing in millimetres to print at 100 %, with the larger dot at the top left and a bar to measure; a card that does not fit its page is refused, never drawn smaller
eh3d-vision jpeg FRAME [--output FILE.pgm] [--replace] [--json]   the brightness of the picture of a baseline JPEG frame, read within the limits mjpeg_max_bytes and mjpeg_max_pixels; a frame that is cut or wrong is refused with a code that does not change (jpeg_truncated, jpeg_bad_marker, jpeg_bad_table, jpeg_bad_size, jpeg_unsupported, jpeg_bad_data)
eh3d-vision server health|config|discover|check|detect|send KIND ... [--address HOST:PORT] [--machine ID]   the EH3D server of the machine (server_address, server_token, server_machine and server_mdns of vision.cfg): health asks whether it answers, config reads the values of the configuration file that the server keeps for the machine (written as lines for vision.cfg with --output, never over a file without --replace), discover lists the servers that answer on the local network (only with server_mdns = on and a program built with the feature mdns; they are candidates for the person to choose, never connected to by themselves), check FILE tells whether a result follows the convention of the server (schema, kind, picture, findings, units, evidence), detect fiducials|barcode|focus|blobs IMAGE [--seed N] [--artifact] asks the simulated station of the server for a result about the picture (evidence simulator), send quality|offset|pads|diff|orientation|footprint|sharpmap|board takes the arguments of the command of that name and keeps its result as JSON on the server, and send fiducials|focus|blobs IMAGE [--evidence camera|picture|simulator] [--max-findings N] keeps the result in the convention of the server with its schema
eh3d-vision-gui [IMAGE] [DESIGN.csv]   the window (a build with --features gui); on Windows it opens with no console
```

Die Befehle `train`, `locate`, `pair`, `light-check` und `tape-locate` enden mit dem Exitcode 0, wenn sie erledigt sind, mit 1, wenn ihre Prüfung nicht bestanden wurde oder sie nicht ausgeführt werden konnten (eine Datei, die sich nicht lesen oder schreiben lässt, eine überschrittene Grenze), und mit 2 bei falscher Benutzung (eine unbekannte Option, ein sinnloser oder fehlender Wert); alle anderen Befehle enden mit 0, mit 1 bei einem Fehler und mit 2 bei falscher Benutzung.

## ⚙️ Konfiguration

Die abgestimmten Werte stehen in einer einfachen Datei mit `Schlüssel = Wert`, nicht im Code: `vision.cfg` im Ordner, in dem das Programm startet, oder neben ihm (die Variable `EH3D_VISION_CONFIG` nennt eine andere Datei). Sie legt die Sprache des Fensters fest, ob die Marken dunkel oder hell sind, den Schwellwert, den Bereich des Durchmessers, die Füllung und die Streckung einer Marke, die Größe der Marke, die den Maßstab setzt, die Spalten und Zeilen des Rasters, ob die Ausrichtung die Größe ändern darf, die Grenzen, die eine Ausrichtung einhalten muss, und die größte gelesene Datei. `examples/vision.cfg` listet jeden Schlüssel mit seiner Bedeutung und dem Wert auf, mit dem das Programm startet; fehlt die Datei, gelten diese Werte, und eine Datei mit einem Fehler wird mit ihrer Zeile abgelehnt. In der Kommandozeile werden dieselben Dinge als Optionen angegeben (siehe Schnittstellen). Sie enthält auch die weiteren abgestimmten Werte: die Zuverlässigkeit (`refine_subpixel`, `full_contrast`), das Fenster des Lichts (`flatten_window`), den Maßstab und die Größe eines Teils (`mm_per_px`, `part_min_area`, `part_max_area`, `max_parts`), den Bereich eines Kreuzes (`cross_min_size`, `cross_max_size`, `cross_max_elongation`), die Toleranz eines Targets (`pitch_tolerance`) und die höchste Zahl von Bildern eines Ordners (`batch_max_files`). Die Mindestfüllung eines Quadrats und die Mindestpunktzahl eines in jedem Winkel gedrehten Kreuzes sind `square_min_fill` und `cross_min_score`. Der Bereich der Seite eines Quadrats und wie viel länger als breit sein Kasten sein darf sind `square_min_size`, `square_max_size` und `square_max_elongation`, getrennt von denen des Kreuzes. Das Objektiv sind `lens_k1` und `lens_k2` (wie `lens` sie berechnet), und der größte Abstand eines Rasters von seinem Gitter nach der Korrektur ist `lens_max_rms`. Die Tabelle der Bauformen, die `inspect` liest, ist `package_table`, und wie weit ein Teil von seiner Bauform abweichen und gedreht sein darf, sind `inspect_tolerance` und `inspect_max_angle`. Die Punktzahl, unter der der HTML-Bericht vor einem Bild warnt, ist `report_low_score`. Der Abstand der Marken des Rasters, das den Maßstab setzt, ist `pitch_mm`, und `replace_output` sagt, ob geschriebene Dateien eine vorhandene Datei überschreiben dürfen (standardmäßig nein). Die Überlappung benachbarter Bilder eines Plans von `shots` und der Rand um das Teil sind `shots_overlap` und `shots_margin`. Ob das Fenster das Gitter des Objektivs zeichnet, steht in `show_lens_grid`. Das Gehäuse, gegen das `inspect` und das Fenster die Teile beurteilen, ist `inspect_package`, und die Größe des Teils, für das `shots` und das Fenster die Bilder planen, ist `shots_part_width` und `shots_part_height` (0 und 0: der Körper des Gehäuses). Die Ringmarken haben den Bereich ihres Außendurchmessers (`ring_min_diameter`, `ring_max_diameter`), des Verhältnisses von Innen- zu Außendurchmesser (`ring_min_ratio`, `ring_max_ratio`), die kleinste Füllung ihres Bandes (`ring_min_fill`), die Längung (`ring_max_elongation`), den Durchmesser, der die zwei Größen trennt (`ring_split`, 0 zum Finden) und die Lücke zwischen den Größen (`ring_size_gap`). Die Achse der Düse im Bild eines aufgenommenen Teils ist `nozzle_x_mm` und `nozzle_y_mm`, und das Weiteste, wie weit es entfernt gehalten werden darf, und das Meiste, wie weit es gedreht sein darf, sind `pick_max_offset_mm` und `pick_max_turn_deg` (0: nicht geprüft). Die Drehung eines richtig gehaltenen Teils ist `nominal_angle_deg`, ob die Kamera die Teile gespiegelt sieht, ist `pick_mirror`, und die Bildprüfung ist `quality_check` mit den Mindestwerten `quality_min_contrast`, `quality_min_mean`, `quality_max_mean` und `quality_min_sharpness` (0: nicht geprüft). Der Server sind `server_address`, `server_token`, `server_machine`, `server_timeout_s` und `server_retries` (leere Adresse: kein Server); die Suche per Korrelation ist `correlate_diameter` und `correlate_min_score`; die längste Seite eines korrigierten Bildes ist `rectify_max_side`; die Toleranz einer Reihe von Pads ist `pads_tolerance`; und der Vergleich zweier Bilder ist `diff_threshold`, `diff_min_area` und `diff_max_changed`. Ob der Server im lokalen Netz gesucht wird, steht in `server_mdns` (standardmäßig aus). Das Lesen eines markierten Bauteils sind `orientation_body_contrast`, `orientation_mark_contrast`, `orientation_min_mark_px` und `orientation_tolerance_deg`; die Toleranz eines Pads ist `footprint_tolerance_mm`; die Schärfekarte sind `sharpmap_cells`, `sharpmap_min_share` und `sharpmap_min_contrast`; und der Maßstab von einem Brett sind `board_square_mm` (der Abstand der Mitten ist `pitch_mm`), `board_max_aspect` und `board_max_spread`. Eine `vision.cfg` mit einem Token sollte privat bleiben. Die Schärfe, die in einem Fokusergebnis als 50 Punkte zählt, ist `focus_reference`, und der Schritt entlang der Linie einer Kante und die größte Unsicherheit ihrer Lage sind `edge_step_px` und `edge_max_uncertainty_px`. Die Live-Kamera, das Kalibriermuster und die Ausrichtung einer Platine haben eigene Schlüssel (`capture_*`, `calib_*`, `camera_offset_*` und `align_*`): jeder hat einen Bereich, ein Wert außerhalb wird abgelehnt, und ein Fehler, den ein Schlüssel bestimmt, nennt den Schlüssel. Der Leser für Motion-JPEG-Frames, die Punktkarte, die Lichtprüfung und die Suche nach den Löchern eines Gurts haben eigene Schlüssel (`mjpeg_*`, `card_*`, `light_*` und `tape_*`): Jeder hat einen Bereich, und ein Wert außerhalb wird unter Nennung des Schlüssels abgelehnt. Mit einer solchen Datei tut kein Befehl etwas (Exitcode 1), und das Fenster berechnet keine Korrektur eines aufgenommenen Teils und keine Optionen für ISOCAM, sodass bei dem, was eine Maschine bewegt, nie ein Vorgabewert an die Stelle Ihres Werts tritt.

## 🚀 Schnellstart

Sie brauchen eine stabile Rust-Toolchain (1.88 oder neuer). Das Repository EH3D-COMMON muss neben diesem geklont sein: der Bildleser wird daraus per Pfad übernommen.

```bash
cargo build --release
cargo test
cargo run --release -- align examples/design.csv examples/measured.csv
cargo run --release --features gui --bin eh3d-vision-gui   # the window
cargo run --release --features gui --bin eh3d-vision-gui -- --shot screen.png --open examples/marks.pgm --open examples/design.csv   # a picture of the window
```

Um ein Bild des Fensters aufzunehmen, ohne es von Hand zu öffnen, starten Sie es mit `--shot DATEI.png` (auch `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`, `--mark N`, `--align`): Es öffnet sich in dieser Größe, speichert das PNG, behält keine Einstellungen und schließt sich selbst (Exit-Code 0, wenn die Datei geschrieben wurde, 1, wenn nicht, 2 bei falschen Argumenten). Mit `--mark N` legt die Marke Nummer N (ab 1) den Maßstab fest, und mit `--align` wird der Entwurf an den Marken ausgerichtet, sodass das Bild die Linien der Ausrichtung zeigt: von der Stelle, an die der Entwurf jede Marke setzt, zur gefundenen Marke, mit dem Abstand in Millimetern (`show_residuals` in `vision.cfg` schaltet sie ab). `examples/design_pair.csv` ist ein Entwurf für die zwei Marken von `examples/marks.pgm`.

## 🧪 Tests

Die Suite hat 974 Tests (`cargo test`, in der CI unter Windows und Linux). Sie prüfen Normalfälle, Grenzfälle und beschädigte Eingaben: leere Dateien, Datenmüll und abgeschnittene Dateien lösen nie eine Panik aus. Die CI führt außerdem `cargo fmt --check`, `cargo clippy` mit Warnungen als Fehlern und `python -I tools/ci_validate.py` aus.

## 🏗️ Build und Veröffentlichung

Die Version steht in `Cargo.toml` und in `eh3d.project.json`; jede Version hat ihren Eintrag in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` bauen das Programm, `test.bat` / `test.sh` führen die Tests aus und `run.bat` / `run.sh` starten es mit einem Beispiel. Releases erscheinen auf GitHub.

### Downloads

Jede Version enthält das Programm mit seinem Fenster für Windows (64 und 32 Bit), Linux (64 Bit) und macOS (Apple Silicon und Intel) als `<Name>-<Version>-<System>.zip` (Windows) oder `.tar.gz` mit dem Programm, der Lizenz, der Readme, dem Symbol und den Beispielen. Die Dateien werden von GitHub Actions gebaut, stehen in `SHA256SUMS` und sind mit dem EH3D-Schlüssel signiert. Um einen Download zu prüfen, vergleiche seinen Hash mit der danebenliegenden `.sha256`-Datei (`sha256sum -c`) und prüfe die Signatur mit der danebenliegenden `.sig`-Datei (`ssh-keygen -Y verify`).

## 📂 Struktur des Repositorys

<p align="center">
  <img src="images/repository-structure.svg" alt="Struktur des Repositorys EH3D-VISION-STUDIO" width="100%">
</p>

<details>
<summary>Textversion des Baums</summary>

```text
EH3D-VISION-STUDIO/
├── src/
│   ├── lib.rs                                   die Bibliothek: was jeder Befehl nutzt
│   ├── main.rs                                  die Kommandozeile
│   ├── gui_main.rs                              das Fenster als eigenes Programm (Feature gui)
│   ├── cli_args.rs                              die Argumente der Kommandozeile, dieselbe Datei in jedem kleinen Werkzeug
│   ├── align.rs                                 Drehung, Verschiebung und Größe einer Platine und ihre Zuordnung zum Entwurf
│   ├── batch.rs                                 ein Ordner voller Bilder auf einmal, mit CSV-Bericht
│   ├── board.rs                                 der Maßstab von einem Brett aus Quadraten: entlang x, entlang y und von der Seite, mit Bericht
│   ├── boardaim.rs                              eine Platine an ihren Platz: schauen, bewegen, wieder schauen, stets zum Sichersten
│   ├── capture/                                 die Live-Kamera: Trait, Formate, Eigenschaften, USB-Budget, Stromzustand, simulierte Kamera
│   ├── charuco/                                 das Kalibriermuster mit nummerierten Markern: Ecken, Kalibrierung, Datei und Karte
│   ├── config.rs                                die Konfigurationsdatei: jeder abgestimmte Wert
│   ├── correlate.rs                             runde Marken, durch Korrelation mit einer Scheibe des gesuchten Durchmessers gefunden
│   ├── diff.rs                                  zwei Bilder derselben Stelle verglichen: was sich geändert hat, wo und wie stark
│   ├── discovery.rs                             Netzantworten als kurze Liste sicherer Kandidaten und ein skriptgesteuerter Resolver
│   ├── cross.rs                                 kreuzförmige Fiducial-Marken
│   ├── edge.rs                                  eine Kante auf einen Bruchteil eines Pixels entlang einer Linie, mit Unsicherheit
│   ├── fiducial.rs                              die runden Marken eines Bildes: Schwellwert, Flecken und Prüfungen
│   ├── flatten.rs                               ungleichmäßiges Licht aus einem Bild entfernt
│   ├── footprint.rs                             jedes Pad gegen die Größe des Entwurfs beurteilt, mit Toleranz in Millimetern
│   ├── grid.rs                                  die Verzeichnung des Objektivs aus einem Raster von Marken
│   ├── inspect.rs                               jedes Teil mit dem Körper seiner Bauform aus einer Tabelle verglichen, mit Urteil
│   ├── job.rs                                   der Ordnerbericht in einem eigenen Thread, mit Fortschritt und Abbruch
│   ├── lens.rs                                  die zwei Faktoren des Objektivs aus einem Markenraster, abgelehnt, wenn sie nicht passen
│   ├── points.rs                                die Punktdateien eines Entwurfs
│   ├── quality.rs                               ob ein Bild zum Messen taugt: Schärfe, Kontrast und mittlerer Pegel
│   ├── reference.rs                             ein Bild gegen eine Referenz durch eine Toleranzmaske
│   ├── histogram.rs                             das Histogramm und die Schnitte nach Otsu, Isodata und Dreiecksverfahren
│   ├── report.rs                                der Bericht über einen Ordner als eigenständige HTML-Seite in acht Sprachen
│   ├── ring.rs                                  die Ringmarken: runde Marken mit Loch, in einer oder zwei Größen, mit Vertrauen
│   ├── limit.rs                                 Lesen einer Datei mit Größenlimit und einem Code für jede Ablehnung
│   ├── measure.rs                               Teile in Millimetern vermessen, CSV- und JSON-Dateien
│   ├── offset.rs                                wie ein aufgenommenes Teil gehalten wird, mit Korrektur, Tabelle für ein Tablett und Düsenachse
│   ├── orientation.rs                           wie ein Bauteil mit Markierung gehalten wird, aus der Richtung der Markierung
│   ├── pads.rs                                  eine Reihe von Pads: der Abstand, seine Schwankung und die Abweichung eines Pads von der Reihe
│   ├── panels.rs                                die Fensterbereiche: Objektiv, Gehäuse, Bilderplan, Aufnahmeversatz und Bildprüfung
│   ├── perspective.rs                           Perspektive korrigiert: das Bild neu gezeichnet, von oben gesehen, aus vier Ecken
│   ├── scale.rs                                 von Pixeln zu Millimetern und die radiale Verzeichnung des Objektivs
│   ├── server.rs                                der Weg zum EH3D-Server über den gemeinsamen Client und ein Server im Speicher für Tests
│   ├── convention.rs                            das Vision-Ergebnis in der Konvention des Servers: erzeugen, prüfen, SHA-256
│   ├── station.rs                               die simulierte Vision-Station des Servers: Auftrag, Antwort, eine Portierung
│   ├── sharpmap.rs                              eine Karte, wo das Bild scharf ist: ein Raster aus Zellen, die schwachen und die Neigung
│   ├── square.rs                                quadratische Marken und in jedem Winkel gedrehte Kreuze
│   ├── tools.rs                                 die Werkzeuge der Seitenleiste am Bild: Formen, Teile, Ordnerbericht, Abstandsmaßstab
│   ├── train.rs                                 eine aus Beispielen trainierte Marke, per Korrelation im gedrehten Winkel wiedergefunden
│   ├── turnpair.rs                              Marken dem Entwurf zugeordnet bei beliebig gedrehter Platine
│   ├── dotcard.rs                               die Karte mit runden Punkten zum Drucken bei 100 %, als Zeichnung in Millimetern
│   ├── light.rs                                 ob das Licht eines Bildes gut ist: Mittel, überbelichtet, Zonen und Neigung
│   ├── mjpeg.rs                                 ein Leser für Motion-JPEG-Frames, der seinen Bytes nie traut
│   ├── tape.rs                                  die Löcher und Fächer eines Bauteilgurts und die Teilung gegen die des Gurts
│   ├── verbs.rs                                 die Befehle train, locate, pair, light-check, tape-locate, calib-card und jpeg
│   ├── shot.rs                                  der Bildmodus des Fensters (--shot): seine Argumente, ohne Bildschirm gelesen und geprüft
│   ├── shots.rs                                 die Kameraorte, die ein Teil größer als das Feld abdecken, allein aus den Größen
│   ├── browse.rs                                die Dateiliste des Fensters zum Öffnen einer Datei
│   ├── checks.rs                                Fensterbereiche für Korrelation, Entzerren, Pad-Reihe und Bildvergleich
│   ├── readings.rs                              Fensterbereiche: Histogramm, Kante, Referenz und Servereinstellungen
│   ├── gui.rs                                   das Fenster (egui, mit dem Feature gui): zeichnet den Zustand und gibt weiter, was die Person tut
│   ├── lang.rs                                  die Wörter des Fensters in den acht Sprachen
│   ├── viewport.rs                              Zoom und Verschiebung des Bildes, in einfachen Zahlen
│   └── window.rs                                der Zustand des Fensters ohne Bildschirm: Bild, Marken, Maßstab, Objektiv und Ausrichtung
├── tests/
│   ├── readme.rs                                Tests, die ausführen, was README und run-Skripte versprechen
│   ├── strict.rs                                Tests der Kommandozeile: Optionen und Wörter, die sie nicht kennt
│   ├── read_limit.rs                            Tests des Größenlimits der Dateien, die die Kommandozeile liest
│   ├── exchange.rs                              Tests der Befehle, die ein Bild lesen und eine Datei schreiben
│   ├── commands.rs                              Tests der Befehle correlate, rectify, pads, diff und server
│   ├── analysis.rs                              Tests der Befehle orientation, footprint, sharpmap und board
│   ├── capture.rs                               Live-Kamera, Kalibrierung und Ausrichtung mit simulierter Kamera, und der Befehl
│   ├── fuzz.rs                                  Tests mit Zufallseingaben und festem Startwert: nichts darf abstürzen
│   ├── camera.rs                                die neuen Befehle als Programm: edge, histogram, refcheck, Residuen, server
│   ├── fuzz_camera.rs                           Zufallseingaben mit festem Seed für die neuen Messungen und die Konvention
│   ├── fuzz_capture.rs                          Zufallseingaben mit festem Seed für Bildleser, Kalibrierdateien, Ausrichtung
│   ├── training.rs                              eine trainierte Marke an Ort und Winkel ihrer Zeichnung gefunden, samt Dateien
│   ├── pairing.rs                               Marken einer beliebig gedrehten Platine wie die Wahrheit zugeordnet, mit Zufallspunkten
│   ├── mjpeg.rs                                 kodierte Frames zurückgelesen, überall abgeschnitten, geänderte Bytes, Rauschen
│   ├── newcli.rs                                die neuen Befehle: Text, JSON, Dateien bleiben, Exit-Codes, Beispiele der Hilfe
│   ├── lightfuzz.rs                             Licht, Gurt und Karte mit beliebigem Bild und Einstellung, fester Seed
│   ├── discovery.rs                             Antworten des Netzes, feindlich oder viele, ergeben nie einen unsicheren Kandidaten
│   ├── shot_sample.rs                           Tests, dass die Beispiele im Fenster eines Bildes öffnen
│   ├── vision.rs                                Tests von Bibliothek und Kommandozeile
│   └── reqs.rs                                  Tests des Anforderungsregisters
├── examples/
│   ├── design.csv                               ein Beispiel zum Ausprobieren
│   ├── design_pair.csv                          ein Entwurf für die zwei Marken von marks.pgm
│   ├── marks.pgm                                ein Beispiel zum Ausprobieren
│   ├── measured.csv                             ein Beispiel zum Ausprobieren
│   ├── packages.csv                             eine Tabelle von Bauformkörpern für inspect
│   └── vision.cfg                               die Konfigurationsdatei mit jedem Wert und seiner Bedeutung
├── docs/
│   ├── architecture.json                        Daten des Architektur-Bildes
│   ├── NOT_YET.md                               gute Ideen außerhalb dieser Version, mit Grund und Zeitpunkt
│   ├── REQUIREMENTS.md                          das Register der Anforderungen: Stand, Nachweis und Test jeder einzelnen
│   ├── SCOPE.md                                 wofür es da ist, was es nicht tut und was es nie entscheidet
│   ├── STATUS.md                                was es gibt, was fehlt und was offen ist
│   └── structure.json                           Daten des Struktur-Bildes
├── tools/                                       CI-Prüfung, README-Prüfung und die Bildwerkzeuge
├── images/                                      Banner und die Bilder von Architektur und Repository-Struktur
├── .github/                                     CI- und Release-Workflows, Vorlagen für Issues und Pull Requests
├── eh3d.project.json                            Manifest: Version, Rolle, Reifegrad und Build-Befehl
├── Cargo.toml Cargo.lock                        der Workspace und seine festgelegten Abhängigkeiten
├── rust-toolchain.toml                          die festgelegte Rust-Toolchain
├── CHANGELOG.md                                 was sich in jeder Version geändert hat
├── AGENTS.md                                    die Regeln für alle, die das Repository ändern
├── SECURITY.md SUPPORT.md                       Schwachstellen melden und Fragen stellen
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   Mitwirken, Verhaltenskodex und Lizenz
```

</details>

## 🗺️ Roadmap und bekannte Grenzen

**Bekannte Grenzen heute**

* Das Fenster wurde noch nicht auf einem Bildschirm angesehen; `align` und die Schleife aus Ansehen, Bewegen und erneut Ansehen ordnen die Marken dem Entwurf nach ihrer Lage zu, eine stark gedrehte Platine oder eine fehlende Marke wird dort daher abgelehnt (`pair --any-turn` ordnet sie zu).
* Es wurde weder an einer Maschine noch mit einer Sammlung echter Dateien erprobt und hatte keine unabhängige Prüfung.
* Es liest Bilddateien und eine Live-Kamera nur in der Simulation (die Backends für Windows, V4L2 und libcamera sind Gerüste, die an keiner echten Kamera ausgeführt wurden), findet nur runde, quadratische und kreuzförmige Marken und wurde an von den Tests gezeichneten Bildern erprobt, nicht an Fotos echter Platinen. Die Drehung eines Teils wird aus seinen Pixeln wie bei einem Rechteck gemessen, ein Teil, das kein Rechteck ist, erhält also die Drehung seiner langen Achse.
* Der Server hat ein Plugin `vision`, und `server send fiducials|focus|blobs` und `server detect` folgen seiner Konvention; die übrigen Ergebnisse und die Konfiguration einer Maschine werden als Artefakte des Speichers abgelegt (`POST /api/v1/artifacts` für ein Ergebnis, `GET /api/v1/artifacts` und `GET /api/v1/artifacts/{id}` für die Konfiguration einer Maschine) mit eigenen Namen und einem eigenen Format (`vision-<kind>.json`, `vision-<machine>.cfg`); heute wird alles nur gegen einen Server im Speicher und einen Socket auf dem Loopback getestet, nie gegen den echten Server, und die Suche nach dem Server per mDNS (`server_mdns`) braucht ein mit `--features mdns` gebautes Programm und wurde nur mit einem skriptgesteuerten Resolver erprobt.

**Als Nächstes**

* Die Live-Kamera der Maschine lesen (EH3D-NODE-BUNGARD-AUX), Fotos echter Platinen ausprobieren und das Training neuer Marken, das die Befehle schon haben, ins Fenster bringen.
* Das Fenster auf einem Bildschirm ansehen und fertigstellen.
* Mit echten Dateien und den anderen Programmen der Suite ausprobieren.
* Die Live-Backends schreiben (Bilder von Media Foundation, V4L2 und libcamera), das Kalibriermuster mit einer echten Linse, die Punktkarte auf Papier und die Ausrichtung mit einem echten Tisch erproben.

## 🌍 Sprachen

README und Texte gibt es auf Englisch, Spanisch, Französisch, Italienisch, Deutsch, Chinesisch, Japanisch und europäischem Portugiesisch.

## 🔗 Verwandte Projekte

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): die gemeinsamen Crates, darunter der Bildleser
* [EH3D-PHOENIX-PNP](https://github.com/JuanenRac/EH3D-PHOENIX-PNP): die Pick-and-Place-Bestückung
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): das Isolationsfräsen von Kupfer
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): das Maschinensteuerungsprogramm
* [EH3D-NODE-BUNGARD-AUX](https://github.com/JuanenRac/EH3D-NODE-BUNGARD-AUX): der Knoten des Bohrkopfs mit der Kamera
* [EH3D-SUITE-LAUNCHER](https://github.com/JuanenRac/EH3D-SUITE-LAUNCHER): die Zentrale, die die Programme der Suite findet und startet

## 📚 Dokumentation

* [Changelog](CHANGELOG.md)
* [Umfang](docs/SCOPE.md): wofür das Programm da ist, was es nicht tut und was es nie entscheidet.
* [Anforderungen](docs/REQUIREMENTS.md): das Register der Fähigkeiten, der Stand jeder einzelnen und der Test, der sie zeigt.
* [Stand](docs/STATUS.md): was es gibt, was fehlt und was noch offen ist.
* [Noch nicht](docs/NOT_YET.md): gute Ideen, die in dieser Version fehlen.
* [Regeln für Änderungen am Repository](AGENTS.md): die Regeln für alle, die das Repository ändern.
* [Architektur- und Strukturdaten](docs/architecture.json): die Daten, aus denen die beiden Bilder gezeichnet werden.

## 🤝 Mitwirken und Community

* Vor einem Pull Request `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` und `python -I tools/ci_validate.py` ausführen: alles muss bestehen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den [Verhaltenskodex](CODE_OF_CONDUCT.md).
* Die README gibt es in acht Sprachen: Eine Textänderung erfolgt in allen acht Dateien, und die zwei Bilder werden aus `docs/architecture.json` und `docs/structure.json` mit `tools/make_architecture.py` und `tools/make_structure.py` gezeichnet.
* Eine Schwachstelle privat melden: [SECURITY.md](SECURITY.md). Fragen, Ideen und Berichte: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LIZENZ

Software: GPL-3.0-or-later. Siehe [LICENSE](LICENSE). Die Hardware-Entwürfe der Suite verwenden die CERN OHL-S.

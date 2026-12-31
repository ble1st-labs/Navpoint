# Schiffs-Designvorschläge: „Used Universe" trifft „Schwere Bogenpanzer"

> Die Ordner `assets/assets-old/` und `assets/oldv2/` sind gelöscht; Pfade dorthin in diesem Dokument sind Historie.

- **Status:** reiner Designvorschlag (`concept`). Er ändert weder Katalogwerte noch Simulationsmechaniken und setzt keinen Asset-Status hoch.
- **Anlass:** Die historische Review der Vorschauen (`assets/assets-old/previews/`) zeigte saubere, aber austauschbare Kantenblöcke. Zielbild ist stattdessen die Anmutung von *Star Wars* (benutzte, unsymmetrische, gewachsene Technik; klare Keil- und Röhrenformen) und *Halo* (massive Panzerplatten, stufenförmige Bug-Keile, glatte, gebogene Fremdtechnik).
- **Rechtliche Grenze:** `design.md` Abschnitt 1.2 verbietet kopierte Schiffe, Logos und Franchise-Elemente. Die Vorschläge übernehmen nur die **Gestaltungshaltung**, keine konkreten Schiffe, Namen oder Markenmerkmale (keine Todesstern-Kugel, keine X-Flügel-Kopie, kein Pelican-Nachbau, kein Covenant-Sichelbug).
- **Regeln aus `design.md` bleiben gültig:** geschlossene Hülle im angedockten und getrennten Zustand, Bubble-Canopy bei Jägern, Turmzentrierung bei kleinen Schiffen und ausdrücklich spezifizierte Großschiff-Layouts, bündige Hardpoints, kein Alpha-Glas, keine Gitterstäbe und Trimsheet-/Performance-Budgets.

## 1. Drei Stilfamilien

Jedes Schiff gehört genau einer Familie an. Innerhalb der Familie hat es eine **eigene Grundform, eigene Hauptfarbe und eine eigene Signatur**, damit keine zwei Schiffe gleich aussehen.

| Familie | Haltung | Formsprache | Materialwirkung | Palette (zusätzlich zu `design.md` 2.2) |
|---|---|---|---|---|
| **U – Used Universe** | Zivil, Handwerk, Schmuggel, Arbeit | Asymmetrie, angeflanschte Module, sichtbare Rohre und Kabelbäume, Röhrenrümpfe | Abgeblätterter Lack, Rußfahne hinter Düsen, ungleiche Panels | Rost `#8C5A3C`, Staubweiß `#D8D2C0`, Signalgelb `#E0B020` |
| **B – Bogenpanzer** | Staatliche Flotte, schwere Kampftechnik | Breite Keilbugs, gestufte Panzerplatten, Bunkerbrücken, gerade und steile Kanten | Matte Panzerplatten, Leuchtstreifen nur an Waffen und Triebwerken | Olive `#5B644C`, Stahlgrau `#6B7580`, Warnrot `#C23B2E` |
| **G – Gleitform** | Spezialtechnik, Stealth, Forschung, Relikte | Glatte Kurven, geschlossene Schalen, bündige Segmente, wenige Kanten | Perlmuttartige Lackverläufe, abgedunkelte Nähte | Violett `#6A4C9C`, Perlweiß `#E4E6EE`, Smaragd `#2FA58A` |

### 1.1 Verbindliche Bau-, Detail- und Kapselregeln

- **Individuelle Designs ohne Kit:** Jedes Schiff erhält einen eigenen Hauptrumpf und eine eigene Silhouette innerhalb seiner Stilfamilie (U/B/G) — kein gemeinsames Schiffskit und keine zusammengesteckten Einheitsbauteile.
- **Detailökonomie:** Geometrie für Silhouette und Funktion, Trimsheet/Normal Map/ORM/Decals für Panels und Kleinteile, Emissive nur für Funktionen. Material- und Primitive-Reduktion haben Vorrang vor pauschaler Dreiecksreduktion.
- **LODs:** LOD0 mit Hero-Detail, LOD1 reduziert, LOD2 als gezielt gestaltete Klassensilhouette statt bloßer Dezimierung.
- **Rettungskapseln:** Bei Jägern und kleinen Schiffen ist das Cockpit die Kapsel; größere Schiffe verwenden separate, bündig integrierte Kapseln. Angedockt und nach der Trennung bleibt die Hülle geschlossen. Details stehen in [Rettungskapseln](escape-capsules.md) und `design.md` Abschnitt 4.7.

## 2. Eigene Designvorschläge für alle 33 Schiffe

Spalten: **Archetyp** (Ausgangsidee in einem Satz), **Silhouette** (Formsprache, Proportionen), **Farbe**, **Signatur** (unverwechselbarer Blickfang), **Hardpoints** (bündige Lage laut Katalog).

### 2.1 M2-Basisschiffe

| ID | Fam. | Archetyp | Silhouette | Farbe | Signatur | Hardpoints |
|---|---|---|---|---|---|---|
| `ship.m2.standard` | B | Robustes Mehrzweck-Patrouillenboot | Stumpfer, flacher Keil, Bug etwa ein Drittel der Länge, vorn breit abgeschnitten | Stahlgrau mit olivfarbenen Seitenplatten | Zwei senkrechte Heckflossen, Bunkerbrücke als niedriger Block | `F0` im Bugschlitz, `F1` an der Steuerbord-Flügelspitze (`X=13.5`), `T0` Rückenmitte |
| `ship.m2.scout` | G | Nadel-Aufklärer | Sehr schlanker Speer, zwei zurückgesetzte Sicheln als Flügel | Perlweiß, smaragdgrüne Akzente | Cockpit als bündig integrierte Rettungskapsel; rotierendes Sensor-Ei hinter der Canopy; **keine aufgesetzten Rechteckpaneele auf den Flügeln** | `F0` Nasenspitze, `T0` Rücken; Kapsel über eigenen Anker gemäß [Rettungskapseln](escape-capsules.md) |
| `ship.m2.hauler` | U | Zusammengeflickter Fracht-Tropfen | Langer Tropfenrumpf, Cockpit stark nach vorn versetzt | Rost und Staubweiß | Geschlossene Container-Kapseln wie Gondeln, an Spannringen geführt (keine Gitter) | `T0` Rückendeck |

### 2.2 Werft- und Arbeitsschiffe

| ID | Fam. | Archetyp | Silhouette | Farbe | Signatur | Hardpoints |
|---|---|---|---|---|---|---|
| `ship.concept.01.werft` | B | Bauschiff (Stationsbau & mobiler Bau kleinerer Schiffe) | Breiter Rumpf mit geschützter Fertigungsbucht | Industrie-Gelb auf Stahl | Portal-Brückenkran als geschlossener Kastenbogen | `T0` Brückenblock, `U0–U3` Oberdeck/Schultern |
| `ship.concept.02.reparaturwerft` | U | Mobiles Reparaturschiff | Gedrungener Rumpf mit seitlichen Werkzeugbolstern | Signalgelb, Rußspuren | Drehbare Schweißarme in Schutzhauben | `T0–T1` Schutzdeck, `U0–U2` Arbeitsplattform |
| `ship.concept.03.bergungswerft` | U | Reines Bergungsschiff (keine Bau-/Reparaturwerft) | Kurzer Rumpf, überdimensionierte Bugzange | Rost und Orange | Magnetklauen-Paar, Heck-Schrottbunker | `T0` Oberdeck, `U0–U3` Zange/Schultern |

### 2.3 Jäger und Aufklärer

| ID | Fam. | Archetyp | Silhouette | Farbe | Signatur | Hardpoints |
|---|---|---|---|---|---|---|
| `ship.concept.04.sturmpfeil` | B | Jagdbomber | Breiter Schulteransatz, negativ gepfeilte Stummelflügel | Olive, rote Nasenkante | Gedrungene Bombenschultern mit Raketenmulden | `F0–F1` Bug-Wangen, `M0–M1` Flügelwurzeln |
| `ship.concept.05.pfeil` | U | Röhrenjäger mit Außenholmen | Zentrale Röhre, zwei weit außen hängende Triebwerksholme | Weiß mit blauen Streifen | Ring-Canopy, V-Leitwerk | `F0–F1` an der Nasenspitze |
| `ship.concept.06.spaehpfeil` | G | Langstrecken-Aufklärer | Kurze Schale, ein einziger Riesenantrieb | Perlweiß und Violett | Sichelförmige Winglets, ein Auge als Sensor | `F0` Nase, `U0–U1` Flügelpods |

### 2.4 Händler und Versorger

| ID | Fam. | Archetyp | Silhouette | Farbe | Signatur | Hardpoints |
|---|---|---|---|---|---|---|
| `ship.concept.07.karawane` | U | Schwerlast-Zug | Drei gegliederte Sektionen mit Gelenkringen | Sandfarben, rote Spanten | Heck-Quad-Antrieb und Gelenkkupplungen | `T0–T1` Bug/Heck, `U0–U5` seitlich |
| `ship.concept.08.kontor` | U | Küstenfrachter-Schlepper | Tiefes Arbeitsdeck, hohes Heck mit Brückenturm | Dunkelblau, Hellgelb | Kranausleger über zwei Containerbuchten | `T0` Brückendach, `U0–U1` Buchten |
| `ship.concept.09.kurier` | G | Schneller Kuriergleiter | Flacher Pfeil mit zwei sehr großen Gondeln | Weiß, smaragdgrün | Tresor-Pod unter dem Rumpf, Gondeln mit Leuchtring | `T0` hinter Cockpit, `U0` Bauchpod |

### 2.5 Forschung, Bergbau, Gas

| ID | Fam. | Archetyp | Silhouette | Farbe | Signatur | Hardpoints |
|---|---|---|---|---|---|---|
| `ship.concept.10.vermessungsstern` | G | Kartografierschiff | Asymmetrisch, langer Dorsal-Querbalken | Perlweiß, Utility-Blau | Rotierende Messkränze | `T0`, `U0–U3` |
| `ship.concept.11.schuerfer` | U | Erz-Katamaran | Zwei Rümpfe, Einzugskanal dazwischen | Rost, Orange | Staubschild, Silo-Heck | `U0–U2` um den Einzug, `T0` Heck |
| `ship.concept.12.gassammler` | G | Ram-Scoop-Schlepper | Breiter Trichter, dahinter drei Tanks | Weiß, violette Verdichterringe | Leuchtende Einlassringe | `U0–U2` Scoop-Kragen, `T0` Heck |

### 2.6 Multiklassen

| ID | Fam. | Archetyp | Silhouette | Farbe | Signatur | Hardpoints |
|---|---|---|---|---|---|---|
| `ship.concept.13.wechselwerk` | B | Doppel-Holm-Rahmen | Zwei parallele Waffenholme, offene Mitte (Hülle bleibt geschlossen) | Stahlgrau, Warnrot | Vier gleiche Wechselbuchten in den Holmen | `E0–E3` |
| `ship.concept.14.allrounder` | U | Modul-Frachter | Kielrumpf mit drei Kassetten | Wechselnde Panelfarben | Die Kassettenfarben unterscheiden sich bewusst | `F0`, `T0`, `U0–U2` |

### 2.7 Fregatten, Korvetten, Kanonenboote

| ID | Fam. | Archetyp | Silhouette | Farbe | Signatur | Hardpoints |
|---|---|---|---|---|---|---|
| `ship.concept.15.dauerwache` | B | Langstrecken-Fregatte | Langer Pfeil, Mittelbau breiter | Olive, Grau | Drei Heckdüsen im Dreieck | `F0–F1`, `T0–T1`, `U0–U2` |
| `ship.concept.16.tiefenjaeger` | G | Ventraler Kiel-Jäger | Schlanke Spindel mit tiefem Kiel | Dunkelblau, Smaragd | Kielflosse als Waffenträger | `F0–F1`, `M0–M1`, `T0`, `U0–U1` |
| `ship.concept.17.konvoischild` | B | Radar-Eskorte | Breite Schultern, Radarpyramide | Grau, Rot | Achteckiger Radar-Aufbau | `M0–M1`, `T0–T1`, `U0–U1` |
| `ship.concept.18.kuestenschwarm` | U | Schnellboot | Kurzer breiter Keil, Seitenwangen | Rost, Blau | Zusammengewürfelte Raketenkästen | `M0–M3`, `T0`, `U0` |
| `ship.concept.19.kuestenspeer` | U | Zweisitzer-Speer | Sehr lange schmale Nase, Canards | Weiß, Gelb | Lange Zweisitzer-Canopy | `F0–F1`, `T0`, `U0` |
| `ship.concept.20.tarnessel` | G | Facetten-Stealth | Flaches Dreieck ohne Flossen | Anthrazit, Violett | Knickschott-Facetten, Triebwerke versenkt | `F0`, `T0`, `U0–U1` |
| `ship.concept.21.glaskanne` | B | Gabel-Waffenträger | Doppelter Waffenholm um kleinen Cockpit-Kern | Grau, Orange | Große Radiatorflügel | `F0–F3`, `M0–M1`, `T0` |
| `ship.concept.22.salve` | B | Raketenbatterie | Fächer-Pfeilspitze | Olive, Rot | 3×2 gestaffelte Raketenbuchten | `T0`, `M0–M5` |

### 2.8 Tanker, Träger, Zerstörer

| ID | Fam. | Archetyp | Silhouette | Farbe | Signatur | Hardpoints |
|---|---|---|---|---|---|---|
| `ship.concept.23.aussenpostentank` | U | Depot-Tanker | Drei dicke Fässer, Quer-Spanten | Gelb, Rost | Spannbänder, Transferbuchten | `T0–T1`, `U0–U5` |
| `ship.concept.24.tanker` | B | Flotten-Versorger | Schmale Pfeil-Wirbelsäule, zwei lange Tanks | Grau, Orange | Tankröhren seitlich der Wirbelsäule | `T0–T1`, `U0–U3` |
| `ship.concept.25.kronentraeger` | B | Flugdeck-Träger | Breites Pfeildeck, Insel rechts | Olive, Orange-Randlinien | Dreiachsige Hangartore, Heck-Lifts | `T0–T3`, `U0–U7` |
| `ship.concept.26.landungsfalke` | B | Sturm-Dockträger | Hoher Keil mit Bug-Rampe | Wüstengrau, Rot | Zweiflügelige Bug-Schleuse | `T0–T1`, `U0–U5` |
| `ship.concept.27.luftschild` | G | Flächen-Luftabwehr | Lange Plattform, Radom-Pyramide | Perlweiß, Violett | Leuchtendes Phased-Array | `F0–F1`, `T0–T1`, `M0–M3`, `U0–U1` |
| `ship.concept.28.sturmgeleit` | B | Breitkeil-Angreifer | Doppelter Keil, terrassierte Batterien | Dunkelgrau, Rot | Vier Bug-Batterien in 2×2 | `F0–F3`, `M0–M1`, `T0–T1`, `U0–U1` |

### 2.9 Minenabwehr

| ID | Fam. | Archetyp | Silhouette | Farbe | Signatur | Hardpoints |
|---|---|---|---|---|---|---|
| `ship.concept.29.minengeleit` | B | Räum-Pflug | Breiter Bugpflug, vorgesetzte Schultern | Olive, Gelb | Gepanzerter Räumschild | `T0–T1`, `U0–U3` |
| `ship.concept.30.minenjaeger` | G | Präzisions-Katamaran | Schmaler Doppelbug, tiefe Optikwanne | Weiß, Smaragd | Rautenförmiger Sensorbug | `T0`, `U0–U3` |

## 3. Vertical Slice und erste Modelle

Die neuen Regeln werden in kleinen Schritten geprüft:

1. **`ship.m2.scout` (G) als erster Pilot:** Scout mit integrierter Cockpit-Rettungskapsel; dieselbe Kapsel wird zusätzlich als eigenständiges Review-/Schnittstellenasset mit eigenen LODs und Kollision gebaut. Das ist **keine zweite extern am Scout montierte Kapsel**. Nachweise für angedockten und getrennten Hüllenzustand gehören zum Scout.
2. **`ship.m2.hauler` (U)** als Referenz für Zivil- und Arbeitsschiffe.
3. **`ship.concept.04.sturmpfeil` (B)** als Referenz für die Kampfschiffe.

Vor einem Flottenrollout folgen ein Großkampfschiff und eine reale Bevy-/A15-Messung von Draw Calls, Framezeit, Speicher und LOD-Wechseln. Erst nach visueller und technischer Freigabe folgen die übrigen Designs.

## 4. Offene Entscheidungen

- Familie G wirkt am stärksten wie Fremdtechnik. Soll sie als eigene Fraktion auftreten oder nur als Zivil-Hightech?
- Farbvarianten pro Fraktion laut `design.md` Abschnitt 11, Punkt 3 bleiben offen.
- Die gerundeten Formen der Familie G müssen auf den Low-End-Budgets geprüft werden (mehr Dreiecke pro Silhouette).
- Atlasgröße, Texeldichte und tatsächliche Draw Calls werden am Scout-Piloten und auf dem A15 gemessen.
- Kapsel-Trennrichtung, Trenn- und Bergungsmechanik bleiben offen; der visuelle Scout-Pilot implementiert keine Spielmechanik.

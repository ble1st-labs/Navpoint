# Funktionsprüfung je Schiff (Phase B)

Stand: Branch `devel`. Geprüft wurde jede der 26 fliegbaren Klassen in Schleifen über alle Klassen, ohne Stichproben.

## Legende

| Zeichen | Bedeutung |
|---|---|
| T | geprüft (Test), ohne Fenster |
| TS | geprüft (Test) und gesehen (im gerenderten Bild der App) |
| N | nicht geprüft |
| F | Fehler offen |
| – | hat das Schiff nicht |

Zahlen in Klammern sind Anzahl beziehungsweise Anteil. Fußnoten stehen unter den Tabellen.

Die Tests:

- `crates/simulation/tests/ship_verification.rs`: Regeln der Simulation
- `crates/game/src/ship_presentation_tests.rs`: Darstellung in der App ohne Fenster
- `crates/game/src/armory.rs` (`the_docked_buttons_work_on_every_place_of_every_ship`): Bewaffnungsfeld
- `crates/persistence/tests/fleet.rs`: Speichern und Laden

## Waffen

| Schiff | Turm montieren und feuern | Turm drehen | Freier Feuerbogen (schwächster Turm) | Feste Waffen und Werfer | Punktverteidigung | Bewaffnungsfeld |
|---|---|---|---|---|---|---|
| Lotse | TS (1) | T | T (95 %) | T (1) | T¹ | T |
| Kompass | TS (1) | T | T (100 %) | T (2) | T | T |
| Meridian | TS (2) | T | T (71 %) | T (1) | T | T |
| Passat | T (2) | T | T (100 %) | T (2) | T | T |
| Horizont | TS (5) | T | T (100 %) | T (2) | T | T |
| Depesche | T (1) | T | T (100 %) | – | T¹ | T |
| Kogge | T (2) | T | T (98 %) | – | T | T |
| Holk | T (4) | T | T (88 %) | T (2) | T | T |
| Galeone | T (4) | T | T (97 %) | – | T | T |
| Maulwurf | T (1) | T | T (100 %) | T (1) | T¹ | T |
| Dachs | T (2) | T | T (91 %) | – | T | T |
| Sperber | – | – | – | T (2) | – | T |
| Hornisse | TS (1) | T | T (100 %) | T (6) | T | T |
| Seeadler | TS (8) | T | T (100 %) | T (4) | T | TS |
| Horst | TS (8) | T | T (94 %) | – | T | TS |
| Amboss | TS (2) | T | T (100 %) | – | T | T |
| Zisterne | TS (4) | T | T (98 %) | – | T | T |
| Schwalbe | T (1) | T | T (100 %) | – | T¹ | T |
| Kranich | T (2) | T | T (100 %) | – | T | T |
| Albatros | T (4) | T | T (100 %) | – | T | T |
| Storch | T (1) | T | T (100 %) | – | T¹ | T |
| Biber | T (2) | T | T (100 %) | – | T | T |
| Habicht | T (1) | T | T (100 %) | T (2) | T¹ | T |
| Pelikan | T (2) | T | T (100 %) | – | T | T |
| Libelle | T (1) | T | T (100 %) | – | T¹ | T |
| Polier | TS (2) | T⁶ | T (92 %) | – | T | T |

- **Montieren und feuern:** Jede Waffe, die eine Fassung annimmt, wird montiert und wieder abgenommen. Geschossen wird aus jeder Fassung mit je einer Waffe pro Familie, Größe und Drehbarkeit; beim Bergbaulaser zählt das abgebaute Erz.
- **Drehen:** Ziel vorn, hinten und auf beiden Seiten, soweit der eigene Rumpf die Richtung frei lässt (Erhöhung 25°, mindestens zwei Seiten je Turm).
- **Freier Feuerbogen:** Anteil der Richtungen (36 Gierwinkel, Erhöhung 0/10/25/45/60°), die die Verdeckungsboxen des eigenen Rumpfs nicht versperren. Das ist eine Stichprobe von Richtungen auf groben Boxen, nicht auf dem Mesh. Keine feste Waffe ist nach vorn verdeckt.
- ⁶ Die Türme des Polier sind reine Punktverteidigung; gedreht haben sie nur auf anfliegende Raketen, nicht gezielt nach allen vier Seiten.
- ¹ Das Schiff nimmt nur kleine Punktverteidigung. Sie zerstört eine Standard-Lenkrakete (7 Rumpf) mit einem Treffer, bevor sie einschlägt (Bedingungen unten).

## Fracht, Rettung, Täuschkörper, Drohnen

| Schiff | Rumpf und Container laden (Containerzahl) | Abwerfen und einziehen | Umschlag an Station und Frachtterminal | Kapseln (Zahl, Art) | Auswurf bei Zerstörung | Bergung | Täuschkörper (Werfer) | Drohnenklappen (Zahl) |
|---|---|---|---|---|---|---|---|---|
| Lotse | T (1) | T | T | T (1, Cockpit) | T | T | T (2) | – |
| Kompass | T (2) | T | T | T (1, Cockpit) | T | T (verweigert) | T (2) | – |
| Meridian | T (2) | T | T | T (2, Kapsel) | T | T (verweigert) | T (2) | N³ (2) |
| Passat | T (2) | T | T | T (2, Kapsel) | T | T (verweigert) | T (2) | N³ (2) |
| Horizont | T (2) | T | T | T (4, Kapsel) | T | T (verweigert) | T (4) | N³ (4) |
| Depesche | T (1) | T | T | T (1, Cockpit) | T | T (verweigert) | T (2) | – |
| Kogge | T (4) | T | T | T (2, Kapsel) | T | T (verweigert) | T (2) | N³ (2) |
| Holk | T (6) | T | T | T (2, Kapsel) | T | T (verweigert) | T (4) | N³ (4) |
| Galeone | T (10) | T | T | T (4, Kapsel) | T | T (verweigert) | T (4) | N³ (4) |
| Maulwurf | T (1) | T | T | T (1, Cockpit) | T | T (verweigert) | T (2) | N³ (1) |
| Dachs | T (2) | T | T | T (2, Kapsel) | T | T (verweigert) | T (2) | N³ (3) |
| Sperber | T (1) | T | T | T (1, Cockpit) | T | T (verweigert) | T (2) | – |
| Hornisse | T (1) | T | T | T (1, Cockpit) | T | T (verweigert) | T (2) | – |
| Seeadler | T (2) | T | T | T (6, Kapsel) | T | T (verweigert) | T (4) | N³ (6) |
| Horst | T (4) | T | T | T (8, Kapsel) | T | T (verweigert) | T (4) | N³ (12) |
| Amboss | T (4) | T | T | T (2, Kapsel) | T | T (verweigert) | T (4) | N³ (8) |
| Zisterne | T (4) | T | T | T (4, Kapsel) | T | T (verweigert) | T (4) | N³ (2) |
| Schwalbe | T (1) | T | T | T (1, Cockpit) | T | T (verweigert) | T (2) | – |
| Kranich | T (2) | T | T | T (2, Kapsel) | T | T (verweigert) | T (2) | N³ (1) |
| Albatros | T (2) | T | T | T (6, Kapsel) | T | T (verweigert) | T (4) | N³ (4) |
| Storch | T (1) | T | T | T (1, Cockpit) | T | T (verweigert) | T (2) | N³ (1) |
| Biber | T (2) | T | T | T (1, Kapsel) | T | T (verweigert) | T (2) | N³ (4) |
| Habicht | T (1) | T | T | T (1, Cockpit) | T | T (verweigert) | T (2) | – |
| Pelikan | T (2) | T | T | T (2, Kapsel) | T | T (verweigert) | T (2) | – |
| Libelle | T (1) | T | T | T (1, Cockpit) | T | T (verweigert) | T (2) | – |
| Polier | T (8) | T | T | T (6, Kapsel) | T | T (verweigert) | T (4) | N³ (16) |

- **Kapseln:** Die Simulation kennt je Schiff einen Auswurf; Zahl und Art sind Darstellung und im App-Test geprüft. Es gibt keinen Knopf, mit dem der Spieler im Sektor von Hand auswirft.
- **Bergung:** Nur der Lotse birgt Kapseln; alle anderen verweigern den Befehl (so im Test festgehalten).
- ³ Es gibt keine Drohnenmechanik; die Klappen öffnen nur im Modellviewer. Geprüft ist nur, dass das Sektormodell sie bekommt.

## Ausrüstung, Docking, Sonstiges

| Schiff | U-Plätze (Zahl) | Scanner | Docking: an jeder Dock-Art hin und zurück | Keine Überschneidung an Kai und Bucht | Kopplung als Gast und Gastgeber | Fahrwerk | Schild | Speichern und Laden | Modell in der App |
|---|---|---|---|---|---|---|---|---|---|
| Lotse | T (1) | T⁴ | T | N⁵ | T | TS | T | T | TS |
| Kompass | T (1) | T⁴ | T | N⁵ | T | TS | T | T | TS |
| Meridian | T (3) | T⁴ | T | T | T | T | T | T | TS |
| Passat | T (1) | T⁴ | T | T | T | T | T | T | TS |
| Horizont | T (3) | T⁴ | T | T | T | T | T | T | TS |
| Depesche | T (1) | T⁴ | T | N⁵ | T | T | T | T | TS |
| Kogge | T (2) | T⁴ | T | T | T | T | T | T | TS |
| Holk | T (2) | T⁴ | T | T | T | T | T | T | TS |
| Galeone | T (6) | T⁴ | T | T | T | T | T | T | TS |
| Maulwurf | T (1) | T⁴ | T | N⁵ | T | T | T | T | TS |
| Dachs | T (3) | T⁴ | T | T | T | T | T | T | TS |
| Sperber | T (1) | T⁴ | T | N⁵ | T | TS | T | T | TS |
| Hornisse | T (1) | T⁴ | T | N⁵ | T | T | T | T | TS |
| Seeadler | T (2) | T⁴ | T | T | T | T | T | T | TS |
| Horst | T (8) | T⁴ | T | T | T | T | T | T | TS |
| Amboss | T (4) | T⁴ | T | T | T | T | T | T | TS |
| Zisterne | T (4) | T⁴ | T | T | T | T | T | T | TS |
| Schwalbe | T (1) | T⁴ | T | N⁵ | T | TS | T | T | TS |
| Kranich | T (1) | T⁴ | T | T | T | T | T | T | TS |
| Albatros | T (2) | T⁴ | T | T | T | T | T | T | TS |
| Storch | T (1) | T⁴ | T | N⁵ | T | T | T | T | TS |
| Biber | T (2) | T⁴ | T | T | T | T | T | T | TS |
| Habicht | T (1) | T⁴ | T | N⁵ | T | T | T | T | TS |
| Pelikan | T (1) | T⁴ | T | T | T | T | T | T | TS |
| Libelle | T (1) | T⁴ | T | N⁵ | T | T | T | T | TS |
| Polier | T (6) | T⁴ | T | T | T | T | T | T | TS |

- **U-Plätze:** Belegen und Leeren nur angedockt. Nur der Schildverstärker ändert Werte; die übrigen Module haben noch keine Wirkung.
- ⁴ Geprüft ist nur, dass es eine Reichweite größer null gibt und das HUD sie anzeigt.
- **Docking:** Alle 25 Dock-Arten einschließlich Werft und Amboss. Geflogen wird ein Liegeplatz je Art; kleine Schiffe nehmen die Bucht, größere den Kai.
- **Überschneidung:** Statisch für alle Liegeplätze aller Stationen, Rumpfboxen samt Containern gegen die Kollisionsboxen der Station (nicht gegen das gerenderte Mesh). Die Buchten des Amboss liegen in einer groben Box.
- ⁵ Für diese Schiffe gilt am Amboss nur: ein Anflug geflogen, Außenmaße passen in die Deckbucht. Eine Überschneidung mit dem Amboss-Modell ist nicht geprüft. Alle übrigen Stationen sind geprüft.
- **Fahrwerk:** Der Test prüft Zahl der Beine am Modell. Das Aus- und Einfahren prüfen die vorhandenen Tests am Lotsen, nicht je Schiff.
- **Speichern und Laden:** Klasse, Module, Ausrüstung, Rumpf, Fracht und Container. Der Schildstand wird mitgespeichert ([persistence.md](persistence.md) §3.16).
- **Modell in der App:** Modell, Fassungen, Container, Kapseln, Klappen, Beine, Düsen, Schildblase, Projektoren und Hangartore, für das per Code gesetzte Spielerschiff, für einen Klassenwechsel und für `spawn_ship_with_class`. Die GLB-Szenen werden in diesem Test nicht dekodiert; dafür steht das gerenderte Bild.

## Gefundene und behobene Fehler

1. Ein mit `spawn_ship_with_class` gesetztes Schiff, das weder Spieler noch NPC ist, bekam kein Modell, keine Türme und keine Container.
2. Wechselte die Klasse eines schon dargestellten Schiffs, behielt es altes Modell, Kapseln, Fahrwerk und Fassungen.
3. Der Dachs bekam in der App keine Rettungskapseln: Sein Rumpf hängt eine Ebene tiefer unter dem LOD-Modell.
4. Kamera, Bewaffnungsfeld und Frachtanzeige konnten einem anderen Schiff mit Spielermarke folgen als dem gesteuerten.

## Balance-Änderungen

Freigegeben und geprüft (Test):

- **Deck-Türme** (auch Seitenfassungen und drehbare Werfer) zielen bis 10° unter ihre Montageebene, vorher 0°. Der eigene Rumpf verdeckt weiterhin; über alle Schiffe bleiben 740 freie Richtungen bei −9° (36 Gierwinkel je Fassung). Am Lotsen ist ein Schuss unter die Ebene geflogen. Bauchtürme hat kein Schiff, Stationstürme sind unverändert.
- **Punktverteidigung**, Schaden S · M · L: Grundform und Laser 4 · 7 · 12 → 7 · 10 · 14, Flak 6 · 11 · 18 → 11 · 16 · 22, Nahwächter 3 · 6 · 10 → 7 · 10 · 14. Die Grundform jeder Größe fängt an jedem Turm, der sie nimmt, eine vorbeifliegende Rakete ab.
- **Drehrate der Punktverteidigung:** mindestens 6 rad/s an jeder drehbaren Fassung, vorher die der Fassung (S 2,0, M 1,5, L 1,0, XL 0,8, XXL 0,7). Andere Waffen sind unverändert.
- **Kleine Punktverteidigung** gegen Lenkraketen S, M, L (1146 Anflüge, alle vier Varianten): geladen, Turm nach vorn; Start von vorn, von der Seite und von achtern aus 900 u, Erhöhung 25°, nur Richtungen, die der Rumpf am Turm frei lässt. Keine Rakete erreicht den Schild. Ausgenommen ist der Nahwächter am Amboss (offene Punkte).
- **M-Schiffe von achtern:** Punktverteidigung jeder Größe und Variante, die eine Fassung nimmt, stoppt eine S-Lenkrakete aus 900 u (126 Anflüge, gleiche Ausnahme am Bugturm des Amboss).
- **Amboss:** 4 Täuschkörperwerfer wie am Modell, Magazin 64 (vorher 2 und 32).

## Offene Punkte

Nicht geändert, weil es Balance- oder Entwurfsentscheidungen sind.

- Türme treffen nichts über rund 63° (Erhöhung bis 1,1 rad).
- Amboss: Der Nahwächter reicht halb so weit. Am Heckturm (S) trifft eine Rakete von vorn und am Bugturm (S und M) eine von achtern das andere Rumpfende, bevor sie in Reichweite ist.
- Der Dichtschwarm (8 Rumpf) ist nur noch für die kleine Punktverteidigung schwerer abzufangen; M und L zerstören ihn mit einem Schuss, L auch den Torpedo (14).
- Die Turmmodelle senken jetzt das Rohr bis 10°; ob es dabei in den Rumpf ragt, ist nicht im Bild geprüft.
- Die äußere feste Fassung des Kompass liegt rund 0,9 neben dem Rumpf; eine kleine Waffe reicht 0,76 weit. Das ergibt einen schmalen Spalt (gerechnet, nicht im Bild geprüft).
- Die Standardausrüstung des Holk hat keine Waffen.
- Lange Schiffe (Horst, Seeadler) müssen am Frachtterminal genau stehen, sonst treiben abgegebene Container aus dem Fangfeld.
- Zusätzliche Schiffe neben dem Spielerschiff übernimmt das Laden in der App nicht.
- Täuschkörper-Taste: Sie startet bei allen Schiffen mit Spielermarke.
- Das HUD schneidet bei vielen Fassungen die Debugliste ab.

## Gesehen

Alle 26 Modelle wurden in der App gerendert. Türme waren auf Lotse, Kompass, Hornisse, Amboss, Horst, Meridian, Polier, Zisterne, Horizont und Seeadler zu erkennen, das ausgefahrene Fahrwerk auf Lotse, Kompass, Sperber und Schwalbe, das Bewaffnungsfeld bei Horst (8 Fassungen) und Seeadler (12 Fassungen). Feste Bugwaffen der großen Schiffe sind im Verhältnis zum Rumpf so klein, dass ihr Bild wenig aussagt. Kapselauswurf, Containerabwurf, Docken, Kopplung und Waffenfeuer wurden nicht im Bild geprüft. Nichts wurde auf einem Android-Gerät geprüft.

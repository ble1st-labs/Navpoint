# Findings: Design-Bewertung der Previews (Sonnet)

- **Datum:** 2026-12-28
- **Geprüft:** `assets/previews/` (928 PNGs, 640×480; 33 Schiffe mit je 18 Ansichten, 9 Escape-Capsule-Varianten, 6 Referenz-, ca. 50 Waffenbilder).
- **Methode:** Sichtung per Kontaktbögen. Alle 33 Schiffe als `three_quarter`, 16 `bottom`-Ansichten, 12 `top`-Ansichten, 24 Waffen, dazu Einzelbilder (`close_top`, `capsule_closeup`). Nicht jedes der 928 Bilder wurde einzeln angesehen.
- **Maßstab:** [design.md](design.md). Die Bewertung ist eine visuelle Einschätzung, keine Messung. Es gibt keine Prüfung von Hardpoint-Koordinaten, Dreiecksbudgets oder Manifesten. Die Modelle bleiben `concept`/`graybox`.

## Gesamturteil

| Frage | Ergebnis |
|---|---|
| Sehen die Modelle vernünftig aus? | **Teilweise.** Als Graybox/Low-Poly-Concepts sind sie sauber gerendert. Die Klassen sind meist gut unterscheidbar, und die Waffenfamilien sind überzeugend. Für „finale“ Assets reicht es noch nicht, weil Farbgebung, Brücken und mehrere Großschiff-Silhouetten fehlen. |
| Wird design.md gefolgt? | **Überwiegend bei Struktur und Geometrie, deutlich nicht bei Farbe und Stil.** Pfeilform, geschlossene Hüllen, freie Unterseite und Rücken-Türme sind weitgehend umgesetzt. Farbpalette, „zurückhaltend/utilitarian“, Brücken-Proportion und Rettungskapsel-Form weichen ab. |

## Was gut aussieht und design.md folgt

1. **Geschlossene Außenhüllen.** Kein Schiff ist ein offenes Gitter- oder Skelettkonzept. Das gilt auch für die Werft-, Bergungs- und Katamaranschiffe.
2. **Klassenlesbarkeit.** Jäger und Corvetten sind klare Pfeile/Deltas (Pfeil, Spähpfeil, Sturmpfeil, Küstenspeer, Tarnessel). Fregatten, Tanker und Karawane sind gestreckt, die Träger sind lange Deck-Silhouetten. Die Silhouetten wirken in der Gesamtübersicht unterscheidbar.
3. **Freie, flache Unterseite.** In den `bottom`-Ansichten (Kronenträger, Werft, Bergung, Küstenspeer, Luftschild, Sturmpfeil, Tiefenjäger, Glaskanne, Hauler, Schürfer u. a.) ragen keine Türme oder Kiele heraus. Das entspricht der Landefähigkeits-Regel. Bei Sturmpfeil und Küstenspeer sind die Flügel flach.
4. **Türme auf dem Rücken, mittig.** Auf den Draufsichten sitzen die Türme auf `+Y`. Kleine Schiffe zeigen sie mittig, bei Hauler und Frachtern liegen sie in einer Reihe. Es gibt keine sichtbaren Turmhügel.
5. **Cockpits bei Kleinschiffen.** Scout, Pfeil, Spähpfeil, Sturmpfeil und Kurier haben eine Bubble-Canopy auf dem Rücken. Die Canopy ist opak und getönt, ohne Transparenz, wie vorgegeben.
6. **Waffenfamilien (S/M/L).** Die Bauformen wechseln sichtbar zwischen den Größen. Dazu gehören der Gabel-Wiegenturm, die Rail-Kanone mit Mündungsbremse, der Radom-CIWS, die Raketen-Wiegen und der Mining-Beam mit Hazard-Orange-Bügel. Das folgt der Regel „nicht nur Läufe hochzählen“. Es gibt keine Gitterstäbe, und die Mining-Waffen tragen die vorgegebene Hazard-Orange-Akzentfarbe.
7. **Render-Qualität.** Beleuchtung und Hintergrund sind neutral und konsistent (dunkler Weltraum, weiches Key-Licht). Die Silhouetten heben sich gut ab, und es gibt eine einheitliche Ansichtenserie samt Debug-Ansichten.

## Abweichungen und Probleme

### A. Farbgebung widerspricht Abschnitt 2.2 und 2.1 („nicht Neon, zurückhaltend“) – hoch

- Viele Schiffe haben große, gesättigte Flächen außerhalb der Palette (Gunmetal, Dark Steel, Olive, Sand, Warm Grey):
  - **Werft/Reparaturwerft:** kräftiges Gelb.
  - **Vermessungsstern:** komplett Blau.
  - **Kurier und Küstenspeer:** Weiß und Lila.
  - **Karawane, Außenpostentank, Landungsfalke:** Rotbraun, Kupfer und Ocker.
  - **Pfeil und Spähpfeil:** weiß-lila mit Cyan-Ringen.
- Die Palette gibt Fraktionsfarben nur als Lackpanels, Streifen und Beschriftungen vor. Hier ist die ganze Hülle umgefärbt, was die Vorgabe „nicht für jede Fraktion neu modellieren / nur Panels“ praktisch umgeht.
- Neon-artige Cyan-Akzente an Triebwerken und Flanken, etwa Küstenspeer und Spähpfeil, sind kräftig und wirken wie „Sci-Fi-Neon“. Das widerspricht „Emissive nur funktional und klein“.
- Das wirkt eher wie ein buntes Spielzeug-Low-Poly als wie industrielle Militärtechnik. Die gedeckten Schiffe (Kronenträger, Konvoischild, Minenjäger, Sturmgeleit, Tarnessel) treffen den Ton deutlich besser.

### B. Brücken auf Großschiffen zu klein bzw. nicht erkennbar – hoch

- design.md verlangt für alle Schiffe ab Korvette „vergrößerte, mehrstufige, fest integrierte Kommandobrücken“ (Panoramavisier, Nocken, Sensorleiste).
- Zu sehen sind meist kleine dunkle Quader oder flache Aufsätze, etwa bei Dauerwache, Konvoischild, Luftschild, Tanker, Kontor und Karawane. Sie sind weder mehrstufig noch als Brücke von Weitem erkennbar. Nur beim Kronenträger (Insel) und teils beim Sturmgeleit ist ein Aufbau lesbar.

### C. Viele Großschiffe bleiben „Rechteckklötze“ – mittel bis hoch

- design.md verbietet unbearbeitete Rechteckklötze bei Hauler und Händlern. Stark blockhaft und kantig sind Kontor, Karawane, Außenpostentank, Tanker, Werft, Reparaturwerft, Landungsfalke und Hauler. Die Hülle ist oft ein lang gezogener Quader mit abgeschrägtem Bug und darauf liegenden Streifen oder Kästen.
- Die Pfeilspitze ist an manchen Schiffen nur ein abgeflachter Bug. Das gilt auch für Standard und Konvoischild.
- Positiv: Kontor und Karawane bekommen durch den Frachtbezug Charakter, die Hülle ist aber noch wenig „strömungsgeglättet“.

### D. Rettungskapseln – mittel

- Die Capsule-Closeups zeigen ein **ovales, abgerundetes Kissen** mit zwei dunklen Gurten und einem achteckigen Fenster. design.md fordert eine **konisch-oktogonale** Kapsel im Escape-Pod-Stil (nur das Kleinschiff-Cockpit ist selbst die Kapsel).
- Die Kapsel liegt zudem oft **sichtbar auf der Rumpfoberfläche** (Kronenträger: auf dem Deck, Kontor: auf dem Rumpf) und wirkt aufgesetzt. Gefordert ist „bündig in den Rumpf integriert, abseits der Brücke“. Die Aufnahme ist nicht sichtbar vertieft.

### E. Flächige Details wirken aufgesetzt – mittel

- Hardpoints und Turm-Sockel erscheinen als einzelne dunkle Quader oder Kreise auf der Hülle statt als eingelassene Aufnahmen mit umlaufenden Paneelen und Lagerkränzen (Abschnitt 4.2). Das gilt bei Hauler, Dauerwache, Tanker und den Werften, am Rücken deutlich sichtbar.
- Die Hüllen bestehen überwiegend aus **glatten Flächen mit wenig Panel- oder Verschleißdetail**. Das passt zum Graybox-Status, nicht zu „Trimsheet, Normal Map, Decals“. Ob Normal Maps oder ORM verwendet werden, ist nicht erkennbar. Flächen wirken flach schattiert, mit leichtem Rauschen nur bei hellen Schiffen.
- Der Kronenträger hat gut lesbare Flugdeck-Markierungen. Auf der Top-Ansicht fehlen aber Aufzüge und Fangsysteme, und es gibt keine Hangaröffnungen.

### F. Einzelbeobachtungen – gering

- **Spähpfeil und Pfeil:** Die Düse sieht überdimensioniert aus (Spähpfeil: Einzeltriebwerk als lila Block mit Cyan-Rand). Das entspricht der Vorgabe „großes Einzel-Triebwerk“, wirkt aber grell.
- **Sturmpfeil:** Die Flügel sind weit seitlich und fast rechtwinklig gepfeilt. Die Silhouette ist stimmig, aber die Flügel wirken sehr flach und dünn.
- **Gassammler und Vermessungsstern:** Die Funktionsformen (Scoop, Querbalken) sind lesbar. Die Farbgebung (Weiß/Lila/Blau) ist aber zu glänzend.
- **Außenpostentank:** Die drei Tanks lesen sich gut. Die Außenhülle ist aber gelb-braun und eintönig, und die Transferbuchten sind nicht klar erkennbar.
- **Bergungsschiff:** Der Zangen-Bug ist ein klares Alleinstellungsmerkmal.
- **Waffen:** Der Cyan-Glow an den Mündungen ist recht groß (Fixed Pulse, Heavy Energy). „Klein, maskiert“ wäre konformer. Die schweren Waffen sind dagegen funktional und gut gelungen.

## Einschätzung je Gruppe

| Gruppe | Aussehen | design.md |
|---|---|---|
| Jäger (Sturmpfeil, Pfeil, Spähpfeil) | gut, klare Pfeil-Silhouetten | Form ok, Farbe zu grell |
| Corvetten (Küstenschwarm, Küstenspeer, Tarnessel) | Tarnessel stark, Rest ok | Form ok, Farbe teils daneben |
| Fregatten/Zerstörer (Dauerwache, Tiefenjäger, Konvoischild, Luftschild, Sturmgeleit) | überzeugend, militärisch | Brücken zu klein; sonst weitgehend konform |
| Träger (Kronenträger, Landungsfalke) | Kronenträger gut | Landungsfalke blockhaft, Sturmschleuse kaum lesbar |
| Werften (Bau, Reparatur, Bergung) | Rollen unterscheidbar, aber bunt | Geschlossene Hülle ja, Palette nein |
| Händler/Tanker/Hauler | funktional, aber klobig | Rechteckklotz-Verbot nur teilweise erfüllt |
| Scout/Standard/Schürfer | Scout gut, Standard schlicht | Kapsel und Brücke prüfen |
| Waffen | durchgehend gut | Familien/Bauformen konform, Glow groß |

## Empfehlungen (nach Priorität)

1. **Farbe auf die Palette zurückführen.** Gunmetal, Dark Steel, Olive oder Sand als Basis. Fraktionen und Rollen nur über Streifen und Panels. Gelb, Blau, Lila und Kupfer stark reduzieren, Cyan nur an Triebwerken und Sensoren.
2. **Brücken ab Korvette vergrößern** und stufen (Panoramavisier, Seitennocken, Sensorleiste), damit sie in der Fernansicht lesbar sind.
3. **Blockige Großschiffe überarbeiten.** Kontor, Karawane, Tanker, Hauler und Werften brauchen geglättete Bug- und Heckpartien, abgeschrägte Kanten und eine echte Pfeilform statt eines Quaders.
4. **Rettungskapseln auf konisch-oktogonale Form bringen** und bündig vertiefen. Die Aufnahme soll sichtbar sein.
5. **Hardpoints einlassen.** Umlaufende Paneele, Lagerkranz und vertiefte Rahmen statt aufgesetzter Quader.
6. **Emissive begrenzen** (Waffenmündungen, Triebwerksringe).
7. **Prüfen, ob die Previews das Zielbild sind.** Details wie Normal Map, Trimsheet und Verschleiß sind nicht erkennbar. Wenn die Previews den aktuellen Runtime-Stand zeigen, sollte `design.md` den Status weiter als `graybox` ausweisen und nicht als „folgt dem Design“.

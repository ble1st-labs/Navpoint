# MUZZLE-Ray V0 – reine Ray-/AABB-Geometrie

> **Status: IMPLEMENTIERUNGS-REVIEW GO – nur für die reine, headless Ray-/AABB-Geometrie V0 in den in §13 genannten Hashes.**
>
> Dies ist das enge Ray-Folgepaket zum unabhängig GO bewerteten TRS-V0. Swept ist nicht Bestandteil dieses Dokuments. Es gibt kein Gesamt-V0-, Produktiv-, Asset-, Save- oder `runtime_verified`-GO.
>
> Die zweite unabhängige Spec-Review bewertete ausschließlich diese Spezifikation als GO-Grundlage für eine später separat zu prüfende Implementierung. Ihre rationalen/algebraischen Proben und Komparator-Gegenproben liegen unter `/tmp/navpoint-ray-v0/review2/`; eine unveränderte Kopie der ursprünglichen Datei mit SHA-256 `a416f61c2d9ff0b47befbddda9dfc49d1f301647e59c2d515b1d84128999ffe8` liegt unter `/home/gerd/tmp/navpoint-ray-implementation/turret-muzzle-ray-v0.original.md`. Das Spec-GO allein war kein Implementierungsnachweis; Code, Tests, die F1-Korrektur und die neue unabhängige Implementierungsreview sind in §13 dokumentiert.

Grundlagen: [TRS-V0](turret-muzzle-contract-v0.md), [Ausführungsmatrix](turret-execution-matrix.md) und die unveränderte Legacy-Geometrie in `crates/simulation/src/weapon_geometry.rs`.

## 1. Verbindlicher Scope und Beweisgrenze

Ray V0 beantwortet ausschließlich diese Frage:

> Schneidet ein statischer Strahl, ausgehend von einer bereits ausgewerteten TRS-`MuzzlePose`, genau eine ausdrücklich übergebene world-space AABB innerhalb eines ausdrücklich übergebenen World-Unit-`t`-Intervalls – und mit welchem zertifizierten rohen und akzeptierten Intervall?

Alle Funktionen sind deterministisch und seiteneffektfrei: keine globalen Zustände, Caches, Innenmutabilität, ECS-Zugriffe oder I/O. Verbindlich ausgeschlossen sind:

- Swept, bewegte Owner, bewegte AABBs, Zeitintervalle und Projektilsegmente;
- Zielakquisition, Aim-Epochen, Delivery, Binding, Resolve und Schaden;
- ECS, `step`, Fixed-Update, Events und produktive No-Fire-Entscheidungen;
- Save/SQL, Viewer, Generator, Manifeste und reale Assets;
- Root-/Mount-Suche oder eine erneute TRS-Auswertung;
- Inflation, Self-Occlusion-Offsets, Mehrbox-Aggregation und Coverage;
- kontinuierliche Richtungsintervalle, Root-Zertifizierung und die 2.522-/72-Samples.

Die separate Root-Intervallzertifizierung bleibt systemisch **NO-GO**. Dieses Paket übernimmt weder deren Formeln noch deren Beweisansprüche. Ein rationaler Orakel-Punktquery für einen Strahl ist kein Root- oder Coverage-Zertifikat. Aus `Hit`, `Tangency`, `Miss` oder `Unresolved` folgen weder `runtime_verified` noch `Covered`, `Clear` oder eine produktive Schussfreigabe.

## 2. Datei-Allowlisten

### 2.1 Allowlist dieses Spezifikationsturms

- Ausschließlich durch diesen Writer geändert: `docs/turret-muzzle-ray-v0.md`.
- Temporäre Notizen und rationale/algebraische Proben dieses Korrekturturns: ausschließlich `/tmp/navpoint-ray-v0/review2-writer/`.

Durch diesen Writer werden keine anderen Repository-Dateien geändert. Insbesondere bleiben Bestands-Tests, Assertions, Goldens, `weapon_geometry.rs`, `turret_coverage.rs`, `turret_intervals.rs`, `lib.rs`, Assets und Statusdateien unverändert. Es finden keine Cargo-, Generator-, Asset- oder Save-Läufe und keine Commits statt.

### 2.2 Verbindliche Allowlist des separat beauftragten Implementierungspakets

| Datei | Verbindlicher, enger Umfang |
|---|---|
| `crates/simulation/src/muzzle_ray_v0.rs` | Neu: validierte Ray-Typen, private numerische Zertifikate und seiteneffektfreie Ray-/AABB-Anfrage nach diesem Dokument; keine ECS-, Step-, Save-, Viewer- oder Generatorzugriffe. |
| `crates/simulation/tests/muzzle_ray_v0.rs` | Neu: ausschließlich synthetische Fixtures und unabhängige rationale/algebraische Orakel ohne Produktionshelper; gerichtete f64-Intervalle nur als zusätzliche Endpoint-Prüfung. |
| `docs/turret-muzzle-ray-v0.md` | Nur Review-/Evidenzvermerke nach einer tatsächlichen späteren Prüfung; keine stille Änderung der normativen Regeln. |
| `crates/simulation/src/lib.rs` | Netto genau eine zusätzliche Zeile: `pub mod muzzle_ray_v0;`. Alle anderen Zeilen, einschließlich TRS und `step`, bleiben unverändert. |

Der Leitagent hat die Implementierung ausdrücklich auf diese Allowlist beschränkt. Ausdrücklich ausgeschlossen sind `weapon_geometry.rs`, `muzzle_contract_v0.rs`, `definitions.rs`, `turret_coverage.rs`, `turrets.rs`, `fire_control.rs`, `projectiles.rs`, alle Bestands-Testdateien, `STATUS.md`, `status-turret.md`, Cargo-Manifeste, Skripte, Generatoren und Assets. Neue Abhängigkeiten sind nicht vorgesehen; private Helper bleiben in der neuen Moduldatei. Das Ergebnis der tatsächlichen Implementierung und der neuen unabhängigen Review ist in §13 dokumentiert; es bleibt auf die reine Ray-V0-Geometrie begrenzt.

## 3. Eindeutiges Parametermodell

### 3.1 Öffentliche Bedeutung: normalisierte Richtung und World-Unit-`t`

Die öffentliche Parameterisierung ist ausschließlich:

```text
N = sqrt(dx² + dy² + dz²)       // exakte reelle Norm der f64-Eingabe d
u = d / N                       // mathematisch exakt normiert, ‖u‖ = 1
P(t) = origin + t * u           // origin und AABB in World Units
P(t) bleibt im akzeptierten Bereich für min_t <= t <= max_t
```

- `direction = d` ist bei der Konstruktion ein endlicher, dimensionsloser Nichtnullvektor und wird normiert. Er muss nicht bereits die Länge 1 haben.
- `origin`, `min_t`, `max_t` und alle AABB-Koordinaten sind `f64`/`DVec3` in World Units.
- `t`, `min_t`, `max_t` sowie alle öffentlichen rohen und akzeptierten Intervallendpunkte sind **World Units**, keine Fractions.
- Es gilt `0 <= min_t <= max_t`. `min_t == max_t` ist zulässig; `min_t > max_t` und negatives `min_t` sind Eingabefehler.
- Die mathematische Semantik behandelt jede endliche f64-Eingabe als ihren exakten binären Rationalwert. `N` und `u` können irrational sein und werden durch nach außen gerundete Intervalle zertifiziert.
- `Ray` besitzt private Felder. Die Implementierung darf den unnormalisierten Ausgangsvektor `d` und ein Normzertifikat intern behalten. Ein gerundeter normierter f64-Vektor darf nicht nachträglich als exakt normierte zweite Geometriequelle verwendet werden.

`Ray::from_muzzle` übergibt ausschließlich `pose.position` und `pose.direction` an denselben Konstruktor. Die bereits GO bewertete TRS-Root-/Owner-/Mount-/Knotenreihenfolge bleibt unverändert und wird hier nicht wiederholt oder neu definiert.

### 3.2 Robuste Normierung und abgeleitete Werte

Die Konstruktion verwendet max-komponenten Skalierung, nicht ein naïves `sqrt(dot(d,d))`:

```text
s = max(|dx|, |dy|, |dz|)
r_i = d_i / s
n = sqrt(rx² + ry² + rz²)
N = s * n
u_i = r_i / n
```

`s > 0`, `n`, `N` und alle `u_i` werden als nach außen gerichtete Intervalle berechnet. Sämtliche primären Ergebnisse, Normintervallgrenzen und normierten Richtungsintervallgrenzen müssen endlich sein; das Normintervall muss strikt positiv sein. Ein nicht strikt positives Normintervall ist `DerivedUnderflow`, sofern nicht bereits `DerivedOverflow` oder `NonFiniteDerived` vorliegt. Ein Überlauf der Norm ist auch dann `DerivedOverflow`, wenn sich ein normierter Vektor rechnerisch noch bilden ließe. Unterlauf wird ebenso explizit gemeldet.

`normalized_direction()` liefert Intervalle für `u`; es ist keine alternative, unzertifizierte Eingabeschnittstelle.

### 3.3 Interner Slab-Parameter – Umrechnung statt Vermischung

Für die Slab-Rechnung darf intern

```text
q = t / N       und damit       P = origin + q * d
```

verwendet werden. `q` ist nur ein privater Rechenparameter und niemals eine öffentliche Fraction oder ein World-Unit-`t`.

Die verbindliche Reihenfolge ist:

1. rohes `q`-Intervall aus den AABB-Slabs bestimmen;
2. seine Endpunkte mit `t = q * N` in World-Unit-`t` umrechnen;
3. erst danach mit `[min_t, max_t]` in World Units schneiden.

Ein direkter Vergleich von `q` mit `min_t`, `max_t`, `0.35` oder einer anderen World-Unit-Grenze ist verboten. Umgekehrt wird ein öffentlicher `t`-Endpunkt nur über `q = t / N`, also durch Division durch `N`, in den internen Parameter umgerechnet. Damit ist die verworfene Vermischung unnormalisierter Richtungsfractions mit World-Unit-Längen konstruktiv ausgeschlossen.

## 4. Verbindlicher Rückgabetyp

Die öffentlichen Namen und Varianten sind verbindlich; zusätzliche öffentliche APIs bedürfen einer Spezifikationsänderung. Private Darstellung und private Zertifikatshelper sind frei, solange die Semantik und Fehlerbehandlung eingehalten werden.

```text
pub struct Ray { /* private, validierte Darstellung */ }

pub struct WorldAabb {
    pub min: DVec3, // World Units
    pub max: DVec3, // World Units
}

pub struct CheckedF64 { /* private Darstellung */ }

impl CheckedF64 {
    pub fn lower(&self) -> f64;
    pub fn upper(&self) -> f64;
}

pub enum RayInterval {
    Empty,
    Point(CheckedF64),
    Span { enter: CheckedF64, exit: CheckedF64 },
}

pub enum StartPosition {
    Outside,
    Inside,
    Boundary,
}

pub struct RaySlab {
    pub raw: RayInterval,
    pub accepted: RayInterval,
    pub start: StartPosition,
}

pub enum RayOutcome {
    Hit(RaySlab),
    Miss(RaySlab),
    Tangency(RaySlab),
    Unresolved(UnresolvedReason),
}

pub enum UnresolvedReason {
    RawIntervalCertificate,
    AcceptedIntervalCertificate,
}

pub enum RayError {
    NonFiniteInput,
    ZeroDirection,
    InvalidTRange,
    InvalidAabb,
    DerivedOverflow,
    DerivedUnderflow,
    NonFiniteDerived,
    InvariantViolation,
}

impl Ray {
    pub fn new(
        origin: DVec3,
        direction: DVec3,
        min_t: f64,
        max_t: f64,
    ) -> Result<Self, RayError>;

    pub fn from_muzzle(
        pose: &MuzzlePose,
        min_t: f64,
        max_t: f64,
    ) -> Result<Self, RayError>;

    pub fn normalized_direction(&self) -> [CheckedF64; 3];
}

pub fn intersect_ray_aabb(
    ray: &Ray,
    aabb: &WorldAabb,
) -> Result<RayOutcome, RayError>;
```

`CheckedF64` umschließt den exakten reellen Wert mit endlichen `lower <= upper`. `Point` und `Span` beschreiben zusätzlich die **zertifizierte Kardinalität des exakten Intervalls**. Ein `Point`-Endpunkt darf deshalb ein nicht einelementiges Werteintervall haben; die Punktigkeit braucht einen separaten exakten Gleichheitsnachweis. Überlappende Werteintervalle allein beweisen weder Gleichheit noch Verschiedenheit.

Alle Endpunkte in `raw` und `accepted` sind World-Unit-`t`. Es gibt bewusst keine Varianten `Clear`, `Covered`, `Occluded` oder `NoFire`.

## 5. Validierung und Fehlerpriorität

### 5.1 Ray-Konstruktion

Die Reihenfolge ist verbindlich:

1. Alle Komponenten von `origin` und `direction` sowie `min_t` und `max_t` auf Endlichkeit prüfen; sonst `NonFiniteInput`.
2. `direction == (±0, ±0, ±0)` ablehnen; sonst `ZeroDirection`. Ein winziger, endlicher Nichtnullvektor ist nicht `ZeroDirection`.
3. `min_t < 0` oder `max_t < min_t` mit `InvalidTRange` ablehnen. `-0.0` gilt als null und ist zulässig.
4. Normierung und sämtliche abgeleiteten Werte nach §3.2 und in der Operationsreihenfolge nach §5.3 prüfen. Overflow, Underflow und NaN werden nach der totalen Auswahl in §5.3 als genau ein benannter `RayError` zurückgegeben, niemals als `Hit`, `Miss`, `Tangency` oder `Unresolved` verkleidet.

### 5.2 AABB und Schnittanfrage

1. Alle sechs AABB-Komponenten zuerst auf Endlichkeit prüfen; sonst `NonFiniteInput`.
2. Jede Achse mit `min_i > max_i` mit `InvalidAabb` ablehnen. `min_i == max_i` ist zulässig; die Intervallregeln gelten auch für degenerierte Boxen.
3. `StartPosition` wird aus exakten f64-Eingabevergleichen bestimmt:
   - `Outside`, wenn eine Ursprungkomponente außerhalb der geschlossenen AABB liegt;
   - `Inside`, wenn auf allen Achsen `min_i < origin_i < max_i` gilt;
   - sonst `Boundary`.
4. Erst danach werden Slabs, DerivedError-Scan und Zertifikate in der verbindlichen Reihenfolge nach §5.3 berechnet.

`InvariantViolation` ist ausschließlich für einen intern widersprüchlichen zertifizierten Outcome vorgesehen. Er darf nicht durch Panic, `false`, `Miss` oder einen Fallback ersetzt werden.

### 5.3 Totale DerivedError-Auswahl und verbindliche Operationsreihenfolge

Die verbindliche Phasenfolge ist **Ray-Eingabevalidierung nach §5.1 → Konstruktor-Derived-Scan und -Auswahl → AABB-Eingabevalidierung nach §5.2 → Schnitt-Derived-Scan und -Auswahl → Zertifikate/Outcome**. Ein Konstruktorfehler beendet die Anfrage vor der AABB-Prüfung; ein AABB-Eingabefehler beendet sie vor dem Schnitt-Scan. Fehlermengen aus Konstruktor und Schnitt werden nicht vermischt. Nach erfolgreicher Eingabevalidierung des jeweiligen Scans gilt dessen eine, totale Auswahlregel:

1. **Fehlerscan statt First-Error-Rückgabe:** Jede primitive Prüfung – Primärwert, danach untere und obere Intervallgrenze – wird, soweit ihre direkten Operanden nach Punkt 2 auswertbar sind, in der unten feststehenden Reihenfolge ausgeführt und ihre lokale Kategorie nach §6.2 in einer Fehlermenge gesammelt. Ein Fehler auf Achse X darf weder die unabhängige Prüfung auf Y/Z überspringen noch allein durch seine Achsenposition gewonnen werden.
2. **Abhängigkeiten:** Hat eine Operation nicht endliche direkte Operanden, werden ihre abhängigen Folgeoperationen als nicht auswertbar markiert; ein kaskadierender NaN/Inf-Folgefehler wird nicht künstlich neu erzeugt. Unabhängige Operationen laufen weiter. Endliche gerundete Ergebnisse nach einem Underflow dürfen ausschließlich zur Fortsetzung des Fehlerscans verwendet werden, niemals für ein geometrisches Outcome. Eine nicht auswertbare abhängige Operation ist ohne vorhandene DerivedError-Kategorie ein Zertifikatsfall nach §6, niemals still `Miss`.
3. **Globale Kategoriepriorität:** Nach dem Scan wird bei mehreren Kategorien ausschließlich nach dieser Ordnung ausgewählt:

   | Priorität | Ausgewählte Variante | Grund |
   |---|---|---|
   | 1 | `NonFiniteDerived` | NaN besitzt keine geometrische Ordnung. |
   | 2 | `DerivedOverflow` | Unendlich oder keine endliche erforderliche Hülle. |
   | 3 | `DerivedUnderflow` | Subnormaler Primärwert oder nicht nachweisbar exakte Nullrunde. |

   Mehrere Fehler derselben Kategorie erzeugen öffentlich dieselbe Variante; eine optionale Diagnostik darf den ersten in der festen Reihenfolge nennen, ist aber nicht Teil der API. Die Achsenreihenfolge macht den Scan reproduzierbar und ersetzt niemals die globale Kategorienpriorität.
4. **Verhältnis zu übrigen Ergebnissen:** Jede aufgezeichnete DerivedError-Kategorie hat Vorrang vor `InvariantViolation`, jedem `Unresolved` und jedem geometrischen Outcome. Ohne DerivedError hat ein nachweislich widersprüchlicher zertifizierter Outcome `InvariantViolation` Vorrang vor `Unresolved`. Bei fehlenden Zertifikaten hat `Unresolved(RawIntervalCertificate)` Vorrang vor `Unresolved(AcceptedIntervalCertificate)`. Erst wenn weder DerivedError noch Invariantenverletzung noch fehlendes Zertifikat vorliegt, wird der geometrische Outcome zurückgegeben. Reichweitengrenzen eines exakten rationalen/algebraischen Zertifikats sind kein `DerivedOverflow`, sondern ein fehlendes Zertifikat.

**Verbindliche Scanreihenfolge.** Bei jedem arithmetischen Schritt gilt die Reihenfolge Primärwert, untere gerichtete Grenze, obere gerichtete Grenze.

- **Ray-Konstruktion:** (a) `s = max(abs(dx),abs(dy),abs(dz))` mit Komponentenscan X,Y,Z; (b) `r_x`, `r_y`, `r_z`; (c) `square_x`, `square_y`, `square_z`; (d) `sum_xy = square_x + square_y`, danach `sum = sum_xy + square_z`; (e) `n = sqrt(sum)`; (f) `N = s*n`; (g) `u_x`, `u_y`, `u_z`.
- **Achsen-Scan:** Nach der AABB-Validierung werden die Achsen ausnahmslos in der Reihenfolge **X, dann Y, dann Z** bearbeitet. Exakt parallele Achsen führen nur ihre exakten Vergleiche in derselben Reihenfolge aus; ein Parallel-outside-Flag überspringt keine spätere Achse. Für jede nicht parallele Achse lautet die Reihenfolge `num_min = b_min-o`, `num_max = b_max-o`, `a = num_min/d`, `b = num_max/d`, anschließend Achsen-Enter/Exit und die Aktualisierung von rohem `E`/`X`. `E`/`X` werden nach X, Y, Z mit `max`/`min` aktualisiert; die konzeptionellen Startwerte sind keine ausgewerteten f64-Infinities.
- **Raw und Accepted:** Erst nach allen drei Achsen wird die rohe Ordnung `E` gegen `X` zertifiziert. Bei zertifiziertem `raw = Empty` gibt es keine Endpunktkonvertierung. Bei zertifiziert nichtleerem Raw werden `E*N` und danach `X*N` gescannt. Danach folgen `accepted_enter = max(raw_enter,min_t)`, `accepted_exit = min(raw_exit,max_t)` und erst zuletzt die akzeptierte Ordnungszertifizierung. Ist Raw nicht zertifizierbar, werden abhängige Konvertierungs-/Accepted-Schritte als nicht auswertbar markiert; bereits gesammelte unabhängige Fehler bleiben für die globale Auswahl erhalten.

Der geometrische Outcome wird erst nach diesem Scan und der Auswahl nach den Punkten 3–4 gebildet. Damit ist insbesondere ein gemischter Overflow/Underflow-Fall unabhängig davon eindeutig, welche Achse zuerst einen lokalen Fehler meldet.

## 6. Verbindliche numerische Zertifizierung

1. **Nach außen gerundete Intervalle:** Jede f64-Operation und `sqrt` liefert eine obere und untere Schranke für ihr exaktes Ergebnis, beispielsweise durch gerichtetes `next_down`/`next_up`. Eingaben sind einelementige Intervalle. FMA, Fast-Math und eine verändernde Operationsumordnung sind verboten; verbindlich ist ausschließlich die Operations- und Achsenreihenfolge nach §5.3.
2. **Lokale Endlichkeitsklassifikation:** Nicht endliche primäre Ergebnisse oder nicht endlich darstellbare benötigte Intervallgrenzen sind lokal `DerivedOverflow` bei Unendlich und `NonFiniteDerived` bei NaN. Ein primäres subnormales Ergebnis oder ein auf null gerundetes Ergebnis, dessen exakter Wert nicht nachweisbar null ist, ist lokal `DerivedUnderflow`. Nachgewiesene exakte Nullen, etwa `0 / d` mit endlichem `d != 0`, `x - x` oder Multiplikation mit exakter null, sind keine Underflows. Die Auswahl zwischen mehreren lokalen Kategorien erfolgt ausschließlich total nach §5.3.
3. **Strikte Ordnung:** Intervallbasiert ist `x < y` bei `x.upper < y.lower` und `x > y` bei `x.lower > y.upper` zertifiziert. In allen anderen Fällen ist ein exakter Ordnungsnachweis nötig; ohne ihn bleibt der Fall unaufgelöst.
4. **Gleichheit und Punktigkeit:** Gerundetes `a == b`, identische nicht einelementige Intervalle oder bloße Intervallberührung beweisen keine exakte Gleichheit. Für einen aufgelösten rohen `q`-Punkt ist ein privater exakter rationaler Vergleich der **ungerundeten** Ausdrücke `(b_min-o)/d` aus den binären f64-Eingaben oder ein gleichwertiger exakter Nachweis erforderlich. Reicht dessen darstellbarer Bereich nicht aus, ist das ein fehlendes Zertifikat und damit `Unresolved`, nicht automatisch ein geometrischer Overflow.
5. **Konservativer Fallback:** Ist Empty/Point/Span oder die akzeptierte Ordnung nicht zertifiziert, lautet das Ergebnis `Unresolved` mit dem passenden Grund. Niemals wird zur Auflösung geraten, geclampt oder eine runde Kante als Tangentialität ausgegeben.
6. **Keine versteckten Early-outs:** Alle drei Achsen und alle unabhängigen verpflichtenden Ableitungen werden in der Scanreihenfolge nach §5.3 geprüft, bevor ein geometrischer Outcome zurückgegeben wird. Ein achsenweiser Parallel-outside- oder Intervall-Early-out darf einen Overflow auf einer anderen Achse nicht in `Miss` verwandeln. Nach dem Scan gilt die totale Reihenfolge aus §5.3: DerivedError vor Invariantenverletzung, diese vor `Unresolved`, und `Unresolved` vor einem geometrischen Outcome.
7. **Core-Fixtures müssen auflösbar sein:** Die in §10.1 ausdrücklich als `Hit`, `Miss` oder `Tangency` markierten gewöhnlichen rationalen Fixtures verlangen einen ausreichenden exakten beziehungsweise strikt intervallbasierten Nachweis. Für die Mutationen in §10.2 gilt dagegen ausdrücklich die dortige Regel „passender Outcome oder `Unresolved`“. Bei anderen endlichen Grenzfällen ist `Unresolved` zulässig und bevorzugt gegenüber einer unbewiesenen Auflösung.

Die Zertifizierung betrifft nur diese einzelne Ray-/AABB-Anfrage. Sie ist kein Beweis für kontinuierliche Coverage und übernimmt kein Root-Intervallargument.

## 7. Verbindliche AABB-Slab-Regeln

Für jede Achse `i` seien `o = origin_i`, `b_min = aabb.min_i` und `b_max = aabb.max_i`. Hier bezeichnet `d = direction_i` ausdrücklich die private, unnormalisierte Ausgangsrichtung aus §3, nicht die normierte Richtung `u_i`. Die verbindliche Achsen- und Operationsreihenfolge X,Y,Z steht in §5.3 und ändert nichts an den folgenden geometrischen Regeln.

### 7.1 Rohe Achsenintervalle in `q`

- **Exakt parallel:** Nur `d_i == 0.0` (einschließlich `-0.0`) ist parallel. Es gibt kein Parallel-Epsilon.
  - `o < b_min` oder `o > b_max`: Die Gerade ist für diese Achse ausgeschlossen; das rohe Gesamtintervall wird `Empty`.
  - `b_min <= o <= b_max`: keine Einschränkung durch diese Achse. Liegt `o` auf `b_min` oder `b_max`, ist die Face ebenfalls eingeschlossen.
- **Nicht parallel:** Jeder Wert `d_i != 0.0`, auch ein sehr kleiner, durchläuft die Division:

```text
a = (b_min - o) / d_i
b = (b_max - o) / d_i
axis = [min(a,b), max(a,b)]
```

Die Ordnung von `a` und `b` folgt den Zertifikatsregeln aus §6, nicht allein aus gerundeten f64-Vergleichen.

### 7.2 Rohes Gesamtintervall

Das rohe Intervall `R_q = [E_q, X_q]` ist der Schnitt aller drei Achsenintervalle:

```text
E_q = max der Achsen-Enter
X_q = min der Achsen-Exit
```

- `E_q > X_q`: `raw = Empty`.
- `E_q == X_q`: `raw = Point`, aber nur mit exaktem Gleichheitsnachweis.
- `E_q < X_q`: `raw = Span`.
- Nicht zertifizierbare Ordnung oder Gleichheit: `Unresolved(RawIntervalCertificate)`.

Negative rohe Endpunkte bleiben negativ und werden nicht auf null geclampt. Bei `raw = Empty` existieren keine Endpunkte, die konvertiert werden müssten.

### 7.3 Umrechnung und akzeptiertes Intervall

Für nichtleeres `R_q` werden beide Endpunkte mit dem positiven Normintervall nach `t = q * N` umgerechnet. Dadurch entsteht das öffentliche rohe World-Unit-Intervall `R_t`. Erst jetzt gilt:

```text
A_enter = max(R_t.enter, min_t)
A_exit  = min(R_t.exit,  max_t)
A_t     = [A_enter, A_exit]
```

- `A_enter > A_exit`: `accepted = Empty`.
- `A_enter == A_exit`: `accepted = Point`, nur mit Gleichheits- oder strukturellem Punktnachweis.
- `A_enter < A_exit`: `accepted = Span`.
- Ohne ausreichenden Nachweis: `Unresolved(AcceptedIntervalCertificate)`.

Ein struktureller Punktnachweis liegt insbesondere vor, wenn `min_t == max_t = b` und das zertifizierte rohe Span `b` nachweisbar enthält. Ein aus einem rohen Span durch Clipping entstandener akzeptierter Punkt ist dennoch **kein** roher Tangentialpunkt.

Für `raw = Point` gilt zusätzlich ausdrücklich: Liegt das Punktwertintervall streng vor `min_t` oder hinter `max_t`, ist `accepted = Empty`. Liegt es nachweisbar vollständig innerhalb von `[min_t,max_t]`, wird die zertifizierte Punktigkeit geerbt und `accepted = Point` mit demselben Punktwertintervall. Berührt das Werteintervall eine akzeptierte Grenze, ohne Inklusion oder exakte Gleichheit zu beweisen, lautet das Ergebnis `Unresolved(AcceptedIntervalCertificate)`; aus der bloßen Intervallberührung wird nicht auf Kontakt geschlossen.

## 8. Eindeutige Treffer- und Okklusionssemantik

### 8.1 Varianten und geometrischer Kontakt

| Bedingung | Outcome | Kontakt mit genau dieser AABB im akzeptierten `t`-Intervall |
|---|---|---|
| `raw = Empty` | `Miss`, `accepted = Empty` | zertifiziert keinen Kontakt |
| rohes Intervall nichtleer, aber `accepted = Empty` | `Miss` | zertifiziert keinen Kontakt im akzeptierten Bereich |
| `raw = Point` und `accepted = Point` | `Tangency` | **Kontakt ja**, exakt ein Punkt der unendlichen Geraden liegt in der Box und ist akzeptiert |
| `raw = Span` und `accepted = Point` oder `Span` | `Hit` | **Kontakt ja**, die unendliche Gerade hat ein positives rohes Boxintervall; der akzeptierte Anteil kann durch Grenzen einpunktig sein |
| Ordnung/Kardinalität nicht zertifiziert | `Unresolved` | unbekannt; weder Kontakt noch Nichtkontakt |
| ungültige Eingabe oder DerivedError | `Err(RayError)` | keine geometrische Aussage |

`Tangency` ist eine mengentheoretische Einzelpunktdefinition, keine Aussage über Flächennormalen, physische Tangentialität oder Schaden. Bei degenerierten AABBs gilt dieselbe Kardinalitätsregel.

Für eine spätere konservative Okklusionsadaption gilt ausschließlich: `Hit` und `Tangency` bedeuten geometrischen Kontakt, nur `Miss` bedeutet Nichtkontakt **mit dieser einen Box**, und `Unresolved`/Error dürfen niemals zu Nichtkontakt oder `Clear` werden. Mehrbox-Aggregation und die produktive Konsequenz bleiben außerhalb dieses Pakets. Insbesondere ist `Miss` nicht globales `Clear`, und `Hit` ist kein Zieltreffer.

### 8.2 Grenzfälle ohne Sonderregeln

- **Start innen:** Bei `min_t = 0` und nichtleerem akzeptierten Intervall ist dessen Enter `t = 0`; bei `min_t = max_t = 0` kann es ein Punkt sein. Bei `min_t > 0` gilt weiterhin nur die Intervallformel; `StartPosition::Inside` setzt `min_t` nicht außer Kraft. Liegt `min_t` hinter dem rohen Exit, ist das Ergebnis `Miss`.
- **Start auf der Box:** Der Ursprung ist bei `Boundary` in der geschlossenen AABB enthalten. Zeigt der Strahl nach außen und ist `min_t = 0`, kann der akzeptierte Anteil der einzelne Punkt `t = 0` sein; bei rohem Span ist dies `Hit`. Bei `min_t > 0` kann derselbe Strahl `Miss` sein.
- **Hinter dem Ursprung:** Ein ausschließlich negatives rohes Intervall ergibt wegen `min_t >= 0` ein leeres akzeptiertes Intervall und `Miss`. Die negativen Rohwerte bleiben im Ergebnis sichtbar.
- **Face-parallel innerhalb/außerhalb/auf der Face:** Innerhalb und auf der Face schränkt die parallele Achse nicht ein; außerhalb macht sie das rohe Intervall leer. Auf einer Face kann der verbleibende Schnitt ein Span sein und damit `Hit`, nicht automatisch `Tangency`.
- **Null und negative Intervalle:** `min_t > max_t` ist `InvalidTRange`, nicht `Miss`. `min_t == max_t` ist gültig. `E > X` beziehungsweise `A_enter > A_exit` ist leer; Gleichheit ist ein Punkt nur mit Nachweis. Ein akzeptierter Punkt aus einem rohen Span ist `Hit`; nur ein roher Punkt ergibt `Tangency`.
- **Nahe Parallelität:** Ein von null verschiedenes `d_i` wird niemals durch ein Epsilon zu parallel erklärt. Overflow/Underflow der Division ist ein Error; endliche, aber nicht entscheidbare Ordnung ist `Unresolved`.

## 9. Ausdrücklich ausgeschlossene Mehrdeutigkeiten und Bestandsgrenzen

Die folgenden verworfenen Entwürfe sind nicht alternative Lesarten dieses Vertrags:

1. **Unnormalisierte Fractions gegen World Units:** verboten. Öffentlich gilt durchgehend World-Unit-`t`; intern wird `q` zuerst über `t = q * N` zurückgerechnet und erst dann mit `min_t/max_t` geschnitten.
2. **Skalenabhängiges Parallel-Epsilon und falsche Face-Tangentialität:** verboten. Ausschließlich exakt `d_i == 0` ist parallel. Face-parallel auf der Boundary ist eingeschlossen und kann ein Span/`Hit` sein; Tangentialität verlangt einen zertifizierten rohen Einzelpunkt.
3. **Widersprüchliche `min_t`-/Clamp-/Start-inside-Regeln:** verboten. Es gibt genau die Formeln `A_enter = max(raw_enter, min_t)` und `A_exit = min(raw_exit, max_t)`. Kein versteckter Near-Clamp, kein Clamp negativer Rohwerte und kein Start-inside-Override.
4. **Undefinierter Rückgabetyp und ungeprüfte Ableitungen:** verboten. `RayOutcome`, `RayInterval`, `CheckedF64`, `UnresolvedReason` und `RayError` sind verbindlich. Zero Direction, Overflow, Underflow, NaN und unendliche Ableitungen werden niemals still zu `Hit`/`Miss`/`Clear`.
5. **Neu definierte Root-/Mount-Reihenfolge:** verboten. Ray V0 konsumiert nur die bereits ausgewertete TRS-`MuzzlePose`; TRS bleibt unverändert.
6. **Boolesche Fallbacks und Early-outs aus Legacy-Helfern:** `ray_intersects_local_aabb` wird nicht wiederverwendet oder still gepatcht. Sein `false` für ungültige Eingaben ist für diesen Vertrag ausdrücklich kein Vorbild.

Die Sicherheitskonstanten `0.35`, `0.25` und `1e-8` bleiben unverändert und werden in Ray V0 **nicht verwendet**: kein Near-Offset, keine Inflation und kein Parallel-Epsilon sind für die reine Punktanfrage nötig. Ihre spätere fachliche Verwendung braucht ein eigenes Paket mit ausdrücklich geprüften World-Unit-Eingaben.

Bestehende Assertions sowie die 2.522 Richtungen und 72 horizontalen Goldens bleiben unangetastet und sind kein Orakel für dieses neue Modul.

## 10. Verbindliche Tests für das spätere Implementierungspaket

Die neue Testdatei definiert alle Fixtures selbst. Produktionshelper aus `muzzle_ray_v0`, `weapon_geometry`, `turret_coverage` oder `muzzle_contract_v0` dürfen nicht im Orakel aufgerufen werden. **Das geometrische Outcome-Orakel ist exakt rational/algebraisch und auch bei irrationaler Norm entscheidungsfähig:**

1. Jede endliche f64-Eingabe wird verlustfrei als `Fraction` ihres binären Werts dekodiert. Für die Richtung wird `S = dx² + dy² + dz²` exakt als positive `Fraction` berechnet; `sqrt(S)` wird für Outcome-Entscheidungen niemals approximiert.
2. Jede nicht parallele rohe Slab-Wurzel `a = (b_min-o)/d` und `b = (b_max-o)/d` ist ein exakter rationaler `q`-Wert. Achsen-Enter/Exit sowie `E_q` und `X_q` werden mit exakten rationalen Vergleichen gebildet. Damit werden `raw = Empty`, `Point` oder `Span` auch dann exakt entschieden, wenn `N = sqrt(S)` irrational ist.
3. Ein roher World-Unit-Endpunkt wird algebraisch als `T = q*sqrt(S)` mit rationalem `q` und `S` repräsentiert; `min_t` und `max_t` sind rationale Konstanten. Vergleiche erfolgen wie folgt:
   - `q1*sqrt(S)` gegen `q2*sqrt(S)`: nur `q1` gegen `q2` vergleichen, da `sqrt(S) > 0` gemeinsam ist.
   - Zwei rationale Konstanten: direkt als `Fraction` vergleichen.
   - `q*sqrt(S)` gegen rationale `c`: zuerst `q = 0` und `c = 0` gesondert behandeln; bei verschiedenen Vorzeichen entscheidet das Vorzeichen. Bei gleichen positiven Vorzeichen wird `q²*S` gegen `c²` verglichen. Bei gleichen negativen Vorzeichen wird derselbe Quadratvergleich **umgekehrt** ausgewertet. Damit sind auch Vorzeichen- und Grenzvergleiche ohne Wurzelapproximation exakt.
4. `accepted_enter = max(raw_enter,min_t)` und `accepted_exit = min(raw_exit,max_t)` sowie deren Ordnung werden mit diesem algebraischen Komparator gebildet. Raw-/Accepted-Kardinalität und Outcome folgen ausschließlich den geometrischen Regeln in §§7–8, nicht aus einer Produktionsannahme oder einem gerundeten f64-Vergleich.
5. Für eine Endpoint-Enclosure wird `lower <= q*sqrt(S) <= upper` mit demselben algebraischen Komparator gegen die rationalen f64-Grenzen `lower` und `upper` geprüft. Gerichtete f64-Intervalle dürfen zusätzlich als Konsistenz- und Enclosure-Prüfung dienen, aber **niemals alleiniges Outcome-Orakel** sein und ein exaktes algebraisches Ergebnis nicht überschreiben.

Eingabefehler und DerivedErrors werden getrennt nach §§5 und 5.3 erwartet; für sie erzeugt das algebraische Geometrieorakel keinen geometrischen Outcome.

### 10.1 Pflichtfälle mit festen Erwartungen

1. **Kardinal und hinter dem Ursprung:** `origin=(0,0,0)`, `d=(0,0,-1)`, `[min_t,max_t]=[0,10]`. Mit Box `min=(-1,-1,-5)`, `max=(1,1,-2)` gilt `raw=accepted=[2,5]` und `Hit`. Mit Box `min=(-1,-1,2)`, `max=(1,1,5)` gilt `raw=[-5,-2]`, `accepted=Empty` und `Miss`.
2. **Normalisierte nichtkardinale Richtung und rationale Grenzen:** `origin=(0,0,0)`, `d=(3,4,0)`, also `u=(3/5,4/5,0)` und `N=5`; Box `min=(3,4,-1)`, `max=(9,8,1)`, Grenzen `[6,9]`. Exakt gilt `raw_q=[1,2]`, `raw_t=[5,10]`, `accepted_t=[6,9]`, `Hit`, `start=Outside`. `normalized_direction()` muss `3/5` und `4/5` umschließen.
3. **Skalierung:** Dieselbe Geometrie mit `d=(30,40,0)` und danach mit exakten Zweierpotenz-Skalierungen `2^100` und `2^-100` muss dieselben exakten World-Unit-Erwartungswerte `[5,10]` und `[6,9]` umschließen und denselben `Hit` liefern. Bei diesen festgelegten Skalierungen ist kein DerivedError zulässig. Zusätzlich prüft das unabhängige algebraische Orakel Nicht-Zweierpotenz-Skalierungen; dabei wird keine exakte Norm gleich 1 unterstellt.
4. **Bereits normierte nichtkardinale f64-Eingabe:** `(0.6_f64,0.8_f64,0.0)` wird mit derselben Box und `[6,9]` aus Nr. 2 geprüft. Das unabhängige algebraische Orakel berechnet `S` und die rohen `q`-Grenzen exakt als `Fraction` und vergleicht `q*sqrt(S)` algebraisch; erwartet werden `Hit`, `accepted_t=[6,9]` und rohe Endpunktintervalle, die die algebraischen Orakelwerte umschließen. Der Test darf weder exakt `‖d‖=1` in reeller Arithmetik noch exakte Komponenten `3/5` und `4/5` annehmen.
5. **Rationale Tangentialität:** Bei `origin=(0,0,0)`, `d=(3,4,0)` und Box `min=(3,8,-1)`, `max=(6,12,1)` gilt `raw_q=[2,2]`, also `raw_t=accepted_t=Point(10)` für `[0,20]`: `Tangency`. Mit `[0,9]` oder `[11,20]` liegt der Punkt streng außerhalb des akzeptierten Bereichs; beide Fälle ergeben `Miss`.
6. **Akzeptierter Punkt ist nicht automatisch Tangency:** Beim Span-Fixture aus Nr. 2 ergibt `min_t=max_t=7` `raw_t=Span(5,10)`, `accepted_t=Point(7)` und `Hit`, nicht `Tangency`.
7. **Start inside:** Box `[-1,1]^3`, `origin=(0,0,0)`, `d=(1,0,0)`: `raw_t=[-1,1]`. Mit `[0,2]` folgt `accepted=[0,1]`, `Hit`, `start=Inside`; mit `[0.5,2]` folgt `accepted=[0.5,1]` und `Hit`; mit `[2,3]` folgt `Miss` trotz Start inside.
8. **Start auf der Boundary:** `origin=(-1,0,0)` an derselben Box. `d=(-1,0,0)` ergibt roh `[-2,0]`: mit `[min_t,max_t]=[0,2]` folgen `accepted=Point(0)` und `Hit`; mit `[0.5,2]` folgt `Miss`. `d=(1,0,0)` ergibt mit `[0,2]` `raw=accepted=[0,2]`, `Hit` und `start=Boundary`.
9. **Parallel innerhalb, außerhalb und auf der Face:** `d=(1,0,0)`, `origin=(0,y,0)`, `[min_t,max_t]=[0,3]`, Box `min=(1,0,-1)`, `max=(2,1,1)`. `y=0.5` ergibt `raw=accepted=[1,2]` und `Hit`; `y=2` ergibt `raw=Empty` und `Miss`; `y=1` ergibt ebenfalls `raw=accepted=[1,2]` und `Hit`, nicht `Tangency`.
10. **Kleine Nichtnullkomponente statt Epsilon:** Mit `e=2^-40`, `origin=(0,1+e,0)`, `d=(1,-e,0)`, `[min_t,max_t]=[0,3]` und derselben Box aus Nr. 9 gilt exakt `raw_q=[1,2]`; das unabhängige algebraische Orakel zertifiziert `raw_t` innerhalb von `[0,3]`, also `raw=accepted` und `Hit`. Ein Parallel-Epsilon `1e-8` würde wegen `origin_y>1` fälschlich `Miss` liefern und ist damit durch diesen Test ausgeschlossen.
11. **Null/negative Intervalle und Eingabefehler:** Disjunkte Achsen und hinter dem akzeptierten Bereich liegende Boxen ergeben `Miss`; `min_t>max_t` und `min_t<0` ergeben `InvalidTRange`; `min_i>max_i` ergibt `InvalidAabb`; degenerierte zulässige Boxen folgen denselben Kardinalitätsregeln.
12. **Nonfinite und zero:** NaN und `±infinity` in jeder Origin-, Richtungs-, `min_t`-/`max_t`- und AABB-Komponente ergeben `NonFiniteInput`; `(±0,±0,±0)` ergibt `ZeroDirection`. Kein Fall darf einen geometrischen Outcome liefern.
13. **Overflow/Underflow und fehlende Early-out-Sicherheit:** `d=(f64::MAX,f64::MAX,f64::MAX)` erzeugt `DerivedOverflow`; `d=(f64::from_bits(1),0,0)` erzeugt `DerivedUnderflow`. Mit `origin=(-f64::MAX,2,0)`, `d=(1,0,0)`, AABB `min=(f64::MAX,0,-1)`, `max=(f64::MAX,1,1)` überläuft die X-Subtraktion, während Y parallel außerhalb läge; erwartet wird `DerivedOverflow`, nicht `Miss`. Mit `origin=(0,0,0)`, `d=(1e308,0,0)` und degenerierter AABB `min=max=(f64::MIN_POSITIVE,0,0)` unterläuft der positive X-Quotient `f64::MIN_POSITIVE / 1e308`; erwartet wird `DerivedUnderflow`. Alle veröffentlichten Endpunkte werden zusätzlich auf Endlichkeit geprüft.
14. **Totale DerivedError-Priorität im gemischten Review-Fixture:** Verwende exakt `MAX=f64::from_bits(0x7fefffffffffffff)`, `MIN_POSITIVE=f64::from_bits(0x0010000000000000)`, `DX=f64::from_bits(0x7fe1ccf385ebc8a0)` und `DY=f64::from_bits(0x7c9008896bcf54fa)` sowie `origin=(-MAX,0,0)`, `direction=(DX,DY,0)`, `min_t=0`, `max_t=1`, `aabb.min=(MAX,MIN_POSITIVE,-1)` und `aabb.max=(MAX,1,1)`. Die Ray-Konstruktion ist gültig: Sämtliche primären Normierungswerte und Intervallgrenzen sind endlich, die skalierten Nichtnullkomponenten sind normal und das Normintervall ist strikt positiv. Im verbindlichen Scan erzeugt X mit `MAX-(-MAX)=+inf` einen `DerivedOverflow`; Y hat den normalen Zähler `MIN_POSITIVE`, aber `MIN_POSITIVE/DY` rundet bei exakt nichtnull rationalem Quotienten zu `+0` mit Bits `0x0000000000000000` und erzeugt `DerivedUnderflow`; Z ist exakt parallel innerhalb. Abhängige X-Divisionen werden nach §5.3 nicht zu einem kaskadierenden NaN ausgewertet. Das Orakel muss **beide Vorfehler unabhängig nachweisen** und danach genau `Err(DerivedOverflow)` erwarten – nicht `DerivedUnderflow`, `NonFiniteDerived`, `Unresolved`, `Miss` oder eine achsenabhängige Auswahl. Die Erwartung folgt aus der globalen Priorität `NonFiniteDerived > DerivedOverflow > DerivedUnderflow`, nicht daraus, dass X zufällig zuerst gescannt wird.

### 10.2 Pflicht-Mutationen und Konservativitätsaussagen

Für Entry, Exit, Tangency, Start Boundary, parallele Faces und kleine Nichtnullkomponenten sind Origin, Richtung, `min_t/max_t` und jede AABB-Grenze einzeln um `-1`, `0`, `+1` ULP zu mutieren. Jede Mutation wird vor ihrer Erwartung in **genau eine** der folgenden Klassen eingeordnet.

1. **Klasse G – gültige Eingaben und nachweisbar derived-error-frei:** Alle Eingaben bestehen §§5.1–5.2, und der unabhängige Scan nach §5.3 findet keine DerivedError-Kategorie. Das exakte rationale/algebraische Orakel aus §10 entscheidet Raw, Accepted und Outcome. Die Produktion darf den passenden Outcome oder `Unresolved` liefern, aber keinen `Err` und keinen widersprechenden geometrischen Outcome:
   - exakter Kontakt mit rohem Span, auch wenn Accepted durch Clipping ein Punkt ist: nur `Hit` oder `Unresolved`, niemals `Miss`/`Tangency`;
   - exakter akzeptierter Kontakt mit rohem Punkt: nur `Tangency` oder `Unresolved`, niemals `Hit`/`Miss`;
   - exakter Nichtkontakt im akzeptierten Intervall: nur `Miss` oder `Unresolved`, niemals `Hit`/`Tangency`.
   Exponentensprünge gehören ebenfalls zu Klasse G, solange ihre Derived-Error-Freiheit unabhängig nachgewiesen ist. Ihre Erwartung hängt nicht von der privat gewählten Zertifikatsdarstellung ab: Ein Zertifikatsreichweitenverlust darf nur zu `Unresolved` führen.
2. **Klasse I – ungültige Eingaben:** Diese Mutationen sind von Klasse G ausdrücklich ausgenommen und werden gesondert exakt erwartet. Jedes Fixture isoliert eine Verletzung; mehrere gleichzeitige Verletzungen folgen der bestehenden Priorität in §§5.1–5.2. Nicht endliche Eingaben erwarten `NonFiniteInput`, eine Nullrichtung `ZeroDirection`, `min_t < 0` oder `max_t < min_t` genau `InvalidTRange` und `min_i > max_i` genau `InvalidAabb`. Insbesondere erzwingt `min_t = next_down(+0) = -minsubnormal` mit Bits `0x8000000000000001` bei unverändertem positivem `max_t` genau `Err(InvalidTRange)` **vor** dem Derived-Scan – nicht `DerivedUnderflow`, `Unresolved` oder `Miss`. Ein von einer gültigen degenerierten AABB ausgehende Mutation `min_x = next_up(1)`, `max_x = 1` erwartet entsprechend genau `Err(InvalidAabb)`.
3. **Klasse D – gültige Eingaben mit DerivedError:** Diese Mutationen sind ebenfalls von Klasse G ausgenommen. Der unabhängige Scan weist die lokalen Kategorien nach; erwartet wird ausschließlich die totale Auswahl nach §5.3, niemals ein Geometrie- oder `Unresolved`-Outcome. Das gemischte Pflichtfixture steht in §10.1 Nr. 14.

**Verbindliche Tangency-Mutationen mit exaktem Orakel.** Ausgehend von §10.1 Nr. 5 wird nur `dx` in `d=(dx,4,0)` mutiert; Origin, Box und `[min_t,max_t]=[0,20]` bleiben fest. Das Testorakel berechnet die folgenden Erwartungen aus `Fraction`-Slabs und algebraischen `q*sqrt(S)`-Vergleichen, nicht aus Produktionsannahmen:

- `dx = next_down(3)` mit Bits `0x4007ffffffffffff`: `S` ist keine rationale Quadratzahl. Exakt gilt `E_q = 2` und `X_q = 6/dx > 2`, also `raw = Span`. Die algebraischen Vergleiche mit `0` und `20` ergeben `accepted = Span`; das **Orakel-Outcome ist `Hit`**. Die Produktion darf `Hit` oder `Unresolved` liefern, niemals `Miss`, `Tangency` oder `Err`.
- `dx = next_up(3)` mit Bits `0x4008000000000001`: Auch hier ist `S` keine rationale Quadratzahl. Exakt gilt `X_q = 6/dx < 2 = E_q`, also `raw = accepted = Empty`; das **Orakel-Outcome ist `Miss`**. Die Produktion darf `Miss` oder `Unresolved` liefern, niemals `Hit`, `Tangency` oder `Err`.

Für beide Mutationen ist selbst die günstige Betrachtung mit einelementigen Zählern und nur nach außen gerichteter Division nicht strikt entscheidungsfähig. Diese Intervallüberlappung wird im Test als Gegenprobe festgehalten; sie ändert die exakte Orakel-Erwartung `Hit` beziehungsweise `Miss` nicht und begründet allenfalls ein produktives `Unresolved`. Erst wenn die Produktion selbst auflöst, müssen Outcome und Endpoint-Enclosures mit dem algebraischen Orakel übereinstimmen.

Für Klasse G prüft ein testlokaler konservativer Adapter zusätzlich, dass nur ein zertifizierter `Miss` als Nichtkontakt und nur `Hit`/`Tangency` als Kontakt erscheint. `Unresolved` und jeder `Err` werden nie auf `Clear`, `Covered` oder Nichtkontakt abgebildet. Bestands-Assertions und 2.522-/72-Goldens werden weder editiert noch als Ersatz für diese Orakel verwendet. Ein späterer Diff-/Statusreview muss die Allowlist maschinell bestätigen.

## 11. Selbstwiderlegung und rationale/algebraische Gegenbeispiele

Die folgende Probe wurde tatsächlich mit Pythons exaktem `fractions.Fraction` unter `/tmp/navpoint-ray-v0/rational_probe.py` ausgeführt; sie verwendet keinen Produktionscode und kein Cargo. Eine zweite Probe unter `/tmp/navpoint-ray-v0/decimal_probe.py` rechnet die f64-Nichtkardinal- und Epsilon-Fixtures mit 100 Dezimalstellen nach und bestätigt die großen Margen zu den akzeptierten Grenzen. Die Review-2-Korrektur wurde zusätzlich mit `/tmp/navpoint-ray-v0/review2-writer/review2_probes.py` geprüft: exakte algebraische Vorzeichen-/Quadratvergleiche, beide Tangency-Mutationen, das gemischte DerivedError-Fixture und die ungültigen Eingabemutationen.

### 11.1 Direkter `q`-Vergleich würde einen falschen Miss erzeugen

Für `d=(3,4,0)`, `N=5`, Box `min=(3,4,-1)`, `max=(9,8,1)` gilt:

```text
x-Slab: q in [3/3, 9/3] = [1,3]
y-Slab: q in [4/4, 8/4] = [1,2]
raw_q = [1,2]
raw_t = 5 * [1,2] = [5,10]
accepted_t = [5,10] ∩ [6,9] = [6,9]
```

Ein verbotener direkter Schnitt `raw_q ∩ [6,9]` wäre leer und würde fälschlich `Miss` liefern. Mit `d=(30,40,0)`, `N=50` wird `raw_q=[1/10,1/5]`; die Rückrechnung ergibt wiederum `raw_t=[5,10]`. Damit ist das gewählte Umrechnungsmodell an einem rationalen Gegenbeispiel geprüft.

### 11.2 Epsilon-Parallelität und Face-Tangentialität sind widerlegt

Für `e=2^-40`, `origin=(0,1+e,0)`, `d=(1,-e,0)` und Box `min=(1,0,-1)`, `max=(2,1,1)` gilt exakt:

```text
x-Slab = [1,2]
y-Slab = [1, 1/e + 1]
raw_q = [1,2]
```

Die Richtung hat einen echten Kontakt-Span. `|d_y| < 1e-8` plus „parallel und origin außerhalb“ würde dagegen `Miss` erzeugen. Bei `d_y=0` und `origin_y=1` ist die Face eingeschlossen und derselbe positive Span ein `Hit`, keine Tangency. Beide einfachen Ausgangsentwürfe wurden daher verworfen.

### 11.3 Start-inside und Nullintervalle wurden getrennt geprüft

Die rationale Probe bestätigt `raw_t=[-1,1]` für einen Start inside: `[0,2]` ergibt `[0,1]`, aber `min_t=2` ergibt `Miss`. Sie bestätigt außerdem `raw_q=[2,2]` und `t=10` für den Tangentialfall sowie `accepted=Point(7)` aus einem rohen Span als `Hit`-Fall. Eine Regel „jeder akzeptierte Punkt ist Tangency“ oder „Start inside erzwingt immer Hit“ ist damit falsifiziert.

### 11.4 Review-2: algebraische Tangenzmutation und totale Fehlerauswahl

Die neue Probe bestätigt für `next_down(3)` mit Bits `0x4007ffffffffffff` exakt `E_q=2 < X_q=6/dx` und nach algebraischer Accepted-Prüfung `Hit/Span/Span`; für `next_up(3)` mit Bits `0x4008000000000001` gilt exakt `E_q=2 > X_q=6/dx` und damit `Miss/Empty/Empty`. Bei beiden Mutationen ist `S` keine rationale Quadratzahl, und die gerichteten f64-Wurzelintervalle allein sind nicht strikt entscheidungsfähig. Das Outcome kommt daher nachweisbar aus dem rational/algebraischen Orakel.

Dieselbe Probe weist im gemischten Fixture aus §10.1 Nr. 14 eine gültige Ray-Konstruktion, X-Overflow und Y-Underflow mit Quotienten-Bits `0x0000000000000000` nach. Die globale Auswahl ergibt in Vorwärts- und Rückwärts-Achsenprobe jeweils genau `Err(DerivedOverflow)`. Separate Proben bestätigen `next_down(+0)` als `InvalidTRange` vor dem Derived-Scan und `min_x>max_x` als `InvalidAabb`.

## 12. Review-Gates und offene Punkte

- Die zweite unabhängige Spec-Review hat die nach außen gerichteten Intervalloperationen, die totale DerivedError-Priorität nach §5.3, das exakte rationale/algebraische Orakel und die Mutationsklassen nach §10.2 geprüft und ausschließlich die Spezifikation als GO-Grundlage bewertet. Die separat beauftragte Implementierung wurde anschließend tatsächlich getestet und unabhängig reviewt: Die erste Review fand den Blocker F1, nach test-first Korrektur bewertete eine neue Review den in §13 identifizierten Stand eng begrenzt mit GO.
- Der auflösbare numerische Bereich ist absichtlich konservativ: Extreme endliche Eingaben dürfen benannte Errors erhalten; endliche Mehrdeutigkeit darf `Unresolved` bleiben. Die Review muss bestätigen, dass die Core-Fixtures aus §10.1 zertifiziert auflösbar sind und die Produktion in §10.2 niemals einem exakten Orakel-Ergebnis widerspricht.
- Mehrbox-Aggregation, eine etwaige produktive Behandlung von Tangency, die Constants `0.35`/`0.25`/`1e-8`, Swept und jede Runtime-Integration bleiben separate Entscheidungen und sind nicht still mitzuimplementieren.
- In diesem Korrekturturn wurden keine Rust-Tests, Cargo-Läufe oder Bestands-Goldens ausgeführt oder verändert. Nachweise sind die genannten rationalen/algebraischen/dezimalen Punktproben einschließlich `review2-writer` sowie der abschließende Diff-/Hashcheck.

**Ergebnis: GO nur für die in §13 identifizierte Ray-V0-Implementierung.** Der in der ersten Implementierungsreview gefundene Blocker F1 wurde mit Regressionstests korrigiert und in einer neuen unabhängigen Review geschlossen. Ein Gesamt-V0-, Swept-, Runtime-, Produktivitäts-, Asset- oder Save-GO wird daraus nicht abgeleitet. Eine breite V1 wird nicht als Ausweichroute restauriert.

## 13. Implementierungs- und Workspace-Nachweis am 02.01.2027

- Implementiert wurden ausschließlich `crates/simulation/src/muzzle_ray_v0.rs` (SHA-256 `6b8f45088d4654a5f20e97db87c860f4f0adbef1835e7e5e2b780712eab50da3`), `crates/simulation/tests/muzzle_ray_v0.rs` (SHA-256 `60b9b2427023ed0f94df156529559fb8dbe95b0fd8bffdd57628fc11cd37681e`) und in `lib.rs` netto genau `pub mod muzzle_ray_v0;`. Die aktuelle `lib.rs` hat SHA-256 `49dea7acebd0f973eff38d4aa7272871200c241d8b357170c298f95290d94306`. Neue Abhängigkeiten, ECS/`step`-, Binding-, Delivery-, Save-, SQL-, Viewer-, Generator-, Asset- und produktive Mount-Änderungen gibt es nicht.
- Parent und Implementierung bestätigen **19/19** fokussierte Integrationstests und **40/40** Simulation-Lib-Tests. Die Pflichtmatrix umfasst weiterhin **252 Mutationen: G=231, I=5, D=16**; 16 Klasse-G-Fälle bleiben ausdrücklich konservativ `Unresolved`. Fokussiertes Clippy mit `-D warnings`, `cargo fmt --all -- --check` und `git diff --check` sind jeweils Exit 0.
- Die erste neue Implementierungsreview (`/home/gerd/tmp/navpoint-ray-implementation/review/final-review.md`) sprach **NO-GO** wegen F1 aus: Bei `origin=(0,0,0)`, `direction=(1,0,0)`, `min_t=max_t=3` und AABB `min=(1,-1,-1)`, `max=(2,1,1)` war exakt `Miss` mit rohem Span `[1,2]` und accepted `Empty` erforderlich, die Produktion meldete jedoch `InvariantViolation`. Vier neue Regressionstests waren vor der Korrektur mit **16 bestanden/3 fehlgeschlagen** rot. Die minimale Korrektur der Upper-Containment-Prüfung auf `bound <= exit` machte sie grün; der Originalfall liefert jetzt nachweisbar `Miss/Outside/raw Span/accepted Empty`.
- Die zweite, fresh unabhängige Review (`/home/gerd/tmp/navpoint-ray-implementation/review-2/final-review.md`, Report-SHA-256 `1d50ee169bb60a1b7d4586c92c550c7cf5566c37276c71cf36c8b66d1872d07d`) bewertet genau die oben genannten Hashes mit **GO nur für Ray V0**. Sie schloss F1 und neun Equal-Bound-Kontrollen, wiederholte die 252 Pflichtmutationen und beide Tangenzmutationen und prüfte unter anderem 48.000 Prior-Seed-, 7.633 neue adversarielle, 25.000 Arbitrary-Bit-, 76 Validierungs-/Prioritäts-, 26 geometrische Kern- und 4.193 unabhängige Orakel-Vektorfälle ohne neuen Blocker. Das sind gerichtete und randomisierte Falsifikationsnachweise, kein erschöpfender Formalbeweis über alle f64-Bitmuster oder Zertifikatsgrenzen.
- Der anschließende vollständige Parent-Workspace-Lauf ist grün: Format, Build, Test, Clippy mit `-D warnings` und Diff-Check jeweils Exit 0; **85 Test-Ergebnisblöcke (82 Running + 3 Doc-tests), 950 bestanden, 0 fehlgeschlagen, 2 ignoriert, 0 measured**. Log: `/home/gerd/tmp/navpoint-ray-implementation/parent/fix-1-workspace.log`, SHA-256 `41e2224d20b8719c97ef94d0fe3a50dc3ce4ed62df228b815d4373f33e5d031a`; Zusammenfassung: `fix-1-workspace-summary.txt` im selben Verzeichnis.
- **Grenze:** `Unresolved` und jeder Error bleiben unbekannt, niemals `Clear`, `Covered` oder Nichtkontakt. Aus diesem statischen Headless-GO folgen weder `runtime_verified` noch eine produktive Schussfreigabe. Swept, Mehrbox-Aggregation, der synthetische Pilot und sämtliche produktiven Mount-/Asset-/Save-Arbeiten bleiben separate Pakete mit eigenen Reviews und Diff-Gates.

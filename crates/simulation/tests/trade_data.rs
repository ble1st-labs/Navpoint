//! Goods and station recipes: complete, producible, profitable and equal to
//! the tables of `docs/trade-concept.md`, which `scripts/trade_balance.py`
//! writes.

use std::collections::{BTreeMap, BTreeSet};

use navpoint_simulation::{
    AMMO_DEFINITIONS, BUILD_GOODS, CARGO_CLASSES, DockKind, GOODS, GoodDefinition, GoodTier,
    ModuleSize, REACTOR_MODULES, RecipeOutput, STATION_RECIPES, StationRecipe, StorageClass,
    good_by_id, recipes_for,
};

const DOC: &str = include_str!("../../../docs/trade-concept.md");

/// The stations with recipes and their names in the document.
const STATIONS: [(DockKind, &str); 9] = [
    (DockKind::Refinery, "Raffinerie"),
    (DockKind::Chemistry, "Chemiewerk"),
    (DockKind::Farm, "Farm"),
    (DockKind::Electronics, "Elektronikwerk"),
    (DockKind::Industry, "Industriewerk"),
    (DockKind::Shipyard, "Werft"),
    (DockKind::Arsenal, "Arsenal"),
    (DockKind::Manufactory, "Manufaktur"),
    (DockKind::Habitat, "Habitat"),
];

/// Line groups and their names in the table of section 5.4.
const LINE_GROUPS: [(&str, &str); 26] = [
    ("Erz/Schrott → Legierung", "ore"),
    ("Eis → Wasser", "ice"),
    ("Silizium, Treibstoff", "mineral"),
    ("Kühlmittel", "cooling"),
    ("Panzerplatte", "plate"),
    ("Polymer", "polymer"),
    ("Nährlösung", "nutrients"),
    ("Treibladung", "propellant"),
    ("Bio-Extrakt", "extract"),
    ("Feldfrucht", "field"),
    ("Faser, Kräuter", "garden"),
    ("Küche", "kitchen"),
    ("Wafer", "wafer"),
    ("Optik, Sensoreinheit", "optics"),
    ("Elektronik", "board"),
    ("Module", "modules"),
    ("Strukturteil", "structure"),
    ("Energiezelle", "cell"),
    ("Reparatursatz", "kit"),
    ("Rumpfsektion", "section"),
    ("Munition", "ammo"),
    ("Waffen", "weapons"),
    ("Maische, Edelbrand", "still"),
    ("Gewebe, Mode", "atelier"),
    ("Schliffstein, Schmuck, Holo-Kunst", "jeweller"),
    ("Medikamente", "medicine"),
];

fn price(id: &str) -> f64 {
    f64::from(
        good_by_id(id)
            .unwrap_or_else(|| panic!("unknown good {id}"))
            .base_price,
    )
}

fn input_value(recipe: &StationRecipe) -> f64 {
    recipe
        .inputs
        .iter()
        .map(|&(id, quantity)| price(id) * f64::from(quantity))
        .sum()
}

/// 0.01 credits per energy unit (rule 4.1).
fn processing_cost(recipe: &StationRecipe) -> f64 {
    f64::from(recipe.seconds * recipe.energy_per_second) * 0.01
}

/// Base price by rule 4.1, rounded up to 1, 5 or 10 credits.
fn rule_price(recipe: &StationRecipe, factor: f64) -> u32 {
    let exact = (input_value(recipe) + processing_cost(recipe)) / f64::from(recipe.quantity);
    let exact = exact * factor;
    let step = match exact {
        x if x < 100.0 => 1.0,
        x if x < 1000.0 => 5.0,
        _ => 10.0,
    };
    ((exact / step - 1e-9).ceil() * step) as u32
}

/// Inputs at the highest bid, output at the lowest ask.
fn worst_case_margin(recipe: &StationRecipe, unit_price: f64) -> f64 {
    let output = unit_price * f64::from(recipe.quantity);
    0.75 * 1.06 * output - 1.25 * 0.94 * input_value(recipe) - processing_cost(recipe)
}

fn good_recipes() -> impl Iterator<Item = (&'static str, &'static StationRecipe)> {
    STATION_RECIPES
        .iter()
        .filter_map(|recipe| match recipe.output {
            RecipeOutput::Good(id) => Some((id, recipe)),
            _ => None,
        })
}

#[test]
fn goods_and_recipes_are_complete_with_unique_ids() {
    assert_eq!(GOODS.len(), 62);
    assert_eq!(STATION_RECIPES.len(), 159);
    let goods: BTreeSet<_> = GOODS.iter().map(|good| good.id).collect();
    assert_eq!(goods.len(), GOODS.len());
    let recipes: BTreeSet<_> = STATION_RECIPES.iter().map(|recipe| recipe.id).collect();
    assert_eq!(recipes.len(), STATION_RECIPES.len());

    // Only alloy has a second source, so every other output has one recipe.
    let outputs: BTreeSet<String> = STATION_RECIPES
        .iter()
        .map(|recipe| format!("{:?}", recipe.output))
        .collect();
    assert_eq!(outputs.len(), STATION_RECIPES.len() - 1);
}

#[test]
fn recipes_use_known_goods_and_fit_a_line() {
    for recipe in STATION_RECIPES {
        assert!(recipe.quantity > 0 && recipe.seconds > 0, "{}", recipe.id);
        assert!(
            (1..=32).contains(&recipe.energy_per_second),
            "{}",
            recipe.id
        );
        assert!(!recipe.line_group.is_empty(), "{}", recipe.id);
        assert!(!recipe.inputs.is_empty(), "{}", recipe.id);
        let mut seen = BTreeSet::new();
        for &(id, quantity) in recipe.inputs {
            assert!(good_by_id(id).is_some(), "{}: {id}", recipe.id);
            assert!(quantity > 0 && seen.insert(id), "{}: {id}", recipe.id);
        }
        if let RecipeOutput::Good(id) = recipe.output {
            assert!(good_by_id(id).is_some(), "{}: {id}", recipe.id);
        }
    }
}

#[test]
fn every_good_but_the_raw_ones_comes_from_raw_material_without_cycles() {
    for good in GOODS {
        let made = good_recipes().any(|(id, _)| id == good.id);
        assert_eq!(made, good.tier != GoodTier::Raw, "{}", good.id);
    }
    assert_eq!(
        GOODS.iter().filter(|g| g.tier == GoodTier::Raw).count(),
        6,
        "raw goods"
    );

    // Peel off what only needs what is already there.  Every recipe of a good,
    // the alternative ones too, has to be free of cycles.
    let mut have: BTreeSet<&str> = GOODS
        .iter()
        .filter(|good| good.tier == GoodTier::Raw)
        .map(|good| good.id)
        .collect();
    while have.len() < GOODS.len() {
        let next: Vec<&str> = GOODS
            .iter()
            .map(|good| good.id)
            .filter(|id| !have.contains(id))
            .filter(|id| {
                good_recipes()
                    .filter(|(output, _)| output == id)
                    .all(|(_, recipe)| recipe.inputs.iter().all(|(i, _)| have.contains(i)))
            })
            .collect();
        assert!(
            !next.is_empty(),
            "cycle among {:?}",
            GOODS
                .iter()
                .map(|good| good.id)
                .filter(|id| !have.contains(id))
                .collect::<Vec<_>>()
        );
        have.extend(next);
    }
}

#[test]
fn good_recipes_keep_a_margin_in_the_worst_case() {
    for (id, recipe) in good_recipes() {
        let margin = worst_case_margin(recipe, price(id));
        assert!(margin > 0.0, "{}: {margin}", recipe.id);
    }
}

#[test]
fn base_prices_follow_the_price_rule() {
    for good in GOODS.iter().filter(|good| good.tier != GoodTier::Raw) {
        let (_, first) = good_recipes()
            .find(|(id, _)| *id == good.id)
            .expect("recipe");
        let factor = match good.tier {
            GoodTier::Refined | GoodTier::Intermediate => 1.6,
            GoodTier::Luxury => 2.0,
            _ => 1.5,
        };
        assert_eq!(rule_price(first, factor), good.base_price, "{}", good.id);
    }
}

#[test]
fn goods_agree_with_ammunition_cargo_classes_and_building_costs() {
    let ammo: Vec<&GoodDefinition> = GOODS
        .iter()
        .filter(|good| good.tier == GoodTier::Ammo)
        .collect();
    assert_eq!(ammo.len(), AMMO_DEFINITIONS.len());
    for definition in AMMO_DEFINITIONS {
        let good = good_by_id(definition.id).expect("ammunition good");
        assert_eq!(good.tier, GoodTier::Ammo, "{}", good.id);
        assert_eq!(good.name, definition.name, "{}", good.id);
        assert_eq!(good.unit_volume, definition.pack_volume, "{}", good.id);
        assert_eq!(good.unit_mass, definition.pack_mass, "{}", good.id);
        assert_eq!(good.base_price as f32, definition.pack_price, "{}", good.id);
        assert_eq!(good.storage, StorageClass::Secure, "{}", good.id);
    }
    for good in GOODS {
        assert_eq!(good.restricted, good.tier == GoodTier::Ammo, "{}", good.id);
        assert!(
            good.unit_volume > 0.0 && good.unit_mass > 0.0,
            "{}",
            good.id
        );
        assert!(good.base_price > 0 && good.name.is_ascii(), "{}", good.id);
    }
    for class in CARGO_CLASSES {
        let good = good_by_id(class.id).expect("cargo class is a good");
        assert_eq!(good.unit_volume, class.unit_volume, "{}", good.id);
        assert_eq!(good.unit_mass, class.unit_mass, "{}", good.id);
    }
    for id in BUILD_GOODS {
        assert_eq!(
            good_by_id(id).map(|good| good.tier),
            Some(GoodTier::Component),
            "{id}"
        );
    }
}

#[test]
fn nine_kinds_of_station_have_recipes() {
    let mut total = 0;
    for kind in DockKind::ALL {
        let count = recipes_for(kind).count();
        let listed = STATIONS.iter().any(|(station, _)| *station == kind);
        assert_eq!(count > 0, listed, "{kind:?}");
        total += count;
    }
    assert_eq!(total, STATION_RECIPES.len());
}

#[test]
fn every_reactor_is_built_from_parts_by_its_mass() {
    for reactor in &REACTOR_MODULES {
        let recipe = STATION_RECIPES
            .iter()
            .find(|recipe| recipe.output == RecipeOutput::Reactor(reactor.id))
            .unwrap_or_else(|| panic!("no recipe for {}", reactor.id));
        let count = (reactor.mass / 35.0).round().max(1.0) as u32;
        assert_eq!(
            recipe.inputs,
            [
                ("structure", count),
                ("electronics", count),
                ("power_cell", count),
                ("coolant", count),
            ],
            "{}",
            reactor.id
        );
        assert_eq!(recipe.station, DockKind::Industry, "{}", recipe.id);
        let seconds = match reactor.size {
            ModuleSize::Small => 150,
            ModuleSize::Medium => 225,
            ModuleSize::Large => 450,
        };
        assert_eq!(recipe.seconds, seconds, "{}", recipe.id);
    }
}

// --- the tables of the document ---------------------------------------------

/// The rows of the generated table `name`, cell by cell.
fn table(name: &str) -> Vec<Vec<&'static str>> {
    let start = format!("<!-- gen:{name} -->");
    let body = DOC
        .split_once(&start)
        .unwrap_or_else(|| panic!("no table {name}"))
        .1;
    let body = body.split_once("<!-- /gen -->").expect("end of table").0;
    let rows: Vec<Vec<&str>> = body
        .lines()
        .filter(|line| line.starts_with('|'))
        .skip(2)
        .map(|line| line.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert!(!rows.is_empty(), "empty table {name}");
    rows
}

fn number<T: std::str::FromStr>(text: &str) -> T {
    text.replace(',', ".")
        .parse()
        .unwrap_or_else(|_| panic!("not a number: {text}"))
}

fn unquoted(text: &str) -> &str {
    text.trim_matches('`')
}

/// "2 `alloy`, 1 `polymer`"
fn inputs_of(text: &str) -> BTreeMap<&str, u32> {
    text.split(", ")
        .map(|part| {
            let (quantity, id) = part.split_once(' ').expect("quantity and good");
            (unquoted(id), number(quantity))
        })
        .collect()
}

fn recipe(id: &str) -> &'static StationRecipe {
    STATION_RECIPES
        .iter()
        .find(|recipe| recipe.id == id)
        .unwrap_or_else(|| panic!("no recipe {id}"))
}

fn assert_recipe(
    recipe: &StationRecipe,
    quantity: u32,
    inputs: &BTreeMap<&str, u32>,
    seconds: &str,
    energy: &str,
) {
    assert_eq!(recipe.quantity, quantity, "{}", recipe.id);
    let have: BTreeMap<&str, u32> = recipe.inputs.iter().copied().collect();
    assert_eq!(&have, inputs, "{}", recipe.id);
    assert_eq!(recipe.seconds, number::<u32>(seconds), "{}", recipe.id);
    assert_eq!(
        recipe.energy_per_second,
        number::<u32>(energy),
        "{}",
        recipe.id
    );
}

/// The German name of the document in the ASCII form of the code.
fn ascii(name: &str) -> String {
    name.replace('ä', "ae")
        .replace('ö', "oe")
        .replace('ü', "ue")
}

fn assert_good(id: &str, name: &str, size: &str, cost: &str, tier: GoodTier) -> &'static str {
    let good = good_by_id(id).unwrap_or_else(|| panic!("no good {id}"));
    let (volume, mass) = size.split_once(" / ").expect("volume and mass");
    assert_eq!(good.name, ascii(name), "{id}");
    assert_eq!(good.tier, tier, "{id}");
    assert_eq!(good.unit_volume, number::<f32>(volume), "{id}");
    assert_eq!(good.unit_mass, number::<f32>(mass), "{id}");
    assert_eq!(good.base_price, number::<u32>(cost), "{id}");
    good.id
}

#[test]
fn goods_match_the_document() {
    let mut listed = BTreeSet::new();
    for (name, tier) in [
        ("goods-raw", GoodTier::Raw),
        ("goods-refined", GoodTier::Refined),
        ("goods-intermediate", GoodTier::Intermediate),
        ("goods-component", GoodTier::Component),
        ("goods-end", GoodTier::End),
        ("goods-luxury", GoodTier::Luxury),
    ] {
        for row in table(name) {
            let [id, german, size, cost, storage, flow] = row[..] else {
                panic!("{name}: {row:?}");
            };
            let id = assert_good(unquoted(id), german, size, cost, tier);
            assert!(listed.insert(id), "{id} twice");
            assert_eq!(good_by_id(id).unwrap().storage.key(), storage, "{id}");
            if tier != GoodTier::Raw {
                let (source, _) = flow.split_once(" → ").expect("source");
                let (_, first) = good_recipes().find(|(out, _)| *out == id).unwrap();
                let station = STATIONS.iter().find(|(_, n)| *n == source).unwrap().0;
                assert_eq!(first.station, station, "{id}");
            }
        }
    }
    for row in table("ammo") {
        let id = unquoted(row[0]);
        let german = row[1].split_once(" (").expect("pack and weapon").0;
        assert!(listed.insert(assert_good(id, german, row[2], row[6], GoodTier::Ammo)));
    }
    assert_eq!(listed.len(), GOODS.len());
}

#[test]
fn recipes_match_the_document() {
    let mut listed = BTreeSet::new();

    // Goods of the stations; the second alloy recipe follows the first.
    for name in [
        "refinery",
        "chemistry",
        "farm",
        "electronics",
        "industry",
        "shipyard",
        "manufactory",
        "habitat",
    ] {
        for row in table(&format!("recipes-{name}")) {
            let (quantity, output) = row[0].split_once(' ').expect("output");
            let mut id = format!("{name}.{}", unquoted(output));
            if listed.contains(&id) {
                let first = *inputs_of(row[1]).keys().next().unwrap();
                id = format!("{id}.{first}");
            }
            assert_recipe(
                recipe(&id),
                number(quantity),
                &inputs_of(row[1]),
                row[2],
                row[3],
            );
            assert!(listed.insert(id));
        }
    }

    for row in table("ammo") {
        let id = format!("arsenal.{}", unquoted(row[0]));
        let (quantity, inputs) = row[3].split_once(" ← ").expect("recipe");
        assert_recipe(
            recipe(&id),
            number(quantity),
            &inputs_of(inputs),
            row[4],
            row[5],
        );
        assert!(listed.insert(id));
    }

    // Modules: the table gives the inputs of the smallest size and the price
    // of every size, which ties the inputs of the larger ones.
    let parts = [
        ("St", "structure"),
        ("El", "electronics"),
        ("Ez", "power_cell"),
        ("Se", "sensor_unit"),
        ("Op", "optics"),
        ("Km", "coolant"),
        ("Rs", "hull_section"),
    ];
    for name in ["arsenal", "industry", "electronics", "shipyard"] {
        for row in table(&format!("modules-{name}")) {
            let family = unquoted(row[0]);
            let (smallest, text) = row[2].split_once(": ").expect("smallest size");
            let inputs: BTreeMap<&str, u32> = text
                .split('·')
                .map(|part| {
                    let (quantity, short) = part.split_once(' ').expect("part");
                    let id = parts.iter().find(|(s, _)| *s == short).expect("part").1;
                    (id, number(quantity))
                })
                .collect();
            let prices: Vec<&str> = row[3].split(" / ").collect();
            let mut smallest_seconds = None;
            for (size, cost) in ["S", "M", "L"].into_iter().zip(prices) {
                if cost == "–" {
                    continue;
                }
                let id = format!("{name}.{family}.{}", size.to_lowercase());
                let found = recipe(&id);
                let expected_size = match size {
                    "S" => ModuleSize::Small,
                    "M" => ModuleSize::Medium,
                    _ => ModuleSize::Large,
                };
                let output = RecipeOutput::Module {
                    family,
                    size: expected_size,
                };
                assert_eq!(found.output, output, "{id}");
                assert_eq!(rule_price(found, 1.5), number::<u32>(cost), "{id}");
                assert!(worst_case_margin(found, number(cost)) > 0.0, "{id}");
                assert_eq!(found.energy_per_second, number::<u32>(row[6]), "{id}");
                if size == smallest {
                    assert_recipe(found, 1, &inputs, row[5], row[6]);
                    smallest_seconds = Some(found.seconds);
                } else {
                    // M takes 1.5 and L three times as long as S.
                    let factor = if size == "M" { 3 } else { 6 };
                    let first = smallest_seconds.expect("smallest size first");
                    assert_eq!(found.seconds * 2, first * factor, "{id}");
                }
                assert!(listed.insert(id));
            }
        }
    }

    for row in table("reactors") {
        for (variant, cell) in ["standard", "high_output", "light"]
            .into_iter()
            .zip(&row[3..])
        {
            let id = format!("industry.reactor.{variant}.{}", row[0]);
            let found = recipe(&id);
            let (count, cost) = cell.split_once(" · ").expect("count and price");
            assert!(
                found.inputs.iter().all(|&(_, q)| q == number(count)),
                "{id}"
            );
            assert_eq!(found.seconds, number::<u32>(row[2]), "{id}");
            assert_eq!(rule_price(found, 1.5), number::<u32>(cost), "{id}");
            assert!(worst_case_margin(found, number(cost)) > 0.0, "{id}");
            assert!(listed.insert(id));
        }
    }

    assert_eq!(listed.len(), STATION_RECIPES.len());
}

#[test]
fn line_groups_match_the_document() {
    let mut listed = BTreeSet::new();
    for row in table("lines") {
        let station = STATIONS.iter().find(|(_, n)| *n == row[0]).unwrap().0;
        let group = LINE_GROUPS.iter().find(|(n, _)| *n == row[1]).unwrap().1;
        listed.insert((station.asset_key().unwrap(), group));
        if ["modules", "weapons", "ammo"].contains(&group) {
            continue;
        }
        let named: BTreeSet<&str> = row[3].split('`').skip(1).step_by(2).collect();
        let made: BTreeSet<&str> = good_recipes()
            .filter(|(_, r)| r.station == station && r.line_group == group)
            .map(|(id, _)| id)
            .collect();
        assert_eq!(made, named, "{station:?} {group}");
    }
    let used: BTreeSet<_> = STATION_RECIPES
        .iter()
        .map(|r| (r.station.asset_key().unwrap(), r.line_group))
        .collect();
    assert_eq!(used, listed);

    // What is no good has its own group.
    for recipe in STATION_RECIPES {
        let expected = match recipe.output {
            RecipeOutput::Good(id) if good_by_id(id).unwrap().tier == GoodTier::Ammo => "ammo",
            RecipeOutput::Module { .. } if recipe.station == DockKind::Arsenal => "weapons",
            RecipeOutput::Module { .. } | RecipeOutput::Reactor(_) => "modules",
            RecipeOutput::Good(_) => continue,
        };
        assert_eq!(recipe.line_group, expected, "{}", recipe.id);
    }
}

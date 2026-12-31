#!/usr/bin/env python3
"""Balance data and checks for the trade design in docs/trade-concept.md.

The tables below are the template for the later data table in the code.

    python3 scripts/trade_balance.py                # checks and summary
    python3 scripts/trade_balance.py --tables       # print the document tables
    python3 scripts/trade_balance.py --write-doc    # refresh the marked blocks
    python3 scripts/trade_balance.py --check-doc    # fail if the blocks differ

Standard library only.  All numbers are balance hypotheses.
"""

import math
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DOC = ROOT / "docs" / "trade-concept.md"

# ---------------------------------------------------------------- constants ---
CR_PER_ENERGY = 0.01            # processing cost per energy unit
SPREAD, SPREAD_TRADE = 0.06, 0.10
MID_FULL, MID_EMPTY = 0.75, 1.25
FACTOR = {"refined": 1.6, "intermediate": 1.6, "component": 1.5, "end": 1.5,
          "ammo": 1.5, "module": 1.5, "luxury": 2.0}
LINE_CLASS = {"S": 16, "M": 24, "L": 32}
MANNED_SITES = 18
SALVAGE_SHARE = 0.30
MAX_UTILISATION = 0.80
TRIPS_PER_HOUR = 12             # one mining trip takes five minutes
MINER_VOLUME = 60               # Dachs, Pelikan: two small containers

# -------------------------------------------------------------------- goods ---
# id: (tier, volume, mass, storage, legal, German name)
GOODS = {}


def good(gid, tier, volume, mass, storage, name, legal="free"):
    GOODS[gid] = (tier, volume, mass, storage, legal, name)


RAW_PRICE = {"ore": 10, "ice": 8, "silicate": 9, "gas": 8,
             "crystal_raw": 30, "salvage": 7}

for row in [
    ("ore", "raw", 2, 4, "bulk", "Erz"),
    ("ice", "raw", 2, 3, "bulk", "Eis"),
    ("silicate", "raw", 2, 4, "bulk", "Silikat"),
    ("gas", "raw", 2, 1, "tank", "Rohgas"),
    ("crystal_raw", "raw", 1, 2, "bulk", "Rohkristall"),
    ("salvage", "raw", 2, 4, "bulk", "Schrott"),
    ("alloy", "refined", 1.5, 3, "general", "Legierung"),
    ("water", "refined", 1, 2, "tank", "Wasser"),
    ("silicon", "refined", 1, 2, "general", "Silizium"),
    ("fuel", "refined", 1, 1.5, "tank", "Treibstoff"),
    ("coolant", "refined", 1, 1.5, "tank", "Kühlmittel"),
    ("polymer", "refined", 1, 1, "general", "Polymer"),
    ("nutrients", "refined", 1, 1, "tank", "Nährlösung"),
    ("crops", "intermediate", 1, 1, "cool", "Feldfrucht"),
    ("fiber", "intermediate", 1, 0.5, "general", "Faser"),
    ("herbs", "intermediate", 0.5, 0.5, "cool", "Kräuter"),
    ("hull_plate", "intermediate", 2, 5, "general", "Panzerplatte"),
    ("wafer", "intermediate", 0.5, 0.5, "secure", "Wafer"),
    ("optics", "intermediate", 0.5, 0.5, "secure", "Optik"),
    ("propellant", "intermediate", 1, 1, "tank", "Treibladung"),
    ("bio_extract", "intermediate", 0.5, 0.5, "cool", "Bio-Extrakt"),
    ("textile", "intermediate", 1, 1, "general", "Gewebe"),
    ("mash", "intermediate", 1, 1, "tank", "Maische"),
    ("gemstone", "intermediate", 0.2, 0.2, "secure", "Schliffstein"),
    ("structure", "component", 3, 6, "general", "Strukturteil"),
    ("electronics", "component", 1, 1, "secure", "Elektronik"),
    ("sensor_unit", "component", 1, 1, "secure", "Sensoreinheit"),
    ("power_cell", "component", 1, 2, "general", "Energiezelle"),
    ("hull_section", "component", 12, 24, "general", "Rumpfsektion"),
    ("food", "end", 1, 1, "cool", "Nahrung"),
    ("medicine", "end", 0.2, 0.2, "cool", "Medikamente"),
    ("repair_kit", "end", 1, 2, "general", "Reparatursatz"),
    ("spirits", "luxury", 1, 1, "general", "Edelbrand"),
    ("delicacies", "luxury", 0.5, 0.5, "cool", "Delikatessen"),
    ("perfume", "luxury", 0.2, 0.2, "general", "Parfüm"),
    ("fashion", "luxury", 1, 0.5, "general", "Mode"),
    ("jewelry", "luxury", 0.2, 0.3, "secure", "Schmuck"),
    ("holo_art", "luxury", 1, 1, "secure", "Holo-Kunst"),
]:
    good(*row)

# ------------------------------------------------------------------ recipes ---
# (station, line group, output, quantity, inputs, seconds, energy per second)
RECIPES = []


def recipe(station, group, out, qty, inputs, seconds, energy):
    RECIPES.append((station, group, out, qty, inputs, seconds, energy))


# Raffinerie
recipe("refinery", "ore", "alloy", 1, {"ore": 2}, 20, 16)
recipe("refinery", "ore", "alloy", 1, {"salvage": 3}, 30, 16)
recipe("refinery", "ice", "water", 2, {"ice": 4}, 20, 24)
recipe("refinery", "mineral", "silicon", 1, {"silicate": 2}, 30, 18)
recipe("refinery", "mineral", "fuel", 1, {"gas": 2}, 30, 18)
recipe("refinery", "cooling", "coolant", 1, {"water": 1, "gas": 1}, 20, 14)
recipe("refinery", "plate", "hull_plate", 1, {"alloy": 2, "polymer": 1}, 40, 20)
# Chemiewerk
recipe("chemistry", "polymer", "polymer", 1, {"gas": 2, "water": 1}, 30, 16)
recipe("chemistry", "nutrients", "nutrients", 2, {"gas": 1, "water": 1}, 20, 12)
recipe("chemistry", "propellant", "propellant", 2, {"fuel": 1, "polymer": 1}, 30, 20)
recipe("chemistry", "extract", "bio_extract", 1, {"herbs": 3, "water": 1}, 40, 16)
# Farm
recipe("farm", "field", "crops", 3, {"water": 1, "nutrients": 1}, 60, 10)
recipe("farm", "garden", "fiber", 2, {"water": 1, "nutrients": 1}, 60, 10)
recipe("farm", "garden", "herbs", 2, {"water": 1, "nutrients": 1}, 80, 12)
recipe("farm", "kitchen", "food", 3, {"crops": 2, "water": 1}, 40, 10)
# Elektronikwerk
recipe("electronics", "wafer", "wafer", 2, {"silicon": 1, "water": 1}, 40, 24)
recipe("electronics", "optics", "optics", 1, {"crystal_raw": 1, "silicon": 1}, 50, 24)
recipe("electronics", "board", "electronics", 1, {"wafer": 2, "alloy": 1, "polymer": 1}, 40, 24)
recipe("electronics", "optics", "sensor_unit", 1, {"electronics": 1, "optics": 1}, 50, 24)
# Industriewerk
recipe("industry", "structure", "structure", 1, {"alloy": 2}, 30, 16)
recipe("industry", "cell", "power_cell", 1, {"fuel": 1, "alloy": 1}, 30, 20)
recipe("industry", "kit", "repair_kit", 2, {"structure": 1, "electronics": 1, "polymer": 1}, 60, 24)
# Werft
recipe("shipyard", "section", "hull_section", 1, {"structure": 2, "hull_plate": 2}, 120, 32)
# Manufaktur
recipe("manufactory", "still", "mash", 2, {"crops": 3, "water": 1}, 100, 8)
recipe("manufactory", "still", "spirits", 1, {"mash": 2, "polymer": 1}, 200, 8)
recipe("manufactory", "atelier", "textile", 2, {"fiber": 3, "polymer": 1}, 60, 16)
recipe("manufactory", "atelier", "fashion", 1, {"textile": 2, "herbs": 1}, 100, 16)
recipe("manufactory", "kitchen", "delicacies", 2, {"crops": 2, "herbs": 2, "water": 1}, 80, 12)
recipe("manufactory", "kitchen", "perfume", 2, {"bio_extract": 1, "polymer": 1, "water": 1}, 80, 12)
recipe("manufactory", "jeweller", "gemstone", 1, {"crystal_raw": 2}, 80, 16)
recipe("manufactory", "jeweller", "jewelry", 1, {"gemstone": 1, "alloy": 1}, 150, 24)
recipe("manufactory", "jeweller", "holo_art", 1, {"optics": 1, "electronics": 1}, 120, 24)
# Habitat (Medizin)
recipe("habitat", "medicine", "medicine", 4, {"bio_extract": 1, "polymer": 1, "water": 1}, 80, 16)

# --- ammunition: id, pack, volume, mass, name, weapon, qty, inputs, s, E/s
AMMO = [
    ("cannon_ammo", 20, 0.1, 0.2, "Kanonenmunition", "Autokanone (Grundform, Sturm, Präzision)", 10, {"alloy": 1, "propellant": 1}, 40, 20),
    ("ap_ammo", 10, 0.1, 0.3, "Panzerbrecher", "Autokanone Panzerbrecher", 6, {"alloy": 2, "propellant": 1}, 50, 20),
    ("rail_slug", 4, 0.5, 1, "Railgeschoss", "Railkanone (Grundform, Schnelllader)", 4, {"alloy": 2, "power_cell": 1}, 60, 24),
    ("rail_heavy", 4, 0.5, 1.5, "Wuchtgeschoss", "Railkanone Wuchtgeschoss", 3, {"alloy": 3, "power_cell": 1}, 60, 24),
    ("rail_penetrator", 4, 0.5, 1, "Durchschlagsgeschoss", "Railkanone Durchschlag", 3, {"alloy": 2, "structure": 1, "power_cell": 1}, 80, 24),
    ("swarm_pack", 1, 1, 2, "Schwarmpaket", "Schwarmraketen", 4, {"structure": 1, "electronics": 1, "propellant": 2}, 80, 24),
    ("swarm_hunter", 1, 1, 2, "Jägerschwarm", "Variante Jäger", 4, {"structure": 1, "sensor_unit": 1, "propellant": 2}, 100, 24),
    ("swarm_area", 1, 1, 2, "Flächenschwarm", "Variante Fläche", 4, {"structure": 1, "electronics": 1, "propellant": 3}, 100, 24),
    ("swarm_dense", 1, 1.5, 3, "Dichtschwarm", "Variante Dichtschwarm", 3, {"structure": 1, "electronics": 1, "propellant": 3}, 100, 24),
    ("missile", 1, 1, 2, "Lenkrakete", "Lenkraketen", 4, {"structure": 1, "sensor_unit": 1, "propellant": 2}, 100, 24),
    ("missile_chaser", 1, 1, 2, "Verfolgerrakete", "Variante Verfolger", 4, {"structure": 1, "sensor_unit": 1, "propellant": 3}, 120, 24),
    ("missile_breaker", 1, 1, 2, "Schildknacker", "Variante Schildknacker", 4, {"structure": 1, "sensor_unit": 1, "propellant": 2, "power_cell": 1}, 120, 24),
    ("missile_hardened", 1, 1, 2, "Störfeste Rakete", "Variante Störfest", 3, {"structure": 1, "sensor_unit": 1, "electronics": 1, "propellant": 2}, 120, 24),
    ("torpedo", 1, 4, 8, "Torpedo", "Torpedo", 2, {"structure": 2, "sensor_unit": 1, "propellant": 4}, 160, 32),
    ("torpedo_siege", 1, 4, 10, "Belagerungstorpedo", "Variante Belagerung", 2, {"structure": 3, "sensor_unit": 1, "propellant": 5}, 180, 32),
    ("torpedo_emp", 1, 4, 8, "EMP-Torpedo", "Variante EMP", 2, {"structure": 2, "sensor_unit": 1, "power_cell": 3, "propellant": 3}, 180, 32),
    ("torpedo_light", 1, 2.5, 5, "Leichttorpedo", "Variante Leichttorpedo", 3, {"structure": 2, "sensor_unit": 1, "propellant": 4}, 140, 32),
    ("mine_contact", 1, 1, 2, "Kontaktmine", "Minenwerfer", 6, {"structure": 1, "propellant": 2}, 60, 20),
    ("mine_proximity", 1, 1, 2, "Näherungsmine", "Variante Näherung", 6, {"structure": 1, "electronics": 1, "propellant": 2}, 80, 20),
    ("mine_lure", 1, 1, 2, "Lockmine", "Variante Lockmine", 4, {"structure": 1, "electronics": 1, "polymer": 1, "propellant": 2}, 80, 20),
    ("mine_sticky", 1, 1, 2, "Haftmine", "Variante Haftmine", 5, {"structure": 1, "polymer": 2, "propellant": 2}, 80, 20),
    ("pd_ammo", 40, 0.1, 0.2, "Abwehrmunition", "Punktverteidigung (Gatling, Nahwächter)", 10, {"alloy": 1, "propellant": 1}, 40, 20),
    ("flak_ammo", 20, 0.2, 0.4, "Flakmunition", "Punktverteidigung Flak", 8, {"alloy": 1, "propellant": 2}, 50, 20),
    ("decoy", 10, 0.2, 0.4, "Täuschkörper", "Täuschkörperwerfer", 1, {"alloy": 1, "ore": 1}, 40, 16),
]
for aid, pack, vol, mass, name, _weapon, qty, inputs, seconds, energy in AMMO:
    good(aid, "ammo", vol, mass, "secure", name, "restricted")
    recipe("arsenal", "ammo", aid, qty, inputs, seconds, energy)


# --- modules ---------------------------------------------------------------
def parts(s=0, e=0, p=0, **more):
    out = {"structure": s, "electronics": e, "power_cell": p, **more}
    return {k: v for k, v in out.items() if v}


def times(inputs, factor):
    return {k: v * factor for k, v in inputs.items()}


def core(s):
    """Core and role modules: M = 2 x S, L = 4 x S."""
    return {"S": s, "M": times(s, 2), "L": times(s, 4)}


def weapon(s, m):
    """Weapons: S and M as in station-design §4, L = 2 x M."""
    return {"S": s, "M": m, "L": times(m, 2)}


# family (the code group of the module ID module.<family>.<variant>.<size>):
#         (station, counted family, German name, {size: mass}, {size: inputs},
#          seconds S, energy per second)
MODULES = {
    "pulse_laser": ("arsenal", "pulse_laser", "Pulslaser fest", {"S": 40, "M": 90, "L": 160}, weapon(parts(1, 1), parts(2, 2)), 80, 24),
    "pulse_turret": ("arsenal", "pulse_laser", "Pulslaser Turm", {"S": 70, "M": 120, "L": 200}, weapon(parts(2, 1), parts(3, 2)), 80, 24),
    "defense_pulse": ("arsenal", "defense_pulse", "Defense Pulse", {"S": 70, "M": 110, "L": 180}, weapon(parts(1, 2, 1), parts(2, 3, 2)), 80, 24),
    "point_defense": ("arsenal", "point_defense", "Punktverteidigung", {"S": 40, "M": 80, "L": 150}, weapon(parts(1, 2), parts(2, 3)), 80, 24),
    "missile": ("arsenal", "guided_missile", "Lenkraketenwerfer", {"S": 45, "M": 90, "L": 160}, weapon(parts(2, 2), parts(3, 3)), 80, 24),
    "heavy_laser": ("arsenal", "heavy_laser", "Schwerer Laser", {"S": 70, "M": 140, "L": 240}, weapon(parts(2, 2, 2), parts(4, 3, 3)), 80, 24),
    "railgun": ("arsenal", "railgun", "Railkanone", {"S": 100, "M": 180, "L": 320}, weapon(parts(3, 1), parts(5, 2)), 80, 24),
    "autocannon": ("arsenal", "autocannon", "Autokanone fest", {"S": 50, "M": 100, "L": 170}, weapon(parts(2, 1), parts(4, 2)), 80, 24),
    "autocannon_turret": ("arsenal", "autocannon", "Autokanone Turm", {"S": 80, "M": 130, "L": 220}, weapon(parts(3, 1), parts(5, 2)), 80, 24),
    "swarm": ("arsenal", "swarm_missile", "Schwarmwerfer", {"S": 45, "M": 90}, {"S": parts(2, 2), "M": parts(3, 3)}, 80, 24),
    "torpedo": ("arsenal", "torpedo_tube", "Torpedorohr", {"L": 200}, {"L": parts(10, 4, 2)}, 80, 24),
    "mine": ("arsenal", "mine_layer", "Minenwerfer", {"S": 60, "M": 110, "L": 180}, weapon(parts(3, 1), parts(5, 2)), 80, 24),
    "mining_beam": ("industry", "mining_beam", "Bergbaustrahl fest", {"S": 35, "M": 70, "L": 140}, weapon(parts(1, 1, 1), parts(2, 2, 2)), 80, 24),
    "mining_beam_turret": ("industry", "mining_beam", "Bergbaustrahl Turm", {"S": 55, "M": 90, "L": 160}, weapon(parts(2, 1, 1), parts(3, 2, 2)), 80, 24),
    "engine": ("industry", "engine", "Triebwerk", {"S": 90, "M": 120, "L": 180}, core(parts(3, 2, 2)), 150, 32),
    "cargo": ("industry", "cargo", "Frachtraum", {"S": 20, "M": 40, "L": 120}, core(parts(2)), 60, 24),
    "mining": ("industry", "mining", "Bergbaumodul (U)", {"S": 30, "M": 60, "L": 120}, core(parts(1, 1, optics=1)), 100, 24),
    "production": ("shipyard", "production", "Produktion", {"S": 80, "M": 120, "L": 160}, core(parts(4, 2, 1)), 150, 32),
    "repair": ("shipyard", "repair", "Reparatur", {"S": 45, "M": 90, "L": 180}, core(parts(2, 1, sensor_unit=1)), 100, 32),
    "construction": ("shipyard", "construction", "Konstruktion", {"S": 70, "M": 140, "L": 280}, core(parts(4, 2, 2)), 200, 32),
    "hangar": ("shipyard", "hangar", "Hangar", {"S": 80, "M": 160, "L": 320}, core(parts(0, 1, 1, hull_section=2)), 300, 32),
    "capacitor": ("electronics", "capacitor", "Kondensator", {"S": 40, "M": 60, "L": 100}, core(parts(1, 2, coolant=2)), 100, 24),
    "survey": ("electronics", "survey", "Vermessung", {"S": 25, "M": 50, "L": 100}, core(parts(1, 1, sensor_unit=1)), 100, 24),
    "transfer": ("electronics", "transfer", "Transfer", {"S": 30, "M": 60, "L": 120}, core(parts(2, 1, 1)), 100, 24),
    "utility": ("electronics", "utility", "Spezialmodul", {"S": 20, "M": 40, "L": 80}, core(parts(1, 2)), 80, 24),
}
SIZE_TIME = {"S": 1.0, "M": 1.5, "L": 3.0}

# Reactors (docs/reactors.md): mass per stage, variant mass factor.
REACTOR_MASS = [40, 55, 70, 85, 100, 110, 125, 150, 175, 200]
REACTOR_VARIANTS = {"standard": 1.0, "high_output": 1.5, "light": 0.6}
REACTOR_SIZE = ["S", "S", "S", "M", "M", "M", "M", "L", "L", "L"]


def reactor_parts(mass):
    k = max(1, round(mass / 35))
    return parts(k, k, k, coolant=k)


MODULE_GOODS = {}           # good id: (family, counted family, size)


def add_module(gid, family, counted, size, station, mass, inputs, seconds, energy, name, legal):
    good(gid, "module", mass / 4, mass, "secure", name, legal)
    MODULE_GOODS[gid] = (family, counted, size)
    group = "weapons" if station == "arsenal" else "modules"
    recipe(station, group, gid, 1, inputs, seconds, energy)


for family, (station, counted, name, masses, inputs, seconds, energy) in MODULES.items():
    legal = "restricted" if station == "arsenal" else "free"
    for size, mass in masses.items():
        add_module(f"{family}_{size.lower()}", family, counted, size, station, mass,
                   inputs[size], round(seconds * SIZE_TIME[size]), energy, f"{name} {size}", legal)
for stage, base in enumerate(REACTOR_MASS, 1):
    for variant, factor in REACTOR_VARIANTS.items():
        size = REACTOR_SIZE[stage - 1]
        add_module(f"reactor_{variant}_{stage}", "reactor", "reactor", size, "industry",
                   base * factor, reactor_parts(base * factor), round(150 * SIZE_TIME[size]), 32,
                   f"Reaktor {variant} {stage}", "free")

# -------------------------------------------------------------------- lines ---
# station: {line group: number of lines}
LINES = {
    "refinery": {"ore": 6, "ice": 4, "mineral": 3, "cooling": 1, "plate": 3},
    "chemistry": {"polymer": 3, "nutrients": 2, "propellant": 2, "extract": 1},
    "farm": {"field": 4, "garden": 2, "kitchen": 1},
    "electronics": {"wafer": 2, "optics": 1, "board": 2, "modules": 1},
    "industry": {"structure": 3, "cell": 1, "kit": 1, "modules": 1},
    "shipyard": {"section": 3, "modules": 1},
    "arsenal": {"ammo": 4, "weapons": 1},
    "manufactory": {"still": 2, "atelier": 1, "kitchen": 1, "jeweller": 1},
    "habitat": {"medicine": 1},
}
STATION_NAME = {
    "refinery": "Raffinerie", "chemistry": "Chemiewerk", "farm": "Farm",
    "electronics": "Elektronikwerk", "industry": "Industriewerk", "shipyard": "Werft",
    "arsenal": "Arsenal", "manufactory": "Manufaktur", "habitat": "Habitat",
}
GROUP_NAME = {
    "ore": "Erz/Schrott → Legierung", "ice": "Eis → Wasser", "mineral": "Silizium, Treibstoff",
    "cooling": "Kühlmittel", "plate": "Panzerplatte", "polymer": "Polymer",
    "nutrients": "Nährlösung", "propellant": "Treibladung", "extract": "Bio-Extrakt",
    "field": "Feldfrucht", "garden": "Faser, Kräuter", "kitchen": "Küche",
    "wafer": "Wafer", "optics": "Optik, Sensoreinheit", "board": "Elektronik",
    "modules": "Module", "structure": "Strukturteil", "cell": "Energiezelle",
    "kit": "Reparatursatz", "section": "Rumpfsektion", "ammo": "Munition",
    "weapons": "Waffen", "still": "Maische, Edelbrand", "atelier": "Gewebe, Mode",
    "jeweller": "Schliffstein, Schmuck, Holo-Kunst", "medicine": "Medikamente",
}

# ------------------------------------------------------------ building costs ---
# name: (size, hull_section, structure, electronics, power_cell, build seconds)
SHIPS = {
    "Sperber": ("S", 7, 9, 6, 4, 30), "Depesche": ("S", 8, 10, 6, 4, 30),
    "Lotse": ("S", 9, 11, 6, 4, 30), "Schwalbe": ("S", 10, 12, 6, 4, 30),
    "Libelle": ("S", 11, 14, 6, 4, 30), "Maulwurf": ("S", 12, 15, 6, 4, 30),
    "Storch": ("S", 13, 16, 6, 4, 30), "Habicht": ("S", 13, 17, 6, 4, 30),
    "Kompass": ("S", 14, 18, 6, 4, 30), "Hornisse": ("M", 10, 12, 12, 8, 60),
    "Passat": ("M", 17, 21, 12, 8, 60), "Dachs": ("M", 17, 22, 12, 8, 60),
    "Pelikan": ("M", 17, 22, 12, 8, 60), "Kranich": ("M", 18, 23, 12, 8, 60),
    "Kogge": ("M", 19, 24, 12, 8, 60), "Meridian": ("M", 20, 25, 12, 8, 60),
    "Biber": ("M", 21, 26, 12, 8, 60), "Amboss": ("M", 24, 30, 12, 8, 60),
    "Holk": ("L", 25, 32, 24, 16, 120), "Zisterne": ("L", 28, 35, 24, 16, 120),
    "Galeone": ("L", 31, 39, 24, 16, 120), "Albatros": ("L", 31, 39, 24, 16, 120),
    "Horizont": ("L", 39, 49, 24, 16, 120), "Polier": ("XL", 60, 75, 48, 32, 240),
    "Seeadler": ("XL", 62, 77, 48, 32, 240), "Horst": ("XXL", 90, 113, 72, 48, 240),
}
STRUCTURES = {
    "Satellit": ("-", 3, 4, 4, 2, 30), "Wachboje": ("-", 8, 10, 4, 4, 45),
    "Bastion": ("-", 16, 20, 8, 6, 90), "Zitadelle": ("-", 32, 40, 16, 12, 180),
    "Station": ("-", 60, 75, 32, 24, 300), "Wache/HQ": ("-", 100, 125, 56, 40, 420),
}
BUILD_GOODS = ["hull_section", "structure", "electronics", "power_cell"]
# Reference construction and replacement per hour.
SHIPS_PER_HOUR = {"S": 0.5, "M": 0.25, "L": 0.1, "XL": 0.02}
STRUCTURES_PER_HOUR = {"Satellit": 0.1, "Station": 0.02}
# Modules replaced per hour, family and size.
MODULES_PER_HOUR = {"S": 0.1, "M": 0.05, "L": 0.02}

# ------------------------------------------------------------------- demand ---
UPKEEP = {"power_cell": 1, "coolant": 1, "water": 2, "food": 2, "repair_kit": 0.25}

# One hour of fighting (two reference engagements):
# ammo: (magazines, rounds per M magazine)
COMBAT = {
    "cannon_ammo": (8, 300), "ap_ammo": (3, 150), "rail_slug": (2, 24),
    "rail_heavy": (1, 24), "rail_penetrator": (1, 24), "swarm_pack": (1, 8),
    "swarm_hunter": (0.5, 8), "swarm_area": (0.5, 8), "swarm_dense": (0.5, 6),
    "missile": (1, 8), "missile_chaser": (0.5, 8), "missile_breaker": (0.5, 8),
    "missile_hardened": (0.5, 6), "torpedo": (1, 3), "torpedo_siege": (0.5, 3),
    "torpedo_emp": (0.5, 3), "torpedo_light": (0.5, 5), "mine_contact": (0.5, 8),
    "mine_proximity": (0.5, 8), "mine_lure": (0.5, 4), "mine_sticky": (0.5, 8),
    "pd_ammo": (4, 120), "flak_ammo": (2, 120), "decoy": (4, 32),
}
ENGAGEMENTS_PER_HOUR = 2


def combat_packs():
    pack = {a[0]: a[1] for a in AMMO}
    return {aid: magazines * rounds / pack[aid] for aid, (magazines, rounds) in COMBAT.items()}


COMBAT_PACKS = combat_packs()


def construction_demand():
    need = {}

    def add(gid, amount):
        need[gid] = need.get(gid, 0) + amount

    for size, per_hour in SHIPS_PER_HOUR.items():
        rows = [v for v in SHIPS.values() if v[0] == size]
        for index, gid in enumerate(BUILD_GOODS, 1):
            add(gid, per_hour * sum(r[index] for r in rows) / len(rows))
    for name, per_hour in STRUCTURES_PER_HOUR.items():
        for index, gid in enumerate(BUILD_GOODS, 1):
            add(gid, per_hour * STRUCTURES[name][index])
    members = {}
    for gid, (family, _counted, size) in MODULE_GOODS.items():
        members.setdefault((family, size), []).append(gid)
    for (_family, size), ids in members.items():
        for gid in ids:
            add(gid, MODULES_PER_HOUR[size] / len(ids))
    return need


DEMAND = {
    "Unterhalt": {k: v * MANNED_SITES for k, v in UPKEEP.items()},
    "Habitat, Bevölkerung": {"food": 150, "water": 40, "medicine": 16, "spirits": 8, "delicacies": 10,
                             "fashion": 3, "perfume": 3, "jewelry": 1, "holo_art": 1},
    "Beide Hauptquartiere": {"delicacies": 2, "spirits": 2, "jewelry": 0.5, "holo_art": 0.5,
                             "perfume": 1, "fashion": 0.5},
    "Passagiere (Proviant)": {"food": 20, "delicacies": 3, "spirits": 2},
    "Wache, Plattformen, Satelliten": {"medicine": 4, "repair_kit": 4, "power_cell": 4},
    "Gefechte (Munition)": COMBAT_PACKS,
    "Forschung": {"sensor_unit": 3, "optics": 2, "electronics": 3, "gemstone": 1},
    "Schiffbau und Ersatz": construction_demand(),
}


# ------------------------------------------------------------------- prices ---
def nice(x):
    if x < 100:
        return int(math.ceil(x - 1e-9))
    step = 5 if x < 1000 else 10
    return int(math.ceil(x / step - 1e-9) * step)


PRIMARY = {}
for r in RECIPES:
    PRIMARY.setdefault(r[2], r)
PRICE = dict(RAW_PRICE)


def price(gid, seen=()):
    if gid in PRICE:
        return PRICE[gid]
    assert gid not in seen, f"recipe cycle at {gid}: {seen}"
    assert gid in PRIMARY, f"no source for {gid}"
    _st, _grp, _out, qty, inputs, seconds, energy = PRIMARY[gid]
    cost = sum(price(k, seen + (gid,)) * v for k, v in inputs.items())
    cost += seconds * energy * CR_PER_ENERGY
    PRICE[gid] = nice(cost / qty * FACTOR[GOODS[gid][0]])
    return PRICE[gid]


for g in GOODS:
    price(g)


def mid(base, stock, target):
    scarce = 1 - min(max(stock / target, 0), 1)
    return base * (MID_FULL + (MID_EMPTY - MID_FULL) * scarce)


def quote(base, stock, target, n, side, spread=SPREAD):
    if side == "ask":
        total = sum(mid(base, stock - k - 0.5, target) for k in range(n))
        return math.ceil(total * (1 + spread) - 1e-6)
    total = sum(mid(base, stock + k + 0.5, target) for k in range(n))
    return math.floor(total * (1 - spread) + 1e-6)


ASK_FULL = MID_FULL * (1 + SPREAD)      # cheapest a station sells
BID_EMPTY = MID_EMPTY * (1 - SPREAD)    # most a station pays


# ------------------------------------------------------------ flows at need ---
def topological(goods):
    order, seen = [], set()

    def visit(gid):
        if gid in seen:
            return
        seen.add(gid)
        if gid in PRIMARY:
            for k in PRIMARY[gid][4]:
                visit(k)
        order.append(gid)

    for gid in goods:
        visit(gid)
    return order


def total_demand():
    need = {g: 0.0 for g in GOODS}
    for section in DEMAND.values():
        for gid, amount in section.items():
            need[gid] += amount
    for gid in reversed(topological(GOODS)):
        if gid in PRIMARY:
            _st, _grp, _out, qty, inputs, _s, _e = PRIMARY[gid]
            for k, v in inputs.items():
                need[k] += need[gid] / qty * v
    return need


NEED = total_demand()


def group_seconds():
    """Line seconds per hour that the reference demand asks of each group."""
    out = {(st, grp): 0.0 for st, groups in LINES.items() for grp in groups}
    for gid, (st, grp, _o, qty, _i, seconds, _e) in PRIMARY.items():
        out[(st, grp)] += NEED[gid] / qty * seconds
    return out


BUSY = group_seconds()


def utilisation(station, group):
    return BUSY[(station, group)] / (LINES[station][group] * 3600)


def full_load(station):
    """Output and input per hour with every line busy, in the reference mix."""
    out, used = {}, {}
    for gid, (st, grp, _o, qty, inputs, _s, _e) in PRIMARY.items():
        if st != station:
            continue
        runs = LINES[st][grp] * 3600 / BUSY[(st, grp)] * NEED[gid] / qty
        out[gid] = out.get(gid, 0) + runs * qty
        for k, v in inputs.items():
            used[k] = used.get(k, 0) + runs * v
    return out, used


def reference_use(station):
    used = {}
    for gid, (st, _grp, _o, qty, inputs, _s, _e) in PRIMARY.items():
        if st == station:
            for k, v in inputs.items():
                used[k] = used.get(k, 0) + NEED[gid] / qty * v
    return used


FULL = {st: full_load(st) for st in LINES}

# supplier, good, consumer station or consumer group of DEMAND
SUPPLY = [
    ("refinery", "water", "farm"), ("refinery", "water", "chemistry"),
    ("refinery", "water", "electronics"), ("refinery", "alloy", "industry"),
    ("refinery", "alloy", "electronics"), ("refinery", "alloy", "arsenal"),
    ("refinery", "hull_plate", "shipyard"), ("chemistry", "nutrients", "farm"),
    ("chemistry", "polymer", "refinery"), ("chemistry", "polymer", "electronics"),
    ("chemistry", "propellant", "arsenal"), ("farm", "crops", "manufactory"),
    ("farm", "food", "Habitat, Bevölkerung"), ("electronics", "electronics", "arsenal"),
    ("electronics", "electronics", "industry"), ("industry", "structure", "shipyard"),
    ("industry", "power_cell", "Unterhalt"), ("shipyard", "hull_section", "Schiffbau und Ersatz"),
    ("habitat", "medicine", "Habitat, Bevölkerung"),
]


def supply_rows():
    rows = []
    for supplier, gid, consumer in SUPPLY:
        produced = FULL[supplier][0][gid]
        if consumer in LINES:
            at_full = FULL[consumer][1][gid]
            at_ref = reference_use(consumer)[gid]
            label = STATION_NAME[consumer]
        else:
            at_full = at_ref = DEMAND[consumer][gid]
            label = consumer
        rows.append((supplier, gid, consumer, label, produced, at_full,
                     produced / at_full, at_ref, produced / at_ref))
    return rows


# -------------------------------------------------------------------- build ---
def chain(amounts):
    """Every good and every line second needed to make `amounts` from raw."""
    need = dict(amounts)
    seconds = {}
    for gid in reversed(topological(amounts)):
        if gid in PRIMARY:
            st, grp, _o, qty, inputs, s, _e = PRIMARY[gid]
            runs = math.ceil(need[gid] / qty - 1e-9)
            seconds[(st, grp)] = seconds.get((st, grp), 0) + runs * s
            for k, v in inputs.items():
                need[k] = need.get(k, 0) + runs * v
    return need, seconds


def build_row(name, entry):
    _size, sections, structure, electronics, cells, build = entry
    amounts = dict(zip(BUILD_GOODS, (sections, structure, electronics, cells)))
    need, seconds = chain(amounts)
    stage = {key: s / LINES[key[0]][key[1]] for key, s in seconds.items()}
    worst = max(stage, key=stage.get)
    raw_volume = sum(GOODS[k][1] * need.get(k, 0) for k in RAW_PRICE)
    value = sum(PRICE[k] * v for k, v in amounts.items())
    return {"name": name, "value": value, "raw_volume": raw_volume,
            "trips": math.ceil(raw_volume / MINER_VOLUME), "minutes": stage[worst] / 60,
            "bottleneck": worst, "build": build}


# -------------------------------------------------------------------- money ---
def money_flows():
    """Value per hour at base price, per producing station."""
    out = {}
    upkeep = sum(PRICE[k] * v for k, v in UPKEEP.items())
    for st in LINES:
        revenue = spent = 0.0
        for gid, (s, _g, _o, qty, inputs, _t, _e) in PRIMARY.items():
            if s == st:
                revenue += NEED[gid] * PRICE[gid]
                spent += NEED[gid] / qty * sum(PRICE[k] * v for k, v in inputs.items())
        out[st] = (revenue, spent, upkeep)
    return out


def final_value():
    return sum(PRICE[k] * v for d in DEMAND.values() for k, v in d.items())


def money_run(hours, player_share):
    """Closed money loop with a player who hoards a share of all sales."""
    final = final_value()
    start = 8 * final
    ceiling = 2 * start
    treasury, player, issued = start, 0.0, start
    level = 1.0
    for _ in range(hours):
        level = min(1.0, treasury / final)
        budget = final * level
        skim = budget * player_share
        treasury += -budget + (budget - skim)   # surplus flows back
        player += skim
        floor = 0.8 * start
        if treasury < floor and issued < ceiling:
            add = min(floor - treasury, ceiling - issued)
            treasury += add
            issued += add
    return start, issued, treasury, player, level


# ------------------------------------------------------- orders and freight ---
# Station production with orders and visible freighters (section 5.8 to 5.10).
# The tables above stay the reference design; the values here are what the game
# consumes and carries while there are no modules, passengers or NPC fights.

# What the planet takes from the trade station per hour.  It replaces the
# passengers and, until ships and stations shoot ammunition away, the fights.
PLANET = {"food": 20, "medicine": 30, "repair_kit": 20, "spirits": 6, "delicacies": 10,
          "perfume": 4, "fashion": 4, "jewelry": 2, "holo_art": 2, **COMBAT_PACKS}

# The 18 manned stations, one of each kind, as they stand in the home sector
# (crates/game/src/screens.rs): key, German name, position (x, z).
INNER = ["trade", "refinery", "exchange", "industry", "depot", "habitat", "guard",
         "headquarters", "research", "farm", "outfitter"]
OUTER = ["chemistry", "electronics", "arsenal", "manufactory", "shipyard"]


def ring(keys, radius, turn):
    out = {}
    for index, key in enumerate(keys):
        angle = math.tau * (index + turn) / len(keys)
        out[key] = (math.sin(angle) * radius, -math.cos(angle) * radius)
    return out


PLACES = {**ring(INNER, 1500, 0.0), **ring(OUTER, 2300, 0.5),
          "salvage": (-760, 140), "sector_hq": (0, 850)}
SITE_NAME = {**STATION_NAME, "trade": "Handelszentrum", "exchange": "Rohstoffbörse",
             "depot": "Depot", "guard": "Wache", "headquarters": "Hauptquartier",
             "research": "Forschung", "outfitter": "Ausstatter", "salvage": "Bergungsstation",
             "sector_hq": "Sektor-HQ"}
# Terminal cells of the stations (station_data.rs).
CELLS = {"salvage": 8, "trade": 28, "refinery": 12, "industry": 16, "depot": 16, "habitat": 8,
         "guard": 8, "headquarters": 12, "farm": 8, "outfitter": 6, "exchange": 20,
         "sector_hq": 12, "research": 4, "chemistry": 8, "electronics": 8, "arsenal": 8,
         "manufactory": 6, "shipyard": 8}

# A station orders when its stock and what is on the way cover less than this.
REORDER_HOURS = 1
# It fills up to so many hours: inputs, upkeep, finished goods for the planet.
TARGET_HOURS = {"input": 4, "upkeep": 12, "planet": 4}
OUTPUT_HOURS = 2            # a producer makes its goods up to this stock
# Freighter: Kogge, four large containers, the largest that fits every terminal.
FREIGHTER = "Kogge"
PLACES_PER_FREIGHTER = 4
CONTAINER_VOLUME = 100
CRUISE = 180.0              # u/s on average, with turning and the approach
STOP_SECONDS = 90           # release, stow, hand out, fetch
FREIGHTER_LOAD = 0.5        # share of its time a freighter is to be busy
FREIGHTER_SPARE = 1         # one more for bursts and for orders the player lets lie
EMPTIES_PER_STATION = 2     # empty containers in the cells at the start


def game_demand():
    """Final demand of the game per hour, by station."""
    out = {}

    def add(site, gid, amount, kind):
        if amount > 0:
            have = out.get((site, gid), (0.0, kind))[0]
            out[(site, gid)] = (have + amount, kind)

    for site in PLACES:
        for gid, amount in UPKEEP.items():
            add(site, gid, amount, "upkeep")
    for gid, amount in DEMAND["Habitat, Bevölkerung"].items():
        add("habitat", gid, amount, "input")
    for gid, amount in DEMAND["Beide Hauptquartiere"].items():
        add("headquarters", gid, amount / 2, "input")
        add("sector_hq", gid, amount / 2, "input")
    for gid, amount in DEMAND["Wache, Plattformen, Satelliten"].items():
        add("guard", gid, amount, "input")
    for gid, amount in DEMAND["Forschung"].items():
        add("research", gid, amount, "input")
    for gid, amount in PLANET.items():
        add("trade", gid, amount, "planet")
    return out


def game_need():
    """Units per hour of every good to satisfy `game_demand` (no modules)."""
    need = {g: 0.0 for g in GOODS}
    for (_site, gid), (amount, _kind) in game_demand().items():
        need[gid] += amount
    for gid in reversed(topological(GOODS)):
        if gid in PRIMARY and GOODS[gid][0] != "module":
            _st, _grp, _out, qty, inputs, _s, _e = PRIMARY[gid]
            for k, v in inputs.items():
                need[k] += need[gid] / qty * v
    return need


GAME_NEED = game_need()


def game_utilisation():
    out = {}
    for gid, (st, grp, _o, qty, _i, seconds, _e) in PRIMARY.items():
        if GOODS[gid][0] != "module":
            out[(st, grp)] = out.get((st, grp), 0) + GAME_NEED[gid] / qty * seconds / (LINES[st][grp] * 3600)
    return out


def flows():
    """What is carried per hour: (good, from, to) -> (units, kind).  Raw goods
    come to their users as a fixed inflow and are not carried."""
    out = {}

    def add(gid, dst, amount, kind):
        if gid in RAW_PRICE or amount <= 0 or PRIMARY[gid][0] == dst:
            return
        key = (gid, PRIMARY[gid][0], dst)
        have, first = out.get(key, (0.0, kind))
        out[key] = (have + amount, first)

    for gid, (st, _grp, _o, qty, inputs, _s, _e) in PRIMARY.items():
        if GOODS[gid][0] != "module":
            for k, v in inputs.items():
                add(k, st, GAME_NEED[gid] / qty * v, "input")
    for (site, gid), (amount, kind) in game_demand().items():
        add(gid, site, amount, kind)
    return out


def lot(gid, rate, kind):
    """Units of one order: from the reorder point up to the target, at most one
    container."""
    full = int(CONTAINER_VOLUME / GOODS[gid][1] + 1e-9)
    return max(1, min(full, math.ceil(rate * (TARGET_HOURS[kind] - REORDER_HOURS) - 1e-9)))


def freight():
    """Figures per hour of the freight in the home sector."""
    orders, volume, pairs = 0.0, 0.0, {}
    for (gid, src, dst), (rate, kind) in flows().items():
        per_hour = rate / lot(gid, rate, kind)
        orders += per_hour
        volume += rate * GOODS[gid][1]
        pairs.setdefault((src, dst), []).append(per_hour)
    # One trip serves one pair of stations; bundling is limited by what is due.
    trips = sum(max(max(rates), sum(rates) / PLACES_PER_FREIGHTER) for rates in pairs.values())
    leg = sum(math.dist(PLACES[a], PLACES[b]) for a, b in pairs) / len(pairs)
    seconds = 2 * leg / CRUISE + 2 * STOP_SECONDS
    per_freighter = 3600 / seconds
    return {"relations": len(flows()), "pairs": len(pairs), "volume": volume, "orders": orders,
            "trips": trips, "leg": leg, "seconds": seconds, "per_freighter": per_freighter,
            "needed": math.ceil(trips / (per_freighter * FREIGHTER_LOAD)),
            "freighters": math.ceil(trips / (per_freighter * FREIGHTER_LOAD)) + FREIGHTER_SPARE}


def check_freight():
    fail = []
    for (st, grp), used in game_utilisation().items():
        if used > MAX_UTILISATION:
            fail.append(f"game demand: line group {st}/{grp}: {used:.0%}")
    for gid in PLANET:
        if GOODS[gid][0] not in ("end", "luxury", "ammo"):
            fail.append(f"planet takes {gid}, which is no finished good")
    for gid, data in GOODS.items():
        if data[0] in ("end", "luxury", "ammo") and gid not in PLANET:
            fail.append(f"planet does not take {gid}")
    if set(PLACES) != set(CELLS) or len(PLACES) != MANNED_SITES:
        fail.append("station list of the freight does not fit")
    for site, cells in CELLS.items():
        if cells < PLACES_PER_FREIGHTER:
            fail.append(f"{site}: {cells} cells are too few for one freighter")
    figures = freight()
    if not 2 <= figures["freighters"] <= 8:
        fail.append(f"{figures['freighters']} freighters")
    return fail


# ------------------------------------------------------------------- checks ---
def kind(gid):
    """What principle 6 counts: all ammunition is one kind, a module family one."""
    tier = GOODS[gid][0]
    if tier == "ammo":
        return "ammo"
    if tier == "module":
        return MODULE_GOODS[gid][1]
    return gid


def kind_shares():
    kinds = {}
    for gid, r in PRIMARY.items():
        kinds.setdefault(r[0], set()).add(kind(gid))
    total = sum(len(v) for v in kinds.values())
    return {st: (len(v), len(v) / total) for st, v in kinds.items()}


def ammo_line_seconds():
    return sum(COMBAT_PACKS[a[0]] / a[6] * a[8] for a in AMMO)


def check_code():
    """Ammunition and ship costs must agree with the simulation crate."""
    fail = []
    weapons = ROOT / "crates/simulation/src/weapons.rs"
    if weapons.exists():
        found = re.findall(r'ammo!\(\w+,\s*"(\w+)",\s*"[^"]*",\s*(\d+),\s*([\d.]+),\s*([\d.]+),\s*([\d.]+)',
                           weapons.read_text(encoding="utf-8"))
        mine = {a[0]: (a[1], a[2], a[3], PRICE[a[0]]) for a in AMMO}
        for aid, *numbers in found:
            have = tuple(float(x) for x in numbers)
            if aid not in mine or tuple(float(x) for x in mine[aid]) != have:
                fail.append(f"weapons.rs {aid}: {have} != {mine.get(aid)}")
        if len(found) != len(AMMO):
            fail.append(f"weapons.rs has {len(found)} ammunition types, table has {len(AMMO)}")
    costs = ROOT / "crates/simulation/src/build_costs.rs"
    if costs.exists():
        rows = re.findall(r'cost\("[\w.]+",\s*(\d+),\s*(\d+),\s*(\d+),\s*(\d+),\s*(\d+)\),\s*// (\w+)',
                          costs.read_text(encoding="utf-8"))
        for *numbers, name in rows:
            if name not in SHIPS or tuple(int(x) for x in numbers) != SHIPS[name][1:]:
                fail.append(f"build_costs.rs {name} differs")
    return fail


def checks():
    fail = []
    used = {k for r in RECIPES for k in r[4]}
    consumed = {k for d in DEMAND.values() for k, v in d.items() if v > 0}
    for gid in GOODS:
        if gid not in PRIMARY and gid not in RAW_PRICE:
            fail.append(f"no source: {gid}")
        if gid not in used and gid not in consumed:
            fail.append(f"no sink: {gid}")
    have = set(RAW_PRICE)
    while True:
        new = {r[2] for r in RECIPES if set(r[4]) <= have} - have
        if not new:
            break
        have |= new
    fail += [f"not producible from raw: {g}" for g in set(GOODS) - have]
    for st, grp, out, qty, inputs, seconds, energy in RECIPES:
        out_value = PRICE[out] * qty
        in_value = sum(PRICE[k] * v for k, v in inputs.items())
        cost = seconds * energy * CR_PER_ENERGY
        if ASK_FULL * out_value <= BID_EMPTY * in_value + cost:
            fail.append(f"worst-case loss: {st} {out}: {out_value} from {in_value}")
        if energy > LINE_CLASS["L"]:
            fail.append(f"line class exceeded: {out}")
        if set(inputs) <= set(RAW_PRICE) and GOODS[out][0] not in ("refined", "intermediate"):
            fail.append(f"shortcut raw -> {out}")
        if grp not in LINES[st]:
            fail.append(f"no line for {st}/{grp}")
    # price model: no profit from buying and selling at one station or from splitting
    for base in (7, 38, 385, 1120):
        for target in (1, 5, 8, 50, 400):
            for stock in sorted({1, max(1, target // 2), target, 2 * target}):
                for n in sorted({1, 2, max(1, stock // 2), stock}):
                    if n > stock:
                        continue
                    for spread in (SPREAD, SPREAD_TRADE):
                        buy = quote(base, stock, target, n, "ask", spread)
                        if quote(base, stock - n, target, n, "bid", spread) >= buy:
                            fail.append(f"round trip pays {base} {target} {stock} {n}")
                        if quote(base, stock, target, n, "bid", spread) >= quote(base, stock + n, target, n, "ask", spread):
                            fail.append(f"reverse trip pays {base} {target} {stock} {n}")
                        if n > 1:
                            half = n // 2
                            split = (quote(base, stock, target, half, "ask", spread)
                                     + quote(base, stock - half, target, n - half, "ask", spread))
                            if split < buy:
                                fail.append(f"split buy cheaper {base} {target} {stock} {n}")
    # wrecks never give back more than the item was worth
    worst = max(math.floor(SALVAGE_SHARE * PRICE[g] / PRICE["salvage"]) / 3 * PRICE["alloy"] / PRICE[g]
                for g in GOODS)
    if worst >= 0.55:
        fail.append(f"salvage loop recovers {worst:.2f}")
    # no bottleneck in the reference sector, every producer pays its upkeep
    for st, groups in LINES.items():
        for grp in groups:
            u = utilisation(st, grp)
            if not 0 < u <= MAX_UTILISATION:
                fail.append(f"line group {st}/{grp}: {u:.0%}")
    for st, (revenue, spent, upkeep) in money_flows().items():
        if revenue - spent < upkeep:
            fail.append(f"{st}: margin {revenue - spent:.0f} below upkeep {upkeep:.0f}")
    for share in (0.0, 0.05, 0.22):
        start, issued, _treasury, _player, level = money_run(2000, share)
        if issued > 2 * start + 1:
            fail.append("money grows without bound")
        if share == 0.0 and level < 1.0:
            fail.append("closed loop starves without a player")
    # supply ratios: one producer covers its consumer with room to spare
    for row in supply_rows():
        if row[8] < 1.2:
            fail.append(f"{row[1]} -> {row[3]}: only {row[8]:.2f} at reference")
    water_farm = next(r for r in supply_rows() if r[1] == "water" and r[2] == "farm")
    if water_farm[6] < 2.5:
        fail.append(f"refinery water feeds only {water_farm[6]:.1f} farms")
    # ammunition: one engagement is rebuilt within a quarter of an hour
    if ammo_line_seconds() / ENGAGEMENTS_PER_HOUR / LINES["arsenal"]["ammo"] > 900:
        fail.append("ammunition lines too slow for the reference fighting")
    # building material in reasonable time
    for name, entry, limit in [("Lotse", SHIPS["Lotse"], 10), ("Station", STRUCTURES["Station"], 45),
                               ("Horst", SHIPS["Horst"], 75)]:
        minutes = build_row(name, entry)["minutes"]
        if minutes > limit:
            fail.append(f"{name}: material takes {minutes:.0f} min")
    # principle 6: no station makes more than a fifth of the kinds of goods
    for st, share in kind_shares().items():
        if share[1] > 0.2:
            fail.append(f"{st} makes {share[1]:.0%} of all goods")
    return fail + check_freight() + check_code()


# ------------------------------------------------------------------- tables ---
def num(x, digits=0):
    if digits == 0:
        return f"{x:,.0f}".replace(",", " ")
    return f"{x:.{digits}f}".replace(".", ",")


def dec(x):
    return f"{x:g}".replace(".", ",")


def percent(x):
    return f"{100 * x:.0f} %"


def table(header, rows, align=None):
    align = align or ["---"] * len(header)
    lines = ["| " + " | ".join(header) + " |", "|" + "|".join(align) + "|"]
    lines += ["| " + " | ".join(str(c) for c in row) + " |" for row in rows]
    return "\n".join(lines)


R = "---:"
SHORT_DEMAND = {"Unterhalt": "Unterhalt", "Habitat, Bevölkerung": "Habitat", "Beide Hauptquartiere": "HQ",
                "Passagiere (Proviant)": "Passagiere", "Wache, Plattformen, Satelliten": "Wache",
                "Gefechte (Munition)": "Gefechte", "Forschung": "Forschung", "Schiffbau und Ersatz": "Schiffbau"}


def station_of(gid):
    if gid == "salvage":
        return "Wracks, Bergung"
    if gid in RAW_PRICE:
        return "Förderschiffe"
    return STATION_NAME[PRIMARY[gid][0]]


def sinks(gid):
    users = []
    for r in RECIPES:
        if gid in r[4]:
            tier = GOODS[r[2]][0]
            entry = "Module" if tier == "module" else "Munition" if tier == "ammo" else GOODS[r[2]][5]
            if entry not in users:
                users.append(entry)
    users += [SHORT_DEMAND[n] for n, d in DEMAND.items() if d.get(gid)]
    return ", ".join(users)


def goods_table(tier):
    rows = []
    for gid, (t, vol, mass, store, _legal, name) in GOODS.items():
        if t == tier:
            rows.append([f"`{gid}`", name, f"{dec(vol)} / {dec(mass)}", PRICE[gid], store,
                         f"{station_of(gid)} → {sinks(gid)}"])
    return table(["ID", "Gut", "Volumen / Masse", "Preis", "Lager", "Quelle → Verbrauch"], rows)


def inputs_text(inputs):
    return ", ".join(f"{v} `{k}`" for k, v in inputs.items())


def ammo_table():
    rows = []
    for aid, pack, vol, mass, name, weapon_name, qty, inputs, seconds, energy in AMMO:
        rows.append([f"`{aid}`", f"{name} ({pack} · {weapon_name})", f"{dec(vol)} / {dec(mass)}",
                     f"{qty} ← {inputs_text(inputs)}", seconds, energy, PRICE[aid], dec(COMBAT_PACKS[aid])])
    return table(["ID", "Paket (Inhalt · Waffe)", "Volumen / Masse", "Rezept: Pakete ← Eingänge", "s", "E/s",
                  "Preis", "Bedarf/h"], rows, ["---", "---", "---", "---", R, R, R, R])


def recipe_table(station):
    rows = [[f"{qty} `{out}`", inputs_text(inputs), seconds, energy]
            for st, _grp, out, qty, inputs, seconds, energy in RECIPES
            if st == station and GOODS[out][0] not in ("module", "ammo")]
    return table([STATION_NAME[station], "Eingänge", "s", "E/s"], rows, ["---", "---", R, R])


ABBR = {"structure": "St", "electronics": "El", "power_cell": "Ez", "sensor_unit": "Se",
        "optics": "Op", "coolant": "Km", "hull_section": "Rs"}


def module_table(station):
    rows = []
    for family, (st, _counted, name, masses, inputs, seconds, energy) in MODULES.items():
        if st != station:
            continue
        def cell(value):
            return " / ".join(str(value(s)) if s in masses else "–" for s in "SML")
        smallest = next(s for s in "SML" if s in masses)
        recipe_text = "·".join(f"{v} {ABBR[k]}" for k, v in inputs[smallest].items())
        rows.append([f"`{family}`", name, f"{smallest}: {recipe_text}",
                     cell(lambda s: PRICE[f"{family}_{s.lower()}"]), cell(lambda s: masses[s]),
                     round(seconds * SIZE_TIME[smallest]), energy])
    return table(["Familie", "Name", "Zutaten kleinste Größe", "Preis S / M / L", "Masse S / M / L", "s", "E/s"],
                 rows, ["---", "---", "---", R, R, R, R])


def reactor_table():
    rows = []
    for stage, base in enumerate(REACTOR_MASS, 1):
        size = REACTOR_SIZE[stage - 1]
        cells = [f"{reactor_parts(base * factor)['structure']} · {PRICE[f'reactor_{variant}_{stage}']}"
                 for variant, factor in REACTOR_VARIANTS.items()]
        rows.append([stage, size, round(150 * SIZE_TIME[size])] + cells)
    return table(["Stufe", "Größe", "s", "Standard: Anzahl · Preis", "Hochleistung", "Leicht"],
                 rows, [R, "---", R, R, R, R])


def group_recipes(station, group):
    return [r for r in PRIMARY.values() if r[0] == station and r[1] == group]


def lines_table():
    rows = []
    for st, groups in LINES.items():
        for grp, count in groups.items():
            recipes = group_recipes(st, grp)
            energy = max(r[6] for r in recipes)
            cls = next(c for c, e in LINE_CLASS.items() if energy <= e)
            if grp in ("modules", "weapons", "ammo"):
                done = sum(FULL[st][0][r[2]] for r in recipes)
                out = f"{num(done)} {'Pakete' if grp == 'ammo' else 'Module'}"
            else:
                out = " + ".join(f"{num(FULL[st][0][r[2]])} `{r[2]}`" for r in recipes)
            rows.append([STATION_NAME[st], GROUP_NAME[grp], f"{count} × {cls}", out,
                         percent(utilisation(st, grp))])
    return table(["Station", "Liniengruppe", "Linien", "Volllast je Stunde", "Auslastung Referenz"],
                 rows, ["---", "---", "---", "---", R])


def energy_table():
    rows = []
    for st, groups in LINES.items():
        total = sum(count * max(r[6] for r in group_recipes(st, grp)) for grp, count in groups.items())
        rows.append([STATION_NAME[st], sum(groups.values()), total])
    return table(["Station", "Linien", "Fabrikenergie bei Volllast (E/s)"], rows, ["---", R, R])


def supply_table():
    rows = []
    for supplier, gid, consumer, label, produced, at_full, ratio_full, at_ref, ratio_ref in supply_rows():
        full = num(ratio_full, 1) if consumer in LINES else "–"
        rows.append([f"1 {STATION_NAME[supplier]}", GOODS[gid][5], label, num(produced), num(at_ref),
                     full, num(ratio_ref, 1)])
    return table(["Eine Station", "liefert", "an", "Volllast/h", "Bedarf Abnehmer im Referenzbetrieb/h",
                  "N bei Volllast beider", "N im Referenzbetrieb"], rows, ["---", "---", "---", R, R, R, R])


def demand_table():
    rows = []
    for name, section in DEMAND.items():
        value = sum(PRICE[k] * v for k, v in section.items())
        if name == "Unterhalt":
            text = "je Standort " + ", ".join(f"{dec(v)} `{k}`" for k, v in UPKEEP.items()) + f"; × {MANNED_SITES}"
        elif name == "Gefechte (Munition)":
            text = (f"{ENGAGEMENTS_PER_HOUR} Referenzgefechte, {num(sum(section.values()))} Pakete "
                    "aller 24 Sorten (Tabelle in 3.2)")
        elif name == "Schiffbau und Ersatz":
            ships = ", ".join(f"{dec(v)} {k}" for k, v in SHIPS_PER_HOUR.items())
            modules = ", ".join(f"{dec(v)} {k}" for k, v in MODULES_PER_HOUR.items())
            goods = ", ".join(f"{num(section[g])} `{g}`" for g in BUILD_GOODS)
            text = (f"Schiffe {ships}; 0,1 Satelliten, 0,02 Stationen (zusammen {goods}); "
                    f"je Modulfamilie und Größe {modules}")
        else:
            text = ", ".join(f"{dec(v)} `{k}`" for k, v in section.items())
        rows.append([name, text, num(value)])
    rows.append(["**Summe**", "", f"**{num(final_value())}**"])
    return table(["Verbraucher", "Menge je Stunde", "Wert je Stunde"], rows, ["---", "---", R])


MINER = {"ore": "Dachs", "ice": "Dachs", "silicate": "Dachs", "crystal_raw": "Dachs", "gas": "Pelikan"}


def fleet():
    trips = {}
    for gid, miner in MINER.items():
        trips[miner] = trips.get(miner, 0) + NEED[gid] * GOODS[gid][1] / MINER_VOLUME
    return trips


def raw_table():
    rows = []
    for gid, miner in MINER.items():
        volume = NEED[gid] * GOODS[gid][1]
        rows.append([GOODS[gid][5], num(NEED[gid]), num(volume), num(volume / MINER_VOLUME, 1), miner])
    for miner, trips in fleet().items():
        rows.append([f"**Flotte {miner}**", "", "", f"**{num(trips, 1)}**",
                     f"**{math.ceil(trips / TRIPS_PER_HOUR)} Schiffe**"])
    return table(["Rohstoff", "Bedarf/h", "Volumen/h", "Fahrten/h", "Schiff"], rows, ["---", R, R, R, "---"])


def station_value_table():
    kinds = kind_shares()
    values = {st: sum(NEED[g] * PRICE[g] for g, r in PRIMARY.items() if r[0] == st) for st in LINES}
    total = sum(values.values())
    rows = [[STATION_NAME[st], kinds[st][0], percent(kinds[st][1]), num(values[st]), percent(values[st] / total)]
            for st in sorted(LINES, key=lambda s: -kinds[s][0])]
    rows.append(["**Summe**", f"**{sum(v[0] for v in kinds.values())}**", "", f"**{num(total)}**", ""])
    return table(["Station", "Güterarten", "Anteil Güter", "Wert je Stunde", "Anteil Wert"], rows,
                 ["---", R, R, R, R])


def inputs_table():
    rows = []
    for st in LINES:
        inputs, outputs = [], []
        for r in RECIPES:
            if r[0] != st:
                continue
            inputs += [k for k in r[4] if k not in inputs]
            out = kind(r[2])
            out = "24 Munitionssorten" if out == "ammo" else f"Module `{MODULE_GOODS[r[2]][0]}`" if GOODS[r[2]][0] == "module" else f"`{out}`"
            if out not in outputs:
                outputs.append(out)
        rows.append([STATION_NAME[st], ", ".join(f"`{k}`" for k in inputs), ", ".join(outputs)])
    return table(["Station", "Eingänge", "Ausgänge"], rows)


def money_table():
    rows = [[STATION_NAME[st], num(revenue), num(spent), num(upkeep), num(revenue - spent - upkeep)]
            for st, (revenue, spent, upkeep) in money_flows().items()]
    return table(["Station", "Erlös/h", "Einkauf/h", "Unterhalt/h", "Überschuss/h"], rows, ["---", R, R, R, R])


def build_table(entries):
    rows = []
    for name, entry in entries.items():
        b = build_row(name, entry)
        _size, sections, structure, electronics, cells, _build = entry
        st, grp = b["bottleneck"]
        rows.append([name, f"{sections} / {structure} / {electronics} / {cells}", num(b["value"]),
                     num(b["raw_volume"]), b["trips"], num(b["minutes"]),
                     f"{STATION_NAME[st]}: {GROUP_NAME[grp]}", b["build"]])
    return table(["Objekt", "Rs / St / El / Ez", "Warenwert", "Rohstoffvolumen", "Schürffahrten",
                  "Material ab leerem Lager (min)", "Engpass", "Bauzeit s"], rows,
                 ["---", "---", R, R, R, R, "---", R])


def ammo_supply_table():
    lines = LINES["arsenal"]["ammo"]
    seconds = ammo_line_seconds()
    value = sum(PRICE[k] * v for k, v in COMBAT_PACKS.items())
    rows = [["Ein Referenzgefecht nachfertigen", f"{num(seconds / lines / ENGAGEMENTS_PER_HOUR / 60, 1)} min auf {lines} Linien"],
            ["Zielbestand des Arsenals (2 h Referenz)", f"{2 * ENGAGEMENTS_PER_HOUR} Gefechte sofort lieferbar"],
            ["Gefechte je Stunde bei Volllast", num(lines * 3600 / (seconds / ENGAGEMENTS_PER_HOUR))],
            ["Munitionswert je Gefecht", num(value / ENGAGEMENTS_PER_HOUR)]]
    for label, aid, packs in [("Autokanone M (300 Schuss)", "cannon_ammo", 15), ("Lenkraketen M (8)", "missile", 8),
                              ("Schwarm M (8)", "swarm_pack", 8), ("Railkanone M (24)", "rail_slug", 6),
                              ("Torpedorohr L (3)", "torpedo", 3), ("Punktverteidigung M (120)", "pd_ammo", 3)]:
        a = next(x for x in AMMO if x[0] == aid)
        rows.append([f"Eine Linie füllt: {label}", f"{num(3600 / a[8] * a[6] / packs)} Magazine je Stunde"])
    return table(["Frage", "Ergebnis"], rows, ["---", R])


# good, label, source target hours, sink target hours, sink (None = all need)
ROUTES = [("ore", "Börse → Raffinerie", 8, 2, None),
          ("alloy", "Raffinerie → Industriewerk", 2, 4, "industry"),
          ("food", "Farm → Habitat", 2, 4, "Habitat, Bevölkerung"),
          ("electronics", "Elektronikwerk → Arsenal", 2, 4, "arsenal"),
          ("spirits", "Manufaktur → Habitat", 2, 4, "Habitat, Bevölkerung")]


def route(gid, src_target, dst_target):
    n = 0
    while n < src_target:
        gain = (mid(PRICE[gid], n + 0.5, dst_target) * (1 - SPREAD)
                - mid(PRICE[gid], src_target - n - 0.5, src_target) * (1 + SPREAD))
        if gain <= 0:
            break
        n += 1
    return n, quote(PRICE[gid], src_target, src_target, n, "ask"), quote(PRICE[gid], 0, dst_target, n, "bid")


def route_table():
    rows = []
    for gid, label, src_hours, dst_hours, consumer in ROUTES:
        src = max(5, round(src_hours * NEED[gid]))
        if consumer is None:
            rate = NEED[gid]
        elif consumer in LINES:
            rate = reference_use(consumer)[gid]
        else:
            rate = DEMAND[consumer][gid]
        dst = max(5, round(dst_hours * rate))
        n, cost, revenue = route(gid, src, dst)
        rows.append([f"`{gid}` {label}, {src} → {dst}", n, num(n * GOODS[gid][1]), num(cost), num(revenue),
                     num(revenue - cost)])
    return table(["Gut", "Einheiten", "Volumen", "Einkauf", "Erlös", "Gewinn"], rows, ["---", R, R, R, R, R])


def planet_table():
    rows = []
    for gid, amount in PLANET.items():
        if GOODS[gid][0] != "ammo":
            rows.append([f"`{gid}`", GOODS[gid][5], STATION_NAME[PRIMARY[gid][0]], dec(amount),
                         dec(lot(gid, amount, "planet")), num(PRICE[gid] * amount)])
    packs = sum(COMBAT_PACKS.values())
    rows.append(["24 Sorten", "Munition (Mengen wie „Bedarf/h“ in 3.2)", STATION_NAME["arsenal"],
                 num(packs), "je Sorte", num(sum(PRICE[k] * v for k, v in COMBAT_PACKS.items()))])
    total = sum(PRICE[k] * v for k, v in PLANET.items())
    rows.append(["**Summe**", "", "", "", "", f"**{num(total)}**"])
    return table(["ID", "Gut", "kommt aus", "Verbrauch/h", "Auftragsmenge", "Wert/h"], rows,
                 ["---", "---", "---", R, R, R])


def game_lines_table():
    used = game_utilisation()
    rows = []
    for st, groups in LINES.items():
        cells = [f"{GROUP_NAME[g]} {percent(used[(st, g)])}" for g in groups if (st, g) in used]
        if cells:
            rows.append([STATION_NAME[st], " · ".join(cells)])
    return table(["Station", "Auslastung je Liniengruppe im Spiel"], rows)


def inflow():
    """Raw goods per hour and station: (good, station) -> units."""
    out = {}
    for gid, (st, _grp, _o, qty, inputs, _s, _e) in PRIMARY.items():
        if GOODS[gid][0] != "module":
            for k, v in inputs.items():
                if k in RAW_PRICE and GAME_NEED[gid] > 0:
                    out[(k, st)] = out.get((k, st), 0) + GAME_NEED[gid] / qty * v
    return out


def inflow_table():
    rows = [[f"`{gid}`", GOODS[gid][5], STATION_NAME[st], num(amount)]
            for (gid, st), amount in sorted(inflow().items(), key=lambda kv: list(RAW_PRICE).index(kv[0][0]))]
    return table(["ID", "Rohstoff", "an", "je Stunde"], rows, ["---", "---", "---", R])


def freight_table():
    f = freight()
    rows = [["Lieferbeziehungen (Gut, von, nach)", num(f["relations"])],
            ["Stationspaare", num(f["pairs"])],
            ["Frachtvolumen je Stunde", num(f["volume"])],
            ["Aufträge (Container) je Stunde", num(f["orders"])],
            ["Fahrten je Stunde", num(f["trips"])],
            ["Mittlere Strecke einer Fahrt", f"{num(f['leg'])} u"],
            ["Dauer eines Umlaufs", f"{num(f['seconds'])} s"],
            ["Fahrten je Frachter und Stunde", num(f["per_freighter"], 1)],
            [f"Frachter rechnerisch, ausgelastet zu {percent(FREIGHTER_LOAD)}", f["needed"]],
            [f"**Frachter ({FREIGHTER}) im Heimatsektor**, mit Reserve", f"**{f['freighters']}**"]]
    return table(["Frage", "Ergebnis"], rows, ["---", R])


BLOCKS = {
    **{f"goods-{t}": (lambda t=t: goods_table(t)) for t in
       ["raw", "refined", "intermediate", "component", "end", "luxury"]},
    "ammo": ammo_table,
    **{f"recipes-{st}": (lambda st=st: recipe_table(st)) for st in
       ["refinery", "chemistry", "farm", "electronics", "industry", "shipyard", "manufactory", "habitat"]},
    **{f"modules-{st}": (lambda st=st: module_table(st)) for st in
       ["arsenal", "industry", "electronics", "shipyard"]},
    "reactors": reactor_table,
    "lines": lines_table,
    "energy": energy_table,
    "supply": supply_table,
    "stations": station_value_table,
    "inputs": inputs_table,
    "demand": demand_table,
    "raw": raw_table,
    "money": money_table,
    "build-ships": lambda: build_table(SHIPS),
    "build-structures": lambda: build_table(STRUCTURES),
    "ammo-supply": ammo_supply_table,
    "routes": route_table,
    "planet": planet_table,
    "game-lines": game_lines_table,
    "freight": freight_table,
    "inflow": inflow_table,
}
MARK = re.compile(r"<!-- gen:([\w-]+) -->\n(.*?)<!-- /gen -->", re.S)


def block(name):
    return f"<!-- gen:{name} -->\n{BLOCKS[name]()}\n<!-- /gen -->"


def main():
    if "--tables" in sys.argv:
        print("\n\n".join(block(name) for name in BLOCKS))
    if "--write-doc" in sys.argv:
        text = DOC.read_text(encoding="utf-8")
        DOC.write_text(MARK.sub(lambda m: block(m[1]), text), encoding="utf-8")
    fail = checks()
    if "--check-doc" in sys.argv or "--write-doc" in sys.argv:
        found = dict(MARK.findall(DOC.read_text(encoding="utf-8")))
        fail += [f"doc: block missing: {n}" for n in BLOCKS if n not in found]
        fail += [f"doc: block outdated: {n}" for n, body in found.items()
                 if n in BLOCKS and body.strip() != BLOCKS[n]().strip()]
    if "--tables" not in sys.argv:
        print(f"goods {len(GOODS)}, recipes {len(RECIPES)}, ammunition {len(AMMO)}, module goods {len(MODULE_GOODS)}")
        print("utilisation: " + ", ".join(f"{s}/{g} {utilisation(s, g):.0%}" for s, gs in LINES.items() for g in gs))
        for row in supply_rows():
            print(f"  1 {row[0]:11} {row[1]:12} -> {row[3]:30} full {row[6]:5.1f}  reference {row[8]:5.1f}")
        for name, entry in {**SHIPS, **STRUCTURES}.items():
            if name in ("Lotse", "Dachs", "Holk", "Polier", "Horst", "Satellit", "Station", "Wache/HQ"):
                b = build_row(name, entry)
                print(f"  build {name:9} {b['minutes']:5.1f} min, {b['trips']:3} trips, {b['bottleneck']}")
        print("fleet", {k: round(v, 1) for k, v in fleet().items()})
        print("freight", {k: round(v, 1) for k, v in freight().items()})
        print("OK" if not fail else f"FAIL {len(fail)}")
    for f in fail:
        print("  ", f, file=sys.stderr)
    sys.exit(1 if fail else 0)


if __name__ == "__main__":
    main()

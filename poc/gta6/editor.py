"""The GTA VI save editor of GarlicTransfer Enhanced: the engine of Save Garage behind the save editor page.

Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage)
This is a modified version, not the official Save Garage: NotHGM does not make, check or support it.

engine/ reads and writes the save. This module gives the page what it draws
(characters, fields, items, panels, garage, looks) and turns the changes of the
page into the edits of the engine.
"""
import datetime
import re
from pathlib import Path

from .container import KEYS_WANTED, Container, Problem, files, keep_keys, nearby_keys, read_keys
from . import completion, extras
from .shared import WHO, field, name_of, read_garage

import ammo
import barber
import charlooks
import consumables
import featurelib
import garage
import garagedata
import garmentnames
import growth
import guns
import items
import levels
import money
import nails
import npcoutfits
import player
import removeclothes
import savedit
import tattoos
import teleportdata
import world

__all__ = ["Problem", "apply", "catalog", "inspect", "keep_keys"]

CLOTHES = {
    "tops": "Tops", "bottoms": "Bottoms", "shoes": "Shoes", "hats": "Hats and masks", "glasses": "Glasses", "underwear": "Underwear",
    "jewellery": "Jewellery", "bags": "Bags", "other": "Other clothes", "cosmetics": "Make-up and nails", "hair": "Hairstyles", "piercings": "Piercings", "phone": "Phone",
}
# The barber gives the hairstyles, with the look that goes with them.
ADDED = [name for name in CLOTHES.values() if name != "Hairstyles"]
WEAPONS, FINISHES, PARTS, CAMOS, AMMO, CONSUMABLES = "Weapons", "Weapon finishes", "Weapon parts", "Weapon camos", "Ammo", "Consumables"
WEAPON_KINDS = {
    "melee": "Melee", "pistol": "Pistol", "revolver": "Revolver", "smg": "SMG", "shotgun": "Shotgun", "assault_rifle": "Assault rifle", "sniper_rifle": "Sniper rifle",
    "machine_gun": "Machine gun", "tactical_rifle": "Tactical rifle", "small_game_rifle": "Small game rifle", "thrown": "Thrown", "launcher": "Launcher",
}
TIERS = {"standard": "Standard ($15,000)", "silver": "Silver ($100,000)", "gold": "Gold ($500,000)", "black": "Premium ($2,000,000)"}
MONEY = {
    "cash": ("Cash", "In the wallet."), "bank": ("Money", "BuckMe checking account, shared by Lucia and Jason."), "savings": ("Savings", "BuckMe family savings."),
    "stash": ("Stash", "The boxes under the bed of the safehouse. Experimental."), "pending": ("Pending", "Deposits that clear by themselves as the account has room. Experimental."),
}
CAPACITY = {"healthmax": "Health", "staminamax": "Stamina", "meleestaminamax": "Melee stamina", "specialabilitymax": "Special ability"}
STATISTICS = {
    "progress": "Progress", "skills": "Overpowers and buffs", "time": "Time and distance", "earnings": "Earnings", "wanted": "Wanted level", "records": "Records",
    "trophies": "Counters of the trophies", "gadgets": "Gadgets",
}
STYLE = re.compile(r"(, (?:style|colour|variant) \d+)+$")
LOOK_PARTS = {"face": "Face", "hair": "Hair", "body": "Body and skin", "outfit": "Clothes"}

# What a refusal of the engine means for the player.
REFUSED = {
    "item_limit": "There is no room left in the inventory: add fewer items, or remove clothes first",
    "vehicle_limit": "The phone lists 40 vehicles at most",
    "no_free_spot": "No free place in the garages you own: give yourself a garage first, or remove a car",
    "parking_only": "Only the parking of a safehouse is free: give yourself a garage first, or remove a car",
    "spot_taken": "This place of the garage is taken",
    "garage_layout": "The garages of this save are not laid out as the game writes them",
    "inventory_damaged": "The inventory of this save is damaged: another tool may have written it",
    "several_rows": "This character owns several of these, where the barber keeps one: remove the others in the Items tab first",
    "autosave_too_big": "The Autosave has no room left for this",
    "plate_characters": "A plate only takes letters A to Z and digits",
    "plate_too_long": "A plate takes 3 characters on each side of the emblem, or 8 without a space",
    "bad_plate": "The game does not take this plate",
    "vehicle_active": "This is the car the character drives now: change cars in the game first",
    "looks_layout": "The look of this character is not laid out as the game writes it",
    "weapons_lost": "This would take a weapon out of the inventory, so nothing was written",
    "no_parts_record": "This car has no known build: it would come without wheels",
    "vest_missing": "This character has no vest yet: buy one in the game first",
    "levels_layout": "The body of this character is not laid out as the game writes it",
    "cheats_too_early": "The story is not far enough for the cheats",
}


def hex8(value):
    return f"{int(value, 16) if isinstance(value, str) else value:08x}"


# ── Reading ──

def open_save(target, kept, sealed=False):
    found = files(target)
    if not found:
        raise Problem("No GTA VI save here: it is a folder with a SARC0000 to SARC0014 file, or with memory.dat.")
    keys = read_keys(kept) or nearby_keys(target)
    # The newest one first: its header says when the game wrote it.
    boxes = [Container(path, keys, sealed) for path in found[:20]] if len(found) > 1 else None
    if boxes:
        boxes.sort(key=lambda box: -(box.about().time if box.about() else 0))
        return boxes[0], boxes
    box = Container(found[0], keys, sealed)
    return box, [box]


def slot_name(box):
    if box.autosave:
        return "Autosave"
    digits = "".join(letter for letter in box.path.name if letter.isdigit())
    return f"Slot {int(digits[-4:]) + 1}" if digits else box.path.name


def slots(boxes):
    answer = []
    for box in boxes:
        about = box.about()
        when = datetime.datetime.fromtimestamp(about.time, datetime.timezone.utc).strftime("%Y-%m-%d %H:%M") if about and about.time else ""
        answer.append({"target": str(box.path), "name": slot_name(box), "title": about.title if about else "", "time": when})
    return answer


def part(errors, name, read, default=None):
    """One part an early save cannot show leaves the others alone."""
    try:
        return read()
    except Exception as error:  # the engine refuses with many kinds of errors
        errors.append(f"{name} ({getattr(error, 'detail', None) or error})")
        return default


def inspect(target, kept):
    try:
        box, boxes = open_save(target, kept)
    except Problem as problem:
        if str(problem) == KEYS_WANTED:
            return {"needsKeys": True, "characters": []}
        raise
    save, errors = box.jsav, []
    read = {
        "save": save,
        "money": part(errors, "Money", lambda: money.scan(save)["items"], []),
        "levels": part(errors, "Body", lambda: levels.read(save)),
        "growth": part(errors, "Capacities", lambda: growth.read(save)),
        "player": part(errors, "Profile", lambda: player.read(save)),
        "world": part(errors, "World", lambda: world.read(save)),
        "stats": part(errors, "Statistics", lambda: savedit.featured(savedit.section(save, money.SEC_STAT)), []),
        "guns": part(errors, "Weapons", lambda: guns.read(save)),
        "ammo": part(errors, "Ammo", lambda: savedit.ammo(savedit.section(save, money.SEC_INV)), []),
        "consumables": part(errors, "Consumables", lambda: consumables.read(save)),
        "items": part(errors, "Items", lambda: items.read(save)),
        "removable": part(errors, "Clothes", lambda: removeclothes.status(save)),
        "cosmetics": part(errors, "Make-up", lambda: items.removable_status(save)),
        "barber": part(errors, "Barber", lambda: barber.read(save)),
        "nails": part(errors, "Nails", lambda: nails.read(save)),
        "tattoos": part(errors, "Tattoos", lambda: tattoos.read(save)),
        "looks": part(errors, "Looks", lambda: look_state(save)),
        "extras": {who: part([], "", lambda who=who: extras.read(save, who), {}) for who in WHO},
    }
    if {"Items", "Weapons", "World"} <= {error.split(" (")[0] for error in errors}:
        raise Problem("This save is damaged, or a version of the game this editor does not know: neither the items, the weapons nor the world could be read.")
    shared = completion.panels(save, errors)
    cars = part(errors, "Garage", lambda: garage_view(read_garage(save)))
    characters = []
    for number, who in enumerate(WHO):
        character = {
            "id": who, "file": box.path.name, "name": name_of(who), "place": slot_name(box),
            "fields": fields(read, number, who),
            "inventory": inventory(read, number, who),
            "canAdd": [WEAPONS, FINISHES, PARTS, CAMOS, AMMO, CONSUMABLES, *ADDED],
            "separateCopies": [WEAPONS, FINISHES, PARTS, CAMOS, *CLOTHES.values()],
            "panels": [*shared, *own_panels(read, number, who)],
            "panelsName": "World and progress",
            "places": [{"id": "bag", "name": "Inventory"}],
            "look": looks(read["looks"], who),
            "hasGarage": bool(cars),
            "about": facts(box),
            "warnings": [f"Not shown for this save, the game has not written it yet: {', '.join(error.split(' (')[0] for error in errors)}."] if errors else [],
        }
        character["presets"] = presets(character, read, who)
        characters.append(character)
    return {"characters": characters, "garage": cars, "slots": slots(boxes) if len(boxes) > 1 else [], "target": str(box.path)}


def facts(box):
    """What the menu of the game says of this save."""
    about = box.about()
    if not about:
        return [["Save", slot_name(box)]]
    return [["Save", slot_name(box)], *([["Mission", about.title]] if about.title else []), ["Story", f"{about.percent:.0f}%"]] if 0 <= (about.percent or 0) <= 100 else [["Save", slot_name(box)]]


def fields(read, number, who):
    found = []
    tiers = []
    for item in read["money"]:
        if item["inv"] != number and item["kind"] not in ("bank", "savings", "stash", "pending"):
            continue
        label, note = MONEY.get(item["kind"], (item["kind"].title(), ""))
        most = max(int(item.get("maxStacks") or 0), int(item["max"]), int(item["value"]))
        if item["kind"] == "bank":
            tiers = [tier["tier"] for tier in item.get("tiers", [])]
            most = max(most, 2_000_000 if tiers else 0)
            note += f" The game spends up to ${item['max']:,} at once at this tier; more goes in extra stacks, which are experimental."
        found.append(field(f"money:{item['kind']}", label, int(item["value"]), 0, most, "Money", note))
        if item["kind"] == "bank" and tiers:
            found.append(field("tier", "Account tier", 0, 0, len(tiers), "Money", "A higher tier holds more money the game can spend.",
                               options=[f"As it is ({TIERS.get(item.get('tier'), 'none')})", *(TIERS.get(tier, tier) for tier in tiers)]))
    body = by_key(read["levels"], who)
    if body:
        for key, label in (("muscle", "Strength"), ("cardio", "Cardio"), ("focus", "Focus")):
            level = body["levels"].get(key)
            if level and level.get("value") is not None:
                found.append(field(f"level:{key}", label, level["value"] + 1, 1, level["max"] + 1, "Attributes", "The level of the gym." if key == "muscle" else ""))
        if body.get("weight") and body["weight"].get("value") is not None:
            found.append(field("level:weight", "Weight", body["weight"]["value"] + 1, 1, body["weight"]["max"] + 1, "Body", "The highest strength keeps it at 1."))
    room = by_key(read["growth"], who)
    for key, capacity in (room or {}).get("capacities", {}).items():
        found.append(field(f"growth:{key}", CAPACITY.get(key, key), int(capacity["value"]), 0, int(capacity["max"]), "Attributes"))
    person = by_key(read["player"], who)
    if person:
        profiles = read["player"]["profiles"]
        if not person.get("attributesProblem") and person.get("skills"):
            low = min(person["skills"])
            found.append(field("skills", "Skills", 0, 0, 2, "Skills and profile", f"The seven skills. The lowest is {low} now.", options=["As they are", "60", "99"]))
            found.append(field("meter", "Focus meter", 0, 0, 1, "Skills and profile", options=[f"As it is ({person['meter']})", "Full"]))
        found.append(field("profile", "Criminal profile", 0, 0, len(profiles), "Skills and profile", "How the world sees the character.",
                           options=["As it is", *(entry["name"] for entry in profiles)]))
        bond = read["player"]["relationship"]
        if bond.get("value") is not None and not bond.get("problem") and not bond.get("locked"):
            found.append(field("relationship", "Relationship of Lucia and Jason", int(bond["value"]), int(bond.get("lowerCap") or 0), int(bond.get("cap") or 100), "Skills and profile"))
        vest = person.get("vest") or {}
        if vest.get("canWear"):
            found.append(field("vest", "Armour vest", 0, 0, 1, "Skills and profile", options=["As it is", "Full"]))
        own = read["extras"][who]
        if own.get("vest") or vest.get("state") == "can_add":
            found.append(field("vestPower", "Armour of the vest", 0, 0, len(extras.VESTS) - 1, "Skills and profile", f"It holds {own.get('vest') or 0:,.0f} now, and it counts while the character wears the vest. One bought in the game has 150 again.",
                               options=[label for label, _ in extras.VESTS]))
        if own.get("needs") is not None:
            found.append(field("needs", "Hunger, sleep and shape", 0, 0, 2, "Skills and profile", "They are stopped now." if own["needs"] else "A meal, a night or a workout starts its own count again.", options=list(extras.NEEDS)))
    now = read["world"]
    if now:
        found.append(field("time", "Time of the day", now["clock"]["hour"] * 3600 + now["clock"]["minute"] * 60, 0, 86340, "World", time=True))
        found.append(field("days", "Days later", 0, 0, extras.MOST_DAYS, "World", "What makes you wait in the game, such as a shop that fills up again, is over after as many days. It cannot go back."))
        found.append(field("health", "Health", int(now["health"]), 1, int(now["healthMax"]), "World"))
    return found


def by_key(read, who):
    return next((entry for entry in (read or {}).get("characters", []) if entry["key"] == who), None)


def inventory(read, number, who):
    found = []

    def add(ref, id, category, name, **more):
        found.append({"ref": ref, "id": id, "category": category, "name": name, "quantity": 1, "max": 1, "editable": False, "stack": False, "removable": False, "movable": False, "place": "bag", **more})

    held = by_key(read["guns"], who)
    if held:
        kits = {}
        for gun, kept in ((by_key(read["items"], who) or {}).get("guns") or {}).items():
            kits[gun] = kept
        for gun in held["owned"] + held["experimentalOwned"]:
            mine = kits.get(gun["id"], {})
            count = len(mine.get("kits", []))
            add(f"gun:{gun['id']}", gun["id"], WEAPONS, gun["label"] or gun["kind"] or gun["id"], kind=gun["type"],
                note=" · ".join(filter(None, [gun["kind"] or WEAPON_KINDS.get(gun["type"], ""), f"{count} finishes" if count > 1 else "", f"{len(mine.get('parts', []))} parts" if mine.get("parts") else ""])))
            for kit in mine.get("kits", []):
                entry = items.ITEMS.get(int(kit, 16))
                if entry and not entry.get("b"):
                    add(f"kit:{gun['id']}:{kit}", kit, FINISHES, item_name(entry, kit), kind=gun["type"], note=gun["label"])
    for load in read["ammo"]:
        if load["inv"] == number:
            most = max(load["max"], load["value"])
            add(f"ammo:{load['idx']}", load["type"], AMMO, load["label"], quantity=load["value"], max=most, editable=True, stack=True, kind="ammo")
    pocket = by_key(read["consumables"], who)
    for entry in (pocket or {}).get("consumables", []):
        if entry["value"]:
            add(f"use:{entry['id']}", entry["id"], CONSUMABLES, entry["label"], quantity=entry["value"], max=max(entry["max"], entry["value"]), editable=True, stack=True, removable=True, kind=entry["key"])
    have = (by_key(read["items"], who) or {}).get("have", [])
    clothes = removable(read["removable"], who)
    cosmetics = removable(read["cosmetics"], who)
    for id in have:
        entry = items.ITEMS.get(int(id, 16))
        category = CLOTHES.get((entry or {}).get("cat"))
        if category:
            add(f"item:{id}", id, category, item_name(entry, id), kind=entry["cat"], note=item_style(entry, id), removable=id in clothes or id in cosmetics)
    return found


def removable(status, who):
    """The ids of the clothes, or of the cosmetics, the engine can take out."""
    return set((status or {}).get(who, {}).get("items", []))


def item_name(entry, id):
    return entry.get("t") or STYLE.sub("", garmentnames.label(int(id, 16)) or "") or f"Item {id}"


def item_style(entry, id):
    """The numbers of a garment: two can share a name."""
    found = None if entry.get("t") else STYLE.search(garmentnames.label(int(id, 16)) or "")
    return found.group(0)[2:].capitalize() if found else ""


def own_panels(read, number, who):
    """What only this character has: the statistics, the barber and the tattoos."""
    found = []
    entries = []
    for spec in read["stats"]:
        row = next((one for one in spec["entries"] if one["owner"] in (0, number + 1) and (one["owner"] or len(spec["entries"]) == 1)), None)
        if not row or isinstance(row["value"], bool):
            continue
        scale = 1000 if spec["unit"] == "ms" else 1
        value = int(row["value"] // scale) if scale > 1 else round(row["value"])
        most = spec.get("max") or 2_000_000_000
        entry = {"key": spec["id"], "label": spec["label"], "value": value, "min": 0, "max": max(value, int(most // scale)), "step": 1, "group": STATISTICS.get(spec["category"], spec["category"].title())}
        if spec["unit"] == "ms":
            entry["time"] = True
        entries.append(entry)
    if entries:
        found.append({"id": "statistics", "title": f"Statistics of {name_of(who)}", "note": "The numbers of the pause menu. Changing a counter does not unlock what goes with it.", "entries": entries})

    chairs = []
    salon = by_key(read["barber"], who)
    if salon and not salon.get("problem"):
        names = {"style": "Hairstyle", "colour": "Hair colour", "brows": "Eyebrows", "lashes": "Eyelashes", "beard": "Beard", "beardColour": "Beard colour"}
        for key, offer in read["barber"]["offer"][who].items():
            chairs.append(choice(f"barber:{key}", names.get(key, key), [one["name"] for one in offer], (salon["current"].get(key) or {}).get("name")))
    polish = ((read["nails"] or {}).get("characters") or {}).get(who)
    if polish and not polish.get("problem"):
        for kind, state in polish["kinds"].items():
            owned = state["rows"]
            if len(owned) > 1:
                chairs.append(choice(f"nails:{kind}", kind.title(), ["No polish", *(one.get("name") or one["id"] for one in owned)], None))
    if chairs:
        found.append({"id": "salon", "title": "Barber and salon", "note": "What the character wears. Experimental.", "entries": chairs})

    ink = ((read["tattoos"] or {}).get("characters") or {}).get(who)
    if ink and not ink.get("problem"):
        found.append({"id": "tattoos", "title": "Tattoos", "note": "Up to 60 at once. Experimental: only the ones already seen in saves of the game are known to stay.",
                      "entries": [{"key": one["id"], "label": one["name"], "value": int(one["id"] in ink["have"]), "min": 0, "max": 1, "step": 1, "toggle": True,
                                   "group": one.get("style") or ("Seen in saves" if one["way"] == "game" else "Tattoo parlours")}
                                  for one in read["tattoos"]["offer"] if one["who"] == who and not one.get("retired")]})
    if read["world"]:
        found.append({"id": "teleport", "title": "Where you load in", "note": "Experimental. The two characters come together. Open the save where they are safe: no mission, no police.",
                      "entries": [choice("spot", "Place", [f"{spot[1]}{', ' + spot[2] if spot[2] else ''} ({spot[3]})" for spot in teleportdata.SPOTS], None)]})
    return found


def choice(key, label, names, now):
    """A list whose first line changes nothing."""
    return {"key": key, "label": label, "value": 0, "min": 0, "max": len(names), "step": 1, "options": [f"As it is ({now})" if now else "As it is", *names]}


def look_state(save):
    """What charlooks.read says of the two characters, without the list of the looks."""
    text, found = featurelib.Save(save).text(charlooks.LOOKS), {}
    for who in WHO:
        kept = charlooks.records(text, who)
        found[who] = {"problem": not kept or any(kits is None for _, _, kits in kept)}
        if not found[who]["problem"]:
            found[who]["now"] = charlooks.now(who, kept)
    return found


def looks(read, who):
    if not read:
        return None
    state = read[who]
    if state.get("problem"):
        return {"problem": "The look of this character is not laid out as the game writes it: it cannot be changed here.", "people": []}
    people = []
    for (owner, id), look in {**charlooks.PRESETS, **charlooks.library()}.items():
        if owner != who:
            continue
        kind = "own" if id == "own" else "story" if look.get("kind") == "cast" or not look.get("gen") and not look.get("fullBody") else "players" if look.get("fullBody") else "people"
        people.append({"id": id, "name": look["name"], "about": look.get("about") or "", "kind": kind, "tested": bool(charlooks.proven(look) if kind != "own" else True), "parts": [LOOK_PARTS[one] for one in look_parts(look)]})
    order = {"own": 0, "story": 1, "players": 2, "people": 3}
    people.sort(key=lambda one: (order[one["kind"]], not one["tested"], one["name"].lower()))
    now = next((one["name"] for one in people if one["id"] == state.get("now")), None)
    return {"now": state.get("now") or "own", "nowName": now or name_of(who), "people": people}


def look_parts(look):
    return [one for one in ("face", "hair", "body") if look.get(one)] + (["outfit"] if look.get("outfit") else [])


def garage_view(read):
    """What the Garage page draws: the cars, the places, the models and the parts of the cars of this save."""
    names = read["mods"]["names"]
    # The garage of an edition only takes its own car.
    plain = {one["id"] for one in read["properties"] if one["kind"] == "garage"}
    cars = []
    for car in read["vehicles"]:
        fitted = {slot: state["part"] for slot, state in ((car.get("mods") or {}).get("slots") or {}).items()}
        cars.append({
            "id": car["key"] or f"guid:{car['guid']}", "key": car["key"], "model": car["model"], "name": car["label"] or car["model"], "class": CLASS.get(car["model"], ""), "where": car["where"],
            "place": place_of(read, car), "owner": car.get("owner"), "plate": car["plate"] or "", "plateEdit": car["plateEdit"], "modEdit": car["modEdit"], "fitted": fitted,
            "finish": (car.get("paintFinish") or {}).get("item"), "finishEdit": bool((car.get("paintFinish") or {}).get("edit")), "perf": car.get("perf") or {},
            "upgrades": (car.get("upgrades") or {}).get("canAdd", []) if car["upgradeEdit"] else [], "tracker": bool(car.get("trackerKind") and car.get("trackerEdit")),
            "protected": car.get("protection") or [], "protectionEdit": bool(car.get("protectionEdit")), "drive": car.get("driveSet"), "driveEdit": bool(car.get("driveEdit")),
            "condition": car.get("condition"), "conditionEdit": bool(car.get("conditionEdit")), "swapped": bool(car.get("modded")), "police": bool(car.get("policeLook")),
        })
    models = [{
        "id": model["model"], "name": model["label"], "class": model["class"], "known": model["tag"] == "garage_seen" and not model.get("noRecord"), "callable": bool(model.get("callable")), "owned": bool(model.get("owned")),
        "police": [{"id": one["id"], "name": one["label"]} for one in model.get("policeVariants", [])], "policeLook": bool(model.get("policeLook")),
    } for model in read["catalogue"] if model["label"] and (model["tag"] == "garage_seen" and not model.get("noRecord") or model.get("callable") or model.get("policeVariants"))]
    parts = {}
    for model, places in read["mods"]["models"].items():
        parts[model] = [{"slot": one["slot"], "label": one["label"], "none": one["nullable"], "stock": one.get("stock"),
                         "options": [[option if isinstance(option, str) else option["part"]] for option in one["options"]]} for one in places if one["options"]]
        for one in parts[model]:
            one["options"] = [option[0] for option in one["options"]]
    used = {option for places in parts.values() for one in places for option in one["options"]} | {part for car in cars for part in car["fitted"].values() if part}
    return {
        "cars": cars, "models": models, "parts": parts, "names": {id: names[id] for id in used if names.get(id)}, "free": read["freeSpots"],
        "spots": [{"id": spot["id"], "name": f"{spot['label']}, place {spot['index'] + 1}"} for spot in read["spots"] if spot["free"] and spot["property"] in plain and not spot["experimental"] and not spot["ambient"] and not spot["notInGame"]],
        "finishes": [{"id": one["item"], "name": one["name"], "flip": one["shift"], "flakes": one["flakes"]} for one in read["paintFinishes"]["items"] if one["name"]],
        "drives": {car["model"]: [{"id": one, "name": drive_name(read["drives"]["sets"][one])} for one in read["drives"]["offers"].get(car["model"], [])] for car in read["vehicles"]},
        "standouts": [{"id": one["preset"], "model": one["model"], "name": one["name"]} for one in read["standouts"] if not one.get("crashWarn") and not one.get("oversized")],
        "limit": read["maxVehicles"], "properties": sum(1 for one in read["properties"] if one["owned"] and one["kind"] == "garage"),
    }


CLASS = {f"{model[1]:08x}": model[4] for model in garagedata.MODELS}


def drive_name(drive):
    share = drive["share"]
    wheels = "Rear wheels" if share == 0 else "Front wheels" if share == 1000 else f"All wheels, {round(share / 10)} % at the front"
    return f"{wheels} ({drive['label']}, {drive['top']} km/h)"


def place_of(read, car):
    if car.get("spotId"):
        spot = next((one for one in read["spots"] if one["id"] == car["spotId"]), None)
        if spot:
            return f"{spot['label']}, place {spot['index'] + 1}"
    return {"garage": "Garage", "exclusive": "Edition garage", "impound": "Impound", "storage": "On the street or in the phone"}.get(car["where"], car["where"])


# ── The catalogue ──

def catalog():
    """Every item the engine can add. `for`: the character it fits; both when absent."""
    found = {name: [] for name in (WEAPONS, FINISHES, PARTS, CAMOS, AMMO, CONSUMABLES, *ADDED)}
    names, kinds = {}, {}
    whole = items.catalog()["items"]
    for entry in whole:
        if entry["k"] == "weapon":
            kinds[entry["id"]] = weapon_kind(entry.get("n"))
            names[entry["id"]] = entry.get("t") or garmentnames.label(int(entry["id"], 16)) or entry["id"]
    for entry in whole:
        id, tags = entry["id"], entry.get("tg", [])
        one = {"id": id, "name": item_name(entry, id), "max": 1}
        note = "Story item" if "story" in tags else "Edition item" if "edition" in tags else ""
        if entry["k"] == "weapon":
            homing = {"name": f"{one['name']} (Homing)"} if (entry.get("n") or "").endswith("_homing") else {}
            found[WEAPONS].append({**one, **homing, "kind": weapon_kind(entry.get("n")), "note": note})
        elif entry["k"] in ("weapon_kit", "attachment", "camo", "finish"):
            if entry.get("b"):
                continue
            for gun in entry.get("g", []):
                if gun in names:
                    found[{"weapon_kit": FINISHES, "attachment": PARTS}.get(entry["k"], CAMOS)].append({**one, "id": f"{id}@{gun}", "kind": kinds[gun], "note": names[gun]})
        else:
            category = CLOTHES.get(entry["cat"])
            if category in ADDED:
                found[category].append({**one, "kind": entry["cat"], "note": note or item_style(entry, id), **({} if entry["c"] == "LJ" else {"for": "lucia" if entry["c"] == "L" else "jason"})})
    for load in ammo.ORDER:
        found[AMMO].append({"id": hex8(load), "name": ammo.LABEL[load], "max": 1, "kind": "ammo", "note": "A full load"})
    for key, id, most in consumables.ALL:
        found[CONSUMABLES].append({"id": hex8(id), "name": consumables.LABEL[id], "max": most, "kind": key})
    for entries in found.values():
        entries.sort(key=lambda entry: (entry["name"].startswith("Item "), entry["name"].lower()))
        # The game has several versions of a few items under one name.
        seen = {}
        for entry in entries:
            key = (entry["name"], entry.get("for"), entry.get("note"))
            seen[key] = seen.get(key, 0) + 1
            if seen[key] > 1:
                entry["name"] += f" ({seen[key]})"
    return found


def weapon_kind(name):
    words = (name or "").split("_")
    return {"autorifle": "assault_rifle", "pistol": "revolver" if "revolver" in words else "pistol", "sniper": "sniper_rifle", "heavy": "machine_gun", "tacrifle": "tactical_rifle", "launched": "launcher"}.get(words[1], words[1]) if len(words) > 1 else "melee"


# ── Quick changes ──

def presets(character, read, who):
    found = []

    def add(id, name, note, icon, **changes):
        changes = {key: value for key, value in changes.items() if value}
        if changes:
            found.append({"id": id, "name": name, "note": note, "icon": icon, "changes": changes})

    def fill(prefix):
        return {one["key"]: one["max"] for one in character["fields"] if one["key"].startswith(prefix) and one["value"] != one["max"]}

    keys = {one["key"]: one for one in character["fields"]}
    rich = {}
    if "money:bank" in keys:
        tier = keys.get("tier")
        rich = {"money:bank": max(2_000_000, keys["money:bank"]["value"]) if tier or keys["money:bank"]["max"] >= 2_000_000 else keys["money:bank"]["max"], **({"tier": tier["max"]} if tier else {})}
        if rich["money:bank"] == keys["money:bank"]["value"]:
            rich.pop("money:bank")
    add("money", "Rich", "The best account of the game, full: $2,000,000 it can really spend.", "coin", fields=rich)
    tough = {}
    if "vestPower" in keys and (read["extras"][who].get("vest") or 0) < extras.VESTS[-1][1]:
        tough["vestPower"] = len(extras.VESTS) - 1
    if "needs" in keys and not read["extras"][who]["needs"]:
        tough["needs"] = 1
    add("god", "God mode", "A vest no shot gets through, and no more hunger, tiredness or loss of shape. Wear the vest in the game: falls and water still hurt.", "heart", fields=tough)
    body = {**fill("level:"), **fill("growth:")}
    body.pop("level:weight", None)
    if "skills" in keys:
        body.update(skills=2, meter=1)
    add("body", "Peak shape", "Strength, cardio, focus, every capacity and the seven skills to the highest.", "star", fields=body)
    loads = {one["ref"]: one["max"] for one in character["inventory"] if one["category"] in (AMMO, CONSUMABLES) and one["quantity"] < one["max"]}
    more = [{"id": one["id"], "category": CONSUMABLES, "name": one["label"], "quantity": one["max"]} for one in (by_key(read["consumables"], who) or {}).get("consumables", []) if not one["value"]]
    missing = part([], "", lambda: by_key(ammo.read(read["save"]), who)["missing"], [])
    more += [{"id": one["id"], "category": AMMO, "name": one["label"], "quantity": 1} for one in missing]
    add("ammo", "Full pockets", "Every ammo and every consumable at a full load.", "bag", quantities=loads, add=more)
    held = by_key(read["guns"], who)
    if held and not held.get("problem"):
        guns_left = [{"id": one["id"], "category": WEAPONS, "name": one["label"] or one["kind"], "quantity": 1, "kind": one["type"]} for one in held["offered"] + held["experimental"] if one["label"] or one["kind"]]
        add("weapons", "Every weapon", "The weapons you do not have go to the trunk of the car, as the ones you buy.", "sword", add=guns_left)

    def ticks(ids):
        return {panel["id"]: chosen for panel in character["panels"] if panel["id"] in ids
                for chosen in [{one["key"]: 1 for one in panel["entries"] if one.get("toggle") and not one["value"] and not one.get("fixed") and not one.get("risky")}] if chosen}

    add("cheats", "Every cheat", "The 62 cheats of the story, without their challenges.", "spell", panels=ticks(("cheats",)))
    add("map", "The whole map", "No more fog, and every place discovered.", "book", panels=ticks(("map", "places")))
    add("garages", "Every garage", "The garages Vice City Real Estate sells, for free.", "key", panels=ticks(("properties",)))
    add("complete", "Trophies: everything done", "Stunts, robberies, collectibles, hoops, gyms, races, challenges… The story missions stay yours to play.", "trophy", panels=ticks(completion.COMPLETE))
    return found


# ── Writing ──

def apply(target, kept, changes):
    box, _ = open_save(target, kept, sealed=True)
    who = changes.get("character")
    if who not in WHO:
        raise Problem("Unknown character.")
    lines = []
    save = box.jsav
    try:
        for edits in to_edits(save, who, changes):
            save, log = savedit.apply(save, edits)
            lines += [line for line in (told(entry) for entry in log) if line]
        save, more = extras.apply(save, who, changes.get("fields", {}), int(changes.get("panels", {}).get("teleport", {}).get("spot", 0)) > 0)
        lines += more
    except savedit.SaveError as error:
        code, detail = str(error), getattr(error, "detail", None)
        raise Problem(f"{REFUSED.get(code, 'The engine refused this change, and nothing was written')} ({code}{': ' + str(detail) if detail else ''}).") from error
    if save == box.jsav:
        return {"written": [], "changes": []}
    written = box.write(save)
    for path, data in written.items():
        temporary = path.with_name(path.name + ".new")
        temporary.write_bytes(data)
        temporary.replace(path)
    return {"written": [path.name for path in written], "changes": lines[:200]}


def told(entry):
    label = entry.get("label")
    if not label:
        return ""
    old, new = entry.get("from"), entry.get("to")
    return f"{label}: {old} → {new}" if old not in (None, "") and new not in (None, "") and not isinstance(new, (dict, list)) else str(label)


def to_edits(save, who, changes):
    """The edits of the engine, in the order they are applied: what names a row first, then what adds rows."""
    number = WHO.index(who)
    first, second = {}, {}
    values = changes.get("fields", {})
    money_edits(save, number, values, first)
    world_edits = {}
    body = {key.split(":")[1]: int(value) - 1 for key, value in values.items() if key.startswith("level:")}
    if body:
        world_edits["levels"] = {who: body}
    room = {key.split(":")[1]: int(value) for key, value in values.items() if key.startswith("growth:")}
    if room:
        world_edits["growth"] = {who: room}
    person = {}
    if int(values.get("skills", 0)):
        person["skills"] = (60, 99)[int(values["skills"]) - 1]
    if int(values.get("meter", 0)):
        person["meter"] = "full"
    if int(values.get("vest", 0)) or (int(values.get("vestPower", 0)) and not extras.vest_of(save, who)):
        person["vest"] = True
    if int(values.get("profile", 0)):
        person["profile"] = player.read(save)["profiles"][int(values["profile"]) - 1]["value"]
    if person:
        world_edits[who] = person
    if "relationship" in values:
        world_edits["relationship"] = int(values["relationship"])
    if "time" in values:
        world_edits["time"] = {"hour": int(values["time"]) // 3600, "minute": int(values["time"]) // 60 % 60}
    if "health" in values:
        world_edits["health"] = int(values["health"])
    panels = changes.get("panels", {})
    if int(panels.get("teleport", {}).get("spot", 0)):
        world_edits["teleport"] = {"spot": teleportdata.SPOTS[int(panels["teleport"]["spot"]) - 1][0]}

    if panels.get("statistics"):
        first.setdefault("stats", []).extend(stat_edits(save, number, panels["statistics"]))
    item_edits(save, number, who, changes, first, second)
    if panels.get("salon"):
        salon_edits(save, who, panels["salon"], second)
    if panels.get("tattoos"):
        ink = {"add": [], "remove": []}
        for id, value in panels["tattoos"].items():
            ink["add" if int(value) else "remove"].append({"owner": who, "item": id})
        second["tattoos"] = {key: value for key, value in ink.items() if value}
    if changes.get("look"):
        second["charLooks"] = look_edit(who, changes["look"])
    if changes.get("garage"):
        second["garage"] = garage_edits(changes["garage"])
    completion.edits(save, who, panels, first, second, world_edits)
    if world_edits:
        second["world"] = world_edits
    return [edits for edits in (first, second) if edits]


def money_edits(save, number, values, first):
    wanted = {key.split(":")[1]: int(value) for key, value in values.items() if key.startswith("money:")}
    tier = int(values.get("tier", 0))
    if not wanted and not tier:
        return
    edits = []
    for item in money.scan(save)["items"]:
        kind = item["kind"]
        if item["inv"] != number and kind not in ("bank", "savings", "stash", "pending"):
            continue
        if kind not in wanted and not (kind == "bank" and tier):
            continue
        edit = {"inv": item["inv"], "idx": item["idx"], "value": item["value"], "newValue": wanted.get(kind, item["value"])}
        if "src" in item:
            edit["src"] = item["src"]
        if kind == "bank":
            most = item["max"]
            if tier:
                edit["tier"] = item["tiers"][tier - 1]["tier"]
                most = item["tiers"][tier - 1]["max"]
            if edit["newValue"] > most:
                edit["stacks"] = True
        elif kind == "pending" and edit["newValue"] > item["max"]:
            edit["stacks"] = True
        edits.append(edit)
    first["money"] = edits


def stat_edits(save, number, wanted):
    found = []
    for spec in savedit.featured(savedit.section(save, money.SEC_STAT)):
        if spec["id"] not in wanted:
            continue
        row = next(one for one in spec["entries"] if one["owner"] in (0, number + 1) and (one["owner"] or len(spec["entries"]) == 1))
        value = int(wanted[spec["id"]]) * (1000 if spec["unit"] == "ms" else 1)
        found.append({**{key: row[key] for key in ("group", "row", "base", "qual", "owner", "value")}, "newValue": float(value) if row["type"] == "float" else value, "label": spec["label"]})
    return found


def item_edits(save, number, who, changes, first, second):
    loads = {load["idx"]: load for load in savedit.ammo(savedit.section(save, money.SEC_INV)) if load["inv"] == number}
    pocket = {}
    for ref, value in changes.get("quantities", {}).items():
        kind, _, id = ref.partition(":")
        if kind == "ammo":
            load = loads[int(id)]
            first.setdefault("ammo", []).append({"inv": number, "idx": load["idx"], "value": load["value"], "newValue": int(value)})
        elif kind == "use":
            pocket[id] = int(value)
    clothes, cosmetics = [], []
    can = removable(removeclothes.status(save), who) if changes.get("remove") else set()
    for ref in changes.get("remove", []):
        kind, _, id = ref.partition(":")
        if kind == "use":
            pocket[id] = 0
        elif kind == "item":
            (clothes if id in can else cosmetics).append({"owner": who, "item": id})
    if clothes:
        second["removeClothing"] = {"remove": clothes}
    if cosmetics:
        second["removeItems"] = {"remove": cosmetics}
    added, loads_added = [], []
    for item in changes.get("add", []):
        category = item["category"]
        if category == CONSUMABLES:
            pocket[item["id"]] = int(item.get("quantity") or 1)
        elif category == AMMO:
            loads_added.append(item["id"])
        elif category in (WEAPONS, FINISHES, PARTS, CAMOS) or category in CLOTHES.values():
            id, _, gun = item["id"].partition("@")
            added.append({"owner": who, "item": id, **({"gun": gun} if gun else {})})
        else:
            raise Problem(f"Unknown kind of item: {category}.")
    if pocket:
        second["consumables"] = {who: pocket}
    if loads_added:
        second["missingAmmo"] = {who: loads_added}
    if added:
        # The weapons the engine knows the whole recipe of go through it, as the ones the game sells.
        held = by_key(guns.read(save), who)
        known, more = ({one["id"] for one in held[key]} for key in ("offered", "experimental"))
        weapons = [one["item"] for one in added if "gun" not in one]
        plain, trial = [id for id in weapons if id in known], [id for id in weapons if id in more]
        if plain or trial:
            second["guns"] = {**({who: plain} if plain else {}), **({"experimental": {who: trial}} if trial else {})}
        rest = [one for one in added if one["item"] not in known | more or "gun" in one]
        if rest:
            second["items"] = {"add": rest}


def salon_edits(save, who, panel, second):
    offer = barber.read(save)["offer"][who]
    for key, value in panel.items():
        kind, _, name = key.partition(":")
        if not int(value):
            continue
        if kind == "barber":
            second.setdefault("barber", {}).setdefault(who, {})[name] = offer[name][int(value) - 1]["id"]
        elif kind == "nails":
            state = nails.read(save)["characters"][who]["kinds"][name]
            owned = state["rows"]
            second.setdefault("nails", {}).setdefault(who, {})[name] = "none" if int(value) == 1 else owned[int(value) - 2]["id"]


def look_edit(who, wanted):
    look = charlooks._preset(who, wanted.get("id"))
    if look is None:
        raise Problem("Unknown look.")
    if wanted["id"] == "own":
        return {"experimental": True, who: {"preset": "own"}}
    chosen = {key for key, name in LOOK_PARTS.items() if name in (wanted.get("parts") or LOOK_PARTS.values())}
    parts = [one for one in look_parts(look) if one in chosen]
    edit = {"preset": wanted["id"], "parts": parts}
    if "outfit" in chosen and "outfit" not in parts:
        clothes = npcoutfits.of(look)
        if clothes:
            edit.update(custom=clothes[0]["custom"], bare=True)
    return {"experimental": True, who: edit}


def garage_edits(wanted):
    """{"cars": {id: {plate, mods, finish, drive, upgrades, tracker, protect, repair}}, "remove": [ids], "add": [cars]}"""
    edits = {"experimental": True}
    for id, car in (wanted.get("cars") or {}).items():
        if id in (wanted.get("remove") or []):
            continue
        if "plate" in car:
            edits.setdefault("plates", []).append({"key": id, "from": car.get("from", ""), "to": car["plate"].strip().upper()})
        if car.get("mods"):
            edits.setdefault("mods", []).append({"key": id, "set": car["mods"]})
        if car.get("finish"):
            edits.setdefault("finishes", []).append({"key": id, "finish": car["finish"]})
        if "drive" in car:
            edits.setdefault("drives", []).append({"key": id, "set": car["drive"] or None})
        if car.get("upgrades"):
            edits.setdefault("upgrades", []).append({"key": id, "add": car["upgrades"]})
        if car.get("tracker"):
            edits.setdefault("untrack", []).append(id)
        if "protect" in car:
            edits.setdefault("bulletproof", []).append({"key": id, "on": bool(car["protect"])})
        if car.get("repair"):
            edits.setdefault("condition", []).append({"key": id, "repair": True, "refuel": True, "clean": True})
        if car.get("owner"):
            edits.setdefault("owners", []).append({"key": id, "owner": car["owner"]})
    if wanted.get("remove"):
        edits["remove"] = list(wanted["remove"])
    for car in wanted.get("add") or []:
        entry = {"model": car["model"]}
        for key in ("spot", "plate", "standout", "variant", "slotModel"):
            if car.get(key):
                entry[key] = car[key].strip().upper() if key == "plate" else car[key]
        if car.get("police"):
            entry["police"] = True
        edits.setdefault("add", []).append(entry)
    return edits

"""Lies of P (PS4 and PS5 saves, ue4savegame.ps4.sav and ue4savegame.dpx.sav).

GarlicTransfer Enhanced's own editor, written from the saves themselves. No
code of another Lies of P editor was used: the only public one has no license.

A character save is a plain Unreal Engine 4 save (see gvas.py). The game
names everything with code names ("Consume_Throw_Granade_Fire"); data/items.json
lists the ones found in real saves, and the items of the open save are added
to them. The names shown are made from these code names.
"""
import re
from pathlib import Path

import gvas
from common import SaveError, clamp, field, load_json, more, panel, panel_entry, read_bytes, write_bytes

FOLDER = None  # set by run.py
FILE_NAME = re.compile(r"^ue4savegame\..+\.sav$", re.I)
STATS = [("E_VITALITY", "Vitality"), ("E_VIGOR", "Vigor"), ("E_CAPACITY", "Capacity"), ("E_MOTIVITY", "Motivity"),
         ("E_TECHNIQUE", "Technique"), ("E_ADVANCE", "Advance")]
LEVEL_BASE = 10  # level = points spent + 10
NUMBERS = [  # key, label, property, highest value, note
    ("Ergo", "Ergo", "AcquisitionSoul", 999999999, None),
    ("NG+", "New Game+", "NewGamePlus_Round", 99, None),
    ("Humanity", "Humanity", "AcquisitionHumanity", 999999, None),
    ("GoldCoinTree", "Gold Coin Fruits on the tree", "GoldenTreeHarvestableCount", 999, None),
    ("HP", "HP", "SecondStat_HeadthPoint", 999999999, "The current value: the game brings it back to the character's maximum."),
    ("Fable", "Fable", "SecondStat_FrenzyPoint", 999999999, "The current value, 4000 for one slot."),
    ("Legion", "Legion", "SecondStat_SlaveMagazinePoint", 999999999, "The current value."),
    ("Deaths", "Deaths", "YouDieCount", 999999, None),
]
QUANTITY_MAX = 9999
HANDLE, BLADE = "WP_PC_HND_", "WP_PC_BLD_"
# Boss weapons stop at +5, the others at +10.
BOSS_WEAPONS = {"ChainScythe", "Hwando", "KkabiClub", "NoseStaff", "SevenSword", "TransformGreatSword", "Trident", "UmbrellaSword"}
SINGLE = {"Weapons", "Weapon handles", "Weapon blades", "Legion arms", "Amulets", "Defense parts", "Costumes", "Gestures",
          "Key items and collectibles"}


# Names the game shows, for the code names that say something else.
NAMES = {
    "Consume_Rechargeable_1": "Pulse Cell", "Consume_Buff_Frenzy": "Fable Catalyst",
    "Consume_Buff_SlaveMagazine": "Legion Magazine", "Consume_Buff_sharpness_recovery": "Grinder",
    "Consume_ReturnClockE": "Moonphase Pocket Watch", "Consume_Monard_Lamp": "Monad's Lamp",
    "Exchange_GoldenFruit": "Gold Coin Fruit", "SlaveArm_Normal": "Left Arm of Steel",
    "SlaveArm_AcidLuncher": "Pandemonium", "SlaveArm_SniperCannon": "Falcon Eyes",
}
# The parts by the slot they go in.
WORDS = [("part_bone_", "Frame "), ("part_underskin_", "Converter "), ("part_skin_", "Liner "),
         ("part_assembly_", "Cartridge "), ("AC_", "Amulet "), ("Reinforce_Blade_Common_", "Blade upgrade stone "),
         ("Reinforce_Hero_", "Boss weapon upgrade stone "), ("Reinforce_SlaveArm_", "Legion arm upgrade part "),
         ("Handle_InfusionStone_", "Crank "), ("HatCostume_", "Hat "), ("Head_Glassess_", "Glasses "),
         ("goldTree_Booster", "Gold Coin tree booster "), ("Consume_ProtectDropErgo_", "Ergo fragment "),
         (HANDLE, ""), (BLADE, ""), ("Consume_", ""), ("Collection_", ""), ("Gesture_", ""), ("SlaveArm_", ""), ("Epic_", "")]


def _nice(code):
    """A readable name from a code name: Consume_Throw_Granade_Fire is "Throw Grenade Fire"."""
    if code in NAMES:
        return NAMES[code]
    text = code
    for start, word in WORDS:
        if text.startswith(start):
            text = word + text[len(start):]
            break
    text = re.sub(r"(?<=[a-z])(?=[A-Z])", " ", text.replace("Granade", "Grenade")).replace("_", " ")
    return (text[:1].upper() + text[1:]).strip()


def _file(path):
    path = Path(path)
    if path.is_dir():
        found = sorted(item for item in path.iterdir() if item.is_file() and FILE_NAME.match(item.name))
        if not found:
            raise SaveError("No ue4savegame file here: choose the decrypted Lies of P character save.")
        path = found[0]
    if not path.is_file():
        raise SaveError(f"{path} does not exist.")
    return path


def _read(path):
    path = _file(path)
    try:
        head, name, props, tail = gvas.read(read_bytes(path))
    except (gvas.GvasError, UnicodeDecodeError) as error:
        raise SaveError(f"{path.name} cannot be read: {error}") from None
    if name.endswith("LAccountSaveGame"):
        raise SaveError("This is the account save. Open the character save (SaveData1Character1).")
    if props.get("CharacterSaveData") is None:
        raise SaveError("This is not a Lies of P character save.")
    return path, head, name, props, tail


def _category(code):
    for category, codes in _known().items():
        if code in codes:
            return category
    for category, prefixes in (("Weapon handles", HANDLE), ("Weapon blades", BLADE), ("Legion arms", "SlaveArm_"),
                               ("Amulets", "AC_"), ("Defense parts", "part_"),
                               ("Consumables", ("Consume_", "goldTree_", "Drop_")),
                               ("Costumes", ("Costume_", "HatCostume_", "Head_", "Mask_")), ("Gestures", "Gesture_"),
                               ("Upgrade materials", ("Reinforce_", "Quartz", "Handle_", "Monad_", "Grinder_", "Exchange_"))):
        if code.startswith(prefixes):
            return category
    return "Key items and collectibles"


_CACHE = {}


def _known():
    if not _CACHE:
        _CACHE.update({category: set(codes) for category, codes in load_json(FOLDER, "items.json").items()})
    return _CACHE


def _enum(value):
    return str(value).split("::")[-1]


def _lists(character):
    items = character.get("CharacterItem")
    return [(where, items.get(name)) for where, name in (("", "PlayerItems"), ("Storage", "LockerItems"))
            if items.get(name) is not None]


def _level_max(blade):
    return 5 if blade.replace(BLADE, "") in BOSS_WEAPONS else 10


def _inventory(character):
    inventory = []
    for where, entries in _lists(character):
        for number, entry in enumerate(entries):
            code, second = str(entry.get("FirstCodeName")), str(entry.get("SecondCodeName"))
            weapon = entry.get("bIsWeapon")
            category = "Weapons" if weapon else _category(code)
            name = _nice(code)
            if weapon and second.replace(BLADE, HANDLE) != code:
                name = f"{_nice(second)} (handle: {name})"
            stack = category not in SINGLE and code != "Consume_giveup"
            worn = _enum(entry.get("EquipItemSlotType")) != "E_NONE"
            quantity = entry.get("Count")
            item = {"ref": f"{where or 'Bag'}:{number}:{entry.get('UniqueId')}", "id": code, "name": name, "category": category,
                    "quantity": quantity, "max": max(QUANTITY_MAX, quantity) if stack else 1, "editable": stack,
                    "removable": not worn and category != "Gestures", "code": f"{code} + {second}" if weapon else code}
            if where:
                item["where"] = where
            if worn:
                item["note"] = "Worn"
            if weapon or code.startswith(BLADE):
                level = entry.get("SecondReinforceLevel" if weapon else "ReinforceLevel")
                item["level"], item["levelMax"] = level, max(level, _level_max(second if weapon else code))
            inventory.append(item)
    return inventory


def _spots(props, name):
    spots = props.get("SpotSaveData")
    return spots.get(name) if spots is not None and spots.get(name) is not None else []


def _place(code):
    return re.sub(r"(?<=[a-z])(?=[A-Z])", " ", code.removeprefix("LD_")).replace("_", " ").replace("Cathrdal", "Cathedral")


def _panels(props):
    world = load_json(FOLDER, "world.json")
    found = {str(spot.get("TeleportObjectCodeName")): spot for spot in _spots(props, "TeleportObjectSpotList")}
    lamps = [panel_entry(code, _place(code), int(bool(code in found and found[code].get("TorsionCoilActivate"))), toggle=True)
             for code, _ in world["stargazers"]]
    known = dict(world["bosses"])
    bosses = [panel_entry(str(spot.get("SpotUniqueID")),
                          known.get(str(spot.get("SpotUniqueID")), str(spot.get("SpotUniqueID")).replace("BossRoom-", "").replace("_", " ")),
                          int(spot.get("BossIsDead")), toggle=True)
              for spot in _spots(props, "BossRoomSpotList")]
    return [panel("stargazers", "Stargazers", lamps, "A repaired Stargazer can be used for fast travel."),
            panel("bosses", "Bosses defeated", bosses, "Untick a boss to fight it again. Bosses not met yet are not listed.")]


def inspect(path):
    path, _, _, props, _ = _read(path)
    character = props.get("CharacterSaveData")
    stats = {_enum(stat.get("StatType")): stat.get("StatData") for stat in character.get("FirstStatSimpleList") or []}
    fields = [field(key, stats.get(name, 0), group="Attributes", maximum=99) for name, key in STATS if name in stats]
    fields.append(field("Level", character.get("PlayerLevel", 0), group="Attributes", editable=False,
                        note="Follows the points spent (sum + 10)."))
    for key, label, name, highest, note in NUMBERS:
        value = character.get(name, 0)
        fields.append(field(key, value, label=label, group="Character", maximum=max(highest, value), note=note))
    slot = str(character.get("CharacterName", ""))
    hours = int(character.get("CharacterPlayTime", 0) // 3600)
    return {"editor": "lies-of-p", "characters": [{
        "id": "0", "file": path.name, "name": f"{slot} (level {character.get('PlayerLevel', 0)}, {hours} h)",
        "fields": fields, "inventory": _inventory(character), "canAdd": list(catalog()),
        "separateCopies": sorted(SINGLE), "panels": _panels(props),
        "warnings": ["The attributes are the points added to the starting combo: the game stops at 99 with them."]}]}


def _set_number(character, name, value):
    found = character.find(name)
    if found is None:   # the game leaves out a value that is still at zero
        after = next((index for index, prop in enumerate(character) if prop.name == "PlayerLevel"), 0)
        character.insert(after, gvas.Prop(gvas.Text(name), gvas.Text("IntProperty"), value))
    else:
        found.value = value


def _new_entry(character, first, second, weapon, level, quantity):
    entries = character.get("CharacterItem").get("PlayerItems")
    if not entries:
        raise SaveError("This save has no item yet: play a little first.")
    model = next((entry for entry in entries if _enum(entry.get("EquipItemSlotType")) == "E_NONE"), entries[0])
    entry = gvas.copy(model)
    highest = max(item.get("UniqueId") for _, items in _lists(character) for item in items)
    values = {"UniqueId": highest + 1, "UniqueId_ComplexUnit": -1, "FirstCodeName": gvas.Text(first),
              "SecondCodeName": gvas.Text(second), "bIsWeapon": weapon, "EquipItemSlotType": gvas.Text("ELEquipSlotType::E_NONE"),
              "UseItemSlotIndexFirst": -1, "UseItemSlotIndexSecond": -1, "Count": quantity, "CurrentInfoNoticeCount": 0,
              "SharpnessPoint": 10000, "ReinforceLevel": 0 if weapon else level, "SecondReinforceLevel": level if weapon else 0,
              "bRechargedPulse": False, "PulseRechargedCount": 0, "HandleCorrectionLevel_Motivity": 0,
              "HandleCorrectionLevel_Technique": 0, "HandleCorrectionLevel_Advance": 0, "Ammo_Current": 0,
              "AssistUseItemSlotType": gvas.Text("ELAssistUseItemSlotType::None")}
    for key, value in values.items():
        if entry.find(key) is not None:
            entry.set(key, value)
    entries.append(entry)


def _add(character, item, done):
    code, category = str(item.get("id", "")), item.get("category")
    offered = {row["id"]: row for row in catalog().get(category, [])}
    if code not in offered:
        raise SaveError(f"Unknown item {code}.")
    stack = category not in SINGLE
    quantity = clamp(item.get("quantity", 1), 1, QUANTITY_MAX, "Quantity") if stack else 1
    copies = 1 if stack else clamp(item.get("copies", 1), 1, 99, "Copies")
    level = clamp(item.get("level", 0), 0, offered[code].get("levelMax", 0), f"Upgrade of {_nice(code)}")
    weapon = category == "Weapons"
    if stack:
        for entry in character.get("CharacterItem").get("PlayerItems"):
            if entry.get("FirstCodeName") == code:
                quantity = more(entry.get("Count"), quantity, QUANTITY_MAX)
                entry.set("Count", quantity)
                done.append(f"{_nice(code)} x{quantity}")
                return
    for _ in range(copies):
        _new_entry(character, code, code.replace(HANDLE, BLADE) if weapon else "None", weapon, level, quantity)
    done.append(f"{_nice(code)} added" + (f" x{quantity}" if stack else "") + (f", {copies} copies" if copies > 1 else ""))


def _apply_items(character, changes, done):
    def at(ref):
        where, number, unique = str(ref).split(":")
        entries = dict(_lists(character)).get("" if where == "Bag" else where) or []
        if not 0 <= int(number) < len(entries) or str(entries[int(number)].get("UniqueId")) != unique:
            raise SaveError("This item is no longer in the inventory.")
        return entries, entries[int(number)]

    for ref, quantity in (changes.get("quantities") or {}).items():
        _, entry = at(ref)
        code = str(entry.get("FirstCodeName"))
        if entry.get("bIsWeapon") or _category(code) in SINGLE:
            raise SaveError(f"The quantity of {_nice(code)} cannot change.")
        entry.set("Count", clamp(quantity, 1, QUANTITY_MAX, "Quantity"))
        done.append(f"{_nice(code)} x{quantity}")
    for ref, level in (changes.get("levels") or {}).items():
        _, entry = at(ref)
        weapon = entry.get("bIsWeapon")
        blade = str(entry.get("SecondCodeName" if weapon else "FirstCodeName"))
        if not blade.startswith(BLADE):
            raise SaveError(f"{_nice(blade)} cannot be upgraded.")
        entry.set("SecondReinforceLevel" if weapon else "ReinforceLevel", clamp(level, 0, _level_max(blade), f"Upgrade of {_nice(blade)}"))
        done.append(f"{_nice(blade)} +{level}")
    removed = [at(ref) for ref in changes.get("remove") or []]
    for entries, entry in removed:
        name = _nice(str(entry.get("FirstCodeName")))
        if _enum(entry.get("EquipItemSlotType")) != "E_NONE":
            raise SaveError(f"{name} is worn: take it off in the game first.")
        del entries[next(index for index, item in enumerate(entries) if item is entry)]
        done.append(f"{name} removed")
    for item in changes.get("add") or []:
        _add(character, item, done)


def _apply_world(props, panels, done):
    world = load_json(FOLDER, "world.json")
    places = dict(world["stargazers"])
    spots = _spots(props, "TeleportObjectSpotList")
    for code, value in (panels.get("stargazers") or {}).items():
        if code not in places:
            raise SaveError(f"Unknown entry {code}.")
        spot = next((spot for spot in spots if spot.get("TeleportObjectCodeName") == code), None)
        if spot is None:
            if not int(value):
                continue
            model = next((spot for spot in spots if spot.get("TorsionCoilActivate")), None)
            if model is None:
                raise SaveError("Repair one Stargazer in the game first: the editor copies its format.")
            spot = gvas.copy(model)
            spot.set("TeleportObjectCodeName", gvas.Text(code))
            spot.set("SpotUniqueID", gvas.Text(places[code]))
            spots.append(spot)
        spot.set("TorsionCoilActivate", bool(int(value)))
        spot.set("StargazerType", gvas.Text("ELStargazerType::E_ACTIVE_IDLE" if int(value) else "ELStargazerType::E_NONE"))
        spot.set("PropData", int(bool(int(value))))
        done.append(f"{_place(code)}: {'repaired' if int(value) else 'broken'}")
    known = dict(world["bosses"])
    rooms = {str(spot.get("SpotUniqueID")): spot for spot in _spots(props, "BossRoomSpotList")}
    fighters = {str(spot.get("SpotUniqueID")): spot for spot in _spots(props, "NpcSpotList")}
    for key, value in (panels.get("bosses") or {}).items():
        if key not in rooms:
            raise SaveError(f"Unknown entry {key}.")
        dead = bool(int(value))
        rooms[key].set("BossIsDead", dead)
        # The boss itself has its own entry, dead and gone once defeated.
        for fighter in rooms[key].get("DefaultActorSpawnableList") or []:
            if str(fighter) in fighters:
                fighters[str(fighter)].set("IsDeadState", dead)
                fighters[str(fighter)].set("ActorSpawnable", not dead)
        done.append(f"{known.get(key, key)}: {'defeated' if dead else 'alive'}")


def apply(path, changes):
    path, head, name, props, tail = _read(path)
    character = props.get("CharacterSaveData")
    done = []
    fields = changes.get("fields") or {}
    points = {_enum(stat.get("StatType")): stat for stat in character.get("FirstStatSimpleList") or []}
    names = {key: stat for stat, key in STATS}
    numbers = {row[0]: row for row in NUMBERS}
    for key, value in fields.items():
        if key in names and names[key] in points:
            points[names[key]].set("StatData", clamp(value, 0, 99, key))
            done.append(f"{key} = {value}")
        elif key in numbers:
            _, label, prop, highest, _ = numbers[key]
            _set_number(character, prop, clamp(value, 0, highest, label))
            done.append(f"{label} = {value}")
    if any(key in names for key in fields):
        level = sum(stat.get("StatData") for stat in points.values()) + LEVEL_BASE
        _set_number(character, "PlayerLevel", level)
        done.append(f"Level = {level}")
    _apply_world(props, changes.get("panels") or {}, done)
    if any(changes.get(key) for key in ("quantities", "levels", "remove", "add")):
        _apply_items(character, changes, done)
    data = gvas.write(head, name, props, tail)
    gvas.read(data)  # the edited save must still read
    write_bytes(path, data)
    return {"written": [path.name], "changes": done}


def catalog():
    out = {"Weapons": []}
    for category, codes in load_json(FOLDER, "items.json").items():
        rows = []
        for code in codes:
            row = {"id": code, "name": _nice(code)}
            if code.startswith(BLADE):
                row["levelMax"] = _level_max(code)
            rows.append(row)
            if code.startswith(HANDLE):
                out["Weapons"].append({"id": code, "name": _nice(code), "levelMax": _level_max(code.replace(HANDLE, BLADE))})
        out[category] = rows
    return out

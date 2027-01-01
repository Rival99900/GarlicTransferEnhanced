"""The world and the progress of a GTA VI save, as lists of ticks.

Every list only goes one way: what is done stays done (the engine never takes a
progress back, no save of the game does that), so those lines are fixed.
"""
from .shared import read_garage, toggle

import activities
import activities2
import challenges
import collectibles2
import compendium
import discovery
import encounters
import fencing
import fog
import gangs
import gyms
import heistprep
import hideoutwatches
import hoops
import money
import newsapp
import phonecontacts
import radio
import rangerewards
import robberies
import safehouse
import savedit
import shopintros
import sidemissions
import socialposts
import storyblock
import storyfixes
import vehiclenames
import vehicles_compendium

# What « everything done » ticks.
COMPLETE = ("challenges", "stunts", "robberies", "hoops", "gyms", "meditation", "activities", "fencing", "collectibles", "animals", "vehicles", "places", "map", "properties", "gangs")

ARROWS = {"UP": "↑", "DOWN": "↓", "LEFT": "←", "RIGHT": "→"}
ROBBERIES = {
    "convenience": "Convenience stores", "jewelry": "Jewellery stores", "pawn": "Pawn shops", "liquor": "Liquor stores", "fleeca": "Fleeca banks", "payday": "Payday loans",
    "lombank": "Lombank", "shorefront": "Shorefront banks", "otherbank": "Other banks",
}
COLLECTIBLES = {
    "magazines": "Magazines, books and comics", "bookswaps": "Book swaps", "cards": "Collectible cards", "watches": "Luxury watches", "magazinestyles": "Magazine styles",
    "flamingos": "Cocaine flamingos", "scantargets": "Underwater discoveries and WAiNK locations", "unidentified": "Playlists, styles and other single finds", "extras": "Ahol street art, gold doubloons and meteorites",
}
ACTIVITIES = {"videogames": "Video games", "races": "Races won", "racechallenges": "Race challenges, gold", "shootingranges": "Shooting ranges, gold", "pool": "Pool opponents", "minigolf": "Mini golf", "drones": "Drone time trials", "bret": "Bret's target decks"}


def tidy(name):
    return name.replace("discoverable_name_", "").replace("_", " ").strip().capitalize()


def panels(save, errors):
    found = []

    def panel(id, title, note, make):
        try:
            entries = make()
        except Exception as error:  # an early save lacks some of the records
            errors.append(f"{title} ({getattr(error, 'detail', None) or error})")
            return
        if entries:
            found.append({"id": id, "title": title, "note": note, "entries": entries})

    def cheats():
        read = challenges.read_cheats(save)
        if read.get("problem"):
            return []
        story = read["storyFlag"]
        return [toggle("story", "Use the cheats before the end of the story", story["set"], "Story", "Without it, the cheats wait for the ending.", fixed=story["set"])] + [
            toggle(one["id"], one["name"], one["unlocked"], "Cheats", f"{' '.join(ARROWS[press] for press in one['buttons'])} · {one['effect']}", fixed=one["unlocked"]) for one in read["cheats"]]

    def done(entries):
        return [toggle(key, label, on, group, note, fixed=on) for key, label, on, group, note in entries]

    def challenge_list():
        return done((one["id"], one["title"], one["done"], group["label"], one["description"]) for group in challenges.read(save)["categories"] for one in group["challenges"])

    def stunts():
        read = savedit.stunts(savedit.section(save, money.SEC_STAT))
        return done((group["id"], f"{group['label']} ({group['done']} / {group['count']})", group["done"] >= group["count"], "", "With their challenges." if group["id"] == "jumps" else "Under par time." if group["id"] == "base" else "") for group in read["groups"])

    def heists():
        return done((one["id"], one["label"], one["fullyHit"], ROBBERIES.get(one["type"], one["type"]), "") for one in robberies.read(save)["locations"] if one["writable"])

    def hoop_list():
        return done((str(one["n"]), f"Hoop {one['n'] + 1}", one["scored"], f"{one['county']} County", "") for one in hoops.read(save)["hoops"])

    def gym_list():
        return done((one["id"], one["label"], one["owned"], "", one["area"]) for one in gyms.read(save)["gyms"])

    def spots():
        return done((one["id"], one["label"], one["done"], "", "") for one in activities.read(save)["meditation"]["spots"] if one["present"])

    def lines():
        read = activities2.read(save)
        entries = done((one["key"], f"{ACTIVITIES.get(one['key'], one['label'])} ({one['shown']} / {one['of']})", one["done_line"], "", "Only the counter of the 100% list." if one["confidence"] == "counter_only" else "") for one in read["lines"])
        menus = next((one for one in read["extras"] if one["key"] == "unlocks" and not one["problem"]), None)
        if menus:
            entries += done([("menus", f"Every video game, race and drone course unlocked ({menus['done']} / {menus['of']})", menus["done"] >= menus["of"], "", "")])
        return entries

    def fences():
        return done((one["key"], f"{one['label'].capitalize()} (${one['value']:,} / ${one['of']:,})", one["done"], "", "") for one in fencing.read(save)["lines"])

    def finds():
        entries = []
        for one in collectibles2.read(save)["categories"]:
            if one["key"] in COLLECTIBLES:
                on = one["found"] >= one["entries"] - one.get("missing", 0)
                entries.append(toggle(one["key"], f"{COLLECTIBLES[one['key']]} ({one['found']} / {one['entries']})", on, "Known to work" if one["state"] == "proven" else "Experimental", "Wait until the story and its scans are done." if one.get("blocked") else "The cards go in the pocket of the character." if one["key"] == "cards" else "", fixed=on or bool(one.get("blocked"))))
        return entries

    def book(group):
        read = next(one for one in compendium.read(save)["types"] if one["group"] == group)
        return done((one["id"], one["label"] or tidy(one["name"] or one["id"]), one["discovered"], {"seen": "Seen in saves of the game", "confirmed": "Seen in saves of the game"}.get(one["grade"], "Named by the game"), "") for one in read["entries"])

    def cars():
        entries = []
        for page in vehicles_compendium.read(save)["pages"]:
            for one in page["candidates"]:
                entries.append(toggle(one["model"], vehicle(one["model"]), False, page["category"]))
        return entries

    def places():
        order = {"place": "Shops and places", "unknown": "Other places the game does not name"}
        read = [one for one in discovery.read(save)["categories"] if one["kind"] in order and (one["editable"] or one["state"] == "complete")]
        read.sort(key=lambda one: (one["kind"] == "unknown", one["label"]))
        return [toggle(one["id"], f"{one['label']} ({one['found']} / {one['locations']})" if one["kind"] == "place" else one["label"], one["state"] == "complete", order[one["kind"]], fixed=one["state"] == "complete") for one in read]

    def map_list():
        read = fog.read(save)
        entries = []
        if not read.get("problem"):
            entries.append(toggle("fog", f"The map without fog ({read['regions']} / {read['mapTotal']} regions)", not read["missing"], fixed=not read["missing"]))
        try:
            state = radio.read(save)
            locked = sum(station["locked"] for station in state["stations"])
            entries.append(toggle("radio", "Every radio station and song", not locked, fixed=not locked))
        except Exception:
            pass
        try:
            people = phonecontacts.read(save)
            left = len(people["restore"]) + len(people["add"])
            entries.append(toggle("contacts", f"Every contact of the phone ({left} left)", not left, fixed=not left, risky=True, note="A contact given before its mission can change what the story does."))
        except Exception:
            pass
        try:
            news = newsapp.read(save)
            entries.append(toggle("news", f"Every article read ({news['unread']} left)", not news["unread"], fixed=not news["canMarkRead"]))
        except Exception:
            pass
        try:
            for shop in shopintros.read(save)["shops"]:
                if not shop["seen"]:
                    entries.append(toggle("shops", "Skip the first visit of every mod shop", False))
                    break
        except Exception:
            pass
        return entries

    def estate():
        entries = []
        for one in read_garage(save)["properties"]:
            if one["kind"] not in ("garage", "edition"):
                continue
            entries.append(toggle(one["id"], one["label"], one["owned"], {"garage": "Garages", "edition": "Garages of the editions"}[one["kind"]], fixed=one["owned"] or one["experimental"] or not one["inGame"],
                                  risky=one["kind"] == "edition"))
        return entries

    def gang_list():
        return [toggle(one["id"], f"{one['operation'] or one['label']} ({one['mapName'] or one['label']})", one["cleared"], one["gang"].capitalize() if one["gang"] else "Gangs", fixed=one["cleared"] or not one["canClear"],
                       note="" if one["cleared"] or one["canClear"] else "Find it in the game first.") for one in gangs.read(save)["locations"]]

    def missions():
        read = sidemissions.read(save)
        return [toggle(one["id"], one["title"] or f"Objective {one['id']}", one["state"] == "done", f"Chapter {one['chapter']}" if one["chapter"] else "Other", fixed=one["state"] != "offered", risky=True)
                for one in read["tasks"] if one["title"] and one["state"] in ("done", "offered")]

    def rewards():
        read = rangerewards.read(save)
        entries = [toggle("all", f"The {read['total']} rewards of the shooting ranges ({', '.join(one['name'] for one in read['rewards'][:4])}…)", not read["missing"], note=f"Needs gold on every course ({read['gold']} / {read['courses']} now).", fixed=not read["missing"] or read["gold"] < read["courses"], risky=True)]
        for event in socialposts.read(save)["events"]:
            entries.append(toggle(f"post:{event['key']}", f"Offer again: {event['name']}", event.get("alreadyOn"), fixed=not event.get("canReoffer"), risky=True))
        return entries

    def fixes():
        """What blocks a story, and can be put right. The ones this save does not need stay grey."""
        waits = {"done": "Nothing to fix: it is done.", "not_reached": "The story is not there yet.", "armed": "Already put right: play on."}
        entries = []

        def fix(key, name, possible, group, note=""):
            entries.append(toggle(key, name, False, group, note, fixed=not possible, risky=True))

        for one in storyfixes.read(save)["fixes"]:
            fix(f"story:{one['key']}", one["name"], one["canFix"], "Story", "" if one["canFix"] else waits.get(one["state"], "This save does not need it."))
        for one in storyblock.read(save)["missions"]:
            if one["canFix"]:
                fix(f"block:{one['id']}", f"{one['title']}: take out what the mission has to give", True, "Story", "For a mission that stops at a wardrobe or a shop because you already own its items.")
        boards = heistprep.read(save)
        towers, intel, crates = (boards.get(key) or {} for key in ("towers", "intel", "crates"))
        fix("heist:towers", "The three cell towers of the bank heist", towers.get("canRaise"), "Heists", "" if towers.get("canRaise") else "Only while the heist is being prepared.")
        fix("heist:intel", "Monty's intel of The Missing Link", intel.get("canAdd"), "Heists", "" if intel.get("canAdd") else waits["done"] if intel.get("have") else "Only when the mission is over and its intel is missing.")
        fix("heist:crates", "The crates of Company Property", crates.get("canAdd"), "Heists", "" if crates.get("canAdd") else waits["done"] if crates.get("have") else "Only when the mission is over and its crates are missing.")
        for one in encounters.read(save)["families"]:
            fix(f"meet:{one['id']}", f"Meet again: {one['name']}", one["canReset"], "World", "" if one["canReset"] else "He can still come by himself.")
        for one in hideoutwatches.read(save)["locations"]:
            if one.get("canRepair") and one.get("basis") == "known":
                fix(f"watch:{one['owner']}", f"The missing watch of {one['label']}", True, "World", "Takes the watch you were given out of the wardrobe, so that the hideout shows it again.")
        house = safehouse.read(save)
        fix("house", "Jason's first home in Key Lento", house["restorable"] and not house["alreadyRestored"], "World", "You have it now." if house["alreadyRestored"] else "" if house["restorable"] else "Only after the end of the story.")
        return entries

    panel("cheats", "Cheats", "On the phone: hold L1 + R1 and press the arrows. Each cheat also counts as earned.", cheats)
    panel("properties", "Garages and properties", "Given for free, with their places for the cars.", estate)
    panel("map", "Map, radio and phone", "", map_list)
    panel("places", "Places discovered", "", places)
    panel("challenges", "Challenges", "", challenge_list)
    panel("stunts", "Stunts", "", stunts)
    panel("robberies", "Robberies", "Marked fully hit, as the 100% list counts them.", heists)
    panel("activities", "Games, races and shooting ranges", "Best times and scores are not written.", lines)
    panel("rewards", "Rewards and missed events", "Experimental.", rewards)
    panel("fixes", "Story fixes", "For a story or a place that is stuck. Experimental: keep the backup until you have saved in the game again.", fixes)
    panel("collectibles", "Collectibles", "", finds)
    panel("hoops", "Basketball hoops", "", hoop_list)
    panel("gyms", "Gym memberships", "", gym_list)
    panel("meditation", "Meditation spots", "", spots)
    panel("fencing", "Goods to fence", "", fences)
    panel("gangs", "Gang operations", "Only the ones already found can be cleared.", gang_list)
    panel("missions", "Side missions", "Experimental: only the ones the save offers now.", missions)
    panel("animals", "Compendium: animals", "", lambda: book("animals"))
    panel("weaponbook", "Compendium: weapons", "Discovered, not owned.", lambda: book("weapons"))
    panel("vehicles", "Compendium: vehicles to find", "", cars)
    return found


def vehicle(model):
    for name in ("label", "name", "text"):
        read = getattr(vehiclenames, name, None)
        if callable(read):
            try:
                label = read(model)
                if label:
                    return label
            except Exception:
                pass
    return tidy(model)


def edits(save, who, panels, first, second, world):
    """Adds what the ticks of these panels ask for."""
    def ticked(id):
        return [key for key, value in panels.get(id, {}).items() if int(value)]

    done = {}
    chosen = ticked("cheats")
    if chosen:
        done["cheats"] = {"cheats": [id for id in chosen if id != "story"], "story_flag": "story" in chosen}
    if ticked("challenges"):
        done["challenges"] = {"challenges": ticked("challenges")}
    if ticked("stunts"):
        ids = ticked("stunts")
        first.setdefault("stats", []).extend(savedit.stunt_edits(savedit.section(save, money.SEC_STAT), ids, {"challenges": "jumps" in ids, "basePar": "base" in ids}))
        done["stuntDiscovery"] = ids
    if ticked("robberies"):
        done["robberies"] = {"locations": ticked("robberies"), "vaults": "likely"}
    if ticked("hoops"):
        done["hoops"] = {"hoops": [int(id) for id in ticked("hoops")], "scored": True}
    if ticked("gyms"):
        done["gyms"] = {"gyms": ticked("gyms")}
    if ticked("meditation"):
        done["activities"] = {"spots": ticked("meditation"), "character": who}
    if ticked("activities"):
        lines = [key for key in ticked("activities") if key != "menus"]
        done["activities2"] = {"lines": lines, "level": {key: "counter" if key == "bret" else "full" for key in lines} if lines else "full", "unverified_ok": True, **({"extras": ["unlocks"]} if "menus" in ticked("activities") else {})}
    if ticked("fencing"):
        done["fencing"] = {"lines": ticked("fencing"), "character": who}
    if ticked("collectibles"):
        finds = ticked("collectibles")
        done["collectibles"] = {"categories": finds, "card_items": "give", "card_character": who, "watch_items": "skip",
                                "experimental": [key for key in finds if key not in ("magazines", "cards", "watches")]}
    book = {group: ticked(panel) for group, panel in (("animals", "animals"), ("weapons", "weaponbook"))}
    if any(book.values()):
        done["compendium"] = {"groups": [group for group, ids in book.items() if ids], "ids": [id for ids in book.values() for id in ids], "flag": 1, "unverified_ok": True}
    repairs = {}
    for key in ticked("fixes"):
        kind, _, id = key.partition(":")
        repairs.setdefault(kind, []).append(id)
    if repairs.get("story"):
        done["storyFixes"] = {id: True for id in repairs["story"]}
    if repairs.get("block"):
        done["storyBlock"] = {"missions": repairs["block"]}
    if repairs.get("heist"):
        done["heistPrep"] = {id: 3 if id == "towers" else True for id in repairs["heist"]}
    if repairs.get("meet"):
        done["encounters"] = {"experimental": True, "families": repairs["meet"]}
    if repairs.get("watch"):
        done["hideoutWatches"] = {"locations": repairs["watch"]}
    if "house" in repairs:
        second["restoreSafehouse"] = {"experimental": True}
    if ticked("vehicles"):
        done["vehicles"] = {"count": "all", "models": ticked("vehicles"), "flag": 1}
    if ticked("places"):
        done["discovery"] = {"categories": ticked("places"), "allow_unknown": True}
    if ticked("gangs"):
        done["gangs"] = {"clear_found": ticked("gangs"), "experimental": True}
    if ticked("missions"):
        done["sidemissions"] = {"experimental": True, "tasks": ticked("missions")}
    rewards = ticked("rewards")
    if "all" in rewards:
        done["rangeRewards"] = {"experimental": True, "give": "all"}
    posts = {key.split(":", 1)[1]: True for key in rewards if key.startswith("post:")}
    if posts:
        done["missedEvents"] = posts
    chosen = ticked("map")
    if "shops" in chosen:
        done["shopIntros"] = {"experimental": True, "mark": "all"}
    if "fog" in chosen:
        world["fog"] = "known"
    if "radio" in chosen:
        world["radio"] = {"unlock": "all", "vault": True}
    if "contacts" in chosen:
        people = phonecontacts.read(save)
        world["contacts"] = {"restore": [one["id"] for one in people["restore"]], "add": [one["id"] for one in people["add"]]}
    if "news" in chosen:
        world["news"] = {"read": "all"}
    if ticked("properties"):
        second.setdefault("garage", {"experimental": True})["properties"] = {"give": ticked("properties")}
    if done:
        second["completion"] = done

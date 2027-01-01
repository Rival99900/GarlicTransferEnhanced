# Part of GarlicTransfer Enhanced (GPL-3.0). Uses the engine of Save Garage by NotHGM, see NOTICE.
"""What this app adds to the engine: a stronger vest, needs that stop, days later, and the age of a save.

The facts come from Save Garage 1.70.0 and the players it thanks (theofficialrhett, StackTheFennec): the game takes any
maximum for the vest and keeps it, and every timer is compared with the one clock of the save.
"""
import calendar
import json
import time

import featurelib as fl
import jsonedit as je
import levels
import player
import teleport
import world

# The maximum of the vest. The values are 32-bit floats: next to 2^40, a shot is too small to change it.
VESTS = (("As it is", None), ("As the game gives it: 150", 150.0), ("10,000", 10_000.0), ("Nothing gets through", float(2 ** 40)))
NEEDS = ("As they are", "Never hungry, tired or out of shape", "As the game counts them")
MOST_DAYS = 30

DAY = 86400
TIMERS = {"lucia": "$0x539625d9", "jason": "$0x2c2a78ac"}
TIME, KIND, UPDATED = "$0x84e05b57", "$0xdc34ebfa", "$0x119dc4e7"
CARDIO_LOSS, STRENGTH_LOSS, SLEEP, MEAL = 0, 1, 8, 9
NEED = (MEAL, SLEEP, STRENGTH_LOSS, CARDIO_LOSS)
AFTER_WORKOUT = (3, 4)
TEN_YEARS = 3650 * DAY
FAR = 30 * DAY
SAVED_AT = "$0xebeb1c7f"
# After three weeks the game forgets where the character was and starts at home.
OLD = 7 * DAY


def vest_of(save, who):
    """(span of the armour, span of its maximum, span of the cached flag, the maximum), or None without a vest."""
    text = fl.Save(save).text(player.LOOKS)
    found = player._outfits(text).get(who)
    if not found or len(found["parts"]) <= player.VEST_PART:
        return None
    part = found["parts"][player.VEST_PART]
    most = float(text[slice(*part[player.K_MAX])])
    return (part[player.K_ARMOUR], part[player.K_MAX], found["cached"], most) if most > 0 else None


def stronger_vest(save, who, most):
    found = vest_of(save, who)
    if not found:
        raise fl.FeatureError("vest_missing")
    opened = fl.Save(save)
    text = opened.text(player.LOOKS)
    value = b"%.6f" % most
    for (start, end), new in sorted(((found[0], value), (found[1], value), (found[2], b"true")), reverse=True):
        text = fl.splice(text, start, end, new)
    opened.set_text(player.LOOKS, text)
    return opened.build()


def timers_of(save, who):
    """(span of the list, [[time, kind]], when the record last changed), or None when the save has another layout."""
    text = fl.Save(save).text(levels.SEC)
    try:
        now = levels._token(text, who, UPDATED)[1]
        span = fl.walk(text, *levels.PATH, TIMERS[who])
        rows = [[row[TIME], row[KIND]] for row in json.loads(text[slice(*span)])]
    except (fl.FeatureError, KeyError, TypeError, ValueError, IndexError):
        return None
    kinds = [kind for _, kind in rows]
    usual = kinds.count(MEAL) == kinds.count(SLEEP) == 1 and len(set(kinds)) == len(kinds)
    return (span, rows, now) if usual and 0 < now < 2 ** 31 - TEN_YEARS - 365 * DAY else None


def stopped(save, who):
    found = timers_of(save, who)
    return bool(found) and all(any(kind == need and when - found[2] > FAR for when, kind in found[1]) for need in NEED)


def counts(rows, now, stop):
    """The counts of hunger, sleep and shape, put ten years ahead or back to what the game writes."""
    if stop:
        kept = [[now + TEN_YEARS if kind in NEED else when, kind] for when, kind in rows if kind not in AFTER_WORKOUT]
        return kept + [[now + TEN_YEARS, need] for need in (STRENGTH_LOSS, CARDIO_LOSS) if need not in [kind for _, kind in rows]]
    usual = {MEAL: now, SLEEP: now, STRENGTH_LOSS: now + 3 * DAY, CARDIO_LOSS: now + 3 * DAY}
    return [[usual[kind] if kind in usual and when - now > FAR else when, kind] for when, kind in rows]


def set_needs(save, who, stop):
    found = timers_of(save, who)
    if not found:
        raise fl.FeatureError("levels_layout")
    span, rows, now = found
    rows = counts(rows, now, stop)
    opened = fl.Save(save)
    text = b"[" + b",".join(b'{"%s":%d,"%s":%d}' % (TIME.encode(), when, KIND.encode(), kind) for when, kind in rows) + b"]"
    opened.set_text(levels.SEC, fl.splice(opened.text(levels.SEC), *span, text))
    return opened.build()


def later(save, days):
    """The clock some days further: what the game makes the player wait for is over, as after as many nights."""
    opened = fl.Save(save)
    now = {key: int(float(je.get(opened.text(world.SIMPLE), world._code(world.SIMPLE) + [path]))) for key, path in world.K.items()}
    seconds = calendar.timegm((now["year"], now["month"] + 1, now["day"], now["hour"], now["minute"], now["second"])) + days * DAY
    then = time.gmtime(seconds)
    for section in (world.SIMPLE, world.PERSIST):
        text = opened.text(section)
        for key, value in (("day", then.tm_mday), ("month", then.tm_mon - 1), ("year", then.tm_year)):
            text = je.put(text, world._code(section) + [world.K[key]], je.fmt_int(value))
        opened.set_text(section, text)
    opened.set_text(world.SPAWN, je.put(opened.text(world.SPAWN), world._spawn() + [world.LAST_TIME], je.fmt_int(seconds)))
    return opened.build()


def keep_place(save):
    """A save of more than a week gets a date of yesterday: the game starts an old one at home, not where it was told to."""
    opened = fl.Save(save)
    path = teleport._spawn_path() + [SAVED_AT]
    try:
        saved = int(je.get(opened.text(teleport.SPAWN), path))
    except (je.PathError, ValueError):
        return save
    now = int(time.time())
    if not 0 < saved < now - OLD:
        return save
    opened.set_text(teleport.SPAWN, je.put(opened.text(teleport.SPAWN), path, b"%d" % (now - DAY)))
    return opened.build()


def read(save, who):
    vest = vest_of(save, who)
    return {"vest": vest[3] if vest else None, "needs": stopped(save, who) if timers_of(save, who) else None}


def apply(save, who, values, moved):
    """(save, what changed): runs after the engine, so that a vest it just put on gets its maximum too."""
    lines = []
    strength = int(values.get("vestPower", 0))
    if strength:
        label, most = VESTS[strength]
        save = stronger_vest(save, who, most)
        lines.append(f"Armour of the vest: {label.lower()}")
    needs = int(values.get("needs", 0))
    if needs:
        save = set_needs(save, who, needs == 1)
        lines.append(f"Hunger, sleep and shape: {NEEDS[needs].lower()}")
    days = min(MOST_DAYS, max(0, int(values.get("days", 0))))
    if days:
        save = later(save, days)
        lines.append(f"{days} {'day' if days == 1 else 'days'} later")
    return (keep_place(save) if moved else save), lines

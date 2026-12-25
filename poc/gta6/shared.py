"""What the modules of this editor share."""
import functools

from .setup import ready  # noqa: F401 (the folder of the engine)

import garage

WHO = ("lucia", "jason")


@functools.lru_cache(maxsize=1)
def read_garage(save):
    """The garage is read for the cars and for the properties."""
    return garage.read(save)


def name_of(who):
    return who.title()


def field(key, label, value, low, high, group, note="", **more):
    return {"key": key, "label": label, "value": value, "min": low, "max": high, "group": group, "editable": True, "note": note, **more}


def toggle(key, label, on, group="", note="", fixed=False, risky=False):
    """fixed: cannot change (already done, or not yet possible). risky: never in a quick change."""
    return {"key": str(key), "label": label, "value": int(bool(on)), "min": 0, "max": 1, "step": 1, "toggle": True,
            **({"group": group} if group else {}), **({"note": note} if note else {}), **({"fixed": True} if fixed else {}), **({"risky": True} if risky else {})}

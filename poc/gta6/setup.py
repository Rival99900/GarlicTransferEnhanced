"""Makes the modules of the engine (engine/) importable: they import each other by name."""
from pathlib import Path
import sys

FOLDER = str(Path(__file__).resolve().parent / "engine")
if FOLDER not in sys.path:
    sys.path.insert(0, FOLDER)
ready = True

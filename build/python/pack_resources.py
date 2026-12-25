"""The files of the portable exe as one .xz: python pack_resources.py <file> <pack>.

LZMA with the x86 filter, which suits programs (Python and its libraries are two
thirds of it): 1.3 MB less than brotli. Read by src-tauri/src/portable.rs.
"""
import lzma
from pathlib import Path
import sys

FILTERS = [{"id": lzma.FILTER_X86}, {"id": lzma.FILTER_LZMA2, "preset": 9 | lzma.PRESET_EXTREME}]

if __name__ == "__main__":
    data = Path(sys.argv[1]).read_bytes()
    Path(sys.argv[2]).write_bytes(lzma.compress(data, check=lzma.CHECK_CRC32, filters=FILTERS))

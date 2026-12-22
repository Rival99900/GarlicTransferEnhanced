"""Reads and writes Unreal Engine 4 saves (GVAS, tagged properties).

Everything is kept: reading a save and writing it back gives the same bytes.
The sizes stored in the file are computed again, so values, list entries and
names of any length can change.

A list of properties is a `Props` object, a property a `Prop`:
    Prop.name, Prop.type, Prop.value
    Prop.extra   what the tag holds beside its size (struct name, enum name,
                 types of an array or a map)
Values: numbers, booleans and strings are plain; an enum or a name is a
string; an array or a set is a list; a map a list of [key, value]; a struct is
a Props, or bytes for the types the engine writes without tags.
"""
import struct

NATIVE = {"Vector": 12, "Rotator": 12, "Quat": 16, "LinearColor": 16, "Color": 4, "Vector2D": 8, "DateTime": 8,
          "Timespan": 8, "Guid": 16, "IntPoint": 8}
NUMBERS = {"IntProperty": "i", "UInt32Property": "I", "Int64Property": "q", "UInt64Property": "Q", "Int16Property": "h",
           "UInt16Property": "H", "Int8Property": "b", "FloatProperty": "f", "DoubleProperty": "d"}
STRINGS = {"StrProperty", "NameProperty", "EnumProperty", "ObjectProperty"}


class GvasError(Exception):
    pass


class Text(str):
    """A string and how the file writes it: UTF-16, or null (size 0)."""
    wide = False
    null = False


class Prop:
    __slots__ = ("name", "type", "extra", "value", "index", "guid")

    def __init__(self, name, kind, value, extra=None, index=0, guid=b""):
        self.name, self.type, self.value, self.extra = name, kind, value, extra
        self.index, self.guid = index, guid


class Props(list):
    """A list of Prop, also read by name."""

    def find(self, name):
        return next((prop for prop in self if prop.name == name), None)

    def get(self, name, default=None):
        found = self.find(name)
        return default if found is None else found.value

    def set(self, name, value):
        found = self.find(name)
        if found is None:
            raise GvasError(f"{name} is not in this save.")
        found.value = value


class Reader:
    def __init__(self, data):
        self.data, self.at = data, 0

    def take(self, size):
        if size < 0 or self.at + size > len(self.data):
            raise GvasError("The save ends too early.")
        out = self.data[self.at:self.at + size]
        self.at += size
        return bytes(out)

    def unpack(self, fmt):
        return struct.unpack("<" + fmt, self.take(struct.calcsize("<" + fmt)))[0]

    def text(self):
        size = self.unpack("i")
        if not size:
            out = Text("")
            out.null = True
            return out
        raw = self.take(-size * 2 if size < 0 else size)
        if size < 0:
            out = Text(raw[:-2].decode("utf-16-le", "surrogatepass"))
            out.wide = True
            return out
        return Text(raw[:-1].decode("latin-1"))

    def props(self):
        out = Props()
        while True:
            name = self.text()
            if name == "None":
                return out
            kind = self.text()
            size, index = self.unpack("i"), self.unpack("i")
            extra = None
            if kind == "StructProperty":
                extra = [self.text(), self.take(16)]
            elif kind == "BoolProperty":
                extra = self.unpack("B")
            elif kind in ("EnumProperty", "ByteProperty", "ArrayProperty", "SetProperty"):
                extra = self.text()
            elif kind == "MapProperty":
                extra = [self.text(), self.text()]
            guid = self.take(16) if self.unpack("B") else b""
            start = self.at
            if kind == "BoolProperty":
                value, extra = bool(extra), None
            else:
                value = self.value(kind, extra, size)
            if self.at != start + size:
                raise GvasError(f"{name}: unknown content ({kind}).")
            out.append(Prop(name, kind, value, extra, index, guid))

    def value(self, kind, extra, size):
        if kind == "StructProperty":
            return self.struct(extra[0], size)
        if kind == "ByteProperty":
            return self.unpack("B") if extra == "None" else self.text()
        if kind in ("ArrayProperty", "SetProperty"):
            removed = self.unpack("i") if kind == "SetProperty" else 0
            if removed:
                raise GvasError("A set with removed values is not supported.")
            count = self.unpack("i")
            if extra == "StructProperty" and kind == "ArrayProperty":
                return self.struct_array(count)
            if extra == "ByteProperty":
                return self.take(count)
            return [self.item(extra) for _ in range(count)]
        if kind == "MapProperty":
            if self.unpack("i"):
                raise GvasError("A map with removed values is not supported.")
            return [[self.item(extra[0]), self.item(extra[1])] for _ in range(self.unpack("i"))]
        return self.item(kind)

    def struct(self, name, size):
        if name in NATIVE:
            return self.take(NATIVE[name])
        return self.props()

    def struct_array(self, count):
        """[the tag of the array: name, struct name, guid] then its entries."""
        name, kind, _, index = self.text(), self.text(), self.unpack("i"), self.unpack("i")
        head = [name, kind, index, self.text(), self.take(16), self.take(1)]
        return StructList(head, [self.struct(head[3], None) for _ in range(count)])

    def item(self, kind):
        if kind in NUMBERS:
            return self.unpack(NUMBERS[kind])
        if kind in STRINGS:
            return self.text()
        if kind == "BoolProperty":
            return bool(self.unpack("B"))
        if kind == "ByteProperty":
            return self.unpack("B")
        if kind == "StructProperty":
            return self.props()
        raise GvasError(f"Unknown property type {kind}.")


class StructList(list):
    def __init__(self, head, items):
        super().__init__(items)
        self.head = head


def _text(value):
    if getattr(value, "null", False) and not value:
        return struct.pack("<i", 0)
    if getattr(value, "wide", False) or any(ord(char) > 0x7F for char in value):
        try:
            if not getattr(value, "wide", False):
                raise UnicodeEncodeError("ascii", value, 0, 1, "")
        except UnicodeEncodeError:
            pass
        raw = value.encode("utf-16-le", "surrogatepass") + b"\0\0"
        return struct.pack("<i", -(len(raw) // 2)) + raw
    raw = value.encode("latin-1") + b"\0"
    return struct.pack("<i", len(raw)) + raw


def _item(kind, value):
    if kind in NUMBERS:
        return struct.pack("<" + NUMBERS[kind], value)
    if kind in STRINGS:
        return _text(value)
    if kind in ("BoolProperty", "ByteProperty"):
        return struct.pack("<B", value)
    return _struct(value)


def _struct(value):
    return value if isinstance(value, bytes) else write_props(value)


def _value(prop):
    kind, extra, value = prop.type, prop.extra, prop.value
    if kind == "StructProperty":
        return _struct(value)
    if kind == "ByteProperty":
        return struct.pack("<B", value) if extra == "None" else _text(value)
    if kind in ("ArrayProperty", "SetProperty"):
        start = struct.pack("<i", 0) if kind == "SetProperty" else b""
        start += struct.pack("<i", len(value))
        if isinstance(value, StructList):
            body = b"".join(_struct(item) for item in value)
            name, tag, index, struct_name, guid, has_guid = value.head
            return (start + _text(name) + _text(tag) + struct.pack("<ii", len(body), index)
                    + _text(struct_name) + guid + has_guid + body)
        if extra == "ByteProperty":
            return start + bytes(value)
        return start + b"".join(_item(extra, item) for item in value)
    if kind == "MapProperty":
        return struct.pack("<ii", 0, len(value)) + b"".join(
            _item(extra[0], key) + _item(extra[1], item) for key, item in value)
    return _item(kind, value)


def write_props(props):
    out = []
    for prop in props:
        body = b"" if prop.type == "BoolProperty" else _value(prop)
        out.append(_text(prop.name) + _text(prop.type) + struct.pack("<ii", len(body), prop.index))
        if prop.type == "StructProperty":
            out.append(_text(prop.extra[0]) + prop.extra[1])
        elif prop.type == "BoolProperty":
            out.append(struct.pack("<B", prop.value))
        elif prop.type == "MapProperty":
            out.append(_text(prop.extra[0]) + _text(prop.extra[1]))
        elif prop.extra is not None:
            out.append(_text(prop.extra))
        out.append((b"\1" + prop.guid) if prop.guid else b"\0")
        out.append(body)
    out.append(_text("None"))
    return b"".join(out)


def read(data):
    """(header bytes, class name, properties, last bytes) of a save."""
    reader = Reader(data)
    if reader.take(4) != b"GVAS":
        raise GvasError("This is not an Unreal Engine save.")
    reader.take(8 + 10)                     # versions of the save, the package and the engine
    reader.text()
    reader.take(4)
    reader.take(reader.unpack("i") * 20)    # custom versions
    head = bytes(data[:reader.at])
    name = reader.text()
    props = reader.props()
    return head, name, props, bytes(data[reader.at:])


def write(head, name, props, tail):
    return head + _text(name) + write_props(props) + tail


def copy(value):
    """A separate copy of a value read from a save."""
    if isinstance(value, Props):
        return Props(Prop(p.name, p.type, copy(p.value), copy(p.extra), p.index, p.guid) for p in value)
    if isinstance(value, StructList):
        return StructList(list(value.head), [copy(item) for item in value])
    if isinstance(value, list):
        return [copy(item) for item in value]
    return value

//! Reads and writes Unreal Engine 4 and 5 saves (GVAS, tagged properties).
//!
//! Everything is kept: reading a save and writing it back gives the same
//! bytes. The sizes stored in the file are computed again, so values, list
//! entries and names of any length can change.
use super::common::Raw;
use crate::bail;
use crate::error::{Error, Result};

/// A string; `raw` is how the file writes it, when it comes from one.
#[derive(Clone, Default)]
pub struct Text { pub value: String, raw: Vec<u8> }

impl From<&str> for Text {
    fn from(value: &str) -> Self {
        let mut raw = Vec::new();
        if value.is_ascii() {
            raw.extend((value.len() as i32 + 1).to_le_bytes());
            raw.extend(value.as_bytes());
            raw.push(0);
        } else {
            let wide = super::common::utf16(value);
            raw.extend((-(wide.len() as i32 / 2 + 1)).to_le_bytes());
            raw.extend(wide);
            raw.extend([0, 0]);
        }
        Self { value: value.into(), raw }
    }
}

/// What the tag of a property holds beside its size.
#[derive(Clone)]
pub enum Extra { None, Struct(Text, [u8; 16]), One(Text), Two(Text, Text) }

#[derive(Clone)]
pub enum Data {
    /// A number, as the file writes it.
    Number(Vec<u8>),
    Bool(bool),
    Text(Text),
    /// A list of bytes, or a type the engine writes without tags.
    Bytes(Vec<u8>),
    List(Vec<Data>),
    /// Structs, after the tag of their list.
    Structs(Box<Head>, Vec<Data>),
    Map(Vec<(Data, Data)>),
    Props(Props),
    /// A value this reader does not understand: its bytes are kept as they are.
    Raw(Vec<u8>),
}

#[derive(Clone)]
pub struct Head { name: Text, kind: Text, index: i32, struct_name: Text, guid: [u8; 17] }

#[derive(Clone)]
pub struct Prop { pub name: Text, kind: Text, extra: Extra, pub data: Data, index: i32, guid: Option<[u8; 16]>, whole: Option<Whole> }

/// The tag of Unreal Engine 5.4: the whole type as the file writes it, and what follows the size.
#[derive(Clone)]
struct Whole { kind: Vec<u8>, flags: u8, rest: Vec<u8> }

/// A type of Unreal Engine 5.4, with the types it is made of: a map of names and numbers...
struct Kind { name: Text, inner: Vec<Kind> }

/// What the byte after the size says.
mod flags {
    pub const INDEX: u8 = 1;
    pub const GUID: u8 = 2;
    pub const MORE: u8 = 4;
    pub const BINARY: u8 = 8;
    pub const TRUE: u8 = 16;
}

#[derive(Clone, Default)]
pub struct Props(pub Vec<Prop>);

/// Size of the types the engine writes without tags; `wide` since Unreal Engine
/// 5, whose places are double numbers.
fn native(name: &str, wide: bool) -> Option<usize> {
    Some(match name {
        "Vector" | "Rotator" if wide => 24,
        "Quat" if wide => 32,
        "Vector2D" if wide => 16,
        "Vector" | "Rotator" => 12, "Quat" | "LinearColor" | "Guid" | "GUID" => 16, "Color" => 4, "Vector2D" | "DateTime" | "Timespan" | "IntPoint" => 8, _ => return None })
}

fn number_size(kind: &str) -> Option<usize> {
    Some(match kind {
        "IntProperty" | "UInt32Property" | "FloatProperty" => 4,
        "Int64Property" | "UInt64Property" | "DoubleProperty" => 8,
        "Int16Property" | "UInt16Property" => 2,
        "Int8Property" => 1,
        _ => return None,
    })
}

fn is_text(kind: &str) -> bool {
    matches!(kind, "StrProperty" | "NameProperty" | "EnumProperty" | "ObjectProperty")
}

impl Props {
    pub fn get(&self, name: &str) -> Option<&Data> {
        self.0.iter().find(|prop| prop.name.value == name).map(|prop| &prop.data)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut Data> {
        self.0.iter_mut().find(|prop| prop.name.value == name).map(|prop| &mut prop.data)
    }

    pub fn props(&self, name: &str) -> Option<&Props> {
        match self.get(name) { Some(Data::Props(props)) => Some(props), _ => None }
    }

    pub fn props_mut(&mut self, name: &str) -> Option<&mut Props> {
        match self.get_mut(name) { Some(Data::Props(props)) => Some(props), _ => None }
    }

    /// The structs of a list.
    pub fn structs(&self, name: &str) -> impl Iterator<Item = &Props> {
        let list = match self.get(name) { Some(Data::Structs(_, list) | Data::List(list)) => list.as_slice(), _ => &[] };
        list.iter().filter_map(|item| if let Data::Props(props) = item { Some(props) } else { None })
    }

    pub fn structs_mut(&mut self, name: &str) -> impl Iterator<Item = &mut Props> {
        self.list_mut(name).into_iter().flatten().filter_map(|item| if let Data::Props(props) = item { Some(props) } else { None })
    }

    pub fn list_mut(&mut self, name: &str) -> Option<&mut Vec<Data>> {
        match self.get_mut(name) { Some(Data::Structs(_, list) | Data::List(list)) => Some(list), _ => None }
    }

    pub fn text(&self, name: &str) -> &str {
        match self.get(name) { Some(Data::Text(text)) => &text.value, _ => "" }
    }

    pub fn flag(&self, name: &str) -> bool {
        matches!(self.get(name), Some(Data::Bool(true)))
    }

    /// Writes a whole number the game left out because it was 0, next to another one of the same kind.
    pub fn put_int(&mut self, name: &str, like: &str, value: i32) -> bool {
        let data = Data::Number(value.to_le_bytes().to_vec());
        if self.set(name, data.clone()) { return true }
        let Some(at) = self.0.iter().position(|prop| prop.name.value == like && matches!(&prop.data, Data::Number(raw) if raw.len() == 4)) else { return false };
        let mut prop = self.0[at].clone();
        prop.name = name.into();
        prop.data = data;
        self.0.insert(at + 1, prop);
        true
    }

    /// A number, whatever its type; 0 when the game left it out.
    pub fn number(&self, name: &str) -> f64 {
        let Some(prop) = self.0.iter().find(|prop| prop.name.value == name) else { return 0.0 };
        let Data::Number(raw) = &prop.data else { return 0.0 };
        match prop.kind.value.as_str() {
            "FloatProperty" => raw.f32(0).map_or(0.0, f64::from),
            "DoubleProperty" => raw.u64(0).map_or(0.0, f64::from_bits),
            "UInt32Property" => raw.u32(0).map_or(0.0, f64::from),
            _ => {
                // A byte has no sign: the level 255 of a modded Pal is not -1.
                let signed = !matches!(prop.kind.value.as_str(), "ByteProperty" | "UInt16Property" | "UInt64Property");
                let filler = if signed && raw.last().is_some_and(|byte| byte & 0x80 != 0) { 0xFF } else { 0 };
                let mut wide = [filler; 8];
                wide[..raw.len()].copy_from_slice(raw);
                i64::from_le_bytes(wide) as f64
            }
        }
    }

    /// Changes a value the save holds; its type stays the same.
    pub fn set(&mut self, name: &str, value: Data) -> bool {
        let Some(prop) = self.0.iter_mut().find(|prop| prop.name.value == name) else { return false };
        prop.data = match (&prop.data, value) {
            (Data::Number(raw), Data::Number(value)) if prop.kind.value == "FloatProperty" => {
                debug_assert_eq!(raw.len(), 4);
                Data::Number((value.u64(0).unwrap_or(0) as i64 as f32).to_le_bytes().to_vec())
            }
            // The play time of Lies of P.
            (Data::Number(_), Data::Number(value)) if prop.kind.value == "DoubleProperty" => Data::Number((value.u64(0).unwrap_or(0) as i64 as f64).to_le_bytes().to_vec()),
            (Data::Number(raw), Data::Number(value)) => Data::Number(value[..raw.len()].to_vec()),
            (_, value) => value,
        };
        true
    }

    /// Changes a value, or adds it when the game left it out.
    pub fn put(&mut self, name: &str, kind: &str, extra: Extra, data: Data) {
        match self.0.iter_mut().find(|prop| prop.name.value == name) {
            Some(prop) => prop.data = data,
            None => self.0.push(Prop { name: name.into(), kind: kind.into(), extra, data, index: 0, guid: None, whole: None }),
        }
    }

    /// A list of structs, made here when the game left it out.
    pub fn put_structs(&mut self, name: &str, kind: &str, all: Vec<Props>) {
        let all: Vec<Data> = all.into_iter().map(Data::Props).collect();
        if let Some(list) = self.list_mut(name) { *list = all; return }
        let head = Head { name: name.into(), kind: "StructProperty".into(), index: 0, struct_name: kind.into(), guid: [0; 17] };
        self.put(name, "ArrayProperty", Extra::One("StructProperty".into()), Data::Structs(Box::new(head), all));
    }

    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.0.len();
        self.0.retain(|prop| prop.name.value != name);
        self.0.len() != before
    }

    pub fn insert_int(&mut self, at: usize, name: &str, value: i64) {
        let data = Data::Number((value as i32).to_le_bytes().to_vec());
        self.0.insert(at, Prop { name: name.into(), kind: "IntProperty".into(), extra: Extra::None, data, index: 0, guid: None, whole: None });
    }
}

impl Prop {
    /// A whole number of an Unreal Engine 5.4 save, made from nothing.
    pub fn whole_int(name: &str) -> Self {
        let kind = [&Text::from("IntProperty").raw[..], &[0; 4]].concat();
        Self { name: name.into(), kind: "IntProperty".into(), extra: Extra::None, data: Data::Number(vec![0; 4]), index: 0, guid: None, whole: Some(Whole { kind, flags: 0, rest: Vec::new() }) }
    }
}

impl From<i64> for Data {
    fn from(value: i64) -> Self {
        Self::Number(value.to_le_bytes().to_vec())
    }
}

struct Reader<'a> { data: &'a [u8], at: usize, wide: bool, whole: bool }

impl Reader<'_> {
    fn take(&mut self, size: usize) -> Result<Vec<u8>> {
        let end = self.at.checked_add(size).filter(|end| *end <= self.data.len()).ok_or_else(|| Error::new("The save ends too early."))?;
        let bytes = self.data[self.at..end].to_vec();
        self.at = end;
        Ok(bytes)
    }

    fn int(&mut self) -> Result<i32> {
        self.take(4)?.i32(0)
    }

    fn count(&mut self) -> Result<usize> {
        usize::try_from(self.int()?).ok().filter(|count| *count <= self.data.len()).ok_or_else(|| Error::new("The save ends too early."))
    }

    fn guid(&mut self) -> Result<[u8; 16]> {
        self.take(16)?.as_slice().at(0)
    }

    fn text(&mut self) -> Result<Text> {
        let start = self.at;
        let size = self.int()?;
        let raw = self.take(size.unsigned_abs() as usize * if size < 0 { 2 } else { 1 })?;
        let value = if size < 0 {
            let units: Vec<u16> = raw[..raw.len() - 2].chunks(2).map(|unit| u16::from_le_bytes([unit[0], unit[1]])).collect();
            String::from_utf16_lossy(&units)
        } else {
            raw.iter().take(raw.len().saturating_sub(1)).map(|byte| char::from(*byte)).collect()
        };
        Ok(Text { value, raw: self.data[start..self.at].to_vec() })
    }

    fn props(&mut self) -> Result<Props> {
        let mut props = Vec::new();
        loop {
            let name = self.text()?;
            if name.value == "None" {
                return Ok(Props(props));
            }
            if self.whole {
                props.push(self.whole_prop(name)?);
                continue;
            }
            let kind = self.text()?;
            let (size, index) = (self.int()?, self.int()?);
            let mut held = false;
            let extra = match kind.value.as_str() {
                "StructProperty" => Extra::Struct(self.text()?, self.guid()?),
                "BoolProperty" => {
                    held = self.take(1)?[0] != 0;
                    Extra::None
                }
                "EnumProperty" | "ByteProperty" | "ArrayProperty" | "SetProperty" => Extra::One(self.text()?),
                "MapProperty" => Extra::Two(self.text()?, self.text()?),
                _ => Extra::None,
            };
            let guid = if self.take(1)?[0] != 0 { Some(self.guid()?) } else { None };
            let start = self.at;
            let data = if kind.value == "BoolProperty" { Data::Bool(held) } else {
                let read = self.value(&kind.value, &extra);
                self.sized(start, size, read)?
            };
            props.push(Prop { name, kind, extra, data, index, guid, whole: None });
        }
    }

    /// A value, or its bytes when it is not what its size says.
    fn sized(&mut self, start: usize, size: i32, read: Result<Data>) -> Result<Data> {
        let size = usize::try_from(size).map_err(|_| Error::new("The save ends too early."))?;
        match read {
            Ok(data) if self.at - start == size => Ok(data),
            _ => { self.at = start; self.take(size).map(Data::Raw) }
        }
    }

    fn kind(&mut self) -> Result<Kind> {
        let (name, count) = (self.text()?, self.count()?);
        const MOST: usize = 8;
        if count > MOST { bail!("The save ends too early."); }
        Ok(Kind { name, inner: (0..count).map(|_| self.kind()).collect::<Result<_>>()? })
    }

    fn whole_prop(&mut self, name: Text) -> Result<Prop> {
        let start = self.at;
        let kind = self.kind()?;
        let written = self.data[start..self.at].to_vec();
        let (size, flags) = (self.int()?, self.take(1)?[0]);
        let start = self.at;
        if flags & flags::MORE != 0 { bail!("{}: unknown content ({}).", name.value, kind.name.value); }
        let index = if flags & flags::INDEX != 0 { self.int()? } else { 0 };
        let guid = if flags & flags::GUID != 0 { Some(self.guid()?) } else { None };
        let rest = self.data[start..self.at].to_vec();
        let start = self.at;
        let data = if kind.name.value == "BoolProperty" { Data::Bool(flags & flags::TRUE != 0) } else {
            let read = if flags & flags::BINARY != 0 && !kind.inner.first().is_some_and(|one| native(&one.name.value, self.wide).is_some()) { Err(Error::new("binary")) } else { self.whole_value(&kind) };
            self.sized(start, size, read)?
        };
        let first = |at: usize| kind.inner.get(at).map_or_else(Text::default, |one| one.name.clone());
        let extra = match kind.inner.len() { 0 => Extra::None, _ if kind.name.value == "StructProperty" => Extra::Struct(first(0), [0; 16]), 1 => Extra::One(first(0)), _ => Extra::Two(first(0), first(1)) };
        Ok(Prop { name, kind: kind.name, extra, data, index, guid, whole: Some(Whole { kind: written, flags, rest }) })
    }

    fn whole_value(&mut self, kind: &Kind) -> Result<Data> {
        let name = kind.name.value.as_str();
        match (name, kind.inner.as_slice()) {
            ("StructProperty", [one, ..]) => self.structure(&one.name.value),
            ("ByteProperty", [_, ..]) => self.text().map(Data::Text),
            ("ByteProperty", []) => self.take(1).map(Data::Number),
            ("ArrayProperty" | "SetProperty", [one]) => {
                if name == "SetProperty" && self.int()? != 0 { bail!("A set with removed values is not supported."); }
                let count = self.count()?;
                if one.name.value == "ByteProperty" && one.inner.is_empty() { return self.take(count).map(Data::Bytes) }
                (0..count).map(|_| self.whole_value(one)).collect::<Result<_>>().map(Data::List)
            }
            ("MapProperty", [key, one]) => {
                if self.int()? != 0 { bail!("A map with removed values is not supported."); }
                (0..self.count()?).map(|_| Ok((self.whole_value(key)?, self.whole_value(one)?))).collect::<Result<_>>().map(Data::Map)
            }
            _ => self.item(name),
        }
    }

    fn value(&mut self, kind: &str, extra: &Extra) -> Result<Data> {
        match (kind, extra) {
            ("StructProperty", Extra::Struct(name, _)) => self.structure(&name.value),
            ("ByteProperty", Extra::One(name)) if name.value != "None" => self.text().map(Data::Text),
            ("ByteProperty", _) => self.take(1).map(Data::Number),
            ("ArrayProperty" | "SetProperty", Extra::One(item)) => {
                if kind == "SetProperty" && self.int()? != 0 {
                    bail!("A set with removed values is not supported.");
                }
                let count = self.count()?;
                match item.value.as_str() {
                    "StructProperty" if kind == "ArrayProperty" => {
                        let (name, tag, _, index) = (self.text()?, self.text()?, self.int()?, self.int()?);
                        let head = Head { name, kind: tag, index, struct_name: self.text()?, guid: self.take(17)?.as_slice().at(0)? };
                        let items = (0..count).map(|_| self.structure(&head.struct_name.value)).collect::<Result<_>>()?;
                        Ok(Data::Structs(Box::new(head), items))
                    }
                    "ByteProperty" => self.take(count).map(Data::Bytes),
                    item => (0..count).map(|_| self.item(item)).collect::<Result<_>>().map(Data::List),
                }
            }
            ("MapProperty", Extra::Two(key, item)) => {
                if self.int()? != 0 {
                    bail!("A map with removed values is not supported.");
                }
                let count = self.count()?;
                (0..count).map(|_| Ok((self.item(&key.value)?, self.item(&item.value)?))).collect::<Result<_>>().map(Data::Map)
            }
            _ => self.item(kind),
        }
    }

    fn structure(&mut self, name: &str) -> Result<Data> {
        match native(name, self.wide) { Some(size) => self.take(size).map(Data::Bytes), None => self.props().map(Data::Props) }
    }

    /// A list or a map does not say what its structs are: the ones without
    /// properties are identifiers.
    fn at_props(&self) -> bool {
        let Some(size) = self.data.i32(self.at).ok().filter(|size| (2..=256).contains(size)) else { return false };
        self.data.get(self.at + 4..self.at + 4 + size as usize).is_some_and(|name| name[..name.len() - 1].iter().all(|byte| (0x20..0x7F).contains(byte)) && name.ends_with(&[0]))
    }

    fn item(&mut self, kind: &str) -> Result<Data> {
        if let Some(size) = number_size(kind) {
            return self.take(size).map(Data::Number);
        }
        match kind {
            kind if is_text(kind) => self.text().map(Data::Text),
            "BoolProperty" => Ok(Data::Bool(self.take(1)?[0] != 0)),
            "ByteProperty" => self.take(1).map(Data::Number),
            "StructProperty" if self.at_props() => self.props().map(Data::Props),
            "StructProperty" => self.take(16).map(Data::Bytes),
            _ => bail!("Unknown property type {kind}."),
        }
    }
}

fn write_int(out: &mut Vec<u8>, value: usize) {
    out.extend((value as i32).to_le_bytes());
}

fn write_data(out: &mut Vec<u8>, data: &Data) {
    match data {
        Data::Number(raw) | Data::Bytes(raw) | Data::Raw(raw) => out.extend(raw),
        Data::Bool(value) => out.push(u8::from(*value)),
        Data::Text(text) => out.extend(&text.raw),
        Data::List(items) => items.iter().for_each(|item| write_data(out, item)),
        Data::Map(items) => items.iter().for_each(|(key, item)| {
            write_data(out, key);
            write_data(out, item);
        }),
        Data::Structs(head, items) => {
            let mut body = Vec::new();
            items.iter().for_each(|item| write_data(&mut body, item));
            out.extend([&head.name.raw[..], &head.kind.raw].concat());
            write_int(out, body.len());
            out.extend(head.index.to_le_bytes());
            out.extend([&head.struct_name.raw[..], &head.guid, &body].concat());
        }
        Data::Props(props) => write_props(out, props),
    }
}

fn write_props(out: &mut Vec<u8>, props: &Props) {
    for prop in &props.0 {
        let mut body = Vec::new();
        let kind = prop.kind.value.as_str();
        if matches!(kind, "SetProperty" | "MapProperty") && !matches!(prop.data, Data::Raw(_)) {
            write_int(&mut body, 0);
        }
        match &prop.data {
            Data::List(items) | Data::Structs(_, items) => write_int(&mut body, items.len()),
            Data::Map(items) => write_int(&mut body, items.len()),
            Data::Bytes(items) if matches!(kind, "ArrayProperty" | "SetProperty") => write_int(&mut body, items.len()),
            _ => {}
        }
        if kind != "BoolProperty" {
            write_data(&mut body, &prop.data);
        }
        if let Some(whole) = &prop.whole {
            out.extend([&prop.name.raw[..], &whole.kind].concat());
            write_int(out, body.len());
            out.push(match prop.data { Data::Bool(value) => whole.flags & !flags::TRUE | if value { flags::TRUE } else { 0 }, _ => whole.flags });
            out.extend([&whole.rest[..], &body].concat());
            continue;
        }
        out.extend([&prop.name.raw[..], &prop.kind.raw].concat());
        write_int(out, body.len());
        out.extend(prop.index.to_le_bytes());
        match &prop.extra {
            Extra::Struct(name, guid) => out.extend([&name.raw[..], guid].concat()),
            Extra::One(name) => out.extend(&name.raw),
            Extra::Two(key, item) => out.extend([&key.raw[..], &item.raw].concat()),
            Extra::None => {}
        }
        if let (Data::Bool(value), "BoolProperty") = (&prop.data, kind) {
            out.push(u8::from(*value));
        }
        match &prop.guid {
            Some(guid) => {
                out.push(1);
                out.extend(guid);
            }
            None => out.push(0),
        }
        out.extend(body);
    }
    out.extend(Text::from("None").raw);
}

/// The version of Unreal Engine 5 that made the places double numbers.
const WIDE: i32 = 1004;
/// The ones that added a byte before the properties of the save, then whole types in the tags.
const BYTE: i32 = 1011;
const WHOLE: i32 = 1012;

/// A save: its header, the name of its class, its properties, its last bytes.
pub struct Save { head: Vec<u8>, pub class: Text, byte: Vec<u8>, pub props: Props, tail: Vec<u8> }

impl Save {
    pub fn read(data: &[u8]) -> Result<Self> {
        let mut reader = Reader { data, at: 0, wide: false, whole: false };
        if reader.take(4).map_or(true, |magic| magic != b"GVAS") {
            bail!("This is not an Unreal Engine save.");
        }
        // Versions of the save, of the package (two since Unreal Engine 5), of the engine.
        let newer = reader.int()? >= 3;
        reader.take(4)?;
        let version = if newer { reader.int()? } else { 0 };
        (reader.wide, reader.whole) = (version >= WIDE, version >= WHOLE);
        reader.take(10)?;
        reader.text()?;
        reader.take(4)?;
        let versions = reader.count()?;
        reader.take(versions * 20)?;
        let head = data[..reader.at].to_vec();
        let class = reader.text()?;
        let byte = reader.take(usize::from(version >= BYTE))?;
        let props = reader.props()?;
        Ok(Self { head, class, byte, props, tail: data[reader.at..].to_vec() })
    }

    /// Properties kept inside a list of bytes, and what follows them.
    pub fn inside(data: &[u8]) -> Result<(Props, Vec<u8>)> {
        let mut reader = Reader { data, at: 0, wide: true, whole: false };
        let props = reader.props()?;
        Ok((props, data[reader.at..].to_vec()))
    }

    /// The same for Unreal Engine 5.4: the properties come after one byte.
    pub fn inside_whole(data: &[u8]) -> Result<(Props, Vec<u8>)> {
        let mut reader = Reader { data, at: 1, wide: true, whole: true };
        let props = reader.props()?;
        Ok((props, data[reader.at..].to_vec()))
    }

    pub fn pack(props: &Props, rest: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        write_props(&mut out, props);
        out.extend(rest);
        out
    }

    pub fn write(&self) -> Vec<u8> {
        let mut out = [&self.head[..], &self.class.raw, &self.byte].concat();
        write_props(&mut out, &self.props);
        out.extend(&self.tail);
        out
    }
}

/// Saves made from nothing, for the tests.
#[cfg(test)]
pub mod made {
    use super::*;

    fn prop(name: &str, kind: &str, extra: Extra, data: Data) -> Prop { Prop { name: name.into(), kind: kind.into(), extra, data, index: 0, guid: None, whole: None } }

    pub fn props(all: &[Prop]) -> Props { Props(all.to_vec()) }
    pub fn number(name: &str, kind: &str, raw: Vec<u8>) -> Prop { prop(name, kind, Extra::None, Data::Number(raw)) }
    pub fn flag(name: &str, on: bool) -> Prop { prop(name, "BoolProperty", Extra::None, Data::Bool(on)) }
    pub fn text(name: &str, value: &str) -> Prop { prop(name, "NameProperty", Extra::None, Data::Text(value.into())) }
    pub fn bytes(name: &str, value: Vec<u8>) -> Prop { prop(name, "ArrayProperty", Extra::One("ByteProperty".into()), Data::Bytes(value)) }
    /// A struct the engine writes without tags.
    pub fn value(name: &str, kind: &str, value: Vec<u8>) -> Prop { prop(name, "StructProperty", Extra::Struct(kind.into(), [0; 16]), Data::Bytes(value)) }
    pub fn object(name: &str, kind: &str, value: Props) -> Prop { prop(name, "StructProperty", Extra::Struct(kind.into(), [0; 16]), Data::Props(value)) }
    pub fn list(name: &str, kind: &str, all: Vec<Props>) -> Prop {
        let mut one = Props::default();
        one.put_structs(name, kind, all);
        one.0.remove(0)
    }
    pub fn map(name: &str, all: Vec<(Props, Props)>) -> Prop {
        prop(name, "MapProperty", Extra::Two("StructProperty".into(), "StructProperty".into()), Data::Map(all.into_iter().map(|(key, value)| (Data::Props(key), Data::Props(value))).collect()))
    }

    pub fn any_map(name: &str, all: Vec<(Data, Data)>) -> Prop {
        let kind = if matches!(all.first(), Some((Data::Text(_), _))) { "EnumProperty" } else { "StructProperty" };
        prop(name, "MapProperty", Extra::Two(kind.into(), "StructProperty".into()), Data::Map(all))
    }

    /// A map of names to whole numbers, ticks or structs.
    pub fn pairs(name: &str, all: Vec<(Data, Data)>) -> Prop {
        let value = match all.first() { Some((_, Data::Bool(_))) => "BoolProperty", Some((_, Data::Props(_))) => "StructProperty", _ => "IntProperty" };
        prop(name, "MapProperty", Extra::Two("NameProperty".into(), value.into()), Data::Map(all))
    }

    /// The type of a value as Unreal Engine 5.4 writes it: "Kind", or "Kind(Inner)" for one inside.
    fn kind(name: &str, inner: &[&str]) -> Vec<u8> {
        let (count, rest) = match inner { [] => (0i32, Vec::new()), [one, rest @ ..] => (1, kind(one, rest)) };
        [&Text::from(name).raw[..], &count.to_le_bytes(), &rest].concat()
    }

    /// The same values with the tags of Unreal Engine 5.4.
    pub fn whole(props: &Props) -> Props {
        Props(props.0.iter().cloned().map(|mut prop| {
            let mut inner: Vec<String> = match &prop.extra { Extra::Struct(name, _) | Extra::One(name) => vec![name.value.clone()], _ => Vec::new() };
            prop.data = match prop.data {
                Data::Structs(head, all) => { inner.push(head.struct_name.value.clone()); Data::List(all.into_iter().map(|one| if let Data::Props(one) = one { Data::Props(whole(&one)) } else { one }).collect()) }
                Data::Props(one) => Data::Props(whole(&one)),
                Data::Map(all) => Data::Map(all.into_iter().map(|(key, one)| (key, if let Data::Props(one) = one { Data::Props(whole(&one)) } else { one })).collect()),
                other => other,
            };
            if let Extra::Two(key, value) = &prop.extra {
                let inside: &[&str] = if value.value == "StructProperty" { &["Struct"] } else { &[] };
                let kind = [&Text::from("MapProperty").raw[..], &2i32.to_le_bytes(), &kind(&key.value, &[]), &kind(&value.value, inside)].concat();
                prop.whole = Some(Whole { kind, flags: 0, rest: Vec::new() });
                return prop;
            }
            let names: Vec<&str> = inner.iter().map(String::as_str).collect();
            prop.whole = Some(Whole { kind: kind(&prop.kind.value, &names), flags: 0, rest: Vec::new() });
            prop
        }).collect())
    }

    pub fn names(name: &str, all: &[&str]) -> Prop { prop(name, "ArrayProperty", Extra::One("NameProperty".into()), Data::List(all.iter().map(|one| Data::Text((*one).into())).collect())) }
    pub fn numbers(name: &str, all: &[i32]) -> Prop { prop(name, "ArrayProperty", Extra::One("IntProperty".into()), Data::List(all.iter().map(|one| Data::Number(one.to_le_bytes().to_vec())).collect())) }
    pub fn flags(name: &str, all: &[bool]) -> Prop { prop(name, "ArrayProperty", Extra::One("BoolProperty".into()), Data::List(all.iter().map(|on| Data::Bool(*on)).collect())) }

    /// The file of an Unreal Engine 5.4 save.
    pub fn whole_save(class: &str, props: &Props) -> Vec<u8> {
        let mut out = b"GVAS".to_vec();
        for version in [3, 522, WHOLE] { out.extend(i32::to_le_bytes(version)) }
        out.extend([0; 10]);
        out.extend(Text::from("5.4").raw);
        out.extend([0; 8]);
        out.extend(Text::from(class).raw);
        out.push(0);
        write_props(&mut out, &whole(props));
        out.extend([0; 4]);
        out
    }

    /// The file of an Unreal Engine 5.1 save.
    pub fn save(props: &Props) -> Vec<u8> {
        let mut out = b"GVAS".to_vec();
        for version in [3, 522, 1008] { out.extend(i32::to_le_bytes(version)) }
        out.extend([0; 10]);
        out.extend(Text::from("5.1").raw);
        out.extend([0; 8]);
        out.extend(Text::from("/Script/Test.Save").raw);
        write_props(&mut out, props);
        out.extend([0; 4]);
        out
    }
}

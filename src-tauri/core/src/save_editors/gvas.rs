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
}

#[derive(Clone)]
pub struct Head { name: Text, kind: Text, index: i32, struct_name: Text, guid: [u8; 17] }

#[derive(Clone)]
pub struct Prop { pub name: Text, kind: Text, extra: Extra, pub data: Data, index: i32, guid: Option<[u8; 16]> }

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
        let list = match self.get(name) { Some(Data::Structs(_, list)) => list.as_slice(), _ => &[] };
        list.iter().filter_map(|item| if let Data::Props(props) = item { Some(props) } else { None })
    }

    pub fn structs_mut(&mut self, name: &str) -> impl Iterator<Item = &mut Props> {
        self.list_mut(name).into_iter().flatten().filter_map(|item| if let Data::Props(props) = item { Some(props) } else { None })
    }

    pub fn list_mut(&mut self, name: &str) -> Option<&mut Vec<Data>> {
        match self.get_mut(name) { Some(Data::Structs(_, list)) => Some(list), _ => None }
    }

    pub fn text(&self, name: &str) -> &str {
        match self.get(name) { Some(Data::Text(text)) => &text.value, _ => "" }
    }

    pub fn flag(&self, name: &str) -> bool {
        matches!(self.get(name), Some(Data::Bool(true)))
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
                let filler = if raw.last().is_some_and(|byte| byte & 0x80 != 0) { 0xFF } else { 0 };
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
            None => self.0.push(Prop { name: name.into(), kind: kind.into(), extra, data, index: 0, guid: None }),
        }
    }

    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.0.len();
        self.0.retain(|prop| prop.name.value != name);
        self.0.len() != before
    }

    pub fn insert_int(&mut self, at: usize, name: &str, value: i64) {
        let data = Data::Number((value as i32).to_le_bytes().to_vec());
        self.0.insert(at, Prop { name: name.into(), kind: "IntProperty".into(), extra: Extra::None, data, index: 0, guid: None });
    }
}

impl From<i64> for Data {
    fn from(value: i64) -> Self {
        Self::Number(value.to_le_bytes().to_vec())
    }
}

struct Reader<'a> { data: &'a [u8], at: usize, wide: bool }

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
            let data = if kind.value == "BoolProperty" { Data::Bool(held) } else { self.value(&kind.value, &extra)? };
            if (self.at - start) as i64 != i64::from(size) {
                bail!("{}: unknown content ({}).", name.value, kind.value);
            }
            props.push(Prop { name, kind, extra, data, index, guid });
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
        Data::Number(raw) | Data::Bytes(raw) => out.extend(raw),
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
        if matches!(kind, "SetProperty" | "MapProperty") {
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

/// A save: its header, the name of its class, its properties, its last bytes.
pub struct Save { head: Vec<u8>, pub class: Text, pub props: Props, tail: Vec<u8> }

impl Save {
    pub fn read(data: &[u8]) -> Result<Self> {
        let mut reader = Reader { data, at: 0, wide: false };
        if reader.take(4).map_or(true, |magic| magic != b"GVAS") {
            bail!("This is not an Unreal Engine save.");
        }
        // Versions of the save, of the package (two since Unreal Engine 5), of the engine.
        let newer = reader.int()? >= 3;
        reader.take(4)?;
        reader.wide = newer && reader.int()? >= WIDE;
        reader.take(10)?;
        reader.text()?;
        reader.take(4)?;
        let versions = reader.count()?;
        reader.take(versions * 20)?;
        let head = data[..reader.at].to_vec();
        let (class, props) = (reader.text()?, reader.props()?);
        Ok(Self { head, class, props, tail: data[reader.at..].to_vec() })
    }

    /// Properties kept inside a list of bytes, and what follows them.
    pub fn inside(data: &[u8]) -> Result<(Props, Vec<u8>)> {
        let mut reader = Reader { data, at: 0, wide: true };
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
        let mut out = [&self.head[..], &self.class.raw].concat();
        write_props(&mut out, &self.props);
        out.extend(&self.tail);
        out
    }
}

/// Saves made from nothing, for the tests.
#[cfg(test)]
pub mod made {
    use super::*;

    fn prop(name: &str, kind: &str, extra: Extra, data: Data) -> Prop { Prop { name: name.into(), kind: kind.into(), extra, data, index: 0, guid: None } }

    pub fn props(all: &[Prop]) -> Props { Props(all.to_vec()) }
    pub fn text(name: &str, value: &str) -> Prop { prop(name, "NameProperty", Extra::None, Data::Text(value.into())) }
    pub fn bytes(name: &str, value: Vec<u8>) -> Prop { prop(name, "ArrayProperty", Extra::One("ByteProperty".into()), Data::Bytes(value)) }
    /// A struct the engine writes without tags.
    pub fn value(name: &str, kind: &str, value: Vec<u8>) -> Prop { prop(name, "StructProperty", Extra::Struct(kind.into(), [0; 16]), Data::Bytes(value)) }
    pub fn object(name: &str, kind: &str, value: Props) -> Prop { prop(name, "StructProperty", Extra::Struct(kind.into(), [0; 16]), Data::Props(value)) }
    pub fn list(name: &str, kind: &str, all: Vec<Props>) -> Prop {
        let head = Head { name: name.into(), kind: "StructProperty".into(), index: 0, struct_name: kind.into(), guid: [0; 17] };
        prop(name, "ArrayProperty", Extra::One("StructProperty".into()), Data::Structs(Box::new(head), all.into_iter().map(Data::Props).collect()))
    }
    pub fn map(name: &str, all: Vec<(Props, Props)>) -> Prop {
        prop(name, "MapProperty", Extra::Two("StructProperty".into(), "StructProperty".into()), Data::Map(all.into_iter().map(|(key, value)| (Data::Props(key), Data::Props(value))).collect()))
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

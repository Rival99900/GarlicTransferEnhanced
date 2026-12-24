//! Messages of Protocol Buffers without their schema: every field is kept as it
//! is, in its order, so a save is written back with only what was changed.
use crate::bail;
use crate::error::{Error, Result};

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Number(u64), Eight([u8; 8]), Bytes(Vec<u8>), Four([u8; 4]) }

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Message(pub Vec<(u32, Value)>);

fn short() -> Error {
    Error::new("This save ends too early.")
}

fn number(data: &[u8], at: &mut usize) -> Result<u64> {
    let mut value = 0;
    for shift in (0..70).step_by(7) {
        let byte = *data.get(*at).ok_or_else(short)?;
        *at += 1;
        value |= u64::from(byte & 0x7F).checked_shl(shift).unwrap_or(0);
        if byte < 0x80 {
            return Ok(value);
        }
    }
    bail!("This save holds a number that is too long.")
}

fn put(out: &mut Vec<u8>, mut value: u64) {
    while value > 0x7F {
        out.push(value as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

/// Numbers written one after the other.
pub fn packed(data: &[u8]) -> Result<Vec<u64>> {
    let (mut at, mut found) = (0, Vec::new());
    while at < data.len() {
        found.push(number(data, &mut at)?);
    }
    Ok(found)
}

pub fn pack(numbers: &[u64]) -> Vec<u8> {
    let mut out = Vec::new();
    numbers.iter().for_each(|number| put(&mut out, *number));
    out
}

impl Message {
    pub fn read(data: &[u8]) -> Result<Self> {
        let (mut at, mut fields) = (0, Vec::new());
        while at < data.len() {
            let tag = number(data, &mut at)?;
            let mut take = |size: usize| -> Result<&[u8]> {
                let end = at.checked_add(size).ok_or_else(short)?;
                let bytes = data.get(at..end).ok_or_else(short)?;
                at = end;
                Ok(bytes)
            };
            let value = match tag & 7 {
                1 => Value::Eight(take(8)?.try_into().unwrap()),
                5 => Value::Four(take(4)?.try_into().unwrap()),
                0 => Value::Number(number(data, &mut at)?),
                2 => {
                    let size = number(data, &mut at)? as usize;
                    let end = at.checked_add(size).ok_or_else(short)?;
                    let bytes = data.get(at..end).ok_or_else(short)?.to_vec();
                    at = end;
                    Value::Bytes(bytes)
                }
                _ => bail!("This save is not in a known format."),
            };
            fields.push((u32::try_from(tag >> 3).map_err(|_| short())?, value));
        }
        Ok(Self(fields))
    }

    pub fn write(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for (field, value) in &self.0 {
            let tag = u64::from(*field) << 3;
            match value {
                Value::Number(number) => { put(&mut out, tag); put(&mut out, *number) }
                Value::Eight(bytes) => { put(&mut out, tag | 1); out.extend(bytes) }
                Value::Bytes(bytes) => { put(&mut out, tag | 2); put(&mut out, bytes.len() as u64); out.extend(bytes) }
                Value::Four(bytes) => { put(&mut out, tag | 5); out.extend(bytes) }
            }
        }
        out
    }

    pub fn get(&self, field: u32) -> Option<&Value> {
        self.0.iter().find(|entry| entry.0 == field).map(|entry| &entry.1)
    }

    /// A number that is left out is at zero.
    pub fn number(&self, field: u32) -> u64 {
        match self.get(field) { Some(Value::Number(number)) => *number, _ => 0 }
    }

    pub fn float(&self, field: u32) -> f32 {
        match self.get(field) { Some(Value::Four(bytes)) => f32::from_le_bytes(*bytes), _ => 0.0 }
    }

    pub fn bytes(&self, field: u32) -> &[u8] {
        match self.get(field) { Some(Value::Bytes(bytes)) => bytes, _ => &[] }
    }

    /// The messages of a list.
    pub fn list(&self, field: u32) -> Result<Vec<Message>> {
        self.0.iter().filter(|entry| entry.0 == field).filter_map(|entry| if let Value::Bytes(bytes) = &entry.1 { Some(Message::read(bytes)) } else { None }).collect()
    }

    /// The message at the end of a path.
    pub fn at(&self, path: &[u32]) -> Result<Message> {
        path.iter().try_fold(self.clone(), |message, field| Message::read(message.bytes(*field)))
    }

    /// Puts a value where the fields before it end. Zero is left out, as the game does.
    pub fn set(&mut self, field: u32, value: Value) {
        let place = self.0.iter().position(|entry| entry.0 == field);
        if value == Value::Number(0) || value == Value::Four([0; 4]) || value == Value::Bytes(Vec::new()) {
            if let Some(place) = place { self.0.remove(place); }
        } else if let Some(place) = place {
            self.0[place].1 = value;
        } else {
            let place = self.0.iter().position(|entry| entry.0 > field).unwrap_or(self.0.len());
            self.0.insert(place, (field, value));
        }
    }

    pub fn set_number(&mut self, field: u32, number: u64) {
        self.set(field, Value::Number(number));
    }

    pub fn set_list(&mut self, field: u32, list: &[Message]) {
        let place = self.0.iter().position(|entry| entry.0 == field).or_else(|| self.0.iter().position(|entry| entry.0 > field)).unwrap_or(self.0.len());
        self.0.retain(|entry| entry.0 != field);
        self.0.splice(place..place, list.iter().map(|message| (field, Value::Bytes(message.write()))));
    }

    /// Changes the message at the end of a path.
    pub fn edit<T>(&mut self, path: &[u32], change: impl FnOnce(&mut Message) -> Result<T>) -> Result<T> {
        let Some((first, rest)) = path.split_first() else { return change(self) };
        let mut inner = Message::read(self.bytes(*first))?;
        let done = inner.edit(rest, change)?;
        self.set(*first, Value::Bytes(inner.write()));
        Ok(done)
    }
}

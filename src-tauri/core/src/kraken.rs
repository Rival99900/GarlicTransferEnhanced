//! Writes Kraken blocks, the packing some games use for their saves.
//!
//! Oodle itself is closed, so this is our own encoder: a search of repeated
//! bytes with a little patience, then a Huffman code for each of the four
//! streams. It packs a little less than Oodle and any Kraken decoder reads it.
//! `oozextract` is the other way round.
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// The bytes of a chunk, with its own codes. A block has one or two of them.
pub const CHUNK: usize = 0x2_0000;

const LONGEST_CODE: usize = 11;
/// The last bytes are never part of a match: decoders copy ahead.
const TAIL: usize = 16;
const NEAREST: usize = 8;

// ---- Bits ----

/// Bits written high first, as the code lengths, offsets and lengths want them.
#[derive(Default)]
struct HighBits { bytes: Vec<u8>, held: u64, count: u32 }

impl HighBits {
    fn put(&mut self, value: u32, count: u32) {
        self.held = self.held << count | u64::from(value);
        self.count += count;
        while self.count >= 8 {
            self.count -= 8;
            self.bytes.push((self.held >> self.count) as u8);
        }
    }
    fn end(mut self) -> Vec<u8> {
        if self.count > 0 {
            self.bytes.push((self.held << (8 - self.count)) as u8);
        }
        self.bytes
    }
}

/// Bits written low first, for the symbols of a Huffman code.
#[derive(Default)]
struct LowBits { bytes: Vec<u8>, held: u64, count: u32 }

impl LowBits {
    fn put(&mut self, value: u32, count: u32) {
        self.held |= u64::from(value) << self.count;
        self.count += count;
        while self.count >= 8 {
            self.bytes.push(self.held as u8);
            self.held >>= 8;
            self.count -= 8;
        }
    }
    fn end(mut self) -> Vec<u8> {
        if self.count > 0 {
            self.bytes.push(self.held as u8);
        }
        self.bytes
    }
}

fn width(value: u32) -> u32 {
    32 - value.leading_zeros()
}

// ---- Huffman ----

/// The length of the code of each byte, none longer than 11 bits, and no code left unused.
fn code_lengths(counts: &[u32; 256]) -> [u8; 256] {
    let mut counts = counts.map(u64::from);
    loop {
        let mut heap: BinaryHeap<_> = counts.iter().enumerate().filter(|(_, count)| **count > 0).map(|(symbol, count)| Reverse((*count, symbol))).collect();
        let mut parents = vec![usize::MAX; 512];
        let mut next = 256;
        while heap.len() > 1 {
            let (Some(Reverse(first)), Some(Reverse(second))) = (heap.pop(), heap.pop()) else { break };
            (parents[first.1], parents[second.1]) = (next, next);
            heap.push(Reverse((first.0 + second.0, next)));
            next += 1;
        }
        let mut lengths = [0u8; 256];
        for (symbol, length) in lengths.iter_mut().enumerate().filter(|(symbol, _)| counts[*symbol] > 0) {
            let mut at = symbol;
            while parents[at] != usize::MAX {
                at = parents[at];
                *length += 1;
            }
        }
        if lengths.iter().all(|length| usize::from(*length) <= LONGEST_CODE) {
            return lengths;
        }
        // Too deep: closer counts give a flatter tree.
        for count in counts.iter_mut().filter(|count| **count > 0) { *count = *count / 2 + 1; }
    }
}

/// The code of each byte, its first bit in the lowest place.
fn codes(lengths: &[u8; 256]) -> [u32; 256] {
    let (mut codes, mut slot) = ([0u32; 256], 0u32);
    for length in 1..=LONGEST_CODE as u32 {
        for symbol in (0..256).filter(|symbol| u32::from(lengths[*symbol]) == length) {
            codes[symbol] = (slot >> (LONGEST_CODE as u32 - length)).reverse_bits() >> (32 - length);
            slot += 1 << (LONGEST_CODE as u32 - length);
        }
    }
    codes
}

/// A count of at least 1.
fn put_run(bits: &mut HighBits, run: u32) {
    let size = width(run + 1);
    bits.put(run + 1, 2 * (size - 1));
}

fn put_lengths(lengths: &[u8; 256]) -> Vec<u8> {
    let pack = |low: u32| {
        let mut bits = HighBits::default();
        bits.put(0b01, 2);
        bits.put(low, 2);
        bits.put(u32::from(lengths[0] > 0), 1);
        let (mut at, mut average) = (0, 32i32);
        while at < 256 {
            let zeros = lengths[at..].iter().take_while(|length| **length == 0).count();
            if zeros > 0 {
                put_run(&mut bits, zeros as u32);
                at += zeros;
                if at == 256 { break }
            }
            let used = lengths[at..].iter().take_while(|length| **length > 0).count();
            put_run(&mut bits, used as u32);
            for length in &lengths[at..at + used] {
                let change = i32::from(*length) - ((average + 2) >> 2);
                average = i32::from(*length) + ((3 * average + 2) >> 2);
                let value = (change << 1 ^ change >> 31) as u32;
                if value >> low > 20 >> low { return None }
                bits.put(1, (value >> low) + 1);
                bits.put(value & ((1 << low) - 1), low);
            }
            at += used;
        }
        Some(bits.end())
    };
    (0..4).filter_map(pack).min_by_key(Vec::len).expect("three low bits hold every change")
}

/// One stream: packed when that is shorter, as it is otherwise.
fn put_bytes(out: &mut Vec<u8>, data: &[u8]) {
    let mut counts = [0u32; 256];
    for byte in data { counts[usize::from(*byte)] += 1; }
    if counts.iter().filter(|count| **count > 0).count() > 1 && data.len() > 32 {
        let lengths = code_lengths(&counts);
        let codes = codes(&lengths);
        let mut parts = [LowBits::default(), LowBits::default(), LowBits::default()];
        for (index, byte) in data.iter().enumerate() {
            parts[index % 3].put(codes[usize::from(*byte)], u32::from(lengths[usize::from(*byte)]));
        }
        let [first, last, middle] = parts.map(LowBits::end);
        let mut packed = put_lengths(&lengths);
        packed.extend((first.len() as u16).to_le_bytes());
        packed.extend(first);
        packed.extend(middle);
        packed.extend(last.iter().rev());
        if packed.len() + 5 < data.len() {
            let size = data.len() as u32 - 1;
            out.push(2 << 4 | (size >> 14) as u8);
            out.extend((size << 18 | packed.len() as u32).to_be_bytes());
            out.extend(packed);
            return;
        }
    }
    out.extend(&(data.len() as u32).to_be_bytes()[1..]);
    out.extend(data);
}

// ---- Search ----

struct Step { literals: usize, length: usize, offset: usize }

fn same(data: &[u8], at: usize, offset: usize, end: usize) -> usize {
    data[at..end].iter().zip(&data[at - offset..]).take_while(|(one, two)| one == two).count()
}

/// Finds the last places where the same four bytes were.
struct Finder<'a> { data: &'a [u8], end: usize, heads: Vec<u32>, previous: Vec<u32> }

impl<'a> Finder<'a> {
    const NONE: u32 = u32::MAX;
    const TRIES: usize = 96;

    fn new(data: &'a [u8]) -> Self {
        Self { data, end: data.len() - TAIL, heads: vec![Self::NONE; 1 << 15], previous: vec![Self::NONE; data.len()] }
    }
    fn key(&self, at: usize) -> usize {
        let bytes: [u8; 4] = self.data[at..at + 4].try_into().expect("four bytes");
        (u32::from_le_bytes(bytes).wrapping_mul(0x9e37_79b1) >> 17) as usize
    }
    fn add(&mut self, at: usize) {
        let key = self.key(at);
        self.previous[at] = std::mem::replace(&mut self.heads[key], at as u32);
    }
    /// The best match at a place, and what it saves (in bits, about).
    fn best(&self, at: usize, recent: &[usize; 3]) -> Option<(usize, usize, i32)> {
        let mut best: Option<(usize, usize, i32)> = None;
        let mut offer = |length: usize, offset: usize, cost: i32| {
            let gain = length as i32 * 6 - cost - if length > 16 { 5 } else { 0 };
            if gain > best.map_or(0, |best| best.2) { best = Some((length, offset, gain)); }
        };
        for offset in recent.iter().filter(|offset| **offset <= at) {
            let length = same(self.data, at, *offset, self.end);
            if length >= 2 { offer(length, *offset, 6); }
        }
        let (mut place, mut longest) = (self.heads[self.key(at)], 3);
        for _ in 0..Self::TRIES {
            if place == Self::NONE { break }
            let from = place as usize;
            let offset = at - from;
            if offset >= NEAREST && at + longest < self.end && self.data[from + longest] == self.data[at + longest] {
                let length = same(self.data, at, offset, self.end);
                if length > longest {
                    longest = length;
                    offer(length, offset, 12 + width((offset + 248) as u32 >> 8) as i32);
                }
            }
            place = self.previous[from];
        }
        best
    }
}

/// Cuts the data in literals and matches, from a place. What is before it can be repeated.
fn steps(data: &[u8], start: usize) -> (Vec<Step>, usize) {
    let mut finder = Finder::new(data);
    let (mut steps, mut recent, mut from, mut at) = (Vec::new(), [NEAREST; 3], start, start);
    for place in 0..start { finder.add(place); }
    while at + 4 < finder.end {
        let Some(mut found) = finder.best(at, &recent) else {
            finder.add(at);
            at += 1;
            continue;
        };
        // A better one may start one or two bytes later.
        finder.add(at);
        for _ in 0..2 {
            if found.0 > 64 || at + 5 >= finder.end { break }
            match finder.best(at + 1, &recent) {
                Some(next) if next.2 > found.2 + 6 => {
                    at += 1;
                    finder.add(at);
                    found = next;
                }
                _ => break,
            }
        }
        let (length, offset, _) = found;
        steps.push(Step { literals: at - from, length, offset });
        let index = recent.iter().position(|known| *known == offset).unwrap_or(2);
        recent.copy_within(0..index, 1);
        recent[0] = offset;
        for place in at + 1..(at + length).min(data.len() - 4) { finder.add(place); }
        at += length;
        from = at;
    }
    (steps, from)
}

// ---- Block ----

fn put_length(short: &mut Vec<u8>, long: &mut Vec<u32>, length: usize) {
    let value = length - 3;
    if value >= 255 {
        short.push(255);
        long.push(value as u32 - 255);
    } else {
        short.push(value as u8);
    }
}

fn put_long(bits: &mut HighBits, value: u32) {
    let size = width(value + 64);
    bits.put(value + 64, 2 * size - 7);
}

/// A chunk with its header: the data after `start`, which follows what is before it.
fn chunk(data: &[u8], start: usize) -> Vec<u8> {
    let whole = &data[start..];
    // The first 8 bytes of a block stand alone.
    let alone = if start == 0 { NEAREST } else { 0 };
    let packed = if whole.len() < 128 { Vec::new() } else { matched(data, start + alone, &whole[..alone]) };
    let (mode, body) = if packed.is_empty() || packed[1..].len() >= whole.len() { (0, whole) } else { (u32::from(packed[0]), &packed[1..]) };
    let mut out = (0x80_0000 | mode << 19 | body.len() as u32).to_be_bytes()[1..].to_vec();
    out.extend(body);
    out
}

/// The mode of a chunk, then its body.
fn matched(data: &[u8], start: usize, alone: &[u8]) -> Vec<u8> {
    let (steps, rest) = steps(data, start);
    let (mut raw, mut turned) = (Vec::new(), Vec::new());
    let (mut commands, mut near, mut short, mut long) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut forward, mut backward) = (HighBits::default(), HighBits::default());
    let mut recent = [NEAREST; 3];
    let mut at = start;
    let mut literals = |from: usize, to: usize, offset: usize| {
        raw.extend(&data[from..to]);
        turned.extend((from..to).map(|place| data[place].wrapping_sub(data[place - offset])));
    };
    let mut offsets = Vec::new();
    for step in &steps {
        literals(at, at + step.literals, recent[0]);
        at += step.literals + step.length;
        let index = recent.iter().position(|known| *known == step.offset);
        if index.is_none() { offsets.push(step.offset as u32 + 248); }
        let known = index.unwrap_or(2);
        recent.copy_within(0..known, 1);
        recent[0] = step.offset;
        if step.literals >= 3 { put_length(&mut short, &mut long, step.literals); }
        if step.length > 16 { put_length(&mut short, &mut long, step.length - 14); }
        commands.push((step.literals.min(3) | (step.length - 2).min(15) << 2 | index.unwrap_or(3) << 6) as u8);
    }
    literals(rest, data.len(), recent[0]);
    // The numbers go in turn to a stream read forward and to one read backward.
    let count = long.len() as u32 + 1;
    backward.put(count, 2 * width(count) - 1);
    for (index, value) in offsets.iter().enumerate() {
        let size = width(value >> 4) - 1;
        near.push(((size - 4) << 4 | value & 15) as u8);
        let bits = if index % 2 == 0 { &mut forward } else { &mut backward };
        bits.put(value >> 4 & ((1 << size) - 1), size);
    }
    for (index, value) in long.iter().enumerate() {
        put_long(if index % 2 == 0 { &mut forward } else { &mut backward }, *value);
    }
    let pack = |bytes: &[u8]| {
        let mut out = Vec::new();
        put_bytes(&mut out, bytes);
        out
    };
    let (raw, turned) = (pack(&raw), pack(&turned));
    let (mode, text) = if turned.len() < raw.len() { (0, turned) } else { (1, raw) };
    let mut body = vec![mode];
    body.extend(alone);
    body.extend(text);
    for stream in [&commands, &near, &short] { put_bytes(&mut body, stream); }
    body.extend(forward.end());
    body.extend(backward.end().iter().rev());
    body
}

/// A whole file: its blocks follow each other. They are made at the same time, a big save would take seconds.
pub fn blocks(data: &[u8]) -> Vec<Vec<u8>> {
    let parts: Vec<&[u8]> = data.chunks(2 * CHUNK).collect();
    let workers = std::thread::available_parallelism().map_or(1, usize::from).min(parts.len()).max(1);
    let mut packed: Vec<Vec<u8>> = Vec::with_capacity(parts.len());
    std::thread::scope(|scope| {
        let running: Vec<_> = parts.chunks(parts.len().div_ceil(workers).max(1)).map(|some| scope.spawn(move || some.iter().map(|part| pack(part)).collect::<Vec<_>>())).collect();
        for one in running { packed.extend(one.join().expect("packing does not fail")) }
    });
    packed
}

/// Packs up to 256 KB: a block of Kraken.
pub fn pack(data: &[u8]) -> Vec<u8> {
    debug_assert!(data.len() <= 2 * CHUNK);
    if data.len() >= 128 {
        let mut body = chunk(&data[..data.len().min(CHUNK)], 0);
        if data.len() > CHUNK { body.extend(chunk(data, CHUNK)); }
        if body.len() + 3 < data.len() {
            let mut out = vec![0x8c, 0x06];
            out.extend(&(body.len() as u32 - 1).to_be_bytes()[1..]);
            out.extend(body);
            return out;
        }
    }
    let mut out = vec![0xcc, 0x06];
    out.extend(data);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(data: &[u8]) -> usize {
        let packed = pack(data);
        let mut read = vec![0; data.len()];
        assert_eq!(oozextract::Extractor::new().read_from_slice(&packed, &mut read).unwrap(), data.len());
        assert!(read == data, "{} bytes are not the same", data.len());
        packed.len()
    }

    /// Always the same numbers, that look like chance.
    fn chance(mut seed: u32) -> impl FnMut() -> u32 {
        move || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed }
    }

    #[test]
    fn what_is_packed_is_read_back() {
        let mut next = chance(7);
        let words: Vec<Vec<u8>> = (0..200).map(|_| (0..next() % 14 + 2).map(|_| b'a' + (next() % 26) as u8).collect()).collect();
        for size in [1, 8, 127, 128, 129, 1000, 4096, 40_000, CHUNK - 1, CHUNK, CHUNK + 1, CHUNK + 60, CHUNK + 5000, 2 * CHUNK - 1, 2 * CHUNK] {
            let text: Vec<u8> = std::iter::repeat_with(|| words[(next() % 200) as usize].clone()).flatten().take(size).collect();
            assert!(size < 4096 || check(&text) < size * 2 / 3);
            check(&text);
            check(&(0..size).map(|_| next() as u8).collect::<Vec<_>>());
            check(&vec![0; size]);
            check(&(0..size).map(|at| (at / 300 * 7) as u8 ^ (at % 9) as u8).collect::<Vec<_>>());
            // Long runs between short changes, and bytes that are all rare but one.
            check(&(0..size).map(|at| if at % 5000 < 3 { next() as u8 } else { 0 }).collect::<Vec<_>>());
            check(&(0..size).map(|_| next().leading_zeros() as u8).collect::<Vec<_>>());
        }
        assert!(check(&[0; CHUNK]) < 64);
        // A chunk repeats what is in the one before it, and one that is all chance is kept as it is.
        let mut twice: Vec<u8> = (0..CHUNK).map(|_| next() as u8).collect();
        twice.extend(vec![0; CHUNK]);
        assert!(check(&twice) < CHUNK + 64);
        twice.copy_within(..CHUNK, CHUNK);
        assert!(check(&twice) < CHUNK + 64);
    }
}

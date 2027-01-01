//! What hides the saves: SQLCipher 4 (each page of the database on its own),
//! with a password the game makes from the SteamID of its player.
use crate::error::{Error, Result};
use aes::cipher::{generic_array::GenericArray, BlockDecrypt, BlockEncrypt, KeyInit};
use aes::Aes256;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use sha2::{Digest, Sha512};

const PAGE: usize = 4096;
const SALT: usize = 16;
const BLOCK: usize = 16;
/// At the end of a page: sixteen random bytes, then the sum of the page.
const TAIL: usize = 80;
const SQLITE: &[u8; SALT] = b"SQLite format 3\0";
/// How many times the password is stretched: by a PS5, then by a PC. The tests do not need to be slow.
#[cfg(not(test))]
const ROUNDS: [u32; 2] = [4_000, PC];
#[cfg(not(test))]
pub const PC: u32 = 256_000;
#[cfg(test)]
const ROUNDS: [u32; 2] = [4, PC];
#[cfg(test)]
pub const PC: u32 = 10;

fn damaged() -> Error { Error::new("This save is damaged: one of its pages does not have the right sum.") }

/// HMAC-SHA512, ready to be used many times.
#[derive(Clone)]
struct Sum { inner: Sha512, outer: Sha512 }

impl Sum {
    fn new(key: &[u8]) -> Self {
        let mut block = [0u8; 128];
        if key.len() > block.len() { block[..64].copy_from_slice(&Sha512::digest(key)) } else { block[..key.len()].copy_from_slice(key) }
        let with = |mask: u8| Sha512::new().chain_update(block.map(|byte| byte ^ mask));
        Self { inner: with(0x36), outer: with(0x5C) }
    }

    fn of(&self, parts: &[&[u8]]) -> [u8; 64] {
        let mut inner = self.inner.clone();
        for part in parts { inner.update(part) }
        self.outer.clone().chain_update(inner.finalize()).finalize().into()
    }
}

/// PBKDF2, for the thirty-two bytes of a key.
fn stretched(password: &[u8], salt: &[u8], rounds: u32) -> [u8; 32] {
    let sum = Sum::new(password);
    let mut last = sum.of(&[salt, &1u32.to_be_bytes()]);
    let mut all = last;
    for _ in 1..rounds {
        last = sum.of(&[&last]);
        for (byte, other) in all.iter_mut().zip(last) { *byte ^= other }
    }
    all[..32].try_into().expect("half of sixty-four bytes")
}

/// The keys of a save.
pub struct Lock { salt: [u8; SALT], pages: Aes256, sums: Sum }

impl Lock {
    pub fn new(password: &str, salt: [u8; SALT], rounds: u32) -> Self {
        let key = stretched(password.as_bytes(), &salt, rounds);
        let sums = Sum::new(&stretched(&key, &salt.map(|byte| byte ^ 0x3A), 2));
        Self { salt, pages: Aes256::new(&key.into()), sums }
    }

    /// The lock that opens a save, if it is one of these passwords. A save is closed as it was opened.
    pub fn find(data: &[u8], passwords: &[String]) -> Option<Self> {
        let salt: [u8; SALT] = data.get(..SALT)?.try_into().ok()?;
        ROUNDS.iter().flat_map(|rounds| passwords.iter().map(move |password| Self::new(password, salt, *rounds))).find(|lock| data.get(..PAGE).is_some_and(|page| lock.right(page, 0)))
    }

    fn sum(&self, page: &[u8], index: usize) -> [u8; 64] {
        let start = if index == 0 { SALT } else { 0 };
        self.sums.of(&[&page[start..PAGE - 64], &(index as u32 + 1).to_le_bytes()])
    }

    fn right(&self, page: &[u8], index: usize) -> bool { self.sum(page, index) == page[PAGE - 64..] }

    /// The database of a save.
    pub fn open(&self, data: &[u8]) -> Result<Vec<u8>> {
        if data.is_empty() || !data.len().is_multiple_of(PAGE) { return Err(damaged()) }
        let mut out = Vec::with_capacity(data.len());
        for (index, page) in data.as_chunks::<PAGE>().0.iter().enumerate() {
            if !self.right(page, index) { return Err(damaged()) }
            let start = if index == 0 { SALT } else { 0 };
            if index == 0 { out.extend(SQLITE) }
            let mut before = &page[PAGE - TAIL..PAGE - TAIL + BLOCK];
            for block in page[start..PAGE - TAIL].as_chunks::<BLOCK>().0 {
                let mut plain = *GenericArray::from_slice(block);
                self.pages.decrypt_block(&mut plain);
                out.extend(plain.iter().zip(before).map(|(one, other)| one ^ other));
                before = block;
            }
            out.extend([0; TAIL]);
        }
        Ok(out)
    }

    pub fn close(&self, base: &[u8]) -> Result<Vec<u8>> {
        if !base.len().is_multiple_of(PAGE) || base.get(20) != Some(&(TAIL as u8)) { return Err(damaged()) }
        let mut out = Vec::with_capacity(base.len());
        for (index, page) in base.as_chunks::<PAGE>().0.iter().enumerate() {
            let first = out.len();
            let start = if index == 0 { SALT } else { 0 };
            if index == 0 { out.extend(self.salt) }
            let mut mix = [0u8; BLOCK];
            getrandom::fill(&mut mix).map_err(|_| Error::new("This device gives no random numbers."))?;
            let mut before = mix;
            for block in page[start..PAGE - TAIL].as_chunks::<BLOCK>().0 {
                let mut hidden: [u8; BLOCK] = std::array::from_fn(|at| block[at] ^ before[at]);
                self.pages.encrypt_block((&mut hidden).into());
                out.extend(hidden);
                before = hidden;
            }
            out.extend(mix);
            out.extend([0; 64]);
            let sum = self.sum(&out[first..], index);
            let end = out.len();
            out[end - 64..].copy_from_slice(&sum);
        }
        Ok(out)
    }
}

// ---- The password ----

const WIDE: usize = 32;
const TURNS: usize = 15;

fn times(mut one: u8, mut other: u8) -> u8 {
    let mut out = 0;
    while other != 0 {
        if other & 1 == 1 { out ^= one }
        one = one << 1 ^ if one & 0x80 != 0 { 0x1B } else { 0 };
        other >>= 1;
    }
    out
}

fn swaps() -> [u8; 256] {
    std::array::from_fn(|value| {
        let value = value as u8;
        let inverse = (0..=255u8).find(|other| times(value, *other) == 1).unwrap_or(0);
        (0..5).fold(0x63, |out, turn| out ^ inverse.rotate_left(turn))
    })
}

/// The password of a player: the SteamID behind Rijndael, with blocks of thirty-two bytes.
pub fn password(id: &str) -> String {
    let swap = swaps();
    let mut key = [0u8; WIDE];
    key[..10].copy_from_slice(b"levelup321");
    let mut words: Vec<[u8; 4]> = key.as_chunks::<4>().0.iter().map(|four| [four[0], four[1], four[2], four[3]]).collect();
    let mut round = 1;
    while words.len() < TURNS * 8 {
        let mut word = words[words.len() - 1];
        if words.len().is_multiple_of(8) {
            word = [word[1], word[2], word[3], word[0]].map(|byte| swap[usize::from(byte)]);
            word[0] ^= round;
            round = times(round, 2);
        } else if words.len() % 8 == 4 { word = word.map(|byte| swap[usize::from(byte)]) }
        let old = words[words.len() - 8];
        words.push(std::array::from_fn(|at| word[at] ^ old[at]));
    }
    let left = (WIDE - id.len().min(WIDE - 1)) as u8;
    let mut state: [u8; WIDE] = std::array::from_fn(|at| id.as_bytes().get(at).copied().unwrap_or(left) ^ key[at]);
    for turn in 0..TURNS {
        if turn > 0 {
            state = state.map(|byte| swap[usize::from(byte)]);
            let from = state;
            for (row, shift) in [0usize, 1, 3, 4].into_iter().enumerate() { for column in 0..8 { state[row + 4 * column] = from[row + 4 * ((column + shift) % 8)]; } }
            if turn < TURNS - 1 {
                for four in state.as_chunks_mut::<4>().0 {
                    let old = [four[0], four[1], four[2], four[3]];
                    for at in 0..4 { four[at] = times(old[at], 2) ^ times(old[(at + 1) % 4], 3) ^ old[(at + 2) % 4] ^ old[(at + 3) % 4]; }
                }
            }
        }
        for (at, byte) in state.iter_mut().enumerate() { *byte ^= words[turn * 8 + at / 4][at % 4] }
    }
    BASE64.encode(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_closes_and_opens_again() {
        assert_eq!(stretched(b"password", b"salt", 1)[..8], [0x86, 0x7F, 0x70, 0xCF, 0x1A, 0xDE, 0x02, 0xCF]);
        assert_eq!(password("76561190000000000"), "qrzofsAhh5727rk2d+iFq3bcSmU3qjQNRVSDd8HNHu4=");
        let base: Vec<u8> = SQLITE.iter().copied().chain((16..2 * PAGE).map(|at| if at == 20 { TAIL as u8 } else if at % PAGE >= PAGE - TAIL { 0 } else { at as u8 })).collect();
        let lock = Lock::new("1234", [7; SALT], PC);
        let mut hidden = lock.close(&base).unwrap();
        // A PS5 stretches the password less.
        let console = Lock::new("1234", [7; SALT], ROUNDS[0]).close(&base).unwrap();
        assert!(Lock::find(&console, &["1234".into()]).is_some_and(|lock| lock.open(&lock.close(&base).unwrap()).is_ok() && lock.open(&console).unwrap() == base));
        assert!(Lock::find(&hidden, &["no".into(), "1234".into()]).is_some_and(|lock| lock.open(&hidden).unwrap() == base));
        assert!(Lock::find(&hidden, &["no".into()]).is_none());
        hidden[PAGE + 9] ^= 1;
        assert!(lock.open(&hidden).is_err());
    }
}

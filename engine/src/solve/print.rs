use std::hash::{BuildHasherDefault, Hasher};

// What something is, in few enough bits to look it up by and enough that no two things ever share one.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Print(u64, u64);
impl Print {
    pub fn of(parts: impl IntoIterator<Item = u64>) -> Print {
        parts.into_iter().fold(Print(0x243f_6a88_85a3_08d3, 0x1319_8a2e_0370_7344), Print::with)
    }
    pub fn with(self, part: u64) -> Print {
        Print(folded(self.0 ^ part, 0x9e37_79b9_7f4a_7c15), folded(self.1 ^ part, 0xd6e8_feb8_6659_fd93))
    }
    pub fn and(self, other: Print) -> Print {
        self.with(other.0).with(other.1)
    }
}
fn folded(a: u64, b: u64) -> u64 {
    let whole = u128::from(a.wrapping_add(b)) * u128::from(b);
    (whole as u64) ^ (whole >> 64) as u64
}

// A print is a hash already.
#[derive(Default)]
pub struct Printed(u64);
impl Hasher for Printed {
    fn write(&mut self, _: &[u8]) {
        unreachable!("only prints are looked up by one")
    }
    fn write_u64(&mut self, part: u64) {
        self.0 ^= part;
    }
    fn finish(&self) -> u64 {
        self.0
    }
}
pub type ByPrint = BuildHasherDefault<Printed>;

// For builds and what they wear, which nobody from outside picks.
#[derive(Default)]
pub struct Mixed(u64);
impl Mixed {
    fn mix(&mut self, part: u64) {
        self.0 = self.0.wrapping_add(part).wrapping_mul(0xf135_7aea_2e62_a9c5);
    }
}
impl Hasher for Mixed {
    fn write(&mut self, parts: &[u8]) {
        for part in parts.chunks(8) {
            let mut whole = [0; 8];
            whole[..part.len()].copy_from_slice(part);
            self.mix(u64::from_le_bytes(whole));
        }
    }
    fn write_u8(&mut self, part: u8) {
        self.mix(u64::from(part));
    }
    fn write_u64(&mut self, part: u64) {
        self.mix(part);
    }
    fn write_usize(&mut self, part: usize) {
        self.mix(part as u64);
    }
    fn finish(&self) -> u64 {
        self.0.rotate_left(26)
    }
}
pub type ByParts = BuildHasherDefault<Mixed>;

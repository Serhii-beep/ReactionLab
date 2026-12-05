#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ElementKey(pub u64);

impl ElementKey {
    const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0100_0000_01b3;

    pub fn named(name: &str) -> Self {
        Self(Self::hashed(Self::FNV_OFFSET_BASIS, name.as_bytes()))
    }

    pub fn child(self, name: &str) -> Self {
        Self(Self::hashed(self.0 ^ Self::FNV_PRIME.rotate_left(7), name.as_bytes()))
    }

    pub fn indexed(self, index: usize) -> Self {
        Self(Self::hashed(self.0 ^ Self::FNV_PRIME.rotate_left(13), &index.to_le_bytes()))
    }

    fn hashed(seed: u64, bytes: &[u8]) -> u64 {
        bytes.iter().fold(seed, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(Self::FNV_PRIME))
    }
}

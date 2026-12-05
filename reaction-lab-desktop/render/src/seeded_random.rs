pub(crate) struct SeededRandom {
    state: u32,
}

impl SeededRandom {
    const FNV_OFFSET_BASIS: u32 = 2_166_136_261;
    const FNV_PRIME: u32 = 16_777_619;
    const MULBERRY_INCREMENT: u32 = 0x6d2b_79f5;
    const UINT32_RANGE: f64 = 4_294_967_296.0;

    pub(crate) fn new(seed: &str) -> Self {
        let state = seed
            .encode_utf16()
            .fold(Self::FNV_OFFSET_BASIS, |hash, unit| (hash ^ u32::from(unit)).wrapping_mul(Self::FNV_PRIME));

        Self { state }
    }

    pub(crate) fn next_uniform(&mut self) -> f64 {
        self.state = self.state.wrapping_add(Self::MULBERRY_INCREMENT);

        let state = self.state;
        let mut mixed = (state ^ (state >> 15)).wrapping_mul(1 | state);

        mixed = mixed.wrapping_add((mixed ^ (mixed >> 7)).wrapping_mul(61 | mixed)) ^ mixed;

        f64::from(mixed ^ (mixed >> 14)) / Self::UINT32_RANGE
    }
}

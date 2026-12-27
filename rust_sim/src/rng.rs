/// Fast, deterministic, zero-allocation Xoshiro256++ PRNG seeded via SplitMix64.
#[derive(Clone, Debug)]
pub struct FastRng {
    s: [u64; 4],
}

impl FastRng {
    #[inline]
    pub fn seed_from_u64(mut x: u64) -> Self {
        let mut next_sm = || -> u64 {
            x = x.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            z ^ (z >> 31)
        };
        Self {
            s: [next_sm(), next_sm(), next_sm(), next_sm()],
        }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let result = (self.s[0].wrapping_add(self.s[3]))
            .rotate_left(23)
            .wrapping_add(self.s[0]);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    /// Uniform f64 in [0.0, 1.0)
    #[inline]
    pub fn random(&mut self) -> f64 {
        const SCALE: f64 = 1.0 / ((1u64 << 53) as f64);
        ((self.next_u64() >> 11) as f64) * SCALE
    }

    /// Uniform usize in [0, bound)
    #[inline]
    pub fn gen_range(&mut self, bound: usize) -> usize {
        debug_assert!(bound > 0);
        if bound <= 1 {
            return 0;
        }
        // Lemire's fast range reduction
        let x = self.next_u64() as u128;
        ((x * (bound as u128)) >> 64) as usize
    }

    #[inline]
    pub fn choose<T: Copy>(&mut self, slice: &[T]) -> T {
        debug_assert!(!slice.is_empty());
        slice[self.gen_range(slice.len())]
    }

    /// Sample k distinct elements from `src` into `dst` (Fisher-Yates partial shuffle on stack copy).
    /// Returns number of sampled elements (`min(k, src.len())`).
    #[inline]
    pub fn sample_copy<T: Copy>(&mut self, src: &[T], k: usize, dst: &mut [T]) -> usize {
        let n = src.len();
        let take = k.min(n).min(dst.len());
        if take == 0 {
            return 0;
        }
        // For tiny pools (n <= 6 in 3v3 battles), copy to stack buffer and partial shuffle
        let mut buf_len = n;
        let mut idx_buf = [0usize; 6];
        debug_assert!(n <= 6);
        for i in 0..n {
            idx_buf[i] = i;
        }
        for i in 0..take {
            let j = i + self.gen_range(buf_len - i);
            idx_buf.swap(i, j);
            dst[i] = src[idx_buf[i]];
        }
        let _ = &mut buf_len;
        take
    }
}

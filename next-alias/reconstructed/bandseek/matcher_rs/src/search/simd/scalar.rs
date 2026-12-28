use super::{Block, ControlFlow, MULTIPLIER, Table};

// The scalar implementation serves as an oracle at every table width.
// Without vector instructions detect() declines the optional index.
#[derive(Clone, Copy)]
pub(super) struct Scalar<const ROWS: usize, const MUL: u8 = MULTIPLIER>(u8);

impl<const ROWS: usize, const MUL: u8> Block for Scalar<ROWS, MUL> {
    const LANES: usize = 1;

    fn band(self, low: u8, width: u8) -> u64 {
        u64::from(self.0.wrapping_sub(low) <= width)
    }

    fn load(bytes: &[u8]) -> Self {
        Self(bytes[0])
    }
    fn and(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
    fn nibbles(self, [lo, hi]: &[[u8; 16]; 2]) -> Self {
        Self(lo[(self.0 & 15) as usize] & hi[(self.0 >> 4) as usize])
    }
    fn pair(self, other: Self, table: &Table) -> Self {
        let row = self.0.wrapping_add(other.0.wrapping_mul(MUL));
        Self(table[usize::from(row) & (ROWS - 1)])
    }
    fn member(self, other: Self, table: &Table) -> Self {
        let row = table[usize::from(self.0) & (ROWS - 1)];
        Self(if self.0 >> 6 == 2 && row & (1 << (other.0 & 7)) != 0 {
            255
        } else {
            0
        })
    }
    fn visit<B>(
        self,
        start: usize,
        visit: &mut impl FnMut(usize, u8) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if self.0 != 0 {
            visit(start, self.0)?;
        }
        ControlFlow::Continue(())
    }
}

use crate::IntWidth;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Signedness {
    Signed,
    Unsigned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    Positive,
    Negative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct IntType {
    pub signedness: Signedness,
    pub width: IntWidth,
}

impl IntType {
    pub fn fits_literal(self, magnitude: u128, sign: Sign) -> bool {
        let bits = match self.width {
            IntWidth::W8 => 8,
            IntWidth::W16 => 16,
            IntWidth::W32 => 32,
            IntWidth::W64 => 64,
            IntWidth::W128 => 128,
            IntWidth::Pointer => usize::BITS,
        };

        match self.signedness {
            Signedness::Signed => {
                let limit = 1u128 << (bits - 1);
                magnitude < limit || (sign == Sign::Negative && magnitude == limit)
            }

            Signedness::Unsigned => {
                sign == Sign::Positive && magnitude <= (u128::MAX >> (128 - bits))
            }
        }
    }
}

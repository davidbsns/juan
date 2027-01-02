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
        let bits = self.width.bits();

        match self.signedness {
            Signedness::Signed => {
                let limit = 1u128 << (bits - 1);
                magnitude < limit || (sign == Sign::Negative && magnitude == limit)
            }

            Signedness::Unsigned => {
                sign == Sign::Positive && magnitude <= (u128::MAX >> (u128::BITS - bits))
            }
        }
    }

    pub fn literal_bits(self, magnitude: u128, sign: Sign) -> u128 {
        debug_assert!(self.fits_literal(magnitude, sign));

        match sign {
            Sign::Positive => magnitude,
            Sign::Negative => {
                let mask = u128::MAX >> (u128::BITS - self.width.bits());
                magnitude.wrapping_neg() & mask
            }
        }
    }
}

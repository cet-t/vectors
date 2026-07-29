use crate::impl_vector_value;

#[cfg(not(feature = "serde"))]
pub trait VectorValue: Sized + Copy + Default + PartialEq + PartialOrd {
    const ZERO: Self;
    const ONE: Self;
    const NEG_ONE: Self;
    const TWO: Self;
    const INFINITY: Self;
    const NEG_INFINITY: Self;
    const EPSILON: Self;

    fn add(self, v: Self) -> Self;
    fn sub(self, v: Self) -> Self;
    fn mul(self, v: Self) -> Self;
    fn div(self, v: Self) -> Self;
    fn neg(self) -> Self;
    fn sqrt(self) -> Self;
    fn min(self, v: Self) -> Self;
    fn max(self, v: Self) -> Self;
    fn clamp(self, lo: Self, hi: Self) -> Self;
    fn from_f64(v: f64) -> Self;
    fn to_f64(self) -> f64;
}

#[cfg(feature = "serde")]
pub trait VectorValue:
    Sized
    + Copy
    + Default
    + PartialEq
    + PartialOrd
    + serde::Serialize
    + for<'de> serde::Deserialize<'de>
{
    const ZERO: Self;
    const ONE: Self;
    const NEG_ONE: Self;
    const TWO: Self;
    const INFINITY: Self;
    const NEG_INFINITY: Self;
    const EPSILON: Self;

    fn add(self, v: Self) -> Self;
    fn sub(self, v: Self) -> Self;
    fn mul(self, v: Self) -> Self;
    fn div(self, v: Self) -> Self;
    fn neg(self) -> Self;
    fn sqrt(self) -> Self;
    fn min(self, v: Self) -> Self;
    fn max(self, v: Self) -> Self;
    fn clamp(self, lo: Self, hi: Self) -> Self;
    fn from_f64(v: f64) -> Self;
    fn to_f64(self) -> f64;
}

impl_vector_value!(f32, f64);

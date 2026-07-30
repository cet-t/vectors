use crate::{impl_vector_value, impl_vector_value_members};

#[cfg(not(feature = "serde"))]
pub trait VectorValue: Sized + Copy + Default + PartialEq + PartialOrd {
    impl_vector_value_members!();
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
    impl_vector_value_members!();
}

impl_vector_value!(f32, f64);

use crate::{VectorValue, impl_scalar_vector_mul, impl_vector_type, impl_vector4_methods};

impl_vector_type!(Vector4, 4, (x, 0), (y, 1), (z, 2), (w, 3));
impl_vector4_methods!();
impl_scalar_vector_mul!(Vector4, f32, f64);

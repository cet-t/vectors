use crate::{VectorValue, impl_scalar_vector_mul, impl_vector_type, impl_vector3_methods};

impl_vector_type!(Vector3, 3, (x, 0), (y, 1), (z, 2));
impl_vector3_methods!();
impl_scalar_vector_mul!(Vector3, f32, f64);

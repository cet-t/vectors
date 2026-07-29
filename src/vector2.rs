use crate::{VectorValue, impl_scalar_vector_mul, impl_vector_type, impl_vector2_methods};

impl_vector_type!(Vector2, 2, (x, 0), (y, 1));
impl_vector2_methods!();
impl_scalar_vector_mul!(Vector2, f32, f64);

#![allow(unused)]

macro_rules! impl_vector_value {
    ($($t:ty),+ $(,)?) => {
        $(impl $crate::VectorValue for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const NEG_ONE: Self = -1.0;
            const TWO: Self = 2.0;
            const INFINITY: Self = Self::INFINITY;
            const NEG_INFINITY: Self = Self::NEG_INFINITY;
            const EPSILON: Self = Self::EPSILON;

            fn add(self, v: Self) -> Self {
                self + v
            }

            fn sub(self, v: Self) -> Self {
                self - v
            }

            fn mul(self, v: Self) -> Self {
                self * v
            }

            fn div(self, v: Self) -> Self {
                self / v
            }

            fn neg(self) -> Self {
                -self
            }

            fn sqrt(self) -> Self {
                self.sqrt()
            }

            fn min(self, v: Self) -> Self {
                self.min(v)
            }

            fn max(self, v: Self) -> Self {
                self.max(v)
            }

            fn clamp(self, lo: Self, hi: Self) -> Self {
                self.clamp(lo, hi)
            }

            fn from_f64(v: f64) -> Self {
                v as Self
            }

            fn to_f64(self) -> f64 {
                self as f64
            }
        })+
    };
}
pub(crate) use impl_vector_value;

macro_rules! impl_vector_value_members {
    () => {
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
    };
}
pub(crate) use impl_vector_value_members;

macro_rules! replace_expr {
    ($_t:tt $sub:ty) => {
        $sub
    };
}
pub(crate) use replace_expr;

macro_rules! impl_vector_type {
    ($name:ident, $len:expr, $(($field:ident, $index:tt)),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, Default, PartialEq)]
        pub struct $name<T>
            where T: $crate::VectorValue
        {
            $(pub $field: T),+
        }

        impl<T: $crate::VectorValue> $name<T> {
            pub const fn new($($field: T),+) -> Self {
                Self { $($field),+ }
            }

            $(pub const fn $field(self) -> T {
                self.$field
            })+

            ::pastey::paste! {
                $(pub const fn [<with_ $field>](self, $field: T) -> Self {
                    Self { $field, ..self }
                })+
            }

            pub const fn as_slice(self) -> [T; $len] {
                [$(self.$field),+]
            }

            pub const fn from_slice(src: [T; $len]) -> Self {
                Self { $($field: src[$index]),+ }
            }

            pub const fn as_tuple(self) -> ($($crate::replace_expr!($field T)),+) {
                ($(self.$field),+)
            }

            pub const fn from_tuple(src: ($($crate::replace_expr!($field T)),+)) -> Self {
                Self { $($field: src.$index),+ }
            }

            pub fn map<F>(self, f: F) -> Self
            where F: FnOnce($($crate::replace_expr!($field T)),+) -> [T; $len]
            {
                Self::from_slice(f($(self.$field),+))
            }

            pub const fn zero() -> Self {
                Self { $($field: T::ZERO),+ }
            }

            pub const fn one() -> Self {
                Self { $($field: T::ONE),+ }
            }

            pub const fn positive_infinity() -> Self {
                Self { $($field: T::INFINITY),+ }
            }

            pub const fn negative_infinity() -> Self {
                Self { $($field: T::NEG_INFINITY),+ }
            }

            pub fn dot(self, other: Self) -> T {
                let mut value = T::ZERO;
                $(value = value.add(self.$field.mul(other.$field));)+
                value
            }

            pub fn distance(self, other: Self) -> T {
                (self - other).magnitude()
            }

            pub fn min(self, other: Self) -> Self {
                Self { $($field: self.$field.min(other.$field)),+ }
            }

            pub fn max(self, other: Self) -> Self {
                Self { $($field: self.$field.max(other.$field)),+ }
            }

            pub fn scale(self, scale: Self) -> Self {
                Self { $($field: self.$field.mul(scale.$field)),+ }
            }

            pub fn lerp(self, b: Self, t: T) -> Self {
                Self::lerp_unclamped(self, b, t.clamp(T::ZERO, T::ONE))
            }

            pub fn lerp_unclamped(self, b: Self, t: T) -> Self {
                self + (b - self) * t
            }

            pub fn move_towards(self, target: Self, max_distance_delta: T) -> Self {
                let to_vector = target - self;
                let distance = to_vector.magnitude();
                if distance <= max_distance_delta || distance <= T::EPSILON {
                    target
                } else {
                    self + to_vector / distance * max_distance_delta
                }
            }

            pub fn angle(self, to: Self) -> T {
                let denominator = self.sqr_magnitude().mul(to.sqr_magnitude()).sqrt();
                if denominator <= T::EPSILON {
                    T::ZERO
                } else {
                    T::from_f64(
                        Self::dot(self, to)
                            .div(denominator)
                            .clamp(T::NEG_ONE, T::ONE)
                            .to_f64()
                            .acos()
                            .to_degrees(),
                    )
                }
            }

            pub fn clamp_magnitude(self, max_length: T) -> Self {
                let sqr_magnitude = self.sqr_magnitude();
                let max_sqr_magnitude = max_length.mul(max_length);
                if sqr_magnitude > max_sqr_magnitude {
                    self.normalized() * max_length
                } else {
                    self
                }
            }

            pub fn magnitude(self) -> T {
                self.sqr_magnitude().sqrt()
            }

            pub fn sqr_magnitude(self) -> T {
                self.dot(self)
            }

            pub fn normalized(self) -> Self {
                let magnitude = self.magnitude();
                if magnitude > T::EPSILON {
                    self / magnitude
                } else {
                    Self::zero()
                }
            }

            pub fn normalize(&mut self) {
                *self = self.normalized();
            }

            pub fn reflect(self, in_normal: Self) -> Self {
                self - in_normal * T::TWO.mul(self.dot(in_normal))
            }
        }

        impl<T: $crate::VectorValue> From<[T; $len]> for $name<T> {
            fn from(value: [T; $len]) -> Self {
                Self::from_slice(value)
            }
        }

        impl<T: $crate::VectorValue> From<$name<T>> for [T; $len] {
            fn from(value: $name<T>) -> Self {
                value.as_slice()
            }
        }

        impl<T: $crate::VectorValue> From<($($crate::replace_expr!($field T)),+)> for $name<T> {
            fn from(value: ($($crate::replace_expr!($field T)),+)) -> Self {
                Self::from_tuple(value)
            }
        }

        impl<T: $crate::VectorValue> From<$name<T>> for ($($crate::replace_expr!($field T)),+) {
            fn from(value: $name<T>) -> Self {
                value.as_tuple()
            }
        }

        impl<T: $crate::VectorValue> std::ops::Add for $name<T> {
            type Output = Self;

            fn add(self, rhs: Self) -> Self::Output {
                Self { $($field: self.$field.add(rhs.$field)),+ }
            }
        }

        impl<T: $crate::VectorValue> std::ops::AddAssign for $name<T> {
            fn add_assign(&mut self, rhs: Self) {
                *self = *self + rhs;
            }
        }

        impl<T: $crate::VectorValue> std::ops::Sub for $name<T> {
            type Output = Self;

            fn sub(self, rhs: Self) -> Self::Output {
                Self { $($field: self.$field.sub(rhs.$field)),+ }
            }
        }

        impl<T: $crate::VectorValue> std::ops::SubAssign for $name<T> {
            fn sub_assign(&mut self, rhs: Self) {
                *self = *self - rhs;
            }
        }

        impl<T: $crate::VectorValue> std::ops::Neg for $name<T> {
            type Output = Self;

            fn neg(self) -> Self::Output {
                Self { $($field: self.$field.neg()),+ }
            }
        }

        impl<T: $crate::VectorValue> std::ops::Mul<T> for $name<T> {
            type Output = Self;

            fn mul(self, rhs: T) -> Self::Output {
                Self { $($field: self.$field.mul(rhs)),+ }
            }
        }

        impl<T: $crate::VectorValue> std::ops::MulAssign<T> for $name<T> {
            fn mul_assign(&mut self, rhs: T) {
                *self = *self * rhs;
            }
        }

        impl<T: $crate::VectorValue> std::ops::Div<T> for $name<T> {
            type Output = Self;

            fn div(self, rhs: T) -> Self::Output {
                Self { $($field: self.$field.div(rhs)),+ }
            }
        }

        impl<T: $crate::VectorValue> std::ops::DivAssign<T> for $name<T> {
            fn div_assign(&mut self, rhs: T) {
                *self = *self / rhs;
            }
        }

        impl<T: $crate::VectorValue> std::ops::Index<usize> for $name<T> {
            type Output = T;

            fn index(&self, index: usize) -> &Self::Output {
                match index {
                    $($index => &self.$field,)+
                    _ => panic!("index out of bounds"),
                }
            }
        }

        impl<T: $crate::VectorValue> std::ops::IndexMut<usize> for $name<T> {
            fn index_mut(&mut self, index: usize) -> &mut Self::Output {
                match index {
                    $($index => &mut self.$field,)+
                    _ => panic!("index out of bounds"),
                }
            }
        }

        impl<T: $crate::VectorValue + std::fmt::Display> std::fmt::Display for $name<T> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let values = [$(self.$field.to_string()),+];
                write!(f, "({})", values.join(", "))
            }
        }
    };
}
pub(crate) use impl_vector_type;

macro_rules! impl_scalar_vector_mul {
    ($name:ident, $($t:ty),+ $(,)?) => {
        $(impl std::ops::Mul<$name<$t>> for $t {
            type Output = $name<$t>;

            fn mul(self, rhs: $name<$t>) -> Self::Output {
                rhs * self
            }
        })+
    };
}
pub(crate) use impl_scalar_vector_mul;

macro_rules! impl_vector2_methods {
    () => {
        impl<T: $crate::VectorValue> Vector2<T> {
            pub const fn up() -> Self {
                Self::new(T::ZERO, T::ONE)
            }

            pub const fn down() -> Self {
                Self::new(T::ZERO, T::NEG_ONE)
            }

            pub const fn left() -> Self {
                Self::new(T::NEG_ONE, T::ZERO)
            }

            pub const fn right() -> Self {
                Self::new(T::ONE, T::ZERO)
            }

            pub const fn set(&mut self, x: T, y: T) {
                self.x = x;
                self.y = y;
            }

            pub fn perpendicular(self) -> Self {
                Self::new(self.y.neg(), self.x)
            }

            pub fn signed_angle(self, to: Self) -> T {
                let unsigned_angle = Self::angle(self, to);
                let cross = self.x.mul(to.y).sub(self.y.mul(to.x));
                if cross < T::ZERO {
                    unsigned_angle.neg()
                } else {
                    unsigned_angle
                }
            }
        }
    };
}
pub(crate) use impl_vector2_methods;

macro_rules! impl_vector3_methods {
    () => {
        impl<T: $crate::VectorValue> Vector3<T> {
            pub const fn up() -> Self {
                Self::new(T::ZERO, T::ONE, T::ZERO)
            }

            pub const fn down() -> Self {
                Self::new(T::ZERO, T::NEG_ONE, T::ZERO)
            }

            pub const fn left() -> Self {
                Self::new(T::NEG_ONE, T::ZERO, T::ZERO)
            }

            pub const fn right() -> Self {
                Self::new(T::ONE, T::ZERO, T::ZERO)
            }

            pub const fn forward() -> Self {
                Self::new(T::ZERO, T::ZERO, T::ONE)
            }

            pub const fn back() -> Self {
                Self::new(T::ZERO, T::ZERO, T::NEG_ONE)
            }

            pub const fn set(&mut self, x: T, y: T, z: T) {
                self.x = x;
                self.y = y;
                self.z = z;
            }

            pub fn cross(self, other: Self) -> Self {
                Self::new(
                    self.y.mul(other.z).sub(self.z.mul(other.y)),
                    self.z.mul(other.x).sub(self.x.mul(other.z)),
                    self.x.mul(other.y).sub(self.y.mul(other.x)),
                )
            }

            pub fn signed_angle(self, to: Self, axis: Self) -> T {
                let unsigned_angle = self.angle(to);
                let cross = self.cross(to);
                let sign = axis.dot(cross);
                if sign < T::ZERO {
                    unsigned_angle.neg()
                } else {
                    unsigned_angle
                }
            }

            pub fn project(self, on_normal: Self) -> Self {
                let sqr_magnitude = Self::dot(on_normal, on_normal);
                if sqr_magnitude <= T::EPSILON {
                    Self::zero()
                } else {
                    on_normal * self.dot(on_normal).div(sqr_magnitude)
                }
            }

            pub fn project_on_plane(self, plane_normal: Self) -> Self {
                self - self.project(plane_normal)
            }
        }
    };
}
pub(crate) use impl_vector3_methods;

macro_rules! impl_vector4_methods {
    () => {
        impl<T> Vector4<T>
        where
            T: $crate::VectorValue,
        {
            pub const fn set(&mut self, x: T, y: T, z: T, w: T) {
                self.x = x;
                self.y = y;
                self.z = z;
                self.w = w;
            }

            pub fn project(self, other: Self) -> Self {
                let sqr_magnitude = Self::dot(other, other);
                if sqr_magnitude <= T::EPSILON {
                    Self::zero()
                } else {
                    other * self.dot(other).div(sqr_magnitude)
                }
            }
        }
    };
}
pub(crate) use impl_vector4_methods;

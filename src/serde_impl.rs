use crate::{Vector2, Vector3, Vector4, VectorValue};

macro_rules! impl_serde {
    ($name:ident, $($field:ident),+ $(,)?) => {
        impl<T: VectorValue> serde::Serialize for $name<T> {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                use serde::ser::SerializeStruct;
                const LEN: usize = [$(stringify!($field)),+].len();
                let mut state = serializer.serialize_struct(stringify!($name), LEN)?;
                $(state.serialize_field(stringify!($field), &self.$field)?;)+
                state.end()
            }
        }

        impl<'de, T: VectorValue> serde::Deserialize<'de> for $name<T> {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                #[derive(serde::Deserialize)]
                struct Helper<T> {
                    $($field: T),+
                }
                let helper = Helper::<T>::deserialize(deserializer)?;
                Ok($name { $($field: helper.$field),+ })
            }
        }
    };
}

impl_serde!(Vector2, x, y);
impl_serde!(Vector3, x, y, z);
impl_serde!(Vector4, x, y, z, w);

#[cfg(test)]
mod tests {
    #[test]
    fn vector2_serde_works() {
        let vector = crate::Vector2::<f32>::new(1.0, 2.0);
        let se = serde_json::to_string(&vector).unwrap();
        assert_eq!(se, "{\"x\":1.0,\"y\":2.0}".to_owned());

        let de: crate::Vector2<f32> = serde_json::from_str(&se).unwrap();
        assert_eq!(de, vector);
    }

    #[test]
    fn vector3_serde_works() {
        let vector = crate::Vector3::<f32>::new(1.0, 2.0, 3.0);
        let se = serde_json::to_string(&vector).unwrap();
        assert_eq!(se, "{\"x\":1.0,\"y\":2.0,\"z\":3.0}".to_owned());

        let de: crate::Vector3<f32> = serde_json::from_str(&se).unwrap();
        assert_eq!(de, vector);
    }

    #[test]
    fn vector4_serde_works() {
        let vector = crate::Vector4::<f32>::new(1.0, 2.0, 3.0, 4.0);
        let se = serde_json::to_string(&vector).unwrap();
        assert_eq!(se, "{\"x\":1.0,\"y\":2.0,\"z\":3.0,\"w\":4.0}".to_owned());

        let de: crate::Vector4<f32> = serde_json::from_str(&se).unwrap();
        assert_eq!(de, vector);
    }
}

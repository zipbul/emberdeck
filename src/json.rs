use std::fmt;
use std::marker::PhantomData;

use serde::de::value::MapAccessDeserializer;
use serde::de::{self, DeserializeOwned, DeserializeSeed, IntoDeserializer, MapAccess, Visitor};
use serde::{Deserialize, Deserializer as _};

pub(crate) fn object<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, serde_json::Error> {
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    (&mut deserializer)
        .deserialize_map(Object(PhantomData))
        .and_then(|value| deserializer.end().map(|()| value))
}

struct Object<T>(PhantomData<T>);

impl<'de, T: Deserialize<'de>> Visitor<'de> for Object<T> {
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON object")
    }

    // @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
    // @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
    // @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
        T::deserialize(MapAccessDeserializer::new(Keyed {
            map,
            key: String::new(),
        }))
    }
}

struct Keyed<A> {
    map: A,
    key: String,
}

impl<'de, A: MapAccess<'de>> MapAccess<'de> for Keyed<A> {
    type Error = A::Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, A::Error> {
        let Some(key) = self.map.next_key::<String>()? else {
            return Ok(None);
        };
        let value = seed.deserialize(IntoDeserializer::<A::Error>::into_deserializer(
            key.as_str(),
        ))?;
        self.key = key;
        Ok(Some(value))
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, A::Error> {
        let key = &self.key;
        self.map
            .next_value_seed(seed)
            .map_err(|error| de::Error::custom(format_args!("`{key}`: {error}")))
    }
}

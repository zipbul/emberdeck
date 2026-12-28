use std::cell::RefCell;
use std::fmt;
use std::marker::PhantomData;
use std::mem;

use serde::de::value::MapAccessDeserializer;
use serde::de::{DeserializeOwned, DeserializeSeed, IntoDeserializer, MapAccess, Visitor};
use serde::{Deserialize, Deserializer as _};

use crate::text;

#[derive(Debug)]
pub(crate) struct Fault {
    key: Option<String>,
    error: serde_json::Error,
}

impl Fault {
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    pub(crate) fn line(&self, bytes: &[u8]) -> usize {
        if self.error.is_eof() {
            return 1;
        }
        let read = bytes
            .split_inclusive(|&byte| byte == b'\n')
            .take(self.error.line().saturating_sub(1))
            .map(<[u8]>::len)
            .fold(self.error.column(), usize::saturating_add);
        let last = read.saturating_sub(1);
        let unread = self.error.is_data() && matches!(bytes.get(last), Some(b'\n' | b'\r'));
        text::line(bytes, if unread { read } else { last })
    }
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
// @ed(a27e29f2-4573-4e23-b030-1ad618647e45)
impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(key) = &self.key {
            write!(formatter, "`{key}`: ")?;
        }
        let reason = self.error.to_string();
        let position = format!(
            " at line {} column {}",
            self.error.line(),
            self.error.column()
        );
        formatter.write_str(reason.strip_suffix(&position).unwrap_or(&reason))
    }
}

pub(crate) fn object<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, Fault> {
    let key = RefCell::new(None);
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    (&mut deserializer)
        .deserialize_map(Object {
            key: &key,
            value: PhantomData,
        })
        .and_then(|value| deserializer.end().map(|()| value))
        .map_err(|error| Fault {
            key: key.take(),
            error,
        })
}

struct Object<'key, T> {
    key: &'key RefCell<Option<String>>,
    value: PhantomData<T>,
}

impl<'de, T: Deserialize<'de>> Visitor<'de> for Object<'_, T> {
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
            read: String::new(),
            key: self.key,
        }))
    }
}

struct Keyed<'key, A> {
    map: A,
    read: String,
    key: &'key RefCell<Option<String>>,
}

impl<'de, A: MapAccess<'de>> MapAccess<'de> for Keyed<'_, A> {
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
        self.read = key;
        Ok(Some(value))
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, A::Error> {
        self.key.replace(Some(mem::take(&mut self.read)));
        let value = self.map.next_value_seed(seed)?;
        self.key.take();
        Ok(value)
    }
}

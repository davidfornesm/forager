use crate::ser::error::{Error, Result};
use crate::ser::key::KeySerializer;
use crate::ser::serializer::Serializer;
use serde::Serialize;
use serde::ser::{SerializeMap, SerializeStruct};
use std::cmp::Ordering;
use std::io::Write;

pub(crate) struct DictionarySerializer<'s, W, K> {
    serializer: &'s mut Serializer<W>,
    last_key: Option<K>,
}

impl<'s, W: Write, K: AsRef<[u8]>> DictionarySerializer<'s, W, K> {
    pub(crate) const fn new(serializer: &'s mut Serializer<W>) -> Self {
        Self {
            serializer,
            last_key: None,
        }
    }

    fn check_key(&self, key: &[u8]) -> Result<()> {
        match &self.last_key {
            Some(last_key) => match key.cmp(last_key.as_ref()) {
                Ordering::Less => Err(Error::unsorted_key()),
                Ordering::Equal => Err(Error::duplicate_key()),
                Ordering::Greater => Ok(()),
            },
            None => Ok(()),
        }
    }

    pub(crate) fn finish(self) -> Result<&'s mut Serializer<W>> {
        self.serializer.write_end()?;
        Ok(self.serializer)
    }
}

impl<W: Write> DictionarySerializer<'_, W, Vec<u8>> {
    pub(crate) fn write_key(&mut self, key: &[u8]) -> Result<()> {
        self.check_key(key)?;
        self.serializer.write_bytes(key)?;
        match &mut self.last_key {
            Some(last_key) => key.clone_into(last_key),
            None => self.last_key = Some(key.to_vec()),
        }
        Ok(())
    }
}

impl<W: Write> DictionarySerializer<'_, W, &'static [u8]> {
    fn write_key(&mut self, key: &'static [u8]) -> Result<()> {
        self.check_key(key)?;
        self.serializer.write_bytes(key)?;
        self.last_key = Some(key);
        Ok(())
    }
}

impl<W: Write> SerializeMap for DictionarySerializer<'_, W, Vec<u8>> {
    type Ok = ();
    type Error = Error;

    fn serialize_key<T>(&mut self, key: &T) -> Result<Self::Ok>
    where
        T: ?Sized + Serialize,
    {
        key.serialize(KeySerializer::new(self))
    }

    fn serialize_value<T>(&mut self, value: &T) -> Result<Self::Ok>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(&mut *self.serializer)
    }

    fn end(self) -> Result<Self::Ok> {
        self.finish()?;
        Ok(())
    }
}

impl<W: Write> SerializeStruct for DictionarySerializer<'_, W, &'static [u8]> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<Self::Ok>
    where
        T: ?Sized + Serialize,
    {
        self.write_key(key.as_bytes())?;
        value.serialize(&mut *self.serializer)?;
        Ok(())
    }

    fn end(self) -> Result<Self::Ok> {
        self.finish()?;
        Ok(())
    }
}

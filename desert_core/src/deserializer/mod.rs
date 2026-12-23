use std::any::{Any, TypeId};
use std::char::DecodeUtf16Error;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, LinkedList, VecDeque};
use std::hash::Hash;
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::num::*;
use std::ops::{Bound, Range};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use crate::binary_input::BinaryInput;
use crate::error::Result;
use crate::state::State;
use crate::{DeduplicatedString, Error, Options, RefId, StringId};
use bytes::Bytes;
use once_cell::unsync::Lazy;

#[allow(clippy::type_complexity)]
mod tuples;

pub trait BinaryDeserializer: Sized {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self>;
}

pub struct DeserializationContext<'a> {
    input: &'a [u8],
    current_slice: &'a [u8],
    state: Lazy<State>,
    region_stack: Vec<ResolvedInputRegion>,
    current: ResolvedInputRegion,
    options: Options,
}

impl<'a> DeserializationContext<'a> {
    pub fn new(input: &'a [u8], options: Options) -> Self {
        let whole_input = ResolvedInputRegion {
            start: 0,
            pos: 0,
            end: input.len(),
            delta: 0,
        };
        Self {
            input,
            current_slice: input,
            state: Lazy::new(State::default),
            region_stack: vec![],
            current: whole_input,
            options,
        }
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut State {
        &mut self.state
    }

    pub fn options(&self) -> &Options {
        &self.options
    }

    pub fn try_read_ref(&mut self) -> Result<Option<&dyn Any>> {
        let id = self.read_var_u32()?;
        if id == 0 {
            Ok(None)
        } else {
            let id = RefId(id);
            match self.state().get_ref_by_id(id) {
                Some(r) => Ok(Some(r)),
                None => Err(Error::InvalidRefId(id)),
            }
        }
    }

    pub(crate) fn push_region(&mut self, region: InputRegion) {
        let start = self.current.start + region.start;
        let end = self.current.start + region.end;
        let resolved_region = ResolvedInputRegion {
            start,
            pos: region.pos,
            end,
            delta: self.current.start,
        };
        self.region_stack.push(self.current);
        self.current = resolved_region;
        self.current_slice = &self.input[start..end];
    }

    pub(crate) fn pop_region(&mut self) -> InputRegion {
        let result = self.current.unresolve();
        self.current = self.region_stack.pop().unwrap();
        self.current_slice = &self.input[self.current.start..self.current.end];
        result
    }

    pub(crate) fn pos(&self) -> usize {
        self.current.pos
    }

    pub(crate) fn remaining_bytes(&self) -> usize {
        self.current_slice.len() - self.current.pos
    }
}

impl BinaryInput for DeserializationContext<'_> {
    #[inline]
    fn read_u8(&mut self) -> Result<u8> {
        let pos = self.current.pos;
        if let Some(&b) = self.current_slice.get(pos) {
            self.current.pos = pos + 1;
            Ok(b)
        } else {
            Err(Error::InputEndedUnexpectedly)
        }
    }

    #[inline]
    fn read_bytes(&mut self, count: usize) -> Result<&[u8]> {
        let pos = self.current.pos;
        let end = pos.wrapping_add(count);
        if end >= pos {
            if let Some(slice) = self.current_slice.get(pos..end) {
                self.current.pos = end;
                return Ok(slice);
            }
        }
        Err(Error::InputEndedUnexpectedly)
    }

    #[inline]
    fn skip(&mut self, count: usize) -> Result<()> {
        if count > self.current_slice.len() - self.current.pos {
            Err(Error::InputEndedUnexpectedly)
        } else {
            self.current.pos += count;
            Ok(())
        }
    }
}

impl BinaryDeserializer for u8 {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_u8()
    }
}

impl BinaryDeserializer for i8 {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_i8()
    }
}

impl BinaryDeserializer for u16 {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_u16()
    }
}

impl BinaryDeserializer for i16 {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_i16()
    }
}

impl BinaryDeserializer for u32 {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_u32()
    }
}

impl BinaryDeserializer for i32 {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_i32()
    }
}

impl BinaryDeserializer for u64 {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_u64()
    }
}

impl BinaryDeserializer for i64 {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_i64()
    }
}

impl BinaryDeserializer for u128 {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_u128()
    }
}

impl BinaryDeserializer for i128 {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_i128()
    }
}

impl BinaryDeserializer for f32 {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_f32()
    }
}

impl BinaryDeserializer for f64 {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_f64()
    }
}

impl BinaryDeserializer for NonZeroU8 {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let value = u8::deserialize(context)?;
        Self::new(value).ok_or(Error::DeserializationFailure(
            "NonZeroU8 cannot be zero".to_string(),
        ))
    }
}

impl BinaryDeserializer for NonZeroI8 {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let value = i8::deserialize(context)?;
        Self::new(value).ok_or(Error::DeserializationFailure(
            "NonZeroI8 cannot be zero".to_string(),
        ))
    }
}

impl BinaryDeserializer for NonZeroU16 {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let value = u16::deserialize(context)?;
        Self::new(value).ok_or(Error::DeserializationFailure(
            "NonZeroU16 cannot be zero".to_string(),
        ))
    }
}

impl BinaryDeserializer for NonZeroI16 {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let value = i16::deserialize(context)?;
        Self::new(value).ok_or(Error::DeserializationFailure(
            "NonZeroI16 cannot be zero".to_string(),
        ))
    }
}

impl BinaryDeserializer for NonZeroU32 {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let value = u32::deserialize(context)?;
        Self::new(value).ok_or(Error::DeserializationFailure(
            "NonZeroU32 cannot be zero".to_string(),
        ))
    }
}

impl BinaryDeserializer for NonZeroI32 {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let value = i32::deserialize(context)?;
        Self::new(value).ok_or(Error::DeserializationFailure(
            "NonZeroI32 cannot be zero".to_string(),
        ))
    }
}

impl BinaryDeserializer for NonZeroU64 {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let value = u64::deserialize(context)?;
        Self::new(value).ok_or(Error::DeserializationFailure(
            "NonZeroU64 cannot be zero".to_string(),
        ))
    }
}

impl BinaryDeserializer for NonZeroI64 {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let value = i64::deserialize(context)?;
        Self::new(value).ok_or(Error::DeserializationFailure(
            "NonZeroI64 cannot be zero".to_string(),
        ))
    }
}

impl BinaryDeserializer for NonZeroU128 {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let value = u128::deserialize(context)?;
        Self::new(value).ok_or(Error::DeserializationFailure(
            "NonZeroU128 cannot be zero".to_string(),
        ))
    }
}

impl BinaryDeserializer for NonZeroI128 {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let value = i128::deserialize(context)?;
        Self::new(value).ok_or(Error::DeserializationFailure(
            "NonZeroI128 cannot be zero".to_string(),
        ))
    }
}

impl BinaryDeserializer for NonZeroUsize {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let value = usize::deserialize(context)?;
        Self::new(value).ok_or(Error::DeserializationFailure(
            "NonZeroUsize cannot be zero".to_string(),
        ))
    }
}

impl BinaryDeserializer for NonZeroIsize {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let value = isize::deserialize(context)?;
        Self::new(value).ok_or(Error::DeserializationFailure(
            "NonZeroIsize cannot be zero".to_string(),
        ))
    }
}

impl BinaryDeserializer for usize {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_u64().map(|r| r as usize)
    }
}

impl BinaryDeserializer for isize {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        context.read_i64().map(|r| r as isize)
    }
}

impl BinaryDeserializer for bool {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        Ok(context.read_u8()? != 0)
    }
}

impl BinaryDeserializer for () {
    fn deserialize(_: &mut DeserializationContext<'_>) -> Result<Self> {
        Ok(())
    }
}

impl BinaryDeserializer for char {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        if context.options.chars_as_u16 {
            let code = context.read_u16()?;
            let chars: std::result::Result<Vec<char>, DecodeUtf16Error> =
                char::decode_utf16([code]).collect();
            Ok(chars?[0])
        } else {
            let code = context.read_var_u32()?;
            char::from_u32(code).ok_or(Error::FailedToDecodeCharacter(code))
        }
    }
}

impl BinaryDeserializer for String {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let id = context.read_var_i32()?;
        let bytes = context.read_bytes(id as usize)?;
        Ok(std::str::from_utf8(bytes)
            .map_err(|e| Error::FailedToDecodeString(format!("{e}")))?
            .to_owned())
    }
}

impl BinaryDeserializer for DeduplicatedString {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let count_or_id = context.read_var_i32()?;
        if count_or_id < 0 {
            let id = StringId(
                count_or_id
                    .checked_neg()
                    .ok_or(Error::InvalidStringId(StringId(count_or_id)))?,
            );
            match context.state().get_string_by_id(id) {
                Some(s) => Ok(DeduplicatedString(s.to_string())),
                None => Err(Error::InvalidStringId(id)),
            }
        } else {
            let bytes = context.read_bytes(count_or_id as usize)?;
            let s = String::from_utf8(bytes.to_vec())?;
            context.state_mut().store_string(s.clone());
            Ok(DeduplicatedString(s))
        }
    }
}

impl BinaryDeserializer for Duration {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let seconds = context.read_u64()?;
        let nanos = context.read_u32()?;
        Ok(Duration::new(seconds, nanos))
    }
}

impl<T: BinaryDeserializer> BinaryDeserializer for Option<T> {
    #[inline]
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        match context.read_u8()? {
            0 => Ok(None),
            1 => Ok(Some(T::deserialize(context)?)),
            other => Err(Error::DeserializationFailure(format!(
                "Failed to deserialize Option: invalid tag: {other}"
            ))),
        }
    }
}

impl<R: BinaryDeserializer, E: BinaryDeserializer> BinaryDeserializer
    for std::result::Result<R, E>
{
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        match context.read_u8()? {
            0 => Ok(Err(E::deserialize(context)?)),
            1 => Ok(Ok(R::deserialize(context)?)),
            other => Err(Error::DeserializationFailure(format!(
                "Failed to deserialize Result: invalid tag: {other}"
            ))),
        }
    }
}

impl<T: BinaryDeserializer> BinaryDeserializer for Bound<T> {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        match context.read_u8()? {
            0 => Ok(Bound::Unbounded),
            1 => Ok(Bound::Included(T::deserialize(context)?)),
            2 => Ok(Bound::Excluded(T::deserialize(context)?)),
            other => Err(Error::DeserializationFailure(format!(
                "Failed to deserialize Bound: invalid tag: {other}"
            ))),
        }
    }
}

impl<T: BinaryDeserializer> BinaryDeserializer for Range<T> {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let start = T::deserialize(context)?;
        let end = T::deserialize(context)?;
        Ok(Range { start, end })
    }
}

impl BinaryDeserializer for Bytes {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let length = context.read_var_u32()?; // NOTE: this is inconsistent with the generic case, but this way it is compatible with the Scala version's Chunk serializer
        let bytes = context.read_bytes(length as usize)?;
        Ok(Bytes::from(bytes.to_vec()))
    }
}

impl<T: BinaryDeserializer + 'static, const L: usize> BinaryDeserializer for [T; L] {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        if TypeId::of::<T>() == TypeId::of::<u8>() {
            let length = context.read_var_u32()?; // NOTE: this is inconsistent with the generic case, but this way it is compatible with the Scala version's Chunk serializer
            let bytes = context.read_bytes(length as usize)?;
            let array: [u8; L] = bytes
                .try_into()
                .map_err(|_| array_length_mismatch::<L>(length))?;
            Ok(unsafe { std::mem::transmute_copy(&array) })
        } else {
            let (mut iter, size) = deserialize_iterator(context);
            if let Some(size) = size.filter(|size| *size != L) {
                return Err(array_length_mismatch::<L>(size));
            }
            let mut array = [const { MaybeUninit::<T>::uninit() }; L];
            let mut guard = PartialArrayGuard {
                array: &mut array,
                initialized: 0,
            };
            for item in iter.by_ref().take(L) {
                guard.array[guard.initialized].write(item?);
                guard.initialized += 1;
            }
            if guard.initialized < L {
                return Err(array_length_mismatch::<L>(guard.initialized));
            }
            if iter.next().transpose()?.is_some() {
                return Err(Error::DeserializationFailure(format!(
                    "Failed to deserialize array: expected {L} elements, got more"
                )));
            }
            std::mem::forget(guard);
            // SAFETY: the loop above initialized all L elements.
            Ok(unsafe { std::mem::transmute_copy(&array) })
        }
    }
}

/// Drops the initialized prefix of an array that failed to deserialize.
struct PartialArrayGuard<'a, T, const L: usize> {
    array: &'a mut [MaybeUninit<T>; L],
    initialized: usize,
}

impl<T, const L: usize> Drop for PartialArrayGuard<'_, T, L> {
    fn drop(&mut self) {
        for item in &mut self.array[..self.initialized] {
            // SAFETY: the first `initialized` elements were written.
            unsafe { item.assume_init_drop() }
        }
    }
}

fn array_length_mismatch<const L: usize>(length: impl std::fmt::Display) -> Error {
    Error::DeserializationFailure(format!(
        "Failed to deserialize array: expected {L} elements, got {length}"
    ))
}

impl<T: BinaryDeserializer + 'static> BinaryDeserializer for Vec<T> {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        if TypeId::of::<T>() == TypeId::of::<u8>() {
            let length = context.read_var_u32()?; // NOTE: this is inconsistent with the generic case, but this way it is compatible with the Scala version's Chunk serializer
            let bytes = context.read_bytes(length as usize)?;
            unsafe { Ok(std::mem::transmute::<Vec<u8>, Vec<T>>(bytes.to_vec())) }
        } else if let Some(vec) = try_deserialize_fixed_width_vec(context)? {
            Ok(vec)
        } else {
            let length = context.read_var_i32()?;
            if length == -1 {
                let mut vec = Vec::new();
                while let Some(item) = Option::<T>::deserialize(context)? {
                    vec.push(item);
                }
                Ok(vec)
            } else if length < 0 {
                Err(invalid_length(length))
            } else {
                let len = length as usize;
                let mut vec = Vec::with_capacity(len.min(context.remaining_bytes()));
                for _ in 0..len {
                    vec.push(T::deserialize(context)?);
                }
                Ok(vec)
            }
        }
    }
}

fn try_deserialize_fixed_width_vec<T: BinaryDeserializer + 'static>(
    context: &mut DeserializationContext<'_>,
) -> Result<Option<Vec<T>>> {
    macro_rules! fast_path {
        ($ty:ty, $width:expr, $decode:expr) => {
            if TypeId::of::<T>() == TypeId::of::<$ty>() {
                let vec = deserialize_fixed_width_vec::<$ty, $width>(context, $decode)?;
                return Ok(Some(unsafe {
                    std::mem::transmute::<Vec<$ty>, Vec<T>>(vec)
                }));
            }
        };
    }

    fast_path!(i8, 1, i8::from_be_bytes);
    fast_path!(u16, 2, u16::from_be_bytes);
    fast_path!(i16, 2, i16::from_be_bytes);
    fast_path!(u32, 4, u32::from_be_bytes);
    fast_path!(i32, 4, i32::from_be_bytes);
    fast_path!(u64, 8, u64::from_be_bytes);
    fast_path!(i64, 8, i64::from_be_bytes);
    fast_path!(u128, 16, u128::from_be_bytes);
    fast_path!(i128, 16, i128::from_be_bytes);
    fast_path!(f32, 4, f32::from_be_bytes);
    fast_path!(f64, 8, f64::from_be_bytes);
    fast_path!(usize, 8, |bytes| u64::from_be_bytes(bytes) as usize);
    fast_path!(isize, 8, |bytes| i64::from_be_bytes(bytes) as isize);

    Ok(None)
}

fn deserialize_fixed_width_vec<T: BinaryDeserializer, const WIDTH: usize>(
    context: &mut DeserializationContext<'_>,
    decode: impl Fn([u8; WIDTH]) -> T,
) -> Result<Vec<T>> {
    let length = context.read_var_i32()?;
    if length == -1 {
        let mut vec = Vec::new();
        while let Some(item) = Option::<T>::deserialize(context)? {
            vec.push(item);
        }
        Ok(vec)
    } else {
        let len: usize = length.try_into()?;
        let byte_len = len.checked_mul(WIDTH).ok_or_else(|| {
            Error::DeserializationFailure("Vector byte length overflow".to_string())
        })?;
        let bytes = context.read_bytes(byte_len)?;
        let mut vec = Vec::with_capacity(len);
        for chunk in bytes.as_chunks::<WIDTH>().0 {
            vec.push(decode(*chunk));
        }
        Ok(vec)
    }
}

impl<T: BinaryDeserializer + 'static> BinaryDeserializer for VecDeque<T> {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let (iter, _) = deserialize_iterator(context);
        let mut vec = VecDeque::with_capacity(iter.size_hint().0);
        for item in iter {
            vec.push_back(item?);
        }
        Ok(vec)
    }
}

impl<T: BinaryDeserializer + Eq + Hash> BinaryDeserializer for HashSet<T> {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let (iter, _) = deserialize_iterator(context);
        let mut set = HashSet::with_capacity(iter.size_hint().0);
        for item in iter {
            set.insert(item?);
        }
        Ok(set)
    }
}

impl<T: BinaryDeserializer + Ord> BinaryDeserializer for BTreeSet<T> {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        deserialize_iterator(context).0.collect()
    }
}

impl<K: BinaryDeserializer + Eq + Hash, V: BinaryDeserializer> BinaryDeserializer
    for HashMap<K, V>
{
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let (iter, _) = deserialize_iterator(context);
        let mut map = HashMap::with_capacity(iter.size_hint().0);
        for item in iter {
            let (key, value) = item?;
            map.insert(key, value);
        }
        Ok(map)
    }
}

impl<K: BinaryDeserializer + Ord, V: BinaryDeserializer> BinaryDeserializer for BTreeMap<K, V> {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        deserialize_iterator(context).0.collect()
    }
}

impl<T: BinaryDeserializer + Eq + Hash> BinaryDeserializer for LinkedList<T> {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        deserialize_iterator(context).0.collect()
    }
}

impl<T: BinaryDeserializer> BinaryDeserializer for Box<T> {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        Ok(Box::new(T::deserialize(context)?))
    }
}

impl<T: BinaryDeserializer> BinaryDeserializer for Rc<T> {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        Ok(Rc::new(T::deserialize(context)?))
    }
}

impl<T: BinaryDeserializer> BinaryDeserializer for Arc<T> {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        Ok(Arc::new(T::deserialize(context)?))
    }
}

impl<T> BinaryDeserializer for PhantomData<T> {
    fn deserialize(_: &mut DeserializationContext<'_>) -> Result<Self> {
        Ok(PhantomData)
    }
}

impl BinaryDeserializer for IpAddr {
    fn deserialize(context: &mut DeserializationContext<'_>) -> Result<Self> {
        let typ = context.read_u8()?;
        match typ {
            0 => {
                let a = context.read_u8()?;
                let b = context.read_u8()?;
                let c = context.read_u8()?;
                let d = context.read_u8()?;
                Ok(IpAddr::V4(Ipv4Addr::new(a, b, c, d)))
            }
            1 => {
                let bytes: &[u8; 16] = context.read_bytes(16)?.try_into().unwrap();
                Ok(IpAddr::V6(Ipv6Addr::from_octets(*bytes)))
            }
            other => Err(Error::InvalidConstructorId {
                constructor_id: other as u32,
                type_name: "IpAddr".to_string(),
            }),
        }
    }
}

pub fn deserialize_iterator<'a, 'b, T: BinaryDeserializer + 'a>(
    context: &'a mut DeserializationContext<'b>,
) -> (DeserializerIterator<'a, 'b, T>, Option<usize>) {
    match context.read_var_i32() {
        Err(_) => (DeserializerIterator::InputEndedUnexpectedly, None),
        Ok(-1) => (
            DeserializerIterator::UnknownSize {
                context,
                element: PhantomData,
            },
            None,
        ),
        Ok(length) if length < 0 => (DeserializerIterator::InvalidLength(length), None),
        Ok(length) => {
            let length = length as usize;
            (
                DeserializerIterator::KnownSize {
                    context,
                    remaining: length,
                    element: PhantomData,
                },
                Some(length),
            )
        }
    }
}

pub enum DeserializerIterator<'a, 'b, T: BinaryDeserializer + 'a> {
    KnownSize {
        context: &'a mut DeserializationContext<'b>,
        remaining: usize,
        element: PhantomData<T>,
    },
    UnknownSize {
        context: &'a mut DeserializationContext<'b>,
        element: PhantomData<T>,
    },
    InputEndedUnexpectedly,
    InvalidLength(i32),
}

impl<'a, T: BinaryDeserializer + 'a> Iterator for DeserializerIterator<'a, '_, T> {
    type Item = Result<T>;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            DeserializerIterator::InputEndedUnexpectedly => {
                Some(Err(Error::InputEndedUnexpectedly))
            }
            DeserializerIterator::InvalidLength(length) => Some(Err(invalid_length(*length))),
            DeserializerIterator::KnownSize {
                ref mut context,
                remaining,
                ..
            } => {
                if *remaining == 0 {
                    None
                } else {
                    *remaining -= 1;
                    Some(T::deserialize(context))
                }
            }
            DeserializerIterator::UnknownSize {
                ref mut context, ..
            } => match Option::<T>::deserialize(context) {
                Ok(Some(item)) => Some(Ok(item)),
                Ok(None) => None,
                Err(err) => Some(Err(err)),
            },
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            // Collections preallocate the lower bound, and the length prefix is untrusted, so it
            // is capped by the input left: almost every element takes at least one byte.
            DeserializerIterator::KnownSize {
                context, remaining, ..
            } => (
                (*remaining).min(context.remaining_bytes()),
                Some(*remaining),
            ),
            _ => (0, None),
        }
    }
}

// Out of line so the error formatting does not stop `DeserializerIterator::next` from inlining.
#[cold]
fn invalid_length(length: i32) -> Error {
    Error::DeserializationFailure(format!("Invalid sequence length: {length}"))
}

#[derive(Copy, Clone, Debug)]
pub(crate) struct InputRegion {
    start: usize,
    pos: usize,
    end: usize,
}

impl InputRegion {
    pub(crate) fn new(start: usize, length: usize) -> Self {
        Self {
            start,
            pos: 0,
            end: start + length,
        }
    }

    pub(crate) fn empty() -> Self {
        Self {
            start: 0,
            pos: 0,
            end: 0,
        }
    }
}

#[derive(Copy, Clone, Debug)]
struct ResolvedInputRegion {
    start: usize,
    pos: usize,
    end: usize,
    delta: usize,
}

impl ResolvedInputRegion {
    fn unresolve(self) -> InputRegion {
        InputRegion {
            start: self.start - self.delta,
            pos: self.pos,
            end: self.end - self.delta,
        }
    }
}

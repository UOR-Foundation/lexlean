#![forbid(unsafe_code)]
use core::cmp::Ordering;

use core::sync::atomic::{AtomicU64, Ordering as Memory};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Overflow;

pub type R<T> = Result<T, Overflow>;

static WORK: AtomicU64 = AtomicU64::new(0);

pub fn tick(units: u64) { WORK.fetch_add(units, Memory::Relaxed); }

pub fn work() -> u64 { WORK.load(Memory::Relaxed) }

pub trait Same {
    fn same(&self, other: &Self) -> bool;
}

pub trait Key {
    fn key(&self, other: &Self) -> Ordering;
}

impl Same for bool {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for bool {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for u8 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for u8 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for u16 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for u16 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for u32 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for u32 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for u64 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for u64 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for i8 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for i8 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for i16 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for i16 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for i32 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for i32 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for i64 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for i64 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for Ordering {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl<A: Key, B: Key> Key for (A, B) {
    fn key(&self, other: &Self) -> Ordering { match self.0.key(&other.0) { Ordering::Equal => self.1.key(&other.1), decided => decided, } }
}

pub fn equal<T: Same>(a: T, b: T) -> bool { a.same(&b) }

pub fn compare<T: Key>(a: T, b: T) -> Ordering { a.key(&b) }

pub fn nat_add(p0: u64, p1: u64) -> R<u64> {
    match u64::checked_add(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<u64, Overflow>(Overflow)
        }
    }
}

pub fn nat_sub(p0: u64, p1: u64) -> u64 {
    u64::saturating_sub(p0, p1)
}

pub fn nat_mul(p0: u64, p1: u64) -> R<u64> {
    match u64::checked_mul(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<u64, Overflow>(Overflow)
        }
    }
}

pub fn nat_quot(p0: u64, p1: u64, p2: u64) -> u64 {
    u64::checked_div(p0, p1).unwrap_or(p2)
}

pub fn nat_rem(p0: u64, p1: u64, p2: u64) -> u64 {
    u64::checked_rem(p0, p1).unwrap_or(p2)
}

pub fn nat_eq(p0: u64, p1: u64) -> bool {
    core::cmp::PartialEq::eq(&p0, &p1)
}

pub fn nat_le(p0: u64, p1: u64) -> bool {
    core::cmp::PartialOrd::le(&p0, &p1)
}

pub fn nat_lt(p0: u64, p1: u64) -> bool {
    core::cmp::PartialOrd::lt(&p0, &p1)
}

pub fn nat_succ(p0: u64) -> R<u64> {
    match u64::checked_add(p0, 1u64) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<u64, Overflow>(Overflow)
        }
    }
}

pub fn int_add(p0: i64, p1: i64) -> R<i64> {
    match i64::checked_add(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    }
}

pub fn int_sub(p0: i64, p1: i64) -> R<i64> {
    match i64::checked_sub(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    }
}

pub fn int_mul(p0: i64, p1: i64) -> R<i64> {
    match i64::checked_mul(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    }
}

pub fn int_neg(p0: i64) -> R<i64> {
    match i64::checked_neg(p0) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    }
}

pub fn int_quot(p0: i64, p1: i64, p2: i64) -> R<i64> {
    { let value = { let (a, b, z): (i64, i64, i64) = (p0, p1, p2); if b == 0 { Some(z) } else { a.checked_div(b) } }; match value {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    } }
}

pub fn int_rem(p0: i64, p1: i64, p2: i64) -> i64 {
    { let (a, b, z): (i64, i64, i64) = (p0, p1, p2); if b == 0 { z } else { a.wrapping_rem(b) } }
}

pub fn bool_not(p0: bool) -> bool {
    !p0
}

pub fn bool_and(p0: bool, p1: bool) -> bool {
    if p0 {
        p1
    } else {
        false
    }
}

pub fn bool_or(p0: bool, p1: bool) -> bool {
    if p0 {
        true
    } else {
        p1
    }
}

pub mod fixed_u8 {
    pub fn checked_add(p0: u8, p1: u8) -> Option<u8> {
        u8::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: u8, p1: u8) -> Option<u8> {
        u8::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: u8, p1: u8) -> Option<u8> {
        u8::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: u8, p1: u8) -> Option<u8> {
        u8::checked_div(p0, p1)
    }

    pub fn bit_and(p0: u8, p1: u8) -> u8 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: u8, p1: u8) -> u8 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: u8, p1: u8) -> u8 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: u8) -> u8 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: u8, p1: u32) -> Option<u8> {
        u8::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: u8, p1: u32) -> Option<u8> {
        u8::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<u8> {
        u8::try_from(p0).ok()
    }
}

pub mod fixed_u16 {
    pub fn checked_add(p0: u16, p1: u16) -> Option<u16> {
        u16::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: u16, p1: u16) -> Option<u16> {
        u16::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: u16, p1: u16) -> Option<u16> {
        u16::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: u16, p1: u16) -> Option<u16> {
        u16::checked_div(p0, p1)
    }

    pub fn bit_and(p0: u16, p1: u16) -> u16 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: u16, p1: u16) -> u16 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: u16, p1: u16) -> u16 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: u16) -> u16 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: u16, p1: u32) -> Option<u16> {
        u16::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: u16, p1: u32) -> Option<u16> {
        u16::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<u16> {
        u16::try_from(p0).ok()
    }
}

pub mod fixed_u32 {
    pub fn checked_add(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_div(p0, p1)
    }

    pub fn bit_and(p0: u32, p1: u32) -> u32 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: u32, p1: u32) -> u32 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: u32, p1: u32) -> u32 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: u32) -> u32 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<u32> {
        u32::try_from(p0).ok()
    }
}

pub mod fixed_u64 {
    pub fn checked_add(p0: u64, p1: u64) -> Option<u64> {
        u64::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: u64, p1: u64) -> Option<u64> {
        u64::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: u64, p1: u64) -> Option<u64> {
        u64::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: u64, p1: u64) -> Option<u64> {
        u64::checked_div(p0, p1)
    }

    pub fn bit_and(p0: u64, p1: u64) -> u64 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: u64, p1: u64) -> u64 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: u64, p1: u64) -> u64 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: u64) -> u64 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: u64, p1: u32) -> Option<u64> {
        u64::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: u64, p1: u32) -> Option<u64> {
        u64::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<u64> {
        u64::try_from(p0).ok()
    }
}

pub mod fixed_i8 {
    pub fn checked_add(p0: i8, p1: i8) -> Option<i8> {
        i8::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: i8, p1: i8) -> Option<i8> {
        i8::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: i8, p1: i8) -> Option<i8> {
        i8::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: i8, p1: i8) -> Option<i8> {
        i8::checked_div(p0, p1)
    }

    pub fn bit_and(p0: i8, p1: i8) -> i8 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: i8, p1: i8) -> i8 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: i8, p1: i8) -> i8 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: i8) -> i8 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: i8, p1: u32) -> Option<i8> {
        i8::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: i8, p1: u32) -> Option<i8> {
        i8::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<i8> {
        i8::try_from(p0).ok()
    }
}

pub fn checked_neg_i8(p0: i8) -> Option<i8> {
    i8::checked_neg(p0)
}

pub mod fixed_i16 {
    pub fn checked_add(p0: i16, p1: i16) -> Option<i16> {
        i16::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: i16, p1: i16) -> Option<i16> {
        i16::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: i16, p1: i16) -> Option<i16> {
        i16::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: i16, p1: i16) -> Option<i16> {
        i16::checked_div(p0, p1)
    }

    pub fn bit_and(p0: i16, p1: i16) -> i16 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: i16, p1: i16) -> i16 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: i16, p1: i16) -> i16 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: i16) -> i16 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: i16, p1: u32) -> Option<i16> {
        i16::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: i16, p1: u32) -> Option<i16> {
        i16::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<i16> {
        i16::try_from(p0).ok()
    }
}

pub fn checked_neg_i16(p0: i16) -> Option<i16> {
    i16::checked_neg(p0)
}

pub mod fixed_i32 {
    pub fn checked_add(p0: i32, p1: i32) -> Option<i32> {
        i32::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: i32, p1: i32) -> Option<i32> {
        i32::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: i32, p1: i32) -> Option<i32> {
        i32::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: i32, p1: i32) -> Option<i32> {
        i32::checked_div(p0, p1)
    }

    pub fn bit_and(p0: i32, p1: i32) -> i32 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: i32, p1: i32) -> i32 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: i32, p1: i32) -> i32 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: i32) -> i32 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: i32, p1: u32) -> Option<i32> {
        i32::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: i32, p1: u32) -> Option<i32> {
        i32::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<i32> {
        i32::try_from(p0).ok()
    }
}

pub fn checked_neg_i32(p0: i32) -> Option<i32> {
    i32::checked_neg(p0)
}

pub mod fixed_i64 {
    pub fn checked_add(p0: i64, p1: i64) -> Option<i64> {
        i64::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: i64, p1: i64) -> Option<i64> {
        i64::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: i64, p1: i64) -> Option<i64> {
        i64::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: i64, p1: i64) -> Option<i64> {
        i64::checked_div(p0, p1)
    }

    pub fn bit_and(p0: i64, p1: i64) -> i64 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: i64, p1: i64) -> i64 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: i64, p1: i64) -> i64 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: i64) -> i64 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: i64, p1: u32) -> Option<i64> {
        i64::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: i64, p1: u32) -> Option<i64> {
        i64::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<i64> {
        i64::try_from(p0).ok()
    }
}

pub fn checked_neg_i64(p0: i64) -> Option<i64> {
    i64::checked_neg(p0)
}
use core::str;

use std::mem;

use std::rc::Rc;

#[derive(Clone)]
pub struct Str(Rc<str>);

impl Str {
    pub fn lit(text: &str) -> Str { Str(Rc::from(text)) }
    pub fn text(&self) -> &str { &self.0 }
    pub fn length(&self) -> u64 { chars(&self.0) }
    pub fn utf8_encode(&self) -> Bytes { tick(self.0.len() as u64); Bytes::lit(self.0.as_bytes()) }
    pub fn split_exact(&self, delimiter: &Str, maximum: u32) -> Option<List<Str>> { if delimiter.0.is_empty() { return None; }; chars(&self.0); let mut fields: Vec<Str> = Vec::new(); for piece in self.0.split(&*delimiter.0) { fields.push(Str::lit(piece)); }; if fields.len() as u128 > u128::from(maximum) { return None; }; Some(List::onto(fields, List::nil())) }
    pub fn join(texts: List<Str>, delimiter: &Str) -> Str { let mut out = String::new(); let mut first = true; let mut cursor = &texts; while let Repr::Cell(cell) = &cursor.0 { tick(1); if !first { chars(&delimiter.0); out.push_str(&delimiter.0); }; first = false; chars(&cell.head.0); out.push_str(&cell.head.0); cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer, len } => { for text in buffer[..*len].iter().rev() { tick(1); if !first { chars(&delimiter.0); out.push_str(&delimiter.0); }; first = false; chars(&text.0); out.push_str(&text.0); } }, _ => { }, }; Str::lit(&out) }
    pub fn parse_int(text: &Str) -> Option<Option<i64>> { match canonical_decimal(&text.0) { None => Some(None), Some(Some(n)) => match i64::try_from(n) { Ok(value) => Some(Some(value)), Err(_) => None, }, Some(None) => None, } }
    pub fn format_u8(a: u8) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_u8(text: &Str) -> Option<u8> { match canonical_decimal(&text.0) { Some(Some(n)) => u8::try_from(n).ok(), _ => None, } }
    pub fn format_u16(a: u16) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_u16(text: &Str) -> Option<u16> { match canonical_decimal(&text.0) { Some(Some(n)) => u16::try_from(n).ok(), _ => None, } }
    pub fn format_u32(a: u32) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_u32(text: &Str) -> Option<u32> { match canonical_decimal(&text.0) { Some(Some(n)) => u32::try_from(n).ok(), _ => None, } }
    pub fn format_u64(a: u64) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_u64(text: &Str) -> Option<u64> { match canonical_decimal(&text.0) { Some(Some(n)) => u64::try_from(n).ok(), _ => None, } }
    pub fn format_i8(a: i8) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_i8(text: &Str) -> Option<i8> { match canonical_decimal(&text.0) { Some(Some(n)) => i8::try_from(n).ok(), _ => None, } }
    pub fn format_i16(a: i16) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_i16(text: &Str) -> Option<i16> { match canonical_decimal(&text.0) { Some(Some(n)) => i16::try_from(n).ok(), _ => None, } }
    pub fn format_i32(a: i32) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_i32(text: &Str) -> Option<i32> { match canonical_decimal(&text.0) { Some(Some(n)) => i32::try_from(n).ok(), _ => None, } }
    pub fn format_i64(a: i64) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_i64(text: &Str) -> Option<i64> { match canonical_decimal(&text.0) { Some(Some(n)) => i64::try_from(n).ok(), _ => None, } }
}

#[derive(Clone)]
pub struct Bytes(Rc<[u8]>);

impl Bytes {
    pub fn lit(octets: &[u8]) -> Bytes { Bytes(Rc::from(octets)) }
    pub fn octets(&self) -> &[u8] { &self.0 }
    pub fn update(mut a: Bytes, i: u64, byte: u8) -> Option<Bytes> { let at = match usize::try_from(i) { Ok(at) => at, Err(_) => return None, }; if at >= a.0.len() { return None; }; tick(1); match Rc::get_mut(&mut a.0) { Some(cells) => { let slot: &mut [u8] = cells; slot[at] = byte; Some(a) }, None => { tick(a.0.len() as u64); let mut out = Vec::with_capacity(a.0.len()); out.extend_from_slice(&a.0); out[at] = byte; Some(Bytes(Rc::from(out))) }, } }
    pub fn append(a: Bytes, b: Bytes) -> Bytes { tick((a.0.len() + b.0.len()) as u64); let mut out = Vec::with_capacity(a.0.len() + b.0.len()); out.extend_from_slice(&a.0); out.extend_from_slice(&b.0); Bytes(Rc::from(out)) }
    pub fn length(&self) -> u64 { self.0.len() as u64 }
    pub fn index(&self, i: u64) -> Option<u8> { match usize::try_from(i) { Ok(at) => self.0.get(at).copied(), Err(_) => None, } }
    pub fn slice(&self, start: u64, count: u64) -> Option<Bytes> { let end = u128::from(start) + u128::from(count); if end > self.0.len() as u128 { return None; }; tick(count); Some(Bytes::lit(&self.0[start as usize..end as usize])) }
    pub fn utf8_decode(&self) -> Option<Str> { tick(self.0.len() as u64); match str::from_utf8(&self.0) { Ok(text) => Some(Str::lit(text)), Err(_) => None, } }
    pub fn compare(&self, other: &Bytes) -> Ordering { tick(1 + self.0.len().min(other.0.len()) as u64); self.0.cmp(&other.0) }
}

pub struct Node<T> { head: T, tail: List<T> }

pub enum Repr<T> { Nil, Run { buffer: Rc<Vec<T>>, len: usize }, Cell(Rc<Node<T>>) }

pub struct List<T>(Repr<T>);

impl<T> Clone for List<T> {
    fn clone(&self) -> Self { List(match &self.0 { Repr::Nil => Repr::Nil, Repr::Run { buffer, len } => Repr::Run { buffer: buffer.clone(), len: *len }, Repr::Cell(cell) => Repr::Cell(cell.clone()), }) }
}

impl<T> List<T> {
    fn take(&mut self) -> Repr<T> { mem::replace(&mut self.0, Repr::Nil) }
}

impl<T> Drop for Node<T> {
    fn drop(&mut self) { let mut next = match self.tail.take() { Repr::Cell(cell) => Some(cell), _ => None, }; while let Some(cell) = next { match Rc::try_unwrap(cell) { Ok(mut node) => next = match node.tail.take() { Repr::Cell(cell) => Some(cell), _ => None, }, Err(_) => break, } } }
}

impl<T: Clone> List<T> {
    pub fn nil() -> Self { List(Repr::Nil) }
    pub fn cons(head: T, mut tail: List<T>) -> Self { List(match tail.take() { Repr::Nil => { let mut buffer = Vec::with_capacity(16); buffer.push(head); Repr::Run { buffer: Rc::new(buffer), len: 1 } }, Repr::Run { mut buffer, len } => { match Rc::get_mut(&mut buffer) { Some(cells) => { cells.truncate(len); cells.push(head); Repr::Run { buffer, len: len + 1 } }, None => { let mut cells = Vec::with_capacity(len + 1); cells.extend_from_slice(&buffer[..len]); cells.push(head); Repr::Run { buffer: Rc::new(cells), len: len + 1 } }, } }, rest => Repr::Cell(Rc::new(Node { head, tail: List(rest) })), }) }
    pub fn uncons(&self) -> Option<(T, List<T>)> { match &self.0 { Repr::Nil => None, Repr::Run { buffer, len } => { let head = buffer[len - 1].clone(); Some((head, List(if *len == 1 { Repr::Nil } else { Repr::Run { buffer: buffer.clone(), len: len - 1 } }))) }, Repr::Cell(cell) => Some((cell.head.clone(), cell.tail.clone())), } }
    pub fn length(&self) -> u64 { let mut count = 0; let mut cursor = self; while let Repr::Cell(cell) = &cursor.0 { tick(1); count += 1; cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer: _, len } => { tick(*len as u64); count += *len as u64; }, _ => { }, }; count }
    pub fn append(a: List<T>, b: List<T>) -> List<T> { List::onto(a.items(), b) }
    pub fn index(&self, i: u64) -> Option<T> { let mut position = 0; let mut cursor = self; while let Repr::Cell(cell) = &cursor.0 { tick(1); if position == i { return Some(cell.head.clone()); }; position += 1; cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer, len } => { if position <= i { let k = i - position; if k < *len as u64 { tick(k + 1); return Some(buffer[*len - 1 - k as usize].clone()); }; }; tick(*len as u64); }, _ => { }, }; None }
    pub fn slice(&self, start: u64, count: u64) -> Option<List<T>> { let end = u128::from(start) + u128::from(count); let mut part = Vec::new(); let mut position: u128 = 0; let mut cursor = self; while let Repr::Cell(cell) = &cursor.0 { tick(1); if position >= end { return Some(List::onto(part, List::nil())); }; if position >= u128::from(start) { part.push(cell.head.clone()); }; position += 1; cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer, len } => { for item in buffer[..*len].iter().rev() { tick(1); if position >= end { return Some(List::onto(part, List::nil())); }; if position >= u128::from(start) { part.push(item.clone()); }; position += 1; } }, _ => { }, }; if position < end { None } else { Some(List::onto(part, List::nil())) } }
    fn items(&self) -> Vec<T> { let mut out = Vec::new(); let mut cursor = self; while let Repr::Cell(cell) = &cursor.0 { tick(1); out.push(cell.head.clone()); cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer, len } => { for item in buffer[..*len].iter().rev() { tick(1); out.push(item.clone()); } }, _ => { }, }; out }
    fn onto(mut items: Vec<T>, tail: List<T>) -> List<T> { let mut out = tail; while let Some(item) = items.pop() { tick(1); out = List::cons(item, out); }; out }
}

pub fn chars(text: &str) -> u64 { let mut count = 0; for _ in text.chars() { tick(1); count += 1; }; count }

impl Same for Str {
    fn same(&self, other: &Self) -> bool { let mut left = self.0.chars(); let mut right = other.0.chars(); loop { tick(1); match (left.next(), right.next()) { (None, None) => return true, (a, b) if a != b => return false, _ => { }, } } }
}

impl Same for Bytes {
    fn same(&self, other: &Self) -> bool { tick(1 + self.0.len().min(other.0.len()) as u64); self.0 == other.0 }
}

impl Key for Str {
    fn key(&self, other: &Self) -> Ordering { let mut left = self.0.chars(); let mut right = other.0.chars(); loop { tick(1); match (left.next(), right.next()) { (None, None) => return Ordering::Equal, (None, Some(_)) => return Ordering::Less, (Some(_), None) => return Ordering::Greater, (Some(a), Some(b)) => match a.cmp(&b) { Ordering::Equal => { }, decided => return decided, }, } } }
}

pub fn canonical_decimal(text: &str) -> Option<Option<i128>> { let digits = match text.strip_prefix('-') { Some(rest) => rest, None => text, }; let mut canonical = !digits.is_empty() && (digits == "0" || !digits.starts_with('0')) && text != "-0"; for c in digits.chars() { tick(1); canonical = canonical && c.is_ascii_digit(); }; if !canonical { return None; }; Some(text.parse::<i128>().ok()) }

pub fn append_list<T: Clone>(p0: List<T>, p1: List<T>) -> List<T> {
    List::append(p0, p1)
}

pub fn length_list<T: Clone>(p0: List<T>) -> u64 {
    List::length(&p0)
}

pub fn index_list<T: Clone>(p0: List<T>, p1: u64) -> Option<T> {
    List::index(&p0, p1)
}

pub fn slice_list<T: Clone>(p0: List<T>, p1: u64, p2: u64) -> Option<List<T>> {
    List::slice(&p0, p1, p2)
}

pub fn append_bytes(p0: Bytes, p1: Bytes) -> Bytes {
    Bytes::append(p0, p1)
}

pub fn length_bytes(p0: Bytes) -> u64 {
    Bytes::length(&p0)
}

pub fn length_string(p0: Str) -> u64 {
    Str::length(&p0)
}

pub fn index_bytes(p0: Bytes, p1: u64) -> Option<u8> {
    Bytes::index(&p0, p1)
}

pub fn slice_bytes(p0: Bytes, p1: u64, p2: u64) -> Option<Bytes> {
    Bytes::slice(&p0, p1, p2)
}

pub fn utf8_encode(p0: Str) -> Bytes {
    Str::utf8_encode(&p0)
}

pub fn utf8_decode(p0: Bytes) -> Option<Str> {
    Bytes::utf8_decode(&p0)
}

pub fn compare_bytes(p0: Bytes, p1: Bytes) -> Ordering {
    Bytes::compare(&p0, &p1)
}

pub fn split_exact(p0: Str, p1: Str, p2: u32) -> Option<List<Str>> {
    Str::split_exact(&p0, &p1, p2)
}

pub fn join(p0: List<Str>, p1: Str) -> Str {
    Str::join(p0, &p1)
}

pub fn format_u8(p0: u8) -> Str {
    Str::format_u8(p0)
}

pub fn parse_u8(p0: Str) -> Option<u8> {
    Str::parse_u8(&p0)
}

pub fn format_u16(p0: u16) -> Str {
    Str::format_u16(p0)
}

pub fn parse_u16(p0: Str) -> Option<u16> {
    Str::parse_u16(&p0)
}

pub fn format_u32(p0: u32) -> Str {
    Str::format_u32(p0)
}

pub fn parse_u32(p0: Str) -> Option<u32> {
    Str::parse_u32(&p0)
}

pub fn format_u64(p0: u64) -> Str {
    Str::format_u64(p0)
}

pub fn parse_u64(p0: Str) -> Option<u64> {
    Str::parse_u64(&p0)
}

pub fn format_i8(p0: i8) -> Str {
    Str::format_i8(p0)
}

pub fn parse_i8(p0: Str) -> Option<i8> {
    Str::parse_i8(&p0)
}

pub fn format_i16(p0: i16) -> Str {
    Str::format_i16(p0)
}

pub fn parse_i16(p0: Str) -> Option<i16> {
    Str::parse_i16(&p0)
}

pub fn format_i32(p0: i32) -> Str {
    Str::format_i32(p0)
}

pub fn parse_i32(p0: Str) -> Option<i32> {
    Str::parse_i32(&p0)
}

pub fn format_i64(p0: i64) -> Str {
    Str::format_i64(p0)
}

pub fn parse_i64(p0: Str) -> Option<i64> {
    Str::parse_i64(&p0)
}

pub fn parse_int(p0: Str) -> R<Option<i64>> {
    match Str::parse_int(&p0) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<Option<i64>, Overflow>(Overflow)
        }
    }
}

pub fn format_int(p0: i64) -> Str {
    Str::format_i64(p0)
}

pub fn update_bytes(p0: Bytes, p1: u64, p2: u8) -> Option<Bytes> {
    Bytes::update(p0, p1, p2)
}

#[derive(Clone)]
pub enum Adt0 {
    C0(List<Bytes>, List<Adt1>, List<u64>, List<Adt6>, List<Adt7>),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(u64),
    C1(std::rc::Rc<Adt2>),
    C2(Bytes, List<Adt2>),
    C3(u64, u64),
    C4(Bytes, Adt3, u64, u64),
    C5(Bytes, Adt3, u64, u64),
    C6(Bytes, u64, u64, u64, bool),
    C7(Bytes),
    C8(List<u64>),
    C9(List<Adt4>, u64),
    C10(Bytes, Bytes, u64, u64),
}

#[derive(Clone)]
pub enum Adt2 {
    C0,
    C1(std::rc::Rc<Adt2>),
    C2(std::rc::Rc<Adt2>, std::rc::Rc<Adt2>),
    C3(std::rc::Rc<Adt2>, std::rc::Rc<Adt2>),
    C4(Bytes),
}

#[derive(Clone)]
pub enum Adt3 {
    C0,
    C1,
    C2,
    C3,
}

#[derive(Clone)]
pub enum Adt4 {
    C0(Bytes, std::rc::Rc<Adt5>),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(bool),
    C1(Bytes),
    C2(Bytes),
    C3(Bytes),
    C4(Bytes),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(bool),
    C1(bool, u64),
    C2(Bytes),
    C3(std::rc::Rc<Adt6>),
    C4(std::rc::Rc<Adt6>),
    C5,
    C6(std::rc::Rc<Adt6>, std::rc::Rc<Adt6>),
    C7(Bytes, std::rc::Rc<Adt6>, std::rc::Rc<Adt6>),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(u64, Bytes),
}

#[derive(Clone)]
pub enum Adt9 {
    C0(std::rc::Rc<Adt10>, List<Adt11>, List<u64>, List<Adt12>, List<Adt1>, u64, List<u64>, List<Bytes>, List<Adt13>, Option<Adt8>),
}

#[derive(Clone)]
pub enum Adt10 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Adt11 {
    C0(u64),
    C1(u64),
    C2,
    C3(u64),
    C4,
    C5(u64),
    C6,
    C7(u64),
    C8(u64),
    C9,
    C10(u64),
    C11,
    C12(u64),
    C13(u64),
    C14(u64),
    C15(u64),
    C16,
    C17,
    C18,
    C19,
}

#[derive(Clone)]
pub enum Adt12 {
    C0(u64, Bytes),
    C1(Bytes, bool),
    C2(Bytes, Bytes, u64),
    C3(List<Adt4>),
    C4(u64),
}

#[derive(Clone)]
pub enum Adt13 {
    C0(Bytes, u64),
}

#[derive(Clone)]
pub enum Adt14 {
    C0(std::rc::Rc<Adt9>, List<Adt15>, List<Adt7>, bool, bool),
}

#[derive(Clone)]
pub enum Adt15 {
    C0(std::rc::Rc<Adt6>, Option<Adt16>, Option<Adt16>, u64),
}

#[derive(Clone)]
pub enum Adt16 {
    C0(u64),
    C1(Bytes, u64),
}

#[derive(Clone)]
pub enum Adt17 {
    C0(List<Bytes>, std::rc::Rc<Adt10>, bool, Option<Adt8>),
}

#[derive(Clone)]
pub enum Adt18 {
    C0(u64, u64, u64, bool),
}

#[derive(Clone)]
pub enum Adt19 {
    C0(std::rc::Rc<Adt18>, std::rc::Rc<Adt10>),
}

#[derive(Clone)]
pub enum Adt20 {
    C0(u64, List<Bytes>, bool, Option<Adt8>),
}

#[derive(Clone)]
pub enum Adt21 {
    C0(Bytes, std::rc::Rc<Adt10>),
}

#[derive(Clone)]
pub enum Adt22 {
    C0(bool, List<Adt23>),
}

#[derive(Clone)]
pub enum Adt23 {
    C0(Bytes, std::rc::Rc<Adt6>),
}

#[derive(Clone)]
pub enum Adt24 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Adt25 {
    C0(u64, u64, Option<Result<u64, Adt8>>),
}

#[derive(Clone)]
pub enum Adt26 {
    C0(std::rc::Rc<Adt6>, List<Adt23>),
}

#[derive(Clone)]
pub enum Adt27 {
    C0(std::rc::Rc<Adt28>, u64, u64),
}

#[derive(Clone)]
pub enum Adt28 {
    C0,
    C1,
    C2,
    C3,
    C4,
    C5,
    C6,
    C7,
    C8,
    C9,
    C10,
    C11(Bytes),
    C12(Bytes),
}

#[derive(Clone)]
pub enum Adt29 {
    C0(u64, List<Adt27>, Option<Adt8>),
}

#[derive(Clone)]
pub enum Adt30 {
    C0(u64, u64, u64, List<Adt31>, std::rc::Rc<Adt6>, Option<Adt8>),
}

#[derive(Clone)]
pub enum Adt31 {
    C0(List<Adt6>),
    C1(Bytes, u64, List<(Bytes, Adt6)>),
}

#[derive(Clone)]
pub enum Adt32 {
    C0(std::rc::Rc<Adt2>, std::rc::Rc<Adt10>),
}

#[derive(Clone)]
pub enum Adt33 {
    C0(std::rc::Rc<Adt10>, List<Adt34>, List<Adt2>, Option<Adt8>),
}

#[derive(Clone)]
pub enum Adt34 {
    C0(u64),
    C1(u64),
    C2,
    C3,
    C4(u64, bool),
    C5(bool),
}

#[derive(Clone)]
pub enum Adt35 {
    C0(u64, std::rc::Rc<Adt10>),
}

#[derive(Clone)]
pub enum Adt36 {
    C0(List<Adt4>, std::rc::Rc<Adt10>, bool, Option<Adt8>),
}

#[derive(Clone)]
pub enum Adt37 {
    C0(u64, List<u64>),
}

#[derive(Clone)]
pub enum Adt38 {
    C0(List<Adt2>, std::rc::Rc<Adt10>),
}

#[derive(Clone)]
pub enum Adt39 {
    C0(List<Adt2>, std::rc::Rc<Adt10>, bool, Option<Adt8>),
}

#[derive(Clone)]
pub enum Adt40 {
    C0(u64, Option<u64>),
}

#[derive(Clone)]
pub enum Adt41 {
    C0(u64, List<Bytes>),
}

#[derive(Clone)]
pub enum Adt42 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Fn0 {
    F3(Bytes),
}

impl Fn0 {
    pub fn apply(&self, p0: Adt14) -> R<Option<Adt14>> {
        match self {
            Fn0::F3(k0) => f3(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn1 {
    F9,
    F159,
}

impl Fn1 {
    pub fn apply(&self, p0: List<Adt6>, p1: Adt6) -> List<Adt6> {
        match self {
            Fn1::F9 => f9(p0, p1),
            Fn1::F159 => f159(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn2 {
    F19(Bytes),
    F75(Bytes),
}

impl Fn2 {
    pub fn apply(&self, p0: Adt17) -> R<Option<Adt17>> {
        match self {
            Fn2::F19(k0) => f19(k0.clone(), p0),
            Fn2::F75(k0) => f75(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn3 {
    F24(List<Adt13>),
}

impl Fn3 {
    pub fn apply(&self, p0: Result<List<Adt6>, Adt8>, p1: Adt15) -> Result<List<Adt6>, Adt8> {
        match self {
            Fn3::F24(k0) => f24(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn4 {
    F26,
}

impl Fn4 {
    pub fn apply(&self, p0: List<Adt15>, p1: Adt15) -> List<Adt15> {
        match self {
            Fn4::F26 => f26(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn5 {
    F28,
}

impl Fn5 {
    pub fn apply(&self, p0: List<Adt1>, p1: Adt1) -> List<Adt1> {
        match self {
            Fn5::F28 => f28(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn6 {
    F30,
}

impl Fn6 {
    pub fn apply(&self, p0: List<u64>, p1: u64) -> List<u64> {
        match self {
            Fn6::F30 => f30(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn7 {
    F32,
}

impl Fn7 {
    pub fn apply(&self, p0: List<Adt7>, p1: Adt7) -> List<Adt7> {
        match self {
            Fn7::F32 => f32(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn8 {
    F48,
    F253,
}

impl Fn8 {
    pub fn apply(&self, p0: List<Bytes>, p1: Bytes) -> List<Bytes> {
        match self {
            Fn8::F48 => f48(p0, p1),
            Fn8::F253 => f253(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn9 {
    F56(Bytes),
    F61(Bytes),
    F62(Bytes),
    F109(Bytes),
    F168(u64, Bytes),
    F242(u64, Bytes),
    F304(Bytes),
    F305(Bytes),
    F309(Bytes),
    F324(Bytes),
    F336(u64, Bytes),
}

impl Fn9 {
    pub fn apply(&self, p0: u64) -> R<Option<u64>> {
        match self {
            Fn9::F56(k0) => f56(k0.clone(), p0),
            Fn9::F61(k0) => f61(k0.clone(), p0),
            Fn9::F62(k0) => f62(k0.clone(), p0),
            Fn9::F109(k0) => f109(k0.clone(), p0),
            Fn9::F168(k0, k1) => f168(*k0, k1.clone(), p0),
            Fn9::F242(k0, k1) => f242(*k0, k1.clone(), p0),
            Fn9::F304(k0) => f304(k0.clone(), p0),
            Fn9::F305(k0) => f305(k0.clone(), p0),
            Fn9::F309(k0) => f309(k0.clone(), p0),
            Fn9::F324(k0) => f324(k0.clone(), p0),
            Fn9::F336(k0, k1) => f336(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn10 {
    F78,
}

impl Fn10 {
    pub fn apply(&self, p0: List<Adt6>, p1: Bytes) -> List<Adt6> {
        match self {
            Fn10::F78 => f78(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn11 {
    F81(u64, Bytes),
}

impl Fn11 {
    pub fn apply(&self, p0: Adt20) -> R<Option<Adt20>> {
        match self {
            Fn11::F81(k0, k1) => f81(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn12 {
    F85(Bytes),
}

impl Fn12 {
    pub fn apply(&self, p0: bool, p1: Bytes) -> bool {
        match self {
            Fn12::F85(k0) => f85(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn13 {
    F90(Bytes),
}

impl Fn13 {
    pub fn apply(&self, p0: Adt9) -> R<Option<Adt9>> {
        match self {
            Fn13::F90(k0) => f90(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn14 {
    F94(Bytes),
}

impl Fn14 {
    pub fn apply(&self, p0: Option<u64>, p1: Adt13) -> Option<u64> {
        match self {
            Fn14::F94(k0) => f94(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn15 {
    F103(Bytes, std::rc::Rc<Adt6>),
}

impl Fn15 {
    pub fn apply(&self, p0: Adt22, p1: Adt23) -> Adt22 {
        match self {
            Fn15::F103(k0, k1) => f103(k0.clone(), (**k1).clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn16 {
    F106,
}

impl Fn16 {
    pub fn apply(&self, p0: Adt6, p1: Adt23) -> Adt6 {
        match self {
            Fn16::F106 => f106(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn17 {
    F112(Bytes),
}

impl Fn17 {
    pub fn apply(&self, p0: Adt24) -> R<Option<Adt24>> {
        match self {
            Fn17::F112(k0) => f112(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn18 {
    F116(u64, Bytes),
}

impl Fn18 {
    pub fn apply(&self, p0: (u64, Bytes)) -> Option<(u64, Bytes)> {
        match self {
            Fn18::F116(k0, k1) => f116(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn19 {
    F118,
}

impl Fn19 {
    pub fn apply(&self, p0: Bytes, p1: Bytes) -> Bytes {
        match self {
            Fn19::F118 => f118(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn20 {
    F120(u64, Bytes),
}

impl Fn20 {
    pub fn apply(&self, p0: Adt25) -> R<Option<Adt25>> {
        match self {
            Fn20::F120(k0, k1) => f120(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn21 {
    F124,
    F294,
}

impl Fn21 {
    pub fn apply(&self, p0: Adt6, p1: Adt6) -> Adt6 {
        match self {
            Fn21::F124 => f124(p0, p1),
            Fn21::F294 => f294(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn22 {
    F129,
}

impl Fn22 {
    pub fn apply(&self, p0: Adt26) -> Option<Adt26> {
        match self {
            Fn22::F129 => f129(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn23 {
    F153(u64, Bytes),
}

impl Fn23 {
    pub fn apply(&self, p0: Adt29) -> R<Option<Adt29>> {
        match self {
            Fn23::F153(k0, k1) => f153(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn24 {
    F161,
}

impl Fn24 {
    pub fn apply(&self, p0: List<Adt23>, p1: Adt23) -> List<Adt23> {
        match self {
            Fn24::F161 => f161(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn25 {
    F187,
}

impl Fn25 {
    pub fn apply(&self, p0: List<Adt27>, p1: Adt27) -> List<Adt27> {
        match self {
            Fn25::F187 => f187(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn26 {
    F189(u64, List<Adt27>),
}

impl Fn26 {
    pub fn apply(&self, p0: Adt30) -> R<Option<Adt30>> {
        match self {
            Fn26::F189(k0, k1) => f189(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn27 {
    F197(Bytes),
}

impl Fn27 {
    pub fn apply(&self, p0: Adt33) -> R<Option<Adt33>> {
        match self {
            Fn27::F197(k0) => f197(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn28 {
    F199(Bytes),
}

impl Fn28 {
    pub fn apply(&self, p0: Adt36) -> R<Option<Adt36>> {
        match self {
            Fn28::F199(k0) => f199(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn29 {
    F202(Bytes),
}

impl Fn29 {
    pub fn apply(&self, p0: Adt37) -> R<Option<Adt37>> {
        match self {
            Fn29::F202(k0) => f202(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn30 {
    F216,
}

impl Fn30 {
    pub fn apply(&self, p0: List<Adt4>, p1: Adt4) -> List<Adt4> {
        match self {
            Fn30::F216 => f216(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn31 {
    F219(u64, Bytes),
}

impl Fn31 {
    pub fn apply(&self, p0: Adt39) -> R<Option<Adt39>> {
        match self {
            Fn31::F219(k0, k1) => f219(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn32 {
    F234(u64, Bytes),
}

impl Fn32 {
    pub fn apply(&self, p0: Adt24) -> R<Adt24> {
        match self {
            Fn32::F234(k0, k1) => f234(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn33 {
    F237,
}

impl Fn33 {
    pub fn apply(&self, p0: List<Adt2>, p1: Adt2) -> List<Adt2> {
        match self {
            Fn33::F237 => f237(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn34 {
    F239(Bytes),
}

impl Fn34 {
    pub fn apply(&self, p0: Adt40, p1: Bytes) -> R<Adt40> {
        match self {
            Fn34::F239(k0) => f239(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn35 {
    F252,
}

impl Fn35 {
    pub fn apply(&self, p0: List<Bytes>) -> Option<List<Bytes>> {
        match self {
            Fn35::F252 => f252(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn36 {
    F268,
}

impl Fn36 {
    pub fn apply(&self, p0: Adt2) -> Adt2 {
        match self {
            Fn36::F268 => f268(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn37 {
    F281(Bytes),
}

impl Fn37 {
    pub fn apply(&self, p0: bool, p1: (Bytes, Adt6)) -> bool {
        match self {
            Fn37::F281(k0) => f281(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn38 {
    F283,
}

impl Fn38 {
    pub fn apply(&self, p0: (Option<Bytes>, List<Bytes>), p1: Bytes) -> (Option<Bytes>, List<Bytes>) {
        match self {
            Fn38::F283 => f283(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn39 {
    F296,
}

impl Fn39 {
    pub fn apply(&self, p0: Adt6, p1: (Bytes, Adt6)) -> Adt6 {
        match self {
            Fn39::F296 => f296(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn40 {
    F300,
}

impl Fn40 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt6)>>, p1: (Bytes, Adt6)) -> List<List<(Bytes, Adt6)>> {
        match self {
            Fn40::F300 => f300(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn41 {
    F302,
}

impl Fn41 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt6)>>) -> R<Option<List<List<(Bytes, Adt6)>>>> {
        match self {
            Fn41::F302 => f302(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn42 {
    F308(Bytes),
}

impl Fn42 {
    pub fn apply(&self, p0: (u64, u64)) -> R<Option<(u64, u64)>> {
        match self {
            Fn42::F308(k0) => f308(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn43 {
    F311(u64, Bytes),
}

impl Fn43 {
    pub fn apply(&self, p0: Adt41) -> R<Option<Adt41>> {
        match self {
            Fn43::F311(k0, k1) => f311(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn44 {
    F313,
}

impl Fn44 {
    pub fn apply(&self, p0: List<(Bytes, Adt6)>, p1: (Bytes, Adt6)) -> List<(Bytes, Adt6)> {
        match self {
            Fn44::F313 => f313(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn45 {
    F315,
}

impl Fn45 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt6)>>, p1: List<(Bytes, Adt6)>) -> List<List<(Bytes, Adt6)>> {
        match self {
            Fn45::F315 => f315(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn46 {
    F333,
}

impl Fn46 {
    pub fn apply(&self, p0: (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)) -> R<Option<(List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)>> {
        match self {
            Fn46::F333 => f333(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn47 {
    F339(u64),
}

impl Fn47 {
    pub fn apply(&self, p0: Adt42) -> R<Option<Adt42>> {
        match self {
            Fn47::F339(k0) => f339(*k0, p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn48 {
    F347,
}

impl Fn48 {
    pub fn apply(&self, p0: (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))) -> Option<(List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))> {
        match self {
            Fn48::F347 => f347(p0),
        }
    }
}

pub fn f0(v0: Bytes) -> R<Result<Adt0, Adt8>> {
    let m1 = f1(v0.clone())?;
    match m1 {
        Ok(v2) => {
            let v3: Adt9 = Adt9::C0(std::rc::Rc::new({
                let (_, h2) = v2;
                h2
            }), List::<Adt11>::nil(), List::<u64>::nil(), List::<Adt12>::nil(), List::<Adt1>::nil(), 0u64, List::<u64>::nil(), List::<Bytes>::nil(), List::<Adt13>::nil(), None::<Adt8>);
            let v4: Adt14 = {
                let (h3, _) = f2(Fn0::F3(v0.clone()), {
                    let a5 = {
                        let a4 = v0;
                        length_bytes(a4)
                    };
                    let a6 = 2u64;
                    nat_add(a5, a6)?
                }, Adt14::C0(std::rc::Rc::new(v3), List::<Adt15>::nil(), List::<Adt7>::nil(), false, false))?;
                h3
            };
            let v5: Adt9 = match v4.clone() {
                Adt14::C0(h7, _, _, _, _) => {
                    (*h7).clone()
                }
            };
            let m9 = match v5.clone() {
                Adt9::C0(_, _, _, _, _, _, _, _, _, h8) => {
                    h8
                }
            };
            match m9 {
                None => {
                    let m12 = f4(match v5.clone() {
                        Adt9::C0(_, _, _, _, _, _, _, _, h10, _) => {
                            h10
                        }
                    }, f5(match v4.clone() {
                        Adt14::C0(_, h11, _, _, _) => {
                            h11
                        }
                    }));
                    match m12 {
                        Ok(v8) => {
                            Ok(Ok::<Adt0, Adt8>(Adt0::C0({
                                let (h13, _) = v2;
                                h13
                            }, f6(match v5.clone() {
                                Adt9::C0(_, _, _, _, h14, _, _, _, _, _) => {
                                    h14
                                }
                            }), f7(match v5 {
                                Adt9::C0(_, _, _, _, _, _, h15, _, _, _) => {
                                    h15
                                }
                            }), f8(Fn1::F9, List::<Adt6>::nil(), v8), f10(match v4 {
                                Adt14::C0(_, _, h16, _, _) => {
                                    h16
                                }
                            }))))
                        }
                        Err(v7) => {
                            Ok(Err::<Adt0, Adt8>(v7))
                        }
                    }
                }
                Some(v6) => {
                    Ok(Err::<Adt0, Adt8>(v6))
                }
            }
        }
        Err(v1) => {
            Ok(Err::<Adt0, Adt8>(v1))
        }
    }
}

pub fn f1(v0: Bytes) -> R<Result<(List<Bytes>, Adt10), Adt8>> {
    let m17 = f11(v0.clone(), 0u64)?;
    match m17 {
        Ok(v2) => {
            if f12({
                let a19 = match v2.clone() {
                    Adt18::C0(h18, _, _, _) => {
                        h18
                    }
                };
                let a20 = 20u64;
                nat_eq(a19, a20)
            }, f13(f14(v0.clone(), v2.clone()), f15(Str::lit("imports")))) {
                let m21 = f16(v0.clone(), f17(v2), 4u64, f15(Str::lit("`[` after `imports`")))?;
                match m21 {
                    Ok(v4) => {
                        let v5: Adt17 = {
                            let (h22, _) = f18(Fn2::F19(v0.clone()), {
                                let a24 = {
                                    let a23 = v0.clone();
                                    length_bytes(a23)
                                };
                                let a25 = 2u64;
                                nat_add(a24, a25)?
                            }, Adt17::C0(List::<Bytes>::nil(), std::rc::Rc::new(match v4 {
                                Adt19::C0(_, h26) => {
                                    (*h26).clone()
                                }
                            }), false, None::<Adt8>))?;
                            h22
                        };
                        let m28 = match v5.clone() {
                            Adt17::C0(_, _, _, h27) => {
                                h27
                            }
                        };
                        match m28 {
                            None => {
                                let m30 = f16(v0, match v5.clone() {
                                    Adt17::C0(_, h29, _, _) => {
                                        (*h29).clone()
                                    }
                                }, 5u64, f15(Str::lit("`,` or `]`")))?;
                                match m30 {
                                    Ok(v8) => {
                                        Ok(Ok::<(List<Bytes>, Adt10), Adt8>((f20(match v5 {
                                            Adt17::C0(h31, _, _, _) => {
                                                h31
                                            }
                                        }), match v8 {
                                            Adt19::C0(_, h32) => {
                                                (*h32).clone()
                                            }
                                        })))
                                    }
                                    Err(v7) => {
                                        Ok(Err::<(List<Bytes>, Adt10), Adt8>(v7))
                                    }
                                }
                            }
                            Some(v6) => {
                                Ok(Err::<(List<Bytes>, Adt10), Adt8>(v6))
                            }
                        }
                    }
                    Err(v3) => {
                        Ok(Err::<(List<Bytes>, Adt10), Adt8>(v3))
                    }
                }
            } else {
                Ok(Err::<(List<Bytes>, Adt10), Adt8>(f21(match v2 {
                    Adt18::C0(_, h33, _, _) => {
                        h33
                    }
                }, f15(Str::lit("a core module begins with its `imports`")))))
            }
        }
        Err(v1) => {
            Ok(Err::<(List<Bytes>, Adt10), Adt8>(v1))
        }
    }
}

pub fn f2(v0: Fn0, p38: u64, p39: Adt14) -> R<(Adt14, bool)> {
    let m37 = (p38, p39);
    {
        let mut m37 = m37;
        loop {
            let step = {
                let (v1, v2) = m37;
                let m34 = v1;
                if m34 == 0 {
                    Err::<(u64, Adt14), R<(Adt14, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m34 - 1;
                    let m36 = {
                        let c35: Fn0 = v0.clone();
                        c35.apply(v2.clone())?
                    };
                    match m36 {
                        None => {
                            Err::<(u64, Adt14), R<(Adt14, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt14), R<(Adt14, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m37 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f3(v0: Bytes, v1: Adt14) -> R<Option<Adt14>> {
    f22(v0, v1)
}

pub fn f4(v0: List<Adt13>, v1: List<Adt15>) -> Result<List<Adt6>, Adt8> {
    f23(Fn3::F24(v0), Ok::<List<Adt6>, Adt8>(List::<Adt6>::nil()), v1)
}

pub fn f5(v0: List<Adt15>) -> List<Adt15> {
    f25(Fn4::F26, List::<Adt15>::nil(), v0)
}

pub fn f6(v0: List<Adt1>) -> List<Adt1> {
    f27(Fn5::F28, List::<Adt1>::nil(), v0)
}

pub fn f7(v0: List<u64>) -> List<u64> {
    f29(Fn6::F30, List::<u64>::nil(), v0)
}

pub fn f8(v0: Fn1, p43: List<Adt6>, p44: List<Adt6>) -> List<Adt6> {
    let m42 = (p43, p44);
    {
        let mut m42 = m42;
        loop {
            let step = {
                let (v1, v2) = m42;
                let m40 = v2;
                match m40.uncons() {
                    None => {
                        Err::<(List<Adt6>, List<Adt6>), List<Adt6>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt6>, List<Adt6>), List<Adt6>>(({
                            let c41: Fn1 = v0.clone();
                            c41.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m42 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f9(v0: List<Adt6>, v1: Adt6) -> List<Adt6> {
    List::cons(Adt6::C4(std::rc::Rc::new(v1)), v0)
}

pub fn f10(v0: List<Adt7>) -> List<Adt7> {
    f31(Fn7::F32, List::<Adt7>::nil(), v0)
}

pub fn f11(v0: Bytes, v1: u64) -> R<Result<Adt18, Adt8>> {
    let v2: u64 = f33(v0.clone(), v1)?;
    let v3: u64 = f34(v0.clone(), v2)?;
    let v4: bool = {
        let a45 = v2;
        let a46 = 0u64;
        if nat_eq(a45, a46) {
            true
        } else {
            let a49 = f34(v0.clone(), {
                let a47 = v2;
                let a48 = 1u64;
                nat_sub(a47, a48)
            })?;
            let a50 = 10u64;
            nat_eq(a49, a50)
        }
    };
    let v5: u64 = f34(v0.clone(), {
        let a51 = v2;
        let a52 = 1u64;
        nat_add(a51, a52)?
    })?;
    let a53 = v3;
    let a54 = 9u64;
    if if nat_eq(a53, a54) {
        true
    } else {
        let a55 = v3;
        let a56 = 13u64;
        nat_eq(a55, a56)
    } {
        Ok(f35(v2, f15(Str::lit("a tab or a carriage return is not part of the notation"))))
    } else {
        let a57 = v3;
        let a58 = 256u64;
        if nat_eq(a57, a58) {
            Ok(f36(21u64, v2, v2, v4))
        } else {
            let a59 = v3;
            let a60 = 40u64;
            if nat_eq(a59, a60) {
                Ok(f36(0u64, v2, {
                    let a61 = v2;
                    let a62 = 1u64;
                    nat_add(a61, a62)?
                }, v4))
            } else {
                let a63 = v3;
                let a64 = 41u64;
                if nat_eq(a63, a64) {
                    Ok(f36(1u64, v2, {
                        let a65 = v2;
                        let a66 = 1u64;
                        nat_add(a65, a66)?
                    }, v4))
                } else {
                    let a67 = v3;
                    let a68 = 123u64;
                    if nat_eq(a67, a68) {
                        Ok(f36(2u64, v2, {
                            let a69 = v2;
                            let a70 = 1u64;
                            nat_add(a69, a70)?
                        }, v4))
                    } else {
                        let a71 = v3;
                        let a72 = 125u64;
                        if nat_eq(a71, a72) {
                            Ok(f36(3u64, v2, {
                                let a73 = v2;
                                let a74 = 1u64;
                                nat_add(a73, a74)?
                            }, v4))
                        } else {
                            let a75 = v3;
                            let a76 = 91u64;
                            if nat_eq(a75, a76) {
                                Ok(f36(4u64, v2, {
                                    let a77 = v2;
                                    let a78 = 1u64;
                                    nat_add(a77, a78)?
                                }, v4))
                            } else {
                                let a79 = v3;
                                let a80 = 93u64;
                                if nat_eq(a79, a80) {
                                    Ok(f36(5u64, v2, {
                                        let a81 = v2;
                                        let a82 = 1u64;
                                        nat_add(a81, a82)?
                                    }, v4))
                                } else {
                                    let a83 = v3;
                                    let a84 = 44u64;
                                    if nat_eq(a83, a84) {
                                        Ok(f36(6u64, v2, {
                                            let a85 = v2;
                                            let a86 = 1u64;
                                            nat_add(a85, a86)?
                                        }, v4))
                                    } else {
                                        let a87 = v3;
                                        let a88 = 59u64;
                                        if nat_eq(a87, a88) {
                                            Ok(f36(9u64, v2, {
                                                let a89 = v2;
                                                let a90 = 1u64;
                                                nat_add(a89, a90)?
                                            }, v4))
                                        } else {
                                            let a91 = v3;
                                            let a92 = 43u64;
                                            if nat_eq(a91, a92) {
                                                Ok(f36(12u64, v2, {
                                                    let a93 = v2;
                                                    let a94 = 1u64;
                                                    nat_add(a93, a94)?
                                                }, v4))
                                            } else {
                                                let a95 = v3;
                                                let a96 = 58u64;
                                                if nat_eq(a95, a96) {
                                                    let a97 = v5;
                                                    let a98 = 61u64;
                                                    if nat_eq(a97, a98) {
                                                        Ok(f36(8u64, v2, {
                                                            let a99 = v2;
                                                            let a100 = 2u64;
                                                            nat_add(a99, a100)?
                                                        }, v4))
                                                    } else {
                                                        Ok(f36(7u64, v2, {
                                                            let a101 = v2;
                                                            let a102 = 1u64;
                                                            nat_add(a101, a102)?
                                                        }, v4))
                                                    }
                                                } else {
                                                    let a103 = v3;
                                                    let a104 = 45u64;
                                                    if nat_eq(a103, a104) {
                                                        let a105 = v5;
                                                        let a106 = 62u64;
                                                        if nat_eq(a105, a106) {
                                                            Ok(f36(10u64, v2, {
                                                                let a107 = v2;
                                                                let a108 = 2u64;
                                                                nat_add(a107, a108)?
                                                            }, v4))
                                                        } else {
                                                            Ok(f36(13u64, v2, {
                                                                let a109 = v2;
                                                                let a110 = 1u64;
                                                                nat_add(a109, a110)?
                                                            }, v4))
                                                        }
                                                    } else {
                                                        if f12({
                                                            let a111 = v3;
                                                            let a112 = 61u64;
                                                            nat_eq(a111, a112)
                                                        }, {
                                                            let a113 = v5;
                                                            let a114 = 62u64;
                                                            nat_eq(a113, a114)
                                                        }) {
                                                            Ok(f36(11u64, v2, {
                                                                let a115 = v2;
                                                                let a116 = 2u64;
                                                                nat_add(a115, a116)?
                                                            }, v4))
                                                        } else {
                                                            if f12({
                                                                let a117 = v3;
                                                                let a118 = 46u64;
                                                                nat_eq(a117, a118)
                                                            }, {
                                                                let a119 = v5;
                                                                let a120 = 123u64;
                                                                nat_eq(a119, a120)
                                                            }) {
                                                                Ok(f36(14u64, v2, {
                                                                    let a121 = v2;
                                                                    let a122 = 2u64;
                                                                    nat_add(a121, a122)?
                                                                }, v4))
                                                            } else {
                                                                let a123 = v3;
                                                                let a124 = 34u64;
                                                                if nat_eq(a123, a124) {
                                                                    let m125 = f37(v0, v2)?;
                                                                    match m125 {
                                                                        Ok(v6) => {
                                                                            Ok(f36(19u64, v2, v6, v4))
                                                                        }
                                                                        Err(v7) => {
                                                                            Ok(Err::<Adt18, Adt8>(v7))
                                                                        }
                                                                    }
                                                                } else {
                                                                    if f12({
                                                                        let a126 = v3;
                                                                        let a127 = 64u64;
                                                                        nat_eq(a126, a127)
                                                                    }, f38(v0.clone(), {
                                                                        let a128 = v2;
                                                                        let a129 = 1u64;
                                                                        nat_add(a128, a129)?
                                                                    })?) {
                                                                        Ok(f36(16u64, v2, f39(v0, {
                                                                            let a130 = v2;
                                                                            let a131 = 1u64;
                                                                            nat_add(a130, a131)?
                                                                        })?, v4))
                                                                    } else {
                                                                        let a132 = v3;
                                                                        let a133 = 64u64;
                                                                        if if nat_eq(a132, a133) {
                                                                            true
                                                                        } else {
                                                                            let a134 = v3;
                                                                            let a135 = 35u64;
                                                                            nat_eq(a134, a135)
                                                                        } {
                                                                            let v8: u64 = f40(v0.clone(), {
                                                                                let a136 = v2;
                                                                                let a137 = 1u64;
                                                                                nat_add(a136, a137)?
                                                                            })?;
                                                                            let a140 = v8;
                                                                            let a141 = {
                                                                                let a138 = v2;
                                                                                let a139 = 1u64;
                                                                                nat_add(a138, a139)?
                                                                            };
                                                                            if nat_eq(a140, a141) {
                                                                                Ok(f35(v2, f15(Str::lit("`@` and `#` are followed by a number or, after `@`, a name"))))
                                                                            } else {
                                                                                if f41(v0, v8)? {
                                                                                    Ok(f35(v8, f15(Str::lit("a number ends where its text does"))))
                                                                                } else {
                                                                                    Ok(f36({
                                                                                        let a142 = v3;
                                                                                        let a143 = 64u64;
                                                                                        if nat_eq(a142, a143) {
                                                                                            15u64
                                                                                        } else {
                                                                                            17u64
                                                                                        }
                                                                                    }, v2, v8, v4))
                                                                                }
                                                                            }
                                                                        } else {
                                                                            if f42(v3) {
                                                                                let v9: u64 = f40(v0.clone(), v2)?;
                                                                                if f41(v0, v9)? {
                                                                                    Ok(f35(v2, f15(Str::lit("a name does not begin with a digit; quote it"))))
                                                                                } else {
                                                                                    Ok(f36(18u64, v2, v9, v4))
                                                                                }
                                                                            } else {
                                                                                if f38(v0.clone(), v2)? {
                                                                                    let v10: u64 = f39(v0.clone(), v2)?;
                                                                                    Ok(f36(20u64, v2, if f12({
                                                                                        let a146 = f34(v0.clone(), {
                                                                                            let a144 = v10;
                                                                                            let a145 = 1u64;
                                                                                            nat_sub(a144, a145)
                                                                                        })?;
                                                                                        let a147 = 46u64;
                                                                                        nat_eq(a146, a147)
                                                                                    }, {
                                                                                        let a148 = f34(v0, v10)?;
                                                                                        let a149 = 123u64;
                                                                                        nat_eq(a148, a149)
                                                                                    }) {
                                                                                        let a150 = v10;
                                                                                        let a151 = 1u64;
                                                                                        nat_sub(a150, a151)
                                                                                    } else {
                                                                                        v10
                                                                                    }, v4))
                                                                                } else {
                                                                                    Ok(f35(v2, f43(f43(f15(Str::lit("unexpected `")), f44(v0, v2, f45(v3))), f15(Str::lit("`")))))
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f12(v0: bool, v1: bool) -> bool {
    if v0 {
        v1
    } else {
        false
    }
}

pub fn f13(v0: Bytes, v1: Bytes) -> bool {
    let a152 = v0;
    let a153 = v1;
    equal(a152, a153)
}

pub fn f14(v0: Bytes, v1: Adt18) -> Bytes {
    f44(v0, match v1.clone() {
        Adt18::C0(_, h154, _, _) => {
            h154
        }
    }, {
        let a157 = match v1.clone() {
            Adt18::C0(_, _, h155, _) => {
                h155
            }
        };
        let a158 = match v1 {
            Adt18::C0(_, h156, _, _) => {
                h156
            }
        };
        nat_sub(a157, a158)
    })
}

pub fn f15(v0: Str) -> Bytes {
    let a159 = v0;
    utf8_encode(a159)
}

pub fn f16(v0: Bytes, v1: Adt10, v2: u64, v3: Bytes) -> R<Result<Adt19, Adt8>> {
    let m161 = f11(v0, match v1 {
        Adt10::C0(h160, _) => {
            h160
        }
    })?;
    match m161 {
        Ok(v4) => {
            let a163 = match v4.clone() {
                Adt18::C0(h162, _, _, _) => {
                    h162
                }
            };
            let a164 = v2;
            if nat_eq(a163, a164) {
                Ok(Ok::<Adt19, Adt8>(Adt19::C0(std::rc::Rc::new(v4.clone()), std::rc::Rc::new(f17(v4)))))
            } else {
                Ok(Err::<Adt19, Adt8>(f21(match v4 {
                    Adt18::C0(_, h165, _, _) => {
                        h165
                    }
                }, f43(f15(Str::lit("expected ")), v3))))
            }
        }
        Err(v5) => {
            Ok(Err::<Adt19, Adt8>(v5))
        }
    }
}

pub fn f17(v0: Adt18) -> Adt10 {
    Adt10::C0(match v0.clone() {
        Adt18::C0(_, _, h166, _) => {
            h166
        }
    }, match v0 {
        Adt18::C0(_, _, h167, _) => {
            h167
        }
    })
}

pub fn f18(v0: Fn2, p172: u64, p173: Adt17) -> R<(Adt17, bool)> {
    let m171 = (p172, p173);
    {
        let mut m171 = m171;
        loop {
            let step = {
                let (v1, v2) = m171;
                let m168 = v1;
                if m168 == 0 {
                    Err::<(u64, Adt17), R<(Adt17, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m168 - 1;
                    let m170 = {
                        let c169: Fn2 = v0.clone();
                        c169.apply(v2.clone())?
                    };
                    match m170 {
                        None => {
                            Err::<(u64, Adt17), R<(Adt17, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt17), R<(Adt17, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m171 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f19(v0: Bytes, v1: Adt17) -> R<Option<Adt17>> {
    f46(v0, v1)
}

pub fn f20(v0: List<Bytes>) -> List<Bytes> {
    f47(Fn8::F48, List::<Bytes>::nil(), v0)
}

pub fn f21(v0: u64, v1: Bytes) -> Adt8 {
    Adt8::C0(v0, v1)
}

pub fn f22(v0: Bytes, v1: Adt14) -> R<Option<Adt14>> {
    let v2: Adt9 = match v1.clone() {
        Adt14::C0(h174, _, _, _, _) => {
            (*h174).clone()
        }
    };
    if if match v1.clone() {
        Adt14::C0(_, _, _, _, h175) => {
            h175
        }
    } {
        true
    } else {
        let m177 = match v2.clone() {
            Adt9::C0(_, _, _, _, _, _, _, _, _, h176) => {
                h176
            }
        };
        match m177 {
            None => {
                false
            }
            Some(_) => {
                true
            }
        }
    } {
        Ok(None::<Adt14>)
    } else {
        Ok(Some({
            let m181 = f11(v0.clone(), {
                let m180 = match v2.clone() {
                    Adt9::C0(h179, _, _, _, _, _, _, _, _, _) => {
                        (*h179).clone()
                    }
                };
                match m180 {
                    Adt10::C0(h178, _) => {
                        h178
                    }
                }
            })?;
            match m181 {
                Ok(v5) => {
                    let a183 = match v5.clone() {
                        Adt18::C0(h182, _, _, _) => {
                            h182
                        }
                    };
                    let a184 = 21u64;
                    if nat_eq(a183, a184) {
                        Adt14::C0(std::rc::Rc::new(v2), match v1.clone() {
                            Adt14::C0(_, h185, _, _, _) => {
                                h185
                            }
                        }, match v1.clone() {
                            Adt14::C0(_, _, h186, _, _) => {
                                h186
                            }
                        }, match v1 {
                            Adt14::C0(_, _, _, h187, _) => {
                                h187
                            }
                        }, true)
                    } else {
                        if !match v5.clone() {
                            Adt18::C0(_, _, _, h188) => {
                                h188
                            }
                        } {
                            f49(v1, f21(match v5 {
                                Adt18::C0(_, h189, _, _) => {
                                    h189
                                }
                            }, f15(Str::lit("a declaration or a node begins its line"))))
                        } else {
                            let a191 = match v5.clone() {
                                Adt18::C0(h190, _, _, _) => {
                                    h190
                                }
                            };
                            let a192 = 15u64;
                            if if nat_eq(a191, a192) {
                                true
                            } else {
                                let a194 = match v5.clone() {
                                    Adt18::C0(h193, _, _, _) => {
                                        h193
                                    }
                                };
                                let a195 = 16u64;
                                nat_eq(a194, a195)
                            } {
                                Adt14::C0(std::rc::Rc::new(f50(v0, v2)?), match v1.clone() {
                                    Adt14::C0(_, h196, _, _, _) => {
                                        h196
                                    }
                                }, match v1 {
                                    Adt14::C0(_, _, h197, _, _) => {
                                        h197
                                    }
                                }, true, false)
                            } else {
                                if match v1.clone() {
                                    Adt14::C0(_, _, _, h198, _) => {
                                        h198
                                    }
                                } {
                                    f49(v1, f21(match v5 {
                                        Adt18::C0(_, h199, _, _) => {
                                            h199
                                        }
                                    }, f15(Str::lit("the declarations come before the nodes"))))
                                } else {
                                    let m201 = f51(v0, match v2.clone() {
                                        Adt9::C0(h200, _, _, _, _, _, _, _, _, _) => {
                                            (*h200).clone()
                                        }
                                    })?;
                                    match m201 {
                                        Ok(v7) => {
                                            Adt14::C0(std::rc::Rc::new(f52(v2.clone(), {
                                                let (_, h202) = v7.clone();
                                                h202
                                            }, match v2 {
                                                Adt9::C0(_, h203, _, _, _, _, _, _, _, _) => {
                                                    h203
                                                }
                                            })), List::cons({
                                                let (h204, _) = v7;
                                                h204
                                            }, match v1.clone() {
                                                Adt14::C0(_, h205, _, _, _) => {
                                                    h205
                                                }
                                            }), List::cons(Adt7::C0(match v5 {
                                                Adt18::C0(_, h206, _, _) => {
                                                    h206
                                                }
                                            }, {
                                                let m209 = {
                                                    let (_, h208) = v7;
                                                    h208
                                                };
                                                match m209 {
                                                    Adt10::C0(_, h207) => {
                                                        h207
                                                    }
                                                }
                                            }), match v1 {
                                                Adt14::C0(_, _, h210, _, _) => {
                                                    h210
                                                }
                                            }), false, false)
                                        }
                                        Err(v6) => {
                                            f49(v1, v6)
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Err(v4) => {
                    f49(v1, v4)
                }
            }
        }))
    }
}

pub fn f23(v0: Fn3, p214: Result<List<Adt6>, Adt8>, p215: List<Adt15>) -> Result<List<Adt6>, Adt8> {
    let m213 = (p214, p215);
    {
        let mut m213 = m213;
        loop {
            let step = {
                let (v1, v2) = m213;
                let m211 = v2;
                match m211.uncons() {
                    None => {
                        Err::<(Result<List<Adt6>, Adt8>, List<Adt15>), Result<List<Adt6>, Adt8>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Result<List<Adt6>, Adt8>, List<Adt15>), Result<List<Adt6>, Adt8>>(({
                            let c212: Fn3 = v0.clone();
                            c212.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m213 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f24(v0: List<Adt13>, v1: Result<List<Adt6>, Adt8>, v2: Adt15) -> Result<List<Adt6>, Adt8> {
    let m216 = v1.clone();
    match m216 {
        Ok(v4) => {
            let m218 = f53(v0.clone(), match v2.clone() {
                Adt15::C0(_, h217, _, _) => {
                    h217
                }
            });
            match m218 {
                Ok(v6) => {
                    let m220 = f53(v0, match v2.clone() {
                        Adt15::C0(_, _, h219, _) => {
                            h219
                        }
                    });
                    match m220 {
                        Ok(v8) => {
                            Ok::<List<Adt6>, Adt8>(List::cons(f54(f54(match v2 {
                                Adt15::C0(h221, _, _, _) => {
                                    (*h221).clone()
                                }
                            }, f15(Str::lit("type")), v6), f15(Str::lit("value")), v8), v4))
                        }
                        Err(v7) => {
                            Err::<List<Adt6>, Adt8>(v7)
                        }
                    }
                }
                Err(v5) => {
                    Err::<List<Adt6>, Adt8>(v5)
                }
            }
        }
        Err(_) => {
            v1
        }
    }
}

pub fn f25(v0: Fn4, p225: List<Adt15>, p226: List<Adt15>) -> List<Adt15> {
    let m224 = (p225, p226);
    {
        let mut m224 = m224;
        loop {
            let step = {
                let (v1, v2) = m224;
                let m222 = v2;
                match m222.uncons() {
                    None => {
                        Err::<(List<Adt15>, List<Adt15>), List<Adt15>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt15>, List<Adt15>), List<Adt15>>(({
                            let c223: Fn4 = v0.clone();
                            c223.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m224 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f26(v0: List<Adt15>, v1: Adt15) -> List<Adt15> {
    List::cons(v1, v0)
}

pub fn f27(v0: Fn5, p230: List<Adt1>, p231: List<Adt1>) -> List<Adt1> {
    let m229 = (p230, p231);
    {
        let mut m229 = m229;
        loop {
            let step = {
                let (v1, v2) = m229;
                let m227 = v2;
                match m227.uncons() {
                    None => {
                        Err::<(List<Adt1>, List<Adt1>), List<Adt1>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt1>, List<Adt1>), List<Adt1>>(({
                            let c228: Fn5 = v0.clone();
                            c228.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m229 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f28(v0: List<Adt1>, v1: Adt1) -> List<Adt1> {
    List::cons(v1, v0)
}

pub fn f29(v0: Fn6, p235: List<u64>, p236: List<u64>) -> List<u64> {
    let m234 = (p235, p236);
    {
        let mut m234 = m234;
        loop {
            let step = {
                let (v1, v2) = m234;
                let m232 = v2;
                match m232.uncons() {
                    None => {
                        Err::<(List<u64>, List<u64>), List<u64>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<u64>, List<u64>), List<u64>>(({
                            let c233: Fn6 = v0.clone();
                            c233.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m234 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f30(v0: List<u64>, v1: u64) -> List<u64> {
    List::cons(v1, v0)
}

pub fn f31(v0: Fn7, p240: List<Adt7>, p241: List<Adt7>) -> List<Adt7> {
    let m239 = (p240, p241);
    {
        let mut m239 = m239;
        loop {
            let step = {
                let (v1, v2) = m239;
                let m237 = v2;
                match m237.uncons() {
                    None => {
                        Err::<(List<Adt7>, List<Adt7>), List<Adt7>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt7>, List<Adt7>), List<Adt7>>(({
                            let c238: Fn7 = v0.clone();
                            c238.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m239 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f32(v0: List<Adt7>, v1: Adt7) -> List<Adt7> {
    List::cons(v1, v0)
}

pub fn f33(v0: Bytes, v1: u64) -> R<u64> {
    let (h242, _) = f55(Fn9::F56(v0.clone()), {
        let a244 = {
            let a243 = v0;
            length_bytes(a243)
        };
        let a245 = 1u64;
        nat_add(a244, a245)?
    }, v1)?;
    Ok(h242)
}

pub fn f34(v0: Bytes, v1: u64) -> R<u64> {
    let m246 = f57(v0, v1);
    match m246 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a291 = {
                let a267 = {
                    let a255 = {
                        let a249 = {
                            let a247 = v3;
                            let a248 = 128u8;
                            fixed_u8::bit_and(a247, a248)
                        };
                        let a250 = 128u8;
                        if equal(a249, a250) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a256 = {
                        let a253 = {
                            let a251 = v3;
                            let a252 = 64u8;
                            fixed_u8::bit_and(a251, a252)
                        };
                        let a254 = 64u8;
                        if equal(a253, a254) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a255, a256)?
                };
                let a268 = {
                    let a265 = {
                        let a259 = {
                            let a257 = v3;
                            let a258 = 32u8;
                            fixed_u8::bit_and(a257, a258)
                        };
                        let a260 = 32u8;
                        if equal(a259, a260) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a266 = {
                        let a263 = {
                            let a261 = v3;
                            let a262 = 16u8;
                            fixed_u8::bit_and(a261, a262)
                        };
                        let a264 = 16u8;
                        if equal(a263, a264) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a265, a266)?
                };
                nat_add(a267, a268)?
            };
            let a292 = {
                let a289 = {
                    let a277 = {
                        let a271 = {
                            let a269 = v3;
                            let a270 = 8u8;
                            fixed_u8::bit_and(a269, a270)
                        };
                        let a272 = 8u8;
                        if equal(a271, a272) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a278 = {
                        let a275 = {
                            let a273 = v3;
                            let a274 = 4u8;
                            fixed_u8::bit_and(a273, a274)
                        };
                        let a276 = 4u8;
                        if equal(a275, a276) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a277, a278)?
                };
                let a290 = {
                    let a287 = {
                        let a281 = {
                            let a279 = v3;
                            let a280 = 2u8;
                            fixed_u8::bit_and(a279, a280)
                        };
                        let a282 = 2u8;
                        if equal(a281, a282) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a288 = {
                        let a285 = {
                            let a283 = v3;
                            let a284 = 1u8;
                            fixed_u8::bit_and(a283, a284)
                        };
                        let a286 = 1u8;
                        if equal(a285, a286) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a287, a288)?
                };
                nat_add(a289, a290)?
            };
            nat_add(a291, a292)
        }
    }
}

pub fn f35(v0: u64, v1: Bytes) -> Result<Adt18, Adt8> {
    Err::<Adt18, Adt8>(f21(v0, v1))
}

pub fn f36(v0: u64, v1: u64, v2: u64, v3: bool) -> Result<Adt18, Adt8> {
    Ok::<Adt18, Adt8>(Adt18::C0(v0, v1, v2, v3))
}

pub fn f37(v0: Bytes, v1: u64) -> R<Result<u64, Adt8>> {
    let v2: Adt20 = f58(v0.clone(), {
        let a293 = v0;
        length_bytes(a293)
    }, v1)?;
    let m295 = match v2.clone() {
        Adt20::C0(_, _, _, h294) => {
            h294
        }
    };
    match m295 {
        None => {
            if match v2.clone() {
                Adt20::C0(_, _, h296, _) => {
                    h296
                }
            } {
                Ok(Ok::<u64, Adt8>(match v2 {
                    Adt20::C0(h297, _, _, _) => {
                        h297
                    }
                }))
            } else {
                Ok(Err::<u64, Adt8>(f21(v1, f15(Str::lit("unterminated string")))))
            }
        }
        Some(v3) => {
            Ok(Err::<u64, Adt8>(v3))
        }
    }
}

pub fn f38(v0: Bytes, v1: u64) -> R<bool> {
    let v2: u64 = f34(v0.clone(), v1)?;
    let a298 = 256u64;
    let a299 = v2;
    if nat_le(a298, a299) {
        Ok(false)
    } else {
        if f59(v2) {
            Ok(true)
        } else {
            let a300 = v2;
            let a301 = 95u64;
            if nat_eq(a300, a301) {
                Ok(true)
            } else {
                Ok(f12({
                    let a302 = 128u64;
                    let a303 = v2;
                    nat_le(a302, a303)
                }, {
                    let a304 = f60(v0, v1)?;
                    let a305 = 0u64;
                    nat_eq(a304, a305)
                }))
            }
        }
    }
}

pub fn f39(v0: Bytes, v1: u64) -> R<u64> {
    let (h306, _) = f55(Fn9::F61(v0.clone()), {
        let a308 = {
            let a307 = v0;
            length_bytes(a307)
        };
        let a309 = 1u64;
        nat_add(a308, a309)?
    }, v1)?;
    Ok(h306)
}

pub fn f40(v0: Bytes, v1: u64) -> R<u64> {
    let (h310, _) = f55(Fn9::F62(v0.clone()), {
        let a312 = {
            let a311 = v0;
            length_bytes(a311)
        };
        let a313 = 1u64;
        nat_add(a312, a313)?
    }, v1)?;
    Ok(h310)
}

pub fn f41(v0: Bytes, v1: u64) -> R<bool> {
    let v2: u64 = f34(v0.clone(), v1)?;
    let a314 = 256u64;
    let a315 = v2;
    if nat_le(a314, a315) {
        Ok(false)
    } else {
        if if f59(v2) {
            true
        } else {
            f42(v2)
        } {
            Ok(true)
        } else {
            if f63(f44(v0.clone(), v1, 1u64), List::cons(f15(Str::lit("_")), List::cons(f15(Str::lit("'")), List::cons(f15(Str::lit("!")), List::cons(f15(Str::lit("?")), List::cons(f15(Str::lit(".")), List::cons(f15(Str::lit("@")), List::cons(f15(Str::lit("#")), List::<Bytes>::nil())))))))) {
                Ok(true)
            } else {
                let a316 = v2;
                let a317 = 128u64;
                if nat_lt(a316, a317) {
                    Ok(false)
                } else {
                    let a318 = f60(v0, v1)?;
                    let a319 = 0u64;
                    Ok(nat_eq(a318, a319))
                }
            }
        }
    }
}

pub fn f42(v0: u64) -> bool {
    f12({
        let a320 = 48u64;
        let a321 = v0;
        nat_le(a320, a321)
    }, {
        let a322 = v0;
        let a323 = 57u64;
        nat_le(a322, a323)
    })
}

pub fn f43(v0: Bytes, v1: Bytes) -> Bytes {
    let a324 = v0;
    let a325 = v1;
    append_bytes(a324, a325)
}

pub fn f44(v0: Bytes, v1: u64, v2: u64) -> Bytes {
    let m329 = {
        let a326 = v0;
        let a327 = v1;
        let a328 = v2;
        slice_bytes(a326, a327, a328)
    };
    match m329 {
        None => {
            Bytes::lit(&[])
        }
        Some(v3) => {
            v3
        }
    }
}

pub fn f45(v0: u64) -> u64 {
    let a330 = v0;
    let a331 = 128u64;
    if nat_lt(a330, a331) {
        1u64
    } else {
        let a332 = v0;
        let a333 = 224u64;
        if nat_lt(a332, a333) {
            2u64
        } else {
            let a334 = v0;
            let a335 = 240u64;
            if nat_lt(a334, a335) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f46(v0: Bytes, v1: Adt17) -> R<Option<Adt17>> {
    f64(v0, v1, f15(Str::lit("a module name")), true)
}

pub fn f47(v0: Fn8, p339: List<Bytes>, p340: List<Bytes>) -> List<Bytes> {
    let m338 = (p339, p340);
    {
        let mut m338 = m338;
        loop {
            let step = {
                let (v1, v2) = m338;
                let m336 = v2;
                match m336.uncons() {
                    None => {
                        Err::<(List<Bytes>, List<Bytes>), List<Bytes>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Bytes>, List<Bytes>), List<Bytes>>(({
                            let c337: Fn8 = v0.clone();
                            c337.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m338 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f48(v0: List<Bytes>, v1: Bytes) -> List<Bytes> {
    List::cons(v1, v0)
}

pub fn f49(v0: Adt14, v1: Adt8) -> Adt14 {
    Adt14::C0(std::rc::Rc::new(f65(match v0.clone() {
        Adt14::C0(h341, _, _, _, _) => {
            (*h341).clone()
        }
    }, v1)), match v0.clone() {
        Adt14::C0(_, h342, _, _, _) => {
            h342
        }
    }, match v0.clone() {
        Adt14::C0(_, _, h343, _, _) => {
            h343
        }
    }, match v0 {
        Adt14::C0(_, _, _, h344, _) => {
            h344
        }
    }, true)
}

pub fn f50(v0: Bytes, v1: Adt9) -> R<Adt9> {
    let m348 = f11(v0.clone(), {
        let m347 = match v1.clone() {
            Adt9::C0(h346, _, _, _, _, _, _, _, _, _) => {
                (*h346).clone()
            }
        };
        match m347 {
            Adt10::C0(h345, _) => {
                h345
            }
        }
    })?;
    match m348 {
        Ok(v3) => {
            let v4: bool = {
                let a350 = match v3.clone() {
                    Adt18::C0(h349, _, _, _) => {
                        h349
                    }
                };
                let a351 = 15u64;
                nat_eq(a350, a351)
            };
            let v5: u64 = if f66(v0.clone(), v3.clone())? {
                0u64
            } else {
                f67(v0.clone(), v3.clone())?
            };
            let v6: Bytes = f44(v0.clone(), {
                let a353 = match v3.clone() {
                    Adt18::C0(_, h352, _, _) => {
                        h352
                    }
                };
                let a354 = 1u64;
                nat_add(a353, a354)?
            }, {
                let a359 = {
                    let a357 = match v3.clone() {
                        Adt18::C0(_, _, h355, _) => {
                            h355
                        }
                    };
                    let a358 = match v3.clone() {
                        Adt18::C0(_, h356, _, _) => {
                            h356
                        }
                    };
                    nat_sub(a357, a358)
                };
                let a360 = 1u64;
                nat_sub(a359, a360)
            });
            if f12(v4, f66(v0.clone(), v3.clone())?) {
                Ok(f65(v1, f21(match v3 {
                    Adt18::C0(_, h361, _, _) => {
                        h361
                    }
                }, f15(Str::lit("the number is too large")))))
            } else {
                let m362 = f16(v0.clone(), f17(v3.clone()), 8u64, f15(Str::lit("`:=` after the label")))?;
                match m362 {
                    Ok(v8) => {
                        let v9: u64 = match v1.clone() {
                            Adt9::C0(_, _, _, _, _, h363, _, _, _, _) => {
                                h363
                            }
                        };
                        let v10: Adt9 = f68(v0.clone(), f52(v1, match v8 {
                            Adt19::C0(_, h364) => {
                                (*h364).clone()
                            }
                        }, List::<Adt11>::nil()))?;
                        let m366 = match v10.clone() {
                            Adt9::C0(_, _, _, _, _, _, _, _, _, h365) => {
                                h365
                            }
                        };
                        match m366 {
                            None => {
                                let v12: u64 = f69(match v10.clone() {
                                    Adt9::C0(_, _, h367, _, _, _, _, _, _, _) => {
                                        h367
                                    }
                                });
                                let v13: Adt9 = f70(v10.clone(), match v10.clone() {
                                    Adt9::C0(h368, _, _, _, _, _, _, _, _, _) => {
                                        (*h368).clone()
                                    }
                                }, List::<Adt11>::nil(), f71(match v10.clone() {
                                    Adt9::C0(_, _, h369, _, _, _, _, _, _, _) => {
                                        h369
                                    }
                                }), match v10.clone() {
                                    Adt9::C0(_, _, _, h370, _, _, _, _, _, _) => {
                                        h370
                                    }
                                }, match v10.clone() {
                                    Adt9::C0(_, _, _, _, _, _, _, h371, _, _) => {
                                        h371
                                    }
                                });
                                let a372 = v12;
                                let a373 = v9;
                                if nat_lt(a372, a373) {
                                    Ok(f65(v13, f21(match v3 {
                                        Adt18::C0(_, h374, _, _) => {
                                            h374
                                        }
                                    }, f15(Str::lit("a statement defines a node, not another name for one")))))
                                } else {
                                    let a378 = {
                                        let a375 = v12;
                                        let a376 = 1u64;
                                        nat_add(a375, a376)?
                                    };
                                    let a379 = match v10.clone() {
                                        Adt9::C0(_, _, _, _, _, h377, _, _, _, _) => {
                                            h377
                                        }
                                    };
                                    if !nat_eq(a378, a379) {
                                        Ok(f65(v13, f21(match v3 {
                                            Adt18::C0(_, h380, _, _) => {
                                                h380
                                            }
                                        }, f15(Str::lit("a statement defines the node its term ends with")))))
                                    } else {
                                        if f12(v4, {
                                            let a381 = v5;
                                            let a382 = v12;
                                            !nat_eq(a381, a382)
                                        }) {
                                            Ok(f65(v13, f21(match v3 {
                                                Adt18::C0(_, h383, _, _) => {
                                                    h383
                                                }
                                            }, f43(f43(f43(f43(f15(Str::lit("this statement defines node ")), f72(v12)), f15(Str::lit(", not node "))), f72(v5)), f15(Str::lit(": the label is the number of the node"))))))
                                        } else {
                                            if if v4 {
                                                false
                                            } else {
                                                let m385 = f73(match v10 {
                                                    Adt9::C0(_, _, _, _, _, _, _, _, h384, _) => {
                                                        h384
                                                    }
                                                }, v6.clone());
                                                match m385 {
                                                    None => {
                                                        false
                                                    }
                                                    Some(_) => {
                                                        true
                                                    }
                                                }
                                            } {
                                                Ok(f65(v13, f21(match v3 {
                                                    Adt18::C0(_, h386, _, _) => {
                                                        h386
                                                    }
                                                }, f43(f43(f15(Str::lit("`@")), v6), f15(Str::lit("` names two statements"))))))
                                            } else {
                                                let v15: Adt9 = if v4 {
                                                    v13
                                                } else {
                                                    Adt9::C0(std::rc::Rc::new(match v13.clone() {
                                                        Adt9::C0(h387, _, _, _, _, _, _, _, _, _) => {
                                                            (*h387).clone()
                                                        }
                                                    }), match v13.clone() {
                                                        Adt9::C0(_, h388, _, _, _, _, _, _, _, _) => {
                                                            h388
                                                        }
                                                    }, match v13.clone() {
                                                        Adt9::C0(_, _, h389, _, _, _, _, _, _, _) => {
                                                            h389
                                                        }
                                                    }, match v13.clone() {
                                                        Adt9::C0(_, _, _, h390, _, _, _, _, _, _) => {
                                                            h390
                                                        }
                                                    }, match v13.clone() {
                                                        Adt9::C0(_, _, _, _, h391, _, _, _, _, _) => {
                                                            h391
                                                        }
                                                    }, match v13.clone() {
                                                        Adt9::C0(_, _, _, _, _, h392, _, _, _, _) => {
                                                            h392
                                                        }
                                                    }, match v13.clone() {
                                                        Adt9::C0(_, _, _, _, _, _, h393, _, _, _) => {
                                                            h393
                                                        }
                                                    }, match v13.clone() {
                                                        Adt9::C0(_, _, _, _, _, _, _, h394, _, _) => {
                                                            h394
                                                        }
                                                    }, List::cons(Adt13::C0(v6, v12), match v13.clone() {
                                                        Adt9::C0(_, _, _, _, _, _, _, _, h395, _) => {
                                                            h395
                                                        }
                                                    }), match v13 {
                                                        Adt9::C0(_, _, _, _, _, _, _, _, _, h396) => {
                                                            h396
                                                        }
                                                    })
                                                };
                                                let m400 = f11(v0, {
                                                    let m399 = match v15.clone() {
                                                        Adt9::C0(h398, _, _, _, _, _, _, _, _, _) => {
                                                            (*h398).clone()
                                                        }
                                                    };
                                                    match m399 {
                                                        Adt10::C0(h397, _) => {
                                                            h397
                                                        }
                                                    }
                                                })?;
                                                match m400 {
                                                    Ok(v17) => {
                                                        if f12({
                                                            let a402 = match v17.clone() {
                                                                Adt18::C0(h401, _, _, _) => {
                                                                    h401
                                                                }
                                                            };
                                                            let a403 = 21u64;
                                                            !nat_eq(a402, a403)
                                                        }, !match v17.clone() {
                                                            Adt18::C0(_, _, _, h404) => {
                                                                h404
                                                            }
                                                        }) {
                                                            Ok(f65(v15, f21(match v17 {
                                                                Adt18::C0(_, h405, _, _) => {
                                                                    h405
                                                                }
                                                            }, f15(Str::lit("a statement ends at the end of its line")))))
                                                        } else {
                                                            Ok(v15)
                                                        }
                                                    }
                                                    Err(v16) => {
                                                        Ok(f65(v15, v16))
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            Some(_) => {
                                Ok(v10)
                            }
                        }
                    }
                    Err(v7) => {
                        Ok(f65(v1, v7))
                    }
                }
            }
        }
        Err(v2) => {
            Ok(f65(v1, v2))
        }
    }
}

pub fn f51(v0: Bytes, v1: Adt10) -> R<Result<(Adt15, Adt10), Adt8>> {
    let m407 = f11(v0.clone(), match v1 {
        Adt10::C0(h406, _) => {
            h406
        }
    })?;
    match m407 {
        Ok(v3) => {
            let v4: Bytes = f14(v0.clone(), v3.clone());
            if f63(v4.clone(), List::cons(f15(Str::lit("abbrev")), List::cons(f15(Str::lit("definition")), List::cons(f15(Str::lit("theorem")), List::cons(f15(Str::lit("inductive")), List::cons(f15(Str::lit("constructor")), List::cons(f15(Str::lit("recursor")), List::<Bytes>::nil()))))))) {
                let m408 = f74(v0.clone(), f17(v3.clone()), f15(Str::lit("the declaration's name")))?;
                match m408 {
                    Ok(v6) => {
                        let m412 = f11(v0.clone(), {
                            let m411 = match v6.clone() {
                                Adt21::C0(_, h410) => {
                                    (*h410).clone()
                                }
                            };
                            match m411 {
                                Adt10::C0(h409, _) => {
                                    h409
                                }
                            }
                        })?;
                        match m412 {
                            Ok(v8) => {
                                let a414 = match v8.clone() {
                                    Adt18::C0(h413, _, _, _) => {
                                        h413
                                    }
                                };
                                let a415 = 14u64;
                                if nat_eq(a414, a415) {
                                    let v9: Adt17 = {
                                        let (h416, _) = f18(Fn2::F75(v0.clone()), {
                                            let a418 = {
                                                let a417 = v0.clone();
                                                length_bytes(a417)
                                            };
                                            let a419 = 2u64;
                                            nat_add(a418, a419)?
                                        }, Adt17::C0(List::<Bytes>::nil(), std::rc::Rc::new(f17(v8)), false, None::<Adt8>))?;
                                        h416
                                    };
                                    let m421 = match v9.clone() {
                                        Adt17::C0(_, _, _, h420) => {
                                            h420
                                        }
                                    };
                                    match m421 {
                                        None => {
                                            let m423 = f16(v0.clone(), match v9.clone() {
                                                Adt17::C0(_, h422, _, _) => {
                                                    (*h422).clone()
                                                }
                                            }, 3u64, f15(Str::lit("`}` after the universe parameters")))?;
                                            match m423 {
                                                Ok(v12) => {
                                                    f76(v0, v4, match v6 {
                                                        Adt21::C0(h424, _) => {
                                                            h424
                                                        }
                                                    }, f77(Fn10::F78, List::<Adt6>::nil(), match v9 {
                                                        Adt17::C0(h425, _, _, _) => {
                                                            h425
                                                        }
                                                    }), match v12 {
                                                        Adt19::C0(_, h426) => {
                                                            (*h426).clone()
                                                        }
                                                    }, match v3 {
                                                        Adt18::C0(_, h427, _, _) => {
                                                            h427
                                                        }
                                                    })
                                                }
                                                Err(v11) => {
                                                    Ok(Err::<(Adt15, Adt10), Adt8>(v11))
                                                }
                                            }
                                        }
                                        Some(v10) => {
                                            Ok(Err::<(Adt15, Adt10), Adt8>(v10))
                                        }
                                    }
                                } else {
                                    f76(v0, v4, match v6.clone() {
                                        Adt21::C0(h428, _) => {
                                            h428
                                        }
                                    }, List::<Adt6>::nil(), match v6 {
                                        Adt21::C0(_, h429) => {
                                            (*h429).clone()
                                        }
                                    }, match v3 {
                                        Adt18::C0(_, h430, _, _) => {
                                            h430
                                        }
                                    })
                                }
                            }
                            Err(v7) => {
                                Ok(Err::<(Adt15, Adt10), Adt8>(v7))
                            }
                        }
                    }
                    Err(v5) => {
                        Ok(Err::<(Adt15, Adt10), Adt8>(v5))
                    }
                }
            } else {
                Ok(Err::<(Adt15, Adt10), Adt8>(f21(match v3 {
                    Adt18::C0(_, h431, _, _) => {
                        h431
                    }
                }, f43(f43(f15(Str::lit("`")), v4), f15(Str::lit("` does not begin a declaration or a node"))))))
            }
        }
        Err(v2) => {
            Ok(Err::<(Adt15, Adt10), Adt8>(v2))
        }
    }
}

pub fn f52(v0: Adt9, v1: Adt10, v2: List<Adt11>) -> Adt9 {
    f70(v0.clone(), v1, v2, match v0.clone() {
        Adt9::C0(_, _, h432, _, _, _, _, _, _, _) => {
            h432
        }
    }, match v0.clone() {
        Adt9::C0(_, _, _, h433, _, _, _, _, _, _) => {
            h433
        }
    }, match v0 {
        Adt9::C0(_, _, _, _, _, _, _, h434, _, _) => {
            h434
        }
    })
}

pub fn f53(v0: List<Adt13>, v1: Option<Adt16>) -> Result<Option<u64>, Adt8> {
    let m435 = v1;
    match m435 {
        None => {
            Ok::<Option<u64>, Adt8>(None::<u64>)
        }
        Some(v2) => {
            let m436 = v2;
            match m436 {
                Adt16::C0(v3) => {
                    Ok::<Option<u64>, Adt8>(Some(v3))
                }
                Adt16::C1(v4, v5) => {
                    let m437 = f73(v0, v4.clone());
                    match m437 {
                        None => {
                            Err::<Option<u64>, Adt8>(f21(v5, f43(f43(f15(Str::lit("no statement is named `@")), v4), f15(Str::lit("`")))))
                        }
                        Some(v6) => {
                            Ok::<Option<u64>, Adt8>(Some(v6))
                        }
                    }
                }
            }
        }
    }
}

pub fn f54(v0: Adt6, v1: Bytes, v2: Option<u64>) -> Adt6 {
    let m438 = v2;
    match m438 {
        None => {
            v0
        }
        Some(v3) => {
            f79(v0, v1, Adt6::C1(false, v3))
        }
    }
}

pub fn f55(v0: Fn9, p443: u64, p444: u64) -> R<(u64, bool)> {
    let m442 = (p443, p444);
    {
        let mut m442 = m442;
        loop {
            let step = {
                let (v1, v2) = m442;
                let m439 = v1;
                if m439 == 0 {
                    Err::<(u64, u64), R<(u64, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m439 - 1;
                    let m441 = {
                        let c440: Fn9 = v0.clone();
                        c440.apply(v2)?
                    };
                    match m441 {
                        None => {
                            Err::<(u64, u64), R<(u64, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, u64), R<(u64, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m442 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f56(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let v2: u64 = f34(v0, v1)?;
    let a445 = v2;
    let a446 = 32u64;
    if if nat_eq(a445, a446) {
        true
    } else {
        let a447 = v2;
        let a448 = 10u64;
        nat_eq(a447, a448)
    } {
        Ok(Some({
            let a449 = v1;
            let a450 = 1u64;
            nat_add(a449, a450)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f57(v0: Bytes, v1: u64) -> Option<u8> {
    let a451 = v0;
    let a452 = v1;
    index_bytes(a451, a452)
}

pub fn f58(v0: Bytes, v1: u64, v2: u64) -> R<Adt20> {
    let (h453, _) = f80(Fn11::F81(v1, v0), {
        let a456 = {
            let a454 = v1;
            let a455 = v2;
            nat_sub(a454, a455)
        };
        let a457 = 1u64;
        nat_add(a456, a457)?
    }, Adt20::C0({
        let a458 = v2;
        let a459 = 1u64;
        nat_add(a458, a459)?
    }, List::<Bytes>::nil(), false, None::<Adt8>))?;
    Ok(h453)
}

pub fn f59(v0: u64) -> bool {
    if f12({
        let a460 = 65u64;
        let a461 = v0;
        nat_le(a460, a461)
    }, {
        let a462 = v0;
        let a463 = 90u64;
        nat_le(a462, a463)
    }) {
        true
    } else {
        f12({
            let a464 = 97u64;
            let a465 = v0;
            nat_le(a464, a465)
        }, {
            let a466 = v0;
            let a467 = 122u64;
            nat_le(a466, a467)
        })
    }
}

pub fn f60(v0: Bytes, v1: u64) -> R<u64> {
    if if f82(v0.clone(), v1, 9u8, 13u8) {
        true
    } else {
        f83(v0.clone(), v1, 32u8)
    } {
        Ok(1u64)
    } else {
        if f83(v0.clone(), v1, 194u8) {
            if if f83(v0.clone(), {
                let a468 = v1;
                let a469 = 1u64;
                nat_add(a468, a469)?
            }, 133u8) {
                true
            } else {
                f83(v0, {
                    let a470 = v1;
                    let a471 = 1u64;
                    nat_add(a470, a471)?
                }, 160u8)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            if f83(v0.clone(), v1, 225u8) {
                if if f83(v0.clone(), {
                    let a472 = v1;
                    let a473 = 1u64;
                    nat_add(a472, a473)?
                }, 154u8) {
                    f83(v0, {
                        let a474 = v1;
                        let a475 = 2u64;
                        nat_add(a474, a475)?
                    }, 128u8)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                if f83(v0.clone(), v1, 226u8) {
                    if f83(v0.clone(), {
                        let a476 = v1;
                        let a477 = 1u64;
                        nat_add(a476, a477)?
                    }, 128u8) {
                        if if f82(v0.clone(), {
                            let a478 = v1;
                            let a479 = 2u64;
                            nat_add(a478, a479)?
                        }, 128u8, 138u8) {
                            true
                        } else {
                            if f83(v0.clone(), {
                                let a480 = v1;
                                let a481 = 2u64;
                                nat_add(a480, a481)?
                            }, 168u8) {
                                true
                            } else {
                                if f83(v0.clone(), {
                                    let a482 = v1;
                                    let a483 = 2u64;
                                    nat_add(a482, a483)?
                                }, 169u8) {
                                    true
                                } else {
                                    f83(v0, {
                                        let a484 = v1;
                                        let a485 = 2u64;
                                        nat_add(a484, a485)?
                                    }, 175u8)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        if if f83(v0.clone(), {
                            let a486 = v1;
                            let a487 = 1u64;
                            nat_add(a486, a487)?
                        }, 129u8) {
                            f83(v0, {
                                let a488 = v1;
                                let a489 = 2u64;
                                nat_add(a488, a489)?
                            }, 159u8)
                        } else {
                            false
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    }
                } else {
                    if f83(v0.clone(), v1, 227u8) {
                        if if f83(v0.clone(), {
                            let a490 = v1;
                            let a491 = 1u64;
                            nat_add(a490, a491)?
                        }, 128u8) {
                            f83(v0, {
                                let a492 = v1;
                                let a493 = 2u64;
                                nat_add(a492, a493)?
                            }, 128u8)
                        } else {
                            false
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        Ok(0u64)
                    }
                }
            }
        }
    }
}

pub fn f61(v0: Bytes, v1: u64) -> R<Option<u64>> {
    if f41(v0.clone(), v1)? {
        Ok(Some({
            let a494 = v1;
            let a495 = f45(f34(v0, v1)?);
            nat_add(a494, a495)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f62(v0: Bytes, v1: u64) -> R<Option<u64>> {
    if f42(f34(v0, v1)?) {
        Ok(Some({
            let a496 = v1;
            let a497 = 1u64;
            nat_add(a496, a497)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f63(v0: Bytes, v1: List<Bytes>) -> bool {
    f84(Fn12::F85(v0), false, v1)
}

pub fn f64(v0: Bytes, v1: Adt17, v2: Bytes, v3: bool) -> R<Option<Adt17>> {
    if match v1.clone() {
        Adt17::C0(_, _, h498, _) => {
            h498
        }
    } {
        Ok(None::<Adt17>)
    } else {
        Ok(Some({
            let m502 = f11(v0.clone(), {
                let m501 = match v1.clone() {
                    Adt17::C0(_, h500, _, _) => {
                        (*h500).clone()
                    }
                };
                match m501 {
                    Adt10::C0(h499, _) => {
                        h499
                    }
                }
            })?;
            match m502 {
                Ok(v5) => {
                    if f12(v3, {
                        let a504 = match v5 {
                            Adt18::C0(h503, _, _, _) => {
                                h503
                            }
                        };
                        let a505 = 5u64;
                        nat_eq(a504, a505)
                    }) {
                        Adt17::C0(match v1.clone() {
                            Adt17::C0(h506, _, _, _) => {
                                h506
                            }
                        }, std::rc::Rc::new(match v1 {
                            Adt17::C0(_, h507, _, _) => {
                                (*h507).clone()
                            }
                        }), true, None::<Adt8>)
                    } else {
                        let m509 = f74(v0.clone(), match v1.clone() {
                            Adt17::C0(_, h508, _, _) => {
                                (*h508).clone()
                            }
                        }, v2)?;
                        match m509 {
                            Ok(v7) => {
                                let m513 = f11(v0, {
                                    let m512 = match v7.clone() {
                                        Adt21::C0(_, h511) => {
                                            (*h511).clone()
                                        }
                                    };
                                    match m512 {
                                        Adt10::C0(h510, _) => {
                                            h510
                                        }
                                    }
                                })?;
                                match m513 {
                                    Ok(v9) => {
                                        let a515 = match v9.clone() {
                                            Adt18::C0(h514, _, _, _) => {
                                                h514
                                            }
                                        };
                                        let a516 = 6u64;
                                        if nat_eq(a515, a516) {
                                            Adt17::C0(List::cons(match v7 {
                                                Adt21::C0(h517, _) => {
                                                    h517
                                                }
                                            }, match v1 {
                                                Adt17::C0(h518, _, _, _) => {
                                                    h518
                                                }
                                            }), std::rc::Rc::new(f17(v9)), false, None::<Adt8>)
                                        } else {
                                            Adt17::C0(List::cons(match v7.clone() {
                                                Adt21::C0(h519, _) => {
                                                    h519
                                                }
                                            }, match v1 {
                                                Adt17::C0(h520, _, _, _) => {
                                                    h520
                                                }
                                            }), std::rc::Rc::new(match v7 {
                                                Adt21::C0(_, h521) => {
                                                    (*h521).clone()
                                                }
                                            }), true, None::<Adt8>)
                                        }
                                    }
                                    Err(v8) => {
                                        f86(v1, v8)
                                    }
                                }
                            }
                            Err(v6) => {
                                f86(v1, v6)
                            }
                        }
                    }
                }
                Err(v4) => {
                    f86(v1, v4)
                }
            }
        }))
    }
}

pub fn f65(v0: Adt9, v1: Adt8) -> Adt9 {
    Adt9::C0(std::rc::Rc::new(match v0.clone() {
        Adt9::C0(h522, _, _, _, _, _, _, _, _, _) => {
            (*h522).clone()
        }
    }), match v0.clone() {
        Adt9::C0(_, h523, _, _, _, _, _, _, _, _) => {
            h523
        }
    }, match v0.clone() {
        Adt9::C0(_, _, h524, _, _, _, _, _, _, _) => {
            h524
        }
    }, match v0.clone() {
        Adt9::C0(_, _, _, h525, _, _, _, _, _, _) => {
            h525
        }
    }, match v0.clone() {
        Adt9::C0(_, _, _, _, h526, _, _, _, _, _) => {
            h526
        }
    }, match v0.clone() {
        Adt9::C0(_, _, _, _, _, h527, _, _, _, _) => {
            h527
        }
    }, match v0.clone() {
        Adt9::C0(_, _, _, _, _, _, h528, _, _, _) => {
            h528
        }
    }, match v0.clone() {
        Adt9::C0(_, _, _, _, _, _, _, h529, _, _) => {
            h529
        }
    }, match v0 {
        Adt9::C0(_, _, _, _, _, _, _, _, h530, _) => {
            h530
        }
    }, Some(v1))
}

pub fn f66(v0: Bytes, v1: Adt18) -> R<bool> {
    f87(f44(v0, {
        let a532 = match v1.clone() {
            Adt18::C0(_, h531, _, _) => {
                h531
            }
        };
        let a533 = 1u64;
        nat_add(a532, a533)?
    }, {
        let a538 = {
            let a536 = match v1.clone() {
                Adt18::C0(_, _, h534, _) => {
                    h534
                }
            };
            let a537 = match v1 {
                Adt18::C0(_, h535, _, _) => {
                    h535
                }
            };
            nat_sub(a536, a537)
        };
        let a539 = 1u64;
        nat_sub(a538, a539)
    }))
}

pub fn f67(v0: Bytes, v1: Adt18) -> R<u64> {
    f88(f44(v0, {
        let a541 = match v1.clone() {
            Adt18::C0(_, h540, _, _) => {
                h540
            }
        };
        let a542 = 1u64;
        nat_add(a541, a542)?
    }, {
        let a547 = {
            let a545 = match v1.clone() {
                Adt18::C0(_, _, h543, _) => {
                    h543
                }
            };
            let a546 = match v1 {
                Adt18::C0(_, h544, _, _) => {
                    h544
                }
            };
            nat_sub(a545, a546)
        };
        let a548 = 1u64;
        nat_sub(a547, a548)
    }))
}

pub fn f68(v0: Bytes, v1: Adt9) -> R<Adt9> {
    let (h549, _) = f89(Fn13::F90(v0.clone()), {
        let a553 = {
            let a551 = {
                let a550 = v0;
                length_bytes(a550)
            };
            let a552 = 8u64;
            nat_mul(a551, a552)?
        };
        let a554 = 16u64;
        nat_add(a553, a554)?
    }, f52(v1.clone(), match v1 {
        Adt9::C0(h555, _, _, _, _, _, _, _, _, _) => {
            (*h555).clone()
        }
    }, List::cons(Adt11::C0(0u64), List::<Adt11>::nil())))?;
    Ok(h549)
}

pub fn f69(v0: List<u64>) -> u64 {
    let m556 = v0;
    match m556.uncons() {
        None => {
            0u64
        }
        Some((v1, _)) => {
            v1
        }
    }
}

pub fn f70(v0: Adt9, v1: Adt10, v2: List<Adt11>, v3: List<u64>, v4: List<Adt12>, v5: List<Bytes>) -> Adt9 {
    Adt9::C0(std::rc::Rc::new(v1), v2, v3, v4, match v0.clone() {
        Adt9::C0(_, _, _, _, h557, _, _, _, _, _) => {
            h557
        }
    }, match v0.clone() {
        Adt9::C0(_, _, _, _, _, h558, _, _, _, _) => {
            h558
        }
    }, match v0.clone() {
        Adt9::C0(_, _, _, _, _, _, h559, _, _, _) => {
            h559
        }
    }, v5, match v0.clone() {
        Adt9::C0(_, _, _, _, _, _, _, _, h560, _) => {
            h560
        }
    }, match v0 {
        Adt9::C0(_, _, _, _, _, _, _, _, _, h561) => {
            h561
        }
    })
}

pub fn f71(v0: List<u64>) -> List<u64> {
    let m562 = v0.clone();
    match m562.uncons() {
        None => {
            v0
        }
        Some((_, v2)) => {
            v2
        }
    }
}

pub fn f72(v0: u64) -> Bytes {
    f91(f92(), 10u64, v0)
}

pub fn f73(v0: List<Adt13>, v1: Bytes) -> Option<u64> {
    f93(Fn14::F94(v1), None::<u64>, v0)
}

pub fn f74(v0: Bytes, v1: Adt10, v2: Bytes) -> R<Result<Adt21, Adt8>> {
    let m564 = f11(v0.clone(), match v1 {
        Adt10::C0(h563, _) => {
            h563
        }
    })?;
    match m564 {
        Ok(v3) => {
            let v4: Bytes = f14(v0.clone(), v3.clone());
            let a566 = match v3.clone() {
                Adt18::C0(h565, _, _, _) => {
                    h565
                }
            };
            let a567 = 20u64;
            if nat_eq(a566, a567) {
                if f63(v4.clone(), f95()) {
                    Ok(Err::<Adt21, Adt8>(f21(match v3 {
                        Adt18::C0(_, h568, _, _) => {
                            h568
                        }
                    }, f43(f43(f15(Str::lit("`")), v4), f15(Str::lit("` is a keyword; quote it to write a name"))))))
                } else {
                    Ok(Ok::<Adt21, Adt8>(Adt21::C0(v4, std::rc::Rc::new(f17(v3)))))
                }
            } else {
                let a570 = match v3.clone() {
                    Adt18::C0(h569, _, _, _) => {
                        h569
                    }
                };
                let a571 = 19u64;
                if nat_eq(a570, a571) {
                    Ok(Ok::<Adt21, Adt8>(Adt21::C0(f96(v0, match v3.clone() {
                        Adt18::C0(_, h572, _, _) => {
                            h572
                        }
                    })?, std::rc::Rc::new(f17(v3)))))
                } else {
                    Ok(Err::<Adt21, Adt8>(f21(match v3 {
                        Adt18::C0(_, h573, _, _) => {
                            h573
                        }
                    }, f43(f15(Str::lit("expected ")), v2))))
                }
            }
        }
        Err(v5) => {
            Ok(Err::<Adt21, Adt8>(v5))
        }
    }
}

pub fn f75(v0: Bytes, v1: Adt17) -> R<Option<Adt17>> {
    f97(v0, v1)
}

pub fn f76(v0: Bytes, v1: Bytes, v2: Bytes, v3: List<Adt6>, v4: Adt10, v5: u64) -> R<Result<(Adt15, Adt10), Adt8>> {
    let m575 = f11(v0.clone(), match v4.clone() {
        Adt10::C0(h574, _) => {
            h574
        }
    })?;
    match m575 {
        Ok(v7) => {
            let v14: Result<(Option<Adt16>, (Option<Adt16>, Adt10)), Adt8> = {
                let a577 = match v7.clone() {
                    Adt18::C0(h576, _, _, _) => {
                        h576
                    }
                };
                let a578 = 7u64;
                if nat_eq(a577, a578) {
                    let m579 = f98(v0.clone(), f17(v7), f15(Str::lit("the type")))?;
                    match m579 {
                        Ok(v9) => {
                            let m583 = f11(v0.clone(), {
                                let m582 = {
                                    let (_, h581) = v9.clone();
                                    h581
                                };
                                match m582 {
                                    Adt10::C0(h580, _) => {
                                        h580
                                    }
                                }
                            })?;
                            match m583 {
                                Ok(v11) => {
                                    let a585 = match v11.clone() {
                                        Adt18::C0(h584, _, _, _) => {
                                            h584
                                        }
                                    };
                                    let a586 = 8u64;
                                    if nat_eq(a585, a586) {
                                        let m587 = f98(v0.clone(), f17(v11), f15(Str::lit("the value")))?;
                                        match m587 {
                                            Ok(v13) => {
                                                Ok::<(Option<Adt16>, (Option<Adt16>, Adt10)), Adt8>((Some({
                                                    let (h588, _) = v9;
                                                    h588
                                                }), (Some({
                                                    let (h589, _) = v13;
                                                    h589
                                                }), {
                                                    let (_, h590) = v13;
                                                    h590
                                                })))
                                            }
                                            Err(v12) => {
                                                Err::<(Option<Adt16>, (Option<Adt16>, Adt10)), Adt8>(v12)
                                            }
                                        }
                                    } else {
                                        Ok::<(Option<Adt16>, (Option<Adt16>, Adt10)), Adt8>((Some({
                                            let (h591, _) = v9;
                                            h591
                                        }), (None::<Adt16>, {
                                            let (_, h592) = v9;
                                            h592
                                        })))
                                    }
                                }
                                Err(v10) => {
                                    Err::<(Option<Adt16>, (Option<Adt16>, Adt10)), Adt8>(v10)
                                }
                            }
                        }
                        Err(v8) => {
                            Err::<(Option<Adt16>, (Option<Adt16>, Adt10)), Adt8>(v8)
                        }
                    }
                } else {
                    Ok::<(Option<Adt16>, (Option<Adt16>, Adt10)), Adt8>((None::<Adt16>, (None::<Adt16>, v4)))
                }
            };
            let m593 = v14;
            match m593 {
                Ok(v16) => {
                    let v17: Adt10 = {
                        let (_, h594) = {
                            let (_, h595) = v16.clone();
                            h595
                        };
                        h594
                    };
                    let v19: bool = {
                        let m597 = {
                            let (h596, _) = v16.clone();
                            h596
                        };
                        match m597 {
                            None => {
                                false
                            }
                            Some(_) => {
                                true
                            }
                        }
                    };
                    let m599 = f11(v0.clone(), match v17.clone() {
                        Adt10::C0(h598, _) => {
                            h598
                        }
                    })?;
                    match m599 {
                        Ok(v21) => {
                            let v38: Result<(Adt6, Adt10), Adt8> = if f12({
                                let a601 = match v21.clone() {
                                    Adt18::C0(h600, _, _, _) => {
                                        h600
                                    }
                                };
                                let a602 = 2u64;
                                nat_eq(a601, a602)
                            }, !match v21.clone() {
                                Adt18::C0(_, _, _, h603) => {
                                    h603
                                }
                            }) {
                                let m605 = f99(v0.clone(), match v21.clone() {
                                    Adt18::C0(_, h604, _, _) => {
                                        h604
                                    }
                                })?;
                                match m605 {
                                    Ok(v23) => {
                                        let v24: u64 = match v21 {
                                            Adt18::C0(_, h606, _, _) => {
                                                h606
                                            }
                                        };
                                        let m609 = f100(f44(v0, v24, {
                                            let a607 = v23;
                                            let a608 = v24;
                                            nat_sub(a607, a608)
                                        }))?;
                                        match m609 {
                                            Ok(v26) => {
                                                let m614 = v26;
                                                match m614 {
                                                    Adt6::C0(_) => {
                                                        Err::<(Adt6, Adt10), Adt8>(f21(v24, f15(Str::lit("the members of a declaration are an object"))))
                                                    }
                                                    Adt6::C1(_, _) => {
                                                        Err::<(Adt6, Adt10), Adt8>(f21(v24, f15(Str::lit("the members of a declaration are an object"))))
                                                    }
                                                    Adt6::C2(_) => {
                                                        Err::<(Adt6, Adt10), Adt8>(f21(v24, f15(Str::lit("the members of a declaration are an object"))))
                                                    }
                                                    Adt6::C3(_) => {
                                                        Err::<(Adt6, Adt10), Adt8>(f21(v24, f15(Str::lit("the members of a declaration are an object"))))
                                                    }
                                                    Adt6::C4(r615) => {
                                                        let v27 = (*r615).clone();
                                                        Ok::<(Adt6, Adt10), Adt8>((v27, Adt10::C0(v23, v23)))
                                                    }
                                                    Adt6::C5 => {
                                                        Err::<(Adt6, Adt10), Adt8>(f21(v24, f15(Str::lit("the members of a declaration are an object"))))
                                                    }
                                                    Adt6::C6(_, _) => {
                                                        Err::<(Adt6, Adt10), Adt8>(f21(v24, f15(Str::lit("the members of a declaration are an object"))))
                                                    }
                                                    Adt6::C7(_, _, _) => {
                                                        Err::<(Adt6, Adt10), Adt8>(f21(v24, f15(Str::lit("the members of a declaration are an object"))))
                                                    }
                                                }
                                            }
                                            Err(v25) => {
                                                Err::<(Adt6, Adt10), Adt8>(f21({
                                                    let a611 = v24;
                                                    let a612 = match v25.clone() {
                                                        Adt8::C0(h610, _) => {
                                                            h610
                                                        }
                                                    };
                                                    nat_add(a611, a612)?
                                                }, match v25 {
                                                    Adt8::C0(_, h613) => {
                                                        h613
                                                    }
                                                }))
                                            }
                                        }
                                    }
                                    Err(v22) => {
                                        Err::<(Adt6, Adt10), Adt8>(v22)
                                    }
                                }
                            } else {
                                Ok::<(Adt6, Adt10), Adt8>((Adt6::C5, v17))
                            };
                            let m616 = v38;
                            match m616 {
                                Ok(v40) => {
                                    let v41: Adt6 = f79(f79({
                                        let (h617, _) = v40;
                                        h617
                                    }, f15(Str::lit("kind")), Adt6::C2(v1)), f15(Str::lit("name")), Adt6::C2(v2));
                                    if v19 {
                                        Ok(Ok::<(Adt15, Adt10), Adt8>((Adt15::C0(std::rc::Rc::new(f79(v41, f15(Str::lit("levels")), Adt6::C3(std::rc::Rc::new(f101(v3))))), {
                                            let (h618, _) = v16;
                                            h618
                                        }, {
                                            let (h619, _) = {
                                                let (_, h620) = v16;
                                                h620
                                            };
                                            h619
                                        }, v5), {
                                            let (_, h621) = v40;
                                            h621
                                        })))
                                    } else {
                                        let a623 = 0u64;
                                        let a624 = {
                                            let a622 = v3;
                                            length_list(a622)
                                        };
                                        if nat_lt(a623, a624) {
                                            Ok(Err::<(Adt15, Adt10), Adt8>(f21(v5, f15(Str::lit("a row without a type states no universe parameters")))))
                                        } else {
                                            Ok(Ok::<(Adt15, Adt10), Adt8>((Adt15::C0(std::rc::Rc::new(v41), {
                                                let (h625, _) = v16;
                                                h625
                                            }, {
                                                let (h626, _) = {
                                                    let (_, h627) = v16;
                                                    h627
                                                };
                                                h626
                                            }, v5), {
                                                let (_, h628) = v40;
                                                h628
                                            })))
                                        }
                                    }
                                }
                                Err(v39) => {
                                    Ok(Err::<(Adt15, Adt10), Adt8>(v39))
                                }
                            }
                        }
                        Err(v20) => {
                            Ok(Err::<(Adt15, Adt10), Adt8>(v20))
                        }
                    }
                }
                Err(v15) => {
                    Ok(Err::<(Adt15, Adt10), Adt8>(v15))
                }
            }
        }
        Err(v6) => {
            Ok(Err::<(Adt15, Adt10), Adt8>(v6))
        }
    }
}

pub fn f77(v0: Fn10, p632: List<Adt6>, p633: List<Bytes>) -> List<Adt6> {
    let m631 = (p632, p633);
    {
        let mut m631 = m631;
        loop {
            let step = {
                let (v1, v2) = m631;
                let m629 = v2;
                match m629.uncons() {
                    None => {
                        Err::<(List<Adt6>, List<Bytes>), List<Adt6>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt6>, List<Bytes>), List<Adt6>>(({
                            let c630: Fn10 = v0.clone();
                            c630.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m631 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f78(v0: List<Adt6>, v1: Bytes) -> List<Adt6> {
    List::cons(Adt6::C2(v1), v0)
}

pub fn f79(v0: Adt6, v1: Bytes, v2: Adt6) -> Adt6 {
    let v3: Adt22 = f102(Fn15::F103(v1.clone(), std::rc::Rc::new(v2.clone())), Adt22::C0(false, List::<Adt23>::nil()), f104(v0));
    let v4: List<Adt23> = if match v3.clone() {
        Adt22::C0(h634, _) => {
            h634
        }
    } {
        match v3 {
            Adt22::C0(_, h635) => {
                h635
            }
        }
    } else {
        List::cons(Adt23::C0(v1, std::rc::Rc::new(v2)), match v3 {
            Adt22::C0(_, h636) => {
                h636
            }
        })
    };
    f105(Fn16::F106, Adt6::C5, v4)
}

pub fn f80(v0: Fn11, p641: u64, p642: Adt20) -> R<(Adt20, bool)> {
    let m640 = (p641, p642);
    {
        let mut m640 = m640;
        loop {
            let step = {
                let (v1, v2) = m640;
                let m637 = v1;
                if m637 == 0 {
                    Err::<(u64, Adt20), R<(Adt20, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m637 - 1;
                    let m639 = {
                        let c638: Fn11 = v0.clone();
                        c638.apply(v2.clone())?
                    };
                    match m639 {
                        None => {
                            Err::<(u64, Adt20), R<(Adt20, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt20), R<(Adt20, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m640 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f81(v0: u64, v1: Bytes, v2: Adt20) -> R<Option<Adt20>> {
    f107(v1, v0, v2)
}

pub fn f82(v0: Bytes, v1: u64, v2: u8, v3: u8) -> bool {
    let m643 = f57(v0, v1);
    match m643 {
        None => {
            false
        }
        Some(v4) => {
            f108(v4, v2, v3)
        }
    }
}

pub fn f83(v0: Bytes, v1: u64, v2: u8) -> bool {
    let m644 = f57(v0, v1);
    match m644 {
        None => {
            false
        }
        Some(v3) => {
            let a645 = v3;
            let a646 = v2;
            equal(a645, a646)
        }
    }
}

pub fn f84(v0: Fn12, p650: bool, p651: List<Bytes>) -> bool {
    let m649 = (p650, p651);
    {
        let mut m649 = m649;
        loop {
            let step = {
                let (v1, v2) = m649;
                let m647 = v2;
                match m647.uncons() {
                    None => {
                        Err::<(bool, List<Bytes>), bool>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(bool, List<Bytes>), bool>(({
                            let c648: Fn12 = v0.clone();
                            c648.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m649 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f85(v0: Bytes, v1: bool, v2: Bytes) -> bool {
    if v1 {
        true
    } else {
        let a652 = v2;
        let a653 = v0;
        equal(a652, a653)
    }
}

pub fn f86(v0: Adt17, v1: Adt8) -> Adt17 {
    Adt17::C0(match v0.clone() {
        Adt17::C0(h654, _, _, _) => {
            h654
        }
    }, std::rc::Rc::new(match v0 {
        Adt17::C0(_, h655, _, _) => {
            (*h655).clone()
        }
    }), true, Some(v1))
}

pub fn f87(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let (h656, _) = f55(Fn9::F109(v0.clone()), {
            let a658 = {
                let a657 = v0.clone();
                length_bytes(a657)
            };
            let a659 = 1u64;
            nat_add(a658, a659)?
        }, 0u64)?;
        h656
    };
    let v2: Bytes = f44(v0.clone(), v1, {
        let a661 = {
            let a660 = v0;
            length_bytes(a660)
        };
        let a662 = v1;
        nat_sub(a661, a662)
    });
    let v3: u64 = {
        let a663 = v2.clone();
        length_bytes(a663)
    };
    let a664 = 20u64;
    let a665 = v3;
    if nat_lt(a664, a665) {
        Ok(true)
    } else {
        let a666 = v3;
        let a667 = 20u64;
        if nat_eq(a666, a667) {
            Ok(f110(Bytes::lit(&[0x31, 0x38, 0x34, 0x34, 0x36, 0x37, 0x34, 0x34, 0x30, 0x37, 0x33, 0x37, 0x30, 0x39, 0x35, 0x35, 0x31, 0x36, 0x31, 0x35]), v2))
        } else {
            Ok(false)
        }
    }
}

pub fn f88(v0: Bytes) -> R<u64> {
    let m673 = {
        let (h669, _) = f111(Fn17::F112(v0.clone()), {
            let a671 = {
                let a670 = v0;
                length_bytes(a670)
            };
            let a672 = 1u64;
            nat_add(a671, a672)?
        }, Adt24::C0(0u64, 0u64))?;
        h669
    };
    match m673 {
        Adt24::C0(h668, _) => {
            Ok(h668)
        }
    }
}

pub fn f89(v0: Fn13, p678: u64, p679: Adt9) -> R<(Adt9, bool)> {
    let m677 = (p678, p679);
    {
        let mut m677 = m677;
        loop {
            let step = {
                let (v1, v2) = m677;
                let m674 = v1;
                if m674 == 0 {
                    Err::<(u64, Adt9), R<(Adt9, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m674 - 1;
                    let m676 = {
                        let c675: Fn13 = v0.clone();
                        c675.apply(v2.clone())?
                    };
                    match m676 {
                        None => {
                            Err::<(u64, Adt9), R<(Adt9, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt9), R<(Adt9, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m677 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f90(v0: Bytes, v1: Adt9) -> R<Option<Adt9>> {
    f113(v0, v1)
}

pub fn f91(v0: Bytes, v1: u64, v2: u64) -> Bytes {
    let a680 = v2;
    let a681 = 0u64;
    if nat_eq(a680, a681) {
        f114(v0, 0u64)
    } else {
        let (_, h682) = {
            let (h683, _) = f115(Fn18::F116(v1, v0), v2, (v2, Bytes::lit(&[])));
            h683
        };
        h682
    }
}

pub fn f92() -> Bytes {
    Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39])
}

pub fn f93(v0: Fn14, p687: Option<u64>, p688: List<Adt13>) -> Option<u64> {
    let m686 = (p687, p688);
    {
        let mut m686 = m686;
        loop {
            let step = {
                let (v1, v2) = m686;
                let m684 = v2;
                match m684.uncons() {
                    None => {
                        Err::<(Option<u64>, List<Adt13>), Option<u64>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Option<u64>, List<Adt13>), Option<u64>>(({
                            let c685: Fn14 = v0.clone();
                            c685.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m686 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f94(v0: Bytes, v1: Option<u64>, v2: Adt13) -> Option<u64> {
    let m689 = v1;
    match m689 {
        None => {
            if f13(match v2.clone() {
                Adt13::C0(h690, _) => {
                    h690
                }
            }, v0) {
                Some(match v2 {
                    Adt13::C0(_, h691) => {
                        h691
                    }
                })
            } else {
                None::<u64>
            }
        }
        Some(_) => {
            v1
        }
    }
}

pub fn f95() -> List<Bytes> {
    List::cons(f15(Str::lit("fun")), List::cons(f15(Str::lit("let")), List::cons(f15(Str::lit("have")), List::cons(f15(Str::lit("proof")), List::cons(f15(Str::lit("Sort")), List::cons(f15(Str::lit("proj")), List::cons(f15(Str::lit("annot")), List::cons(f15(Str::lit("const")), List::cons(f15(Str::lit("max")), List::cons(f15(Str::lit("imax")), List::cons(f15(Str::lit("true")), List::cons(f15(Str::lit("false")), List::cons(f15(Str::lit("bool")), List::cons(f15(Str::lit("nat")), List::cons(f15(Str::lit("int")), List::cons(f15(Str::lit("str")), List::cons(f15(Str::lit("name")), List::<Bytes>::nil())))))))))))))))))
}

pub fn f96(v0: Bytes, v1: u64) -> R<Bytes> {
    let v2: Adt20 = f58(v0.clone(), {
        let a692 = v0;
        length_bytes(a692)
    }, v1)?;
    Ok(f117(Fn19::F118, f15(Str::lit("")), match v2 {
        Adt20::C0(_, h693, _, _) => {
            h693
        }
    }))
}

pub fn f97(v0: Bytes, v1: Adt17) -> R<Option<Adt17>> {
    f64(v0, v1, f15(Str::lit("a universe parameter")), false)
}

pub fn f98(v0: Bytes, v1: Adt10, v2: Bytes) -> R<Result<(Adt16, Adt10), Adt8>> {
    let m695 = f11(v0.clone(), match v1 {
        Adt10::C0(h694, _) => {
            h694
        }
    })?;
    match m695 {
        Ok(v4) => {
            let a697 = match v4.clone() {
                Adt18::C0(h696, _, _, _) => {
                    h696
                }
            };
            let a698 = 15u64;
            if nat_eq(a697, a698) {
                let v5: u64 = if f66(v0.clone(), v4.clone())? {
                    0u64
                } else {
                    f67(v0.clone(), v4.clone())?
                };
                if f66(v0, v4.clone())? {
                    Ok(Err::<(Adt16, Adt10), Adt8>(f21(match v4 {
                        Adt18::C0(_, h699, _, _) => {
                            h699
                        }
                    }, f15(Str::lit("the number is too large")))))
                } else {
                    Ok(Ok::<(Adt16, Adt10), Adt8>((Adt16::C0(v5), f17(v4))))
                }
            } else {
                let a701 = match v4.clone() {
                    Adt18::C0(h700, _, _, _) => {
                        h700
                    }
                };
                let a702 = 16u64;
                if nat_eq(a701, a702) {
                    Ok(Ok::<(Adt16, Adt10), Adt8>((Adt16::C1(f44(v0, {
                        let a704 = match v4.clone() {
                            Adt18::C0(_, h703, _, _) => {
                                h703
                            }
                        };
                        let a705 = 1u64;
                        nat_add(a704, a705)?
                    }, {
                        let a710 = {
                            let a708 = match v4.clone() {
                                Adt18::C0(_, _, h706, _) => {
                                    h706
                                }
                            };
                            let a709 = match v4.clone() {
                                Adt18::C0(_, h707, _, _) => {
                                    h707
                                }
                            };
                            nat_sub(a708, a709)
                        };
                        let a711 = 1u64;
                        nat_sub(a710, a711)
                    }), match v4.clone() {
                        Adt18::C0(_, h712, _, _) => {
                            h712
                        }
                    }), f17(v4))))
                } else {
                    Ok(Err::<(Adt16, Adt10), Adt8>(f21(match v4 {
                        Adt18::C0(_, h713, _, _) => {
                            h713
                        }
                    }, f43(f15(Str::lit("expected `@N`, ")), v2))))
                }
            }
        }
        Err(v3) => {
            Ok(Err::<(Adt16, Adt10), Adt8>(v3))
        }
    }
}

pub fn f99(v0: Bytes, v1: u64) -> R<Result<u64, Adt8>> {
    let m720 = {
        let m719 = {
            let (h715, _) = f119(Fn20::F120(v1, v0.clone()), {
                let a717 = {
                    let a716 = v0;
                    length_bytes(a716)
                };
                let a718 = 2u64;
                nat_add(a717, a718)?
            }, Adt25::C0(v1, 0u64, None::<Result<u64, Adt8>>))?;
            h715
        };
        match m719 {
            Adt25::C0(_, _, h714) => {
                h714
            }
        }
    };
    match m720 {
        None => {
            Ok(Err::<u64, Adt8>(f21(v1, f15(Str::lit("the braces of the declaration are not closed")))))
        }
        Some(v2) => {
            Ok(v2)
        }
    }
}

pub fn f100(v0: Bytes) -> R<Result<Adt6, Adt8>> {
    let m721 = f121(v0.clone())?;
    match m721 {
        Ok(v1) => {
            f122(v1, {
                let a722 = v0;
                length_bytes(a722)
            })
        }
        Err(v2) => {
            Ok(Err::<Adt6, Adt8>(v2))
        }
    }
}

pub fn f101(v0: List<Adt6>) -> Adt6 {
    f123(Fn21::F124, Adt6::C5, f125(v0))
}

pub fn f102(v0: Fn15, p726: Adt22, p727: List<Adt23>) -> Adt22 {
    let m725 = (p726, p727);
    {
        let mut m725 = m725;
        loop {
            let step = {
                let (v1, v2) = m725;
                let m723 = v2;
                match m723.uncons() {
                    None => {
                        Err::<(Adt22, List<Adt23>), Adt22>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt22, List<Adt23>), Adt22>(({
                            let c724: Fn15 = v0.clone();
                            c724.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m725 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f103(v0: Bytes, v1: Adt6, v2: Adt22, v3: Adt23) -> Adt22 {
    f126(v2, v3, v0, v1)
}

pub fn f104(v0: Adt6) -> List<Adt23> {
    f127({
        let m730 = {
            let (h729, _) = f128(Fn22::F129, 1000000u64, Adt26::C0(std::rc::Rc::new(v0), List::<Adt23>::nil()));
            h729
        };
        match m730 {
            Adt26::C0(_, h728) => {
                h728
            }
        }
    })
}

pub fn f105(v0: Fn16, p734: Adt6, p735: List<Adt23>) -> Adt6 {
    let m733 = (p734, p735);
    {
        let mut m733 = m733;
        loop {
            let step = {
                let (v1, v2) = m733;
                let m731 = v2;
                match m731.uncons() {
                    None => {
                        Err::<(Adt6, List<Adt23>), Adt6>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt6, List<Adt23>), Adt6>(({
                            let c732: Fn16 = v0.clone();
                            c732.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m733 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f106(v0: Adt6, v1: Adt23) -> Adt6 {
    Adt6::C7(match v1.clone() {
        Adt23::C0(h736, _) => {
            h736
        }
    }, std::rc::Rc::new(match v1 {
        Adt23::C0(_, h737) => {
            (*h737).clone()
        }
    }), std::rc::Rc::new(v0))
}

pub fn f107(v0: Bytes, v1: u64, v2: Adt20) -> R<Option<Adt20>> {
    let m739 = match v2.clone() {
        Adt20::C0(_, _, _, h738) => {
            h738
        }
    };
    match m739 {
        None => {
            if match v2.clone() {
                Adt20::C0(_, _, h740, _) => {
                    h740
                }
            } {
                Ok(None::<Adt20>)
            } else {
                let v4: u64 = match v2.clone() {
                    Adt20::C0(h741, _, _, _) => {
                        h741
                    }
                };
                let a742 = v4;
                let a743 = v1;
                if nat_lt(a742, a743) {
                    if f130(v0.clone(), v4, 34u8) {
                        Ok(Some(Adt20::C0({
                            let a744 = v4;
                            let a745 = 1u64;
                            nat_add(a744, a745)?
                        }, match v2 {
                            Adt20::C0(_, h746, _, _) => {
                                h746
                            }
                        }, true, None::<Adt8>)))
                    } else {
                        if f130(v0.clone(), v4, 92u8) {
                            Ok(Some(f131(v0, v1, v2)?))
                        } else {
                            let a747 = f132(v0.clone(), v4)?;
                            let a748 = 32u64;
                            if nat_lt(a747, a748) {
                                Ok(Some(f133(v2, v4, f134(Str::lit("a control character must be escaped in a string")))))
                            } else {
                                let v5: u64 = f135(v0.clone(), v1, v4)?;
                                Ok(Some(f136(v2, v5, f44(v0, v4, {
                                    let a749 = v5;
                                    let a750 = v4;
                                    nat_sub(a749, a750)
                                }))))
                            }
                        }
                    }
                } else {
                    Ok(None::<Adt20>)
                }
            }
        }
        Some(_) => {
            Ok(None::<Adt20>)
        }
    }
}

pub fn f108(v0: u8, v1: u8, v2: u8) -> bool {
    let m753 = {
        let a751 = v0;
        let a752 = v1;
        fixed_u8::checked_sub(a751, a752)
    };
    match m753 {
        None => {
            false
        }
        Some(_) => {
            let m756 = {
                let a754 = v2;
                let a755 = v0;
                fixed_u8::checked_sub(a754, a755)
            };
            match m756 {
                None => {
                    false
                }
                Some(_) => {
                    true
                }
            }
        }
    }
}

pub fn f109(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m757 = f57(v0, v1);
    match m757 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            let a804 = {
                let v3: u8 = v2;
                let a802 = {
                    let a778 = {
                        let a766 = {
                            let a760 = {
                                let a758 = v3;
                                let a759 = 128u8;
                                fixed_u8::bit_and(a758, a759)
                            };
                            let a761 = 128u8;
                            if equal(a760, a761) {
                                128u64
                            } else {
                                0u64
                            }
                        };
                        let a767 = {
                            let a764 = {
                                let a762 = v3;
                                let a763 = 64u8;
                                fixed_u8::bit_and(a762, a763)
                            };
                            let a765 = 64u8;
                            if equal(a764, a765) {
                                64u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a766, a767)?
                    };
                    let a779 = {
                        let a776 = {
                            let a770 = {
                                let a768 = v3;
                                let a769 = 32u8;
                                fixed_u8::bit_and(a768, a769)
                            };
                            let a771 = 32u8;
                            if equal(a770, a771) {
                                32u64
                            } else {
                                0u64
                            }
                        };
                        let a777 = {
                            let a774 = {
                                let a772 = v3;
                                let a773 = 16u8;
                                fixed_u8::bit_and(a772, a773)
                            };
                            let a775 = 16u8;
                            if equal(a774, a775) {
                                16u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a776, a777)?
                    };
                    nat_add(a778, a779)?
                };
                let a803 = {
                    let a800 = {
                        let a788 = {
                            let a782 = {
                                let a780 = v3;
                                let a781 = 8u8;
                                fixed_u8::bit_and(a780, a781)
                            };
                            let a783 = 8u8;
                            if equal(a782, a783) {
                                8u64
                            } else {
                                0u64
                            }
                        };
                        let a789 = {
                            let a786 = {
                                let a784 = v3;
                                let a785 = 4u8;
                                fixed_u8::bit_and(a784, a785)
                            };
                            let a787 = 4u8;
                            if equal(a786, a787) {
                                4u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a788, a789)?
                    };
                    let a801 = {
                        let a798 = {
                            let a792 = {
                                let a790 = v3;
                                let a791 = 2u8;
                                fixed_u8::bit_and(a790, a791)
                            };
                            let a793 = 2u8;
                            if equal(a792, a793) {
                                2u64
                            } else {
                                0u64
                            }
                        };
                        let a799 = {
                            let a796 = {
                                let a794 = v3;
                                let a795 = 1u8;
                                fixed_u8::bit_and(a794, a795)
                            };
                            let a797 = 1u8;
                            if equal(a796, a797) {
                                1u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a798, a799)?
                    };
                    nat_add(a800, a801)?
                };
                nat_add(a802, a803)?
            };
            let a805 = 48u64;
            if nat_eq(a804, a805) {
                Ok(Some({
                    let a806 = v1;
                    let a807 = 1u64;
                    nat_add(a806, a807)?
                }))
            } else {
                Ok(None::<u64>)
            }
        }
    }
}

pub fn f110(v0: Bytes, v1: Bytes) -> bool {
    let a812 = {
        let a808 = v0;
        let a809 = v1;
        compare_bytes(a808, a809)
    };
    let a813 = {
        let a810 = Bytes::lit(&[]);
        let a811 = Bytes::lit(&[0x01]);
        compare_bytes(a810, a811)
    };
    equal(a812, a813)
}

pub fn f111(v0: Fn17, p818: u64, p819: Adt24) -> R<(Adt24, bool)> {
    let m817 = (p818, p819);
    {
        let mut m817 = m817;
        loop {
            let step = {
                let (v1, v2) = m817;
                let m814 = v1;
                if m814 == 0 {
                    Err::<(u64, Adt24), R<(Adt24, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m814 - 1;
                    let m816 = {
                        let c815: Fn17 = v0.clone();
                        c815.apply(v2.clone())?
                    };
                    match m816 {
                        None => {
                            Err::<(u64, Adt24), R<(Adt24, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt24), R<(Adt24, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m817 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f112(v0: Bytes, v1: Adt24) -> R<Option<Adt24>> {
    let m821 = f57(v0, match v1.clone() {
        Adt24::C0(_, h820) => {
            h820
        }
    });
    match m821 {
        None => {
            Ok(None::<Adt24>)
        }
        Some(v2) => {
            Ok(Some(Adt24::C0({
                let a873 = {
                    let a823 = match v1.clone() {
                        Adt24::C0(h822, _) => {
                            h822
                        }
                    };
                    let a824 = 10u64;
                    nat_mul(a823, a824)?
                };
                let a874 = {
                    let a871 = {
                        let v3: u8 = v2;
                        let a869 = {
                            let a845 = {
                                let a833 = {
                                    let a827 = {
                                        let a825 = v3;
                                        let a826 = 128u8;
                                        fixed_u8::bit_and(a825, a826)
                                    };
                                    let a828 = 128u8;
                                    if equal(a827, a828) {
                                        128u64
                                    } else {
                                        0u64
                                    }
                                };
                                let a834 = {
                                    let a831 = {
                                        let a829 = v3;
                                        let a830 = 64u8;
                                        fixed_u8::bit_and(a829, a830)
                                    };
                                    let a832 = 64u8;
                                    if equal(a831, a832) {
                                        64u64
                                    } else {
                                        0u64
                                    }
                                };
                                nat_add(a833, a834)?
                            };
                            let a846 = {
                                let a843 = {
                                    let a837 = {
                                        let a835 = v3;
                                        let a836 = 32u8;
                                        fixed_u8::bit_and(a835, a836)
                                    };
                                    let a838 = 32u8;
                                    if equal(a837, a838) {
                                        32u64
                                    } else {
                                        0u64
                                    }
                                };
                                let a844 = {
                                    let a841 = {
                                        let a839 = v3;
                                        let a840 = 16u8;
                                        fixed_u8::bit_and(a839, a840)
                                    };
                                    let a842 = 16u8;
                                    if equal(a841, a842) {
                                        16u64
                                    } else {
                                        0u64
                                    }
                                };
                                nat_add(a843, a844)?
                            };
                            nat_add(a845, a846)?
                        };
                        let a870 = {
                            let a867 = {
                                let a855 = {
                                    let a849 = {
                                        let a847 = v3;
                                        let a848 = 8u8;
                                        fixed_u8::bit_and(a847, a848)
                                    };
                                    let a850 = 8u8;
                                    if equal(a849, a850) {
                                        8u64
                                    } else {
                                        0u64
                                    }
                                };
                                let a856 = {
                                    let a853 = {
                                        let a851 = v3;
                                        let a852 = 4u8;
                                        fixed_u8::bit_and(a851, a852)
                                    };
                                    let a854 = 4u8;
                                    if equal(a853, a854) {
                                        4u64
                                    } else {
                                        0u64
                                    }
                                };
                                nat_add(a855, a856)?
                            };
                            let a868 = {
                                let a865 = {
                                    let a859 = {
                                        let a857 = v3;
                                        let a858 = 2u8;
                                        fixed_u8::bit_and(a857, a858)
                                    };
                                    let a860 = 2u8;
                                    if equal(a859, a860) {
                                        2u64
                                    } else {
                                        0u64
                                    }
                                };
                                let a866 = {
                                    let a863 = {
                                        let a861 = v3;
                                        let a862 = 1u8;
                                        fixed_u8::bit_and(a861, a862)
                                    };
                                    let a864 = 1u8;
                                    if equal(a863, a864) {
                                        1u64
                                    } else {
                                        0u64
                                    }
                                };
                                nat_add(a865, a866)?
                            };
                            nat_add(a867, a868)?
                        };
                        nat_add(a869, a870)?
                    };
                    let a872 = 48u64;
                    nat_sub(a871, a872)
                };
                nat_add(a873, a874)?
            }, {
                let a876 = match v1 {
                    Adt24::C0(_, h875) => {
                        h875
                    }
                };
                let a877 = 1u64;
                nat_add(a876, a877)?
            })))
        }
    }
}

pub fn f113(v0: Bytes, v1: Adt9) -> R<Option<Adt9>> {
    let m879 = match v1.clone() {
        Adt9::C0(_, _, _, _, _, _, _, _, _, h878) => {
            h878
        }
    };
    match m879 {
        None => {
            let m881 = match v1.clone() {
                Adt9::C0(_, h880, _, _, _, _, _, _, _, _) => {
                    h880
                }
            };
            match m881.uncons() {
                None => {
                    Ok(None::<Adt9>)
                }
                Some((v3, v4)) => {
                    let v5: Adt10 = match v1.clone() {
                        Adt9::C0(h882, _, _, _, _, _, _, _, _, _) => {
                            (*h882).clone()
                        }
                    };
                    Ok(Some({
                        let m883 = v3;
                        match m883 {
                            Adt11::C0(v6) => {
                                f137(v0, v1, v4, v6)?
                            }
                            Adt11::C1(v7) => {
                                f138(v0, v1, v4, v7)?
                            }
                            Adt11::C2 => {
                                f139(v0, v1, v4)?
                            }
                            Adt11::C3(v8) => {
                                f140(v0, v1, v4, v8, 11u64, f15(Str::lit("`=>` after the binder")), Adt11::C4)?
                            }
                            Adt11::C4 => {
                                f141(v1, v4, true)?
                            }
                            Adt11::C5(v9) => {
                                f140(v0, v1, v4, v9, 10u64, f15(Str::lit("`->` after the binder")), Adt11::C6)?
                            }
                            Adt11::C6 => {
                                f141(v1, v4, false)?
                            }
                            Adt11::C7(v10) => {
                                let m884 = f16(v0, v5, 8u64, f15(Str::lit("`:=`")))?;
                                match m884 {
                                    Ok(v12) => {
                                        f52(v1, match v12 {
                                            Adt19::C0(_, h885) => {
                                                (*h885).clone()
                                            }
                                        }, List::cons(Adt11::C0({
                                            let a886 = v10;
                                            let a887 = 1u64;
                                            nat_add(a886, a887)?
                                        }), List::cons(Adt11::C8(v10), v4)))
                                    }
                                    Err(v11) => {
                                        f65(v1, v11)
                                    }
                                }
                            }
                            Adt11::C8(v13) => {
                                f140(v0, v1, v4, v13, 9u64, f15(Str::lit("`;` after the value")), Adt11::C9)?
                            }
                            Adt11::C9 => {
                                f142(v1, v4)?
                            }
                            Adt11::C10(v14) => {
                                let m889 = f11(v0, match v5.clone() {
                                    Adt10::C0(h888, _) => {
                                        h888
                                    }
                                })?;
                                match m889 {
                                    Ok(v16) => {
                                        let a891 = match v16.clone() {
                                            Adt18::C0(h890, _, _, _) => {
                                                h890
                                            }
                                        };
                                        let a892 = 10u64;
                                        if nat_eq(a891, a892) {
                                            f70(v1.clone(), f17(v16), List::cons(Adt11::C0({
                                                let a893 = v14;
                                                let a894 = 1u64;
                                                nat_add(a893, a894)?
                                            }), List::cons(Adt11::C11, v4)), match v1.clone() {
                                                Adt9::C0(_, _, h895, _, _, _, _, _, _, _) => {
                                                    h895
                                                }
                                            }, match v1.clone() {
                                                Adt9::C0(_, _, _, h896, _, _, _, _, _, _) => {
                                                    h896
                                                }
                                            }, List::cons(f15(Str::lit("")), match v1 {
                                                Adt9::C0(_, _, _, _, _, _, _, h897, _, _) => {
                                                    h897
                                                }
                                            }))
                                        } else {
                                            f52(v1, v5, v4)
                                        }
                                    }
                                    Err(v15) => {
                                        f65(v1, v15)
                                    }
                                }
                            }
                            Adt11::C11 => {
                                let v17: u64 = f69(match v1.clone() {
                                    Adt9::C0(_, _, h898, _, _, _, _, _, _, _) => {
                                        h898
                                    }
                                });
                                let v18: u64 = f69(f71(match v1.clone() {
                                    Adt9::C0(_, _, h899, _, _, _, _, _, _, _) => {
                                        h899
                                    }
                                }));
                                f143(v1.clone(), v5, v4, f71(f71(match v1.clone() {
                                    Adt9::C0(_, _, h900, _, _, _, _, _, _, _) => {
                                        h900
                                    }
                                })), match v1.clone() {
                                    Adt9::C0(_, _, _, h901, _, _, _, _, _, _) => {
                                        h901
                                    }
                                }, f144(match v1 {
                                    Adt9::C0(_, _, _, _, _, _, _, h902, _, _) => {
                                        h902
                                    }
                                }), Adt1::C5(f15(Str::lit("")), Adt3::C0, v18, v17))?
                            }
                            Adt11::C12(v19) => {
                                f145(v0, v1, v4, v19)?
                            }
                            Adt11::C13(v20) => {
                                let m903 = f146(v0, v5.clone())?;
                                match m903 {
                                    Ok(v22) => {
                                        if v22 {
                                            f52(v1, v5, List::cons(Adt11::C15({
                                                let a904 = v20;
                                                let a905 = 1u64;
                                                nat_add(a904, a905)?
                                            }), List::cons(Adt11::C14(v20), v4)))
                                        } else {
                                            f52(v1, v5, v4)
                                        }
                                    }
                                    Err(v21) => {
                                        f65(v1, v21)
                                    }
                                }
                            }
                            Adt11::C14(v23) => {
                                let v24: u64 = f69(match v1.clone() {
                                    Adt9::C0(_, _, h906, _, _, _, _, _, _, _) => {
                                        h906
                                    }
                                });
                                let v25: u64 = f69(f71(match v1.clone() {
                                    Adt9::C0(_, _, h907, _, _, _, _, _, _, _) => {
                                        h907
                                    }
                                }));
                                f143(v1.clone(), v5, List::cons(Adt11::C13(v23), v4), f71(f71(match v1.clone() {
                                    Adt9::C0(_, _, h908, _, _, _, _, _, _, _) => {
                                        h908
                                    }
                                })), match v1.clone() {
                                    Adt9::C0(_, _, _, h909, _, _, _, _, _, _) => {
                                        h909
                                    }
                                }, match v1 {
                                    Adt9::C0(_, _, _, _, _, _, _, h910, _, _) => {
                                        h910
                                    }
                                }, Adt1::C3(v25, v24))?
                            }
                            Adt11::C15(v26) => {
                                f147(v0, v1, v4, v26)?
                            }
                            Adt11::C16 => {
                                let m911 = f16(v0, v5, 1u64, f15(Str::lit("`)`")))?;
                                match m911 {
                                    Ok(v28) => {
                                        f52(v1, match v28 {
                                            Adt19::C0(_, h912) => {
                                                (*h912).clone()
                                            }
                                        }, v4)
                                    }
                                    Err(v27) => {
                                        f65(v1, v27)
                                    }
                                }
                            }
                            Adt11::C17 => {
                                f148(v0, v1, v4)?
                            }
                            Adt11::C18 => {
                                f149(v1, v4)?
                            }
                            Adt11::C19 => {
                                f149(v1, v4)?
                            }
                        }
                    }))
                }
            }
        }
        Some(_) => {
            Ok(None::<Adt9>)
        }
    }
}

pub fn f114(v0: Bytes, v1: u64) -> Bytes {
    let m916 = {
        let a913 = v0;
        let a914 = v1;
        let a915 = 1u64;
        slice_bytes(a913, a914, a915)
    };
    match m916 {
        None => {
            Bytes::lit(&[])
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f115(v0: Fn18, p921: u64, p922: (u64, Bytes)) -> ((u64, Bytes), bool) {
    let m920 = (p921, p922);
    {
        let mut m920 = m920;
        loop {
            let step = {
                let (v1, v2) = m920;
                let m917 = v1;
                if m917 == 0 {
                    Err::<(u64, (u64, Bytes)), ((u64, Bytes), bool)>((v2, false))
                } else {
                    let v3 = m917 - 1;
                    let m919 = {
                        let c918: Fn18 = v0.clone();
                        c918.apply(v2.clone())
                    };
                    match m919 {
                        None => {
                            Err::<(u64, (u64, Bytes)), ((u64, Bytes), bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, (u64, Bytes)), ((u64, Bytes), bool)>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m920 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f116(v0: u64, v1: Bytes, v2: (u64, Bytes)) -> Option<(u64, Bytes)> {
    f150(v1, v0, v2)
}

pub fn f117(v0: Fn19, p926: Bytes, p927: List<Bytes>) -> Bytes {
    let m925 = (p926, p927);
    {
        let mut m925 = m925;
        loop {
            let step = {
                let (v1, v2) = m925;
                let m923 = v2;
                match m923.uncons() {
                    None => {
                        Err::<(Bytes, List<Bytes>), Bytes>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Bytes, List<Bytes>), Bytes>(({
                            let c924: Fn19 = v0.clone();
                            c924.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m925 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f118(v0: Bytes, v1: Bytes) -> Bytes {
    f43(v1, v0)
}

pub fn f119(v0: Fn20, p932: u64, p933: Adt25) -> R<(Adt25, bool)> {
    let m931 = (p932, p933);
    {
        let mut m931 = m931;
        loop {
            let step = {
                let (v1, v2) = m931;
                let m928 = v1;
                if m928 == 0 {
                    Err::<(u64, Adt25), R<(Adt25, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m928 - 1;
                    let m930 = {
                        let c929: Fn20 = v0.clone();
                        c929.apply(v2.clone())?
                    };
                    match m930 {
                        None => {
                            Err::<(u64, Adt25), R<(Adt25, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt25), R<(Adt25, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m931 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f120(v0: u64, v1: Bytes, v2: Adt25) -> R<Option<Adt25>> {
    f151(v1, v0, v2)
}

pub fn f121(v0: Bytes) -> R<Result<List<Adt27>, Adt8>> {
    let v1: u64 = {
        let a934 = v0.clone();
        length_bytes(a934)
    };
    let v2: Adt29 = {
        let (h935, _) = f152(Fn23::F153(v1, v0), {
            let a936 = v1;
            let a937 = 1u64;
            nat_add(a936, a937)?
        }, Adt29::C0(0u64, List::<Adt27>::nil(), None::<Adt8>))?;
        h935
    };
    let m939 = match v2.clone() {
        Adt29::C0(_, _, h938) => {
            h938
        }
    };
    match m939 {
        None => {
            Ok(Ok::<List<Adt27>, Adt8>(f154(match v2 {
                Adt29::C0(_, h940, _) => {
                    h940
                }
            })))
        }
        Some(v3) => {
            Ok(Err::<List<Adt27>, Adt8>(v3))
        }
    }
}

pub fn f122(v0: List<Adt27>, v1: u64) -> R<Result<Adt6, Adt8>> {
    let v2: Adt30 = f155(v0.clone(), v1, 0u64, 0u64)?;
    let m942 = match v2.clone() {
        Adt30::C0(_, _, _, _, _, h941) => {
            h941
        }
    };
    match m942 {
        None => {
            let a944 = match v2.clone() {
                Adt30::C0(_, _, h943, _, _, _) => {
                    h943
                }
            };
            let a945 = 9u64;
            if nat_eq(a944, a945) {
                let a948 = match v2.clone() {
                    Adt30::C0(h946, _, _, _, _, _) => {
                        h946
                    }
                };
                let a949 = {
                    let a947 = v0.clone();
                    length_list(a947)
                };
                if nat_lt(a948, a949) {
                    Ok(Err::<Adt6, Adt8>(f156(f157(v0, v1, match v2 {
                        Adt30::C0(h950, _, _, _, _, _) => {
                            h950
                        }
                    }), f158(Str::lit("unexpected text after the value")))))
                } else {
                    Ok(Ok::<Adt6, Adt8>(match v2 {
                        Adt30::C0(_, _, _, _, h951, _) => {
                            (*h951).clone()
                        }
                    }))
                }
            } else {
                Ok(Err::<Adt6, Adt8>(f156(v1, f158(Str::lit("the reader ran out of steps")))))
            }
        }
        Some(v3) => {
            Ok(Err::<Adt6, Adt8>(v3))
        }
    }
}

pub fn f123(v0: Fn21, p955: Adt6, p956: List<Adt6>) -> Adt6 {
    let m954 = (p955, p956);
    {
        let mut m954 = m954;
        loop {
            let step = {
                let (v1, v2) = m954;
                let m952 = v2;
                match m952.uncons() {
                    None => {
                        Err::<(Adt6, List<Adt6>), Adt6>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt6, List<Adt6>), Adt6>(({
                            let c953: Fn21 = v0.clone();
                            c953.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m954 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f124(v0: Adt6, v1: Adt6) -> Adt6 {
    Adt6::C6(std::rc::Rc::new(v1), std::rc::Rc::new(v0))
}

pub fn f125(v0: List<Adt6>) -> List<Adt6> {
    f8(Fn1::F159, List::<Adt6>::nil(), v0)
}

pub fn f126(v0: Adt22, v1: Adt23, v2: Bytes, v3: Adt6) -> Adt22 {
    if f13(match v1.clone() {
        Adt23::C0(h957, _) => {
            h957
        }
    }, v2.clone()) {
        v0
    } else {
        if f12(!match v0.clone() {
            Adt22::C0(h958, _) => {
                h958
            }
        }, f110(v2.clone(), match v1.clone() {
            Adt23::C0(h959, _) => {
                h959
            }
        })) {
            Adt22::C0(true, List::cons(v1, List::cons(Adt23::C0(v2, std::rc::Rc::new(v3)), match v0 {
                Adt22::C0(_, h960) => {
                    h960
                }
            })))
        } else {
            Adt22::C0(match v0.clone() {
                Adt22::C0(h961, _) => {
                    h961
                }
            }, List::cons(v1, match v0 {
                Adt22::C0(_, h962) => {
                    h962
                }
            }))
        }
    }
}

pub fn f127(v0: List<Adt23>) -> List<Adt23> {
    f160(Fn24::F161, List::<Adt23>::nil(), v0)
}

pub fn f128(v0: Fn22, p967: u64, p968: Adt26) -> (Adt26, bool) {
    let m966 = (p967, p968);
    {
        let mut m966 = m966;
        loop {
            let step = {
                let (v1, v2) = m966;
                let m963 = v1;
                if m963 == 0 {
                    Err::<(u64, Adt26), (Adt26, bool)>((v2, false))
                } else {
                    let v3 = m963 - 1;
                    let m965 = {
                        let c964: Fn22 = v0.clone();
                        c964.apply(v2.clone())
                    };
                    match m965 {
                        None => {
                            Err::<(u64, Adt26), (Adt26, bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt26), (Adt26, bool)>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m966 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f129(v0: Adt26) -> Option<Adt26> {
    let m970 = match v0.clone() {
        Adt26::C0(h969, _) => {
            (*h969).clone()
        }
    };
    match m970 {
        Adt6::C0(_) => {
            None::<Adt26>
        }
        Adt6::C1(_, _) => {
            None::<Adt26>
        }
        Adt6::C2(_) => {
            None::<Adt26>
        }
        Adt6::C3(_) => {
            None::<Adt26>
        }
        Adt6::C4(_) => {
            None::<Adt26>
        }
        Adt6::C5 => {
            None::<Adt26>
        }
        Adt6::C6(_, _) => {
            None::<Adt26>
        }
        Adt6::C7(v1, r972, r973) => {
            let v2 = (*r972).clone();
            let v3 = (*r973).clone();
            Some(Adt26::C0(std::rc::Rc::new(v3), List::cons(Adt23::C0(v1, std::rc::Rc::new(v2)), match v0 {
                Adt26::C0(_, h971) => {
                    h971
                }
            })))
        }
    }
}

pub fn f130(v0: Bytes, v1: u64, v2: u8) -> bool {
    let m974 = f57(v0, v1);
    match m974 {
        None => {
            false
        }
        Some(v3) => {
            let a975 = v3;
            let a976 = v2;
            equal(a975, a976)
        }
    }
}

pub fn f131(v0: Bytes, v1: u64, v2: Adt20) -> R<Adt20> {
    let v3: u64 = match v2.clone() {
        Adt20::C0(h977, _, _, _) => {
            h977
        }
    };
    let m980 = f57(v0.clone(), {
        let a978 = v3;
        let a979 = 1u64;
        nat_add(a978, a979)?
    });
    match m980 {
        None => {
            Ok(Adt20::C0(v1, match v2 {
                Adt20::C0(_, h981, _, _) => {
                    h981
                }
            }, false, None::<Adt8>))
        }
        Some(v4) => {
            let a982 = v4;
            let a983 = 34u8;
            if equal(a982, a983) {
                Ok(f136(v2, {
                    let a984 = v3;
                    let a985 = 2u64;
                    nat_add(a984, a985)?
                }, f134(Str::lit("\""))))
            } else {
                let a986 = v4;
                let a987 = 92u8;
                if equal(a986, a987) {
                    Ok(f136(v2, {
                        let a988 = v3;
                        let a989 = 2u64;
                        nat_add(a988, a989)?
                    }, f134(Str::lit("\\"))))
                } else {
                    let a990 = v4;
                    let a991 = 47u8;
                    if equal(a990, a991) {
                        Ok(f136(v2, {
                            let a992 = v3;
                            let a993 = 2u64;
                            nat_add(a992, a993)?
                        }, f134(Str::lit("/"))))
                    } else {
                        let a994 = v4;
                        let a995 = 98u8;
                        if equal(a994, a995) {
                            Ok(f136(v2, {
                                let a996 = v3;
                                let a997 = 2u64;
                                nat_add(a996, a997)?
                            }, f162(8u64)))
                        } else {
                            let a998 = v4;
                            let a999 = 102u8;
                            if equal(a998, a999) {
                                Ok(f136(v2, {
                                    let a1000 = v3;
                                    let a1001 = 2u64;
                                    nat_add(a1000, a1001)?
                                }, f162(12u64)))
                            } else {
                                let a1002 = v4;
                                let a1003 = 110u8;
                                if equal(a1002, a1003) {
                                    Ok(f136(v2, {
                                        let a1004 = v3;
                                        let a1005 = 2u64;
                                        nat_add(a1004, a1005)?
                                    }, f162(10u64)))
                                } else {
                                    let a1006 = v4;
                                    let a1007 = 114u8;
                                    if equal(a1006, a1007) {
                                        Ok(f136(v2, {
                                            let a1008 = v3;
                                            let a1009 = 2u64;
                                            nat_add(a1008, a1009)?
                                        }, f162(13u64)))
                                    } else {
                                        let a1010 = v4;
                                        let a1011 = 116u8;
                                        if equal(a1010, a1011) {
                                            Ok(f136(v2, {
                                                let a1012 = v3;
                                                let a1013 = 2u64;
                                                nat_add(a1012, a1013)?
                                            }, f162(9u64)))
                                        } else {
                                            let a1014 = v4;
                                            let a1015 = 117u8;
                                            if equal(a1014, a1015) {
                                                f163(v0, v2)
                                            } else {
                                                let a1016 = v4;
                                                let a1017 = 85u8;
                                                if equal(a1016, a1017) {
                                                    f164(v0, v2)
                                                } else {
                                                    Ok(f133(v2, v3, f165(f165(f134(Str::lit("`\\")), f44(v0.clone(), {
                                                        let a1018 = v3;
                                                        let a1019 = 1u64;
                                                        nat_add(a1018, a1019)?
                                                    }, f166(v0, {
                                                        let a1020 = v3;
                                                        let a1021 = 1u64;
                                                        nat_add(a1020, a1021)?
                                                    })?)), f134(Str::lit("` is not an escape")))))
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f132(v0: Bytes, v1: u64) -> R<u64> {
    let m1022 = f57(v0, v1);
    match m1022 {
        None => {
            Ok(0u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a1067 = {
                let a1043 = {
                    let a1031 = {
                        let a1025 = {
                            let a1023 = v3;
                            let a1024 = 128u8;
                            fixed_u8::bit_and(a1023, a1024)
                        };
                        let a1026 = 128u8;
                        if equal(a1025, a1026) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a1032 = {
                        let a1029 = {
                            let a1027 = v3;
                            let a1028 = 64u8;
                            fixed_u8::bit_and(a1027, a1028)
                        };
                        let a1030 = 64u8;
                        if equal(a1029, a1030) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1031, a1032)?
                };
                let a1044 = {
                    let a1041 = {
                        let a1035 = {
                            let a1033 = v3;
                            let a1034 = 32u8;
                            fixed_u8::bit_and(a1033, a1034)
                        };
                        let a1036 = 32u8;
                        if equal(a1035, a1036) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a1042 = {
                        let a1039 = {
                            let a1037 = v3;
                            let a1038 = 16u8;
                            fixed_u8::bit_and(a1037, a1038)
                        };
                        let a1040 = 16u8;
                        if equal(a1039, a1040) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1041, a1042)?
                };
                nat_add(a1043, a1044)?
            };
            let a1068 = {
                let a1065 = {
                    let a1053 = {
                        let a1047 = {
                            let a1045 = v3;
                            let a1046 = 8u8;
                            fixed_u8::bit_and(a1045, a1046)
                        };
                        let a1048 = 8u8;
                        if equal(a1047, a1048) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a1054 = {
                        let a1051 = {
                            let a1049 = v3;
                            let a1050 = 4u8;
                            fixed_u8::bit_and(a1049, a1050)
                        };
                        let a1052 = 4u8;
                        if equal(a1051, a1052) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1053, a1054)?
                };
                let a1066 = {
                    let a1063 = {
                        let a1057 = {
                            let a1055 = v3;
                            let a1056 = 2u8;
                            fixed_u8::bit_and(a1055, a1056)
                        };
                        let a1058 = 2u8;
                        if equal(a1057, a1058) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a1064 = {
                        let a1061 = {
                            let a1059 = v3;
                            let a1060 = 1u8;
                            fixed_u8::bit_and(a1059, a1060)
                        };
                        let a1062 = 1u8;
                        if equal(a1061, a1062) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1063, a1064)?
                };
                nat_add(a1065, a1066)?
            };
            nat_add(a1067, a1068)
        }
    }
}

pub fn f133(v0: Adt20, v1: u64, v2: Bytes) -> Adt20 {
    Adt20::C0(match v0.clone() {
        Adt20::C0(h1069, _, _, _) => {
            h1069
        }
    }, match v0 {
        Adt20::C0(_, h1070, _, _) => {
            h1070
        }
    }, false, Some(f167(v1, v2)))
}

pub fn f134(v0: Str) -> Bytes {
    let a1071 = v0;
    utf8_encode(a1071)
}

pub fn f135(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h1072, _) = f55(Fn9::F168(v1, v0), {
        let a1073 = v1;
        let a1074 = v2;
        nat_sub(a1073, a1074)
    }, v2)?;
    Ok(h1072)
}

pub fn f136(v0: Adt20, v1: u64, v2: Bytes) -> Adt20 {
    Adt20::C0(v1, List::cons(v2, match v0 {
        Adt20::C0(_, h1075, _, _) => {
            h1075
        }
    }), false, None::<Adt8>)
}

pub fn f137(v0: Bytes, v1: Adt9, v2: List<Adt11>, v3: u64) -> R<Adt9> {
    let v4: Adt10 = match v1.clone() {
        Adt9::C0(h1076, _, _, _, _, _, _, _, _, _) => {
            (*h1076).clone()
        }
    };
    let m1078 = f11(v0.clone(), match v4.clone() {
        Adt10::C0(h1077, _) => {
            h1077
        }
    })?;
    match m1078 {
        Ok(v6) => {
            let m1080 = f169(v3, match v6.clone() {
                Adt18::C0(_, h1079, _, _) => {
                    h1079
                }
            });
            match m1080 {
                None => {
                    let v8: Bytes = {
                        let a1082 = match v6.clone() {
                            Adt18::C0(h1081, _, _, _) => {
                                h1081
                            }
                        };
                        let a1083 = 20u64;
                        if nat_eq(a1082, a1083) {
                            f14(v0.clone(), v6.clone())
                        } else {
                            f15(Str::lit(""))
                        }
                    };
                    if f13(v8.clone(), f15(Str::lit("fun"))) {
                        Ok(f52(v1, f17(v6), List::cons(Adt11::C1(v3), List::cons(Adt11::C3(v3), v2))))
                    } else {
                        if if f13(v8.clone(), f15(Str::lit("let"))) {
                            true
                        } else {
                            f13(v8.clone(), f15(Str::lit("have")))
                        } {
                            let m1084 = f170(v0.clone(), f17(v6))?;
                            match m1084 {
                                Ok(v10) => {
                                    let m1086 = f16(v0, match v10.clone() {
                                        Adt21::C0(_, h1085) => {
                                            (*h1085).clone()
                                        }
                                    }, 7u64, f15(Str::lit("`:` after the name")))?;
                                    match m1086 {
                                        Ok(v12) => {
                                            Ok(f70(v1.clone(), match v12 {
                                                Adt19::C0(_, h1087) => {
                                                    (*h1087).clone()
                                                }
                                            }, List::cons(Adt11::C0({
                                                let a1088 = v3;
                                                let a1089 = 1u64;
                                                nat_add(a1088, a1089)?
                                            }), List::cons(Adt11::C7(v3), v2)), match v1.clone() {
                                                Adt9::C0(_, _, h1090, _, _, _, _, _, _, _) => {
                                                    h1090
                                                }
                                            }, List::cons(Adt12::C1(match v10 {
                                                Adt21::C0(h1091, _) => {
                                                    h1091
                                                }
                                            }, f13(v8, f15(Str::lit("have")))), match v1.clone() {
                                                Adt9::C0(_, _, _, h1092, _, _, _, _, _, _) => {
                                                    h1092
                                                }
                                            }), match v1 {
                                                Adt9::C0(_, _, _, _, _, _, _, h1093, _, _) => {
                                                    h1093
                                                }
                                            }))
                                        }
                                        Err(v11) => {
                                            Ok(f65(v1, v11))
                                        }
                                    }
                                }
                                Err(v9) => {
                                    Ok(f65(v1, v9))
                                }
                            }
                        } else {
                            let m1094 = f171(v0, v4.clone())?;
                            match m1094 {
                                Ok(v14) => {
                                    if v14 {
                                        Ok(f52(v1, v4, List::cons(Adt11::C1(v3), List::cons(Adt11::C5(v3), v2))))
                                    } else {
                                        Ok(f52(v1, v4, List::cons(Adt11::C12(v3), List::cons(Adt11::C10(v3), v2))))
                                    }
                                }
                                Err(v13) => {
                                    Ok(f65(v1, v13))
                                }
                            }
                        }
                    }
                }
                Some(v7) => {
                    Ok(f65(v1, v7))
                }
            }
        }
        Err(v5) => {
            Ok(f65(v1, v5))
        }
    }
}

pub fn f138(v0: Bytes, v1: Adt9, v2: List<Adt11>, v3: u64) -> R<Adt9> {
    let v4: Adt10 = match v1.clone() {
        Adt9::C0(h1095, _, _, _, _, _, _, _, _, _) => {
            (*h1095).clone()
        }
    };
    let m1097 = f11(v0.clone(), match v4 {
        Adt10::C0(h1096, _) => {
            h1096
        }
    })?;
    match m1097 {
        Ok(v6) => {
            let v7: u64 = match v6.clone() {
                Adt18::C0(h1098, _, _, _) => {
                    h1098
                }
            };
            let v8: Adt10 = f17(v6.clone());
            let v11: Result<(u64, Adt10), Adt8> = {
                let a1099 = v7;
                let a1100 = 0u64;
                if nat_eq(a1099, a1100) {
                    Ok::<(u64, Adt10), Adt8>((0u64, v8))
                } else {
                    let a1101 = v7;
                    let a1102 = 4u64;
                    if nat_eq(a1101, a1102) {
                        Ok::<(u64, Adt10), Adt8>((3u64, v8))
                    } else {
                        let a1103 = v7;
                        let a1104 = 2u64;
                        if nat_eq(a1103, a1104) {
                            let m1106 = f11(v0.clone(), match v8.clone() {
                                Adt10::C0(h1105, _) => {
                                    h1105
                                }
                            })?;
                            match m1106 {
                                Ok(v10) => {
                                    let a1108 = match v10.clone() {
                                        Adt18::C0(h1107, _, _, _) => {
                                            h1107
                                        }
                                    };
                                    let a1109 = 2u64;
                                    if nat_eq(a1108, a1109) {
                                        Ok::<(u64, Adt10), Adt8>((2u64, f17(v10)))
                                    } else {
                                        Ok::<(u64, Adt10), Adt8>((1u64, v8))
                                    }
                                }
                                Err(v9) => {
                                    Err::<(u64, Adt10), Adt8>(v9)
                                }
                            }
                        } else {
                            Err::<(u64, Adt10), Adt8>(f21(match v6 {
                                Adt18::C0(_, h1110, _, _) => {
                                    h1110
                                }
                            }, f15(Str::lit("expected a binder"))))
                        }
                    }
                }
            };
            let m1111 = v11;
            match m1111 {
                Ok(v13) => {
                    let m1113 = f170(v0.clone(), {
                        let (_, h1112) = v13;
                        h1112
                    })?;
                    match m1113 {
                        Ok(v15) => {
                            let m1115 = f16(v0, match v15.clone() {
                                Adt21::C0(_, h1114) => {
                                    (*h1114).clone()
                                }
                            }, 7u64, f15(Str::lit("`:` after the binder's name")))?;
                            match m1115 {
                                Ok(v17) => {
                                    Ok(f70(v1.clone(), match v17 {
                                        Adt19::C0(_, h1116) => {
                                            (*h1116).clone()
                                        }
                                    }, List::cons(Adt11::C0({
                                        let a1117 = v3;
                                        let a1118 = 1u64;
                                        nat_add(a1117, a1118)?
                                    }), List::cons(Adt11::C2, v2)), match v1.clone() {
                                        Adt9::C0(_, _, h1119, _, _, _, _, _, _, _) => {
                                            h1119
                                        }
                                    }, List::cons(Adt12::C0({
                                        let (h1120, _) = v13;
                                        h1120
                                    }, match v15 {
                                        Adt21::C0(h1121, _) => {
                                            h1121
                                        }
                                    }), match v1.clone() {
                                        Adt9::C0(_, _, _, h1122, _, _, _, _, _, _) => {
                                            h1122
                                        }
                                    }), match v1 {
                                        Adt9::C0(_, _, _, _, _, _, _, h1123, _, _) => {
                                            h1123
                                        }
                                    }))
                                }
                                Err(v16) => {
                                    Ok(f65(v1, v16))
                                }
                            }
                        }
                        Err(v14) => {
                            Ok(f65(v1, v14))
                        }
                    }
                }
                Err(v12) => {
                    Ok(f65(v1, v12))
                }
            }
        }
        Err(v5) => {
            Ok(f65(v1, v5))
        }
    }
}

pub fn f139(v0: Bytes, v1: Adt9, v2: List<Adt11>) -> R<Adt9> {
    let v3: u64 = f172(match v1.clone() {
        Adt9::C0(_, _, _, h1124, _, _, _, _, _, _) => {
            h1124
        }
    });
    let m1126 = f16(v0.clone(), match v1.clone() {
        Adt9::C0(h1125, _, _, _, _, _, _, _, _, _) => {
            (*h1125).clone()
        }
    }, f173(v3), f15(Str::lit("the binder's closing bracket")))?;
    match m1126 {
        Ok(v5) => {
            let a1127 = v3;
            let a1128 = 2u64;
            if nat_eq(a1127, a1128) {
                let m1130 = f16(v0, match v5 {
                    Adt19::C0(_, h1129) => {
                        (*h1129).clone()
                    }
                }, 3u64, f15(Str::lit("`}}`")))?;
                match m1130 {
                    Ok(v7) => {
                        Ok(f52(v1, match v7 {
                            Adt19::C0(_, h1131) => {
                                (*h1131).clone()
                            }
                        }, v2))
                    }
                    Err(v6) => {
                        Ok(f65(v1, v6))
                    }
                }
            } else {
                Ok(f52(v1, match v5 {
                    Adt19::C0(_, h1132) => {
                        (*h1132).clone()
                    }
                }, v2))
            }
        }
        Err(v4) => {
            Ok(f65(v1, v4))
        }
    }
}

pub fn f140(v0: Bytes, v1: Adt9, v2: List<Adt11>, v3: u64, v4: u64, v5: Bytes, v6: Adt11) -> R<Adt9> {
    let m1134 = f16(v0, match v1.clone() {
        Adt9::C0(h1133, _, _, _, _, _, _, _, _, _) => {
            (*h1133).clone()
        }
    }, v4, v5)?;
    match m1134 {
        Ok(v8) => {
            Ok(f70(v1.clone(), match v8 {
                Adt19::C0(_, h1135) => {
                    (*h1135).clone()
                }
            }, List::cons(Adt11::C0({
                let a1136 = v3;
                let a1137 = 1u64;
                nat_add(a1136, a1137)?
            }), List::cons(v6, v2)), match v1.clone() {
                Adt9::C0(_, _, h1138, _, _, _, _, _, _, _) => {
                    h1138
                }
            }, match v1.clone() {
                Adt9::C0(_, _, _, h1139, _, _, _, _, _, _) => {
                    h1139
                }
            }, List::cons(f174(match v1.clone() {
                Adt9::C0(_, _, _, h1140, _, _, _, _, _, _) => {
                    h1140
                }
            }), match v1 {
                Adt9::C0(_, _, _, _, _, _, _, h1141, _, _) => {
                    h1141
                }
            })))
        }
        Err(v7) => {
            Ok(f65(v1, v7))
        }
    }
}

pub fn f141(v0: Adt9, v1: List<Adt11>, v2: bool) -> R<Adt9> {
    let v3: List<Adt12> = match v0.clone() {
        Adt9::C0(_, _, _, h1142, _, _, _, _, _, _) => {
            h1142
        }
    };
    let v4: u64 = f69(match v0.clone() {
        Adt9::C0(_, _, h1143, _, _, _, _, _, _, _) => {
            h1143
        }
    });
    let v5: u64 = f69(f71(match v0.clone() {
        Adt9::C0(_, _, h1144, _, _, _, _, _, _, _) => {
            h1144
        }
    }));
    let v6: Bytes = f174(v3.clone());
    let v7: Adt3 = f175(f172(v3.clone()));
    f143(v0.clone(), match v0.clone() {
        Adt9::C0(h1145, _, _, _, _, _, _, _, _, _) => {
            (*h1145).clone()
        }
    }, v1, f71(f71(match v0.clone() {
        Adt9::C0(_, _, h1146, _, _, _, _, _, _, _) => {
            h1146
        }
    })), f176(v3), f144(match v0 {
        Adt9::C0(_, _, _, _, _, _, _, h1147, _, _) => {
            h1147
        }
    }), if v2 {
        Adt1::C4(v6, v7, v5, v4)
    } else {
        Adt1::C5(v6, v7, v5, v4)
    })
}

pub fn f142(v0: Adt9, v1: List<Adt11>) -> R<Adt9> {
    let v2: List<u64> = match v0.clone() {
        Adt9::C0(_, _, h1148, _, _, _, _, _, _, _) => {
            h1148
        }
    };
    let v3: u64 = f69(v2.clone());
    let v4: u64 = f69(f71(v2.clone()));
    let v5: u64 = f69(f71(f71(v2.clone())));
    let m1150 = match v0.clone() {
        Adt9::C0(_, _, _, h1149, _, _, _, _, _, _) => {
            h1149
        }
    };
    match m1150.uncons() {
        None => {
            Ok(v0)
        }
        Some((v6, v7)) => {
            let m1151 = v6;
            match m1151 {
                Adt12::C0(_, _) => {
                    Ok(v0)
                }
                Adt12::C1(v8, v9) => {
                    f143(v0.clone(), match v0.clone() {
                        Adt9::C0(h1152, _, _, _, _, _, _, _, _, _) => {
                            (*h1152).clone()
                        }
                    }, v1, f71(f71(f71(v2))), v7, f144(match v0 {
                        Adt9::C0(_, _, _, _, _, _, _, h1153, _, _) => {
                            h1153
                        }
                    }), Adt1::C6(v8, v5, v4, v3, v9))
                }
                Adt12::C2(_, _, _) => {
                    Ok(v0)
                }
                Adt12::C3(_) => {
                    Ok(v0)
                }
                Adt12::C4(_) => {
                    Ok(v0)
                }
            }
        }
    }
}

pub fn f143(v0: Adt9, v1: Adt10, v2: List<Adt11>, v3: List<u64>, v4: List<Adt12>, v5: List<Bytes>, v6: Adt1) -> R<Adt9> {
    Ok(Adt9::C0(std::rc::Rc::new(v1), v2, List::cons(match v0.clone() {
        Adt9::C0(_, _, _, _, _, h1154, _, _, _, _) => {
            h1154
        }
    }, v3), v4, List::cons(v6, match v0.clone() {
        Adt9::C0(_, _, _, _, h1155, _, _, _, _, _) => {
            h1155
        }
    }), {
        let a1157 = match v0.clone() {
            Adt9::C0(_, _, _, _, _, h1156, _, _, _, _) => {
                h1156
            }
        };
        let a1158 = 1u64;
        nat_add(a1157, a1158)?
    }, match v0.clone() {
        Adt9::C0(_, _, _, _, _, _, h1159, _, _, _) => {
            h1159
        }
    }, v5, match v0.clone() {
        Adt9::C0(_, _, _, _, _, _, _, _, h1160, _) => {
            h1160
        }
    }, match v0 {
        Adt9::C0(_, _, _, _, _, _, _, _, _, h1161) => {
            h1161
        }
    }))
}

pub fn f144(v0: List<Bytes>) -> List<Bytes> {
    let m1162 = v0.clone();
    match m1162.uncons() {
        None => {
            v0
        }
        Some((_, v2)) => {
            v2
        }
    }
}

pub fn f145(v0: Bytes, v1: Adt9, v2: List<Adt11>, v3: u64) -> R<Adt9> {
    let v4: Adt10 = match v1.clone() {
        Adt9::C0(h1163, _, _, _, _, _, _, _, _, _) => {
            (*h1163).clone()
        }
    };
    let m1165 = f11(v0.clone(), match v4.clone() {
        Adt10::C0(h1164, _) => {
            h1164
        }
    })?;
    match m1165 {
        Ok(v6) => {
            let v7: Bytes = {
                let a1167 = match v6.clone() {
                    Adt18::C0(h1166, _, _, _) => {
                        h1166
                    }
                };
                let a1168 = 20u64;
                if nat_eq(a1167, a1168) {
                    f14(v0.clone(), v6.clone())
                } else {
                    f15(Str::lit(""))
                }
            };
            if f13(v7.clone(), f15(Str::lit("Sort"))) {
                let m1171 = f177(v0, f17(v6), {
                    let a1169 = v3;
                    let a1170 = 1u64;
                    nat_add(a1169, a1170)?
                })?;
                match m1171 {
                    Ok(v9) => {
                        f143(v1.clone(), match v9.clone() {
                            Adt32::C0(_, h1172) => {
                                (*h1172).clone()
                            }
                        }, v2, match v1.clone() {
                            Adt9::C0(_, _, h1173, _, _, _, _, _, _, _) => {
                                h1173
                            }
                        }, match v1.clone() {
                            Adt9::C0(_, _, _, h1174, _, _, _, _, _, _) => {
                                h1174
                            }
                        }, match v1 {
                            Adt9::C0(_, _, _, _, _, _, _, h1175, _, _) => {
                                h1175
                            }
                        }, Adt1::C1(std::rc::Rc::new(match v9 {
                            Adt32::C0(h1176, _) => {
                                (*h1176).clone()
                            }
                        })))
                    }
                    Err(v8) => {
                        Ok(f65(v1, v8))
                    }
                }
            } else {
                if f13(v7.clone(), f15(Str::lit("proj"))) {
                    let m1177 = f74(v0.clone(), f17(v6), f15(Str::lit("a structure name")))?;
                    match m1177 {
                        Ok(v11) => {
                            let m1179 = f74(v0.clone(), match v11.clone() {
                                Adt21::C0(_, h1178) => {
                                    (*h1178).clone()
                                }
                            }, f15(Str::lit("a projection name")))?;
                            match m1179 {
                                Ok(v13) => {
                                    let m1181 = f178(v0, match v13.clone() {
                                        Adt21::C0(_, h1180) => {
                                            (*h1180).clone()
                                        }
                                    }, f15(Str::lit("a field index")))?;
                                    match m1181 {
                                        Ok(v15) => {
                                            Ok(f70(v1.clone(), match v15.clone() {
                                                Adt35::C0(_, h1182) => {
                                                    (*h1182).clone()
                                                }
                                            }, List::cons(Adt11::C15({
                                                let a1183 = v3;
                                                let a1184 = 1u64;
                                                nat_add(a1183, a1184)?
                                            }), List::cons(Adt11::C18, v2)), match v1.clone() {
                                                Adt9::C0(_, _, h1185, _, _, _, _, _, _, _) => {
                                                    h1185
                                                }
                                            }, List::cons(Adt12::C2(match v13 {
                                                Adt21::C0(h1186, _) => {
                                                    h1186
                                                }
                                            }, match v11 {
                                                Adt21::C0(h1187, _) => {
                                                    h1187
                                                }
                                            }, match v15 {
                                                Adt35::C0(h1188, _) => {
                                                    h1188
                                                }
                                            }), match v1.clone() {
                                                Adt9::C0(_, _, _, h1189, _, _, _, _, _, _) => {
                                                    h1189
                                                }
                                            }), match v1 {
                                                Adt9::C0(_, _, _, _, _, _, _, h1190, _, _) => {
                                                    h1190
                                                }
                                            }))
                                        }
                                        Err(v14) => {
                                            Ok(f65(v1, v14))
                                        }
                                    }
                                }
                                Err(v12) => {
                                    Ok(f65(v1, v12))
                                }
                            }
                        }
                        Err(v10) => {
                            Ok(f65(v1, v10))
                        }
                    }
                } else {
                    if f13(v7, f15(Str::lit("annot"))) {
                        let m1191 = f179(v0, f17(v6))?;
                        match m1191 {
                            Ok(v17) => {
                                Ok(f70(v1.clone(), {
                                    let (_, h1192) = v17;
                                    h1192
                                }, List::cons(Adt11::C15({
                                    let a1193 = v3;
                                    let a1194 = 1u64;
                                    nat_add(a1193, a1194)?
                                }), List::cons(Adt11::C19, v2)), match v1.clone() {
                                    Adt9::C0(_, _, h1195, _, _, _, _, _, _, _) => {
                                        h1195
                                    }
                                }, List::cons(Adt12::C3({
                                    let (h1196, _) = v17;
                                    h1196
                                }), match v1.clone() {
                                    Adt9::C0(_, _, _, h1197, _, _, _, _, _, _) => {
                                        h1197
                                    }
                                }), match v1 {
                                    Adt9::C0(_, _, _, _, _, _, _, h1198, _, _) => {
                                        h1198
                                    }
                                }))
                            }
                            Err(v16) => {
                                Ok(f65(v1, v16))
                            }
                        }
                    } else {
                        Ok(f52(v1, v4, List::cons(Adt11::C15(v3), List::cons(Adt11::C13(v3), v2))))
                    }
                }
            }
        }
        Err(v5) => {
            Ok(f65(v1, v5))
        }
    }
}

pub fn f146(v0: Bytes, v1: Adt10) -> R<Result<bool, Adt8>> {
    let m1200 = f11(v0.clone(), match v1 {
        Adt10::C0(h1199, _) => {
            h1199
        }
    })?;
    match m1200 {
        Ok(v3) => {
            let v4: u64 = match v3.clone() {
                Adt18::C0(h1201, _, _, _) => {
                    h1201
                }
            };
            Ok(Ok::<bool, Adt8>(if match v3.clone() {
                Adt18::C0(_, _, _, h1202) => {
                    h1202
                }
            } {
                false
            } else {
                let a1203 = v4;
                let a1204 = 0u64;
                if if nat_eq(a1203, a1204) {
                    true
                } else {
                    f12({
                        let a1205 = 15u64;
                        let a1206 = v4;
                        nat_le(a1205, a1206)
                    }, {
                        let a1207 = v4;
                        let a1208 = 19u64;
                        nat_le(a1207, a1208)
                    })
                } {
                    true
                } else {
                    let a1209 = v4;
                    let a1210 = 20u64;
                    if nat_eq(a1209, a1210) {
                        !f63(f14(v0, v3), List::cons(f15(Str::lit("fun")), List::cons(f15(Str::lit("let")), List::cons(f15(Str::lit("have")), List::cons(f15(Str::lit("Sort")), List::cons(f15(Str::lit("proj")), List::cons(f15(Str::lit("annot")), List::<Bytes>::nil())))))))
                    } else {
                        false
                    }
                }
            }))
        }
        Err(v2) => {
            Ok(Err::<bool, Adt8>(v2))
        }
    }
}

pub fn f147(v0: Bytes, v1: Adt9, v2: List<Adt11>, v3: u64) -> R<Adt9> {
    let m1214 = f11(v0.clone(), {
        let m1213 = match v1.clone() {
            Adt9::C0(h1212, _, _, _, _, _, _, _, _, _) => {
                (*h1212).clone()
            }
        };
        match m1213 {
            Adt10::C0(h1211, _) => {
                h1211
            }
        }
    })?;
    match m1214 {
        Ok(v5) => {
            let m1216 = f169(v3, match v5.clone() {
                Adt18::C0(_, h1215, _, _) => {
                    h1215
                }
            });
            match m1216 {
                None => {
                    let v7: u64 = match v5.clone() {
                        Adt18::C0(h1217, _, _, _) => {
                            h1217
                        }
                    };
                    let v8: Adt10 = f17(v5.clone());
                    let a1218 = v7;
                    let a1219 = 15u64;
                    if nat_eq(a1218, a1219) {
                        let v9: u64 = if f66(v0.clone(), v5.clone())? {
                            0u64
                        } else {
                            f67(v0.clone(), v5.clone())?
                        };
                        if f66(v0, v5.clone())? {
                            Ok(f65(v1, f21(match v5 {
                                Adt18::C0(_, h1220, _, _) => {
                                    h1220
                                }
                            }, f15(Str::lit("the number is too large")))))
                        } else {
                            let a1222 = match v1.clone() {
                                Adt9::C0(_, _, _, _, _, h1221, _, _, _, _) => {
                                    h1221
                                }
                            };
                            let a1223 = v9;
                            if nat_le(a1222, a1223) {
                                Ok(f65(v1, f21(match v5 {
                                    Adt18::C0(_, h1224, _, _) => {
                                        h1224
                                    }
                                }, f43(f43(f15(Str::lit("`@")), f72(v9)), f15(Str::lit("` is not a node that has been written"))))))
                            } else {
                                Ok(f180(v1, v8, v2, v9))
                            }
                        }
                    } else {
                        let a1225 = v7;
                        let a1226 = 16u64;
                        if nat_eq(a1225, a1226) {
                            let v10: Bytes = f44(v0, {
                                let a1228 = match v5.clone() {
                                    Adt18::C0(_, h1227, _, _) => {
                                        h1227
                                    }
                                };
                                let a1229 = 1u64;
                                nat_add(a1228, a1229)?
                            }, {
                                let a1234 = {
                                    let a1232 = match v5.clone() {
                                        Adt18::C0(_, _, h1230, _) => {
                                            h1230
                                        }
                                    };
                                    let a1233 = match v5.clone() {
                                        Adt18::C0(_, h1231, _, _) => {
                                            h1231
                                        }
                                    };
                                    nat_sub(a1232, a1233)
                                };
                                let a1235 = 1u64;
                                nat_sub(a1234, a1235)
                            });
                            let m1237 = f73(match v1.clone() {
                                Adt9::C0(_, _, _, _, _, _, _, _, h1236, _) => {
                                    h1236
                                }
                            }, v10.clone());
                            match m1237 {
                                None => {
                                    Ok(f65(v1, f21(match v5 {
                                        Adt18::C0(_, h1238, _, _) => {
                                            h1238
                                        }
                                    }, f43(f43(f15(Str::lit("no statement written before this is named `@")), v10), f15(Str::lit("`"))))))
                                }
                                Some(v11) => {
                                    Ok(f180(v1, v8, v2, v11))
                                }
                            }
                        } else {
                            let a1239 = v7;
                            let a1240 = 17u64;
                            if nat_eq(a1239, a1240) {
                                let v12: u64 = if f66(v0.clone(), v5.clone())? {
                                    0u64
                                } else {
                                    f67(v0.clone(), v5.clone())?
                                };
                                if f66(v0, v5.clone())? {
                                    Ok(f65(v1, f21(match v5 {
                                        Adt18::C0(_, h1241, _, _) => {
                                            h1241
                                        }
                                    }, f15(Str::lit("the number is too large")))))
                                } else {
                                    f143(v1.clone(), v8, v2, match v1.clone() {
                                        Adt9::C0(_, _, h1242, _, _, _, _, _, _, _) => {
                                            h1242
                                        }
                                    }, match v1.clone() {
                                        Adt9::C0(_, _, _, h1243, _, _, _, _, _, _) => {
                                            h1243
                                        }
                                    }, match v1 {
                                        Adt9::C0(_, _, _, _, _, _, _, h1244, _, _) => {
                                            h1244
                                        }
                                    }, Adt1::C0(v12))
                                }
                            } else {
                                let a1245 = v7;
                                let a1246 = 18u64;
                                if nat_eq(a1245, a1246) {
                                    let v13: Bytes = f14(v0, v5.clone());
                                    if f12({
                                        let a1248 = 1u64;
                                        let a1249 = {
                                            let a1247 = v13.clone();
                                            length_bytes(a1247)
                                        };
                                        nat_lt(a1248, a1249)
                                    }, f181(v13.clone(), f15(Str::lit("0")))) {
                                        Ok(f65(v1, f21(match v5 {
                                            Adt18::C0(_, h1250, _, _) => {
                                                h1250
                                            }
                                        }, f15(Str::lit("a numeral has no redundant leading zero")))))
                                    } else {
                                        f143(v1.clone(), v8, v2, match v1.clone() {
                                            Adt9::C0(_, _, h1251, _, _, _, _, _, _, _) => {
                                                h1251
                                            }
                                        }, match v1.clone() {
                                            Adt9::C0(_, _, _, h1252, _, _, _, _, _, _) => {
                                                h1252
                                            }
                                        }, match v1 {
                                            Adt9::C0(_, _, _, _, _, _, _, h1253, _, _) => {
                                                h1253
                                            }
                                        }, Adt1::C7(v13))
                                    }
                                } else {
                                    let a1254 = v7;
                                    let a1255 = 19u64;
                                    if nat_eq(a1254, a1255) {
                                        f143(v1.clone(), v8, v2, match v1.clone() {
                                            Adt9::C0(_, _, h1256, _, _, _, _, _, _, _) => {
                                                h1256
                                            }
                                        }, match v1.clone() {
                                            Adt9::C0(_, _, _, h1257, _, _, _, _, _, _) => {
                                                h1257
                                            }
                                        }, match v1 {
                                            Adt9::C0(_, _, _, _, _, _, _, h1258, _, _) => {
                                                h1258
                                            }
                                        }, Adt1::C8(f182(f96(v0, match v5 {
                                            Adt18::C0(_, h1259, _, _) => {
                                                h1259
                                            }
                                        })?)?))
                                    } else {
                                        let a1260 = v7;
                                        let a1261 = 0u64;
                                        if nat_eq(a1260, a1261) {
                                            Ok(f52(v1, v8, List::cons(Adt11::C0({
                                                let a1262 = v3;
                                                let a1263 = 1u64;
                                                nat_add(a1262, a1263)?
                                            }), List::cons(Adt11::C16, v2))))
                                        } else {
                                            let a1264 = v7;
                                            let a1265 = 20u64;
                                            if nat_eq(a1264, a1265) {
                                                f183(v0, v1, v2, v3, v5)
                                            } else {
                                                Ok(f65(v1, f21(match v5 {
                                                    Adt18::C0(_, h1266, _, _) => {
                                                        h1266
                                                    }
                                                }, f15(Str::lit("expected a term")))))
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Some(v6) => {
                    Ok(f65(v1, v6))
                }
            }
        }
        Err(v4) => {
            Ok(f65(v1, v4))
        }
    }
}

pub fn f148(v0: Bytes, v1: Adt9, v2: List<Adt11>) -> R<Adt9> {
    let m1268 = f16(v0, match v1.clone() {
        Adt9::C0(h1267, _, _, _, _, _, _, _, _, _) => {
            (*h1267).clone()
        }
    }, 1u64, f15(Str::lit("`)`")))?;
    match m1268 {
        Ok(v4) => {
            let v5: u64 = f69(match v1.clone() {
                Adt9::C0(_, _, h1269, _, _, _, _, _, _, _) => {
                    h1269
                }
            });
            let m1271 = match v1.clone() {
                Adt9::C0(_, _, _, h1270, _, _, _, _, _, _) => {
                    h1270
                }
            };
            match m1271.uncons() {
                None => {
                    Ok(v1)
                }
                Some((v6, v7)) => {
                    let m1272 = v6;
                    match m1272 {
                        Adt12::C0(_, _) => {
                            Ok(v1)
                        }
                        Adt12::C1(_, _) => {
                            Ok(v1)
                        }
                        Adt12::C2(_, _, _) => {
                            Ok(v1)
                        }
                        Adt12::C3(_) => {
                            Ok(v1)
                        }
                        Adt12::C4(v8) => {
                            if !f12({
                                let a1276 = {
                                    let a1273 = v5;
                                    let a1274 = 1u64;
                                    nat_add(a1273, a1274)?
                                };
                                let a1277 = match v1.clone() {
                                    Adt9::C0(_, _, _, _, _, h1275, _, _, _, _) => {
                                        h1275
                                    }
                                };
                                nat_eq(a1276, a1277)
                            }, {
                                let a1278 = v8;
                                let a1279 = v5;
                                nat_le(a1278, a1279)
                            }) {
                                Ok(f65(v1, f21({
                                    let m1282 = match v4 {
                                        Adt19::C0(h1281, _) => {
                                            (*h1281).clone()
                                        }
                                    };
                                    match m1282 {
                                        Adt18::C0(_, h1280, _, _) => {
                                            h1280
                                        }
                                    }
                                }, f15(Str::lit("`proof` marks a node written inside it, not a reference")))))
                            } else {
                                Ok(Adt9::C0(std::rc::Rc::new(match v4 {
                                    Adt19::C0(_, h1283) => {
                                        (*h1283).clone()
                                    }
                                }), v2, match v1.clone() {
                                    Adt9::C0(_, _, h1284, _, _, _, _, _, _, _) => {
                                        h1284
                                    }
                                }, v7, match v1.clone() {
                                    Adt9::C0(_, _, _, _, h1285, _, _, _, _, _) => {
                                        h1285
                                    }
                                }, match v1.clone() {
                                    Adt9::C0(_, _, _, _, _, h1286, _, _, _, _) => {
                                        h1286
                                    }
                                }, List::cons(v5, match v1.clone() {
                                    Adt9::C0(_, _, _, _, _, _, h1287, _, _, _) => {
                                        h1287
                                    }
                                }), match v1.clone() {
                                    Adt9::C0(_, _, _, _, _, _, _, h1288, _, _) => {
                                        h1288
                                    }
                                }, match v1.clone() {
                                    Adt9::C0(_, _, _, _, _, _, _, _, h1289, _) => {
                                        h1289
                                    }
                                }, match v1 {
                                    Adt9::C0(_, _, _, _, _, _, _, _, _, h1290) => {
                                        h1290
                                    }
                                }))
                            }
                        }
                    }
                }
            }
        }
        Err(v3) => {
            Ok(f65(v1, v3))
        }
    }
}

pub fn f149(v0: Adt9, v1: List<Adt11>) -> R<Adt9> {
    let v2: u64 = f69(match v0.clone() {
        Adt9::C0(_, _, h1291, _, _, _, _, _, _, _) => {
            h1291
        }
    });
    let v3: List<u64> = f71(match v0.clone() {
        Adt9::C0(_, _, h1292, _, _, _, _, _, _, _) => {
            h1292
        }
    });
    let m1294 = match v0.clone() {
        Adt9::C0(_, _, _, h1293, _, _, _, _, _, _) => {
            h1293
        }
    };
    match m1294.uncons() {
        None => {
            Ok(v0)
        }
        Some((v4, v5)) => {
            let m1295 = v4;
            match m1295 {
                Adt12::C0(_, _) => {
                    Ok(v0)
                }
                Adt12::C1(_, _) => {
                    Ok(v0)
                }
                Adt12::C2(v6, v7, v8) => {
                    f143(v0.clone(), match v0.clone() {
                        Adt9::C0(h1296, _, _, _, _, _, _, _, _, _) => {
                            (*h1296).clone()
                        }
                    }, v1, v3, v5, match v0 {
                        Adt9::C0(_, _, _, _, _, _, _, h1297, _, _) => {
                            h1297
                        }
                    }, Adt1::C10(v6, v7, v8, v2))
                }
                Adt12::C3(v9) => {
                    f143(v0.clone(), match v0.clone() {
                        Adt9::C0(h1298, _, _, _, _, _, _, _, _, _) => {
                            (*h1298).clone()
                        }
                    }, v1, v3, v5, match v0 {
                        Adt9::C0(_, _, _, _, _, _, _, h1299, _, _) => {
                            h1299
                        }
                    }, Adt1::C9(v9, v2))
                }
                Adt12::C4(_) => {
                    Ok(v0)
                }
            }
        }
    }
}

pub fn f150(v0: Bytes, v1: u64, v2: (u64, Bytes)) -> Option<(u64, Bytes)> {
    let v3: u64 = {
        let (h1300, _) = v2;
        h1300
    };
    let a1301 = v3;
    let a1302 = 0u64;
    if nat_eq(a1301, a1302) {
        None::<(u64, Bytes)>
    } else {
        Some(({
            let a1303 = v3;
            let a1304 = v1;
            let a1305 = 0u64;
            nat_quot(a1303, a1304, a1305)
        }, {
            let a1310 = f114(v0, {
                let a1306 = v3;
                let a1307 = v1;
                let a1308 = 0u64;
                nat_rem(a1306, a1307, a1308)
            });
            let a1311 = {
                let (_, h1309) = v2;
                h1309
            };
            append_bytes(a1310, a1311)
        }))
    }
}

pub fn f151(v0: Bytes, v1: u64, v2: Adt25) -> R<Option<Adt25>> {
    let m1313 = match v2.clone() {
        Adt25::C0(_, _, h1312) => {
            h1312
        }
    };
    match m1313 {
        None => {
            let v4: u64 = match v2.clone() {
                Adt25::C0(h1314, _, _) => {
                    h1314
                }
            };
            let v5: u64 = match v2 {
                Adt25::C0(_, h1315, _) => {
                    h1315
                }
            };
            let v6: u64 = f34(v0.clone(), v4)?;
            let a1316 = v6;
            let a1317 = 256u64;
            if nat_eq(a1316, a1317) {
                Ok(f184(v4, v5, Some(Err::<u64, Adt8>(f21(v1, f15(Str::lit("the braces of the declaration are not closed")))))))
            } else {
                let a1318 = v6;
                let a1319 = 34u64;
                if nat_eq(a1318, a1319) {
                    let m1320 = f37(v0, v4)?;
                    match m1320 {
                        Ok(v8) => {
                            Ok(f184(v8, v5, None::<Result<u64, Adt8>>))
                        }
                        Err(v7) => {
                            Ok(f184(v4, v5, Some(Err::<u64, Adt8>(v7))))
                        }
                    }
                } else {
                    let a1321 = v6;
                    let a1322 = 123u64;
                    if nat_eq(a1321, a1322) {
                        Ok(f184({
                            let a1323 = v4;
                            let a1324 = 1u64;
                            nat_add(a1323, a1324)?
                        }, {
                            let a1325 = v5;
                            let a1326 = 1u64;
                            nat_add(a1325, a1326)?
                        }, None::<Result<u64, Adt8>>))
                    } else {
                        let a1327 = v6;
                        let a1328 = 125u64;
                        if nat_eq(a1327, a1328) {
                            let a1329 = v5;
                            let a1330 = 1u64;
                            if nat_eq(a1329, a1330) {
                                Ok(f184({
                                    let a1331 = v4;
                                    let a1332 = 1u64;
                                    nat_add(a1331, a1332)?
                                }, 0u64, Some(Ok::<u64, Adt8>({
                                    let a1333 = v4;
                                    let a1334 = 1u64;
                                    nat_add(a1333, a1334)?
                                }))))
                            } else {
                                Ok(f184({
                                    let a1335 = v4;
                                    let a1336 = 1u64;
                                    nat_add(a1335, a1336)?
                                }, {
                                    let a1337 = v5;
                                    let a1338 = 1u64;
                                    nat_sub(a1337, a1338)
                                }, None::<Result<u64, Adt8>>))
                            }
                        } else {
                            Ok(f184({
                                let a1339 = v4;
                                let a1340 = 1u64;
                                nat_add(a1339, a1340)?
                            }, v5, None::<Result<u64, Adt8>>))
                        }
                    }
                }
            }
        }
        Some(_) => {
            Ok(None::<Adt25>)
        }
    }
}

pub fn f152(v0: Fn23, p1345: u64, p1346: Adt29) -> R<(Adt29, bool)> {
    let m1344 = (p1345, p1346);
    {
        let mut m1344 = m1344;
        loop {
            let step = {
                let (v1, v2) = m1344;
                let m1341 = v1;
                if m1341 == 0 {
                    Err::<(u64, Adt29), R<(Adt29, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1341 - 1;
                    let m1343 = {
                        let c1342: Fn23 = v0.clone();
                        c1342.apply(v2.clone())?
                    };
                    match m1343 {
                        None => {
                            Err::<(u64, Adt29), R<(Adt29, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt29), R<(Adt29, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1344 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f153(v0: u64, v1: Bytes, v2: Adt29) -> R<Option<Adt29>> {
    f185(v1, v0, v2)
}

pub fn f154(v0: List<Adt27>) -> List<Adt27> {
    f186(Fn25::F187, List::<Adt27>::nil(), v0)
}

pub fn f155(v0: List<Adt27>, v1: u64, v2: u64, v3: u64) -> R<Adt30> {
    let (h1347, _) = f188(Fn26::F189(v1, v0.clone()), {
        let a1351 = {
            let a1349 = {
                let a1348 = v0;
                length_list(a1348)
            };
            let a1350 = 4u64;
            nat_mul(a1349, a1350)?
        };
        let a1352 = 8u64;
        nat_add(a1351, a1352)?
    }, Adt30::C0(v2, v3, 0u64, List::<Adt31>::nil(), std::rc::Rc::new(Adt6::C5), None::<Adt8>))?;
    Ok(h1347)
}

pub fn f156(v0: u64, v1: Bytes) -> Adt8 {
    Adt8::C0(v0, v1)
}

pub fn f157(v0: List<Adt27>, v1: u64, v2: u64) -> u64 {
    let m1353 = f190(v0, v2);
    match m1353 {
        None => {
            v1
        }
        Some(v3) => {
            match v3 {
                Adt27::C0(_, h1354, _) => {
                    h1354
                }
            }
        }
    }
}

pub fn f158(v0: Str) -> Bytes {
    let a1355 = v0;
    utf8_encode(a1355)
}

pub fn f159(v0: List<Adt6>, v1: Adt6) -> List<Adt6> {
    List::cons(v1, v0)
}

pub fn f160(v0: Fn24, p1359: List<Adt23>, p1360: List<Adt23>) -> List<Adt23> {
    let m1358 = (p1359, p1360);
    {
        let mut m1358 = m1358;
        loop {
            let step = {
                let (v1, v2) = m1358;
                let m1356 = v2;
                match m1356.uncons() {
                    None => {
                        Err::<(List<Adt23>, List<Adt23>), List<Adt23>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt23>, List<Adt23>), List<Adt23>>(({
                            let c1357: Fn24 = v0.clone();
                            c1357.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1358 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f161(v0: List<Adt23>, v1: Adt23) -> List<Adt23> {
    List::cons(v1, v0)
}

pub fn f162(v0: u64) -> Bytes {
    f44(Bytes::lit(&[0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x5b, 0x5c, 0x5d, 0x5e, 0x5f, 0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e, 0x7f, 0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8d, 0x8e, 0x8f, 0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f, 0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf, 0xb0, 0xb1, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe, 0xbf, 0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xcb, 0xcc, 0xcd, 0xce, 0xcf, 0xd0, 0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb, 0xdc, 0xdd, 0xde, 0xdf, 0xe0, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xeb, 0xec, 0xed, 0xee, 0xef, 0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb, 0xfc, 0xfd, 0xfe, 0xff]), v0, 1u64)
}

pub fn f163(v0: Bytes, v1: Adt20) -> R<Adt20> {
    let v2: u64 = match v1.clone() {
        Adt20::C0(h1361, _, _, _) => {
            h1361
        }
    };
    let m1364 = f191(v0, {
        let a1362 = v2;
        let a1363 = 2u64;
        nat_add(a1362, a1363)?
    })?;
    match m1364 {
        None => {
            Ok(f133(v1, v2, f134(Str::lit("a `\\u` escape takes four hexadecimal digits"))))
        }
        Some(v3) => {
            let a1365 = 55296u64;
            let a1366 = v3;
            if nat_le(a1365, a1366) {
                let a1367 = v3;
                let a1368 = 57343u64;
                if nat_le(a1367, a1368) {
                    Ok(f133(v1, v2, f165(f165(f134(Str::lit("`\\u")), f192(v3)), f134(Str::lit("` is not a Unicode scalar value")))))
                } else {
                    Ok(f136(v1, {
                        let a1369 = v2;
                        let a1370 = 6u64;
                        nat_add(a1369, a1370)?
                    }, f193(v3)?))
                }
            } else {
                Ok(f136(v1, {
                    let a1371 = v2;
                    let a1372 = 6u64;
                    nat_add(a1371, a1372)?
                }, f193(v3)?))
            }
        }
    }
}

pub fn f164(v0: Bytes, v1: Adt20) -> R<Adt20> {
    let v2: u64 = match v1.clone() {
        Adt20::C0(h1373, _, _, _) => {
            h1373
        }
    };
    let m1376 = f191(v0.clone(), {
        let a1374 = v2;
        let a1375 = 2u64;
        nat_add(a1374, a1375)?
    })?;
    match m1376 {
        None => {
            Ok(f133(v1, v2, f134(Str::lit("a `\\U` escape takes eight hexadecimal digits"))))
        }
        Some(v3) => {
            let m1379 = f191(v0, {
                let a1377 = v2;
                let a1378 = 6u64;
                nat_add(a1377, a1378)?
            })?;
            match m1379 {
                None => {
                    Ok(f133(v1, v2, f134(Str::lit("a `\\U` escape takes eight hexadecimal digits"))))
                }
                Some(v4) => {
                    let v5: u64 = {
                        let a1382 = {
                            let a1380 = v3;
                            let a1381 = 65536u64;
                            nat_mul(a1380, a1381)?
                        };
                        let a1383 = v4;
                        nat_add(a1382, a1383)?
                    };
                    let a1384 = v5;
                    let a1385 = 55296u64;
                    if nat_lt(a1384, a1385) {
                        Ok(f136(v1, {
                            let a1386 = v2;
                            let a1387 = 10u64;
                            nat_add(a1386, a1387)?
                        }, f193(v5)?))
                    } else {
                        let a1388 = v5;
                        let a1389 = 57344u64;
                        if nat_lt(a1388, a1389) {
                            Ok(f133(v1, v2, f194(v5)))
                        } else {
                            let a1390 = v5;
                            let a1391 = 1114112u64;
                            if nat_lt(a1390, a1391) {
                                Ok(f136(v1, {
                                    let a1392 = v2;
                                    let a1393 = 10u64;
                                    nat_add(a1392, a1393)?
                                }, f193(v5)?))
                            } else {
                                Ok(f133(v1, v2, f194(v5)))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f165(v0: Bytes, v1: Bytes) -> Bytes {
    let a1394 = v0;
    let a1395 = v1;
    append_bytes(a1394, a1395)
}

pub fn f166(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f132(v0, v1)?;
    let a1396 = v2;
    let a1397 = 128u64;
    if nat_lt(a1396, a1397) {
        Ok(1u64)
    } else {
        let a1398 = v2;
        let a1399 = 224u64;
        if nat_lt(a1398, a1399) {
            Ok(2u64)
        } else {
            let a1400 = v2;
            let a1401 = 240u64;
            if nat_lt(a1400, a1401) {
                Ok(3u64)
            } else {
                Ok(4u64)
            }
        }
    }
}

pub fn f167(v0: u64, v1: Bytes) -> Adt8 {
    Adt8::C0(v0, v1)
}

pub fn f168(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f195(v1, v0, v2)
}

pub fn f169(v0: u64, v1: u64) -> Option<Adt8> {
    let a1402 = 256u64;
    let a1403 = v0;
    if nat_lt(a1402, a1403) {
        Some(f21(v1, f15(Str::lit("nested more deeply than the notation reads"))))
    } else {
        None::<Adt8>
    }
}

pub fn f170(v0: Bytes, v1: Adt10) -> R<Result<Adt21, Adt8>> {
    let m1405 = f11(v0.clone(), match v1.clone() {
        Adt10::C0(h1404, _) => {
            h1404
        }
    })?;
    match m1405 {
        Ok(v2) => {
            if f12({
                let a1407 = match v2.clone() {
                    Adt18::C0(h1406, _, _, _) => {
                        h1406
                    }
                };
                let a1408 = 20u64;
                nat_eq(a1407, a1408)
            }, f13(f14(v0.clone(), v2.clone()), f15(Str::lit("_")))) {
                Ok(Ok::<Adt21, Adt8>(Adt21::C0(f15(Str::lit("")), std::rc::Rc::new(f17(v2)))))
            } else {
                f74(v0, v1, f15(Str::lit("a binder's name")))
            }
        }
        Err(v3) => {
            Ok(Err::<Adt21, Adt8>(v3))
        }
    }
}

pub fn f171(v0: Bytes, v1: Adt10) -> R<Result<bool, Adt8>> {
    let m1410 = f11(v0.clone(), match v1 {
        Adt10::C0(h1409, _) => {
            h1409
        }
    })?;
    match m1410 {
        Ok(v3) => {
            let a1412 = match v3.clone() {
                Adt18::C0(h1411, _, _, _) => {
                    h1411
                }
            };
            let a1413 = 2u64;
            if if nat_eq(a1412, a1413) {
                true
            } else {
                let a1415 = match v3.clone() {
                    Adt18::C0(h1414, _, _, _) => {
                        h1414
                    }
                };
                let a1416 = 4u64;
                nat_eq(a1415, a1416)
            } {
                Ok(Ok::<bool, Adt8>(true))
            } else {
                let a1418 = match v3.clone() {
                    Adt18::C0(h1417, _, _, _) => {
                        h1417
                    }
                };
                let a1419 = 0u64;
                if nat_eq(a1418, a1419) {
                    let m1421 = f11(v0.clone(), match v3 {
                        Adt18::C0(_, _, h1420, _) => {
                            h1420
                        }
                    })?;
                    match m1421 {
                        Ok(v5) => {
                            let a1423 = match v5.clone() {
                                Adt18::C0(h1422, _, _, _) => {
                                    h1422
                                }
                            };
                            let a1424 = 20u64;
                            if if nat_eq(a1423, a1424) {
                                true
                            } else {
                                let a1426 = match v5.clone() {
                                    Adt18::C0(h1425, _, _, _) => {
                                        h1425
                                    }
                                };
                                let a1427 = 19u64;
                                nat_eq(a1426, a1427)
                            } {
                                let m1429 = f11(v0, match v5 {
                                    Adt18::C0(_, _, h1428, _) => {
                                        h1428
                                    }
                                })?;
                                match m1429 {
                                    Ok(v7) => {
                                        Ok(Ok::<bool, Adt8>({
                                            let a1431 = match v7 {
                                                Adt18::C0(h1430, _, _, _) => {
                                                    h1430
                                                }
                                            };
                                            let a1432 = 7u64;
                                            nat_eq(a1431, a1432)
                                        }))
                                    }
                                    Err(v6) => {
                                        Ok(Err::<bool, Adt8>(v6))
                                    }
                                }
                            } else {
                                Ok(Ok::<bool, Adt8>(false))
                            }
                        }
                        Err(v4) => {
                            Ok(Err::<bool, Adt8>(v4))
                        }
                    }
                } else {
                    Ok(Ok::<bool, Adt8>(false))
                }
            }
        }
        Err(v2) => {
            Ok(Err::<bool, Adt8>(v2))
        }
    }
}

pub fn f172(v0: List<Adt12>) -> u64 {
    let m1433 = v0;
    match m1433.uncons() {
        None => {
            0u64
        }
        Some((v1, _)) => {
            let m1434 = v1;
            match m1434 {
                Adt12::C0(v3, _) => {
                    v3
                }
                Adt12::C1(_, _) => {
                    0u64
                }
                Adt12::C2(_, _, _) => {
                    0u64
                }
                Adt12::C3(_) => {
                    0u64
                }
                Adt12::C4(_) => {
                    0u64
                }
            }
        }
    }
}

pub fn f173(v0: u64) -> u64 {
    let a1435 = v0;
    let a1436 = 0u64;
    if nat_eq(a1435, a1436) {
        1u64
    } else {
        let a1437 = v0;
        let a1438 = 3u64;
        if nat_eq(a1437, a1438) {
            5u64
        } else {
            3u64
        }
    }
}

pub fn f174(v0: List<Adt12>) -> Bytes {
    let m1439 = v0;
    match m1439.uncons() {
        None => {
            f15(Str::lit(""))
        }
        Some((v1, _)) => {
            let m1440 = v1;
            match m1440 {
                Adt12::C0(_, v4) => {
                    v4
                }
                Adt12::C1(v5, _) => {
                    v5
                }
                Adt12::C2(_, _, _) => {
                    f15(Str::lit(""))
                }
                Adt12::C3(_) => {
                    f15(Str::lit(""))
                }
                Adt12::C4(_) => {
                    f15(Str::lit(""))
                }
            }
        }
    }
}

pub fn f175(v0: u64) -> Adt3 {
    let a1441 = v0;
    let a1442 = 0u64;
    if nat_eq(a1441, a1442) {
        Adt3::C0
    } else {
        let a1443 = v0;
        let a1444 = 1u64;
        if nat_eq(a1443, a1444) {
            Adt3::C1
        } else {
            let a1445 = v0;
            let a1446 = 2u64;
            if nat_eq(a1445, a1446) {
                Adt3::C2
            } else {
                Adt3::C3
            }
        }
    }
}

pub fn f176(v0: List<Adt12>) -> List<Adt12> {
    let m1447 = v0.clone();
    match m1447.uncons() {
        None => {
            v0
        }
        Some((_, v2)) => {
            v2
        }
    }
}

pub fn f177(v0: Bytes, v1: Adt10, v2: u64) -> R<Result<Adt32, Adt8>> {
    let v3: Adt33 = {
        let (h1448, _) = f196(Fn27::F197(v0.clone()), {
            let a1452 = {
                let a1450 = {
                    let a1449 = v0;
                    length_bytes(a1449)
                };
                let a1451 = 4u64;
                nat_mul(a1450, a1451)?
            };
            let a1453 = 16u64;
            nat_add(a1452, a1453)?
        }, Adt33::C0(std::rc::Rc::new(v1.clone()), List::cons(Adt34::C0(v2), List::<Adt34>::nil()), List::<Adt2>::nil(), None::<Adt8>))?;
        h1448
    };
    let m1455 = match v3.clone() {
        Adt33::C0(_, _, _, h1454) => {
            h1454
        }
    };
    match m1455 {
        None => {
            let m1457 = match v3.clone() {
                Adt33::C0(_, _, h1456, _) => {
                    h1456
                }
            };
            match m1457.uncons() {
                None => {
                    Ok(Err::<Adt32, Adt8>(f21(match v1 {
                        Adt10::C0(h1459, _) => {
                            h1459
                        }
                    }, f15(Str::lit("expected a universe level")))))
                }
                Some((v5, _)) => {
                    Ok(Ok::<Adt32, Adt8>(Adt32::C0(std::rc::Rc::new(v5), std::rc::Rc::new(match v3 {
                        Adt33::C0(h1458, _, _, _) => {
                            (*h1458).clone()
                        }
                    }))))
                }
            }
        }
        Some(v4) => {
            Ok(Err::<Adt32, Adt8>(v4))
        }
    }
}

pub fn f178(v0: Bytes, v1: Adt10, v2: Bytes) -> R<Result<Adt35, Adt8>> {
    let m1460 = f16(v0.clone(), v1, 18u64, v2)?;
    match m1460 {
        Ok(v3) => {
            let v4: Adt18 = match v3.clone() {
                Adt19::C0(h1461, _) => {
                    (*h1461).clone()
                }
            };
            let v5: Bytes = f14(v0, v4.clone());
            if f12({
                let a1463 = 1u64;
                let a1464 = {
                    let a1462 = v5.clone();
                    length_bytes(a1462)
                };
                nat_lt(a1463, a1464)
            }, f181(v5.clone(), f15(Str::lit("0")))) {
                Ok(Err::<Adt35, Adt8>(f21(match v4 {
                    Adt18::C0(_, h1465, _, _) => {
                        h1465
                    }
                }, f15(Str::lit("a numeral has no redundant leading zero")))))
            } else {
                let v6: u64 = if f87(v5.clone())? {
                    0u64
                } else {
                    f88(v5.clone())?
                };
                if f87(v5)? {
                    Ok(Err::<Adt35, Adt8>(f21(match v4 {
                        Adt18::C0(_, h1466, _, _) => {
                            h1466
                        }
                    }, f15(Str::lit("the number is too large")))))
                } else {
                    Ok(Ok::<Adt35, Adt8>(Adt35::C0(v6, std::rc::Rc::new(match v3 {
                        Adt19::C0(_, h1467) => {
                            (*h1467).clone()
                        }
                    }))))
                }
            }
        }
        Err(v7) => {
            Ok(Err::<Adt35, Adt8>(v7))
        }
    }
}

pub fn f179(v0: Bytes, v1: Adt10) -> R<Result<(List<Adt4>, Adt10), Adt8>> {
    let m1468 = f16(v0.clone(), v1, 4u64, f15(Str::lit("`[` after `annot`")))?;
    match m1468 {
        Ok(v3) => {
            let v4: Adt36 = {
                let (h1469, _) = f198(Fn28::F199(v0.clone()), {
                    let a1471 = {
                        let a1470 = v0.clone();
                        length_bytes(a1470)
                    };
                    let a1472 = 2u64;
                    nat_add(a1471, a1472)?
                }, Adt36::C0(List::<Adt4>::nil(), std::rc::Rc::new(match v3 {
                    Adt19::C0(_, h1473) => {
                        (*h1473).clone()
                    }
                }), false, None::<Adt8>))?;
                h1469
            };
            let m1475 = match v4.clone() {
                Adt36::C0(_, _, _, h1474) => {
                    h1474
                }
            };
            match m1475 {
                None => {
                    let m1477 = f16(v0, match v4.clone() {
                        Adt36::C0(_, h1476, _, _) => {
                            (*h1476).clone()
                        }
                    }, 5u64, f15(Str::lit("`,` or `]`")))?;
                    match m1477 {
                        Ok(v7) => {
                            Ok(Ok::<(List<Adt4>, Adt10), Adt8>((f200(match v4 {
                                Adt36::C0(h1478, _, _, _) => {
                                    h1478
                                }
                            }), match v7 {
                                Adt19::C0(_, h1479) => {
                                    (*h1479).clone()
                                }
                            })))
                        }
                        Err(v6) => {
                            Ok(Err::<(List<Adt4>, Adt10), Adt8>(v6))
                        }
                    }
                }
                Some(v5) => {
                    Ok(Err::<(List<Adt4>, Adt10), Adt8>(v5))
                }
            }
        }
        Err(v2) => {
            Ok(Err::<(List<Adt4>, Adt10), Adt8>(v2))
        }
    }
}

pub fn f180(v0: Adt9, v1: Adt10, v2: List<Adt11>, v3: u64) -> Adt9 {
    f70(v0.clone(), v1, v2, List::cons(v3, match v0.clone() {
        Adt9::C0(_, _, h1480, _, _, _, _, _, _, _) => {
            h1480
        }
    }), match v0.clone() {
        Adt9::C0(_, _, _, h1481, _, _, _, _, _, _) => {
            h1481
        }
    }, match v0 {
        Adt9::C0(_, _, _, _, _, _, _, h1482, _, _) => {
            h1482
        }
    })
}

pub fn f181(v0: Bytes, v1: Bytes) -> bool {
    let m1487 = {
        let a1484 = v0;
        let a1485 = 0u64;
        let a1486 = {
            let a1483 = v1.clone();
            length_bytes(a1483)
        };
        slice_bytes(a1484, a1485, a1486)
    };
    match m1487 {
        None => {
            false
        }
        Some(v2) => {
            let a1488 = v2;
            let a1489 = v1;
            equal(a1488, a1489)
        }
    }
}

pub fn f182(v0: Bytes) -> R<List<u64>> {
    Ok(f7({
        let m1495 = {
            let (h1491, _) = f201(Fn29::F202(v0.clone()), {
                let a1493 = {
                    let a1492 = v0;
                    length_bytes(a1492)
                };
                let a1494 = 1u64;
                nat_add(a1493, a1494)?
            }, Adt37::C0(0u64, List::<u64>::nil()))?;
            h1491
        };
        match m1495 {
            Adt37::C0(_, h1490) => {
                h1490
            }
        }
    }))
}

pub fn f183(v0: Bytes, v1: Adt9, v2: List<Adt11>, v3: u64, v4: Adt18) -> R<Adt9> {
    let v5: Bytes = f14(v0.clone(), v4.clone());
    let v6: Adt10 = f17(v4.clone());
    if f13(v5.clone(), f15(Str::lit("proof"))) {
        let m1496 = f16(v0, v6, 0u64, f15(Str::lit("`(` after `proof`")))?;
        match m1496 {
            Ok(v8) => {
                Ok(f70(v1.clone(), match v8 {
                    Adt19::C0(_, h1497) => {
                        (*h1497).clone()
                    }
                }, List::cons(Adt11::C0({
                    let a1498 = v3;
                    let a1499 = 1u64;
                    nat_add(a1498, a1499)?
                }), List::cons(Adt11::C17, v2)), match v1.clone() {
                    Adt9::C0(_, _, h1500, _, _, _, _, _, _, _) => {
                        h1500
                    }
                }, List::cons(Adt12::C4(match v1.clone() {
                    Adt9::C0(_, _, _, _, _, h1501, _, _, _, _) => {
                        h1501
                    }
                }), match v1.clone() {
                    Adt9::C0(_, _, _, h1502, _, _, _, _, _, _) => {
                        h1502
                    }
                }), match v1 {
                    Adt9::C0(_, _, _, _, _, _, _, h1503, _, _) => {
                        h1503
                    }
                }))
            }
            Err(v7) => {
                Ok(f65(v1, v7))
            }
        }
    } else {
        if f13(v5.clone(), f15(Str::lit("nat"))) {
            let m1504 = f16(v0.clone(), v6, 19u64, f15(Str::lit("a quoted number after `nat`")))?;
            match m1504 {
                Ok(v10) => {
                    f143(v1.clone(), match v10.clone() {
                        Adt19::C0(_, h1505) => {
                            (*h1505).clone()
                        }
                    }, v2, match v1.clone() {
                        Adt9::C0(_, _, h1506, _, _, _, _, _, _, _) => {
                            h1506
                        }
                    }, match v1.clone() {
                        Adt9::C0(_, _, _, h1507, _, _, _, _, _, _) => {
                            h1507
                        }
                    }, match v1 {
                        Adt9::C0(_, _, _, _, _, _, _, h1508, _, _) => {
                            h1508
                        }
                    }, Adt1::C7(f96(v0, {
                        let m1511 = match v10 {
                            Adt19::C0(h1510, _) => {
                                (*h1510).clone()
                            }
                        };
                        match m1511 {
                            Adt18::C0(_, h1509, _, _) => {
                                h1509
                            }
                        }
                    })?))
                }
                Err(v9) => {
                    Ok(f65(v1, v9))
                }
            }
        } else {
            if f13(v5.clone(), f15(Str::lit("const"))) {
                let m1512 = f16(v0.clone(), v6, 19u64, f15(Str::lit("a quoted name after `const`")))?;
                match m1512 {
                    Ok(v12) => {
                        let m1514 = f203(v0.clone(), match v12.clone() {
                            Adt19::C0(_, h1513) => {
                                (*h1513).clone()
                            }
                        }, v3)?;
                        match m1514 {
                            Ok(v14) => {
                                f143(v1.clone(), match v14.clone() {
                                    Adt38::C0(_, h1515) => {
                                        (*h1515).clone()
                                    }
                                }, v2, match v1.clone() {
                                    Adt9::C0(_, _, h1516, _, _, _, _, _, _, _) => {
                                        h1516
                                    }
                                }, match v1.clone() {
                                    Adt9::C0(_, _, _, h1517, _, _, _, _, _, _) => {
                                        h1517
                                    }
                                }, match v1 {
                                    Adt9::C0(_, _, _, _, _, _, _, h1518, _, _) => {
                                        h1518
                                    }
                                }, Adt1::C2(f96(v0, {
                                    let m1521 = match v12 {
                                        Adt19::C0(h1520, _) => {
                                            (*h1520).clone()
                                        }
                                    };
                                    match m1521 {
                                        Adt18::C0(_, h1519, _, _) => {
                                            h1519
                                        }
                                    }
                                })?, match v14 {
                                    Adt38::C0(h1522, _) => {
                                        h1522
                                    }
                                }))
                            }
                            Err(v13) => {
                                Ok(f65(v1, v13))
                            }
                        }
                    }
                    Err(v11) => {
                        Ok(f65(v1, v11))
                    }
                }
            } else {
                if f63(v5.clone(), f95()) {
                    Ok(f65(v1, f21(match v4 {
                        Adt18::C0(_, h1523, _, _) => {
                            h1523
                        }
                    }, f43(f43(f15(Str::lit("`")), v5), f15(Str::lit("` is a keyword; a term that begins with it is written in parentheses"))))))
                } else {
                    if f13(v5.clone(), f15(Str::lit("_"))) {
                        Ok(f65(v1, f21(match v4 {
                            Adt18::C0(_, h1524, _, _) => {
                                h1524
                            }
                        }, f15(Str::lit("`_` is the name of a binder, not a constant")))))
                    } else {
                        f204(v0, v1, v2, v3, v4, v5)
                    }
                }
            }
        }
    }
}

pub fn f184(v0: u64, v1: u64, v2: Option<Result<u64, Adt8>>) -> Option<Adt25> {
    Some(Adt25::C0(v0, v1, v2))
}

pub fn f185(v0: Bytes, v1: u64, v2: Adt29) -> R<Option<Adt29>> {
    let m1526 = match v2.clone() {
        Adt29::C0(_, _, h1525) => {
            h1525
        }
    };
    match m1526 {
        None => {
            let v4: u64 = match v2.clone() {
                Adt29::C0(h1527, _, _) => {
                    h1527
                }
            };
            let a1528 = v4;
            let a1529 = v1;
            if nat_lt(a1528, a1529) {
                let v5: u64 = f60(v0.clone(), v4)?;
                let a1530 = 0u64;
                let a1531 = v5;
                if nat_lt(a1530, a1531) {
                    Ok(Some(Adt29::C0({
                        let a1532 = v4;
                        let a1533 = v5;
                        nat_add(a1532, a1533)?
                    }, match v2 {
                        Adt29::C0(_, h1534, _) => {
                            h1534
                        }
                    }, None::<Adt8>)))
                } else {
                    if f130(v0.clone(), v4, 123u8) {
                        Ok(f205(v2, Adt28::C0, {
                            let a1535 = v4;
                            let a1536 = 1u64;
                            nat_add(a1535, a1536)?
                        }))
                    } else {
                        if f130(v0.clone(), v4, 125u8) {
                            Ok(f205(v2, Adt28::C1, {
                                let a1537 = v4;
                                let a1538 = 1u64;
                                nat_add(a1537, a1538)?
                            }))
                        } else {
                            if f130(v0.clone(), v4, 91u8) {
                                Ok(f205(v2, Adt28::C2, {
                                    let a1539 = v4;
                                    let a1540 = 1u64;
                                    nat_add(a1539, a1540)?
                                }))
                            } else {
                                if f130(v0.clone(), v4, 93u8) {
                                    Ok(f205(v2, Adt28::C3, {
                                        let a1541 = v4;
                                        let a1542 = 1u64;
                                        nat_add(a1541, a1542)?
                                    }))
                                } else {
                                    if f130(v0.clone(), v4, 40u8) {
                                        Ok(f205(v2, Adt28::C4, {
                                            let a1543 = v4;
                                            let a1544 = 1u64;
                                            nat_add(a1543, a1544)?
                                        }))
                                    } else {
                                        if f130(v0.clone(), v4, 41u8) {
                                            Ok(f205(v2, Adt28::C5, {
                                                let a1545 = v4;
                                                let a1546 = 1u64;
                                                nat_add(a1545, a1546)?
                                            }))
                                        } else {
                                            if f130(v0.clone(), v4, 44u8) {
                                                Ok(f205(v2, Adt28::C6, {
                                                    let a1547 = v4;
                                                    let a1548 = 1u64;
                                                    nat_add(a1547, a1548)?
                                                }))
                                            } else {
                                                if f130(v0.clone(), v4, 59u8) {
                                                    Ok(f205(v2, Adt28::C10, {
                                                        let a1549 = v4;
                                                        let a1550 = 1u64;
                                                        nat_add(a1549, a1550)?
                                                    }))
                                                } else {
                                                    if f130(v0.clone(), v4, 58u8) {
                                                        f206(v0, v2)
                                                    } else {
                                                        if f130(v0.clone(), v4, 34u8) {
                                                            f207(v0, v1, v2)
                                                        } else {
                                                            f208(v0, v1, v2)
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                Ok(None::<Adt29>)
            }
        }
        Some(_) => {
            Ok(None::<Adt29>)
        }
    }
}

pub fn f186(v0: Fn25, p1554: List<Adt27>, p1555: List<Adt27>) -> List<Adt27> {
    let m1553 = (p1554, p1555);
    {
        let mut m1553 = m1553;
        loop {
            let step = {
                let (v1, v2) = m1553;
                let m1551 = v2;
                match m1551.uncons() {
                    None => {
                        Err::<(List<Adt27>, List<Adt27>), List<Adt27>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt27>, List<Adt27>), List<Adt27>>(({
                            let c1552: Fn25 = v0.clone();
                            c1552.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1553 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f187(v0: List<Adt27>, v1: Adt27) -> List<Adt27> {
    List::cons(v1, v0)
}

pub fn f188(v0: Fn26, p1560: u64, p1561: Adt30) -> R<(Adt30, bool)> {
    let m1559 = (p1560, p1561);
    {
        let mut m1559 = m1559;
        loop {
            let step = {
                let (v1, v2) = m1559;
                let m1556 = v1;
                if m1556 == 0 {
                    Err::<(u64, Adt30), R<(Adt30, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1556 - 1;
                    let m1558 = {
                        let c1557: Fn26 = v0.clone();
                        c1557.apply(v2.clone())?
                    };
                    match m1558 {
                        None => {
                            Err::<(u64, Adt30), R<(Adt30, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt30), R<(Adt30, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1559 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f189(v0: u64, v1: List<Adt27>, v2: Adt30) -> R<Option<Adt30>> {
    f209(v1, v0, v2)
}

pub fn f190(v0: List<Adt27>, v1: u64) -> Option<Adt27> {
    let a1562 = v0;
    let a1563 = v1;
    index_list(a1562, a1563)
}

pub fn f191(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m1564 = f210(v0.clone(), v1)?;
    match m1564 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            let m1567 = f210(v0.clone(), {
                let a1565 = v1;
                let a1566 = 1u64;
                nat_add(a1565, a1566)?
            })?;
            match m1567 {
                None => {
                    Ok(None::<u64>)
                }
                Some(v3) => {
                    let m1570 = f210(v0.clone(), {
                        let a1568 = v1;
                        let a1569 = 2u64;
                        nat_add(a1568, a1569)?
                    })?;
                    match m1570 {
                        None => {
                            Ok(None::<u64>)
                        }
                        Some(v4) => {
                            let m1573 = f210(v0, {
                                let a1571 = v1;
                                let a1572 = 3u64;
                                nat_add(a1571, a1572)?
                            })?;
                            match m1573 {
                                None => {
                                    Ok(None::<u64>)
                                }
                                Some(v5) => {
                                    Ok(Some({
                                        let a1584 = {
                                            let a1582 = {
                                                let a1580 = {
                                                    let a1578 = {
                                                        let a1576 = {
                                                            let a1574 = v2;
                                                            let a1575 = 16u64;
                                                            nat_mul(a1574, a1575)?
                                                        };
                                                        let a1577 = v3;
                                                        nat_add(a1576, a1577)?
                                                    };
                                                    let a1579 = 16u64;
                                                    nat_mul(a1578, a1579)?
                                                };
                                                let a1581 = v4;
                                                nat_add(a1580, a1581)?
                                            };
                                            let a1583 = 16u64;
                                            nat_mul(a1582, a1583)?
                                        };
                                        let a1585 = v5;
                                        nat_add(a1584, a1585)?
                                    }))
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f192(v0: u64) -> Bytes {
    f165(f165(f211(v0, 4096u64), f211(v0, 256u64)), f165(f211(v0, 16u64), f212(v0)))
}

pub fn f193(v0: u64) -> R<Bytes> {
    let a1586 = v0;
    let a1587 = 128u64;
    if nat_lt(a1586, a1587) {
        Ok(f162(v0))
    } else {
        let a1588 = v0;
        let a1589 = 2048u64;
        if nat_lt(a1588, a1589) {
            Ok(f165(f162({
                let a1593 = 192u64;
                let a1594 = {
                    let a1590 = v0;
                    let a1591 = 64u64;
                    let a1592 = 0u64;
                    nat_quot(a1590, a1591, a1592)
                };
                nat_add(a1593, a1594)?
            }), f162({
                let a1598 = 128u64;
                let a1599 = {
                    let a1595 = v0;
                    let a1596 = 64u64;
                    let a1597 = 0u64;
                    nat_rem(a1595, a1596, a1597)
                };
                nat_add(a1598, a1599)?
            })))
        } else {
            let a1600 = v0;
            let a1601 = 65536u64;
            if nat_lt(a1600, a1601) {
                Ok(f165(f162({
                    let a1605 = 224u64;
                    let a1606 = {
                        let a1602 = v0;
                        let a1603 = 4096u64;
                        let a1604 = 0u64;
                        nat_quot(a1602, a1603, a1604)
                    };
                    nat_add(a1605, a1606)?
                }), f165(f162({
                    let a1613 = 128u64;
                    let a1614 = {
                        let a1610 = {
                            let a1607 = v0;
                            let a1608 = 64u64;
                            let a1609 = 0u64;
                            nat_quot(a1607, a1608, a1609)
                        };
                        let a1611 = 64u64;
                        let a1612 = 0u64;
                        nat_rem(a1610, a1611, a1612)
                    };
                    nat_add(a1613, a1614)?
                }), f162({
                    let a1618 = 128u64;
                    let a1619 = {
                        let a1615 = v0;
                        let a1616 = 64u64;
                        let a1617 = 0u64;
                        nat_rem(a1615, a1616, a1617)
                    };
                    nat_add(a1618, a1619)?
                }))))
            } else {
                Ok(f165(f162({
                    let a1623 = 240u64;
                    let a1624 = {
                        let a1620 = v0;
                        let a1621 = 262144u64;
                        let a1622 = 0u64;
                        nat_quot(a1620, a1621, a1622)
                    };
                    nat_add(a1623, a1624)?
                }), f165(f162({
                    let a1631 = 128u64;
                    let a1632 = {
                        let a1628 = {
                            let a1625 = v0;
                            let a1626 = 4096u64;
                            let a1627 = 0u64;
                            nat_quot(a1625, a1626, a1627)
                        };
                        let a1629 = 64u64;
                        let a1630 = 0u64;
                        nat_rem(a1628, a1629, a1630)
                    };
                    nat_add(a1631, a1632)?
                }), f165(f162({
                    let a1639 = 128u64;
                    let a1640 = {
                        let a1636 = {
                            let a1633 = v0;
                            let a1634 = 64u64;
                            let a1635 = 0u64;
                            nat_quot(a1633, a1634, a1635)
                        };
                        let a1637 = 64u64;
                        let a1638 = 0u64;
                        nat_rem(a1636, a1637, a1638)
                    };
                    nat_add(a1639, a1640)?
                }), f162({
                    let a1644 = 128u64;
                    let a1645 = {
                        let a1641 = v0;
                        let a1642 = 64u64;
                        let a1643 = 0u64;
                        nat_rem(a1641, a1642, a1643)
                    };
                    nat_add(a1644, a1645)?
                })))))
            }
        }
    }
}

pub fn f194(v0: u64) -> Bytes {
    f165(f165(f134(Str::lit("`\\U")), f165(f192({
        let a1646 = v0;
        let a1647 = 65536u64;
        let a1648 = 0u64;
        nat_quot(a1646, a1647, a1648)
    }), f192(v0))), f134(Str::lit("` is not a Unicode scalar value")))
}

pub fn f195(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a1649 = v2;
    let a1650 = v1;
    if nat_lt(a1649, a1650) {
        let v3: u64 = f132(v0, v2)?;
        let a1651 = v3;
        let a1652 = 32u64;
        if nat_lt(a1651, a1652) {
            Ok(None::<u64>)
        } else {
            let a1653 = v3;
            let a1654 = 34u64;
            if nat_eq(a1653, a1654) {
                Ok(None::<u64>)
            } else {
                let a1655 = v3;
                let a1656 = 92u64;
                if nat_eq(a1655, a1656) {
                    Ok(None::<u64>)
                } else {
                    Ok(Some({
                        let a1657 = v2;
                        let a1658 = 1u64;
                        nat_add(a1657, a1658)?
                    }))
                }
            }
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f196(v0: Fn27, p1663: u64, p1664: Adt33) -> R<(Adt33, bool)> {
    let m1662 = (p1663, p1664);
    {
        let mut m1662 = m1662;
        loop {
            let step = {
                let (v1, v2) = m1662;
                let m1659 = v1;
                if m1659 == 0 {
                    Err::<(u64, Adt33), R<(Adt33, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1659 - 1;
                    let m1661 = {
                        let c1660: Fn27 = v0.clone();
                        c1660.apply(v2.clone())?
                    };
                    match m1661 {
                        None => {
                            Err::<(u64, Adt33), R<(Adt33, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt33), R<(Adt33, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1662 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f197(v0: Bytes, v1: Adt33) -> R<Option<Adt33>> {
    f213(v0, v1)
}

pub fn f198(v0: Fn28, p1669: u64, p1670: Adt36) -> R<(Adt36, bool)> {
    let m1668 = (p1669, p1670);
    {
        let mut m1668 = m1668;
        loop {
            let step = {
                let (v1, v2) = m1668;
                let m1665 = v1;
                if m1665 == 0 {
                    Err::<(u64, Adt36), R<(Adt36, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1665 - 1;
                    let m1667 = {
                        let c1666: Fn28 = v0.clone();
                        c1666.apply(v2.clone())?
                    };
                    match m1667 {
                        None => {
                            Err::<(u64, Adt36), R<(Adt36, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt36), R<(Adt36, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1668 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f199(v0: Bytes, v1: Adt36) -> R<Option<Adt36>> {
    f214(v0, v1)
}

pub fn f200(v0: List<Adt4>) -> List<Adt4> {
    f215(Fn30::F216, List::<Adt4>::nil(), v0)
}

pub fn f201(v0: Fn29, p1675: u64, p1676: Adt37) -> R<(Adt37, bool)> {
    let m1674 = (p1675, p1676);
    {
        let mut m1674 = m1674;
        loop {
            let step = {
                let (v1, v2) = m1674;
                let m1671 = v1;
                if m1671 == 0 {
                    Err::<(u64, Adt37), R<(Adt37, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1671 - 1;
                    let m1673 = {
                        let c1672: Fn29 = v0.clone();
                        c1672.apply(v2.clone())?
                    };
                    match m1673 {
                        None => {
                            Err::<(u64, Adt37), R<(Adt37, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt37), R<(Adt37, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1674 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f202(v0: Bytes, v1: Adt37) -> R<Option<Adt37>> {
    f217(v0, v1)
}

pub fn f203(v0: Bytes, v1: Adt10, v2: u64) -> R<Result<Adt38, Adt8>> {
    let m1678 = f11(v0.clone(), match v1.clone() {
        Adt10::C0(h1677, _) => {
            h1677
        }
    })?;
    match m1678 {
        Ok(v4) => {
            let a1680 = match v4.clone() {
                Adt18::C0(h1679, _, _, _) => {
                    h1679
                }
            };
            let a1681 = 14u64;
            if nat_eq(a1680, a1681) {
                let v5: Adt39 = {
                    let (h1682, _) = f218(Fn31::F219(v2, v0.clone()), {
                        let a1684 = {
                            let a1683 = v0.clone();
                            length_bytes(a1683)
                        };
                        let a1685 = 2u64;
                        nat_add(a1684, a1685)?
                    }, Adt39::C0(List::<Adt2>::nil(), std::rc::Rc::new(f17(v4)), false, None::<Adt8>))?;
                    h1682
                };
                let m1687 = match v5.clone() {
                    Adt39::C0(_, _, _, h1686) => {
                        h1686
                    }
                };
                match m1687 {
                    None => {
                        let m1689 = f16(v0, match v5.clone() {
                            Adt39::C0(_, h1688, _, _) => {
                                (*h1688).clone()
                            }
                        }, 3u64, f15(Str::lit("`}` after the levels")))?;
                        match m1689 {
                            Ok(v7) => {
                                Ok(Ok::<Adt38, Adt8>(Adt38::C0(f220(match v5 {
                                    Adt39::C0(h1690, _, _, _) => {
                                        h1690
                                    }
                                }), std::rc::Rc::new(match v7 {
                                    Adt19::C0(_, h1691) => {
                                        (*h1691).clone()
                                    }
                                }))))
                            }
                            Err(v8) => {
                                Ok(Err::<Adt38, Adt8>(v8))
                            }
                        }
                    }
                    Some(v6) => {
                        Ok(Err::<Adt38, Adt8>(v6))
                    }
                }
            } else {
                Ok(Ok::<Adt38, Adt8>(Adt38::C0(List::<Adt2>::nil(), std::rc::Rc::new(v1))))
            }
        }
        Err(v3) => {
            Ok(Err::<Adt38, Adt8>(v3))
        }
    }
}

pub fn f204(v0: Bytes, v1: Adt9, v2: List<Adt11>, v3: u64, v4: Adt18, v5: Bytes) -> R<Adt9> {
    let v6: Adt10 = f17(v4.clone());
    let m1693 = f221(match v1.clone() {
        Adt9::C0(_, _, _, _, _, _, _, h1692, _, _) => {
            h1692
        }
    }, v5.clone())?;
    match m1693 {
        None => {
            let m1703 = f203(v0, v6, v3)?;
            match m1703 {
                Ok(v11) => {
                    f143(v1.clone(), match v11.clone() {
                        Adt38::C0(_, h1704) => {
                            (*h1704).clone()
                        }
                    }, v2, match v1.clone() {
                        Adt9::C0(_, _, h1705, _, _, _, _, _, _, _) => {
                            h1705
                        }
                    }, match v1.clone() {
                        Adt9::C0(_, _, _, h1706, _, _, _, _, _, _) => {
                            h1706
                        }
                    }, match v1 {
                        Adt9::C0(_, _, _, _, _, _, _, h1707, _, _) => {
                            h1707
                        }
                    }, Adt1::C2(v5, match v11 {
                        Adt38::C0(h1708, _) => {
                            h1708
                        }
                    }))
                }
                Err(v10) => {
                    Ok(f65(v1, v10))
                }
            }
        }
        Some(v7) => {
            let m1695 = f11(v0, match v6.clone() {
                Adt10::C0(h1694, _) => {
                    h1694
                }
            })?;
            match m1695 {
                Ok(v9) => {
                    let a1697 = match v9 {
                        Adt18::C0(h1696, _, _, _) => {
                            h1696
                        }
                    };
                    let a1698 = 14u64;
                    if nat_eq(a1697, a1698) {
                        Ok(f65(v1, f21(match v4 {
                            Adt18::C0(_, _, h1699, _) => {
                                h1699
                            }
                        }, f43(f43(f15(Str::lit("`")), v5), f15(Str::lit("` is a bound variable and has no universe levels"))))))
                    } else {
                        f143(v1.clone(), v6, v2, match v1.clone() {
                            Adt9::C0(_, _, h1700, _, _, _, _, _, _, _) => {
                                h1700
                            }
                        }, match v1.clone() {
                            Adt9::C0(_, _, _, h1701, _, _, _, _, _, _) => {
                                h1701
                            }
                        }, match v1 {
                            Adt9::C0(_, _, _, _, _, _, _, h1702, _, _) => {
                                h1702
                            }
                        }, Adt1::C0(v7))
                    }
                }
                Err(v8) => {
                    Ok(f65(v1, v8))
                }
            }
        }
    }
}

pub fn f205(v0: Adt29, v1: Adt28, v2: u64) -> Option<Adt29> {
    Some(Adt29::C0(v2, List::cons(Adt27::C0(std::rc::Rc::new(v1), match v0.clone() {
        Adt29::C0(h1709, _, _) => {
            h1709
        }
    }, v2), match v0 {
        Adt29::C0(_, h1710, _) => {
            h1710
        }
    }), None::<Adt8>))
}

pub fn f206(v0: Bytes, v1: Adt29) -> R<Option<Adt29>> {
    let v2: u64 = match v1.clone() {
        Adt29::C0(h1711, _, _) => {
            h1711
        }
    };
    if f130(v0.clone(), {
        let a1712 = v2;
        let a1713 = 1u64;
        nat_add(a1712, a1713)?
    }, 61u8) {
        Ok(f205(v1, Adt28::C8, {
            let a1714 = v2;
            let a1715 = 2u64;
            nat_add(a1714, a1715)?
        }))
    } else {
        if f130(v0, {
            let a1716 = v2;
            let a1717 = 1u64;
            nat_add(a1716, a1717)?
        }, 58u8) {
            Ok(f205(v1, Adt28::C9, {
                let a1718 = v2;
                let a1719 = 2u64;
                nat_add(a1718, a1719)?
            }))
        } else {
            Ok(f205(v1, Adt28::C7, {
                let a1720 = v2;
                let a1721 = 1u64;
                nat_add(a1720, a1721)?
            }))
        }
    }
}

pub fn f207(v0: Bytes, v1: u64, v2: Adt29) -> R<Option<Adt29>> {
    let v3: u64 = match v2.clone() {
        Adt29::C0(h1722, _, _) => {
            h1722
        }
    };
    let v4: Adt20 = f58(v0, v1, v3)?;
    let m1724 = match v4.clone() {
        Adt20::C0(_, _, _, h1723) => {
            h1723
        }
    };
    match m1724 {
        None => {
            if match v4.clone() {
                Adt20::C0(_, _, h1726, _) => {
                    h1726
                }
            } {
                Ok(f205(v2, Adt28::C11(f222(match v4.clone() {
                    Adt20::C0(_, h1727, _, _) => {
                        h1727
                    }
                })), match v4 {
                    Adt20::C0(h1728, _, _, _) => {
                        h1728
                    }
                }))
            } else {
                Ok(Some(Adt29::C0(v3, match v2 {
                    Adt29::C0(_, h1729, _) => {
                        h1729
                    }
                }, Some(f167(v3, f134(Str::lit("unterminated string")))))))
            }
        }
        Some(v5) => {
            Ok(Some(Adt29::C0(v3, match v2 {
                Adt29::C0(_, h1725, _) => {
                    h1725
                }
            }, Some(v5))))
        }
    }
}

pub fn f208(v0: Bytes, v1: u64, v2: Adt29) -> R<Option<Adt29>> {
    let v3: u64 = match v2.clone() {
        Adt29::C0(h1730, _, _) => {
            h1730
        }
    };
    let v4: u64 = f223(v0.clone(), v1, v3)?;
    Ok(f205(v2, Adt28::C12(f44(v0, v3, {
        let a1731 = v4;
        let a1732 = v3;
        nat_sub(a1731, a1732)
    })), v4))
}

pub fn f209(v0: List<Adt27>, v1: u64, v2: Adt30) -> R<Option<Adt30>> {
    let m1734 = match v2.clone() {
        Adt30::C0(_, _, _, _, _, h1733) => {
            h1733
        }
    };
    match m1734 {
        None => {
            let a1736 = match v2.clone() {
                Adt30::C0(_, _, h1735, _, _, _) => {
                    h1735
                }
            };
            let a1737 = 9u64;
            if nat_eq(a1736, a1737) {
                Ok(None::<Adt30>)
            } else {
                Ok(Some(f224(v0, v1, v2)?))
            }
        }
        Some(_) => {
            Ok(None::<Adt30>)
        }
    }
}

pub fn f210(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m1738 = f57(v0, v1);
    match m1738 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            f225(v2)
        }
    }
}

pub fn f211(v0: u64, v1: u64) -> Bytes {
    f212({
        let a1739 = v0;
        let a1740 = v1;
        let a1741 = 0u64;
        nat_quot(a1739, a1740, a1741)
    })
}

pub fn f212(v0: u64) -> Bytes {
    f44(Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]), {
        let a1742 = v0;
        let a1743 = 16u64;
        let a1744 = 0u64;
        nat_rem(a1742, a1743, a1744)
    }, 1u64)
}

pub fn f213(v0: Bytes, v1: Adt33) -> R<Option<Adt33>> {
    let m1746 = match v1.clone() {
        Adt33::C0(_, _, _, h1745) => {
            h1745
        }
    };
    match m1746 {
        None => {
            let m1748 = match v1.clone() {
                Adt33::C0(_, h1747, _, _) => {
                    h1747
                }
            };
            match m1748.uncons() {
                None => {
                    Ok(None::<Adt33>)
                }
                Some((v3, v4)) => {
                    let v5: Adt10 = match v1.clone() {
                        Adt33::C0(h1749, _, _, _) => {
                            (*h1749).clone()
                        }
                    };
                    Ok(Some({
                        let m1750 = v3;
                        match m1750 {
                            Adt34::C0(v6) => {
                                f226(v1.clone(), v5, List::cons(Adt34::C1(v6), List::cons(Adt34::C2, v4)), match v1 {
                                    Adt33::C0(_, _, h1751, _) => {
                                        h1751
                                    }
                                })
                            }
                            Adt34::C1(v7) => {
                                f227(v0, v1, v4, v7)?
                            }
                            Adt34::C2 => {
                                let m1764 = f11(v0.clone(), match v5.clone() {
                                    Adt10::C0(h1763, _) => {
                                        h1763
                                    }
                                })?;
                                match m1764 {
                                    Ok(v18) => {
                                        let a1766 = match v18.clone() {
                                            Adt18::C0(h1765, _, _, _) => {
                                                h1765
                                            }
                                        };
                                        let a1767 = 12u64;
                                        if nat_eq(a1766, a1767) {
                                            let v19: Adt10 = f17(v18);
                                            let m1769 = f11(v0.clone(), match v19.clone() {
                                                Adt10::C0(h1768, _) => {
                                                    h1768
                                                }
                                            })?;
                                            match m1769 {
                                                Ok(v21) => {
                                                    let m1770 = f178(v0, v19, f15(Str::lit("a number after `+`")))?;
                                                    match m1770 {
                                                        Ok(v22) => {
                                                            let a1772 = 1024u64;
                                                            let a1773 = match v22.clone() {
                                                                Adt35::C0(h1771, _) => {
                                                                    h1771
                                                                }
                                                            };
                                                            if nat_lt(a1772, a1773) {
                                                                f228(v1, f21(match v21 {
                                                                    Adt18::C0(_, h1774, _, _) => {
                                                                        h1774
                                                                    }
                                                                }, f15(Str::lit("a level is raised by at most 1024 at once"))))
                                                            } else {
                                                                f226(v1.clone(), match v22.clone() {
                                                                    Adt35::C0(_, h1775) => {
                                                                        (*h1775).clone()
                                                                    }
                                                                }, List::cons(Adt34::C2, v4), f230(match v1 {
                                                                    Adt33::C0(_, _, h1776, _) => {
                                                                        h1776
                                                                    }
                                                                }, match v22 {
                                                                    Adt35::C0(h1777, _) => {
                                                                        h1777
                                                                    }
                                                                }))
                                                            }
                                                        }
                                                        Err(v23) => {
                                                            f228(v1, v23)
                                                        }
                                                    }
                                                }
                                                Err(v20) => {
                                                    f228(v1, v20)
                                                }
                                            }
                                        } else {
                                            f226(v1.clone(), v5, v4, match v1 {
                                                Adt33::C0(_, _, h1778, _) => {
                                                    h1778
                                                }
                                            })
                                        }
                                    }
                                    Err(v17) => {
                                        f228(v1, v17)
                                    }
                                }
                            }
                            Adt34::C3 => {
                                let m1752 = f16(v0, v5, 1u64, f15(Str::lit("`)`")))?;
                                match m1752 {
                                    Ok(v8) => {
                                        f226(v1.clone(), match v8 {
                                            Adt19::C0(_, h1753) => {
                                                (*h1753).clone()
                                            }
                                        }, v4, match v1 {
                                            Adt33::C0(_, _, h1754, _) => {
                                                h1754
                                            }
                                        })
                                    }
                                    Err(v9) => {
                                        f228(v1, v9)
                                    }
                                }
                            }
                            Adt34::C4(v10, v11) => {
                                let m1755 = f16(v0, v5, 6u64, f15(Str::lit("`,`")))?;
                                match m1755 {
                                    Ok(v12) => {
                                        f226(v1.clone(), match v12 {
                                            Adt19::C0(_, h1756) => {
                                                (*h1756).clone()
                                            }
                                        }, List::cons(Adt34::C0({
                                            let a1757 = v10;
                                            let a1758 = 1u64;
                                            nat_add(a1757, a1758)?
                                        }), List::cons(Adt34::C5(v11), v4)), match v1 {
                                            Adt33::C0(_, _, h1759, _) => {
                                                h1759
                                            }
                                        })
                                    }
                                    Err(v13) => {
                                        f228(v1, v13)
                                    }
                                }
                            }
                            Adt34::C5(v14) => {
                                let m1760 = f16(v0, v5, 1u64, f15(Str::lit("`)`")))?;
                                match m1760 {
                                    Ok(v15) => {
                                        f226(v1.clone(), match v15 {
                                            Adt19::C0(_, h1761) => {
                                                (*h1761).clone()
                                            }
                                        }, v4, f229(match v1 {
                                            Adt33::C0(_, _, h1762, _) => {
                                                h1762
                                            }
                                        }, v14))
                                    }
                                    Err(v16) => {
                                        f228(v1, v16)
                                    }
                                }
                            }
                        }
                    }))
                }
            }
        }
        Some(_) => {
            Ok(None::<Adt33>)
        }
    }
}

pub fn f214(v0: Bytes, v1: Adt36) -> R<Option<Adt36>> {
    if match v1.clone() {
        Adt36::C0(_, _, h1779, _) => {
            h1779
        }
    } {
        Ok(None::<Adt36>)
    } else {
        Ok(Some({
            let m1783 = f11(v0.clone(), {
                let m1782 = match v1.clone() {
                    Adt36::C0(_, h1781, _, _) => {
                        (*h1781).clone()
                    }
                };
                match m1782 {
                    Adt10::C0(h1780, _) => {
                        h1780
                    }
                }
            })?;
            match m1783 {
                Ok(v3) => {
                    let a1785 = match v3 {
                        Adt18::C0(h1784, _, _, _) => {
                            h1784
                        }
                    };
                    let a1786 = 5u64;
                    if nat_eq(a1785, a1786) {
                        Adt36::C0(match v1.clone() {
                            Adt36::C0(h1787, _, _, _) => {
                                h1787
                            }
                        }, std::rc::Rc::new(match v1 {
                            Adt36::C0(_, h1788, _, _) => {
                                (*h1788).clone()
                            }
                        }), true, None::<Adt8>)
                    } else {
                        let m1790 = f74(v0.clone(), match v1.clone() {
                            Adt36::C0(_, h1789, _, _) => {
                                (*h1789).clone()
                            }
                        }, f15(Str::lit("an entry's key")))?;
                        match m1790 {
                            Ok(v5) => {
                                let m1792 = f16(v0.clone(), match v5.clone() {
                                    Adt21::C0(_, h1791) => {
                                        (*h1791).clone()
                                    }
                                }, 8u64, f15(Str::lit("`:=` after the key")))?;
                                match m1792 {
                                    Ok(v7) => {
                                        let m1796 = f11(v0.clone(), {
                                            let m1795 = match v7.clone() {
                                                Adt19::C0(_, h1794) => {
                                                    (*h1794).clone()
                                                }
                                            };
                                            match m1795 {
                                                Adt10::C0(h1793, _) => {
                                                    h1793
                                                }
                                            }
                                        })?;
                                        match m1796 {
                                            Ok(v9) => {
                                                let a1798 = match v9.clone() {
                                                    Adt18::C0(h1797, _, _, _) => {
                                                        h1797
                                                    }
                                                };
                                                let a1799 = 20u64;
                                                if nat_eq(a1798, a1799) {
                                                    let m1801 = f232(v0.clone(), match v7 {
                                                        Adt19::C0(_, h1800) => {
                                                            (*h1800).clone()
                                                        }
                                                    }, v9)?;
                                                    match m1801 {
                                                        Ok(v11) => {
                                                            let v12: List<Adt4> = List::cons(Adt4::C0(match v5 {
                                                                Adt21::C0(h1802, _) => {
                                                                    h1802
                                                                }
                                                            }, std::rc::Rc::new({
                                                                let (h1803, _) = v11.clone();
                                                                h1803
                                                            })), match v1.clone() {
                                                                Adt36::C0(h1804, _, _, _) => {
                                                                    h1804
                                                                }
                                                            });
                                                            let m1808 = f11(v0, {
                                                                let m1807 = {
                                                                    let (_, h1806) = v11.clone();
                                                                    h1806
                                                                };
                                                                match m1807 {
                                                                    Adt10::C0(h1805, _) => {
                                                                        h1805
                                                                    }
                                                                }
                                                            })?;
                                                            match m1808 {
                                                                Ok(v14) => {
                                                                    let a1810 = match v14.clone() {
                                                                        Adt18::C0(h1809, _, _, _) => {
                                                                            h1809
                                                                        }
                                                                    };
                                                                    let a1811 = 6u64;
                                                                    if nat_eq(a1810, a1811) {
                                                                        Adt36::C0(v12, std::rc::Rc::new(f17(v14)), false, None::<Adt8>)
                                                                    } else {
                                                                        Adt36::C0(v12, std::rc::Rc::new({
                                                                            let (_, h1812) = v11;
                                                                            h1812
                                                                        }), true, None::<Adt8>)
                                                                    }
                                                                }
                                                                Err(v13) => {
                                                                    f231(v1, v13)
                                                                }
                                                            }
                                                        }
                                                        Err(v10) => {
                                                            f231(v1, v10)
                                                        }
                                                    }
                                                } else {
                                                    f231(v1, f21(match v9 {
                                                        Adt18::C0(_, h1813, _, _) => {
                                                            h1813
                                                        }
                                                    }, f15(Str::lit("expected the type of the value"))))
                                                }
                                            }
                                            Err(v8) => {
                                                f231(v1, v8)
                                            }
                                        }
                                    }
                                    Err(v6) => {
                                        f231(v1, v6)
                                    }
                                }
                            }
                            Err(v4) => {
                                f231(v1, v4)
                            }
                        }
                    }
                }
                Err(v2) => {
                    f231(v1, v2)
                }
            }
        }))
    }
}

pub fn f215(v0: Fn30, p1817: List<Adt4>, p1818: List<Adt4>) -> List<Adt4> {
    let m1816 = (p1817, p1818);
    {
        let mut m1816 = m1816;
        loop {
            let step = {
                let (v1, v2) = m1816;
                let m1814 = v2;
                match m1814.uncons() {
                    None => {
                        Err::<(List<Adt4>, List<Adt4>), List<Adt4>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt4>, List<Adt4>), List<Adt4>>(({
                            let c1815: Fn30 = v0.clone();
                            c1815.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1816 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f216(v0: List<Adt4>, v1: Adt4) -> List<Adt4> {
    List::cons(v1, v0)
}

pub fn f217(v0: Bytes, v1: Adt37) -> R<Option<Adt37>> {
    let v2: u64 = match v1.clone() {
        Adt37::C0(h1819, _) => {
            h1819
        }
    };
    let v3: u64 = f34(v0.clone(), v2)?;
    let a1820 = 256u64;
    let a1821 = v3;
    if nat_le(a1820, a1821) {
        Ok(None::<Adt37>)
    } else {
        let v4: u64 = f45(v3);
        let v5: u64 = {
            let a1822 = v4;
            let a1823 = 1u64;
            if nat_eq(a1822, a1823) {
                v3
            } else {
                let a1824 = v4;
                let a1825 = 2u64;
                if nat_eq(a1824, a1825) {
                    let a1826 = v3;
                    let a1827 = 192u64;
                    nat_sub(a1826, a1827)
                } else {
                    let a1828 = v4;
                    let a1829 = 3u64;
                    if nat_eq(a1828, a1829) {
                        let a1830 = v3;
                        let a1831 = 224u64;
                        nat_sub(a1830, a1831)
                    } else {
                        let a1832 = v3;
                        let a1833 = 240u64;
                        nat_sub(a1832, a1833)
                    }
                }
            }
        };
        Ok(Some(Adt37::C0({
            let a1834 = v2;
            let a1835 = v4;
            nat_add(a1834, a1835)?
        }, List::cons({
            let m1839 = f233(Fn32::F234(v2, v0), {
                let a1837 = v4;
                let a1838 = 1u64;
                nat_sub(a1837, a1838)
            }, Adt24::C0(v5, 1u64))?;
            match m1839 {
                Adt24::C0(h1836, _) => {
                    h1836
                }
            }
        }, match v1 {
            Adt37::C0(_, h1840) => {
                h1840
            }
        }))))
    }
}

pub fn f218(v0: Fn31, p1845: u64, p1846: Adt39) -> R<(Adt39, bool)> {
    let m1844 = (p1845, p1846);
    {
        let mut m1844 = m1844;
        loop {
            let step = {
                let (v1, v2) = m1844;
                let m1841 = v1;
                if m1841 == 0 {
                    Err::<(u64, Adt39), R<(Adt39, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1841 - 1;
                    let m1843 = {
                        let c1842: Fn31 = v0.clone();
                        c1842.apply(v2.clone())?
                    };
                    match m1843 {
                        None => {
                            Err::<(u64, Adt39), R<(Adt39, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt39), R<(Adt39, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1844 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f219(v0: u64, v1: Bytes, v2: Adt39) -> R<Option<Adt39>> {
    f235(v1, v0, v2)
}

pub fn f220(v0: List<Adt2>) -> List<Adt2> {
    f236(Fn33::F237, List::<Adt2>::nil(), v0)
}

pub fn f221(v0: List<Bytes>, v1: Bytes) -> R<Option<u64>> {
    let m1848 = f238(Fn34::F239(v1), Adt40::C0(0u64, None::<u64>), v0)?;
    match m1848 {
        Adt40::C0(_, h1847) => {
            Ok(h1847)
        }
    }
}

pub fn f222(v0: List<Bytes>) -> Bytes {
    f240(f241(v0))
}

pub fn f223(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h1849, _) = f55(Fn9::F242(v1, v0), {
        let a1850 = v1;
        let a1851 = v2;
        nat_sub(a1850, a1851)
    }, v2)?;
    Ok(h1849)
}

pub fn f224(v0: List<Adt27>, v1: u64, v2: Adt30) -> R<Adt30> {
    let v3: u64 = match v2.clone() {
        Adt30::C0(_, _, h1852, _, _, _) => {
            h1852
        }
    };
    let a1853 = v3;
    let a1854 = 0u64;
    if nat_eq(a1853, a1854) {
        f243(v0, v1, v2)
    } else {
        let a1855 = v3;
        let a1856 = 1u64;
        if nat_eq(a1855, a1856) {
            f244(v0, v2)
        } else {
            let a1857 = v3;
            let a1858 = 2u64;
            if nat_eq(a1857, a1858) {
                f245(v0, v1, v2)
            } else {
                let a1859 = v3;
                let a1860 = 3u64;
                if nat_eq(a1859, a1860) {
                    f246(v0, v2)
                } else {
                    let a1861 = v3;
                    let a1862 = 4u64;
                    if nat_eq(a1861, a1862) {
                        f247(v0, v1, v2, 3u64, f158(Str::lit("expected `,` or `]`")))
                    } else {
                        f247(v0, v1, v2, 1u64, f158(Str::lit("expected `,` or `}`")))
                    }
                }
            }
        }
    }
}

pub fn f225(v0: u8) -> R<Option<u64>> {
    let v2: u64 = {
        let v1: u8 = v0;
        let a1907 = {
            let a1883 = {
                let a1871 = {
                    let a1865 = {
                        let a1863 = v1;
                        let a1864 = 128u8;
                        fixed_u8::bit_and(a1863, a1864)
                    };
                    let a1866 = 128u8;
                    if equal(a1865, a1866) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a1872 = {
                    let a1869 = {
                        let a1867 = v1;
                        let a1868 = 64u8;
                        fixed_u8::bit_and(a1867, a1868)
                    };
                    let a1870 = 64u8;
                    if equal(a1869, a1870) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1871, a1872)?
            };
            let a1884 = {
                let a1881 = {
                    let a1875 = {
                        let a1873 = v1;
                        let a1874 = 32u8;
                        fixed_u8::bit_and(a1873, a1874)
                    };
                    let a1876 = 32u8;
                    if equal(a1875, a1876) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a1882 = {
                    let a1879 = {
                        let a1877 = v1;
                        let a1878 = 16u8;
                        fixed_u8::bit_and(a1877, a1878)
                    };
                    let a1880 = 16u8;
                    if equal(a1879, a1880) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1881, a1882)?
            };
            nat_add(a1883, a1884)?
        };
        let a1908 = {
            let a1905 = {
                let a1893 = {
                    let a1887 = {
                        let a1885 = v1;
                        let a1886 = 8u8;
                        fixed_u8::bit_and(a1885, a1886)
                    };
                    let a1888 = 8u8;
                    if equal(a1887, a1888) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a1894 = {
                    let a1891 = {
                        let a1889 = v1;
                        let a1890 = 4u8;
                        fixed_u8::bit_and(a1889, a1890)
                    };
                    let a1892 = 4u8;
                    if equal(a1891, a1892) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1893, a1894)?
            };
            let a1906 = {
                let a1903 = {
                    let a1897 = {
                        let a1895 = v1;
                        let a1896 = 2u8;
                        fixed_u8::bit_and(a1895, a1896)
                    };
                    let a1898 = 2u8;
                    if equal(a1897, a1898) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a1904 = {
                    let a1901 = {
                        let a1899 = v1;
                        let a1900 = 1u8;
                        fixed_u8::bit_and(a1899, a1900)
                    };
                    let a1902 = 1u8;
                    if equal(a1901, a1902) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1903, a1904)?
            };
            nat_add(a1905, a1906)?
        };
        nat_add(a1907, a1908)?
    };
    let a1909 = v2;
    let a1910 = 48u64;
    if nat_lt(a1909, a1910) {
        Ok(None::<u64>)
    } else {
        let a1911 = v2;
        let a1912 = 57u64;
        if nat_le(a1911, a1912) {
            Ok(Some({
                let a1913 = v2;
                let a1914 = 48u64;
                nat_sub(a1913, a1914)
            }))
        } else {
            let a1915 = v2;
            let a1916 = 65u64;
            if nat_lt(a1915, a1916) {
                Ok(None::<u64>)
            } else {
                let a1917 = v2;
                let a1918 = 70u64;
                if nat_le(a1917, a1918) {
                    Ok(Some({
                        let a1919 = v2;
                        let a1920 = 55u64;
                        nat_sub(a1919, a1920)
                    }))
                } else {
                    let a1921 = v2;
                    let a1922 = 97u64;
                    if nat_lt(a1921, a1922) {
                        Ok(None::<u64>)
                    } else {
                        let a1923 = v2;
                        let a1924 = 102u64;
                        if nat_le(a1923, a1924) {
                            Ok(Some({
                                let a1925 = v2;
                                let a1926 = 87u64;
                                nat_sub(a1925, a1926)
                            }))
                        } else {
                            Ok(None::<u64>)
                        }
                    }
                }
            }
        }
    }
}

pub fn f226(v0: Adt33, v1: Adt10, v2: List<Adt34>, v3: List<Adt2>) -> Adt33 {
    Adt33::C0(std::rc::Rc::new(v1), v2, v3, match v0 {
        Adt33::C0(_, _, _, h1927) => {
            h1927
        }
    })
}

pub fn f227(v0: Bytes, v1: Adt33, v2: List<Adt34>, v3: u64) -> R<Adt33> {
    let v4: Adt10 = match v1.clone() {
        Adt33::C0(h1928, _, _, _) => {
            (*h1928).clone()
        }
    };
    let m1930 = f11(v0.clone(), match v4.clone() {
        Adt10::C0(h1929, _) => {
            h1929
        }
    })?;
    match m1930 {
        Ok(v6) => {
            let m1932 = f169(v3, match v6.clone() {
                Adt18::C0(_, h1931, _, _) => {
                    h1931
                }
            });
            match m1932 {
                None => {
                    let v8: u64 = match v6.clone() {
                        Adt18::C0(h1933, _, _, _) => {
                            h1933
                        }
                    };
                    let v9: Bytes = f14(v0.clone(), v6.clone());
                    let a1934 = v8;
                    let a1935 = 18u64;
                    if nat_eq(a1934, a1935) {
                        let m1936 = f178(v0, v4, f15(Str::lit("a level")))?;
                        match m1936 {
                            Ok(v10) => {
                                let a1938 = 1024u64;
                                let a1939 = match v10.clone() {
                                    Adt35::C0(h1937, _) => {
                                        h1937
                                    }
                                };
                                if nat_lt(a1938, a1939) {
                                    Ok(f228(v1, f21(match v6 {
                                        Adt18::C0(_, h1940, _, _) => {
                                            h1940
                                        }
                                    }, f15(Str::lit("a level is at most 1024")))))
                                } else {
                                    Ok(f226(v1.clone(), match v10.clone() {
                                        Adt35::C0(_, h1941) => {
                                            (*h1941).clone()
                                        }
                                    }, v2, List::cons(f248(match v10 {
                                        Adt35::C0(h1942, _) => {
                                            h1942
                                        }
                                    }, Adt2::C0), match v1 {
                                        Adt33::C0(_, _, h1943, _) => {
                                            h1943
                                        }
                                    })))
                                }
                            }
                            Err(v11) => {
                                Ok(f228(v1, v11))
                            }
                        }
                    } else {
                        let a1944 = v8;
                        let a1945 = 0u64;
                        if nat_eq(a1944, a1945) {
                            Ok(f226(v1.clone(), f17(v6), List::cons(Adt34::C0({
                                let a1946 = v3;
                                let a1947 = 1u64;
                                nat_add(a1946, a1947)?
                            }), List::cons(Adt34::C3, v2)), match v1 {
                                Adt33::C0(_, _, h1948, _) => {
                                    h1948
                                }
                            }))
                        } else {
                            if f12({
                                let a1949 = v8;
                                let a1950 = 20u64;
                                nat_eq(a1949, a1950)
                            }, if f13(v9.clone(), f15(Str::lit("max"))) {
                                true
                            } else {
                                f13(v9.clone(), f15(Str::lit("imax")))
                            }) {
                                let m1951 = f16(v0, f17(v6), 0u64, f15(Str::lit("`(` after `max`")))?;
                                match m1951 {
                                    Ok(v12) => {
                                        Ok(f226(v1.clone(), match v12 {
                                            Adt19::C0(_, h1952) => {
                                                (*h1952).clone()
                                            }
                                        }, List::cons(Adt34::C0({
                                            let a1953 = v3;
                                            let a1954 = 1u64;
                                            nat_add(a1953, a1954)?
                                        }), List::cons(Adt34::C4(v3, f13(v9, f15(Str::lit("max")))), v2)), match v1 {
                                            Adt33::C0(_, _, h1955, _) => {
                                                h1955
                                            }
                                        }))
                                    }
                                    Err(v13) => {
                                        Ok(f228(v1, v13))
                                    }
                                }
                            } else {
                                let a1956 = v8;
                                let a1957 = 20u64;
                                if if nat_eq(a1956, a1957) {
                                    true
                                } else {
                                    let a1958 = v8;
                                    let a1959 = 19u64;
                                    nat_eq(a1958, a1959)
                                } {
                                    let m1960 = f74(v0, v4, f15(Str::lit("a level")))?;
                                    match m1960 {
                                        Ok(v14) => {
                                            Ok(f226(v1.clone(), match v14.clone() {
                                                Adt21::C0(_, h1961) => {
                                                    (*h1961).clone()
                                                }
                                            }, v2, List::cons(Adt2::C4(match v14 {
                                                Adt21::C0(h1962, _) => {
                                                    h1962
                                                }
                                            }), match v1 {
                                                Adt33::C0(_, _, h1963, _) => {
                                                    h1963
                                                }
                                            })))
                                        }
                                        Err(v15) => {
                                            Ok(f228(v1, v15))
                                        }
                                    }
                                } else {
                                    Ok(f228(v1, f21(match v6 {
                                        Adt18::C0(_, h1964, _, _) => {
                                            h1964
                                        }
                                    }, f15(Str::lit("expected a universe level")))))
                                }
                            }
                        }
                    }
                }
                Some(v7) => {
                    Ok(f228(v1, v7))
                }
            }
        }
        Err(v5) => {
            Ok(f228(v1, v5))
        }
    }
}

pub fn f228(v0: Adt33, v1: Adt8) -> Adt33 {
    Adt33::C0(std::rc::Rc::new(match v0.clone() {
        Adt33::C0(h1965, _, _, _) => {
            (*h1965).clone()
        }
    }), match v0.clone() {
        Adt33::C0(_, h1966, _, _) => {
            h1966
        }
    }, match v0 {
        Adt33::C0(_, _, h1967, _) => {
            h1967
        }
    }, Some(v1))
}

pub fn f229(v0: List<Adt2>, v1: bool) -> List<Adt2> {
    let m1968 = v0.clone();
    match m1968.uncons() {
        None => {
            v0
        }
        Some((v2, v3)) => {
            let m1969 = v3;
            match m1969.uncons() {
                None => {
                    v0
                }
                Some((v4, v5)) => {
                    List::cons(if v1 {
                        Adt2::C2(std::rc::Rc::new(v4), std::rc::Rc::new(v2))
                    } else {
                        Adt2::C3(std::rc::Rc::new(v4), std::rc::Rc::new(v2))
                    }, v5)
                }
            }
        }
    }
}

pub fn f230(v0: List<Adt2>, v1: u64) -> List<Adt2> {
    let m1970 = v0.clone();
    match m1970.uncons() {
        None => {
            v0
        }
        Some((v2, v3)) => {
            List::cons(f248(v1, v2), v3)
        }
    }
}

pub fn f231(v0: Adt36, v1: Adt8) -> Adt36 {
    Adt36::C0(match v0.clone() {
        Adt36::C0(h1971, _, _, _) => {
            h1971
        }
    }, std::rc::Rc::new(match v0 {
        Adt36::C0(_, h1972, _, _) => {
            (*h1972).clone()
        }
    }), true, Some(v1))
}

pub fn f232(v0: Bytes, _: Adt10, v2: Adt18) -> R<Result<(Adt5, Adt10), Adt8>> {
    let v3: Bytes = f14(v0.clone(), v2.clone());
    let v4: Adt10 = f17(v2.clone());
    if f13(v3.clone(), f15(Str::lit("bool"))) {
        let m1974 = f11(v0.clone(), match v4 {
            Adt10::C0(h1973, _) => {
                h1973
            }
        })?;
        match m1974 {
            Ok(v6) => {
                if f12({
                    let a1976 = match v6.clone() {
                        Adt18::C0(h1975, _, _, _) => {
                            h1975
                        }
                    };
                    let a1977 = 20u64;
                    nat_eq(a1976, a1977)
                }, f13(f14(v0.clone(), v6.clone()), f15(Str::lit("true")))) {
                    Ok(Ok::<(Adt5, Adt10), Adt8>((Adt5::C0(true), f17(v6))))
                } else {
                    if f12({
                        let a1979 = match v6.clone() {
                            Adt18::C0(h1978, _, _, _) => {
                                h1978
                            }
                        };
                        let a1980 = 20u64;
                        nat_eq(a1979, a1980)
                    }, f13(f14(v0, v6.clone()), f15(Str::lit("false")))) {
                        Ok(Ok::<(Adt5, Adt10), Adt8>((Adt5::C0(false), f17(v6))))
                    } else {
                        Ok(Err::<(Adt5, Adt10), Adt8>(f21(match v6 {
                            Adt18::C0(_, h1981, _, _) => {
                                h1981
                            }
                        }, f15(Str::lit("expected `true` or `false`")))))
                    }
                }
            }
            Err(v5) => {
                Ok(Err::<(Adt5, Adt10), Adt8>(v5))
            }
        }
    } else {
        if if f13(v3.clone(), f15(Str::lit("nat"))) {
            true
        } else {
            f13(v3.clone(), f15(Str::lit("int")))
        } {
            let m1982 = f249(v0, v4, f13(v3.clone(), f15(Str::lit("int"))))?;
            match m1982 {
                Ok(v8) => {
                    Ok(Ok::<(Adt5, Adt10), Adt8>((if f13(v3, f15(Str::lit("int"))) {
                        Adt5::C2(match v8.clone() {
                            Adt21::C0(h1983, _) => {
                                h1983
                            }
                        })
                    } else {
                        Adt5::C1(match v8.clone() {
                            Adt21::C0(h1984, _) => {
                                h1984
                            }
                        })
                    }, match v8 {
                        Adt21::C0(_, h1985) => {
                            (*h1985).clone()
                        }
                    })))
                }
                Err(v7) => {
                    Ok(Err::<(Adt5, Adt10), Adt8>(v7))
                }
            }
        } else {
            if f13(v3.clone(), f15(Str::lit("str"))) {
                let m1986 = f16(v0.clone(), v4, 19u64, f15(Str::lit("a string")))?;
                match m1986 {
                    Ok(v10) => {
                        Ok(Ok::<(Adt5, Adt10), Adt8>((Adt5::C3(f96(v0, {
                            let m1989 = match v10.clone() {
                                Adt19::C0(h1988, _) => {
                                    (*h1988).clone()
                                }
                            };
                            match m1989 {
                                Adt18::C0(_, h1987, _, _) => {
                                    h1987
                                }
                            }
                        })?), match v10 {
                            Adt19::C0(_, h1990) => {
                                (*h1990).clone()
                            }
                        })))
                    }
                    Err(v9) => {
                        Ok(Err::<(Adt5, Adt10), Adt8>(v9))
                    }
                }
            } else {
                if f13(v3.clone(), f15(Str::lit("name"))) {
                    let m1991 = f74(v0, v4, f15(Str::lit("a name")))?;
                    match m1991 {
                        Ok(v12) => {
                            Ok(Ok::<(Adt5, Adt10), Adt8>((Adt5::C4(match v12.clone() {
                                Adt21::C0(h1992, _) => {
                                    h1992
                                }
                            }), match v12 {
                                Adt21::C0(_, h1993) => {
                                    (*h1993).clone()
                                }
                            })))
                        }
                        Err(v11) => {
                            Ok(Err::<(Adt5, Adt10), Adt8>(v11))
                        }
                    }
                } else {
                    Ok(Err::<(Adt5, Adt10), Adt8>(f21(match v2 {
                        Adt18::C0(_, h1994, _, _) => {
                            h1994
                        }
                    }, f43(f43(f15(Str::lit("`")), v3), f15(Str::lit("` is not the type of an annotation value"))))))
                }
            }
        }
    }
}

pub fn f233(v0: Fn32, p1998: u64, p1999: Adt24) -> R<Adt24> {
    let m1997 = (p1998, p1999);
    {
        let mut m1997 = m1997;
        loop {
            let step = {
                let (v1, v2) = m1997;
                let m1995 = v1;
                if m1995 == 0 {
                    Err::<(u64, Adt24), R<Adt24>>(Ok(v2))
                } else {
                    let v3 = m1995 - 1;
                    Ok::<(u64, Adt24), R<Adt24>>((v3, {
                        let c1996: Fn32 = v0.clone();
                        c1996.apply(v2)?
                    }))
                }
            };
            match step {
                Ok(next) => { m1997 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f234(v0: u64, v1: Bytes, v2: Adt24) -> R<Adt24> {
    Ok(Adt24::C0({
        let a2008 = {
            let a2001 = match v2.clone() {
                Adt24::C0(h2000, _) => {
                    h2000
                }
            };
            let a2002 = 64u64;
            nat_mul(a2001, a2002)?
        };
        let a2009 = {
            let a2006 = f34(v1, {
                let a2004 = v0;
                let a2005 = match v2.clone() {
                    Adt24::C0(_, h2003) => {
                        h2003
                    }
                };
                nat_add(a2004, a2005)?
            })?;
            let a2007 = 128u64;
            nat_sub(a2006, a2007)
        };
        nat_add(a2008, a2009)?
    }, {
        let a2011 = match v2 {
            Adt24::C0(_, h2010) => {
                h2010
            }
        };
        let a2012 = 1u64;
        nat_add(a2011, a2012)?
    }))
}

pub fn f235(v0: Bytes, v1: u64, v2: Adt39) -> R<Option<Adt39>> {
    if match v2.clone() {
        Adt39::C0(_, _, h2013, _) => {
            h2013
        }
    } {
        Ok(None::<Adt39>)
    } else {
        Ok(Some({
            let m2017 = f177(v0.clone(), match v2.clone() {
                Adt39::C0(_, h2014, _, _) => {
                    (*h2014).clone()
                }
            }, {
                let a2015 = v1;
                let a2016 = 1u64;
                nat_add(a2015, a2016)?
            })?;
            match m2017 {
                Ok(v4) => {
                    let v5: List<Adt2> = List::cons(match v4.clone() {
                        Adt32::C0(h2018, _) => {
                            (*h2018).clone()
                        }
                    }, match v2.clone() {
                        Adt39::C0(h2019, _, _, _) => {
                            h2019
                        }
                    });
                    let m2023 = f11(v0, {
                        let m2022 = match v4.clone() {
                            Adt32::C0(_, h2021) => {
                                (*h2021).clone()
                            }
                        };
                        match m2022 {
                            Adt10::C0(h2020, _) => {
                                h2020
                            }
                        }
                    })?;
                    match m2023 {
                        Ok(v7) => {
                            let a2025 = match v7.clone() {
                                Adt18::C0(h2024, _, _, _) => {
                                    h2024
                                }
                            };
                            let a2026 = 6u64;
                            if nat_eq(a2025, a2026) {
                                Adt39::C0(v5, std::rc::Rc::new(f17(v7)), false, None::<Adt8>)
                            } else {
                                Adt39::C0(v5, std::rc::Rc::new(match v4 {
                                    Adt32::C0(_, h2027) => {
                                        (*h2027).clone()
                                    }
                                }), true, None::<Adt8>)
                            }
                        }
                        Err(v6) => {
                            f250(v2, v6)
                        }
                    }
                }
                Err(v3) => {
                    f250(v2, v3)
                }
            }
        }))
    }
}

pub fn f236(v0: Fn33, p2031: List<Adt2>, p2032: List<Adt2>) -> List<Adt2> {
    let m2030 = (p2031, p2032);
    {
        let mut m2030 = m2030;
        loop {
            let step = {
                let (v1, v2) = m2030;
                let m2028 = v2;
                match m2028.uncons() {
                    None => {
                        Err::<(List<Adt2>, List<Adt2>), List<Adt2>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt2>, List<Adt2>), List<Adt2>>(({
                            let c2029: Fn33 = v0.clone();
                            c2029.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m2030 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f237(v0: List<Adt2>, v1: Adt2) -> List<Adt2> {
    List::cons(v1, v0)
}

pub fn f238(v0: Fn34, p2036: Adt40, p2037: List<Bytes>) -> R<Adt40> {
    let m2035 = (p2036, p2037);
    {
        let mut m2035 = m2035;
        loop {
            let step = {
                let (v1, v2) = m2035;
                let m2033 = v2;
                match m2033.uncons() {
                    None => {
                        Err::<(Adt40, List<Bytes>), R<Adt40>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt40, List<Bytes>), R<Adt40>>(({
                            let c2034: Fn34 = v0.clone();
                            c2034.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m2035 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f239(v0: Bytes, v1: Adt40, v2: Bytes) -> R<Adt40> {
    Ok(Adt40::C0({
        let a2039 = match v1.clone() {
            Adt40::C0(h2038, _) => {
                h2038
            }
        };
        let a2040 = 1u64;
        nat_add(a2039, a2040)?
    }, {
        let m2042 = match v1.clone() {
            Adt40::C0(_, h2041) => {
                h2041
            }
        };
        match m2042 {
            None => {
                if f12({
                    let a2045 = 0u64;
                    let a2046 = {
                        let a2044 = v2.clone();
                        length_bytes(a2044)
                    };
                    nat_lt(a2045, a2046)
                }, f13(v2, v0)) {
                    Some(match v1 {
                        Adt40::C0(h2047, _) => {
                            h2047
                        }
                    })
                } else {
                    None::<u64>
                }
            }
            Some(_) => {
                match v1 {
                    Adt40::C0(_, h2043) => {
                        h2043
                    }
                }
            }
        }
    }))
}

pub fn f240(v0: List<Bytes>) -> Bytes {
    let m2050 = {
        let (h2048, _) = f251(Fn35::F252, {
            let a2049 = v0.clone();
            length_list(a2049)
        }, v0);
        h2048
    };
    match m2050.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, _)) => {
            v1
        }
    }
}

pub fn f241(v0: List<Bytes>) -> List<Bytes> {
    f47(Fn8::F253, List::<Bytes>::nil(), v0)
}

pub fn f242(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f254(v1, v0, v2)
}

pub fn f243(v0: List<Adt27>, v1: u64, v2: Adt30) -> R<Adt30> {
    let v3: u64 = match v2.clone() {
        Adt30::C0(h2051, _, _, _, _, _) => {
            h2051
        }
    };
    let a2053 = 256u64;
    let a2054 = match v2.clone() {
        Adt30::C0(_, h2052, _, _, _, _) => {
            h2052
        }
    };
    if nat_lt(a2053, a2054) {
        Ok(f255(v2, f157(v0, v1, v3), f158(Str::lit("nested more deeply than the notation reads"))))
    } else {
        let v4: u64 = f256(v0.clone(), v3);
        let a2055 = v4;
        let a2056 = 99u64;
        if nat_eq(a2055, a2056) {
            Ok(f255(v2, v1, f158(Str::lit("expected a value, found the end of the text"))))
        } else {
            let a2057 = v4;
            let a2058 = 11u64;
            if nat_eq(a2057, a2058) {
                Ok(f257(v2, {
                    let a2059 = v3;
                    let a2060 = 1u64;
                    nat_add(a2059, a2060)?
                }, Adt6::C2(f258(v0, v3))))
            } else {
                let a2061 = v4;
                let a2062 = 2u64;
                if nat_eq(a2061, a2062) {
                    f259(v2, {
                        let a2063 = v3;
                        let a2064 = 1u64;
                        nat_add(a2063, a2064)?
                    }, Adt31::C0(List::<Adt6>::nil()), 1u64)
                } else {
                    let a2065 = v4;
                    let a2066 = 0u64;
                    if nat_eq(a2065, a2066) {
                        f259(v2, {
                            let a2067 = v3;
                            let a2068 = 1u64;
                            nat_add(a2067, a2068)?
                        }, Adt31::C1(Bytes::lit(&[]), 0u64, List::<(Bytes, Adt6)>::nil()), 2u64)
                    } else {
                        let a2069 = v4;
                        let a2070 = 12u64;
                        if nat_eq(a2069, a2070) {
                            f260(v0.clone(), v1, v2, f157(v0, v1, v3))
                        } else {
                            Ok(f255(v2, f157(v0.clone(), v1, v3), f261(f158(Str::lit("expected a value, found ")), f262(v0, v3)?)))
                        }
                    }
                }
            }
        }
    }
}

pub fn f244(v0: List<Adt27>, v1: Adt30) -> R<Adt30> {
    let a2072 = f256(v0, match v1.clone() {
        Adt30::C0(h2071, _, _, _, _, _) => {
            h2071
        }
    });
    let a2073 = 3u64;
    if nat_eq(a2072, a2073) {
        f263(v1)
    } else {
        Ok(Adt30::C0(match v1.clone() {
            Adt30::C0(h2074, _, _, _, _, _) => {
                h2074
            }
        }, match v1.clone() {
            Adt30::C0(_, h2075, _, _, _, _) => {
                h2075
            }
        }, 0u64, match v1 {
            Adt30::C0(_, _, _, h2076, _, _) => {
                h2076
            }
        }, std::rc::Rc::new(Adt6::C5), None::<Adt8>))
    }
}

pub fn f245(v0: List<Adt27>, v1: u64, v2: Adt30) -> R<Adt30> {
    let m2078 = match v2.clone() {
        Adt30::C0(_, _, _, h2077, _, _) => {
            h2077
        }
    };
    match m2078.uncons() {
        None => {
            Ok(f255(v2, 0u64, f158(Str::lit("no object is open"))))
        }
        Some((v3, v4)) => {
            let m2079 = v3;
            match m2079 {
                Adt31::C0(_) => {
                    Ok(f255(v2, 0u64, f158(Str::lit("no object is open"))))
                }
                Adt31::C1(_, _, v8) => {
                    let a2081 = f256(v0.clone(), match v2.clone() {
                        Adt30::C0(h2080, _, _, _, _, _) => {
                            h2080
                        }
                    });
                    let a2082 = 1u64;
                    if nat_eq(a2081, a2082) {
                        f263(v2)
                    } else {
                        f264(v0, v1, v2, v8, v4)
                    }
                }
            }
        }
    }
}

pub fn f246(v0: List<Adt27>, v1: Adt30) -> R<Adt30> {
    let m2084 = match v1.clone() {
        Adt30::C0(_, _, _, h2083, _, _) => {
            h2083
        }
    };
    match m2084.uncons() {
        None => {
            Ok(Adt30::C0(match v1.clone() {
                Adt30::C0(h2085, _, _, _, _, _) => {
                    h2085
                }
            }, match v1.clone() {
                Adt30::C0(_, h2086, _, _, _, _) => {
                    h2086
                }
            }, 9u64, List::<Adt31>::nil(), std::rc::Rc::new(match v1 {
                Adt30::C0(_, _, _, _, h2087, _) => {
                    (*h2087).clone()
                }
            }), None::<Adt8>))
        }
        Some((v2, v3)) => {
            let m2088 = v2;
            match m2088 {
                Adt31::C0(v4) => {
                    f265(v0, v1.clone(), List::cons(Adt31::C0(List::cons(match v1 {
                        Adt30::C0(_, _, _, _, h2089, _) => {
                            (*h2089).clone()
                        }
                    }, v4)), v3), 1u64, 4u64)
                }
                Adt31::C1(v5, v6, v7) => {
                    if f266(v7.clone(), v5.clone()) {
                        Ok(f255(v1, v6, f261(f261(f158(Str::lit("the member `")), v5), f158(Str::lit("` is written twice")))))
                    } else {
                        f265(v0, v1.clone(), List::cons(Adt31::C1(Bytes::lit(&[]), 0u64, List::cons((v5, match v1 {
                            Adt30::C0(_, _, _, _, h2090, _) => {
                                (*h2090).clone()
                            }
                        }), v7)), v3), 2u64, 5u64)
                    }
                }
            }
        }
    }
}

pub fn f247(v0: List<Adt27>, v1: u64, v2: Adt30, v3: u64, v4: Bytes) -> R<Adt30> {
    let a2092 = f256(v0.clone(), match v2.clone() {
        Adt30::C0(h2091, _, _, _, _, _) => {
            h2091
        }
    });
    let a2093 = v3;
    if nat_eq(a2092, a2093) {
        f263(v2)
    } else {
        Ok(f255(v2.clone(), f157(v0, v1, match v2 {
            Adt30::C0(h2094, _, _, _, _, _) => {
                h2094
            }
        }), v4))
    }
}

pub fn f248(v0: u64, v1: Adt2) -> Adt2 {
    f267(Fn36::F268, v0, v1)
}

pub fn f249(v0: Bytes, v1: Adt10, v2: bool) -> R<Result<Adt21, Adt8>> {
    let m2096 = f11(v0.clone(), match v1 {
        Adt10::C0(h2095, _) => {
            h2095
        }
    })?;
    match m2096 {
        Ok(v4) => {
            let v5: u64 = match v4.clone() {
                Adt18::C0(h2097, _, _, _) => {
                    h2097
                }
            };
            let a2098 = v5;
            let a2099 = 19u64;
            if nat_eq(a2098, a2099) {
                Ok(Ok::<Adt21, Adt8>(Adt21::C0(f96(v0, match v4.clone() {
                    Adt18::C0(_, h2100, _, _) => {
                        h2100
                    }
                })?, std::rc::Rc::new(f17(v4)))))
            } else {
                if f12({
                    let a2101 = v5;
                    let a2102 = 13u64;
                    nat_eq(a2101, a2102)
                }, v2) {
                    let m2103 = f16(v0.clone(), f17(v4), 18u64, f15(Str::lit("a number after `-`")))?;
                    match m2103 {
                        Ok(v7) => {
                            let v8: Bytes = f14(v0, match v7.clone() {
                                Adt19::C0(h2104, _) => {
                                    (*h2104).clone()
                                }
                            });
                            if if f12({
                                let a2106 = 1u64;
                                let a2107 = {
                                    let a2105 = v8.clone();
                                    length_bytes(a2105)
                                };
                                nat_lt(a2106, a2107)
                            }, f181(v8.clone(), f15(Str::lit("0")))) {
                                true
                            } else {
                                f13(v8.clone(), f15(Str::lit("0")))
                            } {
                                Ok(Err::<Adt21, Adt8>(f21({
                                    let m2110 = match v7 {
                                        Adt19::C0(h2109, _) => {
                                            (*h2109).clone()
                                        }
                                    };
                                    match m2110 {
                                        Adt18::C0(_, h2108, _, _) => {
                                            h2108
                                        }
                                    }
                                }, f15(Str::lit("a numeral has no redundant leading zero")))))
                            } else {
                                Ok(Ok::<Adt21, Adt8>(Adt21::C0(f43(f15(Str::lit("-")), v8), std::rc::Rc::new(match v7 {
                                    Adt19::C0(_, h2111) => {
                                        (*h2111).clone()
                                    }
                                }))))
                            }
                        }
                        Err(v6) => {
                            Ok(Err::<Adt21, Adt8>(v6))
                        }
                    }
                } else {
                    let a2112 = v5;
                    let a2113 = 18u64;
                    if nat_eq(a2112, a2113) {
                        let v9: Bytes = f14(v0, v4.clone());
                        if f12({
                            let a2115 = 1u64;
                            let a2116 = {
                                let a2114 = v9.clone();
                                length_bytes(a2114)
                            };
                            nat_lt(a2115, a2116)
                        }, f181(v9.clone(), f15(Str::lit("0")))) {
                            Ok(Err::<Adt21, Adt8>(f21(match v4 {
                                Adt18::C0(_, h2117, _, _) => {
                                    h2117
                                }
                            }, f15(Str::lit("a numeral has no redundant leading zero")))))
                        } else {
                            Ok(Ok::<Adt21, Adt8>(Adt21::C0(v9, std::rc::Rc::new(f17(v4)))))
                        }
                    } else {
                        Ok(Err::<Adt21, Adt8>(f21(match v4 {
                            Adt18::C0(_, h2118, _, _) => {
                                h2118
                            }
                        }, f15(Str::lit("expected a number")))))
                    }
                }
            }
        }
        Err(v3) => {
            Ok(Err::<Adt21, Adt8>(v3))
        }
    }
}

pub fn f250(v0: Adt39, v1: Adt8) -> Adt39 {
    Adt39::C0(match v0.clone() {
        Adt39::C0(h2119, _, _, _) => {
            h2119
        }
    }, std::rc::Rc::new(match v0 {
        Adt39::C0(_, h2120, _, _) => {
            (*h2120).clone()
        }
    }), true, Some(v1))
}

pub fn f251(v0: Fn35, p2125: u64, p2126: List<Bytes>) -> (List<Bytes>, bool) {
    let m2124 = (p2125, p2126);
    {
        let mut m2124 = m2124;
        loop {
            let step = {
                let (v1, v2) = m2124;
                let m2121 = v1;
                if m2121 == 0 {
                    Err::<(u64, List<Bytes>), (List<Bytes>, bool)>((v2, false))
                } else {
                    let v3 = m2121 - 1;
                    let m2123 = {
                        let c2122: Fn35 = v0.clone();
                        c2122.apply(v2.clone())
                    };
                    match m2123 {
                        None => {
                            Err::<(u64, List<Bytes>), (List<Bytes>, bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, List<Bytes>), (List<Bytes>, bool)>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m2124 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f252(v0: List<Bytes>) -> Option<List<Bytes>> {
    f269(v0)
}

pub fn f253(v0: List<Bytes>, v1: Bytes) -> List<Bytes> {
    List::cons(v1, v0)
}

pub fn f254(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a2127 = v2;
    let a2128 = v1;
    if nat_lt(a2127, a2128) {
        if f270(v0, v2)? {
            Ok(None::<u64>)
        } else {
            Ok(Some({
                let a2129 = v2;
                let a2130 = 1u64;
                nat_add(a2129, a2130)?
            }))
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f255(v0: Adt30, v1: u64, v2: Bytes) -> Adt30 {
    Adt30::C0(match v0.clone() {
        Adt30::C0(h2131, _, _, _, _, _) => {
            h2131
        }
    }, match v0.clone() {
        Adt30::C0(_, h2132, _, _, _, _) => {
            h2132
        }
    }, 9u64, match v0.clone() {
        Adt30::C0(_, _, _, h2133, _, _) => {
            h2133
        }
    }, std::rc::Rc::new(match v0 {
        Adt30::C0(_, _, _, _, h2134, _) => {
            (*h2134).clone()
        }
    }), Some(f156(v1, v2)))
}

pub fn f256(v0: List<Adt27>, v1: u64) -> u64 {
    let m2135 = f190(v0, v1);
    match m2135 {
        None => {
            99u64
        }
        Some(v2) => {
            f271(match v2 {
                Adt27::C0(h2136, _, _) => {
                    (*h2136).clone()
                }
            })
        }
    }
}

pub fn f257(v0: Adt30, v1: u64, v2: Adt6) -> Adt30 {
    Adt30::C0(v1, match v0.clone() {
        Adt30::C0(_, h2137, _, _, _, _) => {
            h2137
        }
    }, 3u64, match v0 {
        Adt30::C0(_, _, _, h2138, _, _) => {
            h2138
        }
    }, std::rc::Rc::new(v2), None::<Adt8>)
}

pub fn f258(v0: List<Adt27>, v1: u64) -> Bytes {
    let m2139 = f190(v0, v1);
    match m2139 {
        None => {
            Bytes::lit(&[])
        }
        Some(v2) => {
            f272(match v2 {
                Adt27::C0(h2140, _, _) => {
                    (*h2140).clone()
                }
            })
        }
    }
}

pub fn f259(v0: Adt30, v1: u64, v2: Adt31, v3: u64) -> R<Adt30> {
    Ok(Adt30::C0(v1, {
        let a2142 = match v0.clone() {
            Adt30::C0(_, h2141, _, _, _, _) => {
                h2141
            }
        };
        let a2143 = 1u64;
        nat_add(a2142, a2143)?
    }, v3, List::cons(v2, match v0 {
        Adt30::C0(_, _, _, h2144, _, _) => {
            h2144
        }
    }), std::rc::Rc::new(Adt6::C5), None::<Adt8>))
}

pub fn f260(v0: List<Adt27>, _: u64, v2: Adt30, v3: u64) -> R<Adt30> {
    let v4: u64 = match v2.clone() {
        Adt30::C0(h2145, _, _, _, _, _) => {
            h2145
        }
    };
    let v5: Bytes = f258(v0.clone(), v4);
    let a2146 = v5.clone();
    let a2147 = Bytes::lit(&[0x74, 0x72, 0x75, 0x65]);
    if equal(a2146, a2147) {
        Ok(f257(v2, {
            let a2148 = v4;
            let a2149 = 1u64;
            nat_add(a2148, a2149)?
        }, Adt6::C0(true)))
    } else {
        let a2150 = v5.clone();
        let a2151 = Bytes::lit(&[0x66, 0x61, 0x6c, 0x73, 0x65]);
        if equal(a2150, a2151) {
            Ok(f257(v2, {
                let a2152 = v4;
                let a2153 = 1u64;
                nat_add(a2152, a2153)?
            }, Adt6::C0(false)))
        } else {
            if f273(v5.clone())? {
                let m2154 = f274(v5.clone())?;
                match m2154 {
                    None => {
                        Ok(f255(v2, v3, f261(f261(f158(Str::lit("`")), v5), f158(Str::lit("` does not fit a 64-bit integer")))))
                    }
                    Some(v6) => {
                        Ok(f257(v2, {
                            let a2155 = v4;
                            let a2156 = 1u64;
                            nat_add(a2155, a2156)?
                        }, v6))
                    }
                }
            } else {
                if f275(v5.clone())? {
                    let a2159 = f256(v0, {
                        let a2157 = v4;
                        let a2158 = 1u64;
                        nat_add(a2157, a2158)?
                    });
                    let a2160 = 0u64;
                    if nat_eq(a2159, a2160) {
                        f259(v2, {
                            let a2161 = v4;
                            let a2162 = 2u64;
                            nat_add(a2161, a2162)?
                        }, Adt31::C1(Bytes::lit(&[]), 0u64, List::cons((f158(Str::lit("kind")), Adt6::C2(v5)), List::<(Bytes, Adt6)>::nil())), 2u64)
                    } else {
                        Ok(f257(v2, {
                            let a2163 = v4;
                            let a2164 = 1u64;
                            nat_add(a2163, a2164)?
                        }, Adt6::C2(v5)))
                    }
                } else {
                    Ok(f255(v2, v3, f261(f261(f158(Str::lit("`")), v5), f158(Str::lit("` is not a name; quote it to write a string")))))
                }
            }
        }
    }
}

pub fn f261(v0: Bytes, v1: Bytes) -> Bytes {
    let a2165 = v0;
    let a2166 = v1;
    append_bytes(a2165, a2166)
}

pub fn f262(v0: List<Adt27>, v1: u64) -> R<Bytes> {
    let m2167 = f190(v0, v1);
    match m2167 {
        None => {
            Ok(f158(Str::lit("the end of the text")))
        }
        Some(v2) => {
            f276(match v2 {
                Adt27::C0(h2168, _, _) => {
                    (*h2168).clone()
                }
            })
        }
    }
}

pub fn f263(v0: Adt30) -> R<Adt30> {
    let m2170 = match v0.clone() {
        Adt30::C0(_, _, _, h2169, _, _) => {
            h2169
        }
    };
    match m2170.uncons() {
        None => {
            Ok(f255(v0, 0u64, f158(Str::lit("nothing to close"))))
        }
        Some((v1, v2)) => {
            let m2171 = v1;
            match m2171 {
                Adt31::C0(v3) => {
                    Ok(Adt30::C0({
                        let a2173 = match v0.clone() {
                            Adt30::C0(h2172, _, _, _, _, _) => {
                                h2172
                            }
                        };
                        let a2174 = 1u64;
                        nat_add(a2173, a2174)?
                    }, {
                        let a2176 = match v0 {
                            Adt30::C0(_, h2175, _, _, _, _) => {
                                h2175
                            }
                        };
                        let a2177 = 1u64;
                        nat_sub(a2176, a2177)
                    }, 3u64, v2, std::rc::Rc::new(Adt6::C3(std::rc::Rc::new(f277(v3)))), None::<Adt8>))
                }
                Adt31::C1(_, _, v6) => {
                    Ok(Adt30::C0({
                        let a2179 = match v0.clone() {
                            Adt30::C0(h2178, _, _, _, _, _) => {
                                h2178
                            }
                        };
                        let a2180 = 1u64;
                        nat_add(a2179, a2180)?
                    }, {
                        let a2182 = match v0 {
                            Adt30::C0(_, h2181, _, _, _, _) => {
                                h2181
                            }
                        };
                        let a2183 = 1u64;
                        nat_sub(a2182, a2183)
                    }, 3u64, v2, std::rc::Rc::new(Adt6::C4(std::rc::Rc::new(f278(f279(v6)?)))), None::<Adt8>))
                }
            }
        }
    }
}

pub fn f264(v0: List<Adt27>, v1: u64, v2: Adt30, v3: List<(Bytes, Adt6)>, v4: List<Adt31>) -> R<Adt30> {
    let v5: u64 = match v2.clone() {
        Adt30::C0(h2184, _, _, _, _, _) => {
            h2184
        }
    };
    let v6: u64 = f256(v0.clone(), v5);
    let v7: Bytes = f258(v0.clone(), v5);
    let a2185 = v6;
    let a2186 = 11u64;
    if if nat_eq(a2185, a2186) {
        true
    } else {
        let a2187 = v6;
        let a2188 = 12u64;
        if nat_eq(a2187, a2188) {
            f275(v7.clone())?
        } else {
            false
        }
    } {
        let a2191 = f256(v0.clone(), {
            let a2189 = v5;
            let a2190 = 1u64;
            nat_add(a2189, a2190)?
        });
        let a2192 = 7u64;
        if nat_eq(a2191, a2192) {
            Ok(Adt30::C0({
                let a2193 = v5;
                let a2194 = 2u64;
                nat_add(a2193, a2194)?
            }, match v2 {
                Adt30::C0(_, h2195, _, _, _, _) => {
                    h2195
                }
            }, 0u64, List::cons(Adt31::C1(v7, f157(v0, v1, v5), v3), v4), std::rc::Rc::new(Adt6::C5), None::<Adt8>))
        } else {
            Ok(f255(v2, f157(v0, v1, {
                let a2196 = v5;
                let a2197 = 1u64;
                nat_add(a2196, a2197)?
            }), f158(Str::lit("expected `:` after a member name"))))
        }
    } else {
        Ok(f255(v2, f157(v0, v1, v5), f158(Str::lit("expected a member name"))))
    }
}

pub fn f265(v0: List<Adt27>, v1: Adt30, v2: List<Adt31>, v3: u64, v4: u64) -> R<Adt30> {
    let a2199 = f256(v0, match v1.clone() {
        Adt30::C0(h2198, _, _, _, _, _) => {
            h2198
        }
    });
    let a2200 = 6u64;
    if nat_eq(a2199, a2200) {
        Ok(Adt30::C0({
            let a2202 = match v1.clone() {
                Adt30::C0(h2201, _, _, _, _, _) => {
                    h2201
                }
            };
            let a2203 = 1u64;
            nat_add(a2202, a2203)?
        }, match v1 {
            Adt30::C0(_, h2204, _, _, _, _) => {
                h2204
            }
        }, v3, v2, std::rc::Rc::new(Adt6::C5), None::<Adt8>))
    } else {
        Ok(Adt30::C0(match v1.clone() {
            Adt30::C0(h2205, _, _, _, _, _) => {
                h2205
            }
        }, match v1 {
            Adt30::C0(_, h2206, _, _, _, _) => {
                h2206
            }
        }, v4, v2, std::rc::Rc::new(Adt6::C5), None::<Adt8>))
    }
}

pub fn f266(v0: List<(Bytes, Adt6)>, v1: Bytes) -> bool {
    f280(Fn37::F281(v1), false, v0)
}

pub fn f267(v0: Fn36, p2210: u64, p2211: Adt2) -> Adt2 {
    let m2209 = (p2210, p2211);
    {
        let mut m2209 = m2209;
        loop {
            let step = {
                let (v1, v2) = m2209;
                let m2207 = v1;
                if m2207 == 0 {
                    Err::<(u64, Adt2), Adt2>(v2)
                } else {
                    let v3 = m2207 - 1;
                    Ok::<(u64, Adt2), Adt2>((v3, {
                        let c2208: Fn36 = v0.clone();
                        c2208.apply(v2)
                    }))
                }
            };
            match step {
                Ok(next) => { m2209 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f268(v0: Adt2) -> Adt2 {
    Adt2::C1(std::rc::Rc::new(v0))
}

pub fn f269(v0: List<Bytes>) -> Option<List<Bytes>> {
    let m2212 = v0.clone();
    match m2212.uncons() {
        None => {
            None::<List<Bytes>>
        }
        Some((_, v2)) => {
            let m2213 = v2;
            match m2213.uncons() {
                None => {
                    None::<List<Bytes>>
                }
                Some((_, _)) => {
                    let v5: (Option<Bytes>, List<Bytes>) = f282(Fn38::F283, (None::<Bytes>, List::<Bytes>::nil()), v0);
                    let m2215 = {
                        let (h2214, _) = v5;
                        h2214
                    };
                    match m2215 {
                        None => {
                            Some(f241({
                                let (_, h2217) = v5;
                                h2217
                            }))
                        }
                        Some(v6) => {
                            Some(f241(List::cons(v6, {
                                let (_, h2216) = v5;
                                h2216
                            })))
                        }
                    }
                }
            }
        }
    }
}

pub fn f270(v0: Bytes, v1: u64) -> R<bool> {
    let a2218 = 0u64;
    let a2219 = f60(v0.clone(), v1)?;
    if nat_lt(a2218, a2219) {
        Ok(true)
    } else {
        Ok(f284(v0, v1))
    }
}

pub fn f271(v0: Adt28) -> u64 {
    let m2220 = v0;
    match m2220 {
        Adt28::C0 => {
            0u64
        }
        Adt28::C1 => {
            1u64
        }
        Adt28::C2 => {
            2u64
        }
        Adt28::C3 => {
            3u64
        }
        Adt28::C4 => {
            4u64
        }
        Adt28::C5 => {
            5u64
        }
        Adt28::C6 => {
            6u64
        }
        Adt28::C7 => {
            7u64
        }
        Adt28::C8 => {
            8u64
        }
        Adt28::C9 => {
            9u64
        }
        Adt28::C10 => {
            10u64
        }
        Adt28::C11(_) => {
            11u64
        }
        Adt28::C12(_) => {
            12u64
        }
    }
}

pub fn f272(v0: Adt28) -> Bytes {
    let m2221 = v0;
    match m2221 {
        Adt28::C0 => {
            Bytes::lit(&[])
        }
        Adt28::C1 => {
            Bytes::lit(&[])
        }
        Adt28::C2 => {
            Bytes::lit(&[])
        }
        Adt28::C3 => {
            Bytes::lit(&[])
        }
        Adt28::C4 => {
            Bytes::lit(&[])
        }
        Adt28::C5 => {
            Bytes::lit(&[])
        }
        Adt28::C6 => {
            Bytes::lit(&[])
        }
        Adt28::C7 => {
            Bytes::lit(&[])
        }
        Adt28::C8 => {
            Bytes::lit(&[])
        }
        Adt28::C9 => {
            Bytes::lit(&[])
        }
        Adt28::C10 => {
            Bytes::lit(&[])
        }
        Adt28::C11(v1) => {
            v1
        }
        Adt28::C12(v2) => {
            v2
        }
    }
}

pub fn f273(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let a2222 = f285(v0.clone(), 0u64)?;
        let a2223 = 45u64;
        if nat_eq(a2222, a2223) {
            1u64
        } else {
            0u64
        }
    };
    let a2225 = v1;
    let a2226 = {
        let a2224 = v0.clone();
        length_bytes(a2224)
    };
    if nat_lt(a2225, a2226) {
        let a2228 = f286(v0.clone(), v1)?;
        let a2229 = {
            let a2227 = v0;
            length_bytes(a2227)
        };
        Ok(nat_eq(a2228, a2229))
    } else {
        Ok(false)
    }
}

pub fn f274(v0: Bytes) -> R<Option<Adt6>> {
    let v1: bool = {
        let a2230 = f285(v0.clone(), 0u64)?;
        let a2231 = 45u64;
        nat_eq(a2230, a2231)
    };
    let v2: u64 = if v1 {
        1u64
    } else {
        0u64
    };
    let v3: u64 = f287(v0.clone(), v2)?;
    let v4: Bytes = f44(v0.clone(), v3, {
        let a2233 = {
            let a2232 = v0;
            length_bytes(a2232)
        };
        let a2234 = v3;
        nat_sub(a2233, a2234)
    });
    let a2236 = {
        let a2235 = v4.clone();
        length_bytes(a2235)
    };
    let a2237 = 0u64;
    if nat_eq(a2236, a2237) {
        Ok(Some(Adt6::C1(false, 0u64)))
    } else {
        let a2239 = 19u64;
        let a2240 = {
            let a2238 = v4.clone();
            length_bytes(a2238)
        };
        if nat_lt(a2239, a2240) {
            Ok(None::<Adt6>)
        } else {
            let m2241 = f288(v4)?;
            match m2241 {
                None => {
                    Ok(None::<Adt6>)
                }
                Some(v5) => {
                    if f289(v1, v5) {
                        Ok(Some(Adt6::C1(v1, v5)))
                    } else {
                        Ok(None::<Adt6>)
                    }
                }
            }
        }
    }
}

pub fn f275(v0: Bytes) -> R<bool> {
    let a2243 = {
        let a2242 = v0.clone();
        length_bytes(a2242)
    };
    let a2244 = 0u64;
    if nat_eq(a2243, a2244) {
        Ok(false)
    } else {
        if f290(f285(v0.clone(), 0u64)?) {
            let a2246 = f291(v0.clone(), 1u64)?;
            let a2247 = {
                let a2245 = v0.clone();
                length_bytes(a2245)
            };
            if nat_eq(a2246, a2247) {
                let a2248 = f292(v0);
                Ok(bool_not(a2248))
            } else {
                Ok(false)
            }
        } else {
            Ok(false)
        }
    }
}

pub fn f276(v0: Adt28) -> R<Bytes> {
    let m2249 = v0;
    match m2249 {
        Adt28::C0 => {
            Ok(f158(Str::lit("`{`")))
        }
        Adt28::C1 => {
            Ok(f158(Str::lit("`}`")))
        }
        Adt28::C2 => {
            Ok(f158(Str::lit("`[`")))
        }
        Adt28::C3 => {
            Ok(f158(Str::lit("`]`")))
        }
        Adt28::C4 => {
            Ok(f158(Str::lit("`(`")))
        }
        Adt28::C5 => {
            Ok(f158(Str::lit("`)`")))
        }
        Adt28::C6 => {
            Ok(f158(Str::lit("`,`")))
        }
        Adt28::C7 => {
            Ok(f158(Str::lit("`:`")))
        }
        Adt28::C8 => {
            Ok(f158(Str::lit("`:=`")))
        }
        Adt28::C9 => {
            Ok(f158(Str::lit("`::`")))
        }
        Adt28::C10 => {
            Ok(f158(Str::lit("`;`")))
        }
        Adt28::C11(v1) => {
            Ok(f261(f158(Str::lit("the string ")), f293(v1)?))
        }
        Adt28::C12(v2) => {
            Ok(f261(f261(f158(Str::lit("`")), v2), f158(Str::lit("`"))))
        }
    }
}

pub fn f277(v0: List<Adt6>) -> Adt6 {
    f123(Fn21::F294, Adt6::C5, v0)
}

pub fn f278(v0: List<(Bytes, Adt6)>) -> Adt6 {
    f295(Fn39::F296, Adt6::C5, f297(v0))
}

pub fn f279(v0: List<(Bytes, Adt6)>) -> R<List<(Bytes, Adt6)>> {
    let v1: List<List<(Bytes, Adt6)>> = f298(f299(Fn40::F300, List::<List<(Bytes, Adt6)>>::nil(), v0.clone()));
    let m2254 = {
        let (h2250, _) = f301(Fn41::F302, {
            let a2252 = {
                let a2251 = v0;
                length_list(a2251)
            };
            let a2253 = 1u64;
            nat_add(a2252, a2253)?
        }, v1)?;
        h2250
    };
    match m2254.uncons() {
        None => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Some((v2, _)) => {
            Ok(v2)
        }
    }
}

pub fn f280(v0: Fn37, p2258: bool, p2259: List<(Bytes, Adt6)>) -> bool {
    let m2257 = (p2258, p2259);
    {
        let mut m2257 = m2257;
        loop {
            let step = {
                let (v1, v2) = m2257;
                let m2255 = v2;
                match m2255.uncons() {
                    None => {
                        Err::<(bool, List<(Bytes, Adt6)>), bool>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(bool, List<(Bytes, Adt6)>), bool>(({
                            let c2256: Fn37 = v0.clone();
                            c2256.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m2257 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f281(v0: Bytes, v1: bool, v2: (Bytes, Adt6)) -> bool {
    if v1 {
        true
    } else {
        let a2261 = {
            let (h2260, _) = v2;
            h2260
        };
        let a2262 = v0;
        equal(a2261, a2262)
    }
}

pub fn f282(v0: Fn38, p2266: (Option<Bytes>, List<Bytes>), p2267: List<Bytes>) -> (Option<Bytes>, List<Bytes>) {
    let m2265 = (p2266, p2267);
    {
        let mut m2265 = m2265;
        loop {
            let step = {
                let (v1, v2) = m2265;
                let m2263 = v2;
                match m2263.uncons() {
                    None => {
                        Err::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(({
                            let c2264: Fn38 = v0.clone();
                            c2264.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m2265 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f283(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    f303(v0, v1)
}

pub fn f284(v0: Bytes, v1: u64) -> bool {
    if f130(v0.clone(), v1, 123u8) {
        true
    } else {
        if f130(v0.clone(), v1, 125u8) {
            true
        } else {
            if f130(v0.clone(), v1, 91u8) {
                true
            } else {
                if f130(v0.clone(), v1, 93u8) {
                    true
                } else {
                    if f130(v0.clone(), v1, 40u8) {
                        true
                    } else {
                        if f130(v0.clone(), v1, 41u8) {
                            true
                        } else {
                            if f130(v0.clone(), v1, 44u8) {
                                true
                            } else {
                                if f130(v0.clone(), v1, 58u8) {
                                    true
                                } else {
                                    if f130(v0.clone(), v1, 59u8) {
                                        true
                                    } else {
                                        f130(v0, v1, 34u8)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f285(v0: Bytes, v1: u64) -> R<u64> {
    let m2268 = f57(v0, v1);
    match m2268 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a2313 = {
                let a2289 = {
                    let a2277 = {
                        let a2271 = {
                            let a2269 = v3;
                            let a2270 = 128u8;
                            fixed_u8::bit_and(a2269, a2270)
                        };
                        let a2272 = 128u8;
                        if equal(a2271, a2272) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a2278 = {
                        let a2275 = {
                            let a2273 = v3;
                            let a2274 = 64u8;
                            fixed_u8::bit_and(a2273, a2274)
                        };
                        let a2276 = 64u8;
                        if equal(a2275, a2276) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a2277, a2278)?
                };
                let a2290 = {
                    let a2287 = {
                        let a2281 = {
                            let a2279 = v3;
                            let a2280 = 32u8;
                            fixed_u8::bit_and(a2279, a2280)
                        };
                        let a2282 = 32u8;
                        if equal(a2281, a2282) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a2288 = {
                        let a2285 = {
                            let a2283 = v3;
                            let a2284 = 16u8;
                            fixed_u8::bit_and(a2283, a2284)
                        };
                        let a2286 = 16u8;
                        if equal(a2285, a2286) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a2287, a2288)?
                };
                nat_add(a2289, a2290)?
            };
            let a2314 = {
                let a2311 = {
                    let a2299 = {
                        let a2293 = {
                            let a2291 = v3;
                            let a2292 = 8u8;
                            fixed_u8::bit_and(a2291, a2292)
                        };
                        let a2294 = 8u8;
                        if equal(a2293, a2294) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a2300 = {
                        let a2297 = {
                            let a2295 = v3;
                            let a2296 = 4u8;
                            fixed_u8::bit_and(a2295, a2296)
                        };
                        let a2298 = 4u8;
                        if equal(a2297, a2298) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a2299, a2300)?
                };
                let a2312 = {
                    let a2309 = {
                        let a2303 = {
                            let a2301 = v3;
                            let a2302 = 2u8;
                            fixed_u8::bit_and(a2301, a2302)
                        };
                        let a2304 = 2u8;
                        if equal(a2303, a2304) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a2310 = {
                        let a2307 = {
                            let a2305 = v3;
                            let a2306 = 1u8;
                            fixed_u8::bit_and(a2305, a2306)
                        };
                        let a2308 = 1u8;
                        if equal(a2307, a2308) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a2309, a2310)?
                };
                nat_add(a2311, a2312)?
            };
            nat_add(a2313, a2314)
        }
    }
}

pub fn f286(v0: Bytes, v1: u64) -> R<u64> {
    let (h2315, _) = f55(Fn9::F304(v0.clone()), {
        let a2317 = {
            let a2316 = v0;
            length_bytes(a2316)
        };
        let a2318 = 1u64;
        nat_add(a2317, a2318)?
    }, v1)?;
    Ok(h2315)
}

pub fn f287(v0: Bytes, v1: u64) -> R<u64> {
    let (h2319, _) = f55(Fn9::F305(v0.clone()), {
        let a2321 = {
            let a2320 = v0;
            length_bytes(a2320)
        };
        let a2322 = 1u64;
        nat_add(a2321, a2322)?
    }, v1)?;
    Ok(h2319)
}

pub fn f288(v0: Bytes) -> R<Option<u64>> {
    if f306(v0.clone())? {
        Ok(Some({
            let (_, h2323) = {
                let (h2324, _) = f307(Fn42::F308(v0.clone()), {
                    let a2325 = v0;
                    length_bytes(a2325)
                }, (0u64, 0u64))?;
                h2324
            };
            h2323
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f289(v0: bool, v1: u64) -> bool {
    if v0 {
        let a2326 = 0u64;
        let a2327 = v1;
        if nat_lt(a2326, a2327) {
            let a2328 = v1;
            let a2329 = 9223372036854775808u64;
            nat_le(a2328, a2329)
        } else {
            false
        }
    } else {
        let a2330 = v1;
        let a2331 = 9223372036854775807u64;
        nat_le(a2330, a2331)
    }
}

pub fn f290(v0: u64) -> bool {
    let a2332 = 64u64;
    let a2333 = v0;
    if if nat_lt(a2332, a2333) {
        let a2334 = v0;
        let a2335 = 91u64;
        nat_lt(a2334, a2335)
    } else {
        false
    } {
        true
    } else {
        let a2336 = 96u64;
        let a2337 = v0;
        if if nat_lt(a2336, a2337) {
            let a2338 = v0;
            let a2339 = 123u64;
            nat_lt(a2338, a2339)
        } else {
            false
        } {
            true
        } else {
            let a2340 = v0;
            let a2341 = 95u64;
            nat_eq(a2340, a2341)
        }
    }
}

pub fn f291(v0: Bytes, v1: u64) -> R<u64> {
    let (h2342, _) = f55(Fn9::F309(v0.clone()), {
        let a2344 = {
            let a2343 = v0;
            length_bytes(a2343)
        };
        let a2345 = 1u64;
        nat_add(a2344, a2345)?
    }, v1)?;
    Ok(h2342)
}

pub fn f292(v0: Bytes) -> bool {
    let a2346 = v0.clone();
    let a2347 = Bytes::lit(&[0x74, 0x72, 0x75, 0x65]);
    if equal(a2346, a2347) {
        true
    } else {
        let a2348 = v0;
        let a2349 = Bytes::lit(&[0x66, 0x61, 0x6c, 0x73, 0x65]);
        equal(a2348, a2349)
    }
}

pub fn f293(v0: Bytes) -> R<Bytes> {
    let v1: u64 = {
        let a2350 = v0.clone();
        length_bytes(a2350)
    };
    let v2: Adt41 = {
        let (h2351, _) = f310(Fn43::F311(v1, v0), {
            let a2352 = v1;
            let a2353 = 1u64;
            nat_add(a2352, a2353)?
        }, Adt41::C0(0u64, List::<Bytes>::nil()))?;
        h2351
    };
    Ok(f165(f165(f134(Str::lit("\"")), f222(match v2 {
        Adt41::C0(_, h2354) => {
            h2354
        }
    })), f134(Str::lit("\""))))
}

pub fn f294(v0: Adt6, v1: Adt6) -> Adt6 {
    Adt6::C6(std::rc::Rc::new(v1), std::rc::Rc::new(v0))
}

pub fn f295(v0: Fn39, p2358: Adt6, p2359: List<(Bytes, Adt6)>) -> Adt6 {
    let m2357 = (p2358, p2359);
    {
        let mut m2357 = m2357;
        loop {
            let step = {
                let (v1, v2) = m2357;
                let m2355 = v2;
                match m2355.uncons() {
                    None => {
                        Err::<(Adt6, List<(Bytes, Adt6)>), Adt6>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt6, List<(Bytes, Adt6)>), Adt6>(({
                            let c2356: Fn39 = v0.clone();
                            c2356.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m2357 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f296(v0: Adt6, v1: (Bytes, Adt6)) -> Adt6 {
    Adt6::C7({
        let (h2360, _) = v1;
        h2360
    }, std::rc::Rc::new({
        let (_, h2361) = v1;
        h2361
    }), std::rc::Rc::new(v0))
}

pub fn f297(v0: List<(Bytes, Adt6)>) -> List<(Bytes, Adt6)> {
    f312(Fn44::F313, List::<(Bytes, Adt6)>::nil(), v0)
}

pub fn f298(v0: List<List<(Bytes, Adt6)>>) -> List<List<(Bytes, Adt6)>> {
    f314(Fn45::F315, List::<List<(Bytes, Adt6)>>::nil(), v0)
}

pub fn f299(v0: Fn40, p2365: List<List<(Bytes, Adt6)>>, p2366: List<(Bytes, Adt6)>) -> List<List<(Bytes, Adt6)>> {
    let m2364 = (p2365, p2366);
    {
        let mut m2364 = m2364;
        loop {
            let step = {
                let (v1, v2) = m2364;
                let m2362 = v2;
                match m2362.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Adt6)>>, List<(Bytes, Adt6)>), List<List<(Bytes, Adt6)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Adt6)>>, List<(Bytes, Adt6)>), List<List<(Bytes, Adt6)>>>(({
                            let c2363: Fn40 = v0.clone();
                            c2363.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m2364 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f300(v0: List<List<(Bytes, Adt6)>>, v1: (Bytes, Adt6)) -> List<List<(Bytes, Adt6)>> {
    List::cons(List::cons(v1, List::<(Bytes, Adt6)>::nil()), v0)
}

pub fn f301(v0: Fn41, p2371: u64, p2372: List<List<(Bytes, Adt6)>>) -> R<(List<List<(Bytes, Adt6)>>, bool)> {
    let m2370 = (p2371, p2372);
    {
        let mut m2370 = m2370;
        loop {
            let step = {
                let (v1, v2) = m2370;
                let m2367 = v1;
                if m2367 == 0 {
                    Err::<(u64, List<List<(Bytes, Adt6)>>), R<(List<List<(Bytes, Adt6)>>, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m2367 - 1;
                    let m2369 = {
                        let c2368: Fn41 = v0.clone();
                        c2368.apply(v2.clone())?
                    };
                    match m2369 {
                        None => {
                            Err::<(u64, List<List<(Bytes, Adt6)>>), R<(List<List<(Bytes, Adt6)>>, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, List<List<(Bytes, Adt6)>>), R<(List<List<(Bytes, Adt6)>>, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m2370 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f302(v0: List<List<(Bytes, Adt6)>>) -> R<Option<List<List<(Bytes, Adt6)>>>> {
    f316(v0)
}

pub fn f303(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    let m2374 = {
        let (h2373, _) = v0;
        h2373
    };
    match m2374 {
        None => {
            (Some(v1), {
                let (_, h2375) = v0;
                h2375
            })
        }
        Some(v2) => {
            (None::<Bytes>, List::cons({
                let a2376 = v2;
                let a2377 = v1;
                append_bytes(a2376, a2377)
            }, {
                let (_, h2378) = v0;
                h2378
            }))
        }
    }
}

pub fn f304(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f317(v0, v1)
}

pub fn f305(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f318(v0, v1)
}

pub fn f306(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let a2379 = v0.clone();
        length_bytes(a2379)
    };
    let a2380 = 0u64;
    let a2381 = v1;
    if nat_lt(a2380, a2381) {
        let a2382 = f319(v0.clone())?;
        let a2383 = v1;
        if nat_eq(a2382, a2383) {
            let a2384 = 1u64;
            let a2385 = v1;
            if nat_lt(a2384, a2385) {
                let m2388 = {
                    let a2386 = v0;
                    let a2387 = 0u64;
                    index_bytes(a2386, a2387)
                };
                match m2388 {
                    None => {
                        Ok(false)
                    }
                    Some(v2) => {
                        let a2389 = v2;
                        let a2390 = 48u8;
                        Ok(!equal(a2389, a2390))
                    }
                }
            } else {
                Ok(true)
            }
        } else {
            Ok(false)
        }
    } else {
        Ok(false)
    }
}

pub fn f307(v0: Fn42, p2395: u64, p2396: (u64, u64)) -> R<((u64, u64), bool)> {
    let m2394 = (p2395, p2396);
    {
        let mut m2394 = m2394;
        loop {
            let step = {
                let (v1, v2) = m2394;
                let m2391 = v1;
                if m2391 == 0 {
                    Err::<(u64, (u64, u64)), R<((u64, u64), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m2391 - 1;
                    let m2393 = {
                        let c2392: Fn42 = v0.clone();
                        c2392.apply(v2)?
                    };
                    match m2393 {
                        None => {
                            Err::<(u64, (u64, u64)), R<((u64, u64), bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, (u64, u64)), R<((u64, u64), bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m2394 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f308(v0: Bytes, v1: (u64, u64)) -> R<Option<(u64, u64)>> {
    f320(v0, v1)
}

pub fn f309(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f321(v0, v1)
}

pub fn f310(v0: Fn43, p2401: u64, p2402: Adt41) -> R<(Adt41, bool)> {
    let m2400 = (p2401, p2402);
    {
        let mut m2400 = m2400;
        loop {
            let step = {
                let (v1, v2) = m2400;
                let m2397 = v1;
                if m2397 == 0 {
                    Err::<(u64, Adt41), R<(Adt41, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m2397 - 1;
                    let m2399 = {
                        let c2398: Fn43 = v0.clone();
                        c2398.apply(v2.clone())?
                    };
                    match m2399 {
                        None => {
                            Err::<(u64, Adt41), R<(Adt41, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt41), R<(Adt41, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m2400 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f311(v0: u64, v1: Bytes, v2: Adt41) -> R<Option<Adt41>> {
    f322(v1, v0, v2)
}

pub fn f312(v0: Fn44, p2406: List<(Bytes, Adt6)>, p2407: List<(Bytes, Adt6)>) -> List<(Bytes, Adt6)> {
    let m2405 = (p2406, p2407);
    {
        let mut m2405 = m2405;
        loop {
            let step = {
                let (v1, v2) = m2405;
                let m2403 = v2;
                match m2403.uncons() {
                    None => {
                        Err::<(List<(Bytes, Adt6)>, List<(Bytes, Adt6)>), List<(Bytes, Adt6)>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<(Bytes, Adt6)>, List<(Bytes, Adt6)>), List<(Bytes, Adt6)>>(({
                            let c2404: Fn44 = v0.clone();
                            c2404.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m2405 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f313(v0: List<(Bytes, Adt6)>, v1: (Bytes, Adt6)) -> List<(Bytes, Adt6)> {
    List::cons(v1, v0)
}

pub fn f314(v0: Fn45, p2411: List<List<(Bytes, Adt6)>>, p2412: List<List<(Bytes, Adt6)>>) -> List<List<(Bytes, Adt6)>> {
    let m2410 = (p2411, p2412);
    {
        let mut m2410 = m2410;
        loop {
            let step = {
                let (v1, v2) = m2410;
                let m2408 = v2;
                match m2408.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>), List<List<(Bytes, Adt6)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>), List<List<(Bytes, Adt6)>>>(({
                            let c2409: Fn45 = v0.clone();
                            c2409.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m2410 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f315(v0: List<List<(Bytes, Adt6)>>, v1: List<(Bytes, Adt6)>) -> List<List<(Bytes, Adt6)>> {
    List::cons(v1, v0)
}

pub fn f316(v0: List<List<(Bytes, Adt6)>>) -> R<Option<List<List<(Bytes, Adt6)>>>> {
    let a2414 = {
        let a2413 = v0.clone();
        length_list(a2413)
    };
    let a2415 = 1u64;
    if nat_le(a2414, a2415) {
        Ok(None::<List<List<(Bytes, Adt6)>>>)
    } else {
        Ok(Some(f323(v0)?))
    }
}

pub fn f317(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let v2: u64 = f285(v0, v1)?;
    let a2416 = 47u64;
    let a2417 = v2;
    if nat_lt(a2416, a2417) {
        let a2418 = v2;
        let a2419 = 58u64;
        if nat_lt(a2418, a2419) {
            Ok(Some({
                let a2420 = v1;
                let a2421 = 1u64;
                nat_add(a2420, a2421)?
            }))
        } else {
            Ok(None::<u64>)
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f318(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let a2422 = f285(v0, v1)?;
    let a2423 = 48u64;
    if nat_eq(a2422, a2423) {
        Ok(Some({
            let a2424 = v1;
            let a2425 = 1u64;
            nat_add(a2424, a2425)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f319(v0: Bytes) -> R<u64> {
    let (h2426, _) = f55(Fn9::F324(v0.clone()), {
        let a2427 = v0;
        length_bytes(a2427)
    }, 0u64)?;
    Ok(h2426)
}

pub fn f320(v0: Bytes, v1: (u64, u64)) -> R<Option<(u64, u64)>> {
    let m2431 = {
        let a2429 = v0;
        let a2430 = {
            let (h2428, _) = v1;
            h2428
        };
        index_bytes(a2429, a2430)
    };
    match m2431 {
        None => {
            Ok(None::<(u64, u64)>)
        }
        Some(v2) => {
            Ok(Some(({
                let a2433 = {
                    let (h2432, _) = v1;
                    h2432
                };
                let a2434 = 1u64;
                nat_add(a2433, a2434)?
            }, {
                let a2438 = {
                    let a2436 = {
                        let (_, h2435) = v1;
                        h2435
                    };
                    let a2437 = 10u64;
                    nat_mul(a2436, a2437)?
                };
                let a2439 = f325(v2)?;
                nat_add(a2438, a2439)?
            })))
        }
    }
}

pub fn f321(v0: Bytes, v1: u64) -> R<Option<u64>> {
    if f326(f285(v0, v1)?) {
        Ok(Some({
            let a2440 = v1;
            let a2441 = 1u64;
            nat_add(a2440, a2441)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f322(v0: Bytes, v1: u64, v2: Adt41) -> R<Option<Adt41>> {
    let v3: u64 = match v2.clone() {
        Adt41::C0(h2442, _) => {
            h2442
        }
    };
    let a2443 = v3;
    let a2444 = v1;
    if nat_lt(a2443, a2444) {
        let v4: u64 = f132(v0.clone(), v3)?;
        let a2445 = v4;
        let a2446 = 32u64;
        if if nat_lt(a2445, a2446) {
            true
        } else {
            let a2447 = v4;
            let a2448 = 34u64;
            if nat_eq(a2447, a2448) {
                true
            } else {
                let a2449 = v4;
                let a2450 = 92u64;
                if nat_eq(a2449, a2450) {
                    true
                } else {
                    let a2451 = v4;
                    let a2452 = 37u64;
                    if nat_eq(a2451, a2452) {
                        true
                    } else {
                        let a2453 = v4;
                        let a2454 = 127u64;
                        nat_eq(a2453, a2454)
                    }
                }
            }
        } {
            Ok(Some(Adt41::C0({
                let a2455 = v3;
                let a2456 = 1u64;
                nat_add(a2455, a2456)?
            }, List::cons(f327(v4), match v2 {
                Adt41::C0(_, h2457) => {
                    h2457
                }
            }))))
        } else {
            let a2458 = v4;
            let a2459 = 128u64;
            if nat_lt(a2458, a2459) {
                let v5: u64 = f328(v0.clone(), v1, v3)?;
                Ok(Some(Adt41::C0(v5, List::cons(f44(v0, v3, {
                    let a2460 = v5;
                    let a2461 = v3;
                    nat_sub(a2460, a2461)
                }), match v2 {
                    Adt41::C0(_, h2462) => {
                        h2462
                    }
                }))))
            } else {
                let v6: u64 = f166(v0.clone(), v3)?;
                let v7: u64 = f329(v0.clone(), v3)?;
                Ok(Some(Adt41::C0({
                    let a2463 = v3;
                    let a2464 = v6;
                    nat_add(a2463, a2464)?
                }, List::cons(if f330(v7)? {
                    f331(v7)
                } else {
                    f44(v0, v3, v6)
                }, match v2 {
                    Adt41::C0(_, h2465) => {
                        h2465
                    }
                }))))
            }
        }
    } else {
        Ok(None::<Adt41>)
    }
}

pub fn f323(v0: List<List<(Bytes, Adt6)>>) -> R<List<List<(Bytes, Adt6)>>> {
    Ok(f298({
        let (_, h2466) = {
            let (h2467, _) = f332(Fn46::F333, {
                let a2469 = {
                    let a2468 = v0.clone();
                    length_list(a2468)
                };
                let a2470 = 1u64;
                nat_add(a2469, a2470)?
            }, (v0, List::<List<(Bytes, Adt6)>>::nil()))?;
            h2467
        };
        h2466
    }))
}

pub fn f324(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m2473 = {
        let a2471 = v0;
        let a2472 = v1;
        index_bytes(a2471, a2472)
    };
    match m2473 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            if f334(v2)? {
                Ok(Some({
                    let a2474 = v1;
                    let a2475 = 1u64;
                    nat_add(a2474, a2475)?
                }))
            } else {
                Ok(None::<u64>)
            }
        }
    }
}

pub fn f325(v0: u8) -> R<u64> {
    let a2522 = {
        let v1: u8 = v0;
        let a2520 = {
            let a2496 = {
                let a2484 = {
                    let a2478 = {
                        let a2476 = v1;
                        let a2477 = 128u8;
                        fixed_u8::bit_and(a2476, a2477)
                    };
                    let a2479 = 128u8;
                    if equal(a2478, a2479) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a2485 = {
                    let a2482 = {
                        let a2480 = v1;
                        let a2481 = 64u8;
                        fixed_u8::bit_and(a2480, a2481)
                    };
                    let a2483 = 64u8;
                    if equal(a2482, a2483) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2484, a2485)?
            };
            let a2497 = {
                let a2494 = {
                    let a2488 = {
                        let a2486 = v1;
                        let a2487 = 32u8;
                        fixed_u8::bit_and(a2486, a2487)
                    };
                    let a2489 = 32u8;
                    if equal(a2488, a2489) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a2495 = {
                    let a2492 = {
                        let a2490 = v1;
                        let a2491 = 16u8;
                        fixed_u8::bit_and(a2490, a2491)
                    };
                    let a2493 = 16u8;
                    if equal(a2492, a2493) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2494, a2495)?
            };
            nat_add(a2496, a2497)?
        };
        let a2521 = {
            let a2518 = {
                let a2506 = {
                    let a2500 = {
                        let a2498 = v1;
                        let a2499 = 8u8;
                        fixed_u8::bit_and(a2498, a2499)
                    };
                    let a2501 = 8u8;
                    if equal(a2500, a2501) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a2507 = {
                    let a2504 = {
                        let a2502 = v1;
                        let a2503 = 4u8;
                        fixed_u8::bit_and(a2502, a2503)
                    };
                    let a2505 = 4u8;
                    if equal(a2504, a2505) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2506, a2507)?
            };
            let a2519 = {
                let a2516 = {
                    let a2510 = {
                        let a2508 = v1;
                        let a2509 = 2u8;
                        fixed_u8::bit_and(a2508, a2509)
                    };
                    let a2511 = 2u8;
                    if equal(a2510, a2511) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a2517 = {
                    let a2514 = {
                        let a2512 = v1;
                        let a2513 = 1u8;
                        fixed_u8::bit_and(a2512, a2513)
                    };
                    let a2515 = 1u8;
                    if equal(a2514, a2515) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2516, a2517)?
            };
            nat_add(a2518, a2519)?
        };
        nat_add(a2520, a2521)?
    };
    let a2523 = 48u64;
    Ok(nat_sub(a2522, a2523))
}

pub fn f326(v0: u64) -> bool {
    if f290(v0) {
        true
    } else {
        let a2524 = 47u64;
        let a2525 = v0;
        if if nat_lt(a2524, a2525) {
            let a2526 = v0;
            let a2527 = 58u64;
            nat_lt(a2526, a2527)
        } else {
            false
        } {
            true
        } else {
            let a2528 = v0;
            let a2529 = 46u64;
            if nat_eq(a2528, a2529) {
                true
            } else {
                let a2530 = v0;
                let a2531 = 39u64;
                if nat_eq(a2530, a2531) {
                    true
                } else {
                    let a2532 = v0;
                    let a2533 = 47u64;
                    if nat_eq(a2532, a2533) {
                        true
                    } else {
                        let a2534 = v0;
                        let a2535 = 45u64;
                        nat_eq(a2534, a2535)
                    }
                }
            }
        }
    }
}

pub fn f327(v0: u64) -> Bytes {
    let a2536 = v0;
    let a2537 = 34u64;
    if nat_eq(a2536, a2537) {
        f134(Str::lit("\\\""))
    } else {
        let a2538 = v0;
        let a2539 = 92u64;
        if nat_eq(a2538, a2539) {
            f134(Str::lit("\\\\"))
        } else {
            let a2540 = v0;
            let a2541 = 8u64;
            if nat_eq(a2540, a2541) {
                f134(Str::lit("\\b"))
            } else {
                let a2542 = v0;
                let a2543 = 12u64;
                if nat_eq(a2542, a2543) {
                    f134(Str::lit("\\f"))
                } else {
                    let a2544 = v0;
                    let a2545 = 10u64;
                    if nat_eq(a2544, a2545) {
                        f134(Str::lit("\\n"))
                    } else {
                        let a2546 = v0;
                        let a2547 = 13u64;
                        if nat_eq(a2546, a2547) {
                            f134(Str::lit("\\r"))
                        } else {
                            let a2548 = v0;
                            let a2549 = 9u64;
                            if nat_eq(a2548, a2549) {
                                f134(Str::lit("\\t"))
                            } else {
                                f165(f134(Str::lit("\\u00")), f335(v0))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f328(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h2550, _) = f55(Fn9::F336(v1, v0), {
        let a2551 = v1;
        let a2552 = v2;
        nat_sub(a2551, a2552)
    }, v2)?;
    Ok(h2550)
}

pub fn f329(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f132(v0.clone(), v1)?;
    let v3: u64 = {
        let a2555 = f132(v0.clone(), {
            let a2553 = v1;
            let a2554 = 1u64;
            nat_add(a2553, a2554)?
        })?;
        let a2556 = 128u64;
        nat_sub(a2555, a2556)
    };
    let v4: u64 = {
        let a2559 = f132(v0.clone(), {
            let a2557 = v1;
            let a2558 = 2u64;
            nat_add(a2557, a2558)?
        })?;
        let a2560 = 128u64;
        nat_sub(a2559, a2560)
    };
    let a2561 = v2;
    let a2562 = 128u64;
    if nat_lt(a2561, a2562) {
        Ok(v2)
    } else {
        let a2563 = v2;
        let a2564 = 224u64;
        if nat_lt(a2563, a2564) {
            let a2569 = {
                let a2567 = {
                    let a2565 = v2;
                    let a2566 = 192u64;
                    nat_sub(a2565, a2566)
                };
                let a2568 = 64u64;
                nat_mul(a2567, a2568)?
            };
            let a2570 = v3;
            nat_add(a2569, a2570)
        } else {
            let a2571 = v2;
            let a2572 = 240u64;
            if nat_lt(a2571, a2572) {
                let a2581 = {
                    let a2575 = {
                        let a2573 = v2;
                        let a2574 = 224u64;
                        nat_sub(a2573, a2574)
                    };
                    let a2576 = 4096u64;
                    nat_mul(a2575, a2576)?
                };
                let a2582 = {
                    let a2579 = {
                        let a2577 = v3;
                        let a2578 = 64u64;
                        nat_mul(a2577, a2578)?
                    };
                    let a2580 = v4;
                    nat_add(a2579, a2580)?
                };
                nat_add(a2581, a2582)
            } else {
                let a2599 = {
                    let a2585 = {
                        let a2583 = v2;
                        let a2584 = 240u64;
                        nat_sub(a2583, a2584)
                    };
                    let a2586 = 262144u64;
                    nat_mul(a2585, a2586)?
                };
                let a2600 = {
                    let a2597 = {
                        let a2587 = v3;
                        let a2588 = 4096u64;
                        nat_mul(a2587, a2588)?
                    };
                    let a2598 = {
                        let a2595 = {
                            let a2589 = v4;
                            let a2590 = 64u64;
                            nat_mul(a2589, a2590)?
                        };
                        let a2596 = {
                            let a2593 = f132(v0, {
                                let a2591 = v1;
                                let a2592 = 3u64;
                                nat_add(a2591, a2592)?
                            })?;
                            let a2594 = 128u64;
                            nat_sub(a2593, a2594)
                        };
                        nat_add(a2595, a2596)?
                    };
                    nat_add(a2597, a2598)?
                };
                nat_add(a2599, a2600)
            }
        }
    }
}

pub fn f330(v0: u64) -> R<bool> {
    let v1: u64 = {
        let a2602 = {
            let a2601 = f337();
            length_bytes(a2601)
        };
        let a2603 = 6u64;
        let a2604 = 0u64;
        nat_quot(a2602, a2603, a2604)
    };
    let v2: u64 = {
        let m2607 = {
            let (h2606, _) = f338(Fn47::F339(v0), 32u64, Adt42::C0(0u64, v1))?;
            h2606
        };
        match m2607 {
            Adt42::C0(h2605, _) => {
                h2605
            }
        }
    };
    let a2608 = v2;
    let a2609 = v1;
    if nat_lt(a2608, a2609) {
        let a2610 = f340(v2, 0u64)?;
        let a2611 = v0;
        Ok(nat_le(a2610, a2611))
    } else {
        Ok(false)
    }
}

pub fn f331(v0: u64) -> Bytes {
    let a2612 = v0;
    let a2613 = 65536u64;
    if nat_lt(a2612, a2613) {
        f165(f134(Str::lit("\\u")), f192(v0))
    } else {
        f165(f134(Str::lit("\\U")), f165(f192({
            let a2614 = v0;
            let a2615 = 65536u64;
            let a2616 = 0u64;
            nat_quot(a2614, a2615, a2616)
        }), f192(v0)))
    }
}

pub fn f332(v0: Fn46, p2621: u64, p2622: (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)) -> R<((List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>), bool)> {
    let m2620 = (p2621, p2622);
    {
        let mut m2620 = m2620;
        loop {
            let step = {
                let (v1, v2) = m2620;
                let m2617 = v1;
                if m2617 == 0 {
                    Err::<(u64, (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)), R<((List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m2617 - 1;
                    let m2619 = {
                        let c2618: Fn46 = v0.clone();
                        c2618.apply(v2.clone())?
                    };
                    match m2619 {
                        None => {
                            Err::<(u64, (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)), R<((List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>), bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)), R<((List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>), bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m2620 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f333(v0: (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)) -> R<Option<(List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)>> {
    f341(v0)
}

pub fn f334(v0: u8) -> R<bool> {
    let v2: u64 = {
        let v1: u8 = v0;
        let a2667 = {
            let a2643 = {
                let a2631 = {
                    let a2625 = {
                        let a2623 = v1;
                        let a2624 = 128u8;
                        fixed_u8::bit_and(a2623, a2624)
                    };
                    let a2626 = 128u8;
                    if equal(a2625, a2626) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a2632 = {
                    let a2629 = {
                        let a2627 = v1;
                        let a2628 = 64u8;
                        fixed_u8::bit_and(a2627, a2628)
                    };
                    let a2630 = 64u8;
                    if equal(a2629, a2630) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2631, a2632)?
            };
            let a2644 = {
                let a2641 = {
                    let a2635 = {
                        let a2633 = v1;
                        let a2634 = 32u8;
                        fixed_u8::bit_and(a2633, a2634)
                    };
                    let a2636 = 32u8;
                    if equal(a2635, a2636) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a2642 = {
                    let a2639 = {
                        let a2637 = v1;
                        let a2638 = 16u8;
                        fixed_u8::bit_and(a2637, a2638)
                    };
                    let a2640 = 16u8;
                    if equal(a2639, a2640) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2641, a2642)?
            };
            nat_add(a2643, a2644)?
        };
        let a2668 = {
            let a2665 = {
                let a2653 = {
                    let a2647 = {
                        let a2645 = v1;
                        let a2646 = 8u8;
                        fixed_u8::bit_and(a2645, a2646)
                    };
                    let a2648 = 8u8;
                    if equal(a2647, a2648) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a2654 = {
                    let a2651 = {
                        let a2649 = v1;
                        let a2650 = 4u8;
                        fixed_u8::bit_and(a2649, a2650)
                    };
                    let a2652 = 4u8;
                    if equal(a2651, a2652) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2653, a2654)?
            };
            let a2666 = {
                let a2663 = {
                    let a2657 = {
                        let a2655 = v1;
                        let a2656 = 2u8;
                        fixed_u8::bit_and(a2655, a2656)
                    };
                    let a2658 = 2u8;
                    if equal(a2657, a2658) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a2664 = {
                    let a2661 = {
                        let a2659 = v1;
                        let a2660 = 1u8;
                        fixed_u8::bit_and(a2659, a2660)
                    };
                    let a2662 = 1u8;
                    if equal(a2661, a2662) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2663, a2664)?
            };
            nat_add(a2665, a2666)?
        };
        nat_add(a2667, a2668)?
    };
    let a2669 = 48u64;
    let a2670 = v2;
    if nat_le(a2669, a2670) {
        let a2671 = v2;
        let a2672 = 57u64;
        Ok(nat_le(a2671, a2672))
    } else {
        Ok(false)
    }
}

pub fn f335(v0: u64) -> Bytes {
    f165(f211(v0, 16u64), f212(v0))
}

pub fn f336(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f342(v1, v0, v2)
}

pub fn f337() -> Bytes {
    Bytes::lit(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x1f, 0x00, 0x00, 0x25, 0x00, 0x00, 0x25, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x85, 0x00, 0x00, 0x85, 0x00, 0x00, 0xa0, 0x00, 0x00, 0xa0, 0x00, 0x03, 0x00, 0x00, 0x03, 0x4e, 0x00, 0x03, 0x50, 0x00, 0x03, 0x6f, 0x00, 0x03, 0x74, 0x00, 0x03, 0x74, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x87, 0x00, 0x03, 0x87, 0x00, 0x04, 0x83, 0x00, 0x04, 0x87, 0x00, 0x05, 0x91, 0x00, 0x05, 0xbd, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xc1, 0x00, 0x05, 0xc2, 0x00, 0x05, 0xc4, 0x00, 0x05, 0xc5, 0x00, 0x05, 0xc7, 0x00, 0x05, 0xc7, 0x00, 0x06, 0x10, 0x00, 0x06, 0x1a, 0x00, 0x06, 0x4b, 0x00, 0x06, 0x5f, 0x00, 0x06, 0x70, 0x00, 0x06, 0x70, 0x00, 0x06, 0xd6, 0x00, 0x06, 0xdc, 0x00, 0x06, 0xdf, 0x00, 0x06, 0xe4, 0x00, 0x06, 0xe7, 0x00, 0x06, 0xe8, 0x00, 0x06, 0xea, 0x00, 0x06, 0xed, 0x00, 0x07, 0x11, 0x00, 0x07, 0x11, 0x00, 0x07, 0x30, 0x00, 0x07, 0x4a, 0x00, 0x07, 0xeb, 0x00, 0x07, 0xf3, 0x00, 0x07, 0xfd, 0x00, 0x07, 0xfd, 0x00, 0x08, 0x16, 0x00, 0x08, 0x19, 0x00, 0x08, 0x1b, 0x00, 0x08, 0x23, 0x00, 0x08, 0x25, 0x00, 0x08, 0x27, 0x00, 0x08, 0x29, 0x00, 0x08, 0x2d, 0x00, 0x08, 0x59, 0x00, 0x08, 0x5b, 0x00, 0x08, 0x97, 0x00, 0x08, 0x9f, 0x00, 0x08, 0xca, 0x00, 0x08, 0xe1, 0x00, 0x08, 0xe3, 0x00, 0x08, 0xff, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x51, 0x00, 0x09, 0x54, 0x00, 0x09, 0x58, 0x00, 0x09, 0x5f, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xdc, 0x00, 0x09, 0xdd, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xfe, 0x00, 0x09, 0xfe, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x59, 0x00, 0x0a, 0x5b, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xcd, 0x00, 0x0a, 0xcd, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x56, 0x00, 0x0b, 0x57, 0x00, 0x0b, 0x5c, 0x00, 0x0b, 0x5d, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xd7, 0x00, 0x0b, 0xd7, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x55, 0x00, 0x0c, 0x56, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xd5, 0x00, 0x0c, 0xd6, 0x00, 0x0d, 0x3b, 0x00, 0x0d, 0x3c, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xdf, 0x00, 0x0d, 0xdf, 0x00, 0x0e, 0x38, 0x00, 0x0e, 0x3a, 0x00, 0x0e, 0x48, 0x00, 0x0e, 0x4b, 0x00, 0x0e, 0xb8, 0x00, 0x0e, 0xba, 0x00, 0x0e, 0xc8, 0x00, 0x0e, 0xcb, 0x00, 0x0f, 0x18, 0x00, 0x0f, 0x19, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x71, 0x00, 0x0f, 0x76, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x7a, 0x00, 0x0f, 0x7d, 0x00, 0x0f, 0x80, 0x00, 0x0f, 0x84, 0x00, 0x0f, 0x86, 0x00, 0x0f, 0x87, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xc6, 0x00, 0x0f, 0xc6, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x37, 0x00, 0x10, 0x37, 0x00, 0x10, 0x39, 0x00, 0x10, 0x3a, 0x00, 0x10, 0x8d, 0x00, 0x10, 0x8d, 0x00, 0x11, 0x61, 0x00, 0x11, 0x75, 0x00, 0x11, 0xa8, 0x00, 0x11, 0xc2, 0x00, 0x13, 0x5d, 0x00, 0x13, 0x5f, 0x00, 0x16, 0x80, 0x00, 0x16, 0x80, 0x00, 0x17, 0x14, 0x00, 0x17, 0x15, 0x00, 0x17, 0x34, 0x00, 0x17, 0x34, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xdd, 0x00, 0x17, 0xdd, 0x00, 0x18, 0xa9, 0x00, 0x18, 0xa9, 0x00, 0x19, 0x39, 0x00, 0x19, 0x3b, 0x00, 0x1a, 0x17, 0x00, 0x1a, 0x18, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x75, 0x00, 0x1a, 0x7c, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0xb0, 0x00, 0x1a, 0xbd, 0x00, 0x1a, 0xbf, 0x00, 0x1a, 0xdd, 0x00, 0x1a, 0xe0, 0x00, 0x1a, 0xeb, 0x00, 0x1b, 0x34, 0x00, 0x1b, 0x35, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x6b, 0x00, 0x1b, 0x73, 0x00, 0x1b, 0xaa, 0x00, 0x1b, 0xab, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xf2, 0x00, 0x1b, 0xf3, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0xd0, 0x00, 0x1c, 0xd2, 0x00, 0x1c, 0xd4, 0x00, 0x1c, 0xe0, 0x00, 0x1c, 0xe2, 0x00, 0x1c, 0xe8, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf8, 0x00, 0x1c, 0xf9, 0x00, 0x1d, 0xc0, 0x00, 0x1d, 0xff, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xee, 0x00, 0x1f, 0xef, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfd, 0x00, 0x1f, 0xfd, 0x00, 0x20, 0x00, 0x00, 0x20, 0x0a, 0x00, 0x20, 0x28, 0x00, 0x20, 0x29, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0xd0, 0x00, 0x20, 0xdc, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe5, 0x00, 0x20, 0xf0, 0x00, 0x21, 0x26, 0x00, 0x21, 0x26, 0x00, 0x21, 0x2a, 0x00, 0x21, 0x2b, 0x00, 0x23, 0x29, 0x00, 0x23, 0x2a, 0x00, 0x2a, 0xdc, 0x00, 0x2a, 0xdc, 0x00, 0x2c, 0xef, 0x00, 0x2c, 0xf1, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0xe0, 0x00, 0x2d, 0xff, 0x00, 0x30, 0x00, 0x00, 0x30, 0x00, 0x00, 0x30, 0x2a, 0x00, 0x30, 0x2f, 0x00, 0x30, 0x99, 0x00, 0x30, 0x9a, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x74, 0x00, 0xa6, 0x7d, 0x00, 0xa6, 0x9e, 0x00, 0xa6, 0x9f, 0x00, 0xa6, 0xf0, 0x00, 0xa6, 0xf1, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xe0, 0x00, 0xa8, 0xf1, 0x00, 0xa9, 0x2b, 0x00, 0xa9, 0x2d, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xc0, 0x00, 0xa9, 0xc0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb2, 0x00, 0xaa, 0xb4, 0x00, 0xaa, 0xb7, 0x00, 0xaa, 0xb8, 0x00, 0xaa, 0xbe, 0x00, 0xaa, 0xbf, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xf6, 0x00, 0xaa, 0xf6, 0x00, 0xab, 0xed, 0x00, 0xab, 0xed, 0x00, 0xf9, 0x00, 0x00, 0xfa, 0x0d, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x15, 0x00, 0xfa, 0x1e, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x25, 0x00, 0xfa, 0x26, 0x00, 0xfa, 0x2a, 0x00, 0xfa, 0x6d, 0x00, 0xfa, 0x70, 0x00, 0xfa, 0xd9, 0x00, 0xfb, 0x1d, 0x00, 0xfb, 0x1f, 0x00, 0xfb, 0x2a, 0x00, 0xfb, 0x36, 0x00, 0xfb, 0x38, 0x00, 0xfb, 0x3c, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x40, 0x00, 0xfb, 0x41, 0x00, 0xfb, 0x43, 0x00, 0xfb, 0x44, 0x00, 0xfb, 0x46, 0x00, 0xfb, 0x4e, 0x00, 0xfe, 0x20, 0x00, 0xfe, 0x2f, 0x00, 0xfe, 0xff, 0x00, 0xfe, 0xff, 0x01, 0x01, 0xfd, 0x01, 0x01, 0xfd, 0x01, 0x02, 0xe0, 0x01, 0x02, 0xe0, 0x01, 0x03, 0x76, 0x01, 0x03, 0x7a, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x38, 0x01, 0x0a, 0x3a, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0xe5, 0x01, 0x0a, 0xe6, 0x01, 0x0d, 0x24, 0x01, 0x0d, 0x27, 0x01, 0x0d, 0x69, 0x01, 0x0d, 0x6d, 0x01, 0x0e, 0xab, 0x01, 0x0e, 0xac, 0x01, 0x0e, 0xfa, 0x01, 0x0e, 0xfb, 0x01, 0x0e, 0xfd, 0x01, 0x0e, 0xff, 0x01, 0x0f, 0x46, 0x01, 0x0f, 0x50, 0x01, 0x0f, 0x82, 0x01, 0x0f, 0x85, 0x01, 0x10, 0x46, 0x01, 0x10, 0x46, 0x01, 0x10, 0x70, 0x01, 0x10, 0x70, 0x01, 0x10, 0x7f, 0x01, 0x10, 0x7f, 0x01, 0x10, 0xb9, 0x01, 0x10, 0xba, 0x01, 0x11, 0x00, 0x01, 0x11, 0x02, 0x01, 0x11, 0x27, 0x01, 0x11, 0x27, 0x01, 0x11, 0x33, 0x01, 0x11, 0x34, 0x01, 0x11, 0x73, 0x01, 0x11, 0x73, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xca, 0x01, 0x11, 0xca, 0x01, 0x12, 0x35, 0x01, 0x12, 0x36, 0x01, 0x12, 0xe9, 0x01, 0x12, 0xea, 0x01, 0x13, 0x3b, 0x01, 0x13, 0x3c, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x57, 0x01, 0x13, 0x57, 0x01, 0x13, 0x66, 0x01, 0x13, 0x6c, 0x01, 0x13, 0x70, 0x01, 0x13, 0x74, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc7, 0x01, 0x13, 0xc9, 0x01, 0x13, 0xce, 0x01, 0x13, 0xd0, 0x01, 0x14, 0x42, 0x01, 0x14, 0x42, 0x01, 0x14, 0x46, 0x01, 0x14, 0x46, 0x01, 0x14, 0x5e, 0x01, 0x14, 0x5e, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xba, 0x01, 0x14, 0xba, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xc2, 0x01, 0x14, 0xc3, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xbf, 0x01, 0x15, 0xc0, 0x01, 0x16, 0x3f, 0x01, 0x16, 0x3f, 0x01, 0x16, 0xb6, 0x01, 0x16, 0xb7, 0x01, 0x17, 0x2b, 0x01, 0x17, 0x2b, 0x01, 0x18, 0x39, 0x01, 0x18, 0x3a, 0x01, 0x19, 0x30, 0x01, 0x19, 0x30, 0x01, 0x19, 0x3d, 0x01, 0x19, 0x3e, 0x01, 0x19, 0x43, 0x01, 0x19, 0x43, 0x01, 0x19, 0xe0, 0x01, 0x19, 0xe0, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x99, 0x01, 0x1a, 0x99, 0x01, 0x1c, 0x3f, 0x01, 0x1c, 0x3f, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x44, 0x01, 0x1d, 0x45, 0x01, 0x1d, 0x97, 0x01, 0x1d, 0x97, 0x01, 0x1f, 0x41, 0x01, 0x1f, 0x42, 0x01, 0x61, 0x1e, 0x01, 0x61, 0x29, 0x01, 0x61, 0x2f, 0x01, 0x61, 0x2f, 0x01, 0x6a, 0xf0, 0x01, 0x6a, 0xf4, 0x01, 0x6b, 0x30, 0x01, 0x6b, 0x36, 0x01, 0x6d, 0x67, 0x01, 0x6d, 0x68, 0x01, 0x6f, 0xf0, 0x01, 0x6f, 0xf1, 0x01, 0xbc, 0x9e, 0x01, 0xbc, 0x9e, 0x01, 0xd1, 0x5e, 0x01, 0xd1, 0x69, 0x01, 0xd1, 0x6d, 0x01, 0xd1, 0x72, 0x01, 0xd1, 0x7b, 0x01, 0xd1, 0x82, 0x01, 0xd1, 0x85, 0x01, 0xd1, 0x8b, 0x01, 0xd1, 0xaa, 0x01, 0xd1, 0xad, 0x01, 0xd1, 0xbb, 0x01, 0xd1, 0xc0, 0x01, 0xd2, 0x42, 0x01, 0xd2, 0x44, 0x01, 0xe0, 0x00, 0x01, 0xe0, 0x06, 0x01, 0xe0, 0x08, 0x01, 0xe0, 0x18, 0x01, 0xe0, 0x1b, 0x01, 0xe0, 0x21, 0x01, 0xe0, 0x23, 0x01, 0xe0, 0x24, 0x01, 0xe0, 0x26, 0x01, 0xe0, 0x2a, 0x01, 0xe0, 0x8f, 0x01, 0xe0, 0x8f, 0x01, 0xe1, 0x30, 0x01, 0xe1, 0x36, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xec, 0x01, 0xe2, 0xef, 0x01, 0xe4, 0xec, 0x01, 0xe4, 0xef, 0x01, 0xe5, 0xee, 0x01, 0xe5, 0xef, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xee, 0x01, 0xe6, 0xef, 0x01, 0xe6, 0xf5, 0x01, 0xe6, 0xf5, 0x01, 0xe8, 0xd0, 0x01, 0xe8, 0xd6, 0x01, 0xe9, 0x44, 0x01, 0xe9, 0x4a, 0x02, 0xf8, 0x00, 0x02, 0xfa, 0x1d])
}

pub fn f338(v0: Fn47, p2677: u64, p2678: Adt42) -> R<(Adt42, bool)> {
    let m2676 = (p2677, p2678);
    {
        let mut m2676 = m2676;
        loop {
            let step = {
                let (v1, v2) = m2676;
                let m2673 = v1;
                if m2673 == 0 {
                    Err::<(u64, Adt42), R<(Adt42, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m2673 - 1;
                    let m2675 = {
                        let c2674: Fn47 = v0.clone();
                        c2674.apply(v2.clone())?
                    };
                    match m2675 {
                        None => {
                            Err::<(u64, Adt42), R<(Adt42, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt42), R<(Adt42, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m2676 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f339(v0: u64, v1: Adt42) -> R<Option<Adt42>> {
    f343(v0, v1)
}

pub fn f340(v0: u64, v1: u64) -> R<u64> {
    let v2: u64 = {
        let a2681 = {
            let a2679 = v0;
            let a2680 = 6u64;
            nat_mul(a2679, a2680)?
        };
        let a2682 = v1;
        nat_add(a2681, a2682)?
    };
    let a2693 = {
        let a2683 = f132(f337(), v2)?;
        let a2684 = 65536u64;
        nat_mul(a2683, a2684)?
    };
    let a2694 = {
        let a2691 = {
            let a2687 = f132(f337(), {
                let a2685 = v2;
                let a2686 = 1u64;
                nat_add(a2685, a2686)?
            })?;
            let a2688 = 256u64;
            nat_mul(a2687, a2688)?
        };
        let a2692 = f132(f337(), {
            let a2689 = v2;
            let a2690 = 2u64;
            nat_add(a2689, a2690)?
        })?;
        nat_add(a2691, a2692)?
    };
    nat_add(a2693, a2694)
}

pub fn f341(v0: (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)) -> R<Option<(List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)>> {
    let v1: List<List<(Bytes, Adt6)>> = {
        let (h2695, _) = v0;
        h2695
    };
    let v2: List<List<(Bytes, Adt6)>> = {
        let (_, h2696) = v0;
        h2696
    };
    let m2697 = v1;
    match m2697.uncons() {
        None => {
            Ok(None::<(List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)>)
        }
        Some((v3, v4)) => {
            let m2698 = v4;
            match m2698.uncons() {
                None => {
                    Ok(Some((List::<List<(Bytes, Adt6)>>::nil(), List::cons(v3, v2))))
                }
                Some((v5, v6)) => {
                    Ok(Some((v6, List::cons(f344(v3, v5)?, v2))))
                }
            }
        }
    }
}

pub fn f342(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a2699 = v2;
    let a2700 = v1;
    if nat_lt(a2699, a2700) {
        if f345(f132(v0, v2)?) {
            Ok(Some({
                let a2701 = v2;
                let a2702 = 1u64;
                nat_add(a2701, a2702)?
            }))
        } else {
            Ok(None::<u64>)
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f343(v0: u64, v1: Adt42) -> R<Option<Adt42>> {
    let v2: u64 = match v1.clone() {
        Adt42::C0(h2703, _) => {
            h2703
        }
    };
    let v3: u64 = match v1 {
        Adt42::C0(_, h2704) => {
            h2704
        }
    };
    let a2705 = v2;
    let a2706 = v3;
    if nat_lt(a2705, a2706) {
        let v4: u64 = {
            let a2709 = {
                let a2707 = v2;
                let a2708 = v3;
                nat_add(a2707, a2708)?
            };
            let a2710 = 2u64;
            let a2711 = 0u64;
            nat_quot(a2709, a2710, a2711)
        };
        let a2712 = f340(v4, 3u64)?;
        let a2713 = v0;
        if nat_lt(a2712, a2713) {
            Ok(Some(Adt42::C0({
                let a2714 = v4;
                let a2715 = 1u64;
                nat_add(a2714, a2715)?
            }, v3)))
        } else {
            Ok(Some(Adt42::C0(v2, v4)))
        }
    } else {
        Ok(None::<Adt42>)
    }
}

pub fn f344(v0: List<(Bytes, Adt6)>, v1: List<(Bytes, Adt6)>) -> R<List<(Bytes, Adt6)>> {
    let v2: u64 = {
        let a2720 = {
            let a2718 = {
                let a2716 = v0.clone();
                length_list(a2716)
            };
            let a2719 = {
                let a2717 = v1.clone();
                length_list(a2717)
            };
            nat_add(a2718, a2719)?
        };
        let a2721 = 1u64;
        nat_add(a2720, a2721)?
    };
    Ok(f297({
        let (_, h2722) = {
            let (_, h2723) = {
                let (h2724, _) = f346(Fn48::F347, v2, (v0, (v1, List::<(Bytes, Adt6)>::nil())));
                h2724
            };
            h2723
        };
        h2722
    }))
}

pub fn f345(v0: u64) -> bool {
    let a2725 = v0;
    let a2726 = 32u64;
    if nat_lt(a2725, a2726) {
        false
    } else {
        let a2727 = v0;
        let a2728 = 127u64;
        if nat_lt(a2727, a2728) {
            let a2729 = v0;
            let a2730 = 34u64;
            if nat_eq(a2729, a2730) {
                false
            } else {
                let a2731 = v0;
                let a2732 = 92u64;
                if nat_eq(a2731, a2732) {
                    false
                } else {
                    let a2735 = {
                        let a2733 = v0;
                        let a2734 = 37u64;
                        nat_eq(a2733, a2734)
                    };
                    bool_not(a2735)
                }
            }
        } else {
            false
        }
    }
}

pub fn f346(v0: Fn48, p2740: u64, p2741: (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))) -> ((List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>)), bool) {
    let m2739 = (p2740, p2741);
    {
        let mut m2739 = m2739;
        loop {
            let step = {
                let (v1, v2) = m2739;
                let m2736 = v1;
                if m2736 == 0 {
                    Err::<(u64, (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))), ((List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>)), bool)>((v2, false))
                } else {
                    let v3 = m2736 - 1;
                    let m2738 = {
                        let c2737: Fn48 = v0.clone();
                        c2737.apply(v2.clone())
                    };
                    match m2738 {
                        None => {
                            Err::<(u64, (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))), ((List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>)), bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))), ((List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>)), bool)>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m2739 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f347(v0: (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))) -> Option<(List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))> {
    f348(v0)
}

pub fn f348(v0: (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))) -> Option<(List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))> {
    let v1: List<(Bytes, Adt6)> = {
        let (h2742, _) = v0.clone();
        h2742
    };
    let v2: List<(Bytes, Adt6)> = {
        let (h2743, _) = {
            let (_, h2744) = v0.clone();
            h2744
        };
        h2743
    };
    let v3: List<(Bytes, Adt6)> = {
        let (_, h2745) = {
            let (_, h2746) = v0;
            h2746
        };
        h2745
    };
    let m2747 = v1.clone();
    match m2747.uncons() {
        None => {
            let m2748 = v2;
            match m2748.uncons() {
                None => {
                    None::<(List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))>
                }
                Some((v4, v5)) => {
                    Some((List::<(Bytes, Adt6)>::nil(), (v5, List::cons(v4, v3))))
                }
            }
        }
        Some((v6, v7)) => {
            let m2749 = v2.clone();
            match m2749.uncons() {
                None => {
                    Some((v7, (List::<(Bytes, Adt6)>::nil(), List::cons(v6, v3))))
                }
                Some((v8, v9)) => {
                    if f110({
                        let (h2750, _) = v8.clone();
                        h2750
                    }, {
                        let (h2751, _) = v6.clone();
                        h2751
                    }) {
                        Some((v1, (v9, List::cons(v8, v3))))
                    } else {
                        Some((v7, (v2, List::cons(v6, v3))))
                    }
                }
            }
        }
    }
}

pub fn run(p0: Bytes) -> R<Result<Adt0, Adt8>> {
    f0(p0)
}

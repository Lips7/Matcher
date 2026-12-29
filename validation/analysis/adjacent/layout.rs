// Isolated static layout and slice-access inspection. No scans or timing.
#![no_std]
#![allow(dead_code)]

extern crate alloc;
use alloc::boxed::Box;
use core::{mem::size_of, ops::Deref, slice};

enum Scope {
    Raw,
    Compact,
    Transformed,
}

pub struct Evidence {
    fact: usize,
    threshold: u32,
    negative: bool,
    guard: u8,
    first_direct: bool,
    scope: Scope,
}

pub enum Items<T> {
    One(T),
    Many(Box<[T]>),
}

pub enum ThreeWay {
    One(Evidence),
    Pair([Evidence; 2]),
    Many(Box<[Evidence]>),
}

pub enum Posting {
    Inline([Evidence; 2]),
    Many(Box<[Evidence]>),
}

impl Deref for Posting {
    type Target = [Evidence];

    #[inline]
    fn deref(&self) -> &[Evidence] {
        match self {
            Self::Inline(pair) => &pair[..1 + usize::from(pair[1].fact != usize::MAX)],
            Self::Many(owners) => owners,
        }
    }
}

#[unsafe(no_mangle)]
pub static WIDTHS: [u8; 4] = [
    size_of::<Evidence>() as u8,
    size_of::<Items<Evidence>>() as u8,
    size_of::<ThreeWay>() as u8,
    size_of::<Posting>() as u8,
];

#[unsafe(no_mangle)]
pub fn old(row: &Items<Evidence>) -> &[Evidence] {
    match row {
        Items::One(e) => slice::from_ref(e),
        Items::Many(b) => b,
    }
}

#[unsafe(no_mangle)]
pub fn three_way(row: &ThreeWay) -> &[Evidence] {
    match row {
        ThreeWay::One(e) => slice::from_ref(e),
        ThreeWay::Pair(b) => b,
        ThreeWay::Many(b) => b,
    }
}

#[unsafe(no_mangle)]
pub fn inline_pair(row: &Posting) -> &[Evidence] {
    row
}

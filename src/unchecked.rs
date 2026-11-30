//! The crate's only `unsafe` code, compiled with the `unsafe-speed` feature.
//!
//! [`Spare`] is the fast loop's buffer for a sink that is a `String`. It
//! stores the loop's output straight into the string's spare capacity. The
//! safe buffer writes to an array first, then checks that the array is UTF-8
//! and copies it over. This one skips the array, the check, and the copy.
//!
//! # Why it is sound
//!
//! The argument rests on this file alone. No safe code outside it, and no
//! content of the generated tables, can make these operations undefined.
//!
//! - **The string stays UTF-8.** `push` clears the high bit of every byte
//!   before storing it, so it can only store ASCII. For the ASCII that the
//!   loop passes, clearing the bit changes nothing.
//! - **Stores stay inside the allocation.** `next` and `room` come from
//!   `Vec::spare_capacity_mut`. [`Spare::store`] is the only place that
//!   writes. It stores eight bytes only when `room` is at least 8, and
//!   `room` shrinks by every byte that `next` advances.
//! - **The pointer is never stale.** `Spare` holds the sink exclusively, so
//!   nothing else can grow or move the string. Each of its own operations
//!   that hands the string to other code sets `room` to zero first, and the
//!   pointer is fetched again before the next store.
//! - **The length covers only written bytes.** `pending` counts the bytes
//!   stored since the pointer was fetched, all of them inside the spare
//!   capacity. [`Spare::commit`] adds that count to the length, after it
//!   has checked that the bytes still sit right behind the string's
//!   contents. A sink that handed out a different string each time would
//!   fail that check and lose output, but it could not corrupt memory.
//!
//! Miri runs the tests of this module in CI.

use super::{Gather, Sink, HIGH_BITS};
use core::{mem, ptr, str};

/// A [`Gather`] buffer that is the spare capacity of the sink's `String`.
///
/// Invariants, which only the methods below can affect:
///
/// 1. When `room` is not zero, `next` is valid for writes of `room` bytes,
///    and they lie in the spare capacity of the sink's string, `pending`
///    bytes after its length.
/// 2. The `pending` bytes that precede `next` have been written, and they
///    are ASCII.
pub(super) struct Spare<'a, S> {
    output: &'a mut S,
    /// Where the next byte goes.
    next: *mut u8,
    /// How many bytes of spare capacity start at `next`.
    room: usize,
    /// How many bytes have been stored and are not yet part of the string.
    pending: usize,
}

impl<'a, S: Sink> Spare<'a, S> {
    pub(super) fn new(output: &'a mut S) -> Self {
        let mut spare = Self {
            output,
            next: ptr::null_mut(),
            room: 0,
            pending: 0,
        };
        spare.acquire();
        spare
    }

    /// Points `next` at the string's spare capacity. A sink without a string
    /// leaves `room` at zero, and every push then takes the safe path.
    fn acquire(&mut self) {
        debug_assert_eq!(self.pending, 0);
        self.room = 0;
        if let Some(string) = self.output.string() {
            // SAFETY: the vector is only used to find its spare capacity,
            // which is not part of the string's contents.
            let spare = unsafe { string.as_mut_vec() }.spare_capacity_mut();
            self.room = spare.len();
            self.next = spare.as_mut_ptr().cast::<u8>();
        }
    }

    /// Makes the pending bytes part of the string, and gives up the pointer.
    fn commit(&mut self) {
        let pending = mem::take(&mut self.pending);
        let next = self.next;
        self.room = 0;
        if pending == 0 {
            return;
        }
        let Some(string) = self.output.string() else {
            return;
        };
        // SAFETY: the vector is used only to grow its length over ASCII
        // bytes, as argued below, so the string stays UTF-8.
        let bytes = unsafe { string.as_mut_vec() };
        let spare = bytes.spare_capacity_mut();
        // The pending bytes must be the first bytes of this string's spare
        // capacity. They always are, unless the sink returned another
        // string or moved this one, and then they are left out.
        let in_place = ptr::eq(spare.as_ptr().cast::<u8>().wrapping_add(pending), next);
        if in_place && pending <= spare.len() {
            let length = bytes.len().wrapping_add(pending);
            // SAFETY: the check above shows that the `pending` bytes after
            // the current length are the ones that `store` wrote, and that
            // they lie within the capacity.
            unsafe { bytes.set_len(length) };
        }
    }

    /// Stores a word in the spare capacity, when eight bytes of it remain.
    /// Returns whether it did.
    ///
    /// Both callers are in this file, and both pass a word that `push` has
    /// cleared the high bits of. Invariant 2 depends on that.
    #[inline(always)]
    fn store(&mut self, word: &[u8; 8], length: usize) -> bool {
        if self.room < word.len() {
            return false;
        }
        // SAFETY: `room` is at least 8, so by invariant 1 `next` is valid for
        // a write of eight bytes. A byte array has an alignment of 1.
        unsafe { self.next.cast::<[u8; 8]>().write(*word) };
        // SAFETY: `length` is at most 8, which is at most `room`, so the
        // result is inside the same allocation or one byte past its end.
        self.next = unsafe { self.next.add(length) };
        self.room = self.room.wrapping_sub(length);
        self.pending = self.pending.wrapping_add(length);
        true
    }

    /// The push for a word that did not fit, or that follows a direct use of
    /// the sink. It fetches the pointer again and retries. When the capacity
    /// really is used up, it appends through the sink's own checked
    /// interface, which grows the string.
    #[cold]
    #[inline(never)]
    fn push_slow(&mut self, word: &[u8; 8], length: usize) -> Result<(), S::Error> {
        self.commit();
        self.acquire();
        if self.store(word, length) {
            return Ok(());
        }
        let bytes = word.get(..length).unwrap_or_default();
        // `push` cleared the high bits, so this is always valid.
        if let Ok(text) = str::from_utf8(bytes) {
            self.room = 0;
            self.output.write_str(text)?;
        }
        self.acquire();
        Ok(())
    }
}

impl<S: Sink> Gather for Spare<'_, S> {
    type Sink = S;

    #[inline(always)]
    fn push(&mut self, word: &[u8; 8], length: usize) -> Result<(), S::Error> {
        let length = length.min(word.len());
        // Whatever the caller passes, only ASCII is stored.
        let word = (u64::from_le_bytes(*word) & !HIGH_BITS).to_le_bytes();
        if self.store(&word, length) {
            Ok(())
        } else {
            self.push_slow(&word, length)
        }
    }

    #[inline(always)]
    fn sink(&mut self) -> Result<&mut S, S::Error> {
        self.commit();
        Ok(self.output)
    }
}

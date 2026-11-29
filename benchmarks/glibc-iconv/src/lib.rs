//! `iconv -f UTF-8 -t ASCII//TRANSLIT` from the host's GNU libc.
//!
//! The comparison benchmark forbids `unsafe`, so the foreign calls live here.
//! glibc picks its transliteration rules from the process locale. The first
//! call on a thread sets `LC_CTYPE` to `C.UTF-8`, the neutral profile.

use std::cell::RefCell;
use std::ffi::CStr;
use std::io;
use std::ptr;

struct Converter(libc::iconv_t);

impl Converter {
    fn open() -> io::Result<Self> {
        if !set_locale(c"C.UTF-8") {
            return Err(io::Error::other("the C.UTF-8 locale is not installed"));
        }
        // SAFETY: both arguments are NUL-terminated strings that outlive the call.
        let handle = unsafe { libc::iconv_open(c"ASCII//TRANSLIT".as_ptr(), c"UTF-8".as_ptr()) };
        if handle as isize == -1 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(handle))
    }

    fn transliterate(&mut self, input: &str) -> io::Result<String> {
        let mut output = Vec::<u8>::with_capacity(input.len().saturating_add(16));
        // iconv takes a mutable pointer for historical reasons and only reads the input.
        let mut source = input.as_ptr().cast_mut().cast::<libc::c_char>();
        let mut source_left = input.len();
        // SAFETY: null buffers reset the conversion state of an open descriptor.
        unsafe {
            libc::iconv(
                self.0,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
        }
        loop {
            let spare = output.spare_capacity_mut();
            let mut target = spare.as_mut_ptr().cast::<libc::c_char>();
            let mut target_left = spare.len();
            let capacity = target_left;
            // SAFETY: `source` covers `source_left` readable bytes of `input`, and
            // `target` covers `target_left` writable bytes of spare capacity.
            let converted = unsafe {
                libc::iconv(
                    self.0,
                    &mut source,
                    &mut source_left,
                    &mut target,
                    &mut target_left,
                )
            };
            let error = io::Error::last_os_error();
            // SAFETY: iconv initialised the bytes it wrote, which is the spare
            // capacity it no longer reports as left.
            unsafe { output.set_len(output.len() + (capacity - target_left)) };
            if converted != usize::MAX {
                break;
            }
            if error.raw_os_error() != Some(libc::E2BIG) {
                return Err(error);
            }
            output.reserve(output.capacity().max(64));
        }
        String::from_utf8(output).map_err(io::Error::other)
    }
}

impl Drop for Converter {
    fn drop(&mut self) {
        // SAFETY: the descriptor came from `iconv_open` and is closed once.
        unsafe { libc::iconv_close(self.0) };
    }
}

fn set_locale(name: &CStr) -> bool {
    // SAFETY: `name` is a NUL-terminated string that outlives the call.
    !unsafe { libc::setlocale(libc::LC_CTYPE, name.as_ptr()) }.is_null()
}

thread_local! {
    static CONVERTER: RefCell<Converter> =
        RefCell::new(Converter::open().expect("glibc iconv with ASCII//TRANSLIT"));
}

/// Converts `input` to ASCII with the host's glibc rules for `C.UTF-8`.
///
/// # Panics
///
/// Panics when the host has no `C.UTF-8` locale or glibc rejects the input.
pub fn transliterate(input: &str) -> String {
    CONVERTER.with(|converter| {
        converter
            .borrow_mut()
            .transliterate(input)
            .expect("glibc iconv converts valid UTF-8")
    })
}

/// Converts `input` with the rules of `locale`, such as `de_DE.UTF-8`, and
/// restores `C.UTF-8`. Returns `None` when the host lacks that locale.
///
/// # Panics
///
/// Panics under the same conditions as [`transliterate`].
pub fn transliterate_in(locale: &CStr, input: &str) -> Option<String> {
    // Opening the converter first keeps its own locale change from undoing ours.
    CONVERTER.with(|_| ());
    if !set_locale(locale) {
        return None;
    }
    let output = transliterate(input);
    set_locale(c"C.UTF-8");
    Some(output)
}

#[cfg(test)]
mod tests {
    #[test]
    fn converts_latin_and_grows_its_buffer() {
        assert_eq!(super::transliterate("Straße · Zürich"), "Strasse . Zurich");
        assert_eq!(super::transliterate(&"½".repeat(100)), " 1/2 ".repeat(100));
        assert_eq!(super::transliterate(""), "");
    }
}

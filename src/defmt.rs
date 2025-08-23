use defmt::{write, Format, Formatter};

use crate::{utf8, BStr};
#[cfg(feature = "alloc")]
use crate::{BString, ByteSlice};

impl Format for BStr {
    // We might not have `alloc` feature here, so we can't use `to_str_lossy`
    // Instead, implement our own version of it that logs directly.
    fn format(&self, fmt: Formatter) {
        match utf8::validate(self.as_bytes()) {
            Ok(()) => {
                // SAFETY: This is safe because of the guarantees provided by
                // utf8::validate.
                write!(fmt, "{}", unsafe {
                    str::from_utf8_unchecked(self.as_bytes())
                })
            }
            Err(err) => {
                let (valid, after) =
                    self.as_bytes().split_at(err.valid_up_to());
                // SAFETY: This is safe because utf8::validate guarantees
                // that all of `valid` is valid UTF-8.
                write!(fmt, "{}\u{FFFD}", unsafe {
                    str::from_utf8_unchecked(valid)
                });
                if let Some(len) = err.error_len() {
                    // recurse...
                    let remaining = BStr::new(&after[len..]);
                    write!(fmt, "{}", remaining);
                }
            }
        }
    }
}

#[cfg(feature = "alloc")]
impl Format for BString {
    fn format(&self, fmt: Formatter) {
        write!(fmt, "{}", *self.to_str_lossy())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_STR: &[u8] = b"Hello,\xFFworld!";
    const EXPECTED_DEFMT_BYTES_BSTR: &[u8] = b"\x00\x00\x01\x00\x02\x00\x03\x00\x06\x00\x00\x00Hello,\x04\x00\x05\x00\x06\x00\x07\x00\x06\x00\x00\x00world!\x00\x00\x00\x00";
    const EXPECTED_DEFMT_BYTES_BSTRING: &[u8] = b"\x00\x00\x01\x00\x02\x00\x03\x00\x0f\x00\x00\x00Hello,\xef\xbf\xbdworld!\x00\x00";

    #[test]
    fn test_bstr_format() {
        let bstr = BStr::new(TEST_STR);
        defmt::println!("{}", bstr);

        let output = defmt::export::fetch_bytes();
        assert_eq!(output, EXPECTED_DEFMT_BYTES_BSTR);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn test_bstring_format() {
        let bstring = BString::from(TEST_STR);
        defmt::println!("{}", bstring);

        let output = defmt::export::fetch_bytes();
        assert_eq!(output, EXPECTED_DEFMT_BYTES_BSTRING);
    }
}

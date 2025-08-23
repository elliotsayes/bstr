use defmt::{write, Format, Formatter};

use crate::{utf8, BStr, BString, ByteSlice};

impl Format for BStr {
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
                    let remaining = after[len..].as_bstr();
                    write!(fmt, "{}", remaining);
                }
            }
        }
    }
}

#[cfg(feature = "alloc")]
impl Format for BString {
    fn format(&self, fmt: Formatter) {
        write!(fmt, "{}", self.as_bstr())
    }
}

#[cfg(feature = "heapless")]
impl<const N: usize> Format for BString<N> {
    fn format(&self, fmt: Formatter) {
        write!(fmt, "{}", self.as_bstr())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_STR: &[u8] = b"Hello,\xFFworld!";
    const EXPECTED_BSTR: &[u8] = b"\x00\x00\x01\x00\x02\x00\x03\x00\x06\x00\x00\x00Hello,\x04\x00\x05\x00\x06\x00\x07\x00\x06\x00\x00\x00world!\x00\x00\x00\x00";
    const EXPECTED_BSTRING: &[u8] = b"\x00\x00\x01\x00\x02\x00\x03\x00\x04\x00\x05\x00\x06\x00\x00\x00Hello,\x06\x00\x07\x00\x08\x00\t\x00\x06\x00\x00\x00world!\x00\x00\x00\x00\x00\x00";

    #[test]
    fn test_bstr_format() {
        let bstr = TEST_STR.as_bstr();
        defmt::println!("{}", bstr);

        let output = defmt::export::fetch_bytes();
        assert_eq!(output, EXPECTED_BSTR);
    }

    #[test]
    fn test_bstring_format() {
        let bstr = BString::<32>::from(TEST_STR);
        defmt::println!("{}", bstr);

        let output = defmt::export::fetch_bytes();
        assert_eq!(output, EXPECTED_BSTRING);
    }
}

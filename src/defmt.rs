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
                write!(fmt, "{}", unsafe { str::from_utf8_unchecked(valid) });
                write!(fmt, "{}", "\u{FFFD}");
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

    const TEST_STR: &[u8] = b"Hello, world! \x99";
    const EXPECTED_BSTR: &[u8] = &[
        0, 0, 1, 0, 2, 0, 3, 0, 14, 0, 0, 0, 72, 101, 108, 108, 111, 44, 32,
        119, 111, 114, 108, 100, 33, 32, 4, 0, 5, 0, 3, 0, 0, 0, 239, 191,
        189, 6, 0, 7, 0, 8, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    const EXPECTED_BSTRING: &[u8] = &[
        0, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 14, 0, 0, 0, 72, 101, 108, 108,
        111, 44, 32, 119, 111, 114, 108, 100, 33, 32, 6, 0, 7, 0, 3, 0, 0, 0,
        239, 191, 189, 8, 0, 9, 0, 10, 0, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];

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

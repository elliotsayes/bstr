#[cfg(feature = "alloc")]
pub use crate::bstring_alloc::BString;
#[cfg(feature = "heapless")]
pub use crate::bstring_heapless::BString;

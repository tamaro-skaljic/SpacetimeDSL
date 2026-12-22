//! How a message of SpacetimeDSL writes a value that it names: a `FileRef` through its `Debug`,
//! which hides its read secret, and every other value through its `Display`, which writes a
//! `String`, an `Identity`, a `Timestamp`, a `TimeDuration` or a `Uuid` more readably than its
//! `Debug`.
//!
//! The compiler picks between the two by the value's type, through the receivers of
//! [`WrittenThroughDebug`] and [`WrittenThroughDisplay`], so that a `FileRef` spelled through an
//! alias or a renamed import hides its secret too. Generated code writes each value through
//! [`written_message_value!`](crate::written_message_value), which calls `written()` with both
//! traits in scope.

use {spacetimedb::FileRef, std::fmt::Display};

/// A value that a message names.
pub struct MessageValue<'value, T: ?Sized>(pub &'value T);

/// A `FileRef`, or a reference to one, however deep.
pub trait NamesAFileRef {
    fn file_ref(&self) -> &FileRef;
}

impl NamesAFileRef for FileRef {
    fn file_ref(&self) -> &FileRef {
        self
    }
}

impl<T: NamesAFileRef + ?Sized> NamesAFileRef for &T {
    fn file_ref(&self) -> &FileRef {
        (**self).file_ref()
    }
}

/// Writes a `FileRef`, or a reference to one, through its `Debug`, which hides its read secret.
pub trait WrittenThroughDebug {
    fn written(&self) -> String;
}

impl<T: NamesAFileRef> WrittenThroughDebug for MessageValue<'_, T> {
    fn written(&self) -> String {
        format!("{:?}", self.0.file_ref())
    }
}

/// Writes every other value through its `Display`.
pub trait WrittenThroughDisplay {
    fn written(&self) -> String;
}

impl<T: Display + ?Sized> WrittenThroughDisplay for &MessageValue<'_, T> {
    fn written(&self) -> String {
        self.0.to_string()
    }
}

/// `$value`, written as a message names it, which generated code calls.
#[doc(hidden)]
#[macro_export]
macro_rules! written_message_value {
    ($value:expr) => {{
        use $crate::error::message_value::{WrittenThroughDebug as _, WrittenThroughDisplay as _};

        (&$crate::error::message_value::MessageValue(&($value))).written()
    }};
}

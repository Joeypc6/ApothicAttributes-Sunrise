//! The mod's attachments and the small NBT helpers their codecs need. Mirrors the
//! ApothicSpawners attachment pattern: each attachment is declared once in `register`
//! (`Registrar::register_attachment_type`) and used through the key Sunrise issues.

use mod_api::*;
use std::sync::OnceLock;

/// One attachment: how to declare it, and its key once registered.
pub(crate) struct Att<T: 'static> {
    make: fn() -> AttachmentDescriptor<T>,
    key: OnceLock<AttachmentKey<T>>,
}

impl<T: Clone + Send + Sync + 'static> Att<T> {
    pub(crate) const fn new(make: fn() -> AttachmentDescriptor<T>) -> Self {
        Self {
            make,
            key: OnceLock::new(),
        }
    }

    /// Declares it (from `register`). A refusal is logged and leaves the attachment unused.
    pub(crate) fn register(&self, r: &mut dyn Registrar) {
        match r.register_attachment_type((self.make)()) {
            Ok(key) => {
                let _ = self.key.set(key);
            }
            Err(e) => eprintln!("[apothic_attributes] attachment refused: {e}"),
        }
    }

    /// The holder's value, if it has one (no default is inserted).
    pub(crate) fn get_existing(&self, host: &mut dyn Host, holder: Holder) -> Option<T> {
        self.key
            .get()?
            .get_existing(host, holder, |v| v.cloned())
            .ok()
            .flatten()
    }

    pub(crate) fn set(&self, host: &mut dyn Host, holder: Holder, value: T) -> bool {
        self.key
            .get()
            .is_some_and(|k| k.set(host, holder, value).is_ok())
    }
}

/// A Java `String` NBT key.
pub(crate) fn java(s: &str) -> JavaString {
    JavaString::from(s)
}

/// A tag's numeric value, as `getByte`/`getShort`/`getInt`/`getLong`/`getFloat`/`getDouble` read it.
pub(crate) fn number(t: Option<&Tag>) -> Option<f64> {
    Some(match t? {
        Tag::Byte(v) => f64::from(*v),
        Tag::Short(v) => f64::from(*v),
        Tag::Int(v) => f64::from(*v),
        Tag::Long(v) => *v as f64,
        Tag::Float(v) => f64::from(f32::from_bits(*v)),
        Tag::Double(v) => f64::from_bits(*v),
        _ => return None,
    })
}

/// A boolean flag attachment: `getPersistentData().putBoolean(id, value)`.
pub(crate) fn flag_attachment(id: &'static str) -> AttachmentDescriptor<bool> {
    AttachmentDescriptor::new(id, || false).serialize(AttachmentCodec {
        encode: |v, _| Ok(Some([(java("value"), Tag::Byte(i8::from(*v)))].into())),
        decode: |c, _| Ok(number(c.get(&java("value"))).is_some_and(|v| v != 0.0)),
    })
}
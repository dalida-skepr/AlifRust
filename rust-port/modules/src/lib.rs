//! الوحدات المنقولة إلى رست.
//!
//! كل وحدة هنا تعرّض دوالها بترابط C؛ جدول الدوال وتعريف الوحدة
//! يبقيان في math_def.cpp لأن مواضعهما الثابتة تُخزَّن في كائنات ألف.

pub mod codecs;
pub mod io;
pub mod math;
pub mod random;
pub mod time;
pub mod posix;
pub mod rt;
pub mod signal;

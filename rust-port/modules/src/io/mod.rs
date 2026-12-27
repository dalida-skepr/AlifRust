//! وحدة التبادل (_io): نقل source/Modules/_io إلى رست.
//!
//! التنظيم: كل ملف ++C له ملف رست يقابله، والمنطق كله في رست.
//! تعريف الأنواع (AlifTypeSpec وجداول الدوال) يبقى في io_*_def.cpp لأن مواضعه
//! الثابتة تُخزَّن في كائنات ألف، وتستدعي دوال رست عبر ترابط C.

pub mod base;
pub mod file;
pub mod module;
pub mod bridges;
pub mod buffered;
pub mod text;

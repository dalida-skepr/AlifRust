//! أرشيف المنفذ الواحد: يعيد تصدير الحزم فقط، ولا شيفرة فيه.
//!
//! الغرض رابط واحد لا مكتبة: `staticlib` يحمل نسخة std واحدة، فتُحلّ رموز
//! مثل rust_eh_personality مرة واحدة بدل مرة لكل أرشيف حزمة.
pub use alif_cli as cli;
pub use alif_compiler as compiler;
pub use alif_eval as eval;
pub use alif_lexer_abi as lexer_abi;
pub use alif_modules as modules;
pub use alif_objects as objects;
pub use alif_parser as parser;
pub use alif_runtime as runtime;
pub use alif_types as types;
pub use alif_ustr as ustr;

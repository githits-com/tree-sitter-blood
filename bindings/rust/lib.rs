//! Rust bindings for Anomaly's Blood Tree-sitter grammar.

use tree_sitter_language::LanguageFn;

unsafe extern "C" {
    fn tree_sitter_blood() -> *const ();
}

/// The Blood grammar, ready for conversion into a Tree-sitter language.
pub const LANGUAGE: LanguageFn =
    // SAFETY: The bundled generated parser exports this Tree-sitter entry point.
    unsafe { LanguageFn::from_raw(tree_sitter_blood) };

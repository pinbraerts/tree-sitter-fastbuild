use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_fastbuild() -> *const ();
}

/// The tree-sitter [`LanguageFn`][] for this grammar.
///
/// Convert it into a `tree_sitter::Language` when setting up a parser:
///
/// ```no_run
/// let mut parser = tree_sitter::Parser::new();
/// parser
///     .set_language(&tree_sitter_fastbuild::LANGUAGE.into())
///     .expect("Error loading fastbuild grammar");
/// ```
///
/// [`LanguageFn`]: https://docs.rs/tree-sitter-language/*/tree_sitter_language/struct.LanguageFn.html
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_fastbuild) };
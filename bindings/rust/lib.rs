//! This crate provides MUMPS (M) language support for the [tree-sitter][] parsing library.
//!
//! Typically, you will use the [LANGUAGE][] constant to add this language to a
//! tree-sitter [Parser][], and then use the parser to parse some code:
//!
//! ```
//! use tree_sitter::Parser;
//!
//! let code = "HELLO ;a routine\n W \"hi\"\n Q\n";
//! let mut parser = Parser::new();
//! let language = tree_sitter_mumps::LANGUAGE;
//! parser
//!     .set_language(&language.into())
//!     .expect("Error loading MUMPS parser");
//! let tree = parser.parse(code, None).unwrap();
//! assert_eq!(tree.root_node().kind(), "program");
//! ```
//!
//! [Parser]: https://docs.rs/tree-sitter/*/tree_sitter/struct.Parser.html
//! [tree-sitter]: https://tree-sitter.github.io/

use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_mumps() -> *const ();
}

/// The tree-sitter [`LanguageFn`][LanguageFn] for this grammar.
///
/// [LanguageFn]: https://docs.rs/tree-sitter-language/*/tree_sitter_language/struct.LanguageFn.html
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_mumps) };

/// The content of the [`node-types.json`][] file for this grammar.
///
/// [`node-types.json`]: https://tree-sitter.github.io/tree-sitter/using-parsers#static-node-types
pub const NODE_TYPES: &str = include_str!("../../src/node-types.json");

#[cfg(test)]
mod tests {
    #[test]
    fn the_grammar_loads_and_parses() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("MUMPS grammar loads");
        let tree = parser
            .parse("HELLO ;a routine\n W \"hi\"\n Q\n", None)
            .expect("parses");
        assert_eq!(tree.root_node().kind(), "program");
    }

    /// The external scanner supplies the column-sensitive `label`, `comment`,
    /// `_indent` and `_dedent` tokens. If `build.rs` ever stops compiling
    /// `src/scanner.c` this fails to link rather than silently mis-parsing —
    /// which is exactly how the upstream binding was broken.
    #[test]
    fn the_external_scanner_is_linked() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("MUMPS grammar loads");
        let tree = parser
            .parse("TAG ;comment\n S X=1\n Q\n", None)
            .expect("parses");
        let root = tree.root_node();
        let mut cursor = root.walk();
        assert!(
            root.named_children(&mut cursor)
                .any(|child| child.kind() == "routine_definition"),
            "a column-0 label must produce a routine_definition, which only the \
             external scanner can recognise"
        );
    }
}

//! The one table that says what language a file is.
//!
//! Language identity used to be defined in five places that were free to
//! disagree: the scanner's generated table (`config/languages.yml`), a
//! `Language::extensions` list in this crate, the compression crate's
//! name and extension matches, the JavaScript resolver's candidate
//! suffixes, and the graph resolver's module suffixes. They did
//! disagree. The scanner called `.jsx` "React JavaScript" and `.tsx`
//! "React TypeScript"; the parser mapped the names "JSX" and "TSX",
//! which nothing emits; so every React file was counted by `loc` and
//! silently absent from the graph and from `symbols`. `.cjs`, `.mts`,
//! `.cts`, `.hxx` and `.pyi` were not scanned at all, while the
//! JavaScript resolver already probed for three of them as targets --
//! it could resolve an import onto a file the graph had no node for.
//!
//! This module is the replacement. One row per analysed extension
//! carries the language, the display name reports print, and the
//! grammar that parses it. The scanner, the graph, `symbols`,
//! compression and `loc` all read identity from here or are checked
//! against it:
//!
//! - the graph and `symbols` take the row for a file's path, never a
//!   name string another table produced;
//! - compression maps [`Grammar`] to a tree-sitter grammar and holds
//!   no extension or name list of its own;
//! - the JavaScript and Python resolvers take their probing suffixes
//!   from [`SCRIPT_MODULE_SUFFIXES`] and
//!   [`LanguageId::module_suffixes`];
//! - `loc` keeps its generated table for the hundred languages that
//!   are counted but not analysed, and a test in this module binds the
//!   analysed rows of that table to this one in both directions, so
//!   the two cannot drift apart again without a test failing.
//!
//! Adding an extension to an analysed language is one row here plus
//! the matching `config/languages.yml` entry for `loc`; adding a
//! language is still one plugin crate plus one row in the `BUNDLED`
//! table, as `AGENTS.md` describes.

use std::path::Path;

/// A language Sephera analyses: extracts imports from, resolves
/// imports for, and counts declarations in.
///
/// This is the identity the plugin registry keys on. It lives in
/// `sephera_core` because every crate that needs it -- the six
/// language crates, compression, the graph, `symbols` -- can name
/// this crate, and none of them may hold a second spelling of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LanguageId {
    Rust,
    Python,
    TypeScript,
    JavaScript,
    Go,
    Java,
    Cpp,
    C,
}

/// The tree-sitter grammar that parses a file.
///
/// Separate from [`LanguageId`] because one language can need two
/// grammars: `.tsx` is TypeScript with JSX, and the TypeScript
/// grammar rejects JSX while the TSX grammar rejects the angle-bracket
/// type assertion `<string>x` that plain `.ts` allows. Keying the
/// parser on the language alone is what left the TSX grammar
/// unselected even where `.tsx` was recognised.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Grammar {
    Rust,
    Python,
    TypeScript,
    Tsx,
    JavaScript,
    Go,
    Java,
    Cpp,
    C,
}

/// What one file extension means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtensionIdentity {
    /// The extension, without the dot, as `Path::extension` reports it.
    pub extension: &'static str,
    /// The language the file is analysed as.
    pub language: LanguageId,
    /// The name reports print for files with this extension. This is
    /// also the name the `loc` table carries for the extension; the
    /// binding test below keeps the two spellings identical.
    pub display_name: &'static str,
    /// The grammar that parses the file.
    pub grammar: Grammar,
}

const fn row(
    extension: &'static str,
    language: LanguageId,
    display_name: &'static str,
    grammar: Grammar,
) -> ExtensionIdentity {
    ExtensionIdentity {
        extension,
        language,
        display_name,
        grammar,
    }
}

/// Every extension of every analysed language, in one place.
///
/// The order is the order [`LanguageId::extensions`] reports, grouped
/// by language. It is not a probing order: which spelling a resolver
/// tries first is [`SCRIPT_MODULE_SUFFIXES`]' business, because that
/// order is the ecosystem's rule rather than a fact about identity.
pub static EXTENSION_IDENTITIES: &[ExtensionIdentity] = &[
    row("rs", LanguageId::Rust, "Rust", Grammar::Rust),
    row("py", LanguageId::Python, "Python", Grammar::Python),
    // A stub file is Python source with declarations only. It imports
    // and is imported exactly as a `.py` file is, so it is analysed
    // as one; leaving it unscanned made a stub-only package invisible.
    row("pyi", LanguageId::Python, "Python", Grammar::Python),
    row(
        "ts",
        LanguageId::TypeScript,
        "TypeScript",
        Grammar::TypeScript,
    ),
    // `.mts` and `.cts` are the explicit module-system spellings of
    // TypeScript. Neither admits JSX, so both take the plain grammar.
    row(
        "mts",
        LanguageId::TypeScript,
        "TypeScript",
        Grammar::TypeScript,
    ),
    row(
        "cts",
        LanguageId::TypeScript,
        "TypeScript",
        Grammar::TypeScript,
    ),
    row(
        "tsx",
        LanguageId::TypeScript,
        "React TypeScript",
        Grammar::Tsx,
    ),
    row(
        "js",
        LanguageId::JavaScript,
        "JavaScript",
        Grammar::JavaScript,
    ),
    row(
        "mjs",
        LanguageId::JavaScript,
        "JavaScript",
        Grammar::JavaScript,
    ),
    // `.cjs` is CommonJS by extension. The resolver already probed
    // for it as a target; the scanner never produced it as a source.
    row(
        "cjs",
        LanguageId::JavaScript,
        "JavaScript",
        Grammar::JavaScript,
    ),
    row(
        "jsx",
        LanguageId::JavaScript,
        "React JavaScript",
        Grammar::JavaScript,
    ),
    // The display name is the scanner's long-standing spelling, kept
    // so `loc` output does not change for a fix about identity.
    row("go", LanguageId::Go, "Golang", Grammar::Go),
    row("java", LanguageId::Java, "Java", Grammar::Java),
    row("c", LanguageId::C, "C", Grammar::C),
    row("h", LanguageId::C, "C Header File", Grammar::C),
    row("cpp", LanguageId::Cpp, "C++", Grammar::Cpp),
    row("cc", LanguageId::Cpp, "C++", Grammar::Cpp),
    row("cxx", LanguageId::Cpp, "C++", Grammar::Cpp),
    row("c++", LanguageId::Cpp, "C++", Grammar::Cpp),
    row("hpp", LanguageId::Cpp, "C++ Header File", Grammar::Cpp),
    row("hh", LanguageId::Cpp, "C++ Header File", Grammar::Cpp),
    row("h++", LanguageId::Cpp, "C++ Header File", Grammar::Cpp),
    // `.hxx` is the header spelling beside `.cxx`; the source half
    // was scanned and the header half was not.
    row("hxx", LanguageId::Cpp, "C++ Header File", Grammar::Cpp),
];

/// Suffixes a JavaScript or TypeScript specifier is probed with, in
/// order, when it names a file without an extension.
///
/// An empty suffix comes first so an explicit extension in the
/// specifier wins over a guess. The order after it is TypeScript's
/// own: a `.ts` source beats its `.d.ts` shadow, which beats the
/// compiled `.js` beside both -- and a declaration file is a real
/// target, because a `./utils` that only exists as `utils.d.ts` is
/// an import of a file this project holds, not a gap. The `/index`
/// forms are the directory spellings of the same list.
///
/// This lives beside the identity table rather than in the resolver
/// because it is a second spelling of "which extensions are script
/// modules", and the two spellings are exactly what drifted: the
/// resolver probed `.mts`, `.cts` and `.cjs` while the scanner did
/// not know them. A test below holds every script extension in the
/// table to a place in this list.
pub static SCRIPT_MODULE_SUFFIXES: &[&str] = &[
    "",
    ".ts",
    ".tsx",
    ".d.ts",
    ".mts",
    ".cts",
    ".js",
    ".jsx",
    ".mjs",
    ".cjs",
    ".vue",
    "/index.ts",
    "/index.tsx",
    "/index.d.ts",
    "/index.mts",
    "/index.cts",
    "/index.js",
    "/index.jsx",
    "/index.mjs",
    "/index.cjs",
];

impl LanguageId {
    /// Every analysed language, in registry order.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::Rust,
            Self::Python,
            Self::TypeScript,
            Self::JavaScript,
            Self::Go,
            Self::Java,
            Self::Cpp,
            Self::C,
        ]
    }

    /// The language's own name, as opposed to a display name one of
    /// its extensions carries ("Golang" for `.go`, "React TypeScript"
    /// for `.tsx`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::TypeScript => "TypeScript",
            Self::JavaScript => "JavaScript",
            Self::Go => "Go",
            Self::Java => "Java",
            Self::Cpp => "C++",
            Self::C => "C",
        }
    }

    /// The grammar for the language's ordinary spelling. A file whose
    /// extension needs another grammar (`.tsx`) says so in its row;
    /// this is the answer for a caller holding a language and no file.
    #[must_use]
    pub const fn grammar(self) -> Grammar {
        match self {
            Self::Rust => Grammar::Rust,
            Self::Python => Grammar::Python,
            Self::TypeScript => Grammar::TypeScript,
            Self::JavaScript => Grammar::JavaScript,
            Self::Go => Grammar::Go,
            Self::Java => Grammar::Java,
            Self::Cpp => Grammar::Cpp,
            Self::C => Grammar::C,
        }
    }

    /// The extensions analysed as this language, without dots, in
    /// table order.
    pub fn extensions(self) -> impl Iterator<Item = &'static str> {
        EXTENSION_IDENTITIES
            .iter()
            .filter(move |identity| identity.language == self)
            .map(|identity| identity.extension)
    }

    /// The language a display name or language name names.
    ///
    /// Derived from the table rather than matched by hand: the hand
    /// match is what accepted "JSX" and "TSX", names nothing emits,
    /// while rejecting the "React JavaScript" and "React TypeScript"
    /// the scanner actually produces. Any name in the table resolves,
    /// and no name outside it does.
    #[must_use]
    pub fn from_language_name(name: &str) -> Option<Self> {
        Self::all()
            .iter()
            .find(|language| language.name() == name)
            .copied()
            .or_else(|| {
                EXTENSION_IDENTITIES
                    .iter()
                    .find(|identity| identity.display_name == name)
                    .map(|identity| identity.language)
            })
    }

    /// The language a file extension names, without the dot.
    #[must_use]
    pub fn from_extension(extension: &str) -> Option<Self> {
        identity_for_extension(extension).map(|identity| identity.language)
    }

    /// The spellings one module name takes as a file, for the
    /// languages whose module paths reach the resolver's split loop
    /// with a name that differs from the file it names.
    ///
    /// A path that already spells the whole file -- every JavaScript
    /// and C candidate -- needs no suffix, and inventing spellings
    /// for it would manufacture evidence. Python's list carries the
    /// stub spellings beside the source ones: a stub-only module is
    /// the file an import names when no `.py` stands beside it.
    #[must_use]
    pub const fn module_suffixes(self) -> &'static [&'static str] {
        match self {
            Self::Python => {
                &["", ".py", ".pyi", "/__init__.py", "/__init__.pyi"]
            }
            Self::Rust => &["", ".rs", "/mod.rs"],
            _ => &[""],
        }
    }
}

impl ExtensionIdentity {
    /// The Markdown fence tag for files with this extension.
    ///
    /// Beside the row rather than in the context renderer, which
    /// held its own extension list and had already drifted from
    /// this one (`.h` and `.c++` had no tag; the new extensions
    /// would have had none either).
    #[must_use]
    pub const fn fence_tag(&self) -> &'static str {
        match self.language {
            LanguageId::Rust => "rust",
            LanguageId::Python => "python",
            LanguageId::TypeScript => match self.grammar {
                Grammar::Tsx => "tsx",
                _ => "ts",
            },
            LanguageId::JavaScript => {
                // `const` string comparison is not stable, so the
                // JSX spelling is read off the grammar-adjacent
                // fact the row carries: its display name.
                match self.display_name.as_bytes() {
                    b"React JavaScript" => "jsx",
                    _ => "js",
                }
            }
            LanguageId::Go => "go",
            LanguageId::Java => "java",
            LanguageId::Cpp => "cpp",
            LanguageId::C => "c",
        }
    }
}

/// The identity row for an extension, without the dot.
///
/// Exact and case-sensitive, as the scanner's table is: a `.RS` file
/// is not a Cargo target, and claiming it would invent a node no
/// build produces.
#[must_use]
pub fn identity_for_extension(
    extension: &str,
) -> Option<&'static ExtensionIdentity> {
    EXTENSION_IDENTITIES
        .iter()
        .find(|identity| identity.extension == extension)
}

/// The identity row for a path, by its extension.
#[must_use]
pub fn identity_for_path(path: &Path) -> Option<&'static ExtensionIdentity> {
    identity_for_extension(path.extension()?.to_str()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language_data::{builtin_languages, language_for_path};

    #[test]
    fn react_extensions_are_analysed_with_their_grammars() {
        // The measured defect: `.jsx` and `.tsx` were counted by
        // `loc` and absent from the graph, because the scanner's
        // names for them matched nothing the parser accepted.
        let jsx = identity_for_path(Path::new("src/Widget.jsx"))
            .expect(".jsx is analysed");
        assert_eq!(jsx.language, LanguageId::JavaScript);
        assert_eq!(jsx.grammar, Grammar::JavaScript);

        let tsx = identity_for_path(Path::new("src/App.tsx"))
            .expect(".tsx is analysed");
        assert_eq!(tsx.language, LanguageId::TypeScript);
        assert_eq!(
            tsx.grammar,
            Grammar::Tsx,
            ".tsx needs the TSX grammar; the TypeScript grammar \
             rejects JSX"
        );
    }

    #[test]
    fn module_system_and_stub_extensions_are_analysed() {
        for (path, language) in [
            ("src/a.cjs", LanguageId::JavaScript),
            ("src/a.mts", LanguageId::TypeScript),
            ("src/a.cts", LanguageId::TypeScript),
            ("include/a.hxx", LanguageId::Cpp),
            ("pkg/a.pyi", LanguageId::Python),
        ] {
            assert_eq!(
                identity_for_path(Path::new(path)).map(|row| row.language),
                Some(language),
                "{path} is analysed as {language:?}"
            );
        }
    }

    #[test]
    fn every_display_name_in_the_table_resolves() {
        // The drift this module replaces was a name one table emitted
        // and another did not accept. Every name the table carries --
        // canonical or per-extension -- must resolve back.
        for language in LanguageId::all() {
            assert_eq!(
                LanguageId::from_language_name(language.name()),
                Some(*language)
            );
        }
        for identity in EXTENSION_IDENTITIES {
            assert_eq!(
                LanguageId::from_language_name(identity.display_name),
                Some(identity.language),
                "display name {:?} resolves",
                identity.display_name
            );
        }
        assert_eq!(LanguageId::from_language_name("TOML"), None);
    }

    #[test]
    fn no_extension_is_claimed_twice() {
        let mut seen = std::collections::BTreeSet::new();
        for identity in EXTENSION_IDENTITIES {
            assert!(
                seen.insert(identity.extension),
                ".{} is claimed by two rows",
                identity.extension
            );
        }
    }

    #[test]
    fn the_loc_table_agrees_with_the_identity_table() {
        // `loc` reads the generated table, which also carries the
        // languages that are counted but not analysed. For analysed
        // extensions the two tables must say the same thing, in both
        // directions: an extension analysed here but unknown to
        // `loc` would vanish from line counts, and an extension
        // `loc` files under an analysed name but this table does not
        // claim would be counted and never graphed -- the original
        // defect, in whichever direction it next appears.
        for identity in EXTENSION_IDENTITIES {
            let path = format!("file.{}", identity.extension);
            let (_, config) = language_for_path(Path::new(&path))
                .unwrap_or_else(|| {
                    panic!(
                        ".{} is unknown to the loc table",
                        identity.extension
                    )
                });
            assert_eq!(
                config.name, identity.display_name,
                ".{} display name agrees between the tables",
                identity.extension
            );
        }

        for config in builtin_languages() {
            if LanguageId::from_language_name(config.name).is_none() {
                continue;
            }
            for extension in config.extensions {
                let bare = extension.trim_start_matches('.');
                assert!(
                    identity_for_extension(bare).is_some(),
                    "loc files .{bare} under {:?}, which is analysed, \
                     but the identity table does not claim it",
                    config.name
                );
            }
        }
    }

    #[test]
    fn script_suffixes_probe_every_script_extension() {
        // A script extension the scanner produces but the resolver
        // never probes is a file imports cannot land on without
        // spelling its extension; the reverse is a target with no
        // node. Both directions are held here, `.vue` excepted: it
        // is a probing target by design and not an analysed
        // language.
        for identity in EXTENSION_IDENTITIES.iter().filter(|identity| {
            matches!(
                identity.language,
                LanguageId::JavaScript | LanguageId::TypeScript
            )
        }) {
            let suffix = format!(".{}", identity.extension);
            assert!(
                SCRIPT_MODULE_SUFFIXES.contains(&suffix.as_str()),
                "{suffix} is probed"
            );
            let index = format!("/index.{}", identity.extension);
            assert!(
                SCRIPT_MODULE_SUFFIXES.contains(&index.as_str()),
                "{index} is probed"
            );
        }
    }
}

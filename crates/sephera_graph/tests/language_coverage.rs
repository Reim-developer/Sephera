//! Every analysed extension is a node that emits and receives edges.
//!
//! The defect these cases pin: language identity was defined in
//! several tables that drifted. The scanner called `.jsx` "React
//! JavaScript" and `.tsx` "React TypeScript"; the parser accepted
//! the names "JSX" and "TSX", which nothing emits; so React files
//! were counted by `loc` and silently absent from the graph -- a
//! React project's blast radius was near-empty and said nothing
//! about it. `.cjs`, `.mts`, `.cts`, `.hxx` and `.pyi` were not
//! scanned at all, while the JavaScript resolver already probed for
//! three of them as targets.
//!
//! Each case is end-to-end through the real scanner, extractor and
//! resolver, because the bug lived between them: any one stage
//! tested alone looked correct.

use std::collections::BTreeSet;
use std::path::Path;

use sephera_graph::resolver::build_graph;
use sephera_graph::types::GraphReport;
use tempfile::TempDir;

/// A small project: write each file and return its root.
fn project(files: &[(&str, &str)]) -> TempDir {
    let temp_dir = tempfile::tempdir().expect("a temporary directory");
    for (relative, contents) in files {
        let path = temp_dir.path().join(relative);
        std::fs::create_dir_all(path.parent().expect("a file has a parent"))
            .expect("creating the directory");
        std::fs::write(path, contents).expect("writing the file");
    }
    temp_dir
}

fn graph(root: &Path) -> GraphReport {
    // The extraction cache is keyed by content and language and
    // lives outside the tree; these fixtures are small and their
    // assertions are about extraction, so they must not read an
    // entry another run wrote.
    // SAFETY: tests in this binary run in parallel, and every one
    // of them wants the same value.
    unsafe { std::env::set_var("SEPHERA_NO_CACHE", "1") };
    build_graph(root, &sephera_scan::IgnoreMatcher::empty(), &[], None, None)
        .expect("the graph should build")
}

fn nodes(report: &GraphReport) -> BTreeSet<&str> {
    report
        .nodes
        .iter()
        .map(|node| node.file_path.as_str())
        .collect()
}

/// The resolved `(from, to)` pairs, sorted for comparison.
fn edges(report: &GraphReport) -> BTreeSet<(&str, &str)> {
    report
        .edges
        .iter()
        .filter_map(|edge| {
            edge.to.as_deref().map(|to| (edge.from.as_str(), to))
        })
        .collect()
}

#[test]
fn react_files_are_nodes_that_import() {
    // The measured fixture: `util.ts` imported by a `.tsx`, a
    // `.jsx` and a plain `.ts`. The graph held two of the four
    // files and one of the three edges, and `impact src/util.ts`
    // answered 1 where the truth is 3. The JSX in both React files
    // is load-bearing: parsed with the plain TypeScript grammar the
    // `.tsx` file is error nodes, so this also pins the grammar.
    let temp_dir = project(&[
        ("src/util.ts", "export const util = 1;\n"),
        (
            "src/App.tsx",
            "import { util } from './util';\n\
             export const App = () => <div>{util}</div>;\n",
        ),
        (
            "src/Widget.jsx",
            "import { util } from './util';\n\
             export const Widget = () => <span>{util}</span>;\n",
        ),
        (
            "src/plain.ts",
            "import { util } from './util';\nexport const p = util;\n",
        ),
    ]);

    let report = graph(temp_dir.path());

    assert_eq!(
        nodes(&report),
        BTreeSet::from([
            "src/App.tsx",
            "src/Widget.jsx",
            "src/plain.ts",
            "src/util.ts",
        ])
    );
    assert_eq!(
        edges(&report),
        BTreeSet::from([
            ("src/App.tsx", "src/util.ts"),
            ("src/Widget.jsx", "src/util.ts"),
            ("src/plain.ts", "src/util.ts"),
        ])
    );
    assert_eq!(report.metrics.total_files, 4);
}

#[test]
fn module_system_spellings_are_nodes_that_import() {
    // `.cjs` is CommonJS by extension and `.mts`/`.cts` are the
    // explicit TypeScript module spellings. The resolver probed
    // for all three as targets while the scanner never produced
    // them as sources, so an import could land on a file with no
    // node and no outgoing edges of its own.
    let temp_dir = project(&[
        ("src/util.ts", "export const util = 1;\n"),
        (
            "src/legacy.cjs",
            "const { util } = require('./util');\nmodule.exports = util;\n",
        ),
        (
            "src/esm.mts",
            "import { util } from './util';\nexport const a = util;\n",
        ),
        (
            "src/cjs.cts",
            "import { util } from './util';\nexport const b = util;\n",
        ),
        (
            "src/main.ts",
            "import './esm.mjs';\nimport './legacy.cjs';\n",
        ),
        ("src/esm.mjs", "export const m = 1;\n"),
    ]);

    let report = graph(temp_dir.path());

    for file in [
        "src/legacy.cjs",
        "src/esm.mts",
        "src/cjs.cts",
        "src/esm.mjs",
    ] {
        assert!(nodes(&report).contains(file), "{file} is a node");
    }
    for from in ["src/legacy.cjs", "src/esm.mts", "src/cjs.cts"] {
        assert!(
            edges(&report).contains(&(from, "src/util.ts")),
            "{from} imports src/util.ts, edges: {:?}",
            edges(&report)
        );
    }
}

#[test]
fn an_hxx_header_is_a_node_that_includes_and_is_included() {
    // `.cxx` was scanned and its header spelling `.hxx` was not,
    // so a project using the pair lost every header from the graph.
    let temp_dir = project(&[
        ("include/base.hpp", "#pragma once\nstruct Base {};\n"),
        (
            "include/widget.hxx",
            "#pragma once\n#include \"base.hpp\"\nstruct Widget {};\n",
        ),
        (
            "src/main.cxx",
            "#include \"widget.hxx\"\nint main() { return 0; }\n",
        ),
    ]);

    let report = graph(temp_dir.path());

    assert!(nodes(&report).contains("include/widget.hxx"));
    assert!(
        edges(&report).contains(&("include/widget.hxx", "include/base.hpp")),
        "the header's own include is an edge, edges: {:?}",
        edges(&report)
    );
    assert!(
        edges(&report).contains(&("src/main.cxx", "include/widget.hxx")),
        "the source's include lands on the header, edges: {:?}",
        edges(&report)
    );
}

#[test]
fn a_stub_file_is_a_node_that_imports_and_is_imported() {
    // A `.pyi` stub imports and is imported as a `.py` file is. A
    // stub-only module -- no `.py` beside the stub -- was invisible
    // in both directions while `.pyi` went unscanned.
    let temp_dir = project(&[
        ("pkg/__init__.py", ""),
        ("pkg/helper.py", "def helper() -> int:\n    return 1\n"),
        (
            "pkg/api.pyi",
            "from pkg.helper import helper\n\ndef api() -> int: ...\n",
        ),
        (
            "pkg/consumer.py",
            "from pkg.api import api\n\nvalue = api()\n",
        ),
    ]);

    let report = graph(temp_dir.path());

    assert!(nodes(&report).contains("pkg/api.pyi"));
    assert!(
        edges(&report).contains(&("pkg/api.pyi", "pkg/helper.py")),
        "the stub's import is an edge, edges: {:?}",
        edges(&report)
    );
    assert!(
        edges(&report).contains(&("pkg/consumer.py", "pkg/api.pyi")),
        "an import of a stub-only module lands on the stub, edges: {:?}",
        edges(&report)
    );
}

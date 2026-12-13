"""Python import shapes.

Python's relative imports are the hard part: the number of leading dots decides
which package is meant, and `from pkg import name` names a submodule rather than
a file. Both shapes have a way to name something that does not exist, and the
question every case here asks is whether that shows up as a gap or is silently
absorbed.
"""

from __future__ import annotations

from typing import Final

from support import Case, Expectation, FileCase

LANGUAGE: Final = "python"

P: Final = "python/pkg"


CASES: Final[tuple[Case, ...]] = (
    # ---- relative imports, one dot -----------------------------------------
    Case(
        id="python/one_dot_is_the_own_package",
        source=f"{P}/helper.py",
        import_path=".",
        why="`from . import sibling` first names the package the file belongs to. "
        "It resolves to that package's `__init__.py`, which has to exist for the "
        "import to mean anything.",
        resolves_to=f"{P}/__init__.py",
    ),
    Case(
        id="python/one_dot_to_a_submodule",
        source=f"{P}/__init__.py",
        import_path=".helper",
        why="The package's own `__init__.py` reaching a sibling submodule. A "
        "package importing its own members is the common case and must not be "
        "reported as external.",
        resolves_to=f"{P}/helper.py",
    ),
    Case(
        id="python/one_dot_to_a_nested_submodule",
        source=f"{P}/__init__.py",
        import_path=".sub.deep",
        why="The same form two levels down. The submodule is named as a path, so "
        "it has to walk rather than look for a `sub.deep` file.",
        resolves_to=f"{P}/sub/deep.py",
    ),
    # ---- relative imports, two dots ---------------------------------------
    Case(
        id="python/two_dots_is_the_grandparent_package",
        source=f"{P}/sub/deep.py",
        import_path="..",
        why="From inside `pkg/sub`, `..` is `pkg`. Getting this wrong points a "
        "climbing import at the wrong package and loses the whole subtree.",
        resolves_to=f"{P}/__init__.py",
    ),
    Case(
        id="python/two_dots_to_a_module",
        source=f"{P}/sub/deep.py",
        import_path="..helper",
        why="`from .. import helper` and `from ..helper import format_name` both "
        "name the same module, so both must land on it. Two statements, two "
        "edges.",
        resolves_to=f"{P}/helper.py",
        count=2,
    ),
    # ---- standard library ---------------------------------------------------
    Case(
        id="python/standard_library_is_not_a_gap",
        source=f"{P}/__init__.py",
        import_path="os",
        why="A bare `import os` names the standard library. It is not a resolver "
        "defect, and reporting it as one would make every project look broken.",
        resolves_to=None,
        resolved=False,
        local_gap=False,
    ),
    Case(
        id="python/standard_library_from_import_is_not_a_gap",
        source=f"{P}/__init__.py",
        import_path="collections",
        why="`from collections import OrderedDict` names a standard library "
        "package in the same position a local one would occupy.",
        resolves_to=None,
        resolved=False,
        local_gap=False,
    ),
    # ---- aliased ------------------------------------------------------------
    Case(
        id="python/an_aliased_relative_import_names_the_module",
        source=f"{P}/helper.py",
        import_path=".sibling",
        why="`from .sibling import Sibling as AliasedSibling` renames the binding "
        "in this file, not the module it comes from, so the dependency is on "
        "the module -- and so is the `from . import sibling` above it, which is "
        "why there are two edges here and not one.",
        resolves_to=f"{P}/sibling.py",
        count=2,
    ),
    Case(
        id="python/a_from_import_names_an_item_the_package_binds",
        source=f"{P}/consumer.py",
        import_path="pkg.Helper",
        why="`from pkg import Helper` names a class `helper.py` defines "
        "and the package's `__init__` binds by importing it. No file is "
        "called Helper, so the item half names no file -- the module "
        "half beside it carries the edge to the `__init__`. What the "
        "item half must not be is a resolver gap: the name is there, "
        "in the file the path resolves to, bound by an import. "
        "Counting it as missing was fifty gaps on pytest, whose "
        "`__init__` files bind most of their names exactly this way.",
        resolves_to=None,
        resolved=False,
        local_gap=False,
    ),
    # ---- escaping the package ----------------------------------------------
    Case(
        id="python/too_many_dots_is_a_gap",
        source=f"{P}/sub/deep.py",
        import_path="...",
        why="`from ... import x` from `pkg/sub/deep.py` names the directory above "
        "the package, which is not a package here. Nothing to resolve, and "
        "reporting it as a gap is the honest answer.",
        resolves_to=None,
        resolved=False,
        local_gap=True,
    ),
    # ---- a name rather than a module ---------------------------------------
    Case(
        id="python/a_relative_name_the_package_declares_is_not_a_gap",
        source=f"{P}/sub/deep.py",
        import_path=".DEEP",
        why="`from . import DEEP` asks the package for the name, and "
        "`pkg/sub/__init__.py` declares it -- `DEEP = \"deep\"` is right "
        "there, so the import succeeds and the statement is not a gap. "
        "This case asserted the opposite, on a reading of the fixture "
        "that put the declaration in the wrong file, for as long as "
        "the gap rule could not ask the package about a name bound "
        "against it: the split that finds the parent left it empty "
        "on a path that is one dot and a name.",
        resolves_to=None,
        resolved=False,
        local_gap=False,
    ),
    Case(
        id="python/a_class_the_module_declares_is_not_a_gap",
        source=f"{P}/__init__.py",
        import_path=".sibling.Sibling",
        why="`from .sibling import Sibling` reaches for `pkg/sibling/Sibling.py`, "
        "which does not exist, and then for the attribute `Sibling`, which does. "
        "Reporting the second half as a path that meant to name a project file "
        "and could not was 162 of them on flask, against 185 edges the resolver "
        "had placed.",
        resolves_to=None,
        resolved=False,
        local_gap=False,
    ),
    Case(
        id="python/a_module_level_assignment_is_not_a_gap",
        source=f"{P}/sibling.py",
        import_path=".helper.NAME",
        why="`NAME = \"helper\"` binds a module-level name just as a class does, "
        "and `from .helper import NAME` imports it. Half the names on flask are "
        "of this shape -- `request = LocalProxy(...)` in `globals.py` -- so a "
        "rule reading only `def` and `class` would have left half of them "
        "counted as missing modules.",
        resolves_to=None,
        resolved=False,
        local_gap=False,
    ),
    Case(
        id="python/a_name_nothing_declares_is_still_a_gap",
        source=f"{P}/__init__.py",
        import_path=".helper.Helper",
        why="The other direction, and the one that matters most: `helper.py` "
        "declares `use`, `NAME` and no `Helper`, so the import really is broken "
        "and has to stay in the count. A fix that removed every unresolved "
        "submodule path would pass the two cases above and fail this one.",
        resolves_to=None,
        resolved=False,
        local_gap=True,
    ),
    Case(
        id="python/a_local_variable_is_not_a_name_the_module_declares",
        source=f"{P}/sub/deep.py",
        import_path="..sibling.local_only",
        why="`sibling.py` assigns `local_only` inside a function. `from "
        "..sibling import local_only` cannot reach it, so collecting assignment "
        "targets at any depth rather than at module level would have hidden a "
        "broken import behind a local variable.",
        resolves_to=None,
        resolved=False,
        local_gap=True,
    ),
    # ---- known resolver defects ---------------------------------------------
    # Written the way the correct answer reads, and failing today. See
    # `KNOWN_DEFECTS` below.
    Case(
        id="python/a_missing_submodule_of_an_absolute_import_is_dropped",
        source=f"{P}/__init__.py",
        import_path="pkg.absent",
        why="`from pkg import absent` reaches for a submodule named `absent`, "
        "which does not exist. The package resolves, so the statement leaves one "
        "edge pointing at the package and the missing submodule is a local gap.",
        resolves_to=None,
        resolved=False,
        local_gap=True,
    ),
    Case(
        id="python/the_two_halves_of_one_climbing_import_disagree_on_gap",
        source=f"{P}/sub/deep.py",
        import_path="...outside_the_package",
        why="This and the bare `...` come from one statement, so they have to "
        "agree. One is counted as a gap and the other as external, and a reader "
        "cannot tell which half to believe.",
        resolves_to=None,
        resolved=False,
        local_gap=True,
    ),
    Case(
        id="python/absolute_module_import",
        source=f"{P}/sub/deep.py",
        import_path="pkg.sub.value",
        why="An absolute import is anchored at the analysis base. `from "
        "pkg.sub.value import VALUE` names a module under the base and "
        "has to walk down to it, the same way the relative forms walk up.",
        resolves_to=f"{P}/sub/value.py",
    ),
    # ---- stub files ---------------------------------------------------------
    Case(
        id="python/a_stub_file_imports_like_a_module",
        source=f"{P}/api.pyi",
        import_path="pkg.sub.value",
        why="A `.pyi` stub is Python source with declarations only, and its "
        "imports are couplings like any other. It went unscanned, so a "
        "stub-only package was invisible in both directions.",
        resolves_to=f"{P}/sub/value.py",
    ),
    Case(
        id="python/an_import_of_a_stub_only_module_lands_on_the_stub",
        source=f"{P}/stub_consumer.py",
        import_path="pkg.api",
        why="`pkg.api` exists only as `api.pyi`. The stub is the file the "
        "import names when no `.py` stands beside it, so the edge lands "
        "there rather than reading as a missing module.",
        resolves_to=f"{P}/api.pyi",
    ),
)


FILE_CASES: Final[tuple[FileCase, ...]] = (
    FileCase(
        id="python/an_empty_package_is_still_a_node",
        path=f"{P}/empty/__init__.py",
        why="A package with an empty `__init__.py` contributes no imports and "
        "must still appear, or the file count disagrees with what the walker "
        "read. An empty Rust file does appear, so the two should agree on what "
        "an empty file is.",
    ),
    FileCase(
        id="python/a_file_of_invalid_syntax_is_still_a_node",
        path=f"{P}/broken.py",
        why="Python's grammar recovers from this. The file has to appear and its "
        "neighbours have to keep resolving.",
    ),
    FileCase(
        id="python/a_file_outside_any_package_still_contributes_imports",
        path="python/orphan.py",
        why="Nothing declares `orphan.py`, so nothing imports it as a module -- "
        "but the statement in it is still a reference to scan. Exactly one edge, "
        "and it is the file having been read at all: the fixture carries a real "
        "import, so a run that skipped the file contributes zero and fails here "
        "rather than passing on a fixture with nothing in it.",
        max_edges=1,
    ),
)


EXPECTATIONS: Final[tuple[Expectation, ...]] = ()


# No known defects. Three used to be listed here and all three are now answered
# above; the directory that had no name to point at, the absolute path rooted
# below the analysis base, and the missing submodule that was being reported as
# an external dependency.
#
# `python.py` used to carry the note that the resolver "does not currently model
# package hierarchy", which was the root of two of the three. It does now: an
# absolute import is tried against the directory CPython would put on
# `sys.path`, found by walking up from the importing file while each directory is
# a package.

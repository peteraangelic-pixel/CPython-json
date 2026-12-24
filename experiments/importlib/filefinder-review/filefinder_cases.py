"""Small differential probe for the FileFinder paths discussed in review."""
import importlib._bootstrap_external as external
from importlib.machinery import FileFinder, SourceFileLoader, SourcelessFileLoader
from pathlib import Path
import py_compile
import sys
import tempfile


def find(path, fullname):
    finder = FileFinder(str(path), (SourceFileLoader, [".py"]),
                        (SourcelessFileLoader, [".pyc"]))
    try:
        spec = finder.find_spec(fullname)
    except ValueError as exc:
        return type(exc).__name__, str(exc)
    if spec is None:
        return None
    if spec.loader is None:
        return "namespace", [Path(p).name for p in spec.submodule_search_locations]
    return type(spec.loader).__name__, Path(spec.origin).name


with tempfile.TemporaryDirectory() as temporary:
    directory = Path(temporary)
    (directory / "source.py").write_text("value = 1\n")
    (directory / "żółć.py").write_text("value = 2\n")
    py_compile.compile(str(directory / "source.py"),
                       cfile=str(directory / "compiled.pyc"), doraise=True)
    (directory / "namespace").mkdir()
    (directory / "regular").mkdir()
    (directory / "regular" / "__init__.py").write_text("")
    for name in ("source", "compiled", "namespace", "regular", "missing",
                 "żółć", "SOURCE", "missing\0name"):
        print(repr(name), find(directory, name))
    print("path-with-nul", find(str(directory) + "\0bad", "source"))
    print("posix-join-with-nul", repr(external._path_join("root", "file\0name")))
    print("verbose", sys.flags.verbose)

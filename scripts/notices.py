"""Inventory the locked Windows dependency graph and collect upstream notices."""
import argparse
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-pc-windows-msvc"
OUTPUT = ROOT / "THIRD_PARTY_NOTICES.md"


def cargo(*args):
    return subprocess.check_output(
        ["cargo", *args, "--locked", "--offline"], cwd=ROOT, encoding="utf-8"
    )


def inventory():
    metadata = json.loads(cargo("metadata", "--format-version", "1", "--filter-platform", TARGET))
    tree = cargo("tree", "--target", TARGET, "--edges", "normal,build",
                 "--prefix", "none", "--format", "{p}")
    selected = set(re.findall(r"^([\w-]+) v([^\s]+)", tree, re.M))
    packages = [p for p in metadata["packages"] if (p["name"], p["version"]) in selected]
    if len(packages) != len(selected):
        raise ValueError("Check the Cargo dependency graph for ambiguous package names")
    return sorted((p for p in packages if p["source"]), key=lambda p: (p["name"], p["version"]))


def license_files(pkg):
    root = Path(pkg["manifest_path"]).parent
    paths = [p for p in root.iterdir()
             if p.is_file() and re.match(r"^(licen[cs]e|copying|notice|copyright)", p.name, re.I)]
    for sub in ("licenses", "LICENSES", "license"):
        folder = root / sub
        if folder.is_dir():
            paths.extend(p for p in folder.rglob("*") if p.is_file())
    if pkg["name"] == "epaint_default_fonts":
        paths.extend((root / "fonts").glob("*.txt"))
    return sorted(set(paths), key=lambda p: p.relative_to(root).as_posix())


def generate():
    packages = inventory()
    texts = {}
    rows = []
    for p in packages:
        name, version, expression = p["name"], p["version"], p["license"]
        if not expression:
            raise ValueError(f"Review the license of {name}")
        files = license_files(p)
        if not any(f.parent == Path(p["manifest_path"]).parent for f in files):
            # Some crate archives omit a workspace-wide license. Use the
            # corresponding standard text supplied by another locked dependency.
            if "Apache-2.0" in expression:
                source = "ab_glyph"
            elif expression == "BSL-1.0":
                source = "error-code"
            else:
                raise ValueError(f"Missing license text for {name}")
            package = next(q for q in packages if q["name"] == source)
            files.append(Path(package["manifest_path"]).parent / "LICENSE")
        refs = []
        for f in files:
            text = f.read_text(encoding="utf-8-sig").strip()
            text = "\n".join(line.rstrip() for line in text.splitlines())
            if text:
                number = texts.setdefault(text, len(texts) + 1)
                refs.append(f"[{number}](#notice-{number})")
        if not refs:
            raise ValueError(f"No notices for {name}")
        rows.append(f"| [{name} {version}](https://crates.io/crates/{name}/{version}) | "
                    f"{expression} | {', '.join(refs)} |")
    lines = [
        "# Third-party notices", "",
        f"Flash Draft uses {len(rows)} Rust packages in its Windows x64 build graph, "
        "including build tools. Each component retains its own terms. The project MIT "
        "license covers the original Flash Draft code.", "",
        "This inventory lists the declared licenses and the texts distributed in the "
        "locked crates. Duplicate texts share a number. For crates without a root license "
        "file, the applicable Apache 2.0 or Boost 1.0 text is included. The bundled egui "
        "fonts have separate notices under epaint_default_fonts. Windows system fonts "
        "are loaded from the user's computer.", "",
        "Generated with `python scripts/notices.py` after a locked Windows build.", "",
        "| Package | Declared license | Notices |", "| --- | --- | --- |", *rows,
    ]
    for text, number in texts.items():
        lines.extend(["", f"## Notice {number}", "", "~~~~text", text, "~~~~"])
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    result = generate()
    if args.check:
        if OUTPUT.read_text(encoding="utf-8") != result:
            raise SystemExit("Dependency notices changed. Run python scripts/notices.py and review the diff.")
    else:
        OUTPUT.write_text(result, encoding="utf-8", newline="\n")

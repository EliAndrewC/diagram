# The crates built (by path dependency, dev-dependencies aside) on each named crate, directly or through another, and their .rs lines
# (tests counted): python3 built_on.py <tree> <crate> ...
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1]) / "rust"
packages = {}
for manifest in root.glob("**/Cargo.toml"):
    text = manifest.read_text()
    if "[package]" not in text or "target" in manifest.relative_to(root).parts:
        continue
    name = re.search(r'^name = "(.*)"', text, re.M)[1]
    table = re.search(r"^\[dependencies\]\n(.*?)(?=^\[|\Z)", text, re.M | re.S)
    packages[name] = (manifest.parent, set(re.findall(r"^(l7r_\w+)", table[1] if table else "", re.M)))
lines = {folder: 0 for folder, _ in packages.values()}
for source in root.glob("**/*.rs"):
    if "target" in source.relative_to(root).parts:
        continue
    owner = next((p for p in source.parents if p in lines), None)
    if owner:
        lines[owner] += source.read_text().count("\n")
for want in sys.argv[2:]:
    above, queue = set(), [want]
    while queue:
        at = queue.pop()
        for name, (_, deps) in packages.items():
            if at in deps and name not in above:
                above.add(name)
                queue.append(name)
    own = lines[packages[want][0]]
    total = own + sum(lines[packages[name][0]] for name in above)
    print(f"{want}: {own} lines, {len(above)} crates built on it, {total} lines with them: {' '.join(sorted(above))}")

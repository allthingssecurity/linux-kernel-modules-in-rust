#!/bin/sh
# rust-analyzer for an out-of-tree module. "make rust-analyzer" writes a
# rust-project.json, but the headers hold no Rust sources, and Ubuntu's
# rust/Makefile names the library sources as the sysroot. We point the
# kernel's crates at a source tree of the same kernel (SRC) and give
# rust-analyzer rustc-1.91's real sysroot.
set -e
SRC=${SRC:-$HOME/src/linux-7.0}
H=/usr/src/linux-headers-$(uname -r)
D=$HOME/ra-probe
rm -rf "$D" && cp -r "$(dirname "$0")/../probe/hello" "$D" && cd "$D"
make -C "$H" M=$PWD RUSTC=rustc-1.91 BINDGEN=bindgen-0.65 rust-analyzer
H="$H" SRC="$SRC" SYSROOT=$(rustc-1.91 --print sysroot) python3 - <<'PY'
import json, os
h, src = os.environ["H"] + "/rust/", os.environ["SRC"] + "/rust/"
p = json.load(open("rust-project.json"))
print("sysroot as generated:", p["sysroot"])
for c in p["crates"]:
    r = c["root_module"]
    print(f'{c["display_name"]:20} {"ok" if os.path.exists(r) else "MISSING"}')
    c["root_module"] = r.replace(h, src)
    inc = c.get("source", {}).get("include_dirs", [])
    c.get("source", {})["include_dirs"] = [d.replace(h, src) for d in inc]
p["sysroot"] = os.environ["SYSROOT"]
json.dump(p, open("rust-project.json", "w"), indent=1)
print("rewritten: crates under", src, "sysroot", p["sysroot"])
PY

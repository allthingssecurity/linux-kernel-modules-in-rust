#!/bin/sh
# Ask rust-analyzer (Ubuntu's rust-1.97-analyzer; there is no 1.91 package)
# what it makes of the probe, and count its complaints per crate.
RA=/usr/lib/rust-1.97/bin/rust-analyzer
cd "$HOME/ra-probe"
$RA --version
# The proc-macro server must match the rustc that built libmacros.so: run
# with SRV=/usr/lib/rust-1.91/libexec/rust-analyzer-proc-macro-srv (from
# the rustc-1.91 package) and the macro errors go away.
SRV=${SRV:-/usr/lib/rust-1.97/libexec/rust-analyzer-proc-macro-srv}
timeout 400 $RA diagnostics --proc-macro-srv $SRV . > diag.txt 2>&1 || true
python3 - <<'PY'
import re, collections
t = open("diag.txt").read().replace("\r", "\n")
n = collections.Counter()
mine = []
for m in re.finditer(r"at crate (\w+), file [^:]+: (\w+) ", t):
    n[(m.group(1), m.group(2))] += 1
for line in t.split("\n"):
    if "crate rust_hello" in line:
        mine.append(line.split("rust_hello.rs: ")[-1][:400])
for (c, sev), k in sorted(n.items(), key=lambda x: -x[1]):
    print(f"{k:6} {sev:12} {c}")
print("== in rust_hello.rs:")
print("\n".join(sorted(set(mine))) or "(none)")
PY

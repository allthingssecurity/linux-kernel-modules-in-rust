#!/bin/sh
# Kbuild has no rustdoc target for external modules. This takes the rustc
# command Kbuild ran for rlog9 (saved in .rlog9.o.cmd by tools.sh), turns
# it into a rustdoc command, and renders the module's documentation.
set -e
W=$HOME/ch17-tools/rlog9
R=/usr/lib/rust-1.91/bin
cd "$W"
# The rustc command: from the compiler to the source file, before objtool.
CMD=$(sed -n 's/^savedcmd_rlog9.o := //p' .rlog9.o.cmd | sed 's/ ; .*//')
CMD=$(echo "$CMD" | sed -e "s|$R/rustc|$R/rustdoc|" \
  -e 's/ --emit=[^ ]*//g' -e 's| --out-dir [^ ]*||' \
  -e 's/ -Zbinary_dep_depinfo=y//' -e 's/ -Zfunction-sections=n//' \
  -e 's/ -Zpatchable-function-entry=[^ ]*//' \
  -e 's/ -Zfunction-return=[^ ]*//' -e 's/ -Ztune-cpu=[^ ]*//' \
  -e 's/ -Zdwarf-version=[^ ]*//' -e 's/ -Zllvm_module_flag=[^ ]*//')
rm -rf doc
echo "$CMD --document-private-items -o doc" | RUSTC_BOOTSTRAP=1 sh -x 2>&1 | grep -v '^+' | tail -15 ||
  true
if [ -f doc/rlog9/index.html ]; then
  echo "rendered: $(find doc/rlog9 -name '*.html' | wc -l) HTML files"
  ls doc/rlog9 | head
  sed -e 's/<[^>]*>/ /g' doc/rlog9/index.html | tr -s ' ' | head -c 400; echo
fi

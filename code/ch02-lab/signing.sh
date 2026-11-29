#!/bin/sh
# Why an unsigned module loads here: no Secure Boot, so no lockdown, and
# the kernel only warns about a missing signature.
mokutil --sb-state 2>&1
echo "lockdown: $(cat /sys/kernel/security/lockdown)"
echo "sig_enforce: $(cat /sys/module/module/parameters/sig_enforce)"
grep -E "^CONFIG_MODULE_SIG|^# CONFIG_MODULE_SIG_FORCE" /boot/config-$(uname -r)
echo "== a module Ubuntu ships"
F=$(modinfo -n cfg80211)
echo "$F"
modinfo -F signer cfg80211
modinfo -F sig_hashalgo cfg80211
echo "last bytes: $(zstdcat "$F" | tail -c 28)"

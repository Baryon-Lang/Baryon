#!/bin/bash
# Throwaway: small values on the stack with and without `-fno-global-isel`, in 0.4.2 as released,
# and what the flag costs.
cd "$(dirname "$0")/.." || exit 1
real=$(command -v clang); "$real" --version
w=$(mktemp -d); mkdir "$w/shim" "$w/kept"
judge() { if diff "$w/out" probe/values.txt > "$w/diff"; then echo "RIGHT"; else echo "WRONG (status $1)"; cat "$w/diff"; fi; }
r=baryon-0.4.2-aarch64-apple-darwin
curl -sL "https://github.com/Baryon-Lang/Baryon/releases/download/v0.4.2/$r.tar.gz" | tar -C "$w" -xz
"$w/$r/baryon" --version
for mode in "" "--release"; do echo "===== released 0.4.2 $mode"; "$w/$r/baryon" run $mode probe/values > "$w/out" 2>&1; judge $?; done
cargo build --package driver --package runtime 2>&1 | tail -1
baryon=$PWD/target/debug/baryon
cat > "$w/shim/clang" <<S
#!/bin/bash
args=(); for a in "\$@"; do case "\$a" in
  -O0) args+=(\$FLAGS);;
  *.ll) mkdir -p "\$KEEP"; cp "\$a" "\$KEEP"; args+=("\$a");;
  *) args+=("\$a");; esac; done
exec "$real" "\${args[@]}"
S
chmod +x "$w/shim/clang"
for flags in "-O0" "-O0 -fno-global-isel"; do echo "===== this branch: $flags"
  FLAGS=$flags KEEP="$w/kept/values" PATH="$w/shim:$PATH" "$baryon" build probe/values "$w/values" && "$w/values" > "$w/out" 2>&1; judge $?; done
FLAGS=-O0 KEEP="$w/kept/full" PATH="$w/shim:$PATH" "$baryon" build probe/full "$w/full"
wc -l "$w"/kept/full/*.ll
TIMEFORMAT='%R s real %U s user'
for n in 1 2 3 4 5 6; do for flags in "-O0" "-O0 -fno-global-isel"; do echo -n "$flags: "
  time for m in "$w"/kept/full/*.ll; do "$real" $flags -g -Wno-override-module -c "$m" -o "$w/m.o"; done; done; done
for flags in "-O0" "-O0 -fno-global-isel"; do for m in "$w"/kept/full/*.ll; do "$real" $flags -g -Wno-override-module -c "$m" -o "$w/m.o"; echo "$flags $(basename "$m") $(size "$w/m.o" | tail -1)"; done; done
exit 1

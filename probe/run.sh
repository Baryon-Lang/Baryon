#!/bin/bash
# Throwaway: how this machine's clang passes small values of a tuple on the stack.
cd "$(dirname "$0")/.." || exit 1
real=$(command -v clang); "$real" --version
cargo build --package driver --package runtime 2>&1 | tail -1
baryon=$PWD/target/debug/baryon; w=$(mktemp -d); mkdir "$w/shim" "$w/kept"
cat > "$w/shim/clang" <<S
#!/bin/bash
args=(); for a in "\$@"; do case "\$a" in
  -O0) args+=(\$FLAGS);;
  *.ll) mkdir -p "\$KEEP"; cp "\$a" "\$KEEP"; last=\$(basename "\$a" .ll); args+=("\$a");;
  *) args+=("\$a");; esac; done
"$real" "\${args[@]}"; s=\$?
if [ -n "\$last" ]; then for ((i=0;i<\${#args[@]};i++)); do [ "\${args[i]}" = -o ] && cp "\${args[i+1]}" "\$KEEP/\$last.o"; done; fi
exit \$s
S
chmod +x "$w/shim/clang"
for p in full values; do n=0; for flags in "-O0" "-O0 -fno-global-isel" "-O0 -fglobal-isel" "-O2"; do n=$((n+1))
  echo "===== $p: $flags"
  FLAGS=$flags KEEP="$w/kept/$p$n" PATH="$w/shim:$PATH" "$baryon" build "probe/$p" "$w/$p$n" && "$w/$p$n"
done; done
echo "===== fallbacks at -O0"
for m in "$w"/kept/full1/*.ll "$w"/kept/values1/*.ll; do "$real" -O0 -g -Wno-override-module -Rpass-missed='gisel.*' -c "$m" -o /dev/null 2>&1 | grep -i 'remark\|warning\|error' | cut -c1-300 | sort | uniq -c | sort -rn | head -12; done
echo "===== -O0, what clang runs"; "$real" -O0 -g -Wno-override-module -c "$w/kept/values1/module0.ll" -o /dev/null '-###' 2>&1 | tail -1 | cut -c1-3000
show() { otool -tV "$1" | awk -v f="$2" '/^[_"].*:$/ {on = index($0, f) > 0} on' | head -"$3"; }
for n in 1 2; do for m in "$w"/kept/full$n/*.o; do for f in 'arithmetic._carried:' 'arithmetic._carried.body0:' 'arithmetic._carried.chunk0:' 'arithmetic._multiplied:' 'arithmetic.result_uncertainty:'; do echo "----- full$n $f $(basename "$m")"; show "$m" "$f" 480; done; done
for f in main.pair: main.main:; do echo "----- values$n $f"; for m in "$w"/kept/values$n/*.o; do show "$m" "$f" 200; done; done; done
exit 1

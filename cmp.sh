# builds each program with the old and new compiler and compares the executables
for f in /tmp/ob/docs/examples/*.byn $(find /tmp/ob/bench -name "*.byn"); do
  d=/tmp/sp/w; rm -rf $d; mkdir -p $d
  n=$(basename $f .byn); grep -q "^def main" $f || continue
  cp $f $d/main.byn
  /tmp/sp/old/baryon build --release $d /tmp/sp/w.out >/tmp/sp/l1 2>&1 || { echo "skip $n: $(grep -m1 error /tmp/sp/l1)"; continue; }
  mv /tmp/sp/w.out /tmp/sp/w.old
  /tmp/sp/new/baryon build --release $d /tmp/sp/w.out >/tmp/sp/l2 2>&1 || { echo "FAIL $n"; continue; }
  cmp -s w.old w.out && echo "same $n" || echo "DIFF $n"
done

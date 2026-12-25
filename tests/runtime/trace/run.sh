#!/bin/bash
# Runs all tests with gcc and clang. Takes about a minute.
cd "$(dirname "$0")" && mkdir -p out && failed=0
flags="-std=gnu11 -w -g1 -fwrapv -fno-omit-frame-pointer -fno-math-errno -fno-trapping-math -pthread -gdwarf-4 -I../../../runtime"
declare -A extra=([gcc]="-fno-ipa-icf -fno-tree-tail-merge -fno-crossjumping" [clang]="")
build() { # name, compiler, flags, files
    local name=$1 cc=$2 options=$3; shift 3
    $cc $flags ${extra[$cc]} $options -o out/$name "$@" -pthread -lm || { echo "  FAILED to compile $name"; failed=1; }
}
check() { "$@" || { echo "  FAILED: $*"; failed=1; }; }
runtime="../../../runtime/trace.c ../../../runtime/stack.c"

for cc in gcc clang; do for level in 0 2; do for pie in "-fPIE -pie" "-fno-pie -no-pie"; do for dwarf in 4 5; do
    echo "traces: $cc -O$level $pie, DWARF $dwarf"
    build trace-$cc-$dwarf $cc "-O$level $pie -gdwarf-$dwarf -DDWARF=$dwarf" trace_test.c $runtime
    check out/trace-$cc-$dwarf
done; done; done; done

for cc in gcc clang; do for level in 0 2; do
    echo "crashes and overflows: $cc -O$level"
    build crash $cc "-O$level -fstack-clash-protection" crash_test.c $runtime
    check bash crash.sh out/crash huge
    build stack $cc -O$level stack_test.c $runtime
    check timeout 60 out/stack
done; done

python3 gen.py 300 > out/big.c
for options in "gcc -O2 -gdwarf-4" "gcc -O0 -gdwarf-4 -no-pie" "clang -O2 -gdwarf-4 -fPIE -pie" "clang -O2 -gdwarf-4 -no-pie"; do
    echo "places in a large program: $options"
    build places ${options%% *} "${options#* }" places.c out/big.c
    check python3 compare.py out/places 6400
done

echo "damaged tables"
gcc -std=gnu11 -w -g1 -O1 -fsanitize=address,undefined -fno-sanitize-recover=all -I../../../runtime -o out/fuzz fuzz.c
check out/fuzz 2 out/trace-gcc-4 out/trace-gcc-5 out/trace-clang-4 out/trace-clang-5

for cc in gcc clang; do
    echo "costs: $cc -O2"
    build bench $cc -O2 bench.c $runtime
    check out/bench
done
[ $failed = 0 ] && echo "all passed" || echo "SOME TESTS FAILED"
exit $failed

#!/bin/sh
# Tests the collector. Without arguments in all configurations (about 15 minutes), otherwise in one:
#     run.sh name compiler flags... [-- VARIABLE=value...]
# Prints one line for each, and more only if something fails. SCALE=10 makes the random tests shorter.
dir=$(cd "$(dirname "$0")" && pwd)
if [ $# = 0 ]; then
    status=0
    for cc in clang gcc; do
        "$0" $cc-O0 $cc -O0 || status=1
        "$0" $cc-O2 $cc -O2 || status=1
        "$0" $cc-O3 $cc -O3 -march=native || status=1
        "$0" $cc-one-marker $cc -O2 -- EER_GC_THREADS=1 || status=1
        # Reads freed memory back, and checks marks and tables.
        "$0" $cc-debug $cc -O2 -DEER_GC_DEBUG || status=1
        # Collects all the time, which takes too long for the other cases.
        SCALE=20 CASES="stack-use sizes empty-objects inner-pointers stale-pointers large-churn medium-churn mixed-churn fragmentation release registers saved-registers deep-stacks waiting-threads many-threads passing-objects overflow" \
            "$0" $cc-stress $cc -O2 -DEER_GC_DEBUG -- EER_GC_STRESS=2000 || status=1
        SCALE=20 CASES="sizes empty-objects inner-pointers stale-pointers registers saved-registers overflow" \
            "$0" $cc-every-time $cc -O2 -DEER_GC_DEBUG -- EER_GC_STRESS=7 || status=1
        SCALE=20 CASES="waiting-threads many-threads passing-objects" \
            "$0" $cc-threads $cc -O2 -DEER_GC_DEBUG -- EER_GC_STRESS=200 || status=1
        # The stacks of the markers overflow.
        "$0" $cc-small-stack $cc -O2 -DMARK_STACK=20480 || status=1
        SCALE=4 "$0" $cc-sanitizers $cc -O1 -fsanitize=address,undefined -fno-sanitize-recover=undefined -- ASAN_OPTIONS=detect_stack_use_after_return=0:detect_leaks=0 || status=1
    done
    exit $status
fi
name=$1; shift
build=
while [ $# -gt 0 ] && [ "$1" != -- ]; do build="$build $1"; shift; done
[ $# -gt 0 ] && shift
out=$dir/build/$name
mkdir -p "$out"
for t in cases stress; do
    # gcc is wrong about variables and longjmp here.
    $build -std=gnu11 -D_GNU_SOURCE -g -Wall -Wextra -Wno-missing-field-initializers -Wno-clobbered -Wno-unknown-warning-option "$dir/$t.c" -o "$out/$t" -pthread 2> "$out/$t.build" || { echo "$name: $t does not compile"; cat "$out/$t.build"; exit 1; }
    [ -s "$out/$t.build" ] && { echo "$name: warnings"; cat "$out/$t.build"; }
done
failed=0
check() {
    timeout 300 env "$@" > "$out/log" 2>&1
    code=$?
    [ $code = 0 ] || { echo "$name: FAILED ($code): $*"; tail -5 "$out/log"; failed=1; }
}
scale=${SCALE:-1}
# One after the other in the same process, or each on its own, because a large heap makes it slow to collect all the time.
[ -n "$CASES" ] || check "$@" "$out/cases"
for case in $CASES; do check "$@" "$out/cases" $case; done
for seed in 1 2 3; do check "$@" "$out/stress" $seed $((60000 / scale)); done
check "$@" "$out/stress" 4 $((30000 / scale)) 4 12
check "$@" "$out/stress" 5 $((3000 / scale)) 8 100
[ $failed = 0 ] && echo "$name: ok"
exit $failed

#!/bin/bash
# crash.sh program [huge]: runs the program in all the ways that crash_test.c knows, and compares the
# messages and the exit status. "huge" says that it was compiled with -fstack-clash-protection.
program=$1; failed=0; without_caller=0
bad="the program used memory that it may not use, at"
expect() { # arguments, exit status, output, in which X stands for any address
    found=$("$program" $1 2>&1; echo "status $?")
    found=$(sed 's/stack\.c:[0-9]*/stack.c/' <<<"$found")
    [[ $3 == *" X"* ]] && found=$(sed '1s/0x[0-9a-f]*/X/' <<<"$found")
    expected="${3:+$3$'\n'}status $2"
    [ "$found" = "$expected" ] && return
    # gcc sometimes reads memory before the function has stored its frame pointer.
    if [ "$found" = "$(sed 3d <<<"$expected")" ]; then without_caller=$((without_caller + 1)); return; fi
    failed=1; printf '  FAILED %s\n%s\n  expected\n%s\n' "$1" "$found" "$expected"
}
at() { printf '\n    at %s' "$@"; }
expect null 139 "$bad address 0x0$(at crash.eer:11 crash.eer:50 stack.c)"
expect "null thread" 139 "$bad address 0x0$(at crash.eer:11 crash.eer:50 stack.c)"
expect wild 139 "$bad address 0x123456789000$(at crash.eer:11 crash.eer:51 stack.c)"
expect strange 139 "$bad an unknown address$(at crash.eer:11 crash.eer:52 stack.c)"
expect code 139 "$bad address 0x123456789000$(at crash.eer:14 crash.eer:53 stack.c)"
expect libc 139 "$bad address X$(at crash.eer:18 crash.eer:54 stack.c)"
expect closed 139 "$bad address X$(at crash.eer:55 stack.c)"
expect file 135 "$bad address X$(at crash.eer:11 crash.eer:56 stack.c)"
expect signal 139 ""
expect full 1 "StackOverflowError: the stack is full"
[ -n "$2" ] && expect huge 7 "caught"
[ $without_caller = 0 ] || echo "  crash messages without the direct caller: $without_caller"
exit $failed

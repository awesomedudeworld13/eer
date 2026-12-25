#!/usr/bin/env bash
# Records the expected output of the programs in this folder by running them with the real Java 21.
#
#   ./record.sh                         every program
#   ./record.sh 03_strings/split.java   only the files given
#
# Two programs run at a time. Set JOBS to change that: JOBS=4 ./record.sh
#
# A program that does not compile, ends with an error or prints nothing keeps its old .out file,
# and the script then ends with status 1.
set -uo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)

if ! java -version 2>&1 | grep -q ' version "21[."]'; then
    echo "record.sh needs Java 21: messages and number formatting differ between versions." >&2
    exit 1
fi

# Stops a program that never ends, where the system has the command for it.
run_java() {
    if command -v timeout > /dev/null; then timeout 60 java "$@"; else java "$@"; fi
}

record() {
    local src=$1 tmp status=0
    # Keep the output independent of the machine's language and terminal.
    local flags=(-Dfile.encoding=UTF-8 -Dstdout.encoding=UTF-8 -Duser.language=en -Duser.country=US)
    # Start faster.
    flags+=(-XX:TieredStopAtLevel=1 -XX:+UseSerialGC)

    case $(head -n 1 "$src") in
        "// style: class") ;;
        "// style: top-level") flags+=(--enable-preview --source 21) ;;
        *)
            echo "FAILED $src: the first line must be '// style: class' or '// style: top-level'"
            return 1
            ;;
    esac

    tmp=$(mktemp -d)
    run_java "${flags[@]}" "$src" > "$tmp/out" 2> "$tmp/err" < /dev/null || status=$?

    if [ "$status" -eq 124 ]; then
        echo "FAILED $src: still running after a minute"
    elif [ "$status" -ne 0 ]; then
        echo "FAILED $src: exit status $status"
        grep -v '^Picked up ' "$tmp/err" | head -n 20 | sed 's/^/    /'
    elif [ ! -s "$tmp/out" ]; then
        echo "FAILED $src: no output"
        status=1
    else
        cp "$tmp/out" "${src%.java}.out"
    fi
    rm -rf "$tmp"
    [ "$status" -eq 0 ]
}
export -f run_java record

if [ $# -gt 0 ]; then
    files=("$@")
else
    files=("$here"/[0-9]*/*.java)
fi

if printf '%s\0' "${files[@]}" | xargs -0 -n 1 -P "${JOBS:-2}" bash -c 'record "$1"' record; then
    echo "Recorded ${#files[@]} programs."
else
    echo "Some programs failed; see above."
    exit 1
fi

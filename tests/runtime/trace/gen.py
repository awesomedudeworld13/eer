"""Writes a large C file like those that the Eer compiler makes: many small functions, with #line
directives for several files, inlining, loops and switches."""
import random, sys
r = random.Random(7)
files = ["program.eer", "std/lang.eer", "std/list.eer", "util/list.eer", "/opt/eer/math.eer"]
out = ['#include <stdio.h>', '#include <string.h>', 'extern volatile long sink;', 'extern volatile int zero;']
count = int(sys.argv[1])
file, line = files[0], 1
def place():
    global file, line
    if r.random() < 0.1: file = r.choice(files)
    line = r.randrange(1, 60000) if r.random() < 0.1 else max(1, line + r.randrange(-8, 30))
    out.append(f'#line {line} "{file}"')
def body(n, depth):
    for _ in range(r.randrange(1, 5)):
        place()
        kind = r.randrange(7)
        a, b = r.choice("xyz"), r.choice("xyz")
        if kind == 0 and depth < 3:
            out.append(f"if ({a} > {b} + {r.randrange(9)}) {{"); body(n, depth + 1); out.append("} else {"); body(n, depth + 1); out.append("}")
        elif kind == 1 and depth < 2:
            out.append(f"for (int i{depth} = 0; i{depth} < ({a} & 15); i{depth}++) {{ x += i{depth};"); body(n, depth + 1); out.append("}")
        elif kind == 2 and depth < 2:
            out.append(f"switch ({a} & 3) {{")
            for c in range(3): out.append(f"case {c}:"); body(n, depth + 2); out.append("break;")
            out.append("}")
        elif kind in (3, 4) and n > 40:
            # Inlined functions only call others that are not, or the program would become huge.
            called = r.choice([m for m in range(n - 40, n) if n % 5 != 1 or m % 5 != 1])
            out.append(f"{a} += f{called}({b}, {r.randrange(99)});")
        elif kind == 5: out.append(f'if ({a} == {r.randrange(9999)}) printf("%ld {n}\\n", {b});')
        else: out.append(f"{a} = {a} * {r.randrange(3, 99)} + ({b} ^ {r.randrange(999)}); sink += {a};")
for n in range(count):
    place()
    out.append(("static inline __attribute__((always_inline))" if n % 5 == 1 else "static __attribute__((noinline))") + f" long f{n}(long x, long y) {{ long z = zero;")
    body(n, 0)
    place()
    out.append("return x + y + z; }")
out.append("long big(void) { long x = 0; if (zero) {")
out += [f"x += f{n}(x, {n});" for n in range(0, count, 3)] + ["} return x; }"]
print("\n".join(out))

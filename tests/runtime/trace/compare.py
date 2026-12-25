"""compare.py program count: checks eer_trace_find against addr2line and llvm-symbolizer."""
import re, subprocess, sys
exe, count = sys.argv[1:3]
rows = [l.split(" ") for l in subprocess.run([exe, count], capture_output=True, text=True, check=True).stdout.splitlines()]
text = "\n".join(r[0] for r in rows) + "\n"
def ask(*command):
    lines = subprocess.run(command, input=text, capture_output=True, text=True, check=True).stdout.splitlines()
    found = []
    for l in lines:
        l = re.sub(r" \(.*\)$", "", l).rsplit("/", 1)[-1]
        if re.fullmatch(r"0x[0-9a-f]+", l): found.append([])
        elif l: found[-1].append(l.replace(":?", ":0"))
    return found
gnu = ask("addr2line", "-a", "-i", "-e", exe)
llvm = ask("llvm-symbolizer", "-a", "-e", exe, "--output-style=GNU", "--inlines", "-f=none", "--no-demangle")
assert len(gnu) == len(llvm) == len(rows), (len(gnu), len(llvm), len(rows))
unknown = line0 = other = llvm_only = inlined = 0
for (address, *ours), g, l in zip(rows, gnu, llvm):
    zero = lambda places: any(p.endswith(":0") for p in places)
    inlined += len(ours) > 1
    if ours == ["??:0"]:
        unknown += 1
        if not (zero(g) and zero(l)): other += 1; print("   ", address, ours, g, l)
    elif zero(g) or zero(l): line0 += 1 # the compiler gave no line, so we show an earlier one
    elif ours != g:
        if ours == l: llvm_only += 1
        else:
            other += 1
            if other < 6: print("   ", address, ours, g, l)
print(f"  {len(rows)} addresses: {len(rows) - line0 - other - llvm_only} equal ({unknown} unknown to all, {inlined} in inlined code), "
      f"{line0} where the table says line 0, {llvm_only} equal to llvm-symbolizer but not addr2line, {other} wrong")
sys.exit(other > 0)

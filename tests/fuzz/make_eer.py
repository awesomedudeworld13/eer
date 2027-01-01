"""Writes random programs twice: with Eer's short forms, and as the plain Java that they stand for.

Every piece of code is a pair (Eer, Java). In Java all variables are static fields, so that lambdas can use and
change them as they can in Eer. See README.md.
"""
import random

BOX = {"int": "Integer", "long": "Long", "double": "Double", "boolean": "Boolean", "String": "String", "P": "P"}
TEXTS = ['""', '"a"', '"b"', '"abc"', '"Hello"', '" x "', '"12"', '"zz"', '"a,b"', '"bca"']


def pair(eer, java, *parts):
    """Puts the parts into both texts: `$0` is the first one."""
    for i, (e, j) in reversed(list(enumerate(parts))):
        eer, java = eer.replace(f"${i}", e), java.replace(f"${i}", j)
    return eer, java


def same(text, *parts):
    return pair(text, text, *parts)


class Maker:
    def __init__(self, seed):
        self.r = random.Random(seed)
        self.count = 0
        self.fields = []
        self.scopes = []
        self.pure = 0
        self.depth = 0

    def fresh(self, start="v"):
        self.count += 1
        return f"{start}{self.count}"

    def chance(self, p):
        return self.r.random() < p

    def pick(self, *choices):
        """Picks one of several functions and calls it."""
        return self.r.choice(choices)()

    def names(self, ty, changing=False):
        return [n for s in self.scopes for n, t, c in s if t == ty and (c or not changing)]

    def add(self, ty, changes=True, start="v"):
        """A new variable. Whether it is visible at once is up to the caller."""
        n = self.fresh(start)
        self.fields.append(f"static {self.java(ty)} {n};")
        return n, ty, changes

    def java(self, ty):
        if ty.startswith("List<"):
            return f"List<{BOX[ty[5:-1]]}>"
        if ty.startswith("Map<"):
            key, value = ty[4:-1].split(", ", 1)
            return f"Map<{BOX[key]}, {BOX.get(value) or self.java(value)}>"
        return {"int?": "Integer", "string": "String", "Queue": "ArrayDeque<Integer>"}.get(ty, ty)

    # Values

    def literal(self, ty):
        r = self.r
        if ty == "int":
            return same(str(r.choice([0, 1, 2, 3, 4, 5, 7, 10, -1, -2, 100]) if r.random() < 0.9 else r.randint(-10**9, 10**9)))
        if ty == "long":
            return same(f"{r.choice([0, 1, 2, 5, -3, 10**10, -7 * 10**12])}L")
        if ty == "double":
            return same(r.choice(["0.0", "1.0", "0.5", "-1.5", "2.5", "0.1", "1e10", "3.75"]))
        if ty == "boolean":
            return same(r.choice(["true", "false"]))
        if ty == "String":
            return same(r.choice(TEXTS))
        if ty == "P":
            return same("new P($0, $1)", self.literal("int"), self.literal("String"))
        if ty == "S":
            return same("new S($0, $1)", self.literal("int"), self.literal("int"))
        if ty == "int?":
            return same("none(3)") if r.random() < 0.3 else same("some($0)", self.literal("int"))
        raise ValueError(ty)

    def leaf(self, ty):
        names = self.names(ty)
        if names and self.chance(0.75):
            n = self.r.choice(names)
            return (n, n + ".copy()") if ty == "S" else same(n)
        return self.literal(ty)

    def expr(self, ty, d):
        if d <= 0 or self.chance(0.12):
            return self.leaf(ty)
        d -= 1
        if ty in BOX and ty != "boolean" and self.chance(0.1) and not self.pure:
            return same("t($0)", self.expr(ty, d)) if ty == "int" else same("(t($1) > 2 ? $0 : $2)", self.expr(ty, d), self.expr("int", d), self.expr(ty, d))
        if self.chance(0.06):
            return same("($0 ? $1 : $2)", self.expr("boolean", d), self.expr(ty, d), self.expr(ty, d))
        if self.chance(0.06) and not self.pure:
            names = self.names(ty, True)
            if names and ty in BOX:
                n = same(self.r.choice(names))
                return same("($0 = $1)", n, self.expr(ty, d))
        if self.chance(0.07) and f"List<{ty}>" in ("List<int>", "List<String>", "List<P>", "List<double>"):
            return pair("$0[$1]", f"(({ty}) $0.get($1))", self.place(f"List<{ty}>", d), self.index(d))
        if self.chance(0.07) and ty in ("int", "String"):
            m = self.place(f"Map<String, {ty}>", d)
            return pair("($0[$1] ?? $2)", "Main.<" + BOX[ty] + ">or($0.get($1), () -> $2)", m, self.expr("String", d), self.expr(ty, d))
        return getattr(self, "expr_" + {"int?": "maybe"}.get(ty, ty))(d)

    def index(self, d):
        return self.r.choice([same(str(self.r.randint(0, 3))), same("($0 & 1)", self.expr("int", d))])

    def place(self, ty, d):
        """A list, map or array that has a name or is made on the spot."""
        names = self.names(ty)
        return same(self.r.choice(names)) if names and self.chance(0.85) else pair("$0", "$0", self.made(ty, d))

    def made(self, ty, d, is_known=False):
        r = self.r
        if ty.startswith("List<"):
            inner = ty[5:-1]
            items = [self.expr(inner, d) for _ in range(r.randint(1, 5))]
            return ("[" + ", ".join(self.short(i, inner) if is_known else i[0] for i in items) + "]", f"Main.<{BOX[inner]}>listOf(" + ", ".join(self.boxed(j, inner) for _, j in items) + ")")
        if ty == "int[]":
            items = [self.expr("int", d) for _ in range(r.randint(1, 5))]
            return "{" + ", ".join(e for e, _ in items) + "}", "new int[] {" + ", ".join(j for _, j in items) + "}"
        keys = r.sample(TEXTS, r.randint(1, 4))
        items = [self.expr(ty[12:-1], d) for _ in keys]
        return ("[" + ", ".join(f"{k}: {e}" for k, (e, _) in zip(keys, items)) + "]",
                f"Main.<{BOX[ty[12:-1]]}>mapOf(" + ", ".join(f"{k}, {j}" for k, (_, j) in zip(keys, items)) + ")")

    def boxed(self, java, ty):
        return f"(double) ({java})" if ty == "double" else java

    def short(self, item, ty):
        """`[1, "a"]` for `new P(1, "a")`."""
        return "[" + item[0][6:-1] + "]" if ty == "P" and item[0].startswith("new P(") and self.chance(0.5) else item[0]

    def expr_int(self, d):
        e = self.expr
        return self.pick(
            lambda: same("($0 " + self.r.choice("+-*&|^") + " $1)", e("int", d), e("int", d)),
            lambda: same("($0 " + self.r.choice("/%") + " $1)", e("int", d), e("int", d)),
            lambda: pair("max($0, $1)", "Math.max($0, $1)", e("int", d), e("int", d)),
            lambda: pair("min($0, $1, $2)", "Math.min(Math.min($0, $1), $2)", e("int", d), e("int", d), e("int", d)),
            lambda: pair("abs($0)", "Math.abs($0)", e("int", d)),
            lambda: same("(int) ($0)", e("double", d)),
            lambda: same("$0.length()", e("String", d)) if True else None,
            lambda: pair("$0.x", "$0.x()", e("P", d)),
            lambda: same("($0).x", e("S", d)),
            lambda: pair("($0 ?? $1)", "Main.<Integer>or($0, () -> $1)", e("int?", d), e("int", d)),
            lambda: self.number_chain(d), lambda: self.number_chain(d), lambda: self.number_chain(d),
            lambda: self.each(d), lambda: self.each(d),
            lambda: pair("$0.size()", "$0.size()", self.any_list(d)),
            lambda: self.keep("int", d), lambda: self.keep("int", d),
            lambda: pair("cases($0, $1)", "cases($0, $1)", e("int", d), e("String", d)),
            lambda: pair("toNumber($0)", "toNumber($0)", e("String", d)),
            lambda: pair("$0.indexOf($1)", "$0.indexOf((Integer) ($1))", self.place("List<int>", d), e("int", d)),
            lambda: pair("compare($0, $1)", "Integer.compare($0, $1)", e("int", d), e("int", d)),
            lambda: self.local_function(d),
        )

    def keep(self, ty, d):
        """`x .= max(y)`, which is `x = max(x, y)`."""
        names = self.names(ty, True)
        if not names or self.pure:
            return self.leaf(ty)
        n = same(self.r.choice(names))
        return pair("($0 .= max($1))", "($0 = Math.max($0, $1))", n, self.expr(ty, d))

    def local_function(self, d):
        a = self.add("int", False, "a")
        value = self.expr("int", d)
        body = self.inside([a], "int", d)
        b = a[0] + "x"
        return pair(f"(((int) -> int) {a[0]} -> $1)($0)", f"((IntUnaryOperator) {b} -> {{ {a[0]} = {b}; return $1; }}).applyAsInt($0)", value, body)

    def inside(self, more, ty, d):
        self.scopes.append(more)
        value = self.expr(ty, d)
        self.scopes.pop()
        return value

    def expr_long(self, d):
        e = self.expr
        return self.pick(
            lambda: same("($0 " + self.r.choice("+-*&|^") + " $1)", e("long", d), e("int", d)),
            lambda: same("($0 " + self.r.choice("/%") + " $1)", e("long", d), e("long", d)),
            lambda: same("(long) ($0)", e("double", d)),
            lambda: pair("max($0, $1)", "Math.max($0, $1)", e("long", d), e("int", d)),
            lambda: self.keep("long", d),
        )

    def expr_double(self, d):
        e = self.expr
        return self.pick(
            lambda: same("($0 " + self.r.choice("+-*/") + " $1)", e("double", d), e(self.r.choice(["double", "int"]), d)),
            lambda: pair("max($0, $1)", "Math.max($0, $1)", e("double", d), e("int", d)),
            lambda: pair("sqrt($0)", "Math.sqrt($0)", e("double", d)),
            lambda: pair("sum($0)", "$0.stream().mapToDouble(x -> x).sum()", self.place("List<double>", d)) if False else e("double", d),
            lambda: self.keep("double", d),
            lambda: same("($0 / 2.0)", e("int", d)),
        )

    def expr_String(self, d):
        e = self.expr
        return self.pick(
            lambda: same("cut($0 + $1)", e("String", d), e(self.r.choice(["String", "int", "double", "P", "boolean", "long"]), d)),
            lambda: pair("$0.s", "$0.s()", e("P", d)),
            lambda: same("$0.trim()", e("String", d)) if False else pair("($0).toUpperCase()", "($0).toUpperCase()", e("String", d)),
            lambda: pair("join($0, \"-\")", "joined($0)", self.any_list(d)),
            lambda: pair("$0.join(\"-\")", "joined($0)", self.chain("int", d)[0]),
            lambda: pair("($0).reversed()", "new StringBuilder($0).reverse().toString()", e("String", d)),
            lambda: pair("$0.find($1)", "$0.stream().filter($1).findFirst().orElse(null)", self.place("List<String>", d), self.test("String", d)) if False else e("String", d),
            lambda: same("cut(show$0($1))", ("Text", "Text"), e("P", d)),
        )

    def expr_P(self, d):
        return same("new P($0, $1)", self.expr("int", d), self.expr("String", d))

    def expr_S(self, d):
        return self.pick(
            lambda: same("new S($0, $1)", self.expr("int", d), self.expr("int", d)),
            lambda: same("bigger($0, $1)", self.expr("S", d), self.expr("S", d)),
            lambda: pair("$0[$1]", "$0[$1].copy()", same(self.r.choice(self.names("S[]"))), self.index(d)) if self.names("S[]") else self.leaf("S"),
        )

    def expr_maybe(self, d):
        return self.pick(
            lambda: pair("$0[$1]", "$0.get($1)", self.place("Map<String, int>", d), self.expr("String", d)),
            lambda: pair("holder($0)?.x", "maybe(holder($0), P::x)", self.expr("int", d)),
            lambda: pair("$0.find($1)", "$0.stream().filter($1).findFirst().orElse(null)", self.place("List<int>", d), self.test("int", d)),
            lambda: self.literal("int?"),
        )

    def expr_boolean(self, d):
        e = self.expr
        ty = self.r.choice(["int", "int", "long", "double"])
        op = self.r.choice(["<", "<=", ">", ">=", "==", "!="])
        return self.pick(
            lambda: same(f"($0 {op} $1)", e(ty, d), e("int", d)),
            lambda: same("($0 " + self.r.choice(["&&", "||", "^", "=="]) + " $1)", e("boolean", d), e("boolean", d)),
            lambda: same("(!$0)", e("boolean", d)),
            lambda: pair("($0 == $1)", "$0.equals($1)", e("String", d), e("String", d)),
            lambda: self.several(d), lambda: self.several(d),
            lambda: pair("($0 == $1 within $2)", "near($0, $1, $2)", *(self.without_traces("double", d) for _ in range(2)), same(self.r.choice(["0.5", "2", "1e-9"]))),
            lambda: self.changed(d), lambda: self.changed(d),
            lambda: pair("$0.any($1)", "$0.stream().anyMatch($1)", self.place("List<int>", d), self.test("int", d)),
            lambda: pair("$0.all($1)", "$0.stream().allMatch($1)", self.place("List<String>", d), self.test("String", d)),
            lambda: pair("$0.contains($1)", "$0.contains($1)", self.place("List<int>", d), e("int", d)),
            lambda: pair("$0.contains($1)", "$0.contains($1)", self.place("List<P>", d), e("P", d)),
            lambda: pair("($0 == null)", "($0 == null)", e("int?", d)),
            lambda: pair("($0 == $1)", "$0.same($1)", e("S", d), e("S", d)),
            lambda: pair("$0.equals($1)", "$0.equals($1)", self.place("List<int>", d), self.place("List<int>", d)),
        )

    def without_traces(self, ty, d):
        self.pure += 1
        value = self.expr(ty, d)
        self.pure -= 1
        return value

    def several(self, d):
        word = self.r.choice(["all", "any"])
        op = self.r.choice(["<", "<=", ">", ">=", "==", "!="])
        if op == "!=" and word == "any":
            op = "=="
        values = [self.expr("int", d) for _ in range(self.r.randint(2, 3))]
        other = self.expr("int", d)
        return (f"({word}({', '.join(e for e, _ in values)}) {op} {other[0]})",
                f"several({str(word == 'all').lower()}, (a, b) -> a {op} b, () -> {other[1]}, {', '.join('() -> ' + j for _, j in values)})")

    def changed(self, d):
        ty = self.r.choice(["int", "String", "double"])
        names = self.names(ty, True)
        if not names or self.pure:
            return self.leaf("boolean")
        n = same(self.r.choice(names))
        value = self.expr(ty, d)
        if ty != "String" and self.chance(0.5):
            return pair("changed($0 .= min($1))", "differs($0, $0 = Math.min($0, $1))", n, value)
        if self.chance(0.3):
            return pair("changed($0 += $1)", "differs($0, $0 += $1)", n, value)
        return pair("changed($0 = $1)", "differs($0, $0 = $1)", n, value)

    # Chains

    def any_list(self, d):
        return self.pick(lambda: self.place("List<int>", d), lambda: self.place("List<String>", d), lambda: self.place("List<P>", d))

    def function(self, ty, result, d):
        a = self.add(ty, self.chance(0.1), "a")
        n = a[0]
        body = self.inside([a], result, d)
        return f"{n} -> {body[0]}", f"{n}x -> {{ {n} = {n}x; return {body[1]}; }}"

    def test(self, ty, d):
        if ty == "int" and self.chance(0.25):
            x = self.fresh("x")
            tests = ["isEven"] if self.pure else ["isEven", "isSmall"]
            a, b = self.r.choice(tests), self.r.choice(tests)
            return self.r.choice([(f"{a} && !{b}", f"{x} -> {a}({x}) && !{b}({x})"), (f"!{a} || {b}", f"{x} -> !{a}({x}) || {b}({x})"), (a, f"Main::{a}")])
        return self.function(ty, "boolean", min(d, 2))

    def chain(self, ty, d):
        """Gives a list as `List<Integer>` and the same with a stream at its end."""
        r = self.r
        kind = r.randrange(4)
        if kind == 0:
            a, b = r.randint(-3, 3), r.randint(0, 8)
            e, j = f"range({a}, {b})", f"IntStream.range({a}, {b}).mapToObj(Integer::valueOf).map(Main::plain)"
        elif kind == 1 and self.names("int[]"):
            n = r.choice(self.names("int[]"))
            e, j = n, f"Arrays.stream({n}).boxed()"
        else:
            e, j = self.place("List<int>", d)
            j += ".stream()"
        self.depth += 1
        for _ in range(r.randint(1, 3) if self.depth < 3 else 1):
            step = r.randrange(10)
            f = self.function("int", "int", min(d, 2))
            if step < 3:
                e, j = f"{e}.map({f[0]})", f"{j}.map((Function<Integer, Integer>) {f[1]})"
            elif step < 5:
                test = self.test("int", d)
                e, j = f"{e}.filter({test[0]})", f"{j}.filter({test[1]})"
            elif step == 5:
                n = r.randint(0, 4)
                e, j = f"{e}.take({n})", f"{j}.limit({n})"
            elif step == 6:
                n = r.randint(0, 3)
                e, j = f"{e}.skip({n})", f"{j}.skip({n})"
            elif step == 7:
                e, j = f"{e}.distinct()", f"{j}.distinct()"
            elif step == 8:
                e, j = f"{e}.sorted()", f"{j}.sorted()"
            else:
                test = self.test("int", d)
                e, j = f"{e}.takeWhile({test[0]})", f"{j}.takeWhile({test[1]})"
        self.depth -= 1
        return (e, f"new ArrayList<Integer>({j}.toList())"), (e, j)

    def number_chain(self, d):
        _, c = self.chain("int", d)
        x = self.fresh("x")
        return self.pick(
            lambda: pair("(int) $0.sum()", "Math.toIntExact($0.mapToLong(x -> x).sum())", c),
            lambda: pair("$0.max()", "$0.max(Comparator.naturalOrder()).get()", c),
            lambda: pair("$0.min()", "$0.min(Comparator.naturalOrder()).get()", c),
            lambda: pair("(int) $0.count($1)", "(int) $0.filter($1).count()", c, self.test("int", d)),
            lambda: pair("$0.reduce(1, (#a, #b) -> #a * 3 + #b)".replace("#", x), "$0.reduce(1, (#a, #b) -> #a * 3 + #b)".replace("#", x), c),
            lambda: pair("($0.find($1) ?? $2)", "Main.<Integer>or($0.filter($1).findFirst().orElse(null), () -> $2)", c, self.test("int", d), self.expr("int", d)),
        )

    def each(self, d):
        names = self.names("List<int>")
        if not names:
            return self.leaf("int")
        a = self.r.choice(names)
        op = self.r.choice(["+", "*", "-"])
        other = self.without_traces("int", 1)
        x = self.fresh("x")
        people = self.names("List<P>")
        return self.pick(
            lambda: pair(f"(int) sum(each {a} {op} $0)", f"Math.toIntExact({a}.stream().mapToLong({x} -> {x} {op} $0).sum())", other),
            lambda: same_sum(a, op, x),
            lambda: pair(f"max(abs(each {a}) {op} $0)", f"{a}.stream().map({x} -> Math.abs({x}) {op} $0).max(Comparator.naturalOrder()).get()", other),
            lambda: (f"(int) sum(each {people[0]}.x)", f"Math.toIntExact({people[0]}.stream().mapToLong({x} -> {x}.x()).sum())") if people else self.leaf("int"),
            lambda: pair(f"(any(each {a} > $0) ? 1 : 0)", f"({a}.stream().anyMatch({x} -> {x} > $0) ? 1 : 0)", other),
        )

    # Statements

    def block(self, n, depth):
        self.scopes.append([])
        out = ([], [])
        for _ in range(n):
            e, j = self.statement(depth)
            out[0].extend(e)
            out[1].extend(j)
        self.scopes.pop()
        return ["    " + x for x in out[0]], ["    " + x for x in out[1]]

    def declare(self, ty, value):
        v = self.add(ty)
        self.scopes[-1].append(v)
        word = ty if ty in ("int?", "string", "int[]", "double") or self.chance(0.6) else "auto"
        e = value[0]
        if word == "P" and e.startswith("new P(") and self.chance(0.5):
            e = self.short(value, "P")
        return v[0], [f"{word} {v[0]} = {e};"], [f"{v[0]} = {value[1]};"]

    def statement(self, depth):
        r, e = self.r, self.expr
        k = r.randrange(100)
        ty = r.choice(["int"] * 5 + ["long", "double", "double", "boolean", "String", "String", "P", "S", "int?"])
        if k < 18:
            return self.declare(ty, e(ty, 3))[1:]
        if k < 27:
            ty = r.choice(["List<int>", "List<int>", "List<String>", "List<P>", "Map<String, int>", "Map<String, String>", "int[]"])
            n, a, b = self.declare(ty, self.made(ty, 2, True))
            if "P>" in ty or "List" in ty:
                a[0] = a[0].replace("auto ", ty + " ", 1)
            return a, b + ([] if not ty.startswith("Map") else [])
        if k < 42 or depth <= 0:
            a = e(r.choice(["int", "int", "String", "boolean", "double", "P", "S", "int?", "long"]), 4) if self.chance(0.8) else self.chain("int", 3)[0]
            return [f"show({a[0]});"], [f"show({a[1]});"]
        if k < 48:
            names = self.names(ty, True)
            if names and ty in ("int", "long", "double"):
                value, n = e("int", 3), r.choice(names)
                op = r.choice(["+=", "-=", "*=", ".=", ".="])
                if op == ".=":
                    return [f"{n} .= min({value[0]});"], [f"{n} = Math.min({n}, {value[1]});"]
                return [f"{n} {op} {value[0]};"], [f"{n} {op} {value[1]};"]
        if k < 54:
            c = e("boolean", 3)
            a, b = self.block(r.randint(1, 3), depth - 1)
            a2, b2 = self.block(r.randint(1, 2), depth - 1)
            return [f"if ({c[0]}) {{"] + a + ["} else {"] + a2 + ["}"], [f"if ({c[1]}) {{"] + b + ["} else {"] + b2 + ["}"]
        if k < 66:
            return self.loop(depth)
        if k < 78:
            return self.change()
        if k < 84:
            return self.scene()
        if k < 90:
            return self.found(depth)
        if k < 95:
            return self.struct()
        a, b = self.block(r.randint(1, 3), depth - 1)
        return ["try {"] + a + ["} catch (Exception x) {", "    show(\"failed\");", "}"], ["try {"] + b + ["} catch (RuntimeException x) {", "    show(\"failed\");", "}"]

    def loop(self, depth):
        r = self.r
        i = self.add("int", False, "i")
        n = i[0]
        kind = r.randrange(7)
        more = [i]
        if kind == 0:
            end = self.expr("int", 2)
            heads = f"for (int {n} < {end[0]} % 5) {{", f"for (int {n}x = 0, {n}e = {end[1]} % 5; {n}x < {n}e; {n}x++) {{ {n} = {n}x;"
        elif kind == 1:
            a, b = self.expr("int", 2), self.expr("int", 2)
            heads = f"for ({a[0]} % 5 <= int {n} <= {b[0]} % 5) {{", f"for (int {n}x = {a[1]} % 5, {n}e = {b[1]} % 5; {n}x <= {n}e; {n}x++) {{ {n} = {n}x;"
        elif kind == 2:
            a, b = r.randint(0, 6), r.randint(-2, 3)
            heads = f"for ({a} > int {n} >= {b}) {{", f"for (int {n}x = {a} - 1; {n}x >= {b}; {n}x--) {{ {n} = {n}x;"
        elif kind == 3:
            count = self.expr("int", 2)
            heads = f"repeat ({count[0]} % 5) {{", f"for (int {n}x = {count[1]} % 5; {n}x > 0; {n}x--) {{"
            more = []
        elif kind == 4:
            v = self.add("String", False, "s")
            a = self.made("List<String>", 2)
            more = [i, v]
            heads = f"for (int {n}, String {v[0]} : {a[0]}) {{", f"{n} = -1; for (String {v[0]}x : {a[1]}) {{ {n}++; {v[0]} = {v[0]}x;"
        elif kind == 5:
            v = self.add("String", False, "s")
            a = self.made("Map<String, int>", 2)
            more = [i, v]
            heads = f"for (String {v[0]}, int {n} : {a[0]}) {{", f"for (var {v[0]}x : {a[1]}.entrySet()) {{ {v[0]} = {v[0]}x.getKey(); {n} = {v[0]}x.getValue();"
        else:
            arrays = self.names("int[]")
            if not arrays:
                return [], []
            a = r.choice(arrays)
            value = self.without_traces("int", 2)
            return [f"for (auto& {n}r : {a}) {n}r = {n}r * 3 + {value[0]};", f"show({a});"], [f"for (int {n}x = 0; {n}x < {a}.length; {n}x++) {a}[{n}x] = {a}[{n}x] * 3 + {value[1]};", f"show({a});"]
        self.scopes.append(more)
        a, b = self.block(r.randint(1, 3), depth - 1)
        if self.chance(0.25):
            c, word = self.expr("boolean", 2), r.choice(["break", "continue"])
            a.append(f"    if ({c[0]}) {word};")
            b.append(f"    if ({c[1]}) {word};")
        self.scopes.pop()
        return [heads[0]] + a + ["}"], [heads[1]] + b + ["}"]

    def change(self):
        """Changes a list, a map, an array or a text that can change."""
        r, e = self.r, self.expr
        kind = r.choice(["List<int>", "List<int>", "List<String>", "List<P>", "Map<String, int>", "Map<String, String>", "int[]", "groups", "string", "sets"])
        if kind == "groups":
            n = self.fresh("g")
            self.fields.append(f"static Map<Integer, List<String>> {n};")
            out = [f"Map<int, List<String>> {n} = [];"], [f"{n} = new LinkedHashMap<>();"]
            for _ in range(r.randint(1, 4)):
                a, b = self.index(2), e("String", 2)
                out[0].append(f"{n}[{a[0]}].add({b[0]});")
                out[1].append(f"{{ int key = {a[1]}; String value = {b[1]}; {n}.computeIfAbsent(key, k -> new ArrayList<>()).add(value); }}")
            return out[0] + [f"show({n});"], out[1] + [f"show({n});"]
        if kind == "string":
            n, a, b = self.declare("string", e("String", 2))
            self.scopes[-1].pop()
            m = self.fresh("m")
            self.fields.append(f"static String {m};")
            value, c = e(r.choice(["String", "int"]), 2), r.choice("xyz")
            at = r.randint(0, 2)
            return (a + [f"string {m} = {n};", f"{n} += {value[0]};", f"if ({n}.length() > {at}) {n}[{at}] = '{c}';", f"{m} += '{c}';", f"show({n} + \"|\" + {m});"],
                    b + [f"{m} = {n};", f"{n} += {value[1]};", f"if ({n}.length() > {at}) {n} = {n}.substring(0, {at}) + '{c}' + {n}.substring({at + 1});", f"{m} += '{c}';", f"show({n} + \"|\" + {m});"])
        if kind == "sets":
            n = self.fresh("h")
            self.fields.append(f"static Set<Integer> {n};")
            a, b, c = self.place("List<int>", 2), e("int", 2), e("int", 2)
            return ([f"Set<int> {n} = new HashSet<int>({a[0]});", f"show({n}.add({b[0]}));", f"show({n}.remove({c[0]}));", f"show({n});", f"show({n}.sorted());"],
                    [f"{n} = new LinkedHashSet<>({a[1]});", f"show({n}.add({b[1]}));", f"show({n}.remove((Integer) ({c[1]})));", f"show({n});", f"show(new ArrayList<>(new TreeSet<>({n})));"])
        names = self.names(kind)
        if not names:
            return [], []
        n = r.choice(names)
        if kind.startswith("Map"):
            ty = kind[12:-1]
            key, value = e("String", 2), e(ty, 2)
            plus = "Integer.sum(a, b)" if ty == "int" else "a + b"
            a, b = self.pick(
                lambda: pair(f"{n}[$0] = $1;", f"{n}.put($0, $1);", key, value),
                lambda: pair(f"{n}[$0] += $1;", f"{{ String key = $0; {n}.put(key, or({n}.get(key), () -> {'0' if ty == 'int' else chr(34) * 2}) + $1); }}", key, self.without_traces(ty, 2)),
                lambda: pair(f"{n}.remove($0);", f"{n}.remove($0);", key),
                lambda: pair(f"{n}[$0] ??= $1;", f"{{ String key = $0; if ({n}.get(key) == null) {n}.put(key, $1); }}", key, value),
                lambda: pair(f"{n}[$0]++;", f"{n}.merge($0, 1, Integer::sum);", key) if ty == "int" else pair(f"show({n}[$0]);", f"show({n}.get($0));", key),
                lambda: pair(f"{n}[$0] .= max($1);", f"{{ String key = $0; {n}.put(key, Math.max({n}.get(key), $1)); }}", key, value) if ty == "int" else ("", ""),
            )
            return [a, f"show({n});"], [b, f"show({n});"]
        if kind == "int[]":
            i, value = self.index(2), e("int", 2)
            j = self.index(2)
            a, b = self.pick(
                lambda: pair(f"{n}[$0] .= max($1);", f"{{ int i = $0; int old = {n}[i]; {n}[i] = Math.max(old, $1); }}", i, value),
                lambda: pair(f"{n}[$0] += $1;", f"{n}[$0] += $1;", i, value),
                lambda: pair(f"exchange({n}[$0], {n}[$1]);", f"{{ int i = $0; check({n}, i); int j = $1; int old = {n}[i]; {n}[i] = {n}[j]; {n}[j] = old; }}", i, j),
                lambda: (f"{n}.sort();", f"Arrays.sort({n});"),
                lambda: (f"{n}.reverse();", f"reverse({n});"),
                lambda: pair(f"{n}.fill($0);", f"Arrays.fill({n}, $0);", value),
                lambda: pair(f"show({n}.map($0));", f"show(Arrays.stream({n}).map($0).toArray());", self.function("int", "int", 2)),
                lambda: pair(f"show({n}.filter($0));", f"show(Arrays.stream({n}).filter($0).toArray());", self.test("int", 2)),
                lambda: pair(f"show(new int[2][2]($0));", f"{{ int x = $0; show(listOf(listOf(x, x), listOf(x, x))); }}", value),
                lambda: (f"show({n}.slice(1));", f"show(Arrays.copyOfRange({n}, 1, {n}.length));"),
            )
            return [a, f"show({n});"], [b, f"show({n});"]
        ty = kind[5:-1]
        value, value2 = e(ty, 2), e(ty, 2)
        given = (self.short(value, ty), value[1])
        keys = {"int": ("[x % 3, -x]", "Comparator.<Integer>comparingInt(x -> x % 3).thenComparing(x -> -x)"),
                "String": ("[x.length(), x]", "Comparator.comparingInt(String::length).thenComparing(x -> x)"),
                "P": ("[-x.x, x.s]", "Comparator.<P>comparingInt(x -> -x.x()).thenComparing(x -> x.s())")}[ty]
        i = self.index(2)
        a, b = self.pick(
            lambda: pair(f"{n}.add($0);", f"{n}.add($0);", given),
            lambda: pair(f"{n}.add($0, $1);", f"{n}.add($0, $1);", i, given),
            lambda: pair(f"{n}[$0] = $1;", f"{n}.set($0, $1);", i, given),
            lambda: pair(f"{n}.addAll($0);", f"{n}.addAll($0);", self.place(kind, 2)),
            lambda: (f"{n}.sort(x -> {keys[0]});", f"{n}.sort({keys[1]});"),
            lambda: (f"sort({n}, x -> {keys[0]});", f"{n}.sort({keys[1]});"),
            lambda: (f"{n}.reverse();", f"Collections.reverse({n});"),
            lambda: (f"{n}.rotate(1);", f"Collections.rotate({n}, 1);"),
            lambda: pair(f"{n}.removeIf($0);", f"{n}.removeIf($0);", self.test(ty, 2)),
            lambda: pair(f"{n} .= filter($0);", f"{n} = new ArrayList<>({n}.stream().filter($0).toList());", self.test(ty, 2)),
            lambda: pair(f"show({n}.map($0));", f"show({n}.stream().map($0).toList());", self.function(ty, "String", 2)),
            lambda: pair(f"show({n}.groupBy($0));", f"show({n}.stream().collect(Collectors.groupingBy($0, LinkedHashMap::new, Collectors.toList())));", self.function(ty, "int", 2)),
            lambda: pair(f"show({n}.countBy($0));", f"show({n}.stream().collect(Collectors.groupingBy($0, LinkedHashMap::new, Collectors.counting())));", self.function(ty, "String", 2)),
            lambda: pair(f"{n}[$0] += $1;", f"{{ int i = $0; {n}.set(i, {n}.get(i) + $1); }}", i, value) if ty != "P" else ("", ""),
            lambda: (f"show({n}.slice(1));", f"show({n}.subList(1, {n}.size()));"),
        )
        return [a, f"if ({n}.size() > 9) {n} .= take(5);", f"show({n});"], [b, f"if ({n}.size() > 9) {n} = new ArrayList<>({n}.subList(0, 5));", f"show({n});"]

    def found(self, depth):
        """`if (int x = ...)` and `while (int x = queue.poll())`."""
        r = self.r
        i = self.add("int", False, "i")
        n = i[0]
        if self.chance(0.5):
            value = self.expr("int?", 2)
            a, b = self.inside_block([i], depth)
            a2, b2 = self.block(1, depth - 1)
            return ([f"if (int {n} = {value[0]}) {{"] + a + ["} else {"] + a2 + ["}"],
                    [f"Integer {n}x = {value[1]};", f"if ({n}x != null) {{", f"    {n} = {n}x;"] + b + ["} else {"] + b2 + ["}"])
        q = self.fresh("q")
        self.fields.append(f"static ArrayDeque<Integer> {q};")
        items = self.made("List<int>", 2)
        a, b = self.inside_block([i], depth)
        c = self.expr("boolean", 1)
        return ([f"auto {q} = new ArrayDeque<int>({items[0]});", f"while (int {n} = {q}.poll()) {{"] + a + [f"    if ({c[0]} && {n} > 3) {q}.add({n} / 2);", "}"],
                [f"{q} = new ArrayDeque<>({items[1]});", f"while (!{q}.isEmpty()) {{", f"    {n} = {q}.poll();"] + b + [f"    if ({c[1]} && {n} > 3) {q}.add({n} / 2);", "}"])

    def inside_block(self, more, depth):
        self.scopes.append(more)
        out = self.block(self.r.randint(1, 2), depth - 1)
        self.scopes.pop()
        return out

    def struct(self):
        """A struct is copied when it is assigned; the Java class has to do so itself."""
        r, e = self.r, self.expr
        names = self.names("S", True)
        arrays = self.names("S[]")
        if not arrays or self.chance(0.2):
            items = [e("S", 1) for _ in range(3)]
            v = self.add("S[]")
            self.scopes[-1].append(v)
            return [f"S[] {v[0]} = {{{', '.join(a for a, _ in items)}}};"], [f"{v[0]} = new S[] {{{', '.join(b for _, b in items)}}};"]
        a = r.choice(arrays)
        if not names:
            return self.declare("S", e("S", 2))[1:]
        n, i, j, x = r.choice(names), self.index(1), self.index(1), e("int", 2)
        out = self.pick(
            lambda: pair(f"{a}[$0] = {n};", f"{a}[$0] = {n}.copy();", i),
            lambda: pair(f"{a}[$0] = {a}[$1];", f"{a}[$0] = {a}[$1].copy();", i, j),
            lambda: pair(f"{n} = {a}[$0];", f"{n} = {a}[$0].copy();", i),
            lambda: pair(f"{a}[$0].x += $1;", f"{a}[$0].x += $1;", i, x),
            lambda: pair(f"{n}.y = $0;", f"{n}.y = $0;", x),
            lambda: pair(f"{a}[$0].grow($1);", f"{a}[$0].grow($1);", i, x),
            lambda: pair(f"{n}.grow($0);", f"{n}.grow($0);", x),
            lambda: pair(f"for (auto& q : {a}) q.grow(2);", f"for (S q : {a}) q.grow(2);"),
            lambda: pair(f"for (auto q : {a}) q.grow(2);", f"for (S q : {a}) q.copy().grow(2);"),
            lambda: pair(f"grown({n});", f"{n}.grow(1);"),
            lambda: pair(f"grown({a}[$0]);", f"{a}[$0].grow(1);", i),
            lambda: pair(f"show({n}.grow(3));", f"show({n}.grow(3));"),
        )
        return [out[0], f"show({n});", f"show({a}[0]);", f"show({a}[1]);"], [out[1], f"show({n});", f"show({a}[0]);", f"show({a}[1]);"]

    def scene(self):
        """Something that takes several lines."""
        return self.r.choice([self.memo, self.search, self.grid, self.reference, self.nested_maps, self.struct_list, self.closure, self.big, self.boss, self.letters,
                              self.changing_text, self.sorting, self.map_of_lists, self.array_tools, self.numbers_from_text, self.decimals, self.shapes, self.tables])()

    def field(self, java, start):
        n = self.fresh(start)
        self.fields.append(f"static {java} {n};")
        return n

    def memo(self):
        r = self.r
        f, i, j = self.fresh("f"), self.fresh("i"), self.fresh("j")
        m = self.field("HashMap<List<Integer>, Long>", "m")
        first, op, step = self.without_traces("int", 1), r.choice("+-*^"), r.randint(1, 3)
        if self.chance(0.5):
            a = r.randint(0, 12)
            body = f"{i} <= 0 ? $0 : t({i}) {op} {f}({i} - 1) + {f}({i} - {step})"
            e, _ = pair(body, "", first)
            return ([f"memo (int) -> long {f} = {i} -> {e};", f"show({f}({a}));", f"show({f}({a} / 2) + {f}({a} + 1));"],
                    [f"{m} = new HashMap<>();", f"class M{f} {{ long {f}(int {i}) {{", f"    Long old = {m}.get(List.of({i})); if (old != null) return old;",
                     f"    long now = {body.replace('$0', first[1])}; {m}.put(List.of({i}), now); return now;", "} }", f"var c{f} = new M{f}();",
                     f"show(c{f}.{f}({a}));", f"show(c{f}.{f}({a} / 2) + c{f}.{f}({a} + 1));"])
        a, b = r.randint(0, 6), r.randint(0, 6)
        body = f"{i} <= 0 || {j} <= 0 ? $0 : {f}({i} - 1, {j}) {op} {f}({i}, {j} - {step}) + t({i} * {j})"
        e, _ = pair(body, "", first)
        return ([f"memo (int, int) -> long {f} = ({i}, {j}) -> {e};", f"show({f}({a}, {b}));", f"show({f}({b}, {a}));"],
                [f"{m} = new HashMap<>();", f"class M{f} {{ long {f}(int {i}, int {j}) {{", f"    Long old = {m}.get(List.of({i}, {j})); if (old != null) return old;",
                 f"    long now = {body.replace('$0', first[1])}; {m}.put(List.of({i}, {j}), now); return now;", "} }", f"var c{f} = new M{f}();",
                 f"show(c{f}.{f}({a}, {b}));", f"show(c{f}.{f}({b}, {a}));"])

    def search(self):
        r = self.r
        n = r.randint(2, 7)
        nodes = [[r.randrange(n) for _ in range(r.randint(0, 3))] for _ in range(n)]
        g, v = self.field("int[][]", "g"), self.fresh("v")
        rows = ", ".join("[" + ", ".join(map(str, x)) + "]" for x in nodes)
        java = f"{g} = new int[][] {{" + rows.replace("[", "{").replace("]", "}") + "};"
        end = r.randrange(n)
        if self.chance(0.5):
            return ([f"int[][] {g} = [{rows}];", f"auto {g}s = search(0, {v} -> {g}[t({v})]);", f"show({g}s);", f"show({g}s[{end}] ?? -1);", f"show({g}s.places());", f"show({g}s.size());"],
                    [java, f"var {g}s = search({g}, 0);", f"show({g}s);", f"show({g}s.getOrDefault({end}, -1));", f"show(new ArrayList<>({g}s.keySet()));", f"show({g}s.size());"])
        a, b = r.randint(1, 5), r.randint(0, 4)
        return ([f"int[][] {g} = [{rows}];", f"auto {g}s = search(0, {v} -> {g}[{v}], (a, b) -> (a * {a} + b * {b}) % 7);", f"for (int i < {n}) show({g}s[i] ?? -1);", f"show({g}s.size());"],
                [java, f"var {g}s = costs({g}, 0, {a}, {b});", f"for (int i = 0; i < {n}; i++) show({g}s.getOrDefault(i, -1L));", f"show({g}s.size());"])

    def grid(self):
        r = self.r
        g = self.field("String[]", "g")
        rows = ['"' + "".join(r.choice(".#ab") for _ in range(r.randint(1, 4))) + '"' for _ in range(r.randint(1, 4))]
        a, b, all_ = r.randint(0, len(rows)), r.randint(0, 3), self.chance(0.4)
        more = ", diagonal = true" if all_ else ""
        word = str(all_).lower()
        x = self.fresh("x")
        return ([f"String[] {g} = [{', '.join(rows)}];", f"for (Cell c : around({g}, new Cell({a}, {b}){more})) show(c + \"\" + {g}[c]);",
                 f"show(around({g}, new Cell({a}, {b}){more}).filter({x} -> {g}[{x}] != '#').map({x} -> t({x}.row * 10 + {x}.column)).sum());", f"show(inside({g}, new Cell({a}, {b})));"],
                [f"{g} = new String[] {{{', '.join(rows)}}};", f"for (int[] c : around({g}, {a}, {b}, {word})) show(\"(\" + c[0] + \", \" + c[1] + \")\" + {g}[c[0]].charAt(c[1]));",
                 f"show(around({g}, {a}, {b}, {word}).stream().filter(c -> {g}[c[0]].charAt(c[1]) != '#').mapToInt(c -> t(c[0] * 10 + c[1])).sum());",
                 f"show({a} < {g}.length && {b} < {g}[{a}].length());"])

    def reference(self):
        lists, arrays, maps = self.names("List<int>"), self.names("int[]"), self.names("Map<String, int>")
        r, n, x, y = self.r, self.fresh("ref"), self.expr("int", 2), self.without_traces("int", 1)
        if maps and self.chance(0.4):
            m, key = r.choice(maps), self.expr("String", 1)
            return ([f"auto& {n} = {m}[{key[0]}];", f"{n} += {y[0]};", f"{n}++;", f"show({m});"],
                    [f"String {n} = {key[1]};", f"{m}.put({n}, {m}.getOrDefault({n}, 0) + {y[1]});", f"{m}.put({n}, {m}.getOrDefault({n}, 0) + 1);", f"show({m});"])
        if arrays and self.chance(0.5):
            a, i = r.choice(arrays), self.index(1)
            return ([f"int& {n} = {a}[{i[0]}];", f"{n} = {x[0]};", f"{n} .= max({y[0]});", f"show({n});", f"show({a});"],
                    [f"int {n} = {i[1]};", f"check({a}, {n});", f"{{ int now = {x[1]}; {a}[{n}] = now; }}", f"{a}[{n}] = Math.max({a}[{n}], {y[1]});", f"show({a}[{n}]);", f"show({a});"])
        if lists:
            a, i = r.choice(lists), self.index(1)
            return ([f"auto& {n} = {a}[{i[0]}];", f"{n} += {y[0]};", f"{n} *= 2;", f"show({a});"],
                    [f"int {n} = {i[1]};", f"{a}.set({n}, {a}.get({n}) + {y[1]});", f"{a}.set({n}, {a}.get({n}) * 2);", f"show({a});"])
        return [], []

    def nested_maps(self):
        m = self.field("Map<String, Map<Integer, Integer>>", "m")
        out = [f"Map<String, Map<int, int>> {m} = [];"], [f"{m} = new LinkedHashMap<>();"]
        for _ in range(self.r.randint(1, 4)):
            a, b, c = self.expr("String", 1), self.index(1), self.expr("int", 2)
            op = self.r.choice(["=", "+=", "-="])
            out[0].append(f"{m}[{a[0]}][{b[0]}] {op} {c[0]};")
            now = {"=": "value", "+=": "inner.getOrDefault(key, 0) + value", "-=": "inner.getOrDefault(key, 0) - value"}[op]
            out[1].append(f"{{ String outer = {a[1]}; int key = {b[1]}; int value = {c[1]}; var inner = {m}.computeIfAbsent(outer, k -> new LinkedHashMap<>()); inner.put(key, {now}); }}")
        for texts in out:
            texts.append(f"show({m});")
        return out

    def struct_list(self):
        r, e = self.r, self.expr
        n, k = self.field("List<S>", "l"), self.fresh("k")
        items = [e("S", 2) for _ in range(r.randint(1, 4))]
        x, i = e("int", 2), self.index(1)
        out = [f"List<S> {n} = [{', '.join(a for a, _ in items)}];"], [f"{n} = Main.<S>listOf({', '.join(b for _, b in items)});"]
        for _ in range(r.randint(1, 4)):
            a, b = self.pick(
                lambda: pair(f"{n}[$0].x += $1;", f"{n}.get($0).x += $1;", i, x),
                lambda: pair(f"{n}[$0].grow($1);", f"{n}.get($0).grow($1);", i, x),
                lambda: pair(f"{{ auto {k} = {n}[$0]; {k}.y = 9; show({k}); }}", f"{{ S {k} = {n}.get($0).copy(); {k}.y = 9; show({k}); }}", i),
                lambda: (f"for (auto& q : {n}) q.x *= 3;", f"for (S q : {n}) q.x *= 3;"),
                lambda: (f"for (auto q : {n}) q.x *= 3;", ""),
                lambda: (f"{n}.sort(q -> [q.x % 3, q.y]);", f"{n}.sort(Comparator.<S>comparingInt(q -> q.x % 3).thenComparing(q -> q.y));"),
                lambda: (f"{n}.add({n}[0]);", f"{n}.add({n}.get(0).copy());"),
                lambda: (f"{n}.reverse();", f"Collections.reverse({n});"),
                lambda: (f"show({n}.map(q -> q.grow(1)).sum());", f"show({n}.stream().mapToInt(q -> q.copy().grow(1)).sum());"),
                lambda: pair(f"show({n}.contains($0));", f"{{ S q = $0; show({n}.stream().anyMatch(o -> o.same(q))); }}", e("S", 1)),
            )
            out[0].append(a)
            out[1].append(b)
        for texts in out:
            texts.append(f"show({n});")
        return out

    def closure(self):
        c, f, fs = self.field("int", "c"), self.fresh("f"), self.fresh("fs")
        x, n = self.expr("int", 2), self.r.randint(1, 3)
        q = self.fresh("q")
        return ([f"int {c} = {x[0]};", f"() -> int {f} = () -> ++{c};", f"{f}();", f"show({f}() + {c});", f"{c} = 5;", f"show({f}());",
                 f"auto {fs} = new ArrayList<(int) -> int>();", f"for (int {q} < {n}) {fs}.add(z -> z * 10 + {q});", f"for (auto g : {fs}) show(g(t({n})));"],
                [f"{c} = {x[1]};", f"IntSupplier {f} = () -> ++{c};", f"{f}.getAsInt();", f"show({f}.getAsInt() + {c});", f"{c} = 5;", f"show({f}.getAsInt());",
                 f"for (int {q} = 0; {q} < {n}; {q}++) show(t({n}) * 10 + {q});"])

    def big(self):
        a, b = self.field("java.math.BigInteger", "b"), self.field("java.math.BigInteger", "b")
        x, y, z = self.expr("long", 2), self.expr("long", 2), self.r.randint(0, 9)
        op, name = self.r.choice([("+", "add"), ("-", "subtract"), ("*", "multiply")])
        cut = self.r.randint(0, 70)
        return ([f"bigint {a} = {x[0]}, {b} = {y[0]};", f"{a} = {a} * {a} {op} {b};", f"show({a});", f"show({a} / 7 + {a} % 1000);", f"show({a} < {b});", f"show({b}.pow({z}));", f"show({a} << {cut});", f"show({a} >> {cut});", f"if ({b} != 0) show({a} / {b});"],
                [f"{a} = java.math.BigInteger.valueOf({x[1]}); {b} = java.math.BigInteger.valueOf({y[1]});", f"{a} = {a}.multiply({a}).{name}({b});", f"show({a});",
                 f"show({a}.divide(big(7)).add({a}.remainder(big(1000))));", f"show({a}.compareTo({b}) < 0);", f"show({b}.pow({z}));", f"show({a}.shiftLeft({cut}));", f"show({a}.shiftRight({cut}));", f"if ({b}.signum() != 0) show({a}.divide({b}));"])

    def boss(self):
        a, x, y = self.field("N", "n"), self.expr("int", 2), self.expr("int", 2)
        out = [f"N {a} = new N($0);"], [f"{a} = new N($0);"]
        for _ in range(self.r.randint(2, 5)):
            e, j = self.pick(
                lambda: (f"{a}.next ??= new N($1);", f"if ({a}.next == null) {a}.next = new N($1);"),
                lambda: (f"{a}.next?.value = $1;", f"if ({a}.next != null) {a}.next.value = $1;"),
                lambda: (f"show({a}.next?.value);", f"show({a}.next == null ? null : {a}.next.value);"),
                lambda: (f"show({a}.next?.next?.value ?? t(4));", f"show({a}.next == null || {a}.next.next == null ? t(4) : {a}.next.next.value);"),
                lambda: (f"{a}.next = new N($1, {a});", f"{a}.next = new N($1, {a});"),
                lambda: (f"{a}.next?.add($1);", f"if ({a}.next != null) {a}.next.add($1);"),
                lambda: (f"show({a}.next?.add($1));", f"show({a}.next == null ? null : {a}.next.add($1));"),
                lambda: (f"{a}.value .= max($1);", f"{a}.value = Math.max({a}.value, $1);"),
                lambda: (f"{a}.next?.value += 3;", f"if ({a}.next != null) {a}.next.value += 3;"),
            )
            out[0].append(e)
            out[1].append(j)
        eer, java = pair("\n".join(out[0]), "\n".join(out[1]), x, y)
        return eer.split("\n") + [f"show({a}.value);"], java.split("\n") + [f"show({a}.value);"]

    def letters(self):
        c, x, y = self.fresh("c"), self.expr("String", 3), self.field("int", "n")
        return ([f"int {y} = 0;", f"for (char {c} : {x[0]}) {{", f"    if ({c}.isLetter()) {y}++;", f"    else if ({c}.isDigit()) {y} += {c} - '0';", f"    if ({c} == any('a', 'b', ' ')) continue;", f"    show({c}.toUpperCase() + \"\" + ({c} + 1));", "}", f"show({y});"],
                [f"{y} = 0;", f"for (char {c} : ({x[1]}).toCharArray()) {{", f"    if (Character.isLetter({c})) {y}++;", f"    else if (Character.isDigit({c})) {y} += {c} - '0';", f"    if ({c} == 'a' || {c} == 'b' || {c} == ' ') continue;",
                 f"    show(Character.toUpperCase({c}) + \"\" + ({c} + 1));", "}", f"show({y});"])

    def changing_text(self):
        r, n = self.r, self.field("StringBuilder", "w")
        x = self.expr("String", 2)
        out = [f"string {n} = {x[0]};"], [f"{n} = new StringBuilder({x[1]});"]
        copy = self.fresh("w")
        for _ in range(r.randint(3, 7)):
            more, small = self.expr(r.choice(["String", "int", "double", "boolean"]), 2), self.literal("int")
            i, j = r.randint(0, 4), r.randint(0, 6)
            a, b = self.pick(
                lambda: pair(f"{n} += $0;", f"{n}.append($0);", more),
                lambda: pair(f"{n}.append($0);", f"{n}.append($0);", more),
                lambda: pair(f"{n}.insert({i}, $0);", f"{n}.insert({i}, $0);", more),
                lambda: (f"{n}[{i}] = 'q';", f"{n}.setCharAt({i}, 'q');"),
                lambda: (f"{n}.delete({i}, {j});", f"{n}.delete({i}, {j});"),
                lambda: (f"{n}.deleteCharAt({i});", f"{n}.deleteCharAt({i});"),
                lambda: (f"{n}.reverse();", f"{n}.reverse();"),
                lambda: (f"{n}.setLength({j});", f"{n}.setLength({j});"),
                lambda: (f"{{ string {copy} = {n}; {copy} += \"!\"; show({copy}); }}", f"{{ var {copy} = new StringBuilder({n}); {copy}.append(\"!\"); show({copy}); }}"),
                lambda: (f"show({n}.indexOf(\"a\") + {n}.length());", f"show({n}.indexOf(\"a\") + {n}.length());"),
                lambda: (f"{n} .= trim();", f"{n} = new StringBuilder({n}.toString().trim());"),
                lambda: (f"{n} .= replace(\"l\", \"LL\");", f"{n} = new StringBuilder({n}.toString().replace(\"l\", \"LL\"));"),
                lambda: (f"show({n}.sorted());", f"show(sortedLetters({n}.toString()));"),
                lambda: (f"show({n}.count('a') + {n}.count(c -> c > 'm'));", f"show({n}.chars().filter(c -> c == 'a').count() + {n}.chars().filter(c -> c > 'm').count());"),
                lambda: (f"show({n}.toInt(-5));", f"show(toNumber({n}.toString(), -5));"),
            )
            out[0].append(a)
            out[1].append(b)
        for texts in out:
            texts.append(f"show({n});")
        return out

    def sorting(self):
        r, n = self.r, self.field("List<P>", "l")
        items = [self.expr("P", 2) for _ in range(r.randint(2, 6))]
        out = [f"List<P> {n} = [{', '.join(a for a, _ in items)}];"], [f"{n} = Main.<P>listOf({', '.join(b for _, b in items)});"]
        keys = [("pp.x", "Comparator.<P>comparingInt(pp -> pp.x())"), ("-pp.x", "Comparator.<P>comparingInt(pp -> -pp.x())"), ("pp.s", "Comparator.<P, String>comparing(pp -> pp.s())"),
                ("pp.s.length()", "Comparator.<P>comparingInt(pp -> pp.s().length())"), ("pp.x % 2 == 0", "Comparator.<P, Boolean>comparing(pp -> pp.x() % 2 == 0)"),
                ("pp.x / 2.0", "Comparator.<P>comparingDouble(pp -> pp.x() / 2.0)")]
        for _ in range(r.randint(1, 3)):
            some = r.sample(keys, r.randint(1, 3))
            key = "[" + ", ".join(a for a, _ in some) + "]" if len(some) > 1 else some[0][0]
            order = some[0][1] + "".join(f".thenComparing({b})" for _, b in some[1:])
            q = self.fresh("q")
            a, b = self.pick(
                lambda: (f"{n}.sort(pp -> {key});", f"{n}.sort({order});"),
                lambda: (f"sort({n}, descending(pp -> {key}));", f"{n}.sort(({order}).reversed());"),
                lambda: (f"show({n}.sorted(pp -> {key}));", f"show({n}.stream().sorted({order}).toList());"),
                lambda: (f"{{ var {q} = new PriorityQueue<P>(pp -> {key}); {q}.addAll({n}); while (!{q}.isEmpty()) show({q}.poll()); }}",
                         f"{{ var {q} = new PriorityQueue<P>({order}); {q}.addAll({n}); while (!{q}.isEmpty()) show({q}.poll()); }}"),
                lambda: (f"{{ var {q} = new TreeSet<P>(pp -> {key}); {q}.addAll({n}); show({q}); show({q}.floor({n}[0])); show({q}.higher({n}[0])); }}",
                         f"{{ var {q} = new TreeSet<P>({order}); {q}.addAll({n}); show({q}); show({q}.floor({n}.get(0))); show({q}.higher({n}.get(0))); }}"),
                lambda: (f"show(max({n}, pp -> {some[0][0]}));", f"show({n}.stream().reduce((a, b) -> {some[0][1]}.compare(b, a) > 0 ? b : a).get());"),
                lambda: (f"show(min({n}, pp -> {some[0][0]}));", f"show({n}.stream().reduce((a, b) -> {some[0][1]}.compare(b, a) < 0 ? b : a).get());"),
            )
            out[0].append(a)
            out[1].append(b)
        for texts in out:
            texts.append(f"show({n});")
        return out

    def map_of_lists(self):
        r, n = self.r, self.fresh("m")
        kind, java, made = r.choice([("List<int>", "List<Integer>", "ArrayList"), ("Set<int>", "Set<Integer>", "LinkedHashSet")])
        outer = r.choice(["LinkedHashMap", "TreeMap"])
        self.fields.append(f"static Map<String, {java}> {n};")
        out = [f"Map<String, {kind}> {n} = new {outer}<>();"], [f"{n} = new {outer}<>();"]
        for _ in range(r.randint(1, 5)):
            key, x = self.expr("String", 1), self.expr("int", 2)
            a, b = self.pick(
                lambda: pair(f"{n}[$0].add($1);", f"{{ String key = $0; int x = $1; {n}.computeIfAbsent(key, k -> new {made}<>()).add(x); }}", key, x),
                lambda: pair(f"{n}[$0].add($1);", f"{{ String key = $0; int x = $1; {n}.computeIfAbsent(key, k -> new {made}<>()).add(x); }}", key, x),
                lambda: pair(f"show({n}[$0]);", f"show({n}.get($0));", key),
                lambda: pair(f"show({n}[$0]?.size() ?? t(3));", f"{{ var old = {n}.get($0); show(old == null ? t(3) : old.size()); }}", key),
                lambda: (f"for (String k, {kind} v : {n}) show(k + v.size());", f"for (var e : {n}.entrySet()) show(e.getKey() + e.getValue().size());"),
                lambda: pair(f"{n}.remove($0);", f"{n}.remove($0);", key),
            )
            out[0].append(a)
            out[1].append(b)
        for texts in out:
            texts.append(f"show({n});")
        return out

    def array_tools(self):
        r, n = self.r, self.field("int[]", "a")
        items = [self.expr("int", 2) for _ in range(r.randint(1, 6))]
        out = [f"int[] {n} = [{', '.join(a for a, _ in items)}];"], [f"{n} = new int[] {{{', '.join(b for _, b in items)}}};"]
        for _ in range(r.randint(2, 6)):
            x, i, j = self.expr("int", 2), r.randint(0, 3), r.randint(0, 5)
            a, b = self.pick(
                lambda: (f"{n}.rotate({j - 2});", f"rotate({n}, {j - 2});"),
                lambda: (f"show({n}.resized({j}));", f"show(Arrays.copyOf({n}, {j}));"),
                lambda: (f"show({n}.slice({i}, {i + 1}));", f"check({n}, {i}); show(Arrays.copyOfRange({n}, {i}, {i + 1}));"),
                lambda: (f"{n}.swap(0, {i});", f"{{ int old = {n}[0]; {n}[0] = {n}[{i}]; {n}[{i}] = old; }}"),
                lambda: (f"{n}.fill(q -> q * {j});", f"Arrays.setAll({n}, q -> q * {j});"),
                lambda: pair(f"show({n}.indexOf($0));", f"show(listOf({n}).indexOf($0));", x),
                lambda: pair(f"show({n}.count($0));", f"{{ int x = $0; show(Arrays.stream({n}).filter(y -> y == x).count()); }}", x),
                lambda: (f"show(hash({n}));", f"show(Arrays.hashCode({n}));"),
                lambda: (f"show({n}.groupBy(q -> q % 3));", f"show(Arrays.stream({n}).boxed().collect(Collectors.groupingBy(q -> q % 3, LinkedHashMap::new, Collectors.toList())));"),
                lambda: (f"sort({n}, 0, {i});", f"Arrays.sort({n}, 0, {i});"),
                lambda: (f"show({n}.sorted(q -> [q % 3, -q]));", f"show(Arrays.stream({n}).boxed().sorted(Comparator.<Integer>comparingInt(q -> q % 3).thenComparing(Comparator.reverseOrder())).toList());"),
                lambda: (f"for (int q, auto& v : {n}) v += q * {j};", f"for (int q = 0; q < {n}.length; q++) {n}[q] += q * {j};"),
                lambda: (f"show({n}.sum() + {n}.max() - {n}.min());", f"show(Arrays.stream({n}).asLongStream().sum() + Arrays.stream({n}).max().getAsInt() - Arrays.stream({n}).min().getAsInt());"),
                lambda: (f"show({n}.distinct().join(\" \"));", f"show(Arrays.stream({n}).distinct().mapToObj(String::valueOf).collect(Collectors.joining(\" \")));"),
            )
            out[0].append(a)
            out[1].append(b)
        for texts in out:
            texts.append(f"show({n});")
        return out

    def numbers_from_text(self):
        r = self.r
        text = "".join(r.choice("0123456789-+. ex") for _ in range(r.randint(0, 5)))
        x, y, base = self.expr("int", 2), self.expr("long", 2), r.choice([2, 8, 16, 36])
        fall = r.randint(-3, 3)
        return ([f'show("{text}".toInt({fall}));', f'show("{text}".toDouble({fall}));' if "x" not in text else "", f"show(({x[0]}).toString({base}));",
                 f"show(({y[0]}).toString({base}));", f"show(int.parse(({x[0]}).toString({base}), {base}));", f"show(({y[0]}).toString().toLong());"],
                [f'show(toNumber("{text}", {fall}));', f'show(toDouble("{text}", {fall}));' if "x" not in text else "", f"show(Integer.toString({x[1]}, {base}));",
                 f"show(Long.toString({y[1]}, {base}));", f"show(Integer.parseInt(Integer.toString({x[1]}, {base}), {base}));", f"show(Long.parseLong(Long.toString({y[1]})));"])

    def decimals(self):
        r = self.r
        a, b = self.field("java.math.BigDecimal", "d"), self.field("java.math.BigDecimal", "d")
        x = f"{r.randint(-999, 999)}.{r.randint(0, 999):0{r.randint(1, 4)}d}"
        y = f"{r.randint(-99, 99)}.{r.randint(1, 99)}"
        op, name = r.choice([("+", "add"), ("-", "subtract"), ("*", "multiply")])
        return ([f'decimal {a} = "{x}".toDecimal(), {b} = "{y}".toDecimal();', f"show({a} {op} {b});", f"show({a} < {b});", f"show({a} {op} 2);", f"{a} {op}= {b};", f"show({a});"],
                [f'{a} = new java.math.BigDecimal("{x}"); {b} = new java.math.BigDecimal("{y}");', f"show({a}.{name}({b}));", f"show({a}.compareTo({b}) < 0);",
                 f"show({a}.{name}(java.math.BigDecimal.valueOf(2)));", f"{a} = {a}.{name}({b});", f"show({a});"])

    def shapes(self):
        """Classes with parents, interfaces and type parameters, made in different ways."""
        x, y, text = self.expr("int", 2), self.expr("int", 2), self.expr("String", 2)
        n = self.field("Animal", "n")
        box = self.field("Box<Integer>", "b")
        words = self.field("Box<String>", "b")
        a, b = self.pick(
            lambda: pair(f"Animal {n} = new Dog($1, $0);", f"{n} = new Dog($1, $0);", x, text),
            lambda: pair(f"Animal {n} = new Puppy($0);", f"{n} = new Puppy($0);", x),
            lambda: pair(f"Animal {n} = new Animal($0);", f"{n} = new Animal($0);", text),
        )
        out = [a], [b]
        for first, second in (
            (f"show({n}.speak({y[0]}));", f"show({n}.speak({y[1]}));"),
            (f"show({n});", f"show({n});"),
            (f"if ({n} instanceof Dog d) show(d.age + d.name);", f"if ({n} instanceof Dog d) show(d.age + d.name);"),
            (f"show({n} instanceof Puppy);", f"show({n} instanceof Puppy);"),
            (f"auto {box} = new Box<int>({x[0]});", f"{box} = new Box<>({x[1]});"),
            (f"show({box}.change(v -> v / 2).value);", f"show({box}.change(v -> v / 2).value);"),
            (f"auto {words} = {box}.change(v -> v + \"?\");", f"{words} = {box}.change(v -> v + \"?\");"),
            (f"show({words});", f"show({words});"),
            (f"show({box}.larger({y[0]}));", f"show({box}.larger({y[1]}));"),
            (f"{box}.value += 2; {box}.value++;", f"{box}.value += 2; {box}.value++;"),
            (f"show({box}.value);", f"show({box}.value);"),
            ("show(Animal.made);", "show(Animal.made);"),
        ):
            if self.chance(0.7) or "auto" in first:
                out[0].append(first)
                out[1].append(second)
        return out

    def tables(self):
        r, n = self.r, self.field("int[][]", "g")
        h, w, v = r.randint(1, 4), r.randint(1, 4), r.randint(-2, 9)
        out = [f"auto {n} = new int[{h}][{w}]({v});"], [f"{n} = new int[{h}][{w}];", f"for (int[] row : {n}) Arrays.fill(row, {v});"]
        for _ in range(r.randint(2, 6)):
            x, i, j = self.expr("int", 2), r.randint(0, h), r.randrange(w)
            a, b = self.pick(
                lambda: pair(f"{n}[{i}][{j}] += $0;", f"{n}[{i}][{j}] += $0;", x),
                lambda: pair(f"{n}[{i}][{j}] = $0;", f"{n}[{i}][{j}] = $0;", x),
                lambda: pair(f"{n}[{i % h}][{j}] .= max($0);", f"{n}[{i % h}][{j}] = Math.max({n}[{i % h}][{j}], $0);", x),
                lambda: (f"for (int i < {h}) for (int j < {w}) {n}[i][j] += i * 3 - j;", f"for (int i = 0; i < {h}; i++) for (int j = 0; j < {w}; j++) {n}[i][j] += i * 3 - j;"),
                lambda: (f"for ({h} > int i >= 0) for (0 < int j < {w}) {n}[i][j] += {n}[i][j - 1];", f"for (int i = {h} - 1; i >= 0; i--) for (int j = 1; j < {w}; j++) {n}[i][j] += {n}[i][j - 1];"),
                lambda: (f"show({n}.map(row -> row.sum()));", f"show(Arrays.stream({n}).map(row -> Arrays.stream(row).asLongStream().sum()).toList());"),
                lambda: (f"{n}.fill({v});", f"for (int[] row : {n}) Arrays.fill(row, {v});"),
                lambda: (f"sort({n}, row -> row[0]);", f"Arrays.sort({n}, Comparator.comparingInt(row -> row[0]));"),
                lambda: (f"swap({n}[0], {n}[{h} - 1]);" if False else f"{n}.swap(0, {h - 1});", f"{{ int[] old = {n}[0]; {n}[0] = {n}[{h - 1}]; {n}[{h - 1}] = old; }}"),
            )
            out[0].append(a)
            out[1].append(b)
        for texts in out:
            texts.append(f"for (int[] row : {n}) show(row);")
        return out

    def program(self):
        r = self.r
        eer, java, calls = EER.strip().splitlines(), [], []
        for i in range(r.randint(18, 26)):
            self.scopes = [[("p", "int", True), ("text", "String", True)]]
            a, b = self.block(r.randint(4, 9), 2)
            eer += ["", f"void f{i}(int p, String text) {{"] + a + ["}"]
            java += ["", f"static void f{i}(int p0, String first) {{", "    p = p0; text = first;"] + b + ["}"]
            for _ in range(2):
                args = f"{self.literal('int')[0]}, {self.literal('String')[0]}"
                calls += [f"try {{ f{i}({args}); }} catch (Exception x) {{ show(\"ended\"); }}"]
        eer += ["", "void main() {"] + ["    " + c for c in calls] + ["}", ""]
        fields = ["static int p;", "static String text;"] + self.fields
        java = JAVA.strip().splitlines() + ["    " + x if x else "" for x in fields + java + ["", "public static void main(String[] args) {"] + ["    " + c for c in calls] + ["}"]] + ["}", ""]
        return "\n".join(eer), "\n".join(java)


def same_sum(a, op, x):
    return f"(int) sum(each {a} {op} each {a})", f"Math.toIntExact({a}.stream().mapToLong({x} -> {x} {op} {x}).sum())"


EER = """
record P(int x, String s) {}
struct S {
    int x, y;
    int grow(int by) { x += by; y -= by; return x; }
}

class N {
    int value;
    N? next;
    N(int value) { this.value = value; }
    N(int value, N next) { this.value = value; this.next = next; }
    int add(int x) { value += x; return value; }
}

class Animal {
    static int made = 0;
    String name;
    { made++; }
    Animal(String name) { this.name = name; show("animal" + name.length()); }
    String speak(int x) { return name + sound() + x; }
    String sound() { return "..."; }
    String toString() { return "Animal " + speak(1); }
}

class Dog extends Animal {
    int age = t(6);
    Dog(String name, int age) { super(name + "!"); this.age += age; }
    String sound() { return "wuff" + age; }
}

class Puppy extends Dog {
    Puppy(int age) { super("pup", age); }
    String speak(int x) { return "(" + super.speak(x - 1) + ")"; }
}

class Box<T extends Comparable<T>> {
    T value;
    Box(T value) { this.value = value; }
    <R extends Comparable<R>> Box<R> change((T) -> R f) { return new Box<>(f(value)); }
    boolean larger(T other) { return value.compareTo(other) > 0; }
    String toString() { return "Box(" + value + ")"; }
}

long trace = 7;
int lines = 0;

int t(int x) { trace = trace * 31 + x; return x; }
void show(Object o) {
    if (++lines < 3000) print(o, trace);
}
String cut(String s) { return s.length() > 40 ? s.substring(0, 40) : s; }
int? none(int x) { return null; }
int? some(int x) { return x; }
P? holder(int x) { return x % 2 == 0 ? new P(x, "h") : null; }
S bigger(S a, S b) { return a.x >= b.x ? a : b; }
void exchange(int& a, int& b) { int old = a; a = b; b = old; }
void grown(S& s) { s.grow(1); }
boolean isEven(int x) { return x % 2 == 0; }
boolean isSmall(int x) { return t(x) < 5; }
int toNumber(String s) { return s.toInt(-1); }
String showText(P p) { return p.s + p.x; }
int cases(0, String s) { return 5; }
int cases(int n, "a") { return n * 2; }
int cases(int n, String s) { return n + s.length(); }
"""

JAVA = """
import java.util.*;
import java.util.function.*;
import java.util.stream.*;

public class Main {
    record P(int x, String s) {}
    static class S {
        int x, y;
        S(int x, int y) { this.x = x; this.y = y; }
        int grow(int by) { x += by; y -= by; return x; }
        S copy() { return new S(x, y); }
        boolean same(S o) { return x == o.x && y == o.y; }
        public String toString() { return "S[x=" + x + ", y=" + y + "]"; }
    }

    static class N {
        int value;
        N next;
        N(int value) { this.value = value; }
        N(int value, N next) { this.value = value; this.next = next; }
        int add(int x) { value += x; return value; }
    }

    static class Animal {
        static int made = 0;
        String name;
        { made++; }
        Animal(String name) { this.name = name; show("animal" + name.length()); }
        String speak(int x) { return name + sound() + x; }
        String sound() { return "..."; }
        public String toString() { return "Animal " + speak(1); }
    }

    static class Dog extends Animal {
        int age = t(6);
        Dog(String name, int age) { super(name + "!"); this.age += age; }
        String sound() { return "wuff" + age; }
    }

    static class Puppy extends Dog {
        Puppy(int age) { super("pup", age); }
        String speak(int x) { return "(" + super.speak(x - 1) + ")"; }
    }

    static class Box<T extends Comparable<T>> {
        T value;
        Box(T value) { this.value = value; }
        <R extends Comparable<R>> Box<R> change(Function<T, R> f) { return new Box<>(f.apply(value)); }
        boolean larger(T other) { return value.compareTo(other) > 0; }
        public String toString() { return "Box(" + value + ")"; }
    }

    static long trace = 7;
    static int lines = 0;

    static int t(int x) { trace = trace * 31 + x; return x; }
    static void show(Object o) {
        if (++lines < 3000) System.out.println((o instanceof int[] a ? Arrays.toString(a) : o) + " " + trace);
    }
    static String cut(String s) { return s.length() > 40 ? s.substring(0, 40) : s; }
    static Integer none(int x) { return null; }
    static Integer some(int x) { return x; }
    static P holder(int x) { return x % 2 == 0 ? new P(x, "h") : null; }
    static S bigger(S a, S b) { return a.x >= b.x ? a.copy() : b.copy(); }
    static Integer plain(Integer x) { return x; }       // Java leaves out `sorted()` where it knows the order
    static boolean isEven(int x) { return x % 2 == 0; }
    static boolean isSmall(int x) { return t(x) < 5; }
    static int toNumber(String s) {
        try { return Integer.parseInt(s.trim()); } catch (NumberFormatException e) { return -1; }
    }
    static String showText(P p) { return p.s() + p.x(); }
    static int cases(int n, String s) { return n == 0 ? 5 : s.equals("a") ? n * 2 : n + s.length(); }
    static <T> T or(T a, Supplier<T> b) { return a != null ? a : b.get(); }
    static <A, B> B maybe(A a, Function<A, B> f) { return a == null ? null : f.apply(a); }
    static boolean differs(Object a, Object b) { return !a.equals(b); }
    // What they are compared with is worked out once, after the first value.
    interface Test { boolean test(int a, int b); }
    static boolean several(boolean all, Test test, IntSupplier other, IntSupplier... values) {
        int first = values[0].getAsInt(), with = other.getAsInt();
        for (int i = 0; i < values.length; i++) {
            if (test.test(i == 0 ? first : values[i].getAsInt(), with) != all) return !all;
        }
        return all;
    }
    static String sortedLetters(String text) { char[] all = text.toCharArray(); Arrays.sort(all); return new String(all); }
    static int toNumber(String text, int other) { try { return Integer.parseInt(text.trim()); } catch (NumberFormatException e) { return other; } }
    static double toDouble(String text, int other) { try { return Double.parseDouble(text.trim()); } catch (NumberFormatException e) { return other; } }
    static List<Integer> listOf(int[] a) { return Arrays.stream(a).boxed().toList(); }
    static void rotate(int[] a, int by) {
        List<Integer> all = new ArrayList<>(listOf(a));
        Collections.rotate(all, by);
        for (int i = 0; i < a.length; i++) a[i] = all.get(i);
    }
    static java.math.BigInteger big(long x) { return java.math.BigInteger.valueOf(x); }
    static Map<Integer, Integer> search(int[][] next, int start) {
        Map<Integer, Integer> found = new LinkedHashMap<>();
        found.put(start, 0);
        var queue = new ArrayDeque<Integer>(List.of(start));
        while (!queue.isEmpty()) {
            int at = queue.poll();
            for (int to : next[t(at)]) if (found.putIfAbsent(to, found.get(at) + 1) == null) queue.add(to);
        }
        return found;
    }
    static Map<Integer, Long> costs(int[][] next, int start, int a, int b) {
        Map<Integer, Long> found = new HashMap<>();
        found.put(start, 0L);
        for (int round = 0; round < next.length; round++) {
            for (int v = 0; v < next.length; v++) {
                if (found.containsKey(v)) for (int to : next[v]) found.merge(to, found.get(v) + (v * a + to * b) % 7, Math::min);
            }
        }
        return found;
    }
    static List<int[]> around(String[] grid, int r, int c, boolean all) {
        List<int[]> found = new ArrayList<>();
        for (int i = r - 1; i <= r + 1; i++) {
            for (int j = c - 1; j <= c + 1; j++) {
                boolean fits = all ? i != r || j != c : Math.abs(i - r) + Math.abs(j - c) == 1;
                if (fits && i >= 0 && i < grid.length && j >= 0 && j < grid[i].length()) found.add(new int[] {i, j});
            }
        }
        return found;
    }
    static boolean near(double a, double b, double by) { return a == b || Math.abs(a - b) <= by; }
    static String joined(List<?> list) { return list.stream().map(String::valueOf).collect(Collectors.joining("-")); }
    static void check(int[] a, int i) { int x = a[i]; }
    static void reverse(int[] a) { for (int i = 0, j = a.length - 1; i < j; i++, j--) { int x = a[i]; a[i] = a[j]; a[j] = x; } }
    @SafeVarargs static <T> List<T> listOf(T... items) { return new ArrayList<>(Arrays.asList(items)); }
    @SuppressWarnings("unchecked") static <T> Map<String, T> mapOf(Object... items) {
        Map<String, T> made = new LinkedHashMap<>();
        for (int i = 0; i < items.length; i += 2) made.put((String) items[i], (T) items[i + 1]);
        return made;
    }

"""


def make(seed, name="Main"):
    """The program in Eer, and in Java as the class `name`."""
    eer, java = Maker(seed).program()
    return eer, java.replace("Main", name)


if __name__ == "__main__":
    import sys
    print(make(int(sys.argv[1]))[sys.argv[2:] == ["java"]])

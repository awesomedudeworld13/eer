"""Writes random Java programs that print what they calculate. See README.md."""
import random

NUMBERS = ["int", "long", "double", "byte", "short", "char", "float"]
TYPES = ["int"] * 6 + ["long"] * 3 + ["double"] * 3 + ["boolean"] * 2 + ["String"] * 4 + ["char", "byte", "short", "float"]
BOXES = {"int": "Integer", "long": "Long", "double": "Double", "boolean": "Boolean", "char": "Character",
         "byte": "Byte", "short": "Short", "float": "Float", "String": "String"}
INTS = ["0", "1", "-1", "2", "3", "7", "10", "31", "32", "33", "63", "64", "100", "127", "128", "-128", "255", "256", "32767",
        "-32768", "65535", "65536", "1000003", "Integer.MAX_VALUE", "Integer.MIN_VALUE", "0x55555555", "-7", "-10"]
LONGS = ["0L", "1L", "-1L", "2L", "10L", "63L", "64L", "-7L", "4294967296L", "2147483648L", "-2147483649L",
         "Long.MAX_VALUE", "Long.MIN_VALUE", "123456789012L", "0xFFL"]
DOUBLES = ["0.0", "-0.0", "1.0", "0.5", "-1.5", "2.5", "0.1", "1e10", "1e-5", "1e300", "-1e300", "3.7", "100.0", "1e7", "0.001",
           "Double.NaN", "Double.POSITIVE_INFINITY", "Double.MIN_VALUE", "Double.MAX_VALUE", "1234567.875", "1e21", "2147483648.0"]
FLOATS = ["0f", "1f", "0.1f", "-2.5f", "1e10f", "3.3f", "16777217f", "Float.MAX_VALUE", "1e-3f"]
TEXTS = ['""', '"a"', '"abc"', '"Hello, World"', '" x "', '"12"', '"-7"', '"aXbXc"', '"zz"', '"a,b,,c,"', '"\\t"', '"\\u00e9\\u4e2d"',
         '"0"', '"null"', '"ABC"', '"%d"', '"\\\\"', '"1.5"']
CHARS = ["'a'", "'z'", "'0'", "'A'", "' '", "'\\n'", "'\\uffff'", "'\\0'", "'x'"]


class Maker:
    def __init__(self, seed, name):
        self.r = random.Random(seed)
        self.name = name
        self.count = 0
        self.functions = []                                   # (name, result, parameters)
        self.scopes = []                                      # lists of (name, type, can change)
        self.in_lambda = 0
        self.loops = 0

    # Variables

    def fresh(self, start="v"):
        self.count += 1
        return f"{start}{self.count}"

    def vars(self, ty, changing=False):
        return [n for s in self.scopes for n, t, c in s
                if t == ty and (c or not changing) and not (self.in_lambda and c)]

    def add(self, name, ty, changes=True):
        self.scopes[-1].append((name, ty, changes))

    # Values

    def pick(self, *choices):
        return self.r.choice(choices)

    def chance(self, p):
        return self.r.random() < p

    def literal(self, ty):
        r = self.r
        if ty == "int":
            return r.choice(INTS) if r.random() < 0.7 else str(r.randint(-1000, 1000))
        if ty == "long":
            return r.choice(LONGS) if r.random() < 0.7 else f"{r.randint(-10**13, 10**13)}L"
        if ty == "double":
            return r.choice(DOUBLES) if r.random() < 0.7 else repr(round(r.uniform(-1000, 1000), 3))
        if ty == "float":
            return r.choice(FLOATS)
        if ty == "boolean":
            return r.choice(["true", "false"])
        if ty == "char":
            return r.choice(CHARS)
        if ty == "byte":
            return f"(byte) {r.randint(-200, 200)}"
        if ty == "short":
            return f"(short) {r.randint(-40000, 40000)}"
        return r.choice(TEXTS)

    def leaf(self, ty):
        names = self.vars(ty)
        return self.r.choice(names) if names and self.chance(0.75) else self.literal(ty)

    def expr(self, ty, depth):
        if depth <= 0 or self.chance(0.12):
            return self.leaf(ty)
        d = depth - 1
        if self.chance(0.07):
            return f"({self.expr('boolean', d)} ? {self.expr(ty, d)} : {self.expr(ty, d)})"
        if self.chance(0.08):
            calls = [f for f in self.functions if f[1] == ty]
            if calls:
                name, _, params = self.r.choice(calls)
                return f"{name}({', '.join(self.expr(p, d - 1) for p in params)})"
        if self.chance(0.05):
            arrays = self.vars(ty + "[]")
            if arrays:
                return f"{self.r.choice(arrays)}[{self.index(d)}]"
        if self.chance(0.05) and not self.in_lambda:
            names = self.vars(ty, True)
            if names:
                return f"({self.r.choice(names)} = {self.expr(ty, d)})"
        if self.chance(0.05):
            lists = self.vars(f"List<{BOXES[ty]}>")
            if lists:
                n = self.r.choice(lists)
                return f"(({ty}) " + self.pick(f"{n}.get({self.index(d)})", f"{n}.get(0)", f"{n}.get({n}.size() - 1)") + ")"
        if self.chance(0.05):
            maps = self.vars(f"Map<String, {BOXES[ty]}>")
            if maps:
                n = self.r.choice(maps)
                return f"(({ty}) {n}.getOrDefault({self.expr('String', d)}, {self.expr(ty, d)}))"
        if self.chance(0.05):
            return self.switch_value(ty, d)
        if self.chance(0.04) and ty in ("int", "long", "double", "String", "boolean"):
            return self.called_lambda(ty, d)
        if self.chance(0.03):
            return f"(({ty}) {self.name}.<{BOXES[ty]}>same({self.expr(ty, d)}))"
        return getattr(self, "expr_" + ty)(d)

    def index(self, d):
        return self.pick(str(self.r.randint(0, 4)), f"{self.expr('int', d)} & 3", f"Math.floorMod({self.expr('int', d)}, 4)",
                         self.expr("int", d))

    def switch_value(self, ty, d):
        if self.chance(0.3):
            cases = self.r.sample(["RED", "GREEN", "BLUE"], 2)
            arms = " ".join(f"case {c} -> {self.expr(ty, d)};" for c in cases)
            return f"(switch ({self.color(d)}) {{ {arms} default -> {self.expr(ty, d)}; }})"
        if self.chance(0.4):
            labels = self.r.sample(TEXTS, 4)
            arms = " ".join(f"case {c} -> {self.expr(ty, d)};" for c in labels[:2])
            return f"(switch ({self.expr('String', d)}) {{ {arms} case {labels[2]}, {labels[3]} -> {self.expr(ty, d)}; default -> {self.expr(ty, d)}; }})"
        labels, k = self.r.sample(range(-3, 8), 4), self.fresh("k")
        return (f"(switch ({self.expr('int', d)} % 8) {{ case {labels[0]} -> {self.expr(ty, d)}; case {labels[1]}, {labels[2]} -> {{"
                f" {ty} {k} = {self.expr(ty, d)}; yield {k}; }} default -> {self.expr(ty, d)}; }})")

    def shape_switch(self, ty, d):
        c, n = self.fresh("c"), self.fresh("n")
        return (f"(switch ({self.shape(d)}) {{ case Circle {c} when {c}.r() > {self.literal('int')} -> {self.with_one(ty, d, c + '.r()', 'int')};"
                f" case Circle(int {c}) -> {self.with_one(ty, d, c, 'int')}; case Box(int {c}, long {n}) -> {self.with_one(ty, d, n, 'long')};"
                f" case Named {n} -> {self.with_one(ty, d, n + '.name()', 'String')}; }})")

    def with_one(self, ty, d, name, kind):
        """An expression that may use one more name."""
        self.scopes.append([(name, kind, False)])
        value = self.expr(ty, d)
        self.scopes.pop()
        return value

    def called_lambda(self, ty, d):
        self.in_lambda += 1
        self.scopes.append([])
        a = self.fresh("a")
        kind = self.pick("int", "long", "double", "String")
        self.add(a, kind, False)
        body = self.expr(ty, d)
        self.scopes.pop()
        self.in_lambda -= 1
        box = BOXES[kind]
        function = f"(Function<{box}, {BOXES[ty]}>) {a}x -> {{ {kind} {a} = {a}x; return {body}; }}"
        return f"(({ty}) ({function}).apply({self.expr(kind, d)}))"

    def color(self, d):
        return self.pick("Color.RED", "Color.BLUE", f"Color.values()[{self.expr('int', d)} & 1]", "Color.valueOf(\"GREEN\")")

    def shape(self, d):
        shapes = self.vars("Shape")
        if shapes and self.chance(0.5):
            return self.r.choice(shapes)
        return self.pick(f"shape(new Circle({self.expr('int', d)}))", f"shape(new Box({self.expr('int', d)}, {self.expr('long', d)}))",
                         f"shape(new Named({self.expr('String', d)}, Color.GREEN))")

    def small(self, d):
        """An operand of arithmetic that gets converted to int."""
        return self.expr(self.pick("int", "int", "int", "byte", "short", "char"), d)

    def expr_int(self, d):
        e, s = self.expr, self.small
        k = self.r.randrange(30)
        if k < 9:
            return f"({s(d)} {self.pick('+', '-', '*', '&', '|', '^')} {s(d)})"
        if k < 11:
            return f"({s(d)} {self.pick('/', '%')} {s(d)})"
        if k < 14:
            return f"({s(d)} {self.pick('<<', '>>', '>>>')} {self.expr(self.pick('int', 'long'), d)})"
        if k < 15:
            return f"({self.pick('- ', '~', '+ ')}{s(d)})" if self.chance(0.5) else f"(- {e('int', d)})"
        if k < 18:
            return f"((int) {e(self.pick('long', 'double', 'float', 'char', 'byte'), d)})"
        if k < 20:
            names = self.vars("int", True)
            if names and not self.in_lambda:
                n = self.r.choice(names)
                return self.pick(f"{n}++", f"++{n}", f"{n}--", f"({n} {self.pick('+', '-', '*', '/', '%')}= {e(self.pick('int', 'long', 'double'), d)})",
                                 f"({n} {self.pick('^', '<<', '>>>')}= {e(self.pick('int', 'long'), d)})")
            return f"({e('int', d)} + 1)"
        t = self.expr("String", d)
        return self.pick(
            f"Math.abs({e('int', d)})", f"Math.max({e('int', d)}, {e('int', d)})", f"Math.min({e('int', d)}, {e('int', d)})",
            f"Math.floorMod({e('int', d)}, {e('int', d)})", f"Math.floorDiv({e('int', d)}, {e('int', d)})",
            f"Integer.bitCount({e('int', d)})", f"Integer.numberOfTrailingZeros({e('int', d)})", f"Integer.reverse({e('int', d)})",
            f"Integer.rotateLeft({e('int', d)}, {e('int', d)})", f"Integer.highestOneBit({e('int', d)})", f"Integer.parseInt({t})",
            f"Integer.compare({e('int', d)}, {e('int', d)})", f"Long.compare({e('long', d)}, {e('long', d)})",
            f"Double.compare({e('double', d)}, {e('double', d)})", f"Math.addExact({e('int', d)}, {e('int', d)})",
            f"Math.multiplyExact({e('int', d)}, {e('int', d)})", f"Math.round({e('float', d)})", f"Integer.signum({e('int', d)})",
            f"{self.text(d)}.length()", f"{self.text(d)}.indexOf({t})", f"{self.text(d)}.lastIndexOf({e('char', d)})",
            f"{self.text(d)}.hashCode()", f"{self.text(d)}.compareTo({t})", f"{self.color(d)}.ordinal()", f"{self.color(d)}.next().weight",
            f"Objects.hash({e('int', d)}, {t}, {e('double', d)})", f"Double.hashCode({e('double', d)})", f"Long.hashCode({e('long', d)})",
            f"Boolean.hashCode({e('boolean', d)})", f"{self.shape(d)}.area()", f"{self.shape(d)}.hashCode()" if False else f"new Circle({e('int', d)}).hashCode()",
            f"Character.getNumericValue({e('char', d)})", f"Integer.divideUnsigned({e('int', d)}, {e('int', d)})",
            f"{self.animal(d)}.sound({e('int', d)})", f"{self.animal(d)}.legs", f"Arrays.hashCode(new int[] {{{e('int', d)}, {e('int', d)}}})")

    def animal(self, d):
        return self.pick(f"new Animal({self.expr('int', d)})", f"new Dog({self.expr('int', d)})", f"animal({self.expr('int', d)})")

    def text(self, d):
        t = self.expr("String", d)
        return t if t.replace("_", "").isalnum() or t.startswith('"') and t.count('"') == 2 and t.endswith('"') else f"({t})"

    def expr_long(self, d):
        e = self.expr
        k = self.r.randrange(20)
        if k < 7:
            a, b = e("long", d), e(self.pick("long", "int", "char", "byte"), d)
            if self.chance(0.5):
                a, b = b, a
            return f"({a} {self.pick('+', '-', '*', '&', '|', '^')} {b})"
        if k < 9:
            return f"({e('long', d)} {self.pick('/', '%')} {e(self.pick('long', 'int'), d)})"
        if k < 11:
            return f"({e('long', d)} {self.pick('<<', '>>', '>>>')} {e(self.pick('int', 'long'), d)})"
        if k < 14:
            return f"((long) {e(self.pick('int', 'double', 'float', 'char'), d)})"
        return self.pick(
            f"Math.abs({e('long', d)})", f"Math.max({e('long', d)}, {e('int', d)})", f"(-{e('long', d)})".replace("--", "- -"), f"(~{e('long', d)})",
            f"Math.round({e('double', d)})", f"Long.parseLong({e('String', d)})", f"Math.floorMod({e('long', d)}, {e('long', d)})",
            f"Long.rotateRight({e('long', d)}, {e('int', d)})", f"Long.reverse({e('long', d)})", f"Math.multiplyExact({e('long', d)}, {e('long', d)})",
            f"Double.doubleToLongBits({e('double', d)})", f"(Long.bitCount({e('long', d)}) * 1L)", f"Math.subtractExact({e('long', d)}, {e('long', d)})",
            f"Integer.toUnsignedLong({e('int', d)})", f"((long) {self.color(d)}.weight)")

    def expr_double(self, d):
        e = self.expr
        k = self.r.randrange(20)
        if k < 9:
            a, b = e("double", d), e(self.pick("double", "double", "int", "long", "float", "char"), d)
            if self.chance(0.5):
                a, b = b, a
            return f"({a} {self.pick('+', '-', '*', '/', '%')} {b})"
        if k < 12:
            return f"((double) {e(self.pick('int', 'long', 'float', 'char'), d)})"
        return self.pick(
            f"Math.abs({e('double', d)})", f"Math.sqrt({e('double', d)})", f"Math.floor({e('double', d)})", f"Math.ceil({e('double', d)})",
            f"Math.rint({e('double', d)})", f"Math.max({e('double', d)}, {e('double', d)})", f"Math.min({e('double', d)}, {e('double', d)})",
            f"Math.signum({e('double', d)})", f"(- {e('double', d)})", f"Double.parseDouble({e('String', d)})", f"Math.hypot(3, 4)",
            f"Double.longBitsToDouble({e('long', d)})", f"Math.ulp({e('double', d)})", f"(1 / {e('double', d)})")

    def expr_float(self, d):
        e = self.expr
        return self.pick(f"({e('float', d)} {self.pick('+', '-', '*', '/', '%')} {e(self.pick('float', 'int', 'long'), d)})",
                         f"((float) {e(self.pick('double', 'int', 'long'), d)})", f"Math.abs({e('float', d)})", f"Math.max({e('float', d)}, {e('float', d)})")

    def expr_boolean(self, d):
        e = self.expr
        k = self.r.randrange(20)
        if k < 8:
            return f"({e(self.r.choice(NUMBERS), d)} {self.pick('<', '<=', '>', '>=', '==', '!=')} {e(self.r.choice(NUMBERS), d)})"
        if k < 13:
            return f"({e('boolean', d)} {self.pick('&&', '||', '&', '|', '^', '==', '!=')} {e('boolean', d)})"
        if k < 15:
            return f"(!{e('boolean', d)})"
        t, x = self.text(d), self.fresh("c")
        return self.pick(
            f"{t}.equals({e('String', d)})", f"{t}.isEmpty()", f"{t}.startsWith({e('String', d)})", f"{t}.contains({e('String', d)})",
            f"{t}.endsWith({e('String', d)})", f"{t}.equalsIgnoreCase({e('String', d)})", f"Character.isDigit({e('char', d)})",
            f"Character.isLetter({e('char', d)})", f"Character.isWhitespace({e('char', d)})", f"Double.isNaN({e('double', d)})",
            f"Objects.equals({e('String', d)}, {e('String', d)})", f"{self.shape(d)}.equals({self.shape(d)})", f"({self.shape(d)} instanceof Circle {x} && {x}.r() > 0)",
            f"({self.animal(d)} instanceof Dog)", f"(any({e('int', d)}) instanceof Integer {x} && {x} > 3)", f"any({e('long', d)}).equals(any({e(self.pick('int', 'long'), d)}))",
            f"new int[] {{{e('int', d)}}}.equals(null)", f"List.of({e('int', d)}).equals(List.of({e('int', d)}))")

    def expr_char(self, d):
        e = self.expr
        return self.pick(f"((char) {e(self.pick('int', 'int', 'long', 'double', 'byte'), d)})", f"{self.text(d)}.charAt({self.index(d)})",
                         f"Character.toUpperCase({e('char', d)})", f"Character.toLowerCase({e('char', d)})",
                         f"((char) ({e('char', d)} {self.pick('+', '-')} {e('int', d)}))")

    def expr_byte(self, d):
        return f"((byte) {self.expr(self.pick('int', 'int', 'long', 'double', 'char', 'short'), d)})"

    def expr_short(self, d):
        return f"((short) {self.expr(self.pick('int', 'int', 'long', 'double', 'char', 'byte'), d)})"

    def expr_String(self, d):
        e = self.expr
        k = self.r.randrange(20)
        if k < 8:
            a, b = e("String", d), self.any(d)
            if self.chance(0.4):
                a, b = b, a
            return f"({a} + {b})" if self.chance(0.7) else f"({a} + {b} + {self.any(d)})"
        if k < 11:
            ty = self.r.choice(TYPES)
            return f"String.valueOf({e(ty, d)})"
        t, i = self.text(d), e("int", d)
        return "cut(" + self.pick(
            f"{t}.substring({self.index(d)})", f"{t}.substring({self.r.randint(0, 2)}, {self.r.randint(1, 4)})", f"{t}.replace({e('char', d)}, {e('char', d)})",
            f"{t}.replace({e('String', d)}, {e('String', d)})", f"{t}.repeat({self.r.randint(0, 3)})", f"{t}.trim()", f"{t}.strip()", f"{t}.toUpperCase()", f"{t}.toLowerCase()",
            f"{t}.concat({e('String', d)})", f"Integer.toString({i}, {self.r.randint(2, 36)})", f"Integer.toHexString({i})", f"Integer.toBinaryString({i})",
            f"Long.toHexString({e('long', d)})", f"Long.toString({e('long', d)}, 7)", f"Integer.toOctalString({i})", f"{t}.intern()",
            f"new StringBuilder({e('String', d)}).append({self.any(d)}).reverse().toString()",
            f"new StringBuilder({e('String', d)}).insert(0, {self.any(d)}).append({e('char', d)}).toString()",
            f"Arrays.toString({t}.split({self.pick(chr(34) + ',' + chr(34), chr(34) + 'X' + chr(34), chr(34) + chr(34))}))", f"Arrays.toString({t}.toCharArray())",
            f'String.format("%d|%5d|%-5d|%05d|%x|%,d", {i}, {i}, {i}, {i}, {i}, {e("long", d)})', f'String.format("%.2f|%8.3f|%e|%s", {e("double", d)}, {e("double", d)}, {e("double", d)}, {e("String", d)})',
            f'String.format("%5s|%-5s|%c|%b|%%", {e("String", d)}, {e("String", d)}, {e("char", d)}, {e("boolean", d)})',
            f'String.join("-", {e("String", d)}, {e("String", d)})', f"{self.color(d)}.toString()", f"{self.shape(d)}.toString()", f"{self.animal(d)}.toString()",
            f"{t}.chars().filter(Character::isLetter).count() + {e('String', d)}", f"{t}.formatted({i})", f"Integer.toUnsignedString({i})") + ")"

    def any(self, d):
        if self.chance(0.06):
            return self.pick("null + \"\"", self.shape(d), self.color(d))
        return self.expr(self.r.choice(TYPES), d)

    # Statements

    def block(self, n, depth):
        self.scopes.append([])
        out = []
        for _ in range(n):
            out += self.statement(depth)
        self.scopes.pop()
        return ["    " + line for line in out]

    def statement(self, depth):
        r, e = self.r, self.expr
        k = r.randrange(100)
        ty = r.choice(TYPES)
        if k < 24:
            value = self.shape_switch(ty, 2) if self.chance(0.15) else e(ty, 3)
            n = self.fresh()
            changes = self.chance(0.7)
            self.add(n, ty, changes)
            if ty in ("int", "long", "double", "String", "boolean") and self.chance(0.15) and changes is False:
                return [f"{BOXES[ty]} {n}b = {value};", f"final {ty} {n} = {n}b;"] if ty != "String" else [f"var {n} = {value};"]
            return [f"{'' if changes else 'final '}{ty} {n} = {value};"]
        if k < 36:
            names = self.vars(ty, True)
            if names:
                n = r.choice(names)
                if ty == "boolean":
                    return [f"{n} {self.pick('&=', '|=', '^=', '=')} {e(ty, 3)};"]
                if ty == "String":
                    return [f"{n} = cut({n} + {self.any(2)});"] if self.chance(0.6) else [f"{n} = {e(ty, 3)};"]
                if ty in ("double", "float"):
                    return [f"{n} {self.pick('+=', '-=', '*=', '/=', '%=')} {e(self.pick('int', 'double', 'long'), 3)};"]
                op = self.pick("+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<=", ">>=", ">>>=", "++", "--")
                if op in ("++", "--"):
                    return [f"{n}{op};"]
                value = e(self.pick("int", "int", "long", "double", "char") if op in ("+=", "-=", "*=", "/=", "%=") else self.pick("int", "long", "byte"), 3)
                return [f"{n} {op} {value};"]
        if k < 50 or depth <= 0:
            return [f"show({self.any(4)});"]
        if k < 60:
            out = [f"if ({e('boolean', 3)}) {{"] + self.block(r.randint(1, 3), depth - 1)
            if self.chance(0.5):
                out += ["} else {"] + self.block(r.randint(1, 3), depth - 1)
            return out + ["}"]
        if k < 68 and self.loops < 2:
            return self.loop(depth)
        if k < 76:
            return self.trial(depth)
        if k < 82:
            n = self.fresh("arr")
            ty = self.pick("int", "long", "double", "String", "char", "byte", "boolean")
            size = r.randint(3, 6)
            made = f"new {ty}[{size}]" if self.chance(0.4) else "{" + ", ".join(e(ty, 2) for _ in range(size)) + "}"
            out = [f"{ty}[] {n} = {made};"]
            self.add(n, ty + "[]", False)
            for _ in range(r.randint(1, 3)):
                out.append(f"{n}[{self.index(2)}] {self.pick('=', '+=') if ty == 'String' else self.pick('=', '|=') if ty == 'boolean' else self.pick('=', '+=', '*=', '-=')} {e(ty, 2)};")
            if ty not in ("boolean",) and self.chance(0.5):
                out.append(f"Arrays.sort({n});" if ty != "String" else f"Arrays.sort({n}, Comparator.nullsFirst(Comparator.naturalOrder()));")
            return out + [f"show(Arrays.toString({n}));"]
        if k < 90:
            return self.collection()
        if k < 93:
            n = self.fresh("s")
            value = self.shape(2)
            self.add(n, "Shape", False)
            return [f"Shape {n} = {value};", f"show({n}.area() + \" \" + {n});"]
        if k < 97:
            return self.old_switch(depth)
        return [f"{self.pick('counter', 'total')} {self.pick('+=', '-=', '^=')} {e('int', 3)};", "show(counter + \" \" + total);"]

    def loop(self, depth):
        self.loops += 1
        r = self.r
        i = self.fresh("i")
        n = r.randint(1, 5)
        kind = r.randrange(5)
        copy = []
        label = self.fresh("loop") if self.chance(0.2) else None
        self.scopes.append([])
        if kind < 2:
            self.add(i, "int", False)
            j = i + "x"
            head = f"for (int {j} = 0; {j} < {n}; {j}++) {{" if kind else f"for (int {j} = {n}; {j} >= -1; {j} -= {r.randint(1, 3)}) {{"
            copy = [f"    int {i} = {j};"]
            before = []
        elif kind == 2:
            before, head = [], f"for (long {i} : new long[] {{{', '.join(self.expr('long', 2) for _ in range(n))}}}) {{"
            self.add(i, "long", False)
        elif kind == 3:
            before, head = [], f"for (char {i} : cut({self.expr('String', 3)}).toCharArray()) {{"
            self.add(i, "char", False)
        else:
            before, head = [f"int {i} = {n};"], f"while ({i}-- > 0 && {self.expr('boolean', 2)}) {{"
        body = self.block(r.randint(1, 4), depth - 1)
        body = copy + body                                     # lambdas may not use the variable that counts
        if self.chance(0.3):
            body.append(f"    if ({self.expr('boolean', 2)}) {self.pick('break', 'continue')}{' ' + label if label else ''};")
        self.scopes.pop()
        self.loops -= 1
        return before + [(label + ": " if label else "") + head] + body + ["}"]

    def trial(self, depth):
        out = ["try {"] + self.block(self.r.randint(1, 4), depth - 1)
        if self.chance(0.2):
            out.append(f"    if ({self.expr('boolean', 2)}) throw new IllegalStateException({self.expr('String', 2)});")
        which = self.pick("ArithmeticException", "IndexOutOfBoundsException", "NumberFormatException", "RuntimeException")
        x = self.fresh("x")
        out += [f"}} catch ({which} {x}) {{", f"    show({x});"] + self.block(1, depth - 1)
        if self.chance(0.4):
            out += ["} finally {"] + self.block(1, depth - 1)
        return out + ["}"]

    def old_switch(self, depth):
        out = [f"switch ({self.expr('int', 3)} & 3) {{"]
        for k in self.r.sample(range(4), 3):
            out.append(f"    case {k}:")
            out += ["    " + line for line in self.block(1, depth - 1)]
            if self.chance(0.6):
                out.append("        break;")
        return out + ["    default:", f"        show({self.any(2)});", "}"]

    def collection(self):
        r, e = self.r, self.expr
        ty = self.pick("int", "long", "double", "String")
        box = BOXES[ty]
        if self.chance(0.6):
            n = self.fresh("list")
            out = [f"List<{box}> {n} = new {self.pick('ArrayList', 'ArrayList', 'LinkedList')}<>();"]
            out += [f"{n}.add({e(ty, 2)});" for _ in range(r.randint(1, 5))]
            self.add(n, f"List<{box}>", False)
            for _ in range(r.randint(1, 4)):
                out.append(self.pick(
                    f"{n}.add({self.index(1)}, {e(ty, 2)});", f"{n}.set({self.index(1)}, {e(ty, 2)});", f"{n}.remove({self.r.randint(0, 2)});",
                    f"Collections.sort({n});", f"{n}.sort(Comparator.reverseOrder());", f"Collections.reverse({n});", f"Collections.swap({n}, 0, {n}.size() - 1);",
                    f"{n}.addAll(List.copyOf({n}));", f"show({n}.contains({e(ty, 2)}) + \" \" + {n}.indexOf({e(ty, 2)}));", f"show({n}.hashCode());",
                    f"show({n}.subList(0, {r.randint(0, 3)}));", f"{n}.removeIf(x -> x.equals({self.in_scope(ty)}));", f"show(new TreeSet<>({n}));",
                    f"show(Collections.max({n}) + \" \" + Collections.min({n}));", f"{n}.remove({box}.valueOf({e(ty, 2)}));" if ty != "String" else f"{n}.remove({e(ty, 2)});",
                    f"show({n}.stream().{self.stream(ty)});", f"show({n}.stream().{self.stream(ty)});", f"show({n}.equals(new ArrayList<>({n})));"))
            return out + [f"show({n});"]
        n = self.fresh("map")
        kind = self.pick("TreeMap", "LinkedHashMap")
        out = [f"Map<String, {box}> {n} = new {kind}<>();"]
        self.add(n, f"Map<String, {box}>", False)
        out += [f"{n}.put({e('String', 2)}, {e(ty, 2)});" for _ in range(r.randint(1, 4))]
        plus = {"int": "Integer::sum", "long": "Long::sum", "double": "Double::sum", "String": "String::concat"}[ty]
        for _ in range(r.randint(1, 4)):
            key = e("String", 1)
            out.append(self.pick(
                f"show({n}.put({key}, {e(ty, 2)}));", f"show({n}.remove({key}));", f"show({n}.get({key}));", f"{n}.merge({key}, {e(ty, 2)}, {plus});",
                f"show({n}.putIfAbsent({key}, {e(ty, 2)}));", f"{n}.computeIfAbsent({key}, k -> {self.in_scope(ty)});", f"show({n}.containsKey({key}));",
                f"{n}.computeIfPresent({key}, (k, v) -> null);", f"show({n}.keySet());", f"show({n}.values());", f"{n}.replaceAll((k, v) -> {self.in_scope(ty)});",
                f"for (var x : {n}.entrySet()) show(x.getKey() + \":\" + x.getValue());", f"show({n}.containsValue({e(ty, 2)}));"))
        return out + [f"show({n});"]

    def in_scope(self, ty):
        self.in_lambda += 1
        value = self.expr(ty, 2)
        self.in_lambda -= 1
        return value

    def stream(self, ty):
        r = self.r
        out = []
        for _ in range(r.randint(0, 3)):
            self.scopes.append([])
            self.in_lambda += 1
            x = self.fresh("x")
            self.add(x, ty, False)
            out.append(self.pick(f"map({x}x -> {{ {ty} {x} = {x}x; return {self.expr(ty, 2)}; }})", f"filter({x}x -> {{ {ty} {x} = {x}x; return {self.expr('boolean', 2)}; }})", "sorted()", "distinct()", "limit(2)", "skip(1)",
                                 f"sorted(Comparator.comparing(({BOXES[ty]} {x}x) -> {{ {ty} {x} = {x}x; return {self.expr('String', 2)}; }}))"))
            self.in_lambda -= 1
            self.scopes.pop()
        ends = ["toList()", "count()", "collect(Collectors.toList())", "findFirst()", "map(String::valueOf).collect(Collectors.joining(\",\", \"[\", \"]\"))",
                "max(Comparator.naturalOrder())", "collect(Collectors.groupingBy(String::valueOf, TreeMap::new, Collectors.counting()))"]
        if ty == "int":
            ends += ["mapToInt(x -> x).sum()", "reduce(0, Integer::sum)", "mapToInt(x -> x).average()", "mapToInt(x -> x).summaryStatistics()"]
        if ty == "double":
            ends += ["reduce(1.0, (a, b) -> a * b)"]
        return ".".join(out + [r.choice(ends)])

    # The program

    def function(self, i):
        r = self.r
        params = [r.choice(TYPES) for _ in range(r.randint(0, 3))]
        result = r.choice(["int", "long", "double", "String", "boolean", "char"])
        self.scopes = [[]]
        names = []
        for p in params:
            n = self.fresh("p")
            names.append(f"{p} {n}")
            self.add(n, p, True)
        body = [f"if (fuel-- <= 0) return {self.literal(result)};"]
        for _ in range(r.randint(2, 7)):
            body += self.statement(2)
        body.append(f"return {self.expr(result, 3)};")
        self.functions.append((f"f{i}", result, params))
        return [f"static {result} f{i}({', '.join(names)}) {{"] + ["    " + b for b in body] + ["}", ""]

    def program(self):
        r = self.r
        out = ["import java.util.*;", "import java.util.function.*;", "import java.util.stream.*;", "", f"public class {self.name} {{"]
        body = HELPERS.splitlines()
        for i in range(r.randint(22, 30)):
            body += self.function(i)
        # What the classes calculate.
        start = f"n {self.pick('+', '*', '^', '-')} {self.literal('int')}"      # javac cannot handle much more there
        self.scopes = [[("n", "int", False), ("legs", "int", False)]]
        functions, self.functions = self.functions, []
        body += ["static class Animal {", "    int legs;", "    Animal(int n) { legs = n; }", f"    int sound(int n) {{ return fuel-- <= 0 ? 1 : {self.expr('int', 3)}; }}",
                 f"    public String toString() {{ return \"Animal \" + legs + sound(1); }}", "}", "",
                 "static class Dog extends Animal {", f"    Dog(int n) {{ super({start}); legs++; }}",
                 f"    int sound(int n) {{ return fuel-- <= 0 ? 2 : super.sound({self.expr('int', 2)}) + {self.expr('int', 2)}; }}", "}", ""]
        self.functions = functions
        runs = []
        for name, _, params in functions:
            for _ in range(3):
                self.scopes = [[]]
                args = ", ".join(self.literal(p) for p in params)
                runs += ["fuel = 25;", f"try {{ show({name}({args})); }} catch (RuntimeException x) {{ show(x); }}"]
        body += ["public static void main(String[] args) {"] + ["    " + x for x in runs] + ["    System.out.println(lines + \" \" + counter + \" \" + total);", "}"]
        return "\n".join(out + ["    " + b if b else "" for b in body] + ["}", ""])


HELPERS = """
static int fuel, lines, counter;
static long total;

static void show(Object o) {
    if (++lines > 3000) return;
    if (o instanceof NullPointerException) System.out.println("NullPointerException");      // the texts differ
    else if (o instanceof RuntimeException x) System.out.println(x.getClass().getSimpleName() + ": " + x.getMessage());
    else System.out.println(o);
}

static String cut(String s) { return s.length() > 60 ? s.substring(0, 60) : s; }
static <T> T same(T x) { total++; return x; }
static Object any(Object o) { return o; }
static Shape shape(Shape s) { counter++; return s; }
static Animal animal(int n) { return n % 2 == 0 ? new Dog(n) : new Animal(n); }

enum Color {
    RED(1), GREEN(20), BLUE(300);
    final int weight;
    Color(int weight) { this.weight = weight; }
    Color next() { return values()[(ordinal() + 1) % values().length]; }
}

sealed interface Shape { int area(); }
record Circle(int r) implements Shape { public int area() { return 3 * r * r; } }
record Box(int w, long h) implements Shape { public int area() { return (int) (w * h); } }
record Named(String name, Color color) implements Shape { public int area() { return name.length() * color.weight; } }
"""


def make(seed, name="Main"):
    return Maker(seed, name).program()


if __name__ == "__main__":
    import sys
    print(make(int(sys.argv[1]), sys.argv[2] if len(sys.argv) > 2 else "Main"))

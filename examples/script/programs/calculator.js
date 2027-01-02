// A calculator: a language inside a language inside Eer.
function calculate(text, names = {}) {
    let at = 0;
    const tokens = [];
    for (let i = 0; i < text.length; ) {
        const start = i;
        if (text[i] === " ") { i++; continue; }
        while (i < text.length && "0123456789.".includes(text[i])) i++;
        while (i === start + 0 && i < text.length && text[i] >= "a" && text[i] <= "z") {
            while (i < text.length && text[i] >= "a" && text[i] <= "z") i++;
        }
        if (i === start) i++;
        tokens.push(text.slice(start, i));
    }
    const skip = sign => tokens[at] === sign && ++at > 0;
    const levels = [
        { "+": (a, b) => a + b, "-": (a, b) => a - b },
        { "*": (a, b) => a * b, "/": (a, b) => a / b, "%": (a, b) => a % b },
    ];
    function read(level) {
        if (level === levels.length) return power();
        let left = read(level + 1);
        while (levels[level][tokens[at]]) {
            const f = levels[level][tokens[at++]];
            left = f(left, read(level + 1));
        }
        return left;
    }
    function power() {
        const base = single();
        return skip("^") ? base ** power() : base;
    }
    function single() {
        if (skip("-")) return -single();
        if (skip("(")) {
            const value = read(0);
            if (!skip(")")) throw new SyntaxError("`)` is missing");
            return value;
        }
        const token = tokens[at++];
        if (token === undefined) throw new SyntaxError("a value is missing");
        if (token in names) return names[token];
        if (isNaN(token)) throw new ReferenceError("what is " + token + "?");
        return Number(token);
    }
    const value = read(0);
    if (at < tokens.length) throw new SyntaxError("nobody expects " + tokens[at]);
    return value;
}
for (const text of ["1 + 2 * 3", "(1 + 2) * 3", "2 ^ 3 ^ 2", "-x ^ 2 + y", "10 / 4 % 2", "2 * (3", "2 * z", "1 2", ""]) {
    try { print(text, "=", calculate(text, { x: 3, y: 0.5 })); }
    catch ({ name, message }) { print(text, "->", name + ":", message); }
}

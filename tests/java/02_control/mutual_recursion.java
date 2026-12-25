// style: top-level
// Functions that call each other, declared in any order.

int depth = 0;

void main() {
    System.out.println("even " + isEven(10) + " " + isEven(7) + ", odd " + isOdd(7) + " " + isOdd(0));

    for (int i = 0; i < 12; i++) System.out.print(female(i) + "/" + male(i) + " ");
    System.out.println();

    ping(5);
    System.out.println("depth back to " + depth);

    System.out.println("brackets " + matches("(a[b{c}])") + " " + matches("(a[b)]") + " " + matches("((") + " " + matches(""));

    System.out.println("1+2*3 = " + evaluate("1+2*3"));
    System.out.println("(1+2)*3 = " + evaluate("(1+2)*3"));
    System.out.println("2*(3+4)*5-6 = " + evaluate("2*(3+4)*5-6"));
    System.out.println("((7)) = " + evaluate("((7))"));
    System.out.println("100-20-3 = " + evaluate("100-20-3"));

    System.out.println("steps " + down(27, 0));
    System.out.println(zig("abcdefg", 0));
    System.out.printf("sin(0.5) = %.8f, cos(0.5) = %.8f%n", sine(0.5), cosine(0.5));
}

boolean isEven(int n) {
    return n == 0 || isOdd(n - 1);
}

boolean isOdd(int n) {
    return n != 0 && isEven(n - 1);
}

// Hofstadter's female and male sequences.
int female(int n) {
    return n == 0 ? 1 : n - male(female(n - 1));
}

int male(int n) {
    return n == 0 ? 0 : n - female(male(n - 1));
}

void ping(int n) {
    depth++;
    System.out.print("ping " + n + ", ");
    if (n > 0) pong(n - 1);
    depth--;
}

void pong(int n) {
    depth++;
    System.out.print("pong " + n + " at depth " + depth);
    System.out.println();
    if (n > 0) ping(n - 1);
    depth--;
}

int position;

boolean matches(String text) {
    position = 0;
    return group(text, '\0') && position == text.length();
}

boolean group(String text, char end) {
    while (position < text.length()) {
        char c = text.charAt(position);
        if (c == end) return true;
        position++;
        if (c == '(' && !closed(text, ')')) return false;
        if (c == '[' && !closed(text, ']')) return false;
        if (c == '{' && !closed(text, '}')) return false;
        if (c == ')' || c == ']' || c == '}') return false;
    }
    return end == '\0';
}

boolean closed(String text, char end) {
    if (!group(text, end)) return false;
    position++;
    return true;
}

// sum = product { ("+" | "-") product }, product = atom { "*" atom }, atom = number | "(" sum ")"
int evaluate(String text) {
    position = 0;
    return sum(text);
}

int sum(String text) {
    int left = product(text);
    while (position < text.length() && (text.charAt(position) == '+' || text.charAt(position) == '-')) {
        char operator = text.charAt(position++);
        int right = product(text);
        left = operator == '+' ? left + right : left - right;
    }
    return left;
}

int product(String text) {
    int left = atom(text);
    while (position < text.length() && text.charAt(position) == '*') {
        position++;
        left *= atom(text);
    }
    return left;
}

int atom(String text) {
    if (text.charAt(position) == '(') {
        position++;
        int inner = sum(text);
        position++;
        return inner;
    }
    int number = 0;
    while (position < text.length() && Character.isDigit(text.charAt(position))) {
        number = number * 10 + (text.charAt(position++) - '0');
    }
    return number;
}

int down(int n, int steps) {
    if (n == 1) return steps;
    return n % 2 == 0 ? down(n / 2, steps + 1) : up(n, steps);
}

int up(int n, int steps) {
    return down(3 * n + 1, steps + 1);
}

String zig(String s, int i) {
    return i >= s.length() ? "" : Character.toUpperCase(s.charAt(i)) + zag(s, i + 1);
}

String zag(String s, int i) {
    return i >= s.length() ? "" : s.charAt(i) + "-" + zig(s, i + 1);
}

double sine(double x) {
    return Math.abs(x) < 1e-6 ? x : 2 * sine(x / 2) * cosine(x / 2);
}

double cosine(double x) {
    double s = Math.abs(x) < 1e-6 ? x / 2 : sine(x / 2);
    return 1 - 2 * s * s;
}

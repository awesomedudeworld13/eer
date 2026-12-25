// style: top-level
import java.util.*;

enum Kind {
    KEYWORD, NAME, NUMBER, TEXT, OPERATOR, BRACKET, END;

    boolean carriesText() { return this != END; }
}

record Token(Kind kind, String text, int line, int column) {
    @Override
    public String toString() { return kind + (kind.carriesText() ? "(" + text + ")" : "") + "@" + line + ":" + column; }
}

class LexicalError extends RuntimeException {
    LexicalError(String message, int line, int column) { super("line " + line + ", column " + column + ": " + message); }
}

class Lexer {
    private static final Set<String> KEYWORDS = Set.of("if", "else", "while", "return", "int", "print");
    private static final String[] OPERATORS = {">>>=", "<<=", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "++", "--", "->"};
    private final String source;
    private int at = 0;
    private int line = 1;
    private int lineStart = 0;

    Lexer(String source) { this.source = source; }

    private char current() { return look(0); }

    private char look(int ahead) { return at + ahead < source.length() ? source.charAt(at + ahead) : '\0'; }

    private LexicalError error(String message) { return new LexicalError(message, line, at - lineStart + 1); }

    private void skipBlanks() {
        while (true) {
            char c = current();
            if (c == '\n') {
                at++;
                line++;
                lineStart = at;
            } else if (c == ' ' || c == '\t' || c == '\r') {
                at++;
            } else if (c == '/' && look(1) == '/') {
                while (current() != '\n' && current() != '\0') at++;
            } else if (c == '/' && look(1) == '*') {
                int startLine = line;
                at += 2;
                while (!(current() == '*' && look(1) == '/')) {
                    if (current() == '\0') throw error("comment from line " + startLine + " never ends");
                    if (current() == '\n') {
                        line++;
                        lineStart = at + 1;
                    }
                    at++;
                }
                at += 2;
            } else {
                return;
            }
        }
    }

    Token next() {
        skipBlanks();
        int start = at;
        int column = at - lineStart + 1;
        char c = current();
        if (c == '\0') return new Token(Kind.END, "", line, column);
        Kind kind;
        String text = null;
        if (Character.isLetter(c) || c == '_') {
            while (Character.isLetterOrDigit(current()) || current() == '_') at++;
            kind = KEYWORDS.contains(source.substring(start, at)) ? Kind.KEYWORD : Kind.NAME;
        } else if (Character.isDigit(c)) {
            while (Character.isDigit(current())) at++;
            if (current() == '.' && Character.isDigit(look(1))) {
                at++;
                while (Character.isDigit(current())) at++;
            }
            if (Character.isLetter(current())) throw error("letter '" + current() + "' in a number");
            kind = Kind.NUMBER;
        } else if (c == '"') {
            text = text();
            kind = Kind.TEXT;
        } else if ("()[]{};,".indexOf(c) >= 0) {
            at++;
            kind = Kind.BRACKET;
        } else {
            kind = Kind.OPERATOR;
            for (String op : OPERATORS) {
                if (source.startsWith(op, at)) {
                    at += op.length();
                    return new Token(kind, op, line, column);
                }
            }
            if ("+-*/%<>=!&|".indexOf(c) < 0) throw error("unexpected '" + c + "'");
            at++;
        }
        return new Token(kind, text != null ? text : source.substring(start, at), line, column);
    }

    private String text() {
        StringBuilder sb = new StringBuilder();
        at++;
        while (current() != '"') {
            char c = current();
            if (c == '\0' || c == '\n') throw error("text never ends");
            if (c == '\\') {
                at++;
                c = switch (current()) {
                    case 'n' -> '\n';
                    case 't' -> '\t';
                    case '"', '\\' -> current();
                    default -> throw error("bad escape \\" + current());
                };
            }
            sb.append(c);
            at++;
        }
        at++;
        return sb.toString();
    }

    List<Token> all() {
        List<Token> tokens = new ArrayList<>();
        do tokens.add(next()); while (tokens.get(tokens.size() - 1).kind() != Kind.END);
        return tokens;
    }
}

String visible(String s) {
    return s.replace("\n", "\\n").replace("\t", "\\t");
}

void main() {
    String program = """
        int total = 0; // the sum
        while (i <= 10) {
            total += i * 2.5;   /* two
            lines */ i++;
        }
        if (total >= 1e || x->y) print("a \\"quoted\\"\\ttext\\n");
        """.replace("1e", "100");
    List<Token> tokens = new Lexer(program).all();
    int line = 0;
    StringBuilder sb = new StringBuilder();
    for (Token t : tokens) {
        if (t.line() != line) {
            if (sb.length() > 0) System.out.println(visible(sb.toString().trim()));
            sb.setLength(0);
            line = t.line();
        }
        sb.append(t).append(' ');
    }
    System.out.println(visible(sb.toString().trim()));

    Map<Kind, Integer> counts = new EnumMap<>(Kind.class);
    for (Token t : tokens) counts.merge(t.kind(), 1, Integer::sum);
    System.out.println(tokens.size() + " " + counts);

    for (String s : new String[] {"a>>>=b<<=c==d=e", "1.5,2", "x1_y 3", "a--b", "", "  // only a comment"}) {
        List<String> parts = new ArrayList<>();
        for (Token t : new Lexer(s).all()) parts.add(t.kind() == Kind.END ? "." : t.text());
        System.out.println(visible(s) + " -> " + parts);
    }
    for (String s : new String[] {"int a = 3x;", "1.5.2", "a\n  # b", "\"open", "\"bad \\q\"", "ok /* never\nclosed"}) {
        try {
            System.out.println(new Lexer(s).all());
        } catch (LexicalError e) {
            System.out.println(e.getMessage());
        }
    }
}

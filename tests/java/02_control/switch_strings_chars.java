// style: top-level
// Switching on strings compares the text, and on chars the character.

String reply(String command) {
    switch (command) {
        case "start":
            return "starting";
        case "stop":
        case "halt":
            return "stopping";
        case "":
            return "empty";
        case "Start":
            return "capital start";
        default:
            return "unknown " + command;
    }
}

// All of these have the same hashCode.
int collide(String s) {
    switch (s) {
        case "AaAa": return 1;
        case "BBBB": return 2;
        case "AaBB": return 3;
        case "BBAa": return 4;
        case "Aa": return 5;
        case "BB": return 6;
    }
    return 0;
}

String fall(String s) {
    String out = "";
    switch (s) {
        case "c": out += "c";
        case "b": out += "b";
        case "a": out += "a"; break;
        default: out += "?";
        case "z": out += "z";
    }
    return out;
}

int score(char c) {
    switch (c) {
        case 'a': case 'e': case 'i': case 'o': case 'u':
            return 1;
        case 'q':
        case 'z':
            return 10;
        case ' ':
            return 0;
        case '\n':
            return -1;
        case '\'':
            return -2;
        case '\u0041':
            return 100;
        default:
            if (c >= '0' && c <= '9') return c - '0';
            return 3;
    }
}

int calculate(int a, char operator, int b) {
    switch (operator) {
        case '+': return a + b;
        case '-': return a - b;
        case '*': return a * b;
        case '/': return b == 0 ? 0 : a / b;
        case '%': return b == 0 ? 0 : a % b;
        default: return -1;
    }
}

void main() {
    String[] commands = {"start", "stop", "halt", "", "Start", "STOP", "starts", " start"};
    for (String c : commands) System.out.println("[" + c + "] " + reply(c));

    String half = "sta";
    System.out.println("built at run time: " + reply(half + "rt"));
    System.out.println("from a builder: " + reply(new StringBuilder("tlah").reverse().toString()));
    System.out.println("from a substring: " + reply("restart".substring(2)));
    System.out.println("lower case: " + reply("STOP".toLowerCase()));

    for (String s : new String[] {"AaAa", "BBBB", "AaBB", "BBAa", "Aa", "BB", "C#", "AaA"}) {
        System.out.println(s + " " + s.hashCode() + " -> " + collide(s));
    }
    System.out.println(fall("c") + " " + fall("b") + " " + fall("a") + " " + fall("x") + " " + fall("z"));

    String text = "Quiz A 42 o'clock\n";
    int total = 0;
    for (int i = 0; i < text.length(); i++) {
        int points = score(text.charAt(i));
        total += points;
        System.out.print(points + " ");
    }
    System.out.println("total " + total);

    char[] operators = {'+', '-', '*', '/', '%', '?'};
    for (char o : operators) System.out.println("17 " + o + " 5 = " + calculate(17, o, 5));

    // Vowels fall through into the letter count.
    int vowels = 0;
    int letters = 0;
    int spaces = 0;
    for (char c : "the rain in spain".toCharArray()) {
        switch (c) {
            case 'a': case 'e': case 'i': case 'o': case 'u':
                vowels++;
            default:
                letters++;
                break;
            case ' ':
                spaces++;
        }
    }
    System.out.println("vowels " + vowels + ", letters " + letters + ", spaces " + spaces);

    String state = "red";
    for (int i = 0; i < 7; i++) {
        System.out.print(state + " ");
        switch (state) {
            case "red": state = "green"; break;
            case "green": state = "yellow"; break;
            case "yellow": state = "red"; break;
        }
    }
    System.out.println();

    String day = "tuesday";
    switch (day.length()) {
        case 6: System.out.println("short name"); break;
        case 7:
            switch (day.charAt(0)) {
                case 't': System.out.println("starts with t"); break;
                case 'm': System.out.println("starts with m"); break;
            }
            break;
        default: System.out.println("long name");
    }
}

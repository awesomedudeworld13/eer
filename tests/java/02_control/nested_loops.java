// style: top-level
// The figures and tables of every first course.

void row(char c, int count) {
    for (int i = 0; i < count; i++) System.out.print(c);
}

void main() {
    for (int i = 1; i <= 5; i++) {
        for (int j = 1; j <= i; j++) System.out.print("*");
        System.out.println();
    }
    for (int i = 5; i >= 1; i--) {
        for (int j = 5; j > i; j--) System.out.print(" ");
        for (int j = 0; j < i; j++) System.out.print("*");
        System.out.println();
    }
    for (int i = 0; i < 4; i++) {
        row(' ', 3 - i);
        row('*', 2 * i + 1);
        System.out.println();
    }
    for (int i = 2; i >= 0; i--) {
        row(' ', 3 - i);
        row('*', 2 * i + 1);
        System.out.println();
    }

    int size = 5;
    for (int r = 0; r < size; r++) {
        for (int c = 0; c < size; c++) {
            boolean edge = r == 0 || c == 0 || r == size - 1 || c == size - 1;
            boolean cross = r == c || r + c == size - 1;
            System.out.print(edge ? '#' : cross ? 'x' : '.');
        }
        System.out.println();
    }

    int number = 1;
    for (int i = 1; i <= 4; i++) {
        for (int j = 1; j <= i; j++) {
            System.out.print(number + " ");
            number++;
        }
        System.out.println();
    }
    for (int i = 1; i <= 4; i++) {
        for (int j = 1; j <= i; j++) System.out.print(j);
        for (int j = i - 1; j >= 1; j--) System.out.print(j);
        System.out.println();
    }
    for (char last = 'A'; last <= 'D'; last++) {
        for (char c = 'A'; c <= last; c++) System.out.print(c);
        System.out.println();
    }

    for (int i = 1; i <= 6; i++) {
        for (int j = 1; j <= 6; j++) System.out.printf("%4d", i * j);
        System.out.println();
    }

    System.out.print("primes: ");
    for (int n = 2; n < 50; n++) {
        boolean prime = true;
        for (int d = 2; d * d <= n; d++) {
            if (n % d == 0) {
                prime = false;
                break;
            }
        }
        if (prime) System.out.print(n + " ");
    }
    System.out.println();

    System.out.print("pythagorean: ");
    for (int a = 1; a < 30; a++)
        for (int b = a; b < 30; b++)
            for (int c = b; c < 30; c++)
                if (a * a + b * b == c * c) System.out.print(a + "-" + b + "-" + c + " ");
    System.out.println();

    System.out.print("perfect: ");
    for (int n = 2; n < 10000; n++) {
        int divisors = 1;
        for (int d = 2; d * d <= n; d++) {
            if (n % d == 0) divisors += d * d == n ? d : d + n / d;
        }
        if (divisors == n) System.out.print(n + " ");
    }
    System.out.println();

    System.out.print("armstrong: ");
    for (int h = 1; h <= 9; h++) {
        for (int t = 0; t <= 9; t++) {
            for (int o = 0; o <= 9; o++) {
                int n = h * 100 + t * 10 + o;
                if (h * h * h + t * t * t + o * o * o == n) System.out.print(n + " ");
            }
        }
    }
    System.out.println();

    int ways = 0;
    for (int fifty = 0; fifty <= 100; fifty += 50) {
        for (int twenty = 0; fifty + twenty <= 100; twenty += 20) {
            for (int ten = 0; fifty + twenty + ten <= 100; ten += 10) {
                if ((100 - fifty - twenty - ten) % 5 == 0) ways++;
            }
        }
    }
    System.out.println("ways to change 100: " + ways);

    int[] heights = {3, 1, 4, 1, 5};
    for (int level = 5; level > 0; level--) {
        String line = "";
        for (int h : heights) line += h >= level ? "# " : ". ";
        System.out.println(line + level);
    }
}

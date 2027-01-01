# Input in Eer

`input()` reads what someone types, like `cin` in C++. The type of the variable decides what it reads:

```java
void main() {
    int a = input(), b = input();       // "3 4", or one number on each line
    print(a + b);
}
```

With a text, it asks a question first:

```java
void main() {
    int age = input("How old are you? ");
    String name = input("Your name? ");         // the whole line, with spaces
    boolean ok = input("Is that right? ");      // yes, no, y, n, true or false
    double[] sizes = input("Sizes: ");          // a line of numbers, with spaces or commas
    print(name, age, ok, sizes);
}
```

If someone types something else than a number, `input` says so and asks again. If the input comes from a file or another program, nobody can answer, so it throws an `InputException` instead.

| Type | Reads |
|---|---|
| `int` `long` `double` `bigint` `decimal` `boolean` | the next word |
| `char` | the next character that is not a space |
| `String` `string` | a whole line |
| `int[]` `long[]` `double[]` `String[]` | a whole line of them |
| `char[]` | the characters of a line |
| a record or struct | its parts, one after the other |

A `String` that is only one word comes from `inputWord()`, for lines such as `Ann 31 1.70`:

```java
void main() {
    String name = inputWord();
    int age = input();
    double height = input();
    print(name, age, height);
}
```

It also works inside a calculation, which reads the type that the result has:

```java
void main() {
    int[] parent = [0, 0, 1];
    int start = input() - 1;                // counted from 1 in the input
    parent[input() - 1] += input();
    print(start, parent);
}
```

Where nothing says which type is needed, as in `var x = input();`, it is a `String`. A cast tells it, too: `print((int) input() + 1)`.

## Many at once

With a number, `input` reads that many values into an array or a list. Records and structs are read part by part, in the order of their declaration:

```java
record Planet(String name, int x, int y) {}

void main() {
    int n = input();                    // 2
    Planet[] planets = input(n);        // Earth 3 4
                                        // Mars 8 1
    for (var p : planets) print(p.name, p.x + p.y);
}
```

Each value is read like one of its type, so nothing else has to be learned:

| | Reads |
|---|---|
| `int[] a = input(n);` | `n` numbers, on any number of lines |
| `int[][] table = input(rows);` | `rows` lines of numbers |
| `String[] maze = input(rows);` | `rows` whole lines |
| `char[][] maze = input(rows);` | the same, as characters that can change |
| `List<Planet> planets = input(n);` | `n` planets, into a list that can grow |
| `Planet p = input();` | one planet |
| `Cell start = input();` | a row and a column |

- A `String` in a record is one word, and an array in it takes the rest of the line.
- Without anything left, a record is `null`, so `while (Planet p = input())` goes on until the end. If fewer than `n` values are there, `input(n)` throws a `MissingException`.
- It is as fast as a loop that reads each part by itself.

## Until the end

A variable as the condition of `while` goes on as long as there is a value. This adds up all numbers in a file:

```java
void main() {
    int sum = 0;
    while (int n = input()) sum += n;
    print(sum);
}
```

The same works with `String line`. Elsewhere, a type that can be `null`, such as `int?` or `String`, gives `null` at the end, and all others throw a `MissingException`.

## Lines of any length

Contest problems often do not say how much is on a line. An array takes what is there, and `input()` for a number takes only that number, like `nextInt()`. So both can be on the same line:

```java
void main() {
    repeat (input()) {                  // 2
        String name = inputWord();      // Ann 3 4 5
        int[] scores = input();         // the rest of the line, here [3, 4, 5]
        print(name, scores.length, sum(scores));
    }
    while (String line = input()) {     // all other lines, until the end
        String[] words = line.split(" ");
        print(words.length, "words");
    }
}
```

| The input has | Read it with |
|---|---|
| one number, maybe with more behind it | `int n = input();` |
| a line of unknown length | `int[] row = input();` or `String[] words = input();` |
| numbers until the end, on any lines | `while (int n = input())` |
| lines until the end | `while (String line = input())` |
| words until the end, on any lines | `while (String word = inputWord())` |

## From a file

After `input.readFile("data.txt")`, every `input()` reads from that file, from its start. Nothing else changes, so a program can be tried with the keyboard first:

```java
void main() {
    writeFile("scores.txt", "2\nAnn 3 4 5\nBob 10\n");
    input.readFile("scores.txt");

    int people = input();
    for (int i < people) {
        String name = inputWord();
        int[] scores = input();
        print(name, sum(scores));
    }

    input.readKeyboard();               // and back
}
```

- Questions such as `input("Age? ")` are not printed then, as there is nobody to answer them.
- If something else is in the file than what the program expects, the error says where: `expected a whole number but got "four" in line 2 of data.txt`.
- It is fast: 3 million numbers take 0.12 seconds, as with `cin` in C++. `Scanner` needs more than four times as long.

`Scanner` and `BufferedReader` only exist in `.java` files.

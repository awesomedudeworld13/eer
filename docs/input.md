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

If someone types something else than a number, `input` says so and asks again. If the input comes from a file or another program, nobody can answer, so it throws an `InputMismatchException` instead.

| Type | Reads |
|---|---|
| `int` `long` `double` `bigint` `decimal` `boolean` | the next word |
| `char` | the next character that is not a space |
| `String` `string` | a whole line |
| `int[]` `long[]` `double[]` `String[]` | a whole line of them |

A `String` that is only one word comes from `inputWord()`, for lines such as `Ann 31 1.70`:

```java
void main() {
    String name = inputWord();
    int age = input();
    double height = input();
    print(name, age, height);
}
```

Where nothing says which type is needed, as in `var x = input();`, it is a `String`. A cast tells it, too: `print((int) input() + 1)`.

## Until the end

A type that can be `null` gives `null` when there is nothing left. This adds up all numbers in a file:

```java
void main() {
    int sum = 0;
    Integer n;
    while ((n = input()) != null) sum += n;
    print(sum);
}
```

The same works with `String line`. Other types throw a `NoSuchElementException` at the end.

## Lines of any length

Contest problems often do not say how much is on a line. An array takes what is there, and `input()` for a number takes only that number, like `nextInt()`. So both can be on the same line:

```java
void main() {
    int cases = input();                // 2
    while (cases-- > 0) {
        String name = inputWord();      // Ann 3 4 5
        int[] scores = input();         // the rest of the line, here [3, 4, 5]
        print(name, scores.length, sum(scores));
    }
    String line;                        // all other lines, until the end
    while ((line = input()) != null) {
        String[] words = line.split(" ");
        print(words.length, "words");
    }
}
```

| The input has | Read it with |
|---|---|
| one number, maybe with more behind it | `int n = input();` |
| a line of unknown length | `int[] row = input();` or `String[] words = input();` |
| numbers until the end, on any lines | `Integer n; while ((n = input()) != null)` |
| lines until the end | `String line; while ((line = input()) != null)` |
| words until the end, on any lines | `String word; while ((word = inputWord()) != null)` |

`Scanner` and `BufferedReader` exist as well and work as in Java. Use either them or `input()` in one program, because each of them reads ahead.

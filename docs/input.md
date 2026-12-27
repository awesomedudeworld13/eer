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

`Scanner` and `BufferedReader` exist as well and work as in Java. Use either them or `input()` in one program, because each of them reads ahead.

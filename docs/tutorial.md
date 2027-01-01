# Learn Eer step by step

This tutorial starts at zero and ends with a small program that you might really use. You don't need to know another language. If you know Java, the [cheat sheet](cheat-sheet.md) is faster.

Every step has a program to try. Below it stands what it prints. Type the programs yourself and change them: that is how it sticks.

1. [The first program](#1-the-first-program)
2. [Variables](#2-variables)
3. [Input](#3-input)
4. [Decisions](#4-decisions)
5. [Loops](#5-loops)
6. [Functions](#6-functions)
7. [Lists](#7-lists)
8. [Text](#8-text)
9. [Maps](#9-maps)
10. [Records](#10-records)
11. [Lambdas](#11-lambdas)
12. [Classes](#12-classes)
13. [When something goes wrong](#13-when-something-goes-wrong)
14. [Files](#14-files)
15. [A whole program](#15-a-whole-program)

At the end are [solutions](#solutions) for all exercises. Try it yourself first.

## 1. The first program

[Install Eer](../README.md#install), put this into a file called `hello.eer`, and run `eer hello.eer` in a terminal:

```java
void main() {
    print("Hello!");
    print("2 + 3 =", 2 + 3);
}
```

```text
Hello!
2 + 3 = 5
```

- Every program starts in `main`. What belongs to it stands between `{` and `}`.
- Each instruction ends with a `;`. They run from top to bottom.
- `print` writes a line. It takes as many things as you like and puts spaces between them.
- Text stands in `"quotes"`. What stands outside of them is calculated.
- Everything after `//` is a comment: a note for people, which the computer skips.

If you forget something, such as a `;`, Eer shows the place and says what is missing. Try it once, so that you know how it looks.

**Try it:** print your name, and how many minutes a week has.

## 2. Variables

A variable is a name for a value. In front of it stands its type, which says what kind of value it is:

```java
void main() {
    int apples = 7;                 // a whole number
    double price = 0.5;             // a number with a fraction
    String name = "Ann";            // text
    boolean isOpen = true;          // true or false

    apples = apples - 2;            // now it is 5
    apples += 1;                    // short for apples = apples + 1
    print(name, "pays", apples * price);
    print(7 / 2, 7 % 2, 7 / 2.0, isOpen);
}
```

```text
Ann pays 3.0
3 1 3.5 true
```

- Two whole numbers give a whole number, so `7 / 2` is 3. The rest of it is `7 % 2`. If one of the numbers has a fraction, so has the result.
- `var` in place of a type takes the type of the value: `var apples = 7;`.
- An `int` goes up to about 2 billion. A `long` goes up to 9 quintillion, and a `bigint` has no end. [More about numbers](numbers.md)

**Try it:** how many seconds are in 100 years? With `int`, the result is wrong, and even below zero. What helps?

## 3. Input

`input` asks a question and gives back what was typed:

```java
void main() {
    String name = input("What is your name? ");
    int year = input("In which year were you born? ");
    print();
    print("Hello " + name + "! In 2050 you turn", 2050 - year);
}
```

```text
What is your name? In which year were you born? 
Hello Ann! In 2050 you turn 40
```

It reads what the variable needs: a whole line for a `String`, a number for an `int`. If someone types something that is no number, it asks again. `+` puts texts together. [More about input](input.md)

**Try it:** ask for two numbers and print their sum.

## 4. Decisions

`if` does something only if a condition is true:

```java
void main() {
    int age = 15;
    if (age < 13) {
        print("child");
    } else if (age < 18) {
        print("teenager");
    } else {
        print("adult");
    }

    boolean isMember = true;
    if (age >= 18 || isMember) print("come in");
    if (age == 15 && !isMember) print("sorry");

    int price = isMember ? 5 : 8;   // 5 if it is true, or else 8
    print(price);

    String day = "Sunday";
    print(switch (day) {
        case "Saturday", "Sunday" -> "weekend";
        case "Friday" -> "almost there";
        default -> "work";
    });
}
```

```text
teenager
come in
5
weekend
```

`==` asks whether two things are equal, and `!=` whether they are not. `&&` means "and", `||` means "or", and `!` means "not". A single `=` is different: it changes a variable.

**Try it:** ask for a number, and print whether it is even. (`n % 2` helps.)

## 5. Loops

A loop runs something again and again:

```java
void main() {
    repeat (3) printf("la ");               // printf stays on the line
    print();

    for (int i < 4) printf(i, "");          // counts from 0, and stops before 4
    print();
    for (1 <= int i <= 4) printf(i * i, "");
    print();

    int money = 100, years = 0;
    while (money < 200) {                   // as long as this is true
        money += money / 10;
        years++;                            // one more
    }
    print(years, "years");

    for (int i < 100) {
        if (i % 2 == 0) continue;           // on with the next one
        if (i > 7) break;                   // leaves the loop
        printf(i, "");
    }
    print();
}
```

```text
la la la 
0 1 2 3 
1 4 9 16 
8 years
1 3 5 7 
```

Counting from 0 looks odd at first. It fits to lists, whose first item has the number 0.

**Try it:** print a triangle of stars, with one star in the first line, and ten in the last. (`"*".repeat(3)` is `***`.)

## 6. Functions

A function gives a name to some work, so that you can use it in many places:

```java
int square(int x) {
    return x * x;
}

boolean isPrime(int n) {
    if (n < 2) return false;
    for (2 <= int i < n) if (n % i == 0) return false;
    return true;
}

void greet(String name, String greeting = "Hello") {
    print(greeting + ", " + name + "!");
}

void main() {
    print(square(5), square(square(2)));
    for (int i < 20) if (isPrime(i)) printf(i, "");
    print();
    greet("Ann");
    greet("Bo", "Good morning");
    greet(greeting = "Bye", name = "Cy");
}
```

```text
25 16
2 3 5 7 11 13 17 19 
Hello, Ann!
Good morning, Bo!
Bye, Cy!
```

- In front of the name stands the type of the result. `void` means that there is none.
- `return` ends the function and gives back the result.
- The order does not matter: a function can stand below the one that uses it.

Many functions are already there, such as `max`, `min`, `abs`, `sqrt`, `round` and `random(1, 6)`, which rolls a die.

**Try it:** write a function `int factorial(int n)`: 1 · 2 · 3 · ... · n.

## 7. Lists

A list holds many values of one type:

```java
void main() {
    List<int> points = [7, 3, 9];
    points.add(5);
    print(points, points.size());
    print(points[0], points[3]);            // the first one has the number 0
    points[1] = 4;
    points.remove(2);                       // without the 9

    for (int p : points) printf(p, "");     // one after the other
    print();
    print(sum(points), max(points), points.contains(4));

    sort(points);
    print(points);
    for (int i, int p : points) print("place", i, "has", p);
}
```

```text
[7, 3, 9, 5] 4
7 5
7 4 5 
16 7 true
[4, 5, 7]
place 0 has 4
place 1 has 5
place 2 has 7
```

An array is like a list whose size never changes. It is a bit faster, and good for tables: `int[] days = new int[7];` has seven zeros, and `int[][] table = [[1, 2], [3, 4]];` has rows and columns. [More about lists](collections.md)

**Try it:** read five numbers with `List<int> numbers = input(5);` and print how many of them are above the average. (`mean(numbers)` is the average.)

## 8. Text

```java
void main() {
    String s = "Hello World";
    print(s.length(), s.toUpperCase(), s.contains("World"));
    print(s[0], s.substring(0, 5), s.replace("World", "Eer"));

    int vowels = 0;
    for (char c : s.toLowerCase()) {
        if ("aeiou".contains(c)) vowels++;
    }
    print(vowels, "vowels");

    String[] words = "to be or not".split(" ");
    print(words.length, words[3]);
    print(words.join("-"), "42".toInt() + 1);

    string line = "";                       // a text that can change
    for (char c = 'a'; c <= 'e'; c++) line += c;
    line[0] = 'A';
    print(line);
}
```

```text
11 HELLO WORLD true
H Hello Hello Eer
3 vowels
4 not
to-be-or-not 43
Abcde
```

A single character is a `char` and stands in `'single quotes'`. [More about text](text.md)

**Try it:** write a function that tells whether a word is the same backwards, like "level".

## 9. Maps

A map finds a value by a key, like a phone book finds a number by a name:

```java
void main() {
    Map<String, int> ages = ["Ann": 31, "Bo": 12];
    ages["Cy"] = 45;
    print(ages["Ann"], ages.size());
    print(ages["Di"] ?? -1);                // -1, because there is no Di

    for (String name, int age : ages) {
        if (age >= 18) print(name, "is an adult");
    }

    HashMap<String, int> count = [];
    for (String word : "to be or not to be".split(" ")) count[word]++;
    print(count);
}
```

```text
31 3
-1
Ann is an adult
Cy is an adult
{to=2, be=2, or=1, not=1}
```

What is not in the map is `null`, which means "nothing". `a ?? b` takes `b` in that case. A `Set` is like a map without values: it only knows what is in it, and everything just once.

**Try it:** count how often each letter appears in a text.

## 10. Records

A record puts values together that belong together:

```java
record Player(String name, int score) {
    boolean isGood() { return score > 50; }
}

Player best(List<Player> players) {
    Player best = players[0];
    for (Player p : players) if (p.score > best.score) best = p;
    return best;
}

void main() {
    Player ann = new Player("Ann", 70);
    print(ann.name, ann.isGood(), ann);

    List<Player> players = [ann, new Player("Bo", 30), new Player("Cy", 95)];
    print(best(players).name);
    sort(players, p -> p.score);
    for (Player p : players) printf(p.name, "");
    print();
}
```

```text
Ann true Player[name=Ann, score=70]
Cy
Bo Ann Cy 
```

`new` makes one. Its parts cannot change afterwards; for that, there are [classes](#12-classes).

**Try it:** write a record `Rectangle` with a width, a height, and a method for its area.

## 11. Lambdas

In the last step, `p -> p.score` was a lambda: a small function without a name. Read it as "from p, take its score". Lists can do a lot with them:

```java
void main() {
    List<int> numbers = [4, 8, 15, 16, 23, 42];
    print(numbers.map(n -> n * 2));                     // do this with each
    print(numbers.filter(n -> n % 2 == 1));             // keep those
    print(numbers.filter(n -> n > 10).sum());
    print(numbers.any(n -> n > 40), numbers.count(n -> n < 10));
    print(numbers.find(n -> n > 15));                   // the first one

    List<String> words = ["pear", "fig", "banana"];
    print(words.sorted(w -> w.length()));
    print(words.map(w -> w[0].toUpperCase() + w.substring(1)).join(", "));

    (int, int) -> int add = (a, b) -> a + b;            // a variable can hold one
    print(add(2, 3));
}
```

```text
[8, 16, 30, 32, 46, 84]
[15, 23]
96
true 2
16
[fig, pear, banana]
Pear, Fig, Banana
5
```

[More about chains](collections.md#chains) and [functions as values](references.md#functions-as-values)

**Try it:** with the players from the last step, get the names of all with more than 50 points.

## 12. Classes

A class also puts values together, but they can change, and the class takes care of them:

```java
class Account {
    String owner;
    private int balance = 0;                // only the methods of Account can see it

    Account(String owner) { this.owner = owner; }

    void deposit(int amount) { balance += amount; }

    boolean withdraw(int amount) {
        if (amount > balance) return false;
        balance -= amount;
        return true;
    }

    String toString() { return owner + " has " + balance; }
}

class SavingsAccount extends Account {      // an Account that can do more
    void addInterest(int percent) { deposit(100 * percent / 100); }
}

void main() {
    Account ann = new Account("Ann");
    ann.deposit(100);
    print(ann.withdraw(30), ann.withdraw(500));
    print(ann);

    var bo = new SavingsAccount("Bo");
    bo.addInterest(3);
    print(bo);
}
```

```text
true false
Ann has 70
Bo has 3
```

- `Account(String owner) { ... }` is the constructor: it runs when `new` makes an object. `this.owner` is the field, and `owner` is what was passed.
- Nobody can take out more than there is, because all changes go through the methods.
- `toString` says how `print` shows an object.
- `Account other = ann;` is no copy. Both names mean the same account.

**Try it:** add a method `void transfer(Account to, int amount)`.

## 13. When something goes wrong

If a program does something impossible, it stops and says where:

```
IndexException: Index 5 out of bounds for length 3
    at main(test.eer:3)
```

`try` and `catch` go on in spite of that, and `throw` stops for a reason of your own:

```java
int half(int n) {
    if (n % 2 != 0) throw n + " is odd";
    return n / 2;
}

void main() {
    try {
        print(half(8));
        print(half(7));
        print("nobody gets here");
    } catch (e) {
        print("Sorry:", e.getMessage());
    }

    print("12x".toInt(0));                  // 0, because this is no number
    int[] numbers = [1, 2, 3];
    try {
        print(numbers[5]);
    } catch (IndexException e) {
        print("there is no sixth number");
    }
}
```

```text
4
Sorry: 7 is odd
0
there is no sixth number
```

Mistakes in the program itself, such as an index that is too large, are better repaired than caught. The [debugger](debugger.md) stops at any line and shows all variables.

## 14. Files

```java
void main() {
    writeFile("shopping.txt", "milk\nbread\n");
    appendFile("shopping.txt", "apples\n");

    for (String line : readLines("shopping.txt")) print("-", line);
    print(readFile("shopping.txt").length(), "characters");
    deleteFile("shopping.txt");
    print(fileExists("shopping.txt"));
}
```

```text
- milk
- bread
- apples
18 characters
false
```

`\n` is the end of a line. [More about files](files.md)

**Try it:** write a program that prints a file with a number in front of each line.

## 15. A whole program

This one keeps a list of things to do. It remembers them in a file, so they are still there tomorrow. Below it stands what it prints if you type `add buy milk`, `add call Bo`, `done 1`, `clear` and `quit`:

```java
final String FILE = "todo.json";

class Task {
    String text;
    boolean isDone = false;
    Task(String text) { this.text = text; }
}

void show(List<Task> tasks) {
    if (tasks.isEmpty()) print("Nothing to do!");
    for (int i, Task t : tasks) print(i + 1, t.isDone ? "[x]" : "[ ]", t.text);
}

void main() {
    List<Task> tasks = fileExists(FILE) ? fromJson(readFile(FILE)) : [];
    print("add <text>, done <number>, clear or quit");
    while (String line = input()) {
        String command = line.split(" ")[0], rest = line.substring(command.length()).trim();
        switch (command) {
            case "add" -> tasks.add(new Task(rest));
            case "done" -> {
                int number = rest.toInt(0);
                if (number < 1 || number > tasks.size()) print("There is no such task.");
                else tasks[number - 1].isDone = true;
            }
            case "clear" -> tasks.removeIf(t -> t.isDone);
            case "quit" -> return;
            default -> print("I don't know", command);
        }
        show(tasks);
        writeFile(FILE, toJson(tasks));
    }
}
```

```text
add <text>, done <number>, clear or quit
1 [ ] buy milk
1 [ ] buy milk
2 [ ] call Bo
1 [x] buy milk
2 [ ] call Bo
1 [ ] call Bo
```

**Try it:** let `add` take a day as well, and show the tasks sorted by it.

## Solutions

There are always many ways. These are short ones.

Steps 1 and 2. The seconds in 100 years do not fit into an `int`, and `100L` makes it a `long`:

```java
void main() {
    print("Ann", 7 * 24 * 60);
    print(100L * 365 * 24 * 60 * 60);
}
```

```text
Ann 10080
3153600000
```

Steps 3 and 4:

```java
void main() {
    int a = input("First number: "), b = input("Second number: ");
    print("The sum is", a + b);
    print(a % 2 == 0 ? "The first one is even" : "The first one is odd");
}
```

Steps 5 and 6:

```java
int factorial(int n) {
    int result = 1;
    for (2 <= int i <= n) result *= i;
    return result;
}

void main() {
    for (1 <= int i <= 10) print("*".repeat(i));
    print(factorial(5));
}
```

Step 7:

```java
void main() {
    List<int> numbers = input(5);
    int above = 0;
    for (int n : numbers) if (n > mean(numbers)) above++;
    print(above);
}
```

Step 8 and 9:

```java
boolean isPalindrome(String word) {
    return word == word.reversed();
}

void main() {
    print(isPalindrome("level"), isPalindrome("lever"));

    TreeMap<char, int> count = [];          // a map that is sorted by its keys
    for (char c : "hello world") if (c.isLetter()) count[c]++;
    print(count);
}
```

```text
true false
{d=1, e=1, h=1, l=3, o=2, r=1, w=1}
```

Steps 10 and 11:

```java
record Rectangle(double width, double height) {
    double area() { return width * height; }
}

record Player(String name, int score) {}

void main() {
    print(new Rectangle(2, 3.5).area());

    List<Player> players = [new Player("Ann", 70), new Player("Bo", 30), new Player("Cy", 95)];
    print(players.filter(p -> p.score > 50).map(p -> p.name));
}
```

```text
7.0
[Ann, Cy]
```

Step 12, inside of `Account`:

```java
class Account {
    private int balance = 0;

    void deposit(int amount) { balance += amount; }

    boolean withdraw(int amount) {
        if (amount > balance) return false;
        balance -= amount;
        return true;
    }

    void transfer(Account to, int amount) {
        if (!withdraw(amount)) throw "not enough money";
        to.deposit(amount);
    }

    String toString() { return "balance " + balance; }
}

void main() {
    var ann = new Account(), bo = new Account();
    ann.deposit(50);
    ann.transfer(bo, 20);
    print(ann, bo);
}
```

```text
balance 30 balance 20
```

Step 14:

```java
void main() {
    writeFile("poem.txt", "Roses are red\nViolets are blue\n");
    for (int i, String line : readLines("poem.txt")) print(i + 1, line);
}
```

```text
1 Roses are red
2 Violets are blue
```

For step 15, `Task` needs one more field, such as `LocalDate day;`, and `add` can read it with `LocalDate.parse(...)`. See [dates](dates.md). Then `sort(tasks, t -> t.day)` sorts them.

## Where to go from here

- [Cheat sheet](cheat-sheet.md): everything on one page
- [Lists, sorting and counting](collections.md), [text](text.md), [numbers](numbers.md), [input](input.md), [files](files.md)
- [Functions as values, `memo` and `search`](references.md)
- [Web requests](web.md), [a web server](web-server.md), [JSON](json.md), [dates](dates.md), [threads](threads.md)
- [Programs with several files](projects.md)
- [Solved contest problems](../examples/contests/README.md), from easy to very hard

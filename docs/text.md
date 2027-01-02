# Text in Eer

There are two types for text:

| | `String` | `string` |
|---|---|---|
| Can the text change? | never, as in Java | yes, as in C++ |
| `b = a` | both are the same text | `b` gets a text of its own |
| Can it be `null`? | yes | no; a new one is empty |
| Good for | names, messages, keys, everything that stays as it is | building and editing text |

```java
void main() {
    string s = "Hello";
    s += " world";                      // adds to the end, without copying the rest
    s[0] = 'J';                         // changes one character
    s.insert(5, ",");
    print(s, s.length(), s[1]);         // Jello, world 12 e
}
```

## Both together

They turn into each other by themselves, and `==` compares the text:

```java
int count(String text) { return text.length(); }

void main() {
    string s = "abc";
    String fixed = s;                   // a String with the text of this moment
    s += 'd';
    print(fixed, s, count(s));          // abc abcd 4
    print(s == "abcd", fixed == s);     // true false
}
```

## One character after the other

```java
void main() {
    String s = "hello, world";
    int vowels = 0;
    for (char c : s) if ("aeiou".contains(c)) vowels++;
    print(vowels);                                          // 3
    print(s.count('l'), s.count("lo"), s.count(c -> c > 'm'));  // 3 1 4
    print("listen".sorted().equals("silent".sorted()));     // true, the same letters
    print(s.reversed());                                    // dlrow ,olleh
}
```

`contains`, `startsWith`, `endsWith` and `split` take a text or a character. With a character, `split('.')` needs no `\\.` as a pattern would.

`s[i]` reads a character of either; only a `string` can also change it.

`a + b` always gives a `String`, and `var s = "abc";` makes one too.

A `string` also has all methods of `String`. Those change nothing and give a new text, so store the result: `s = s.replace("a", "b");`. These do change it:

| | |
|---|---|
| `s += value` or `s.append(value)` | adds anything to the end |
| `s[i] = 'x'` | changes a character |
| `s.insert(at, value)` | puts something in between |
| `s.delete(from, to)`, `s.deleteCharAt(i)` | takes characters out |
| `s.reverse()` | turns it around |
| `s.setLength(n)`, `s.clear()` | cuts it, or empties it |

## Columns

`padLeft` and `padRight` fill a text up with spaces, or with another character, until it has a certain length:

```java
void main() {
    Map<String, int> stock = ["apples": 12, "figs": 3, "grapes": 150];
    for (String fruit, int count : stock) {
        print(fruit.padRight(8) + count.toString().padLeft(4));
    }
    print("7".padLeft(3, '0'));
}
```

```text
apples    12
figs       3
grapes   150
007
```

A text that is too long already stays as it is.

## Copies

A `string` is a value, like an `int`. A method gets a copy, so it cannot change the text of its caller. It can return the new one:

```java
string twice(string s) {
    s += s;                             // changes only the copy
    return s;
}

void main() {
    string a = "ab";
    string b = twice(a);
    print(a, b);                        // ab abab
}
```

A copy costs almost nothing at first. The text itself is only copied when one of the two changes, so passing a long `string` along is cheap. A change that would get lost, such as `list.get(0).append("x")`, is an error.

`string` takes the place of Java's `StringBuilder`, which only exists in `.java` files. There, in turn, is no `string`.

## Keep the result

A method such as `trim` gives a new text, and the old one stays as it is. `.=` stores the result where the old value was, like `+=` does for a sum:

```java
void main() {
    String name = "  ann ";
    name .= trim().toUpperCase();                  // name = name.trim().toUpperCase();
    print(name);                                   // ANN

    int[][] best = new int[2][2];
    best[0][1] .= max(7);                          // best[0][1] = max(best[0][1], 7);
    best[0][1] .= max(3);
    print(best[0][1]);                             // 7

    var numbers = [4, 1, 3];
    numbers .= filter(x -> x > 1);
    print(numbers);                                // [4, 3]
}
```

It works for everything that can be assigned to and everything that can be written after a dot. `best[0][1]` is looked up only once. A method that changes the object itself and gives nothing, such as `numbers.sort()`, needs a plain dot.

## Did it change?

`changed(...)` around an assignment tells if the variable holds something else than before:

```java
void main() {
    int best = 3;
    for (int score : [2, 7, 5, 9]) {
        if (changed(best .= max(score))) print("new record:", best);    // 7, then 9
    }

    String title = "Notes";
    if (changed(title = " Notes ".trim())) print("saved");              // it is the same, so nothing happens

    var ages = new HashMap<String, int>();
    print(changed(ages["Tim"] = 30), changed(ages["Tim"] = 30));        // true false
}
```

It works with `=`, `.=`, `??=` and with the likes of `+=`. Lists, arrays and records are compared by what is in them, which takes longer the more that is. The variable needs a value before. A list that was changed with `add` is still the same list: only the assignment counts.

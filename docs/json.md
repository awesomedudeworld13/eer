# JSON

`toJson` turns anything into JSON, and `fromJson` turns it back. There is nothing to prepare: any class works as it is.

```java
class Player {
    String name;
    int score = 100;
    List<String> items = new ArrayList<>();

    Player(String name) { this.name = name; }
}

void main() {
    var ada = new Player("Ada");
    ada.items.add("sword");

    String text = toJson(ada);
    print(text);                              // {"name":"Ada","score":100,"items":["sword"]}

    Player copy = fromJson(text);
    print(copy.name, copy.items);             // Ada [sword]
}
```

`fromJson` makes what the variable needs, so it can also be a `List<Player>`, an `int[]` or a `Map<String, Player>`. With [files](files.md), saving and loading takes one line each:

```java
record Settings(String theme = "dark", int volume = 5) {}

void main() {
    writeFile("settings.json", toJson(new Settings(volume = 7), pretty = true));    // one field per line
    Settings settings = fromJson(readFile("settings.json"));
    print(settings);                          // Settings[theme=dark, volume=7]
}
```

## JSON of any kind

Without a type, `fromJson` gives a `Json`, where `[ ]` goes from one part to the next:

```java
var json = fromJson("{\"players\": [{\"name\": \"Ada\", \"age\": 36}, {\"name\": \"Bob\"}]}");

print(json["players"][0]["name"]);            // Ada
for (Json player : json["players"]) {
    String name = player["name"].text();
    int age = player["age"].or(18);           // 18 if it is missing or null
    print(name, age, player.has("age"));
}
```

`toInt()`, `toLong()`, `toDouble()`, `toBoolean()`, `text()` and others give the value. `size()`, `keys()` and `has(name)` tell what is there. `fromJson` also takes a `Json`, so a part can become an object: `Player p = fromJson(json["players"][0]);`.

## What goes into the text

| In the program | In JSON |
|---|---|
| Fields, also private ones and those of the parents | An object with their names |
| Lists, sets, arrays | A list |
| `Map` | An object; the keys can be text, numbers or an `enum` |
| `enum`, dates, `UUID`, `char` | Text |
| `null`, an empty `Optional` | `null` |

Left out are `static` fields, lambdas, pointers and everything that is `transient`. `@Name` gives a field another name:

```java
class Account {
    @Name("first_name") String firstName = "";
    transient int visits = 0;                 // not saved
}

void main() {
    Account account = fromJson("{\"first_name\": \"Ada\"}");
    print(account.firstName, toJson(account));    // Ada {"first_name":"Ada"}
}
```

## Several classes in one list

If a class has a parent or an interface from your program, its name is written, too. So every object comes back as what it was:

```java
interface Shape { double area(); }
record Circle(double r) implements Shape { double area() -> Math.PI * r * r; }
record Square(double side) implements Shape { double area() -> side * side; }

void main() {
    List<Shape> shapes = List.of(new Circle(1), new Square(2));
    String text = toJson(shapes);
    print(text);                              // [{"class":"Circle","r":1.0},{"class":"Square","side":2.0}]

    List<Shape> again = fromJson(text);
    print(again[1].area());                   // 4.0
}
```

Only classes of your program can be made this way, whatever the text says.

## How an object is made

`fromJson` calls a constructor, so its checks still count. It takes the one without parameters, if there is one, and then sets the fields. Otherwise the parameters have to be called like the fields. A field that is not in the text keeps its first value, and names that the class does not know are ignored.

A number that is needed but missing, or a value of the wrong kind, throws a `JsonException` that says where:

```
JsonException: items[1].price should be a number, but is "free"
JsonException: line 3, column 14: expected `,` or `}`, but got `"`
```

# Programs with several files

A program starts with one file. `eer run main.eer` finds the others by itself.

## Files in the same folder

A class in the same folder needs no import, if the file has the same name as the class:

```
game/
    main.eer          void main() { new Player("Ada").move(3); }
    Player.eer        class Player { ... }
    Map.eer           class Map { ... }
```

`eer run game/main.eer` only loads the files whose classes are used. Classes may use each other in any direction. A class of your own goes before one of the standard library with the same name.

## Files in other folders

`import` names the folder and the file:

| Import | Loads |
|---|---|
| `import shapes.Circle;` | `shapes/Circle.eer` |
| `import shapes.*;` | all files in `shapes` |
| `import tools.texts;` | `tools/texts.eer`, with its classes, functions and variables |
| `import helpers;` | `helpers.eer` in the same folder, for functions that are in no class |

The path starts at the folder of the file with the import, or at the one of the main file. So `import tools.texts;` means the same in every file of a project. With `package shop.model;` at the top, as in Java, it can also start where the packages do.

If two folders have a class with the same name, a file gets the one that it imports, or the one beside it.

## Members without their class

`import static` works as in Java, for your classes and for the standard library:

```java
import static java.lang.Integer.MAX_VALUE;
import static java.util.Map.entry;

void main() {
    print(MAX_VALUE, entry("a", 1));
}
```

`import static Settings.*;` takes all static members. The functions of `Math` need neither an import nor `Math.` in front: `sqrt(2)`.

## Java projects

A `.java` file can be part of a program, too, next to `.eer` files or on its own. An existing project runs from its main class: `eer run src/com/shop/app/Main.java`. Its packages are found through the `package` lines.

Only the main file's `main` runs. Other files can have one for trying things out.

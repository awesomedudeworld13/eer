# Files in Eer

Every common job with a file takes one call:

```java
void main() {
    writeFile("notes.txt", "milk\n");                   // makes the file, or replaces it
    appendFile("notes.txt", "bread\n");                 // adds to the end

    print(readFile("notes.txt"));                       // all of it as a String
    for (String line : readLines("notes.txt")) print("-", line);

    writeFile("numbers.txt", List.of(1, 2, 3));         // each on a line of its own
    if (fileExists("numbers.txt")) deleteFile("numbers.txt");
    deleteFile("notes.txt");
}
```

| Call | Does |
|---|---|
| `readFile(path)` | gives the text of a file |
| `readLines(path)` | gives its lines as a `List<String>` |
| `readBytes(path)` | gives a `byte[]` |
| `writeFile(path, content)` | makes or replaces a file |
| `appendFile(path, content)` | adds to the end of a file, and makes it if there is none |
| `fileExists(path)` | tells whether there is a file or folder |
| `deleteFile(path)` | deletes a file or an empty folder, and tells whether there was one |
| `copyFile(from, to)`, `moveFile(from, to)` | replace a file that is already there |
| `fileSize(path)` | gives the number of bytes |
| `isFolder(path)`, `makeFolder(path)` | `makeFolder` also makes the folders around it |
| `tempFile(".txt")`, `tempFolder()` | make a new, empty one, and give its path |
| `listFiles(folder)` | gives the paths of everything in a folder; `listFiles()` is for the current one |

The content is text, a `byte[]`, or a list or other collection with one line for each item. Text is always UTF-8.

If something goes wrong, there is a `FileException` that names the file. Nobody has to catch it. `catch (e)` takes any exception, and `catch (FileException e)` only those of files:

```java
void main() {
    try {
        print(readFile("missing.txt"));
    } catch (e) {
        print("There is no", e.getMessage());
    }
}
```

With [`multithread`](threads.md#multithread), many files are read at the same time:

```java
void main() {
    writeFile("a.txt", "one");
    writeFile("b.txt", "two");
    List<String> texts = multithread(List.of("a.txt", "b.txt"), path -> readFile(path));
    print(texts);                                       // [one, two]
    multithread(List.of("a.txt", "b.txt"), path -> deleteFile(path));
}
```

For files that are too large to hold in memory, [`input.readFile(path)`](input.md) reads one value or line after the other. Java's classes, such as `Files` and `BufferedReader`, only exist in `.java` files.

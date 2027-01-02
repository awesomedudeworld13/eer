# A web server

`serve` needs a port and a lambda. What the lambda returns is the answer:

```java
void main() {
    serve(8080, request -> "Hello! You asked for " + request.path);
}
```

Run it and open `http://localhost:8080` in a browser. It goes on until you press Ctrl+C.

## Several addresses

With a `WebServer`, each address gets a lambda of its own:

```java
record Player(String name, int score = 0) {}

void main() {
    var players = [new Player("Ada", 36)];

    var server = new WebServer(8080);
    server.get("/", request -> Response.html("<h1>Players</h1>"));
    server.get("/players", request -> players);
    server.get("/players/{name}", request ->
        players.find(p -> p.name == request["name"]));
    server.post("/players", request -> {
        Player player = fromJson(request);
        players.add(player);
        return new Response(201, player);
    });
    server.files("/static", ".");             // everything in this folder, except for hidden files
    server.start();
}
```

There are also `put`, `delete`, `on(method, path, ...)`, and `otherwise(...)` for all the rest. `start()` runs the server in the background, and `stop()` ends it.

## What to return

| The lambda returns | The client gets |
|---|---|
| A `String` | Text, or JSON if it begins with `{` or `[` |
| Any other object, a list, a number | [JSON](json.md) |
| A `byte[]` | The bytes |
| `null` | Status 404, "not found" |
| `Response.html(text)` | A web page |
| `Response.file(path)` | A file |
| `Response.redirect(address)` | Another address to go to |
| `new Response(status, body, headers)` | Exactly this; `body` and `headers` can be left out |

If the lambda throws an exception, the client only learns that there was an error (status 500). What it was is printed where the server runs. JSON that does not fit your class is the mistake of the client, who gets status 400 and the reason.

[A board for tasks](../examples/board/README.md) is a whole program with a page, saved data and undo.

## What was asked

| | |
|---|---|
| `request["name"]` | A `{name}` from the address, or from `?name=...`, or a field of a form; `null` if there is none |
| `request.path`, `request.method`, `request.query` | Such as `/players`, `GET`, and a map of what comes after `?` |
| `fromJson(request)`, `request.json()`, `request.text()`, `request.bytes()` | What was sent along |
| `request.header("Cookie")` | A header |

Text that came from somebody else can contain HTML. Put it through `replace("&", "&amp;").replace("<", "&lt;")` before it goes into a page of yours.

## A trained model on the web

```java
record House(double size, double rooms) {}

void main() {
    var data = Dataset.parse("size,rooms,price\n50,2,100\n80,3,160\n100,4,200\n60,2,120\n", target = "price");
    var model = new LinearRegression();
    model.fit(data);

    var server = new WebServer(port = 0);     // any port that is free
    server.post("/price", request -> {
        House house = fromJson(request);
        return ["price": model.predict(house.size, house.rooms)];
    });
    server.start();

    // Any program can ask now. This one does it itself:
    var answer = fetch("http://localhost:" + server.port() + "/price", new House(70, 3)).json();
    print(round(answer["price"].toDouble()));
    server.stop();
}
```

With [`loadModel`](machine-learning.md), the model can come from a file, so the server does not have to train it.

## Threads and safety

- **One at a time.** The lambdas run one after the other, so they can use the same lists and maps without any locks. Slow clients do not hold up the others. If the lambdas themselves are slow, or call `fetch`, let several run at the same time: `new WebServer(8080, threads = 8)` or `serve(8080, ..., threads = 8)`. Then use a `ConcurrentHashMap` or `synchronized` for what they [share](threads.md).
- **Only this computer.** Others can reach the server with `host = "0.0.0.0"`.
- **No encryption.** For `https`, put a server such as Caddy or nginx in front of it.
- **Limits.** A request can bring 10 MB; `maxBody = 100_000_000` allows more. An answer is made in memory before it is sent.

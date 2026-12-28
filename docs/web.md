# Web requests

`fetch` gets something from the web:

```java
String page = fetch("https://api.example.com/hello").text();
print(page);
```

There are four ways to read the answer:

| | |
|---|---|
| `text()` | A `String` |
| `bytes()` | A `byte[]`, for pictures and other files |
| `json()` | A [`Json`](json.md), to look around in |
| `fromJson(answer)` | Objects of your own classes |

```java
record Player(String name, int score) {}

void main() {
    var json = fetch("https://api.example.com/players").json();
    print(json[0]["name"]);                   // Ada

    List<Player> players = fromJson(fetch("https://api.example.com/players"));
    print(players[1].score());                // 7

    writeFile("players.json", fetch("https://api.example.com/players").bytes());    // a download
}
```

Data to learn from can come from there, too:

```java
Dataset houses = Dataset.parse(fetch("https://api.example.com/houses.csv").text(), target = "price");
print(houses.rows());                        // 4
```

## Sending something

With a `body`, `fetch` sends it as a `POST` request. Any object turns into JSON:

```java
record Player(String name, int score) {}

void main() {
    var answer = fetch("https://api.example.com/players", new Player("Cy", 12));
    print(answer.status);                     // 201
}
```

Everything else has a name, and can be left out:

```java
String key = "secret";
fetch("https://api.example.com/echo",
    query = Map.of("city", "São Paulo"),      // goes to the end of the address, as ?city=S%C3%A3o%20Paulo
    headers = Map.of("Authorization", "Bearer " + key),
    method = "PUT",                           // otherwise GET, or POST with a body
    body = "some text",
    timeout = 5);                             // in seconds, for all of it; otherwise 30
```

Texts and `byte[]` are sent as they are. The header `Content-Type` is set to what fits, unless you give another one.

## When something goes wrong

If no answer comes, `fetch` throws a `WebException` that says why:

```
WebException: there is no server called exampel.com
WebException: api.example.com did not answer within 5.0 seconds
```

If the server answers with an error, `text()`, `bytes()` and `json()` throw one, too. So an error page never passes for the data. To handle this yourself, look at the `status` first:

```java
var answer = fetch("https://api.example.com/status/404");
if (answer.isOk()) print(answer.text());
else print(answer.status, answer.body());     // 404, and what the server says about it
```

`answer.header("Content-Type")` gives a header of the answer, and `answer.url` is where it came from after all redirects.

## Many at once

`fetch` waits for the answer. With [`multithread`](threads.md), several requests run at the same time:

```java
List<String> pages = List.of("hello", "players", "houses.csv");
List<Integer> sizes = multithread(pages, page -> fetch("https://api.example.com/" + page).text().length());
print(sizes);
```

## What it needs

On Windows, nothing: the system itself makes the requests. It also knows which certificates to trust, and uses the proxy of its settings, unless `https_proxy` or `http_proxy` is set.

On Linux, encryption is done by [libcurl](https://curl.se/libcurl/), which nearly every Linux computer has. It is loaded when the first request is made. Without it, `fetch` says how to install it, and everything else works as before. The usual variables `https_proxy` and `no_proxy` count here, too.

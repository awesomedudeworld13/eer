# A board for tasks

A web app in one program: cards in three columns, which you can add, edit, drag and search. Everybody who opens the page sees the same cards.

```
eer run examples/board/board.eer                  then open http://localhost:8080
eer run examples/board/board.eer team.log 9000    another file and port
eer build examples/board/board.eer -o board       one file to copy, with the page inside
```

| File | What is in it |
|---|---|
| `board.eer` | `main` |
| `Card.eer` | a card, and the change of a card |
| `Store.eer` | all cards, and the file that keeps them |
| `Site.eer` | what the server answers |
| `Page.eer` | the page, without any library |
| `check.eer` | asks the server everything that the page asks, as a test |

- **Saving:** each change adds a line to `board.log` before anybody sees it. If the program ends in the middle of a line, only that change is missing. At the start, the file is written anew, without the history.
- **Two people at once:** each card has a version. Whoever changes an old one is told so, and the newer one stays.
- **Undo** goes back to the start of the program, one change at a time, whoever made it.
- **Safety:** only this computer can reach the server, and there are no accounts. Other websites cannot change anything, since the server only takes JSON. Text from a card never becomes HTML.

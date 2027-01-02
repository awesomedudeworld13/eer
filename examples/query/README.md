# Questions about CSV files

A tool that answers questions in SQL about CSV files, as an example of a program with several files:

```
> select city, count(*) as n, round(avg(age), 1) as age from people where age >= 18 group by city order by n desc, city
city    n  age
------  -  ----
Lisbon  3  39.7
Kyoto   2  31.5
Lima    2    34
```

Run it on your own files:

```
eer run examples/query/query.eer "select * from 'people.csv' limit 5"
eer run examples/query/query.eer
```

Without a question it reads one from each line, and `.help` shows what there is: joins, `where`, `group by`, `having`, `order by`, `limit`, `distinct`, `case`, and functions such as `round`, `upper` and `coalesce`.

| File | What is in it |
|---|---|
| `query.eer` | `main` and the commands |
| `Token.eer` | takes a question apart into words and signs |
| `Expr.eer`, `Query.eer` | what a question consists of: a sealed interface with records |
| `Parser.eer` | makes a `Query` out of the words |
| `Value.eer` | what an expression gives for each row: a lambda |
| `Table.eer` | reads CSV files and prints tables |
| `Runner.eer` | joins, groups and sorts |

8000 random questions about random tables, with missing values, had the same answers as in SQLite. Two things are different: numbers always have fractions, so `7 / 2` is 3.5, and comparing a text with a number is a mistake.

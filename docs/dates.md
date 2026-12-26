# Dates and times

The classes of Java's `java.time` work the same: `LocalDate`, `LocalTime`, `LocalDateTime`, `Instant`, `Duration`, `Period`, `DayOfWeek`, `Month`, `ChronoUnit` and `DateTimeFormatter`. Nothing needs an import, and the common things are shorter:

```java
void main() {
    print(today(), now());                                  // the date, and the date with the time

    var start = LocalDate.of(2026, 1, 31);
    var end = LocalDate.parse("24.12.2026", "dd.MM.yyyy");
    print(end.format("EEEE, d MMMM yyyy"));                 // Thursday, 24 December 2026

    if (start < end) print("in order");
    print(start.plusMonths(1), start.getDayOfWeek());       // 2026-02-28 SATURDAY
    print(end - start);                                     // P10M24D: 10 months and 24 days
    print(ChronoUnit.DAYS.between(start, end));             // 327
}
```

To measure how long something takes:

```java
void main() {
    var start = Instant.now();
    long total = 0;
    for (int i = 0; i < 1_000_000; i++) total += i;
    Duration took = Instant.now() - start;
    print(total, took.toMillis() < 1000);
}
```

`+` and `-` take a `Duration` (hours, minutes, seconds) or a `Period` (years, months, days), and `<`, `>`, `<=` and `>=` compare. Java has `plus`, `minus`, `isBefore` and `isAfter` for this; they are there too.

## The letters of a format

| Letters | Meaning | Example |
| --- | --- | --- |
| `yyyy`, `yy` | Year | 2026, 26 |
| `M`, `MM`, `MMM`, `MMMM` | Month | 7, 07, Jul, July |
| `d`, `dd` | Day of the month | 5, 05 |
| `EEE`, `EEEE` | Day of the week | Tue, Tuesday |
| `D` | Day of the year | 186 |
| `H`, `HH` | Hour from 0 to 23 | 9, 09 |
| `h`, `a` | Hour from 1 to 12, and AM or PM | 9 PM |
| `m`, `s`, `SSS` | Minute, second, thousandths | 5, 7, 042 |
| `'text'` | Text as it is | |
| `[` `]` | A part that may be missing when reading | |

## What is not there

Time zones other than the computer's own (`ZonedDateTime`, `ZoneId`), `Clock`, `YearMonth` and `Year`. Names of months and days are in English.

Java 21 has a mistake in `LocalDateTime.plus(n, ChronoUnit.HALF_DAYS)`: from 256 half days on, it adds too few days. Eer adds the right number.

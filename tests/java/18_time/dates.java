// style: class
import java.time.*;
import java.time.format.*;
import java.time.temporal.*;
import java.util.*;
import java.util.stream.*;

// Dates, times and durations: many random ones, and all kinds of mistakes.
public class Main {
    static long hash = 7;
    static int shown = 0;

    static void add(Object o) { hash = hash * 31 + String.valueOf(o).hashCode() + (o == null || o instanceof Enum ? 0 : o.hashCode()); }

    interface Action { Object run(); }
    static void attempt(Action action) {
        try {
            System.out.println(action.run());
        } catch (DateTimeParseException e) {
            System.out.println("parse: " + e.getMessage() + " @" + e.getErrorIndex());
        } catch (DateTimeException e) {
            System.out.println(e.getClass().getSimpleName() + ": " + e.getMessage());
        } catch (ArithmeticException e) {
            System.out.println(e.getMessage());
        } catch (IllegalArgumentException e) {
            System.out.println("argument: " + e.getMessage());
        }
    }

    public static void main(String[] args) {
        Random random = new Random(3);
        String[] patterns = {"dd.MM.yyyy HH:mm:ss", "EEEE, d MMMM yyyy", "EEE MMM dd yy", "h:mm a", "yyyyMMddHHmmss", "K k H m s", "D/uuuu", "HH:mm:ss.SSS", "'it''s' yyyy", "MMMMM EEEEE", "n S", "[yyyy-][MM]"};
        for (int i = 0; i < 3000; i++) {
            LocalDate a = LocalDate.ofEpochDay(random.nextInt(1000000) - 500000), b = LocalDate.ofEpochDay(random.nextInt(60000) - 30000);
            LocalTime t = LocalTime.ofNanoOfDay(random.nextInt(86400000) * (i % 2 == 0 ? 1000000L : 1000000000L) % 86400000000000L);
            LocalTime u = LocalTime.of(random.nextInt(24), random.nextInt(60), i % 3 == 0 ? 0 : random.nextInt(60), i % 5 == 0 ? random.nextInt(1000000000) : 0);
            LocalDateTime x = a.atTime(t), y = LocalDateTime.of(b, u);
            int n = random.nextInt(4000) - 2000;
            long big = random.nextLong() >> (10 + random.nextInt(40));
            add(a); add(t); add(x); add(a.toEpochDay()); add(a.getDayOfWeek()); add(a.getDayOfYear()); add(a.lengthOfMonth()); add(a.isLeapYear());
            add(a.plusDays(n)); add(a.plusWeeks(n)); add(a.plusMonths(n)); add(a.plusYears(n)); add(a.minusMonths(n));
            add(a.until(b)); add(b.until(a)); add(Period.between(a, b).normalized()); add(a.compareTo(b)); add(a.isBefore(b));
            add(a.plus(a.until(b)).equals(b));
            add(a.withMonth(1 + random.nextInt(12))); add(a.withYear(2000 + n)); add(a.getMonth().plus(n)); add(a.getDayOfWeek().minus(n));
            add(t.plusHours(n)); add(t.plusMinutes(n)); add(t.plusSeconds(big)); add(t.plusNanos(big)); add(t.compareTo(u)); add(t.toSecondOfDay());
            add(x.plusHours(n)); add(x.plusMinutes(n)); add(x.plusSeconds(big >> 16)); add(x.plusNanos(big)); add(x.minusDays(n)); add(x.compareTo(y));
            add(x.truncatedTo(ChronoUnit.HOURS)); add(u.truncatedTo(ChronoUnit.MILLIS));
            for (ChronoUnit unit : new ChronoUnit[] {ChronoUnit.MILLIS, ChronoUnit.SECONDS, ChronoUnit.MINUTES, ChronoUnit.HOURS, ChronoUnit.HALF_DAYS, ChronoUnit.DAYS, ChronoUnit.WEEKS, ChronoUnit.MONTHS, ChronoUnit.YEARS, ChronoUnit.DECADES, ChronoUnit.CENTURIES}) {
                add(unit.between(x, y));
                // Java 21 has a mistake here: it counts 256 half days as one day.
                if (unit != ChronoUnit.HALF_DAYS) add(x.plus(n, unit));
                if (unit.isDateBased()) add(unit.between(a, b)); else add(unit.between(t, u));
            }
            Duration d = Duration.between(x, y), e = Duration.ofSeconds(random.nextInt(200000) - 100000, random.nextInt(2000000000) - 1000000000);
            add(d); add(e); add(d.plus(e)); add(d.minus(e)); add(e.negated()); add(e.abs()); add(e.multipliedBy(n)); add(e.dividedBy(7)); add(d.toHours()); add(e.toMillis()); add(e.toNanos());
            add(e.toHoursPart()); add(e.toMinutesPart()); add(e.toSecondsPart()); add(e.toMillisPart()); add(e.isNegative()); add(d.compareTo(e)); add(d.dividedBy(Duration.ofSeconds(3, 5)));
            add(Duration.parse(e.toString()).equals(e)); add(x.plus(e)); add(t.minus(e));
            Instant m = Instant.ofEpochSecond(big >> 16, random.nextInt()), o = Instant.ofEpochMilli(big >> 8);
            add(m); add(o); add(m.toEpochMilli()); add(m.plus(e)); add(Duration.between(o, m)); add(m.isBefore(o)); add(m.until(o, ChronoUnit.MILLIS)); add(m.plusMillis(n)); add(m.plus(n, ChronoUnit.HOURS));
            if (m.getEpochSecond() < 200000000000L && m.getEpochSecond() > -60000000000L) add(Instant.parse(m.toString()).equals(m));
            add(LocalDate.parse(a.toString()).equals(a)); add(LocalDateTime.parse(x.toString()).equals(x)); add(LocalTime.parse(u.toString()).equals(u));
            for (String p : patterns) {
                DateTimeFormatter f = DateTimeFormatter.ofPattern(p, Locale.US);
                String text = y.format(f);
                add(text);
                if (i == 0 || i == 1) System.out.println(text);
            }
            DateTimeFormatter f = DateTimeFormatter.ofPattern(patterns[0]), g = DateTimeFormatter.ofPattern(patterns[4]), h = DateTimeFormatter.ofPattern(patterns[1], Locale.US);
            add(LocalDateTime.parse(y.format(f), f)); add(LocalDateTime.parse(y.format(g), g)); add(LocalDate.parse(b.format(h), h));
            if (i % 300 == 0) System.out.println(x + " " + y + " " + d + " " + e + " " + a.until(b) + " " + m + " " + hash);
        }
        System.out.println(hash);

        attempt(() -> LocalDate.of(2023, 2, 29));
        attempt(() -> LocalDate.of(2023, 4, 31));
        attempt(() -> LocalDate.of(2023, 13, 1));
        attempt(() -> LocalDate.of(2023, 1, 32));
        attempt(() -> LocalDate.ofYearDay(2023, 366));
        attempt(() -> LocalDate.ofYearDay(2024, 366));
        attempt(() -> LocalTime.of(24, 0));
        attempt(() -> LocalTime.of(23, 60));
        attempt(() -> Month.of(0));
        attempt(() -> DayOfWeek.of(8));
        attempt(() -> LocalDate.parse("2024-02-30"));
        attempt(() -> LocalDate.parse("2024-13-01"));
        attempt(() -> LocalDate.parse("2024-1-01"));
        attempt(() -> LocalDate.parse("hello"));
        attempt(() -> LocalDate.parse("2024-01-01x"));
        attempt(() -> LocalDate.parse(""));
        attempt(() -> LocalTime.parse("25:00"));
        attempt(() -> LocalTime.parse("12:3"));
        attempt(() -> LocalTime.parse("12:30:"));
        attempt(() -> LocalDateTime.parse("2024-01-01 10:00"));
        attempt(() -> LocalDate.parse("30.02.2023", DateTimeFormatter.ofPattern("dd.MM.yyyy")));
        attempt(() -> LocalDate.parse("32.02.2023", DateTimeFormatter.ofPattern("dd.MM.yyyy")));
        attempt(() -> LocalDate.parse("1/2/23", DateTimeFormatter.ofPattern("d/M/yy")));
        attempt(() -> LocalTime.parse("3:05 PM", DateTimeFormatter.ofPattern("h:mm a", Locale.US)));
        attempt(() -> LocalTime.parse("12:05 AM", DateTimeFormatter.ofPattern("h:mm a", Locale.US)));
        attempt(() -> LocalTime.parse("13:05 AM", DateTimeFormatter.ofPattern("h:mm a", Locale.US)));
        attempt(() -> LocalDate.parse("20240229", DateTimeFormatter.BASIC_ISO_DATE));
        attempt(() -> LocalDate.of(2024, 1, 1).format(DateTimeFormatter.ofPattern("HH")));
        attempt(() -> LocalTime.of(1, 1).format(DateTimeFormatter.ofPattern("yyyy")));
        attempt(() -> DateTimeFormatter.ofPattern("yyyy 'open"));
        attempt(() -> DateTimeFormatter.ofPattern("HHH"));
        attempt(() -> DateTimeFormatter.ofPattern("b"));
        attempt(() -> LocalDate.of(2024, 1, 1).plus(1, ChronoUnit.HOURS));
        attempt(() -> LocalTime.of(1, 1).plus(1, ChronoUnit.DAYS));
        attempt(() -> ChronoUnit.HOURS.between(LocalDate.EPOCH, LocalDate.EPOCH));
        attempt(() -> Instant.EPOCH.plus(1, ChronoUnit.MONTHS));
        attempt(() -> Duration.ofDays(Long.MAX_VALUE));
        attempt(() -> Duration.ofHours(1).dividedBy(0));
        attempt(() -> Duration.parse("1h"));
        attempt(() -> Duration.parse("PT"));
        attempt(() -> Duration.parse("P1DT2H3M4.5S"));
        attempt(() -> Duration.parse("-PT-0.5S"));
        attempt(() -> Period.parse("P1Y2M3W4D"));
        attempt(() -> Period.parse("P"));
        attempt(() -> LocalDate.MAX.plusDays(100));
        attempt(() -> LocalDate.of(12345, 1, 1) + " " + LocalDate.of(-5, 1, 1) + " " + LocalDate.MIN + " " + LocalDateTime.MAX);
        attempt(() -> LocalDate.of(2024, 2, 27).datesUntil(LocalDate.of(2024, 3, 2)).map(LocalDate::getDayOfMonth).collect(Collectors.toList()));
        attempt(() -> new TreeSet<>(List.of(LocalDate.of(2024, 5, 1), LocalDate.of(2023, 5, 1), LocalDate.of(2024, 4, 30))));
        attempt(() -> DayOfWeek.FRIDAY.getDisplayName(TextStyle.SHORT, Locale.US) + Month.MAY.getDisplayName(TextStyle.FULL, Locale.US));
        attempt(() -> Duration.ofMillis(-1500) + " " + Duration.ofSeconds(-60) + " " + Duration.ofMillis(-500) + " " + Duration.ofMinutes(90) + " " + ChronoUnit.HALF_DAYS + " " + ChronoUnit.WEEKS.getDuration());
        for (Month month : Month.values()) System.out.print(month.length(true) + month.firstDayOfYear(false) + " ");
        System.out.println();
        switch (LocalDate.of(2026, 12, 26).getDayOfWeek()) {
            case SATURDAY, SUNDAY -> System.out.println("weekend");
            default -> System.out.println("work");
        }
    }
}

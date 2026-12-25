// style: top-level
import java.util.*;

enum Weekday {
    MONDAY, TUESDAY, WEDNESDAY, THURSDAY, FRIDAY, SATURDAY, SUNDAY;

    boolean isWeekend() { return ordinal() >= SATURDAY.ordinal(); }

    String shortName() { return name().charAt(0) + name().substring(1, 3).toLowerCase(); }
}

record Date(int year, int month, int day) implements Comparable<Date> {
    Date {
        if (month < 1 || month > 12) throw new IllegalArgumentException("month " + month);
        if (day < 1 || day > length(year, month)) throw new IllegalArgumentException("day " + day + " in " + year + "-" + month);
    }

    static boolean isLeap(int year) { return year % 4 == 0 && year % 100 != 0 || year % 400 == 0; }

    static int length(int year, int month) {
        return switch (month) {
            case 2 -> isLeap(year) ? 29 : 28;
            case 4, 6, 9, 11 -> 30;
            default -> 31;
        };
    }

    static Date parse(String s) {
        String[] parts = s.split("-");
        if (parts.length != 3) throw new IllegalArgumentException("not a date: " + s);
        return new Date(Integer.parseInt(parts[0]), Integer.parseInt(parts[1]), Integer.parseInt(parts[2]));
    }

    // Days since 1970-01-01. The year starts in March here, so that the leap day comes last.
    long toDays() {
        int y = month <= 2 ? year - 1 : year;
        int era = Math.floorDiv(y, 400);
        int yearOfEra = y - era * 400;
        int dayOfYear = (153 * (month + (month > 2 ? -3 : 9)) + 2) / 5 + day - 1;
        return era * 146097L + yearOfEra * 365 + yearOfEra / 4 - yearOfEra / 100 + dayOfYear - 719468;
    }

    static Date ofDays(long days) {
        days += 719468;
        long era = Math.floorDiv(days, 146097L);
        int dayOfEra = (int) (days - era * 146097);
        int yearOfEra = (dayOfEra - dayOfEra / 1460 + dayOfEra / 36524 - dayOfEra / 146096) / 365;
        int dayOfYear = dayOfEra - (365 * yearOfEra + yearOfEra / 4 - yearOfEra / 100);
        int m = (5 * dayOfYear + 2) / 153;
        int month = m < 10 ? m + 3 : m - 9;
        return new Date((int) (yearOfEra + era * 400) + (month <= 2 ? 1 : 0), month, dayOfYear - (153 * m + 2) / 5 + 1);
    }

    Date plusDays(long days) { return ofDays(toDays() + days); }

    // The last day of a shorter month when the day does not exist there
    Date plusMonths(int months) {
        int total = year * 12 + month - 1 + months;
        int y = Math.floorDiv(total, 12);
        int m = Math.floorMod(total, 12) + 1;
        return new Date(y, m, Math.min(day, length(y, m)));
    }

    Weekday weekday() { return Weekday.values()[(int) Math.floorMod(toDays() + 3, 7L)]; }

    int dayOfYear() { return (int) (toDays() - new Date(year, 1, 1).toDays()) + 1; }

    // The week of a year belongs to the year that has its Thursday.
    int week() { return (plusDays(3 - weekday().ordinal()).dayOfYear() - 1) / 7 + 1; }

    @Override
    public int compareTo(Date o) { return Long.compare(toDays(), o.toDays()); }

    @Override
    public String toString() { return String.format("%04d-%02d-%02d", year, month, day); }
}

Date easter(int year) {
    int a = year % 19, b = year / 100, c = year % 100;
    int h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    int l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    int m = (a + 11 * h + 22 * l) / 451;
    int n = h + l - 7 * m + 114;
    return new Date(year, n / 31, n % 31 + 1);
}

void showMonth(int year, int month) {
    System.out.printf("%d-%02d%n", year, month);
    StringBuilder line = new StringBuilder();
    for (Weekday w : Weekday.values()) line.append(w.shortName(), 0, 2).append(' ');
    line.append('\n').append("   ".repeat(new Date(year, month, 1).weekday().ordinal()));
    for (int day = 1; day <= Date.length(year, month); day++) {
        line.append(String.format("%2d", day));
        boolean last = new Date(year, month, day).weekday() == Weekday.SUNDAY;
        line.append(last ? '\n' : ' ');
    }
    for (String s : line.toString().split("\n")) System.out.println("|" + s + " ".repeat(Math.max(0, 21 - s.length())) + "|");
}

String clock(long seconds) {
    String text = String.format("%d:%02d:%02d", seconds / 3600 % 24, seconds / 60 % 60, seconds % 60);
    return seconds >= 86400 ? seconds / 86400 + "d " + text : text;
}

void main() {
    String[] dates = {"1970-01-01", "2000-02-29", "2024-12-31", "1969-12-31", "1600-01-01", "0001-01-01", "2038-01-19"};
    for (String s : dates) {
        Date d = Date.parse(s);
        System.out.println(d + " " + d.weekday() + " " + d.toDays() + " day " + d.dayOfYear() + " week " + d.week() + " "
            + d.equals(Date.ofDays(d.toDays())));
    }
    for (String s : new String[] {"2023-02-29", "1900-02-29", "2024-13-01", "2024-04-31", "2024-01", "2024-1x-01"}) {
        try {
            System.out.println(Date.parse(s));
        } catch (NumberFormatException e) {
            System.out.println(s + ": " + e.getMessage());
        } catch (IllegalArgumentException e) {
            System.out.println("wrong: " + e.getMessage());
        }
    }

    // Counting day by day must give the same as the formulas.
    int wrong = 0;
    int year = 1896, month = 1, day = 1;
    long first = new Date(year, month, day).toDays();
    for (long n = first; n < first + 60_000; n++) {
        Date d = Date.ofDays(n);
        if (d.year() != year || d.month() != month || d.day() != day || d.toDays() != n) wrong++;
        if (++day > Date.length(year, month)) {
            day = 1;
            if (++month > 12) {
                month = 1;
                year++;
            }
        }
    }
    System.out.println("wrong " + wrong + ", ended in " + year);

    Date d = new Date(2024, 1, 31);
    System.out.println(d.plusMonths(1) + " " + d.plusMonths(13) + " " + d.plusMonths(-2) + " " + d.plusMonths(-13) + " "
        + d.plusDays(30) + " " + d.plusDays(-31));
    System.out.println(new Date(2024, 12, 25).toDays() - d.toDays() + " days, " + d.compareTo(new Date(2024, 2, 1)) + " " + d);
    showMonth(2024, 2);
    showMonth(2021, 2);

    int[] thirteenth = new int[7];
    for (int y = 2000; y < 2400; y++) for (int m = 1; m <= 12; m++) thirteenth[new Date(y, m, 13).weekday().ordinal()]++;
    System.out.println(Arrays.toString(thirteenth));
    int weekends = 0;
    for (Date each = new Date(2024, 1, 1); each.year() == 2024; each = each.plusDays(1)) {
        if (each.weekday().isWeekend()) weekends++;
    }
    System.out.println(weekends + " " + easter(2024) + " " + easter(2025) + " " + easter(1961) + " " + easter(2100));
    System.out.println(clock(0) + " " + clock(3661) + " " + clock(86399) + " " + clock(200_000));
}

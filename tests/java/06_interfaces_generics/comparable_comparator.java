// style: top-level
import java.util.*;

class Song implements Comparable<Song> {
    final String title;
    final String artist;
    final int seconds;

    Song(String title, String artist, int seconds) {
        this.title = title;
        this.artist = artist;
        this.seconds = seconds;
    }

    // The natural order: by artist, then by title.
    @Override
    public int compareTo(Song other) {
        int byArtist = artist.compareTo(other.artist);
        return byArtist != 0 ? byArtist : title.compareTo(other.title);
    }

    @Override
    public String toString() {
        return artist + "/" + title + " " + seconds / 60 + ":" + (seconds % 60 < 10 ? "0" : "") + seconds % 60;
    }
}

class ByLength implements Comparator<Song> {
    @Override
    public int compare(Song a, Song b) { return a.seconds - b.seconds; }
}

class Reversed<T> implements Comparator<T> {
    private final Comparator<T> inner;

    Reversed(Comparator<T> inner) { this.inner = inner; }

    public int compare(T a, T b) { return inner.compare(b, a); }
}

class CardOrder implements Comparator<String> {
    private final String order;
    int calls = 0;

    CardOrder(String order) { this.order = order; }

    public int compare(String a, String b) {
        calls++;
        return Integer.compare(order.indexOf(a.charAt(0)), order.indexOf(b.charAt(0)));
    }
}

<T> void selectionSort(List<T> list, Comparator<T> order) {
    for (int i = 0; i < list.size() - 1; i++) {
        int smallest = i;
        for (int j = i + 1; j < list.size(); j++) {
            if (order.compare(list.get(j), list.get(smallest)) < 0) smallest = j;
        }
        T t = list.get(i);
        list.set(i, list.get(smallest));
        list.set(smallest, t);
    }
}

<T extends Comparable<T>> boolean ordered(List<T> list) {
    for (int i = 1; i < list.size(); i++) if (list.get(i - 1).compareTo(list.get(i)) > 0) return false;
    return true;
}

void main() {
    List<Song> songs = new ArrayList<>();
    songs.add(new Song("Blue", "Nora", 185));
    songs.add(new Song("Again", "Zed", 65));
    songs.add(new Song("Alone", "Nora", 301));
    songs.add(new Song("Zebra", "Abe", 65));
    System.out.println(ordered(songs) + " " + songs);

    Collections.sort(songs);
    System.out.println(ordered(songs) + " " + songs);
    Collections.sort(songs, new ByLength());
    System.out.println("by length " + songs);
    songs.sort(new Reversed<>(new ByLength()));
    System.out.println("longest first " + songs);
    songs.sort(null);
    System.out.println("natural again " + songs.get(0) + ", " + songs.get(3));
    System.out.println(songs.get(0).compareTo(songs.get(1)) < 0);
    System.out.println(songs.get(2).compareTo(songs.get(2)));
    System.out.println("shortest " + Collections.min(songs, new ByLength()) + ", longest "
        + Collections.max(songs, new ByLength()));
    System.out.println("first " + Collections.min(songs) + ", last " + Collections.max(songs));

    List<String> cards = new ArrayList<>(Arrays.asList("Q1", "A1", "7", "K", "Q2", "J", "A2"));
    CardOrder order = new CardOrder("23456789TJQKA");
    selectionSort(cards, order);
    System.out.println(cards + " after " + order.calls + " comparisons");
    Collections.sort(cards, new Reversed<>(order));
    System.out.println(cards);

    TreeMap<Song, String> notes = new TreeMap<>();
    for (Song s : songs) notes.put(s, "note" + s.seconds);
    notes.put(new Song("Blue", "Nora", 0), "replaced, because the order calls them equal");
    System.out.println(notes.size() + " " + notes.firstKey() + " " + notes.get(new Song("Blue", "Nora", 9)));
    PriorityQueue<Song> queue = new PriorityQueue<>(new ByLength().thenComparing(new Reversed<Song>(Comparator.naturalOrder())));
    queue.addAll(songs);
    while (!queue.isEmpty()) System.out.print(queue.poll().title + " ");
    System.out.println();

    Integer[] numbers = {3, 10, 2, 33, 1};
    Arrays.sort(numbers, new Reversed<Integer>(Comparator.naturalOrder()));
    System.out.println(Arrays.toString(numbers));
    Arrays.sort(numbers, (a, b) -> String.valueOf(a).compareTo(String.valueOf(b)));
    System.out.println(Arrays.toString(numbers));
}

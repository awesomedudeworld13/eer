// style: top-level
import java.util.*;

enum Suit { CLUBS, DIAMONDS, HEARTS, SPADES }

enum Rank {
    TWO(2), JACK(10), QUEEN(10), KING(10), ACE(11);

    final int points;

    Rank(int points) { this.points = points; }
}

record Card(Rank rank, Suit suit) {
    @Override
    public String toString() { return rank.name().charAt(0) + "" + suit.name().charAt(0); }
}

void main() {
    // Enum maps and sets keep the order of the declaration.
    EnumMap<Suit, Integer> counts = new EnumMap<>(Suit.class);
    System.out.println(counts + " " + counts.size() + " " + counts.get(Suit.HEARTS));
    counts.put(Suit.SPADES, 1);
    counts.put(Suit.CLUBS, 5);
    counts.put(Suit.HEARTS, 3);
    counts.merge(Suit.CLUBS, 10, Integer::sum);
    System.out.println(counts + " " + counts.containsKey(Suit.DIAMONDS) + " " + counts.getOrDefault(Suit.DIAMONDS, 0));
    for (Map.Entry<Suit, Integer> e : counts.entrySet()) System.out.print(e.getKey().ordinal() + ":" + e.getValue() + " ");
    counts.remove(Suit.SPADES);
    System.out.println(counts.keySet() + " " + counts.values());

    EnumSet<Suit> red = EnumSet.of(Suit.HEARTS, Suit.DIAMONDS);
    System.out.println(red + " " + red.contains(Suit.CLUBS) + " " + EnumSet.complementOf(red));
    System.out.println(EnumSet.allOf(Rank.class) + " " + EnumSet.noneOf(Suit.class) + " " + EnumSet.range(Rank.JACK, Rank.KING));
    red.add(Suit.CLUBS);
    red.add(Suit.CLUBS);
    red.remove(Suit.HEARTS);
    System.out.println(red + " " + red.size());

    // Enums as keys of the ordinary maps.
    Map<Suit, List<Card>> bySuit = new TreeMap<>();
    List<Card> deck = new ArrayList<>();
    for (Suit s : Suit.values()) for (Rank r : Rank.values()) deck.add(new Card(r, s));
    for (int i = 0; i < deck.size(); i += 3) {
        Card c = deck.get(i);
        bySuit.computeIfAbsent(c.suit(), k -> new ArrayList<>()).add(c);
    }
    System.out.println(bySuit);
    Map<Rank, String> names = new HashMap<>();
    for (Rank r : Rank.values()) names.put(r, r.name().toLowerCase());
    System.out.println(names.get(Rank.ACE) + " " + names.size() + " " + names.containsKey(Rank.TWO));
    Set<Card> hand = new HashSet<>(List.of(new Card(Rank.ACE, Suit.SPADES), new Card(Rank.TWO, Suit.HEARTS)));
    System.out.println(hand.contains(new Card(Rank.ACE, Suit.SPADES)) + " " + hand.contains(new Card(Rank.ACE, Suit.CLUBS)));

    List<Suit> suits = new ArrayList<>(List.of(Suit.SPADES, Suit.CLUBS, Suit.HEARTS, Suit.CLUBS));
    Collections.sort(suits);
    System.out.println(suits + " " + Collections.max(suits) + " " + suits.indexOf(Suit.HEARTS) + " "
        + Collections.frequency(suits, Suit.CLUBS));
    suits.sort(Comparator.reverseOrder());
    System.out.println(suits);
    deck.sort(Comparator.comparing(Card::rank).thenComparing(Card::suit, Comparator.reverseOrder()));
    System.out.println(deck.subList(0, 6));
    TreeSet<Rank> ranks = new TreeSet<>(List.of(Rank.KING, Rank.TWO, Rank.QUEEN));
    System.out.println(ranks + " " + ranks.first() + " " + ranks.higher(Rank.JACK));

    int points = 0;
    for (Card c : deck) points += c.rank().points;
    System.out.println("points " + points);
    int[][] table = new int[Suit.values().length][Rank.values().length];
    for (Card c : deck) table[c.suit().ordinal()][c.rank().ordinal()] += c.rank().points;
    System.out.println(Arrays.toString(table[Suit.DIAMONDS.ordinal()]));

    Map<Suit, EnumMap<Rank, Integer>> nested = new EnumMap<>(Suit.class);
    for (Card c : deck) nested.computeIfAbsent(c.suit(), s -> new EnumMap<>(Rank.class)).merge(c.rank(), 1, Integer::sum);
    System.out.println(nested.get(Suit.CLUBS) + " " + nested.size());
}

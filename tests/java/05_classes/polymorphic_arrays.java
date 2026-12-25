// style: top-level
// One array, many classes: every call finds the method of the actual object.

class Employee {
    protected final String name;
    protected final int salary;

    Employee(String name, int salary) {
        this.name = name;
        this.salary = salary;
    }

    int pay(int month) { return salary; }

    String title() { return "employee"; }

    public String toString() { return title() + " " + name; }
}

class Manager extends Employee {
    private final Employee[] team;

    Manager(String name, int salary, Employee... team) {
        super(name, salary);
        this.team = team;
    }

    @Override
    int pay(int month) { return super.pay(month) + 100 * team.length; }

    @Override
    String title() { return "manager of " + team.length; }

    int teamCost(int month) {
        int cost = pay(month);
        for (Employee e : team) cost += e instanceof Manager m ? m.teamCost(month) : e.pay(month);
        return cost;
    }
}

class Seller extends Employee {
    private final int[] sales;

    Seller(String name, int salary, int... sales) {
        super(name, salary);
        this.sales = sales;
    }

    @Override
    int pay(int month) { return salary + (month < sales.length ? sales[month] / 10 : 0); }

    @Override
    String title() { return "seller"; }
}

class Intern extends Employee {
    Intern(String name) { super(name, 500); }

    @Override
    int pay(int month) { return month >= 3 ? 0 : super.pay(month); }

    @Override
    String title() { return month(name) + "-letter intern"; }

    private int month(String s) { return s.length(); }
}

class Item {
    String describe() { return "item"; }
}

class Wrapped extends Item {
    private final Item inner;
    private final String wrapping;

    Wrapped(Item inner, String wrapping) {
        this.inner = inner;
        this.wrapping = wrapping;
    }

    @Override
    String describe() { return wrapping + "(" + inner.describe() + ")"; }
}

class Command {
    void run(StringBuilder out) { out.append('.'); }
}

class Say extends Command {
    private final String text;

    Say(String text) { this.text = text; }

    @Override
    void run(StringBuilder out) { out.append(text); }
}

class Times extends Command {
    private final int n;
    private final Command[] body;

    Times(int n, Command... body) {
        this.n = n;
        this.body = body;
    }

    @Override
    void run(StringBuilder out) { for (int i = 0; i < n; i++) for (Command c : body) c.run(out); }
}

void main() {
    Seller ann = new Seller("Ann", 1000, 500, 3000, 0);
    Intern bob = new Intern("Bob");
    Employee cid = new Employee("Cid", 1500);
    Manager dan = new Manager("Dan", 2000, ann, bob);
    Manager eva = new Manager("Eva", 3000, dan, cid);
    Employee[] staff = {ann, bob, cid, dan, eva};

    for (Employee e : staff) {
        StringBuilder line = new StringBuilder(e.toString()).append(':');
        for (int month = 0; month < 4; month++) line.append(' ').append(e.pay(month));
        System.out.println(line);
    }
    int total = 0;
    int managers = 0;
    int sellers = 0;
    for (Employee e : staff) {
        total += e.pay(1);
        if (e instanceof Manager) managers++;
        if (e instanceof Seller) sellers++;
    }
    System.out.println("total " + total + ", managers " + managers + ", sellers " + sellers);
    System.out.println("team costs " + dan.teamCost(1) + " " + eva.teamCost(1) + " " + eva.teamCost(3));

    Item gift = new Wrapped(new Wrapped(new Item(), "paper"), "box");
    Item[] items = {new Item(), gift, new Wrapped(gift, "bag")};
    for (Item i : items) System.out.println(i.describe());

    Command program = new Times(2, new Say("a"), new Times(3, new Say("b"), new Command()), new Say(" "));
    StringBuilder out = new StringBuilder();
    program.run(out);
    new Times(0, program).run(out);
    System.out.println(out);

    // The same method called many times on changing types.
    Item[] mixed = new Item[1000];
    for (int i = 0; i < mixed.length; i++) mixed[i] = i % 3 == 0 ? new Item() : i % 3 == 1 ? gift : new Wrapped(new Item(), "x");
    int letters = 0;
    for (Item i : mixed) letters += i.describe().length();
    System.out.println("letters " + letters);
}

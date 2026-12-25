// style: class
import java.util.*;

public class BankAccounts {
    enum Type { DEPOSIT, WITHDRAWAL, INTEREST, FEE, TRANSFER_IN, TRANSFER_OUT }

    // Money is counted in cents.
    record Entry(int number, Type type, long amount, long balance) { }

    static class InsufficientFundsException extends Exception {
        private final long missing;

        InsufficientFundsException(String owner, long missing) {
            super(owner + " is short of " + money(missing));
            this.missing = missing;
        }

        long missing() { return missing; }
    }

    static String money(long cents) {
        return (cents < 0 ? "-" : "") + String.format("%,d.%02d", Math.abs(cents) / 100, Math.abs(cents) % 100);
    }

    static abstract class Account {
        private static int nextNumber = 1000;
        protected final int number;
        protected final String owner;
        protected long balance;
        private final List<Entry> entries = new ArrayList<>();

        Account(String owner, long start) {
            this.owner = owner;
            number = nextNumber++;
            if (start > 0) deposit(start);
        }

        void deposit(long amount) {
            if (amount <= 0) throw new IllegalArgumentException("cannot deposit " + money(amount));
            book(Type.DEPOSIT, amount);
        }

        void withdraw(long amount) throws InsufficientFundsException {
            long missing = amount - available();
            if (missing > 0) throw new InsufficientFundsException(owner, missing);
            book(Type.WITHDRAWAL, -amount);
        }

        protected long available() { return balance; }

        protected void book(Type type, long amount) {
            balance += amount;
            entries.add(new Entry(entries.size() + 1, type, amount, balance));
        }

        abstract void endOfMonth();

        List<Entry> entries() { return Collections.unmodifiableList(entries); }

        String kind() { return "account"; }

        @Override
        public String toString() { return kind() + " " + number + " of " + owner + ": " + money(balance); }
    }

    static class Savings extends Account {
        private final double yearlyRate;
        private int withdrawals = 0;

        Savings(String owner, long start, double yearlyRate) {
            super(owner, start);
            this.yearlyRate = yearlyRate;
        }

        @Override
        void withdraw(long amount) throws InsufficientFundsException {
            super.withdraw(amount);
            if (++withdrawals > 2) book(Type.FEE, -100);
        }

        @Override
        void endOfMonth() {
            withdrawals = 0;
            long interest = Math.round(balance * yearlyRate / 100 / 12);
            if (interest > 0) book(Type.INTEREST, interest);
        }

        @Override
        String kind() { return "savings"; }
    }

    static class Checking extends Account {
        private final long overdraft;

        Checking(String owner, long start, long overdraft) {
            super(owner, start);
            this.overdraft = overdraft;
        }

        @Override
        protected long available() { return balance + overdraft; }

        @Override
        void endOfMonth() { if (balance < 0) book(Type.FEE, -Math.max(250, -balance / 100)); }

        @Override
        String kind() { return balance < 0 ? "overdrawn checking" : "checking"; }
    }

    static class Bank {
        private final Map<Integer, Account> accounts = new LinkedHashMap<>();
        private int failed = 0;

        <A extends Account> A open(A account) {
            accounts.put(account.number, account);
            return account;
        }

        boolean transfer(int from, int to, long amount) {
            Account source = accounts.get(from);
            Account target = accounts.get(to);
            if (source == null || target == null) {
                failed++;
                System.out.println("transfer: no account " + (source == null ? from : to));
                return false;
            }
            try {
                source.withdraw(amount);
            } catch (InsufficientFundsException e) {
                failed++;
                System.out.println("transfer: " + e.getMessage() + " (" + e.missing() + " cents)");
                return false;
            }
            target.deposit(amount);
            return true;
        }

        long total() {
            long total = 0;
            for (Account a : accounts.values()) total += a.balance;
            return total;
        }

        void endOfMonth() { accounts.values().forEach(Account::endOfMonth); }
    }

    public static void main(String[] args) {
        Bank bank = new Bank();
        Savings ann = bank.open(new Savings("Ann", 1_250_000, 3));
        Checking bob = bank.open(new Checking("Bob", 5_000, 50_000));
        Account cid = bank.open(new Checking("Cid", 0, 0));
        System.out.println(ann + "\n" + bob + "\n" + cid);

        bank.transfer(1000, 1001, 100_000);
        bank.transfer(1001, 1002, 145_050);
        bank.transfer(1001, 1002, 20_000);
        bank.transfer(1002, 1000, 145_051);
        bank.transfer(1002, 7777, 1);
        bank.transfer(1000, 1002, 1);
        bank.transfer(1000, 1002, 99);
        for (Account a : bank.accounts.values()) System.out.println(a);
        System.out.println("total " + money(bank.total()) + ", failed " + bank.failed);
        try {
            cid.deposit(-5);
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }

        for (int month = 1; month <= 12; month++) bank.endOfMonth();
        System.out.println(ann + "\n" + bob + "\n" + cid);
        for (Entry e : bob.entries()) System.out.printf("%2d %-13s%12s%12s%n", e.number(), e.type(), money(e.amount()),
            money(e.balance()));
        Map<Type, Long> sums = new EnumMap<>(Type.class);
        for (Account a : bank.accounts.values()) for (Entry e : a.entries()) sums.merge(e.type(), e.amount(), Long::sum);
        sums.forEach((type, sum) -> System.out.print(type.name().toLowerCase() + " " + money(sum) + "; "));
        System.out.println();
        try {
            ann.entries().clear();
        } catch (UnsupportedOperationException e) {
            System.out.println("the entries cannot be changed");
        }
    }
}

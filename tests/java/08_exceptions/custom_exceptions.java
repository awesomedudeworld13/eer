// style: class
import java.util.*;

public class CustomExceptions {
    static class BankException extends Exception {
        BankException(String message) { super(message); }
    }

    static class InsufficientFunds extends BankException {
        private final int missing;

        InsufficientFunds(int missing) {
            super("missing " + missing);
            this.missing = missing;
        }

        int missing() { return missing; }
    }

    static class UnknownAccount extends BankException {
        final String name;

        UnknownAccount(String name) {
            super("no account " + name);
            this.name = name;
        }
    }

    static class LimitExceeded extends RuntimeException {
        private final int limit;

        LimitExceeded(int limit) { this.limit = limit; }

        @Override
        public String getMessage() { return "limit is " + limit; }
    }

    static class Silent extends RuntimeException { }

    static class Coded extends RuntimeException {
        enum Code { LOW, HIGH }

        final Code code;

        Coded(Code code, Throwable cause) {
            super(code.name().toLowerCase(), cause);
            this.code = code;
        }
    }

    static class Bank {
        private final Map<String, Integer> accounts = new HashMap<>();
        private int failures = 0;

        void open(String name, int amount) { accounts.put(name, amount); }

        int balance(String name) throws UnknownAccount {
            Integer balance = accounts.get(name);
            if (balance == null) throw new UnknownAccount(name);
            return balance;
        }

        void transfer(String from, String to, int amount) throws BankException {
            if (amount > 1000) throw new LimitExceeded(1000);
            int source = balance(from);
            int target = balance(to);
            if (source < amount) throw new InsufficientFunds(amount - source);
            accounts.put(from, source - amount);
            accounts.put(to, target + amount);
        }

        String attempt(String from, String to, int amount) {
            try {
                transfer(from, to, amount);
                return "ok";
            } catch (InsufficientFunds e) {
                failures++;
                return "short of " + e.missing();
            } catch (UnknownAccount e) {
                failures++;
                return "who is " + e.name + "?";
            } catch (BankException e) {
                return "never";
            }
        }
    }

    static void check(int n) {
        if (n < 0) throw new Coded(Coded.Code.LOW, null);
        if (n > 9) throw new Coded(Coded.Code.HIGH, new IllegalArgumentException("n = " + n));
    }

    static <E extends Exception> void throwIt(E e) throws E { throw e; }

    public static void main(String[] args) throws Exception {
        Bank bank = new Bank();
        bank.open("ann", 100);
        bank.open("bob", 20);
        System.out.println(bank.attempt("ann", "bob", 70));
        System.out.println(bank.attempt("ann", "bob", 70));
        System.out.println(bank.attempt("ann", "zoe", 1));
        System.out.println(bank.attempt("ann", "ann", 30));
        System.out.println(bank.balance("ann") + " " + bank.balance("bob") + ", failures " + bank.failures);
        try {
            bank.attempt("ann", "bob", 5000);
        } catch (LimitExceeded e) {
            System.out.println(e.getMessage());
        }
        try {
            bank.transfer("bob", "ann", 91);
        } catch (BankException e) {
            System.out.println(e.getMessage() + " " + (e instanceof InsufficientFunds) + " " + (e instanceof UnknownAccount));
        }

        try {
            throw new Silent();
        } catch (Silent e) {
            System.out.println(e.getMessage() + " " + e.getCause() + " " + (e instanceof RuntimeException));
        }
        for (int n : new int[] {5, -1, 10}) {
            try {
                check(n);
                System.out.println(n + " is fine");
            } catch (Coded e) {
                String result = switch (e.code) {
                    case LOW -> "too low, cause " + e.getCause();
                    case HIGH -> "too high, cause " + e.getCause().getMessage();
                };
                System.out.println(e.getMessage() + ": " + result);
            }
        }

        try {
            throwIt(new UnknownAccount("generic"));
        } catch (UnknownAccount e) {
            System.out.println(e.name);
        }
        // Exceptions are objects like any other.
        List<Exception> collected = new ArrayList<>();
        collected.add(new InsufficientFunds(1));
        collected.add(new LimitExceeded(2));
        collected.add(new Exception("plain"));
        for (Exception e : collected) System.out.print(e.getMessage() + "; ");
        System.out.println();
        int thrown = 0;
        for (Exception e : collected) {
            try {
                throw e;
            } catch (LimitExceeded x) {
                thrown += 1;
            } catch (BankException x) {
                thrown += 10;
            } catch (Exception x) {
                thrown += 100;
            }
        }
        System.out.println("thrown " + thrown);
    }
}

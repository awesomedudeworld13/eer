// style: class
public class TryWithResources {
    static StringBuilder log = new StringBuilder();

    static class Resource implements AutoCloseable {
        private final String name;
        private final boolean failOnClose;

        Resource(String name) { this(name, false); }

        Resource(String name, boolean failOnClose) {
            this.name = name;
            this.failOnClose = failOnClose;
            log.append("+").append(name).append(' ');
        }

        void use() { log.append("use-").append(name).append(' '); }

        @Override
        public void close() {
            log.append("-").append(name).append(' ');
            if (failOnClose) throw new IllegalStateException("closing " + name);
        }
    }

    static class Checked implements AutoCloseable {
        @Override
        public void close() throws Exception { throw new Exception("checked close"); }
    }

    static Resource broken(String name) {
        log.append("broken-").append(name).append(' ');
        throw new RuntimeException("opening " + name);
    }

    static void show(String label) {
        System.out.println(label + ": " + log.toString().trim());
        log.setLength(0);
    }

    static String returning() {
        try (Resource r = new Resource("r")) {
            r.use();
            return "returned after " + log.length();
        } finally {
            log.append("finally ");
        }
    }

    static String describe(Throwable t) {
        StringBuilder sb = new StringBuilder(t.getMessage());
        for (Throwable s : t.getSuppressed()) sb.append(" + ").append(s.getMessage());
        return sb.toString();
    }

    public static void main(String[] args) throws Exception {
        try (Resource a = new Resource("a")) {
            a.use();
        }
        show("one");

        // Closed in the opposite order, before catch and finally run.
        try (Resource a = new Resource("a"); Resource b = new Resource("b"); Resource c = new Resource("c")) {
            b.use();
            a.use();
        } finally {
            log.append("finally ");
        }
        show("three");

        try (Resource a = new Resource("a"); Resource b = new Resource("b")) {
            a.use();
            throw new RuntimeException("body");
        } catch (RuntimeException e) {
            log.append("catch-").append(e.getMessage()).append(' ');
        } finally {
            log.append("finally ");
        }
        show("body fails");

        // When the second one cannot be opened, only the first is closed.
        try (Resource a = new Resource("a"); Resource b = broken("b")) {
            log.append("never ");
        } catch (RuntimeException e) {
            log.append("catch-").append(e.getMessage()).append(' ');
        }
        show("opening fails");

        try (Resource a = new Resource("a", true)) {
            a.use();
        } catch (IllegalStateException e) {
            log.append("[").append(describe(e)).append("] ");
        }
        show("closing fails");

        // The exception of the body wins, those of close are attached to it.
        try (Resource a = new Resource("a", true); Resource b = new Resource("b"); Resource c = new Resource("c", true)) {
            throw new RuntimeException("body");
        } catch (RuntimeException e) {
            log.append("[").append(describe(e)).append("] ");
        }
        show("both fail");
        try (Resource a = new Resource("a", true); Resource b = new Resource("b", true)) {
            a.use();
        } catch (RuntimeException e) {
            log.append("[").append(describe(e)).append("] ");
        }
        show("two closes fail");

        try (Resource none = null) {
            log.append("body with ").append(none == null ? "null " : "never ");
        }
        show("null");

        // Variables from outside may be listed too.
        Resource outside = new Resource("outside");
        final Resource other = new Resource("other");
        try (outside; other) {
            outside.use();
        }
        show("existing variables");

        System.out.println(returning());
        show("return");
        for (int i = 0; i < 4; i++) {
            try (Resource r = new Resource("" + i)) {
                if (i == 1) continue;
                if (i == 2) break;
                r.use();
            }
            log.append("end").append(i).append(' ');
        }
        show("loop");

        try (Checked c = new Checked()) {
            log.append("body ");
        } catch (Exception e) {
            log.append(e.getMessage());
        }
        show("checked");
        try (AutoCloseable lambda = () -> log.append("lambda closed ")) {
            log.append("body ");
        }
        show("lambda");
        try (Resource a = new Resource("outer")) {
            try (Resource b = new Resource("inner")) {
                throw new RuntimeException("deep");
            } finally {
                log.append("inner-finally ");
            }
        } catch (RuntimeException e) {
            log.append(e.getMessage());
        }
        show("nested");
    }
}

// style: class
// uses: Files, Path, File, BufferedReader, BufferedWriter, PrintWriter, FileInputStream, FileOutputStream
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.stream.*;

public class files {
    static String shown(byte[] bytes) { return Arrays.toString(bytes); }

    static void fails(String what, java.util.concurrent.Callable<Object> action) {
        try {
            System.out.println(what + " gave " + action.call());
        } catch (Exception e) {
            System.out.println(what + ": " + e.getClass().getSimpleName() + ": " + e.getMessage().replaceAll("eer_test_\\d+", "DIR"));
        }
    }

    public static void main(String[] args) throws Exception {
        Path dir = Path.of(System.getProperty("java.io.tmpdir"), "eer_test_" + System.nanoTime());
        Files.createDirectories(dir.resolve("a/b"));
        Path file = dir.resolve("a").resolve("text.txt");
        Files.writeString(file, "one\ntwo é 😀\r\n\nlast");
        System.out.println(Files.exists(file) + " " + Files.size(file) + " " + Files.isDirectory(file) + " " + Files.isDirectory(dir));
        System.out.println(Files.readAllLines(file) + " " + Files.readString(file).contains("é"));
        try (Stream<String> lines = Files.lines(file)) {
            System.out.println(lines.filter(l -> !l.isEmpty()).map(String::toUpperCase).collect(Collectors.joining("|")));
        }
        Files.writeString(file, "\nmore", StandardOpenOption.APPEND);
        Files.write(file, List.of("x", "y"), StandardOpenOption.APPEND);
        try (BufferedReader in = new BufferedReader(new FileReader(file.toFile()))) {
            String line;
            int n = 0;
            while ((line = in.readLine()) != null) System.out.print(++n + "[" + line + "] ");
            System.out.println(in.read());
        }

        File numbers = new File(dir.toString(), "numbers.txt");
        try (PrintWriter out = new PrintWriter(new BufferedWriter(new FileWriter(numbers)))) {
            for (int i = 0; i < 20000; i++) out.println(i * 7 % 1000);
            out.printf("%.3f %s%n", 1.5, "end");
        }
        long sum = 0;
        try (Scanner in = new Scanner(numbers)) {
            while (in.hasNextInt()) sum += in.nextInt();
            System.out.println(sum + " " + in.nextDouble() + " " + in.next() + " " + in.hasNext());
        }
        System.out.println(numbers.length() + " " + numbers.getName() + " " + numbers.isFile() + " " + numbers.exists());

        byte[] bytes = new byte[30000];
        for (int i = 0; i < bytes.length; i++) bytes[i] = (byte) (i * 31);
        Path binary = dir.resolve("data.bin");
        try (OutputStream out = new BufferedOutputStream(new FileOutputStream(binary.toFile()))) {
            out.write(200);
            out.write(bytes);
            out.write(bytes, 5, 3);
        }
        byte[] all = Files.readAllBytes(binary);
        System.out.println(all.length + " " + all[0] + " " + shown(Arrays.copyOfRange(all, all.length - 3, all.length)));
        try (InputStream in = new FileInputStream(binary.toFile())) {
            int count = 0;
            int first = in.read();
            for (int b; (b = in.read()) >= 0; ) count += b & 1;
            System.out.println(first + " " + count + " " + in.read());
        }

        System.out.println(Files.list(dir).map(p -> p.getFileName().toString()).sorted().toList());
        Files.move(binary, dir.resolve("moved.bin"));
        Files.copy(dir.resolve("moved.bin"), dir.resolve("copy.bin"));
        System.out.println(Files.exists(binary) + " " + Files.size(dir.resolve("copy.bin")));

        fails("reading", () -> Files.readString(Path.of("nowhere/none.txt")));
        fails("old reading", () -> new FileReader("nowhere/none.txt"));
        fails("creating", () -> Files.createDirectory(Path.of("nowhere/none/x")));
        System.out.println(Files.deleteIfExists(Path.of("nowhere")) + " " + new File("nowhere").delete());

        for (String p : new String[] {"/a/b/c.txt", "a//b/", "x", "/", "../a/./b/../c"}) {
            Path path = Path.of(p);
            System.out.println(path + " " + path.getFileName() + " " + path.getParent() + " " + path.isAbsolute() + " " + path.normalize()
                + " " + path.resolve("z") + " " + path.resolveSibling("s") + " " + path.getNameCount());
        }

        StringWriter text = new StringWriter();
        PrintWriter out = new PrintWriter(text);
        out.print(1);
        out.print('c');
        out.print(2.5);
        out.println(true);
        out.append("app").append('!');
        out.flush();
        System.out.println(text);
        BufferedReader in = new BufferedReader(new StringReader("p\r\nq\rr\n\ns"));
        System.out.println(in.lines().toList());

        for (Path p : List.of(dir.resolve("a/b"), file, dir.resolve("a"), numbers.toPath(), dir.resolve("moved.bin"), dir.resolve("copy.bin"), dir)) {
            Files.delete(p);
        }
        System.out.println(Files.exists(dir));
    }
}

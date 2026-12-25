// style: top-level
// Text blocks: indentation, escapes and line ends.

void show(String name, String text) {
    System.out.println(name + " (" + text.length() + ")");
    System.out.println("[" + text.replace("\n", "$\n") + "]");
}

void main() {
    String plain = """
        Hello,
          indented,
        back.
        """;
    show("plain", plain);

    show("no newline at the end", """
        one
        two""");

    // The closing quotes take part in deciding the indentation.
    show("closing quotes further left", """
            four
              six
        """);
    show("closing quotes further right", """
        zero
                """);

    show("empty", """
        """);
    show("one word", """
        word""");
    show("empty lines", """
        a

        b


        c
        """);

    show("quotes", """
        "quoted" and ""two"" and \""" three
        'single' and "end"
        """);
    show("escapes", """
        tab\there
        two\nlines
        back\\slash
        unicode \u0041
        octal \101
        """);
    show("joined lines", """
        one \
        two \
        three
        four
        """);
    show("trailing spaces go away unless written with an escape", """
        kept\s
        a \s\s b
        """);
    show("only the common indentation goes", """
          three
         two
        one
           four
        """);
    show("tabs written as escapes stay", """
        \tone
        \t\ttwo
        """);

    String name = "Ada";
    int year = 1815;
    System.out.print("""
        {
          "name": "%s",
          "born": %d,
          "ratio": %.2f
        }
        """.formatted(name, year, 1.5));
    System.out.println("""
        <p>""" + name + """
        </p>""");

    String block = """
        x
        y""";
    System.out.println(block.equals("x\ny") + " " + block.equals("x\r\ny"));
    System.out.println(block.split("\n").length + " " + block.indexOf('\n') + " " + block.charAt(2));
    int count = 0;
    for (String line : """
        alpha beta
        gamma

        delta epsilon zeta
        """.split("\n")) {
        count++;
        System.out.println(count + ": " + (line.isEmpty() ? 0 : line.split(" ").length));
    }

    char[][] maze = new char[3][];
    String[] rows = """
        #.#
        #..
        ###
        """.split("\n");
    for (int i = 0; i < rows.length; i++) maze[i] = rows[i].toCharArray();
    System.out.println(maze[1][1] + "" + maze[1][0] + maze[2].length);
}

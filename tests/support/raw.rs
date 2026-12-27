//! Requests that no proper client sends, and what the server should answer.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn connect(port: u16) -> TcpStream {
    let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    stream
}

/// Sends the parts, one after the other, and returns all that comes back until the server hangs up.
fn talk(port: u16, parts: &[&[u8]]) -> String {
    let mut stream = connect(port);
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            std::thread::sleep(Duration::from_millis(10));
        }
        stream.write_all(part).unwrap();
    }
    let mut all = Vec::new();
    stream.read_to_end(&mut all).unwrap();
    String::from_utf8_lossy(&all).into_owned()
}

/// Only the status and the body of each answer.
fn short(answers: &str) -> String {
    let mut found = Vec::new();
    let mut rest = answers;
    while let Some((head, after)) = rest.split_once("\r\n\r\n") {
        let status = head.split(' ').nth(1).unwrap();
        let size = head.lines().find_map(|l| l.strip_prefix("Content-Length: ")).map_or(0, |n| n.parse().unwrap());
        found.push(format!("{status} {}", &after[..size]).trim().to_string());
        rest = &after[size..];
    }
    assert_eq!(rest, "", "something is left after the answers");
    found.join(" / ")
}

/// Does not leave the server running if a check fails.
struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub fn check(root: &Path) {
    let mut server = Server(Command::new(env!("CARGO_BIN_EXE_eer"))
        .arg(root.join("tests/support/raw_server.eer"))
        .env("EER_CACHE", root.join("target/eer-test-cache"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap());
    let mut line = String::new();
    BufReader::new(server.0.stdout.take().unwrap()).read_line(&mut line).unwrap();
    let port: u16 = line.trim().parse().unwrap();

    // Those of HTTP/1.1 keep the connection, unless something is wrong.
    let last = "GET /end HTTP/1.1\r\nConnection: close\r\n\r\n";
    let end = "200 GET /end {}  null";
    let check = |request: &str, expected: &str| assert_eq!(short(&talk(port, &[request.as_bytes()])), expected, "{request:?}");

    check(&format!("GET /a%20b?x=%41+b HTTP/1.1\r\nX-A:  1 \r\nx-a: 2\r\n\r\n{last}"), &format!("200 GET /a b {{x=A b}}  1, 2 / {end}"));
    check("GET / HTTP/1.0\r\n\r\n", "200 GET / {}  null");
    check(&format!("GET / HTTP/1.0\r\nConnection: keep-alive\r\n\r\n{last}"), &format!("200 GET / {{}}  null / {end}"));
    check(&format!("GET http://some.where/a HTTP/1.1\r\n\r\nGET http://some.where HTTP/1.1\r\n\r\n{last}"), &format!("200 GET /a {{}}  null / 200 GET / {{}}  null / {end}"));
    check(&format!("POST / HTTP/1.1\r\nContent-Length: 3\r\n\r\nabc{last}"), &format!("200 POST / {{}} abc null / {end}"));
    check(&format!("POST / HTTP/1.1\r\nContent-Length: 0003\r\n\r\nabc{last}"), &format!("200 POST / {{}} abc null / {end}"));
    let chunks = "POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n";
    check(&format!("{chunks}3\r\nabc\r\nA;x=y\r\n0123456789\r\n0\r\n\r\n{last}"), &format!("200 POST / {{}} abc0123456789 null / {end}"));
    check(&format!("{chunks}0\r\nTrailer: x\r\nOther: y\r\n\r\n{last}"), &format!("200 POST / {{}}  null / {end}"));
    let many: String = (0..6000).map(|_| "7\r\n1234567\r\n").collect();
    check(&format!("{chunks}{many}0\r\n\r\n{last}"), &format!("200 POST / {{}} 42000 null / {end}"));
    // Many at once, in one piece.
    let all: String = (0..500).map(|i| format!("GET /{i} HTTP/1.1\r\n\r\n")).collect();
    let answers: String = (0..500).map(|i| format!("200 GET /{i} {{}}  null / ")).collect();
    check(&format!("{all}{last}"), &format!("{answers}{end}"));

    // Byte by byte.
    let slow = format!("{chunks}3\r\nabc\r\n0\r\n\r\n{last}");
    let bytes: Vec<&[u8]> = slow.as_bytes().chunks(1).collect();
    assert_eq!(short(&talk(port, &bytes)), format!("200 POST / {{}} abc null / {end}"));

    let bad = |request: &str, expected: &str| {
        let answer = short(&talk(port, &[request.as_bytes()]));
        assert!(answer.starts_with(expected) && !answer.contains(" / "), "{request:?}: {answer}");
    };
    bad("hello\r\n\r\n", "400 this is no HTTP request");
    bad("\r\n\r\n\r\n", "400");
    bad("GET  / HTTP/1.1\r\n\r\n", "400");
    bad("G@T / HTTP/1.1\r\n\r\n", "400");
    bad("GET / HTTP/2.0\r\n\r\n", "400 this server speaks HTTP/1.1");
    bad("GET a HTTP/1.1\r\n\r\n", "400 the address does not begin with /");
    bad("GET /%zz HTTP/1.1\r\n\r\n", "400 a % in the address");
    bad("GET /?a=%4 HTTP/1.1\r\n\r\n", "400 a % in the address");
    bad("GET / HTTP/1.1\r\nno colon\r\n\r\n", "400 a header has no name");
    bad("GET / HTTP/1.1\r\nA : b\r\n\r\n", "400 a header has no name");
    bad("GET / HTTP/1.1\r\nA: b\r\n c\r\n\r\n", "400 a header has no name");
    bad("GET / HTTP/1.1\r\nA: b\nX-A: c\r\n\r\n", "400 a header has a control character");
    bad("GET / HTTP/1.1\r\nContent-Length: -1\r\n\r\n", "400 Content-Length is no number");
    bad("GET / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\nabc", "400 Content-Length is no number");
    bad("POST / HTTP/1.1\r\nContent-Length: 3\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n", "400 the body has two lengths");
    bad("POST / HTTP/1.1\r\nTransfer-Encoding: gzip, chunked\r\n\r\n0\r\n\r\n", "501");
    bad("POST / HTTP/1.1\r\nContent-Length: 99999999999999999999\r\n\r\n", "413");
    bad(&format!("{chunks}zz\r\n"), "400 a chunk has no size");
    bad(&format!("{chunks}3\nabc\r\n"), "400 a chunk has no size");
    bad(&format!("{chunks}3\r\nabcd\r\n"), "400 a chunk is longer than its size");
    bad(&format!("{chunks}FFFFFFFF\r\n"), "413");
    bad(&format!("{chunks}1FFFFF\r\n"), "413");
    // The client gets the answer although it goes on sending.
    bad(&format!("POST / HTTP/1.1\r\nContent-Length: 3000000\r\n\r\n{}", "x".repeat(3_000_000)), "413 the body is too large");
    bad(&format!("GET /{} HTTP/1.1\r\n\r\n", "x".repeat(100_000)), "431");

    let continued = talk(port, &[b"POST / HTTP/1.1\r\nExpect: 100-continue\r\nConnection: close\r\nContent-Length: 2\r\n\r\n", b"ab"]);
    assert_eq!(short(&continued), "100 / 200 POST / {} ab null");

    // Some hang up too early, read nothing, or say nothing. The others do not notice.
    let _silent = connect(port);
    for _ in 0..50 {
        connect(port).write_all(b"GET /large HTTP/1.1\r\n\r\n").unwrap();
        connect(port).write_all(b"POST / HTTP/1.1\r\nContent-Length: 10\r\n\r\nabc").unwrap();
    }
    let mut lazy = connect(port);
    lazy.write_all(b"GET /large HTTP/1.1\r\nConnection: close\r\n\r\n").unwrap();
    let start = Instant::now();
    check(last, end);
    assert!(start.elapsed() < Duration::from_secs(5), "somebody has to wait for a slow client");
    let mut half = connect(port);
    half.write_all(last.as_bytes()).unwrap();
    half.shutdown(Shutdown::Write).unwrap();
    let mut text = String::new();
    half.read_to_string(&mut text).unwrap();
    assert_eq!(short(&text), end);
    text.clear();
    lazy.read_to_string(&mut text).unwrap();
    assert_eq!(short(&text).len(), 5_000_004);

    check("GET /fails?i=5 HTTP/1.1\r\nConnection: close\r\n\r\n", "500 error in the server");
    check("GET /stop HTTP/1.1\r\n\r\n", "200 bye");
    let mut errors = String::new();
    server.0.stderr.take().unwrap().read_to_string(&mut errors).unwrap();
    assert!(server.0.wait().unwrap().success(), "{errors}");
    assert!(errors.starts_with("error while answering GET /fails\nArrayIndexOutOfBoundsException"), "{errors}");
    assert_eq!(errors.matches("Exception").count(), 1, "{errors}");
}

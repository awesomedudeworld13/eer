//! A small web server for the programs that use `fetch`, so that no test needs the internet.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::OnceLock;
use std::time::Duration;

/// Its address. It runs until the tests end.
pub fn address() -> &'static str {
    static ADDRESS: OnceLock<String> = OnceLock::new();
    ADDRESS.get_or_init(|| {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                std::thread::spawn(move || {
                    let _ = serve(stream); // the program may hang up at any time
                });
            }
        });
        address
    })
}

struct Request {
    method: String,
    path: String,
    /// `name: value`, with the name in small letters.
    headers: Vec<String>,
    body: Vec<u8>,
}

fn read_request(from: &mut impl BufRead) -> std::io::Result<Option<Request>> {
    let mut line = String::new();
    if from.read_line(&mut line)? == 0 {
        return Ok(None);
    }
    let mut words = line.split_whitespace().map(String::from);
    let (method, path) = (words.next().unwrap_or_default(), words.next().unwrap_or_default());
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        from.read_line(&mut line)?;
        let Some((name, value)) = line.trim_end().split_once(':') else { break };
        headers.push(format!("{}: {}", name.to_lowercase(), value.trim()));
    }
    let size = headers.iter().find_map(|h| h.strip_prefix("content-length: ")).map_or(0, |n| n.parse().unwrap());
    let mut body = vec![0; size];
    from.read_exact(&mut body)?;
    Ok(Some(Request { method, path, headers, body }))
}

fn serve(mut stream: TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut served = 0;
    while let Some(r) = read_request(&mut reader)? {
        served += 1;
        let (path, query) = r.path.split_once('?').unwrap_or((&r.path, ""));
        let mut status = "200 OK".to_string();
        let mut extra = String::new();
        let body: Vec<u8> = match path {
            "/hello" => "Hello, wörld!\n".into(),
            "/players" if r.method == "GET" => r#"[{"name": "Ada", "score": 36}, {"name": "Bob", "score": 7}]"#.into(),
            "/players" => {
                status = "201 Created".into();
                r.body
            }
            "/houses.csv" => "size,rooms,price\n50,2,100\n80,3,160\n100,4,200\n60,2,120\n".into(),
            // What arrived. Which other headers there are depends on the version of libcurl.
            "/echo" => {
                let mut shown: Vec<_> = r.headers.into_iter().filter(|h| h.starts_with("x-") || h.starts_with("content-type")).collect();
                shown.sort();
                let body = String::from_utf8_lossy(&r.body);
                format!("{} {path} [{query}] {shown:?} {body}", r.method).into()
            }
            "/bytes" => (0..=255).collect(),
            "/large" => vec![b'x'; 20_000_000],
            "/count" => served.to_string().into(),
            "/packed" => {
                extra = "Content-Encoding: gzip\r\n".into();
                vec![31, 139, 8, 0, 0, 0, 0, 0, 2, 255, 43, 72, 76, 206, 78, 77, 1, 0, 16, 180, 246, 33, 6, 0, 0, 0]
            }
            "/latin" => {
                extra = "Content-Type: text/html; charset=ISO-8859-1\r\n".into();
                vec![b'w', 0xF6, b'r', b'l', b'd']
            }
            "/headers" => {
                extra = "X-Two: a\r\nx-two: b\r\nX-Empty:\r\nX-Colon: a:b\r\n".into();
                Vec::new()
            }
            "/moved" => {
                (status, extra) = ("302 Found".into(), "Location: /echo?from=moved\r\nX-Old: yes\r\n".into());
                "it moved".into()
            }
            "/elsewhere" => {
                (status, extra) = ("302 Found".into(), "Location: file:///etc/hostname\r\n".into());
                Vec::new()
            }
            "/circle" => {
                (status, extra) = ("302 Found".into(), "Location: /circle\r\n".into());
                Vec::new()
            }
            "/slow" => {
                std::thread::sleep(Duration::from_secs(3));
                "at last".into()
            }
            "/hang-up" => return Ok(()),
            "/short" => {
                stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\nonly this")?;
                return Ok(());
            }
            _ => {
                let code = path.strip_prefix("/status/").unwrap_or("404");
                status = format!("{code} Something");
                format!(r#"{{"problem": "{code}"}}"#).into()
            }
        };
        // In one piece: the system would hold a second one back for a moment.
        let mut answer = format!("HTTP/1.1 {status}\r\n{extra}Content-Length: {}\r\n\r\n", body.len()).into_bytes();
        if r.method != "HEAD" {
            answer.extend(body);
        }
        stream.write_all(&answer)?;
    }
    Ok(())
}

//! `cargo xtask serve`: dist/ at http://localhost:5173, served as Cloudflare serves it
//! (wrangler.jsonc): a folder's index.html at its path, /learn/x redirected to /learn/x/, and
//! 404.html with a 404 status for anything else. For trying the built site on this computer, in
//! place of v1's Vite dev server; `npx wrangler dev` serves it with Cloudflare's own rules.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};

use crate::Result;
use crate::build::DIST;

const ADDRESS: &str = "127.0.0.1:5173";

/// A file's media type, by its extension.
pub fn content_type(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, extension)| extension) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js" | "cjs") => "text/javascript; charset=utf-8",
        Some("json" | "statlab") => "application/json",
        Some("webmanifest") => "application/manifest+json",
        Some("wasm") => "application/wasm",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") => "image/jpeg",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("pdf") => "application/pdf",
        Some("md") => "text/markdown; charset=utf-8",
        Some("txt") => "text/plain; charset=utf-8",
        Some("xml") => "application/xml",
        Some("tgz") => "application/gzip",
        _ => "application/octet-stream",
    }
}

/// What a path gets: a file's bytes with a status of 200, a redirect, or the 404 page.
pub enum Answer {
    File(PathBuf),
    Redirect(String),
    NotFound,
}

/// Where a request's path leads in `dist` (with Cloudflare's default `auto-trailing-slash`).
pub fn route(dist: &Path, path: &str) -> Answer {
    let path = path.split(['?', '#']).next().unwrap_or("/");
    let relative = Path::new(path.trim_start_matches('/'));
    if relative.components().any(|part| !matches!(part, Component::Normal(_))) {
        return Answer::NotFound;
    }
    let at = dist.join(relative);
    if path.ends_with('/') {
        let index = at.join("index.html");
        return if index.is_file() { Answer::File(index) } else { Answer::NotFound };
    }
    if at.is_file() {
        return Answer::File(at);
    }
    if at.join("index.html").is_file() {
        return Answer::Redirect(format!("{path}/"));
    }
    Answer::NotFound
}

fn respond(stream: &mut TcpStream, dist: &Path) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    // The headers, which this server does not need.
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? == 0 || header.trim().is_empty() {
            break;
        }
    }
    let mut words = line.split_whitespace();
    let method = words.next().unwrap_or_default();
    let path = words.next().unwrap_or("/");
    let (status, kind, body, location) = match route(dist, path) {
        Answer::File(file) => ("200 OK", content_type(&file.to_string_lossy()), std::fs::read(&file)?, None),
        Answer::Redirect(to) => ("307 Temporary Redirect", "text/plain", Vec::new(), Some(to)),
        Answer::NotFound => ("404 Not Found", "text/html; charset=utf-8", std::fs::read(dist.join("404.html")).unwrap_or_default(), None),
    };
    let mut head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n",
        body.len()
    );
    if let Some(to) = location {
        head.push_str(&format!("Location: {to}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    if method != "HEAD" {
        stream.write_all(&body)?;
    }
    stream.flush()
}

pub fn serve(args: &[String]) -> Result<()> {
    if !args.is_empty() {
        return Err("Usage: cargo xtask serve (after cargo xtask build)".to_owned());
    }
    let dist = crate::root().join(DIST);
    if !dist.join("index.html").is_file() {
        return Err("dist/ has no site: run cargo xtask build first.".to_owned());
    }
    let listener = TcpListener::bind(ADDRESS).map_err(|error| format!("{ADDRESS}: {error}"))?;
    println!("Serving {DIST}/ at http://localhost:5173/ (Ctrl+C stops it).");
    listen(&listener, &dist);
    Ok(())
}

/// Answer each request to `listener` from `dist`, each on a thread of its own, for as long as it
/// listens.
pub fn listen(listener: &TcpListener, dist: &Path) {
    for stream in listener.incoming().flatten() {
        let dist = dist.to_path_buf();
        std::thread::spawn(move || {
            let mut stream = stream;
            // A browser may close a connection before the answer is written (a page left, say).
            if let Err(error) = respond(&mut stream, &dist)
                && !matches!(error.kind(), std::io::ErrorKind::BrokenPipe | std::io::ErrorKind::ConnectionReset)
            {
                eprintln!("xtask serve: {error}");
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_as_cloudflare_does() {
        let dist = std::env::temp_dir().join(format!("statlab-serve-test-{}", std::process::id()));
        std::fs::create_dir_all(dist.join("learn/spc")).unwrap();
        std::fs::write(dist.join("index.html"), "app").unwrap();
        std::fs::write(dist.join("learn/spc/index.html"), "spc").unwrap();
        std::fs::write(dist.join("sw.js"), "sw").unwrap();
        let file = |path: &str| match route(&dist, path) {
            Answer::File(file) => file.strip_prefix(&dist).unwrap().to_string_lossy().into_owned(),
            Answer::Redirect(to) => format!("-> {to}"),
            Answer::NotFound => "404".to_owned(),
        };
        assert_eq!(file("/"), "index.html");
        assert_eq!(file("/?lang=es"), "index.html");
        assert_eq!(file("/sw.js"), "sw.js");
        assert_eq!(file("/learn/spc/"), "learn/spc/index.html");
        assert_eq!(file("/learn/spc"), "-> /learn/spc/");
        assert_eq!(file("/learn/none/"), "404");
        assert_eq!(file("/../etc/passwd"), "404");
        assert_eq!(content_type("a/b.wasm"), "application/wasm");
        std::fs::remove_dir_all(&dist).unwrap();
    }
}

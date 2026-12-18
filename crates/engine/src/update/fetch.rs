use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::http_lib::transport;
use crate::update_check::Asset;

pub(super) const CHUNK: u64 = 8 << 20;
const SMALL_LIMIT: usize = 1 << 20;
pub(super) const PAUSES: [Duration; 3] = [Duration::from_secs(2), Duration::from_secs(8), Duration::from_secs(30)];

fn local_path(url: &str) -> Option<PathBuf> {
    url.strip_prefix("file:").map(PathBuf::from)
}

pub(super) fn small(asset: &Asset) -> Result<Vec<u8>, String> {
    let bytes = match local_path(&asset.url) {
        Some(path) => std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?,
        None => match transport::get_bytes(&asset.url, &[])? {
            (200, bytes) => bytes,
            (status, _) => return Err(format!("{} answered {status}", asset.name)),
        },
    };
    if bytes.len() > SMALL_LIMIT {
        return Err(format!("{} is larger than a checksum file can be", asset.name));
    }
    Ok(bytes)
}

fn stopped(stop: &AtomicBool) -> Result<(), String> {
    if stop.load(Ordering::Relaxed) { Err("the download was stopped".to_owned()) } else { Ok(()) }
}

fn sleep_unless_stopped(pause: Duration, stop: &AtomicBool) -> Result<(), String> {
    let mut left = pause;
    while !left.is_zero() {
        stopped(stop)?;
        let step = left.min(Duration::from_millis(100));
        std::thread::sleep(step);
        left -= step;
    }
    Ok(())
}

enum Reply {
    Part { from: u64, total: u64, body: Vec<u8> },
    Whole(Vec<u8>),
    Beyond { total: u64 },
}

fn content_range(headers: &[(String, String)]) -> Option<(u64, u64)> {
    let value = &headers.iter().find(|(name, _)| name == "content-range")?.1;
    let (range, total) = value.strip_prefix("bytes ")?.split_once('/')?;
    let from = range.split_once('-').map_or(0, |(from, _)| from.parse().unwrap_or(0));
    Some((from, total.parse().ok()?))
}

fn ask(url: &str, from: u64, chunk: u64) -> Result<Reply, (bool, String)> {
    let headers = [("Range".to_owned(), format!("bytes={from}-{}", from + chunk - 1))];
    let (status, received, body) = transport::get_with_headers(url, &headers, true, chunk + 65_536).map_err(|error| (!error.contains(crate::offline::REFUSAL), error))?;
    match (status, body) {
        (206, Some(body)) => {
            let (start, total) = content_range(&received).ok_or((false, "the server answered a range request without its range".to_owned()))?;
            Ok(Reply::Part { from: start, total, body })
        }
        (200, Some(body)) if from == 0 => Ok(Reply::Whole(body)),
        (200, _) => Err((false, "the server does not serve partial downloads".to_owned())),
        (416, _) => {
            let total = received.iter().find(|(name, _)| name == "content-range").and_then(|(_, value)| value.rsplit('/').next()?.parse().ok()).ok_or((false, "the server refused the range".to_owned()))?;
            Ok(Reply::Beyond { total })
        }
        (status, _) => Err((status >= 500 || status == 429, format!("the server answered {status}"))),
    }
}

fn ask_again(url: &str, from: u64, chunk: u64, pauses: &[Duration], stop: &AtomicBool) -> Result<Reply, String> {
    let mut failed = 0;
    loop {
        stopped(stop)?;
        match ask(url, from, chunk) {
            Ok(reply) => return Ok(reply),
            Err((true, error)) if failed < pauses.len() => {
                eprintln!("kelvin: the update download will try again: {error}");
                sleep_unless_stopped(pauses[failed], stop)?;
                failed += 1;
            }
            Err((_, error)) => return Err(error),
        }
    }
}

fn write_at(part: &Path, from: u64, bytes: &[u8]) -> Result<(), String> {
    let mut file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(part).map_err(|error| format!("{}: {error}", part.display()))?;
    file.set_len(from).and_then(|()| file.seek(SeekFrom::Start(from))).and_then(|_| file.write_all(bytes)).and_then(|()| file.flush()).map_err(|error| format!("{}: {error}", part.display()))
}

pub(super) fn download(asset: &Asset, target: &Path, stop: &AtomicBool, chunk: u64, pauses: &[Duration]) -> Result<(), String> {
    let mut part_name = target.file_name().ok_or("the download has no file name")?.to_os_string();
    part_name.push(".part");
    let part = target.with_file_name(part_name);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    if let Some(source) = local_path(&asset.url) {
        std::fs::copy(&source, &part).map_err(|error| format!("{}: {error}", source.display()))?;
        return std::fs::rename(&part, target).map_err(|error| format!("{}: {error}", target.display()));
    }
    let mut have = std::fs::metadata(&part).map_or(0, |meta| meta.len());
    let mut total = None;
    while total != Some(have) {
        match ask_again(&asset.url, have, chunk, pauses, stop)? {
            Reply::Part { from, total: size, body } if from == have => {
                write_at(&part, have, &body)?;
                have += body.len() as u64;
                total = Some(size);
                if have > size || body.is_empty() {
                    return Err("the server sent more than the file holds".to_owned());
                }
            }
            Reply::Part { from, .. } => return Err(format!("the server answered from byte {from} instead of {have}")),
            Reply::Whole(body) => {
                write_at(&part, 0, &body)?;
                have = body.len() as u64;
                total = Some(have);
            }
            Reply::Beyond { total: size } if size == have => total = Some(size),
            Reply::Beyond { .. } => {
                let _ = std::fs::remove_file(&part);
                have = 0;
                total = None;
            }
        }
    }
    std::fs::rename(&part, target).map_err(|error| format!("{}: {error}", target.display()))
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    use super::*;

    struct Server {
        port: u16,
        requests: Arc<Mutex<Vec<String>>>,
    }

    fn serve(file: Vec<u8>, fail_first_of_each: bool) -> Server {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let log = requests.clone();
        std::thread::spawn(move || {
            let mut failed = std::collections::HashSet::new();
            for mut stream in listener.incoming().flatten() {
                let mut head = Vec::new();
                let mut chunk = [0u8; 1024];
                while !head.windows(4).any(|window| window == b"\r\n\r\n") {
                    match stream.read(&mut chunk) {
                        Ok(0) | Err(_) => break,
                        Ok(count) => head.extend_from_slice(&chunk[..count]),
                    }
                }
                let head = String::from_utf8_lossy(&head).into_owned();
                let range = head.lines().find_map(|line| line.strip_prefix("Range: bytes=")).unwrap_or("").to_owned();
                log.lock().unwrap().push(range.clone());
                let reply = match range.split_once('-') {
                    _ if fail_first_of_each && failed.insert(range.clone()) => b"HTTP/1.1 503 Busy\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
                    Some((from, to)) => {
                        let from: usize = from.parse().unwrap();
                        let to: usize = to.parse::<usize>().unwrap().min(file.len() - 1);
                        if from >= file.len() {
                            format!("HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", file.len()).into_bytes()
                        } else {
                            let mut reply = format!("HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {from}-{to}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", file.len(), to - from + 1).into_bytes();
                            reply.extend_from_slice(&file[from..=to]);
                            reply
                        }
                    }
                    None => b"HTTP/1.1 400 Bad\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
                };
                let _ = stream.write_all(&reply);
            }
        });
        Server { port, requests }
    }

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("kelvin-fetch-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn bytes(count: usize) -> Vec<u8> {
        (0..count).map(|at| (at * 7 % 251) as u8).collect()
    }

    fn asset(server: &Server) -> Asset {
        Asset { name: "Kelvin-test.bin".to_owned(), url: format!("http://127.0.0.1:{}/Kelvin-test.bin", server.port) }
    }

    #[test]
    fn a_file_longer_than_one_chunk_arrives_whole_in_ranged_requests() {
        let (directory, file) = (folder("whole"), bytes(5_500));
        let server = serve(file.clone(), false);
        download(&asset(&server), &directory.join("Kelvin-test.bin"), &AtomicBool::new(false), 1_000, &[]).unwrap();
        assert_eq!(std::fs::read(directory.join("Kelvin-test.bin")).unwrap(), file);
        assert_eq!(*server.requests.lock().unwrap(), ["0-999", "1000-1999", "2000-2999", "3000-3999", "4000-4999", "5000-5999"]);
        assert!(!directory.join("Kelvin-test.bin.part").exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_partial_file_from_an_earlier_run_is_continued_and_not_started_again() {
        let (directory, file) = (folder("resume"), bytes(3_200));
        let server = serve(file.clone(), false);
        std::fs::write(directory.join("Kelvin-test.bin.part"), &file[..2_000]).unwrap();
        download(&asset(&server), &directory.join("Kelvin-test.bin"), &AtomicBool::new(false), 1_000, &[]).unwrap();
        assert_eq!(std::fs::read(directory.join("Kelvin-test.bin")).unwrap(), file);
        assert_eq!(*server.requests.lock().unwrap(), ["2000-2999", "3000-3999"]);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_part_file_that_is_longer_than_the_file_starts_again_from_the_beginning() {
        let (directory, file) = (folder("longer"), bytes(1_500));
        let server = serve(file.clone(), false);
        std::fs::write(directory.join("Kelvin-test.bin.part"), vec![9u8; 4_000]).unwrap();
        download(&asset(&server), &directory.join("Kelvin-test.bin"), &AtomicBool::new(false), 1_000, &[]).unwrap();
        assert_eq!(std::fs::read(directory.join("Kelvin-test.bin")).unwrap(), file);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_busy_server_is_asked_again_and_a_missing_file_is_not() {
        let (directory, file) = (folder("busy"), bytes(2_300));
        let server = serve(file.clone(), true);
        download(&asset(&server), &directory.join("Kelvin-test.bin"), &AtomicBool::new(false), 1_000, &[Duration::ZERO; 2]).unwrap();
        assert_eq!(std::fs::read(directory.join("Kelvin-test.bin")).unwrap(), file);
        let requests = server.requests.lock().unwrap().clone();
        assert_eq!(requests, ["0-999", "0-999", "1000-1999", "1000-1999", "2000-2999", "2000-2999"]);

        let busy = serve(bytes(10), true);
        let error = download(&asset(&busy), &directory.join("never.bin"), &AtomicBool::new(false), 1_000, &[]).unwrap_err();
        assert!(error.contains("503"), "{error}");
        assert!(!directory.join("never.bin").exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_stopped_download_ends_between_requests_and_keeps_what_it_has_for_the_next_run() {
        let (directory, file) = (folder("stopped"), bytes(3_500));
        let server = serve(file, false);
        let stop = AtomicBool::new(true);
        assert!(download(&asset(&server), &directory.join("Kelvin-test.bin"), &stop, 1_000, &[]).unwrap_err().contains("stopped"));
        assert!(server.requests.lock().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn offline_mode_never_downloads_and_leaves_no_file() {
        crate::offline::forbid_network();
        let directory = folder("offline");
        let asset = Asset { name: "Kelvin-test.bin".to_owned(), url: "https://github.com/hridaya423/kelvin/releases/download/v9.9.9/Kelvin-test.bin".to_owned() };
        let error = download(&asset, &directory.join("Kelvin-test.bin"), &AtomicBool::new(false), 1_000, &[]).unwrap_err();
        assert!(error.contains(crate::offline::REFUSAL), "{error}");
        assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_local_source_is_copied_whole() {
        let directory = folder("local");
        std::fs::write(directory.join("from.bin"), bytes(300)).unwrap();
        let asset = Asset { name: "from.bin".to_owned(), url: format!("file:{}", directory.join("from.bin").display()) };
        download(&asset, &directory.join("into").join("to.bin"), &AtomicBool::new(false), 1_000, &[]).unwrap();
        assert_eq!(std::fs::read(directory.join("into").join("to.bin")).unwrap(), bytes(300));
        let _ = std::fs::remove_dir_all(&directory);
    }
}

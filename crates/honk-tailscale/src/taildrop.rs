//! Taildrop file-receive handler (Tailscale PeerAPI `PUT /v0/put/{filename}`).

use std::io;
use std::path::Path;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

const MAX_TAILDROP_BYTES: u64 = 256 * 1024 * 1024;

/// Sanitize a Taildrop target filename against path traversal and control chars.
///
/// Allows only single-segment basenames with ASCII printable characters excluding
/// `/` and `\` and rejects `.` / `..`.
pub fn sanitize_taildrop_filename(raw: &str) -> io::Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.len() > 255
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.bytes().any(|b| b < 0x20 || b == 0x7f)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid Taildrop filename",
        ));
    }
    Ok(trimmed.to_owned())
}

/// Store `len` bytes, `head` first and then `stream`, as `dest_dir/<filename>`. The file
/// appears under its name only once it is complete.
async fn receive_file<S>(
    dest_dir: &Path,
    filename: &str,
    head: &[u8],
    stream: &mut S,
    len: u64,
) -> io::Result<()>
where
    S: AsyncRead + Unpin,
{
    let safe_name = sanitize_taildrop_filename(filename)?;
    tokio::fs::create_dir_all(dest_dir).await?;
    let final_path = dest_dir.join(&safe_name);
    let tmp_path = dest_dir.join(format!(".{safe_name}.honk-taildrop.part"));
    // `create_new` below refuses a symlink left in place of the temporary file.
    let _ = tokio::fs::remove_file(&tmp_path).await;
    let mut file = tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp_path)
        .await?;
    let stored = async {
        let copied = tokio::io::copy(&mut head.chain(stream).take(len), &mut file).await?;
        if copied < len {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
        }
        file.flush().await?;
        tokio::fs::rename(&tmp_path, &final_path).await
    }
    .await;
    if stored.is_err() {
        let _ = tokio::fs::remove_file(&tmp_path).await;
    }
    stored
}

/// Handle a single Tailscale PeerAPI HTTP `PUT /v0/put/<filename>` upload stream.
pub async fn handle_peerapi_http<S>(mut stream: S, dest_dir: &Path) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut head_buf = Vec::with_capacity(1024);
    let mut tmp = [0u8; 1024];
    let header_end = loop {
        let n = stream.read(&mut tmp).await?;
        if n == 0 {
            return Ok(());
        }
        head_buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = head_buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
        if head_buf.len() > 16 * 1024 {
            let _ = stream
                .write_all(
                    b"HTTP/1.1 431 Request Header Fields Too Large\r\nContent-Length: 0\r\n\r\n",
                )
                .await;
            return Ok(());
        }
    };

    let head = String::from_utf8_lossy(&head_buf[..header_end]);
    let first_line = head.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");
    let Some(raw_name) = target.strip_prefix("/v0/put/") else {
        let _ = stream
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")
            .await;
        return Ok(());
    };
    if method != "PUT" {
        let _ = stream
            .write_all(b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\n\r\n")
            .await;
        return Ok(());
    }

    let content_len = head.lines().skip(1).find_map(|line| {
        let (k, v) = line.split_once(':')?;
        k.eq_ignore_ascii_case("content-length")
            .then(|| v.trim().parse::<u64>().ok())
            .flatten()
    });
    let Some(content_len) = content_len else {
        let _ = stream
            .write_all(b"HTTP/1.1 411 Length Required\r\nContent-Length: 0\r\n\r\n")
            .await;
        return Ok(());
    };
    if content_len > MAX_TAILDROP_BYTES {
        let _ = stream
            .write_all(b"HTTP/1.1 413 Payload Too Large\r\nContent-Length: 0\r\n\r\n")
            .await;
        return Ok(());
    }

    let received = receive_file(
        dest_dir,
        raw_name,
        &head_buf[header_end..],
        &mut stream,
        content_len,
    )
    .await;
    match received {
        Ok(()) => {
            let _ = stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .await;
        }
        Err(_) => {
            let _ = stream
                .write_all(
                    b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .await;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taildrop_refuses_names_that_leave_the_directory() {
        assert!(sanitize_taildrop_filename("../etc/passwd").is_err());
        assert!(sanitize_taildrop_filename("a/b").is_err());
        assert!(sanitize_taildrop_filename("a\\b").is_err());
        assert!(sanitize_taildrop_filename("..").is_err());
        assert!(sanitize_taildrop_filename("").is_err());
        assert_eq!(
            sanitize_taildrop_filename("report.pdf").unwrap(),
            "report.pdf"
        );
    }

    async fn put(dir: &Path, request: &[u8]) -> String {
        let (mut client, server) = tokio::io::duplex(1024);
        let serve = handle_peerapi_http(server, dir);
        let ask = async {
            client.write_all(request).await.unwrap();
            client.shutdown().await.unwrap();
            let mut reply = String::new();
            client.read_to_string(&mut reply).await.unwrap();
            reply
        };
        let (served, reply) = tokio::join!(serve, ask);
        served.unwrap();
        reply
    }

    #[tokio::test]
    async fn only_a_complete_upload_is_stored() {
        let dir = std::env::temp_dir().join(format!("honk-taildrop-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);

        let reply = put(
            &dir,
            b"PUT /v0/put/a.txt HTTP/1.1\r\nContent-Length: 5\r\n\r\nhello",
        )
        .await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        assert_eq!(std::fs::read(dir.join("a.txt")).unwrap(), b"hello");

        let reply = put(
            &dir,
            b"PUT /v0/put/a.txt HTTP/1.1\r\nContent-Length: 9\r\n\r\nhel",
        )
        .await;
        assert!(reply.starts_with("HTTP/1.1 400"), "{reply}");
        assert_eq!(std::fs::read(dir.join("a.txt")).unwrap(), b"hello");

        let reply = put(&dir, b"PUT /v0/put/b.txt HTTP/1.1\r\n\r\nhello").await;
        assert!(reply.starts_with("HTTP/1.1 411"), "{reply}");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

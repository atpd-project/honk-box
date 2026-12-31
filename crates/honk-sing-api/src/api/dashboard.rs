//! The dashboard folder: downloaded, refreshed, or left as the user filled it.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::Context as _;
use honk_config::experimental::ApiDashboardConfig;
use honk_config::subscription::HttpClientRef;
use honk_provider::download_route::{Detour, Failed, Request};
use honk_transport::http_client::{Deadline, Reply, followed_redirect, redirect_refusal};
use tokio::time::Instant;

use super::service::OutboundsNow;

const DEFAULT_URL: &str =
    "https://github.com/SagerNet/sing-box-dashboard/archive/refs/heads/gh-pages.zip";
const DEFAULT_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const RETRY_INTERVAL: Duration = Duration::from_secs(10 * 60);
const MAX_ARCHIVE_BYTES: usize = 64 * 1024 * 1024;
const MAX_REDIRECTS: usize = 5;
/// Marks a folder honk may replace, and holds the version it has.
const ETAG_FILE: &str = ".etag";

pub(super) struct Dashboard {
    pub(super) folder: PathBuf,
    url: String,
    detour: String,
    interval: Duration,
}

#[derive(Debug, PartialEq, Eq)]
enum Folder {
    Empty,
    /// Downloaded, with its version and when that was last confirmed.
    Managed(String, SystemTime),
    UserProvided,
}

fn inspect(folder: &Path) -> std::io::Result<Folder> {
    match std::fs::read_dir(folder) {
        Ok(mut files) => {
            if files.next().is_none() {
                return Ok(Folder::Empty);
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Folder::Empty),
        Err(error) => return Err(error),
    }
    let marker = folder.join(ETAG_FILE);
    match std::fs::read_to_string(&marker) {
        Ok(etag) => Ok(Folder::Managed(
            etag.trim().to_owned(),
            std::fs::metadata(&marker)?.modified()?,
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Folder::UserProvided),
        Err(error) => Err(error),
    }
}

impl Dashboard {
    pub(super) fn new(config: &ApiDashboardConfig, data_dir: &Path) -> Option<Self> {
        if !config.enabled {
            return None;
        }
        let path = match config.path.as_str() {
            "" => "dashboard",
            path => path,
        };
        Some(Self {
            // Without a trailing slash, which would put the folders `replace` makes beside it inside.
            folder: data_dir.join(path).components().collect(),
            url: match config.download_url.as_str() {
                "" => DEFAULT_URL.to_owned(),
                url => url.to_owned(),
            },
            detour: match &config.http_client {
                Some(HttpClientRef::Inline { detour }) => detour.clone(),
                _ => String::new(),
            },
            interval: match config.update_interval {
                0 => DEFAULT_INTERVAL,
                seconds => Duration::from_secs(seconds),
            },
        })
    }

    pub(super) async fn keep_updated(self, outbounds: OutboundsNow) {
        loop {
            let wait = match self.update(&outbounds).await {
                Ok(Some(wait)) => wait,
                Ok(None) => {
                    tracing::info!(folder = %self.folder.display(), "serving the dashboard files found here; they are not updated");
                    return;
                }
                Err(error) => {
                    tracing::warn!(error = format!("{error:#}"), "dashboard update failed");
                    RETRY_INTERVAL.min(self.interval)
                }
            };
            tokio::time::sleep(wait).await;
        }
    }

    /// Updates when due and returns the time to the next update; `None` for
    /// files honk did not download.
    async fn update(&self, outbounds: &OutboundsNow) -> anyhow::Result<Option<Duration>> {
        // Two services may share a folder.
        static UPDATING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
        let _updating = UPDATING.lock().await;
        let etag = match inspect(&self.folder).context("read the dashboard folder")? {
            Folder::UserProvided => return Ok(None),
            Folder::Empty => String::new(),
            Folder::Managed(etag, confirmed) => {
                let age = confirmed.elapsed().unwrap_or_default();
                if let Some(left) = self
                    .interval
                    .checked_sub(age)
                    .filter(|left| !left.is_zero())
                {
                    return Ok(Some(left));
                }
                etag
            }
        };
        let reply = self.fetch(outbounds, &etag).await?;
        if reply.status == http::StatusCode::NOT_MODIFIED && !etag.is_empty() {
            std::fs::write(self.folder.join(ETAG_FILE), &etag)?;
            return Ok(Some(self.interval));
        }
        anyhow::ensure!(
            reply.status.is_success(),
            "the server answered {}",
            reply.status
        );
        let folder = self.folder.clone();
        tokio::task::spawn_blocking(move || replace(&folder, &reply)).await??;
        tracing::info!(folder = %self.folder.display(), "dashboard updated");
        Ok(Some(self.interval))
    }

    async fn fetch(&self, outbounds: &OutboundsNow, etag: &str) -> anyhow::Result<Reply> {
        let outbounds = outbounds();
        let mut headers = http::HeaderMap::new();
        if let Ok(etag) = http::HeaderValue::from_str(etag)
            && !etag.is_empty()
        {
            headers.insert(http::header::IF_NONE_MATCH, etag);
        }
        let first = url::Url::parse(&self.url)?;
        let mut url = first.clone();
        let mut score = None;
        let start = Instant::now();
        for _ in 0..=MAX_REDIRECTS {
            let request = Request {
                url: &url,
                headers: &headers,
                wants_body: |status, _| status.is_success(),
                deadline: Deadline {
                    headers: Instant::now() + Duration::from_secs(30),
                    idle: Some((Duration::from_secs(30), start + Duration::from_secs(600))),
                },
                max_bytes: MAX_ARCHIVE_BYTES,
                bootstrap: None,
            };
            let (reply, _, _) = outbounds
                .outbounds()
                .fetch(
                    Detour::parse(&self.detour),
                    "services.dashboard.http_client",
                    "dashboard download",
                    &request,
                    &mut score,
                )
                .await
                .map_err(|failed| match failed {
                    Failed::Route(error) => error,
                    Failed::Stage(stage, _) => anyhow::anyhow!("download failed: {stage}"),
                })?;
            if !followed_redirect(reply.status) {
                return Ok(reply);
            }
            let next = url.join(
                reply
                    .location
                    .as_ref()
                    .context("redirect without a Location")?
                    .to_str()?,
            )?;
            if let Some(reason) = redirect_refusal(&first, &next) {
                anyhow::bail!("{reason}");
            }
            url = next;
        }
        anyhow::bail!("too many redirects")
    }
}

/// Unpacks beside `folder` first, so a bad archive leaves the old files.
fn replace(folder: &Path, reply: &Reply) -> anyhow::Result<()> {
    let beside = |suffix: &str| {
        let mut name = folder.as_os_str().to_owned();
        name.push(suffix);
        PathBuf::from(name)
    };
    let (new, old) = (beside(".honk-new"), beside(".honk-old"));
    for leftover in [&new, &old] {
        if leftover.exists() {
            std::fs::remove_dir_all(leftover)?;
        }
    }
    let unpacked = crate::archive::extract_ui_zip(std::io::Cursor::new(&*reply.body), &new)
        .and_then(|()| {
            let etag = reply.etag.as_ref().and_then(|etag| etag.to_str().ok());
            Ok(std::fs::write(new.join(ETAG_FILE), etag.unwrap_or(""))?)
        });
    if let Err(error) = unpacked {
        let _ = std::fs::remove_dir_all(&new);
        return Err(error.context("unpack the dashboard"));
    }
    let had_files = folder.exists();
    if had_files {
        std::fs::rename(folder, &old)?;
    }
    if let Err(error) = std::fs::rename(&new, folder) {
        if had_files {
            let _ = std::fs::rename(&old, folder);
        }
        return Err(error.into());
    }
    if had_files {
        let _ = std::fs::remove_dir_all(&old);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::tests::make_zip;

    fn reply(body: &[u8], etag: &'static str) -> Reply {
        Reply {
            status: http::StatusCode::OK,
            location: None,
            etag: Some(http::HeaderValue::from_static(etag)),
            subscription_userinfo: None,
            body: body.into(),
        }
    }

    #[test]
    fn only_downloaded_files_are_replaced() {
        let root = tempfile::tempdir().unwrap();
        let config = ApiDashboardConfig {
            enabled: true,
            path: "dashboard/".to_owned(),
            ..Default::default()
        };
        let folder = Dashboard::new(&config, root.path()).unwrap().folder;
        assert_eq!(inspect(&folder).unwrap(), Folder::Empty);

        let first = make_zip(&[("pages/index.html", b"one"), ("pages/old.js", b"old")]);
        replace(&folder, &reply(&first, "\"1\"")).unwrap();
        assert!(matches!(inspect(&folder).unwrap(), Folder::Managed(etag, _) if etag == "\"1\""));

        assert!(replace(&folder, &reply(b"not a zip", "\"2\"")).is_err());
        assert_eq!(std::fs::read(folder.join("index.html")).unwrap(), b"one");

        let second = make_zip(&[("pages/index.html", b"two")]);
        replace(&folder, &reply(&second, "\"2\"")).unwrap();
        assert_eq!(std::fs::read(folder.join("index.html")).unwrap(), b"two");
        assert!(!folder.join("old.js").exists());
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);

        std::fs::remove_file(folder.join(ETAG_FILE)).unwrap();
        assert_eq!(inspect(&folder).unwrap(), Folder::UserProvided);
    }
}

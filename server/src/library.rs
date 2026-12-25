//! Free music, sounds and pictures from Openverse, the search service for openly licensed works by
//! the WordPress project. Only works that anyone may use and change, also for business, are shown.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::Duration;

use reqwest::header::CONTENT_TYPE;
use reqwest::{StatusCode, Url};
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;

use crate::engine::Engine;
use crate::error::{AppError, Result};
use crate::materials::Kind;
use crate::notes::Source;

const SERVICE: &str = "https://api.openverse.org/v1/";
/// No licence that forbids business or changes, or that asks for the same licence on the video.
const LICENCES: &str = "cc0,pdm,by";
/// It refuses programs that fetch its files, and Openverse can't show its pictures small.
const NOT_FROM: &str = "wikimedia,wikimedia_audio";
const MOST_BYTES: u64 = 200_000_000;
const MOST_KEPT: usize = 60;

static WEB: LazyLock<reqwest::Client> = LazyLock::new(|| {
    let safe = reqwest::redirect::Policy::custom(|next| if next.previous().len() < 5 && allowed(next.url()) { next.follow() } else { next.stop() });
    reqwest::Client::builder()
        .user_agent("free-media-search/1.0")
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(40))
        .redirect(safe)
        .build()
        .expect("the client starts with these settings")
});

/// The service allows few searches a day, so the same words are looked up once.
static FOUND: LazyLock<Mutex<HashMap<String, Value>>> = LazyLock::new(Mutex::default);

/// A file on the public web, not something inside this network.
fn allowed(url: &Url) -> bool {
    url.scheme() == "https" && url.port().is_none() && url.domain().is_some_and(|d| d.contains('.') && !d.ends_with(".local") && !d.ends_with(".internal") && !d.ends_with(".localhost"))
}

fn list(kind: Kind) -> Result<(&'static str, &'static [(&'static str, &'static str)])> {
    Ok(match kind {
        Kind::Music => ("audio/", &[("category", "music")]),
        Kind::Sound => ("audio/", &[("category", "sound_effect")]),
        Kind::Image => ("images/", &[("size", "large")]),
        _ => return Err(AppError::bad("Free music, sounds and images can be searched, but not videos or voices")),
    })
}

/// What a work is, for the list. None when anything about its licence is unclear.
fn work(kind: Kind, w: &Value) -> Option<Value> {
    let text = |name: &str| w[name].as_str().unwrap_or_default().trim().to_string();
    let licence = text("license");
    if !LICENCES.split(',').any(|l| l == licence) || !allowed(&Url::parse(&text("url")).ok()?) {
        return None;
    }
    let page = Url::parse(&text("foreign_landing_url")).ok().filter(|u| matches!(u.scheme(), "https" | "http"))?;
    let title = if text("title").is_empty() { "Without a title".to_string() } else { text("title") };
    let mut found = json!({
        "id": text("id"), "kind": kind, "title": title, "by": text("creator"), "page": page.as_str(), "url": text("url"),
        "licence": match licence.as_str() { "by" => format!("CC BY {}", text("license_version")), "cc0" => "CC0".into(), _ => "Public domain".into() },
        "credit": licence == "by",
    });
    if kind == Kind::Image {
        let (wide, high) = (w["width"].as_f64().unwrap_or_default(), w["height"].as_f64().unwrap_or_default());
        // StockSnap gives out a smaller copy than the one it lists. The large one is on its page.
        let given = if text("url").contains("/960w/") { wide.min(960.0) } else { wide };
        found["width"] = json!(given);
        found["height"] = json!((high * given / wide.max(1.0)).round());
        found["small"] = w["thumbnail"].clone();
    } else {
        found["seconds"] = json!(w["duration"].as_f64().map(|ms| (ms / 1000.0).round()));
    }
    Some(found)
}

/// Where a work came from, with the line that has to be shown.
fn source(w: &Value) -> Source {
    let text = |name: &str| w[name].as_str().unwrap_or_default().trim();
    let origin = format!("{}, found with Openverse: {}", if text("creator").is_empty() { "Unknown author" } else { text("creator") }, text("foreign_landing_url"));
    // the service adds a sentence about where the licence can be read
    let line = text("attribution");
    let licence = if text("license") == "by" { format!("Free to use, also for business, with this credit: {line}") } else { format!("Free to use, also for business: {line}") };
    Source { origin, licence, made_with_ai: false }
}

fn ending(kind: Kind, mime: &str) -> Option<&'static str> {
    let mime = mime.split(';').next().unwrap_or_default().trim().to_ascii_lowercase();
    Some(match (kind == Kind::Image, mime.as_str()) {
        (false, "audio/mpeg" | "audio/mp3") => "mp3",
        (false, "audio/ogg" | "application/ogg" | "audio/vorbis") => "ogg",
        (false, "audio/wav" | "audio/x-wav" | "audio/wave" | "audio/vnd.wave") => "wav",
        (false, "audio/flac" | "audio/x-flac") => "flac",
        (true, "image/jpeg" | "image/jpg") => "jpg",
        (true, "image/png") => "png",
        _ => return None,
    })
}

fn offline(e: reqwest::Error) -> AppError {
    AppError::new(axum::http::StatusCode::BAD_GATEWAY, "offline", format!("The free library can't be reached: {}. Check the internet connection, then try again.", e.without_url()))
}

async fn ask(url: Url) -> Result<Value> {
    let answer = WEB.get(url).send().await.map_err(offline)?;
    match answer.status() {
        StatusCode::TOO_MANY_REQUESTS => return Err(AppError::new(axum::http::StatusCode::TOO_MANY_REQUESTS, "busy", "Openverse allows only a few searches a day from one place, and they are used up. Search on openverse.org yourself, or try again tomorrow.")),
        StatusCode::NOT_FOUND => return Err(AppError::not_found("This work is no longer in the free library")),
        _ => {}
    }
    let text = answer.error_for_status().map_err(offline)?.text().await.map_err(offline)?;
    serde_json::from_str(&text).map_err(|_| AppError::internal("The free library gave an answer that can't be read"))
}

/// Works that fit these words. Nothing is downloaded.
pub async fn find(kind: Kind, words: &str) -> Result<Value> {
    let (path, extra) = list(kind)?;
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if !(2..=100).contains(&words.chars().count()) {
        return Err(AppError::bad("Search with 2 to 100 characters, such as “calm piano”"));
    }
    let key = format!("{}|{}", kind.folder(), words.to_lowercase());
    if let Some(known) = FOUND.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
        return Ok(known.clone());
    }
    let mut url = Url::parse(SERVICE).and_then(|u| u.join(path)).map_err(AppError::internal)?;
    url.query_pairs_mut().append_pair("q", &words).append_pair("license", LICENCES).append_pair("page_size", "20").append_pair("excluded_source", NOT_FROM).extend_pairs(extra);
    let answer = ask(url).await?;
    let works: Vec<Value> = answer["results"].as_array().into_iter().flatten().filter_map(|w| work(kind, w)).collect();
    let found = json!({"works": works, "service": "Openverse", "note": "Check the page of a work before you publish: its licence is what the person who uploaded it says."});
    let mut kept = FOUND.lock().unwrap_or_else(PoisonError::into_inner);
    if kept.len() >= MOST_KEPT {
        kept.clear();
    }
    kept.insert(key, found.clone());
    Ok(found)
}

impl Engine {
    /// Download one work, and note where it is from and what it asks for.
    pub async fn add_free(self: &Arc<Self>, kind: Kind, id: &str) -> Result<Value> {
        let (path, _) = list(kind)?;
        if id.len() != 36 || !id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
            return Err(AppError::bad("This is not a work of the free library"));
        }
        // a project has to be open before anything is downloaded for it
        self.notes().await?;
        // asked again, so that nobody can slip in another address or licence
        let found = ask(Url::parse(SERVICE).and_then(|u| u.join(&format!("{path}{id}/"))).map_err(AppError::internal)?).await?;
        let about = work(kind, &found).ok_or_else(|| AppError::bad("The licence of this work isn't clear enough to use it"))?;
        let url = Url::parse(about["url"].as_str().unwrap_or_default()).map_err(AppError::internal)?;
        let mut answer = WEB.get(url).send().await.map_err(offline)?;
        if !answer.status().is_success() {
            return Err(AppError::new(axum::http::StatusCode::BAD_GATEWAY, "offline", format!("The site of this work didn't give the file ({}). Open its page, download it there and add it to the materials.", answer.status())));
        }
        let mime = answer.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
        let ending = ending(kind, mime).ok_or_else(|| AppError::bad("The library gives this work in a form that can't be used. Open its page and download it there."))?;
        let size = answer.content_length();
        if size.is_some_and(|s| s > MOST_BYTES) {
            return Err(AppError::bad("This file is larger than 200 MB. Open its page and download it there."));
        }
        self.room_for(size.unwrap_or(MOST_BYTES / 4), "this file")?;
        let title: String = about["title"].as_str().unwrap_or_default().chars().take(60).collect();
        let to = self.material_path(kind, &format!("{title}.{ending}")).or_else(|_| self.material_path(kind, &format!("Free {}.{ending}", kind.folder())))?;
        let working = self.working("Downloading from the free library", false);
        let mut write = async || -> Result<()> {
            let (mut out, mut got) = (tokio::fs::File::create(&to).await?, 0);
            while let Some(part) = answer.chunk().await.map_err(offline)? {
                got += part.len() as u64;
                if got > MOST_BYTES {
                    return Err(AppError::bad("This file is larger than 200 MB. Open its page and download it there."));
                }
                out.write_all(&part).await?;
                if let Some(size) = size {
                    working.at(got as f64 / size.max(1) as f64);
                }
            }
            Ok(out.sync_all().await?)
        };
        let added = match write().await {
            Ok(()) => self.add_material(to.clone(), kind).await,
            Err(e) => Err(e),
        };
        let added = match added {
            Ok(added) => added,
            Err(e) => {
                let _ = tokio::fs::remove_file(&to).await;
                return Err(e);
            }
        };
        let item = added["item"].as_u64().ok_or_else(|| AppError::internal("The file could not be added"))?;
        let source = source(&found);
        self.change_notes(move |n| Ok(drop(n.sources.insert(item, source)))).await?;
        Ok(added)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song() -> Value {
        json!({"id": "75de4ff8-bced-413e-8643-f9ddf39b6349", "title": "Winter", "creator": "Someone", "license": "by", "license_version": "3.0", "duration": 224_400,
            "url": "https://files.example.com/?track=1", "foreign_landing_url": "https://www.example.com/track/1", "attribution": "\"Winter\" by Someone is licensed under CC BY 3.0."})
    }

    #[test]
    fn only_works_that_anyone_may_use_and_change_are_shown() {
        let found = work(Kind::Music, &song()).unwrap();
        assert_eq!((found["licence"].as_str(), found["credit"].as_bool(), found["seconds"].as_f64()), (Some("CC BY 3.0"), Some(true), Some(224.0)));
        for (name, value) in [("license", "by-nc"), ("license", "by-nd"), ("license", "by-sa"), ("license", ""), ("url", "http://files.example.com/a.mp3"), ("url", "https://192.168.1.1/a.mp3"), ("foreign_landing_url", "javascript:alert(1)")] {
            let mut other = song();
            other[name] = json!(value);
            assert!(work(Kind::Music, &other).is_none(), "{name} {value}");
        }
    }

    #[test]
    fn a_picture_is_listed_with_the_size_it_is_given_in() {
        let mut picture = song();
        (picture["url"], picture["width"], picture["height"]) = (json!("https://files.example.com/960w/lake.jpg"), json!(4800), json!(3200));
        let found = work(Kind::Image, &picture).unwrap();
        assert_eq!((found["width"].as_f64(), found["height"].as_f64()), (Some(960.0), Some(640.0)));
    }

    #[test]
    fn the_credit_line_is_kept_with_the_file() {
        let source = source(&song());
        assert!(source.licence.contains("with this credit: \"Winter\" by Someone") && source.origin.contains("https://www.example.com/track/1"));
    }

    #[test]
    fn nothing_inside_this_network_is_asked() {
        for bad in ["http://example.com/", "https://127.0.0.1/", "https://[::1]/", "https://localhost/", "https://printer.local/", "https://example.com:8443/", "file:///etc/passwd"] {
            assert!(!allowed(&Url::parse(bad).unwrap()), "{bad}");
        }
        assert!(allowed(&Url::parse("https://files.example.com/a.mp3").unwrap()));
    }

    #[test]
    fn a_file_is_what_it_says() {
        assert_eq!(ending(Kind::Music, "audio/mpeg; charset=x"), Some("mp3"));
        assert_eq!(ending(Kind::Image, "image/png"), Some("png"));
        assert!(ending(Kind::Image, "audio/mpeg").is_none() && ending(Kind::Music, "text/html").is_none());
    }

    #[tokio::test]
    async fn odd_wishes_never_reach_the_service() {
        assert!(find(Kind::Video, "waves").await.is_err() && find(Kind::Music, " a ").await.is_err() && find(Kind::Music, &"a".repeat(101)).await.is_err());
    }
}

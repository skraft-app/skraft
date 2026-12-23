//! The community's data (docs/ui/community.md): the news, tiers and donors of Skraft's
//! collective on Open Collective, as `skraft.app` publishes them (the site's
//! `scripts/community.py`, every two hours). Read at launch at most every two hours, and when the
//! box to support Skraft opens, off the interface's thread; what was read last is kept in the
//! preferences, the news' pictures in the cache folder (desktop; the browser's cache on the
//! web). A failure is only logged.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use web_time::{SystemTime, UNIX_EPOCH};

use crate::system::http::{self, Got};

/// Where the site publishes the data, and the pictures beside it.
const BASE: &str = "https://skraft.app/community/";
const DATA: &str = "community.json";
/// The collective, when no data was ever read.
pub(crate) const COLLECTIVE: &str = "https://opencollective.com/skraft";
/// The format this app reads (the site's `VERSION`): a newer one is let be.
const VERSION: u32 = 1;
/// At launch, at most one read per this many seconds: as often as the site publishes.
const PERIOD: u64 = 2 * 60 * 60;
/// When the box to support Skraft opens, one per this many: who just gave looks for their name
/// there. As long as GitHub Pages' cache keeps the file.
const OPENED_PERIOD: u64 = 10 * 60;
/// The read waits this long after the launch, which it must not slow down.
const LAUNCH_DELAY: Duration = Duration::from_secs(3);
const MAX_DATA: u64 = 512 * 1024;
const MAX_PICTURE: u64 = 2 * 1024 * 1024;

/// The data, as `community.json` holds it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Data {
    pub version: u32,
    /// The collective's page.
    pub collective: String,
    /// Its page for a free gift.
    pub donate: String,
    /// The last news, the latest first.
    pub news: Vec<News>,
    pub tiers: Vec<Tier>,
    /// The donors, the most giving first; not all of them (`donor_count`).
    pub donors: Vec<Donor>,
    pub donor_count: u32,
    /// What the collective received since the 1st of January.
    pub year_received: Money,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct News {
    pub title: String,
    /// `2026-12-18`.
    pub date: String,
    pub summary: String,
    pub url: String,
    /// Its picture, a path beside the data (`news/<slug>.jpg`).
    pub image: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tier {
    /// Its slug on Open Collective, made from its name.
    pub slug: String,
    /// Its key in the app: its name and sentence are the catalogs' `support.tier.<key>`; Open
    /// Collective's `name` when it has none (the site's `community-tiers.json` gives it).
    pub key: String,
    /// Open Collective's type: `MEMBERSHIP` (a membership: a status, apart in the box),
    /// `DONATION` (a gift: a tier of the box when it has a key, else the free gift), `TIER`.
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    /// In cents.
    pub amount: Option<u64>,
    pub currency: String,
    /// `month`, `year`, or none (once).
    pub interval: Option<String>,
    /// Its checkout.
    pub url: String,
    /// How many give at this tier, and the first ones.
    pub donors: u32,
    pub faces: Vec<Donor>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Donor {
    /// Empty for an anonymous one (« Anonyme »).
    pub name: String,
    pub since: String,
    /// Gives at a membership tier now: a patron (« Mécène »).
    pub patron: bool,
    /// Their picture, a path beside the data (`avatars/<slug>.png`): none when Open Collective
    /// has only its default drawing for them.
    pub avatar: Option<String>,
    /// Their profile on Open Collective: none for an anonymous or a guest account.
    pub url: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Money {
    /// In cents.
    pub amount: u64,
    pub currency: String,
}

/// What the app keeps, in the preferences.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// The news on the start page, read by themselves at launch (« Afficher les actualités »).
    /// Off, the data is read only when the box to support Skraft opens.
    pub news: bool,
    /// The last read that answered, in seconds since the epoch.
    pub last_check: u64,
    /// The data's `ETag` then: the next read gets it only if it changed.
    pub etag: Option<String>,
    /// Forgotten if it cannot be read (kept by an app before a change of the site's format):
    /// never a reason to lose the other preferences.
    #[serde(deserialize_with = "forgiving")]
    pub data: Option<Data>,
}

/// The data kept, or none when it cannot be read.
fn forgiving<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Data>, D::Error> {
    let value = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(value).ok())
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs { news: true, last_check: 0, etag: None, data: None }
    }
}

impl Data {
    /// The collective's page, the constant one when the data has none.
    pub(crate) fn collective(&self) -> &str {
        if self.collective.is_empty() { COLLECTIVE } else { &self.collective }
    }

    /// The free gift's page: the tier of type `DONATION` the app has no key for, else the
    /// collective's own.
    pub(crate) fn donate(&self) -> String {
        if let Some(t) = self.tiers.iter().find(|t| t.kind == "DONATION" && t.key.is_empty()) {
            return t.url.clone();
        }
        if self.donate.is_empty() { format!("{}/donate", self.collective()) } else { self.donate.clone() }
    }

    /// The tiers the box shows: those the app has a key for (the site's
    /// `community-tiers.json`), the cheapest first; the gifts, then the memberships apart.
    pub(crate) fn tiers(&self) -> (Vec<&Tier>, Vec<&Tier>) {
        let mut tiers: Vec<&Tier> = self.tiers.iter().filter(|t| !t.key.is_empty()).collect();
        tiers.sort_by_key(|t| t.amount.unwrap_or(0));
        tiers.into_iter().partition(|t| t.kind != "MEMBERSHIP")
    }

    /// The page of all the news.
    pub(crate) fn all_news(&self) -> String {
        format!("{}/updates", self.collective())
    }

    /// The page of all the donors.
    pub(crate) fn all_donors(&self) -> String {
        format!("{}#section-contributors", self.collective())
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// A read is due: none answered for `period` seconds (or the clock went back).
fn due(last_check: u64, now: u64, period: u64) -> bool {
    now < last_check || now - last_check >= period
}

/// Where the data is read: a debug build reads it only when told where, never by itself
/// (the guide's images must not show the day's news).
fn source() -> Option<String> {
    let set = std::env::var("SKRAFT_COMMUNITY_URL").ok();
    if cfg!(debug_assertions) { set } else { set.or_else(|| Some(BASE.to_owned())) }
}

/// The folder `data` is in: its pictures are beside it.
fn folder(source: &str) -> &str {
    source.rsplit_once('/').map_or("", |(dir, _)| dir)
}

fn data_url(source: &str) -> String {
    if source.ends_with(".json") { source.to_owned() } else { format!("{}/{DATA}", source.trim_end_matches('/')) }
}

/// Reads `bytes` as the data, if this app knows its version.
fn read(bytes: &[u8]) -> Result<Data, String> {
    let data: Data = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if data.version > VERSION {
        return Err(format!("format {} is newer than this app's {VERSION}", data.version));
    }
    Ok(data)
}

enum Picture {
    Loading(Receiver<Result<Got, String>>),
    Shown(egui::TextureHandle),
    Failed,
}

/// The reads of this run, and the news' pictures.
pub struct Community {
    ctx: egui::Context,
    source: Option<String>,
    pending: Option<Receiver<Result<Got, String>>>,
    pictures: HashMap<String, Picture>,
}

impl Community {
    pub fn new(ctx: &egui::Context) -> Community {
        let source = source().map(|s| data_url(&s));
        Community { ctx: ctx.clone(), source, pending: None, pictures: HashMap::new() }
    }

    /// At launch: reads the data if it is time (or when a debug build is told where), unless
    /// the news are off.
    pub fn start(&mut self, prefs: &Prefs) {
        if prefs.news {
            self.read(prefs, PERIOD, LAUNCH_DELAY);
        }
    }

    /// The box to support Skraft opens: reads the data if it is time, the news on or off.
    pub fn opened(&mut self, prefs: &Prefs) {
        self.read(prefs, OPENED_PERIOD, Duration::ZERO);
    }

    fn read(&mut self, prefs: &Prefs, period: u64, delay: Duration) {
        let Some(url) = self.source.clone() else { return };
        let told = std::env::var("SKRAFT_COMMUNITY_URL").is_ok();
        if self.pending.is_none() && (told || prefs.data.is_none() || due(prefs.last_check, now(), period)) {
            let etag = if told { None } else { prefs.etag.clone() };
            self.pending = Some(http::get(&self.ctx, url, etag, MAX_DATA, delay));
        }
    }

    /// Takes a read's answer into `prefs`; whether they changed.
    pub fn poll(&mut self, prefs: &mut Prefs) -> bool {
        let Some(pending) = &self.pending else { return false };
        let answer = match pending.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Err("the read stopped".to_owned()),
        };
        self.pending = None;
        match answer.and_then(|got| match got {
            Got::Body(bytes, etag) => read(&bytes).map(|data| Some((data, etag))),
            Got::NotModified => Ok(None),
        }) {
            Ok(read) => {
                prefs.last_check = now();
                if let Some((data, etag)) = read {
                    #[cfg(not(target_arch = "wasm32"))]
                    forget_pictures(&data);
                    self.pictures.clear();
                    prefs.data = Some(data);
                    prefs.etag = etag;
                }
                true
            }
            Err(e) => {
                // Silent: the next launch tries again, the last data stays shown.
                log::info!("the community's data: {e}");
                false
            }
        }
    }

    /// A picture beside the data — a news' (`news/<slug>.jpg`), a donor's
    /// (`avatars/<slug>.png`) —, once read: asked for at the first call.
    pub fn picture(&mut self, image: &str) -> Option<egui::TextureHandle> {
        let ctx = self.ctx.clone();
        let source = self.source.clone();
        let picture = self.pictures.entry(image.to_owned()).or_insert_with(|| {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(bytes) = cached(image).and_then(|p| std::fs::read(p).ok()) {
                return decode(&ctx, image, &bytes).map_or(Picture::Failed, Picture::Shown);
            }
            match &source {
                Some(source) => Picture::Loading(http::get(&ctx, format!("{}/{image}", folder(source)), None, MAX_PICTURE, Duration::ZERO)),
                None => Picture::Failed,
            }
        });
        if let Picture::Loading(rx) = picture {
            match rx.try_recv() {
                Err(TryRecvError::Empty) => return None,
                Ok(Ok(Got::Body(bytes, _))) => {
                    #[cfg(not(target_arch = "wasm32"))]
                    if let Some(path) = cached(image)
                        && let Err(e) = std::fs::create_dir_all(path.parent().unwrap_or(&path)).and_then(|_| std::fs::write(&path, &bytes))
                    {
                        log::info!("the community's picture {image} not kept: {e}");
                    }
                    *picture = decode(&ctx, image, &bytes).map_or(Picture::Failed, Picture::Shown);
                }
                Ok(Ok(Got::NotModified)) | Ok(Err(_)) | Err(TryRecvError::Disconnected) => *picture = Picture::Failed,
            }
        }
        match picture {
            Picture::Shown(t) => Some(t.clone()),
            _ => None,
        }
    }
}

fn decode(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<egui::TextureHandle> {
    let image = image::load_from_memory(bytes).map_err(|e| log::info!("the news' picture {name}: {e}")).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    Some(ctx.load_texture(format!("community:{name}"), color, egui::TextureOptions::LINEAR))
}

/// The cache folder of the pictures.
#[cfg(not(target_arch = "wasm32"))]
fn pictures_folder() -> Option<std::path::PathBuf> {
    Some(dirs::cache_dir()?.join("Skraft").join("community"))
}

/// Where a picture is kept: its path flattened (`news-<slug>.jpg`), nothing else than a file
/// name.
#[cfg(not(target_arch = "wasm32"))]
fn cached(image: &str) -> Option<std::path::PathBuf> {
    let name: String = image.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '-' }).collect();
    (!name.starts_with('.')).then(|| pictures_folder().map(|f| f.join(name))).flatten()
}

/// Takes away the pictures of the news no longer in `data`.
#[cfg(not(target_arch = "wasm32"))]
fn forget_pictures(data: &Data) {
    let Some(folder) = pictures_folder() else { return };
    let avatars = data.donors.iter().chain(data.tiers.iter().flat_map(|t| &t.faces)).filter_map(|d| d.avatar.as_deref());
    let kept: Vec<_> = data.news.iter().filter_map(|n| n.image.as_deref()).chain(avatars).filter_map(cached).collect();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if !kept.contains(&entry.path())
            && let Err(e) = std::fs::remove_file(entry.path())
        {
            log::info!("the community's picture {} not taken away: {e}", entry.path().display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_site_s_data_is_read() {
        let json = r#"{"version": 1, "collective": "https://opencollective.com/skraft",
            "news": [{"title": "Skraft 0.0.18", "date": "2026-12-18", "summary": "", "url": "u", "image": "news/a.jpg"}],
            "tiers": [{"slug": "a-good-tool", "key": "outil", "type": "MEMBERSHIP", "amount": 10000, "url": "o"},
                      {"slug": "a-book", "key": "livre", "type": "DONATION", "name": "A book", "amount": 2500,
                       "currency": "EUR", "interval": "month", "url": "b", "donors": 0, "faces": []},
                      {"slug": "a-sandwich", "key": "sandwich", "type": "DONATION", "name": "A sandwich", "amount": 500,
                       "currency": "EUR", "interval": "month", "url": "c", "donors": 2, "faces": [{"name": "A B", "avatar": "avatars/a-b.png"}, {"name": ""}]},
                      {"slug": "old", "type": "TIER", "amount": 1500, "url": "x"},
                      {"slug": "free-donation", "type": "DONATION", "amount": 2000, "interval": "flexible", "url": "d"}],
            "donors": [{"name": "A B", "since": "2026-03-01"}], "donor_count": 2,
            "year_received": {"amount": 1200, "currency": "EUR"}, "later": true}"#;
        let data = read(json.as_bytes()).unwrap();
        assert_eq!(data.news[0].image.as_deref(), Some("news/a.jpg"));
        let (gifts, memberships) = data.tiers();
        let keys = |t: &[&Tier]| t.iter().map(|t| t.key.clone()).collect::<Vec<_>>();
        assert_eq!(keys(&gifts), ["sandwich", "livre"], "the tiers with a key, the cheapest first");
        assert_eq!(keys(&memberships), ["outil"], "the memberships apart");
        assert_eq!(data.donate(), "d", "the free gift is the donation tier");
        let faces = &data.tiers[2].faces;
        assert_eq!((faces[0].avatar.as_deref(), faces[1].name.as_str()), (Some("avatars/a-b.png"), ""));
        assert_eq!(Data::default().donate(), "https://opencollective.com/skraft/donate");
    }

    #[test]
    fn data_kept_in_an_older_format_is_forgotten() {
        let prefs: Prefs = serde_json::from_str(r#"{"etag": "x", "data": {"tiers": [{"faces": ["A B"]}]}}"#).unwrap();
        assert_eq!((prefs.etag.as_deref(), prefs.data), (Some("x"), None));
    }

    #[test]
    fn the_news_are_on_unless_turned_off() {
        let older: Prefs = serde_json::from_str(r#"{"last_check": 5}"#).unwrap();
        assert!(older.news);
        assert!(Prefs::default().news);
    }

    #[test]
    fn a_newer_format_is_let_be() {
        assert!(read(br#"{"version": 2}"#).is_err());
    }

    #[test]
    fn a_read_is_due_after_its_period() {
        for period in [PERIOD, OPENED_PERIOD] {
            assert!(due(0, period, period));
            assert!(!due(100, 100 + period - 1, period));
            assert!(due(100, 50, period));
        }
    }

    #[test]
    fn pictures_are_beside_the_data() {
        assert_eq!(data_url("https://skraft.app/community/"), "https://skraft.app/community/community.json");
        assert_eq!(folder("https://skraft.app/community/community.json"), "https://skraft.app/community");
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_cached_picture_stays_in_its_folder() {
        let p = cached("news/../../x.jpg").unwrap();
        assert_eq!(p.parent(), pictures_folder().as_deref());
        assert!(cached(".hidden").is_none());
    }
}

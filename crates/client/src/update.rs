//! Newer versions: asks GitHub at the start, offers what it finds in the main menu, and installs it when the player says so.
//! Everything it runs comes from the release page of this repository and matches the checksum GitHub gives for it.
//! shortcut: whoever can publish a release there can publish an update, sign them with a key of our own once many people play.
use crate::{art::*, ui::*};
use macroquad::prelude::*;
use sha2::{Digest, Sha256};
use std::{io::Write, path::{Path, PathBuf}, process::Command, sync::mpsc::{channel, Receiver}, time::Duration};

const HOME: &str = "https://github.com/arturodz/ageofnations/releases/";
const LATEST: &str = "https://api.github.com/repos/arturodz/ageofnations/releases/latest";
const NOW: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, PartialEq, Debug)]
struct Release { version: String, url: String, size: u64, sha: String }

enum News { Out(Release), Got(u64), Ready(PathBuf), Failed(String) }

#[derive(Default)]
enum State { #[default] Quiet, Out, Getting(u64), Ready(PathBuf), Failed(String) }

#[derive(Default)]
pub struct Updater { release: Option<Release>, state: State, news: Option<Receiver<News>>, dir: PathBuf }

/// How this copy of the game was installed, which decides how it is replaced.
#[derive(Clone, PartialEq, Debug)]
enum Way {
    /// By our setup program, which also does updates.
    Setup,
    /// An app bundle: this folder.
    App(PathBuf),
    /// Unpacked by hand into this folder.
    Folder(PathBuf),
    /// By the system's package manager or from the source: the player is shown the page.
    Page,
}
impl Way {
    fn of(exe: &Path) -> Way {
        let dir = exe.parent().unwrap_or(exe);
        // A disk image, and the hiding place macOS starts unknown programs from, cannot be written to.
        let fixed = ["/Volumes/", "/usr/", "/private/var/folders/"].iter().any(|p| exe.starts_with(p));
        let app = exe.ancestors().nth(3).filter(|a| a.extension().is_some_and(|e| e == "app"));
        match std::env::consts::OS {
            _ if fixed => Way::Page,
            "windows" if dir.join("unins000.exe").exists() => Way::Setup,
            "macos" => app.map_or(Way::Page, |a| Way::App(a.into())),
            "linux" if dir.join("assets").is_dir() => Way::Folder(dir.into()),
            _ => Way::Page,
        }
    }
    fn file(&self) -> &'static str { match self { Way::Setup => "-windows-setup.exe", Way::App(_) => "-macos.dmg", _ => "-linux.tar.gz" } }
}
fn way() -> Way { std::env::current_exe().and_then(|e| e.canonicalize()).map_or(Way::Page, |e| Way::of(&e)) }

fn number(v: &str) -> Option<[u32; 3]> { let n: Option<Vec<u32>> = v.split('.').map(|x| x.parse().ok()).collect(); n?.try_into().ok() }

/// What GitHub says is the newest release, if it is newer than `now` and has the file for this system.
fn newer(answer: &[u8], now: &str, file: &str) -> Option<Release> {
    let a: serde_json::Value = serde_json::from_slice(answer).ok()?;
    let version = a["tag_name"].as_str()?.strip_prefix('v')?;
    if number(version)? <= number(now)? { return None }
    let f = a["assets"].as_array()?.iter().find(|f| f["name"].as_str().is_some_and(|n| n.ends_with(file)))?;
    let (url, sha) = (f["browser_download_url"].as_str()?, f["digest"].as_str()?.strip_prefix("sha256:")?);
    url.starts_with(&format!("{HOME}download/")).then(|| Release { version: version.into(), url: url.into(), size: f["size"].as_u64().unwrap_or(1).max(1), sha: sha.into() })
}

/// Fetches from `url` and hands over every piece.
fn fetch(url: &str, mut piece: impl FnMut(&[u8]) -> Result<(), String>) -> Result<(), String> {
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
    rt.block_on(async {
        let web = reqwest::Client::builder().user_agent("ageofnations").https_only(true).connect_timeout(Duration::from_secs(10)).read_timeout(Duration::from_secs(30)).build()?;
        let mut r = web.get(url).send().await?.error_for_status()?;
        while let Some(b) = r.chunk().await? { if let Err(e) = piece(&b) { return Ok(Err(e)) } }
        Ok(Ok(()))
    }).map_err(|_: reqwest::Error| "The download broke off. Is the internet reachable?".to_string())?
}

/// The file of a release, whole and unchanged, in `dir`.
fn download(r: &Release, dir: &Path, mut got: impl FnMut(u64)) -> Result<PathBuf, String> {
    let disk = |e: std::io::Error| format!("The update could not be saved: {e}");
    std::fs::create_dir_all(dir).map_err(disk)?;
    let to = dir.join(r.url.rsplit('/').next().unwrap_or("update"));
    let (mut f, mut sum, mut n) = (std::fs::File::create(&to).map_err(disk)?, Sha256::new(), 0);
    fetch(&r.url, |b| { n += b.len() as u64; sum.update(b); got(n); f.write_all(b).map_err(disk) })?;
    let sum: String = sum.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if sum != r.sha { let _ = std::fs::remove_file(&to); return Err("The download was damaged and has been thrown away.".into()) }
    Ok(to)
}

fn run(c: &mut Command) -> Result<(), String> {
    let o = c.output().map_err(|e| e.to_string())?;
    if o.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stderr).trim().chars().take(160).collect()) }
}

/// Puts `new` in the place of `old`, or leaves everything as it was.
fn swap(new: &Path, old: &Path) -> Result<(), String> {
    let mut aside = old.as_os_str().to_owned();
    aside.push(".old");
    let aside = PathBuf::from(aside);
    let drop = |p: &Path| { let _ = if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) }; };
    drop(&aside);
    let had = old.exists();
    if had { std::fs::rename(old, &aside).map_err(|e| e.to_string())? }
    if let Err(e) = std::fs::rename(new, old) { if had { let _ = std::fs::rename(&aside, old); } return Err(e.to_string()) }
    drop(&aside);
    Ok(())
}

/// Replaces this copy of the game and returns what starts the new one.
fn install(file: &Path, way: &Way) -> Result<Command, String> {
    match way {
        Way::Setup => {
            let mut c = Command::new(file);
            // Setup waits for the game to close, replaces it and starts it again; see packaging/windows.iss.
            c.args(["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/FORCECLOSEAPPLICATIONS", "/relaunch=1"]);
            Ok(c)
        }
        Way::App(app) => {
            let (disk, new) = (file.with_extension("disk"), app.with_extension("new"));
            let _ = std::fs::remove_dir_all(&new);
            std::fs::create_dir_all(&disk).map_err(|e| e.to_string())?;
            run(Command::new("hdiutil").args(["attach", "-nobrowse", "-readonly", "-mountpoint"]).arg(&disk).arg(file))?;
            let copied = run(Command::new("ditto").arg(disk.join("Age of Nations.app")).arg(&new)).and_then(|_| run(Command::new("codesign").args(["--verify", "--deep", "--strict"]).arg(&new)));
            let _ = run(Command::new("hdiutil").arg("detach").arg(&disk));
            copied.and_then(|_| swap(&new, app)).inspect_err(|_| { let _ = std::fs::remove_dir_all(&new); })?;
            let mut c = Command::new("open");
            c.arg("-n").arg(app);
            Ok(c)
        }
        Way::Folder(dir) => {
            // Beside the game, as only there files can be moved into place at once.
            let new = dir.join(".update");
            let _ = std::fs::remove_dir_all(&new);
            std::fs::create_dir(&new).map_err(|e| e.to_string())?;
            let done = run(Command::new("tar").arg("-xzf").arg(file).arg("-C").arg(&new).arg("--strip-components=1")).and_then(|_| {
                let mut all: Vec<_> = std::fs::read_dir(&new).map_err(|e| e.to_string())?.flatten().map(|f| f.file_name()).collect();
                // The program last: should this break off, the old one is still there to try again.
                all.sort_by_key(|n| n == "ageofnations");
                all.iter().try_for_each(|n| swap(&new.join(n), &dir.join(n)))
            });
            let _ = std::fs::remove_dir_all(&new);
            done.map(|_| Command::new(dir.join("ageofnations")))
        }
        Way::Page => Err("This copy is updated the way it was installed.".into()),
    }
}

fn browse(url: &str) {
    let _ = match std::env::consts::OS { "windows" => Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn(), "macos" => Command::new("open").arg(url).spawn(), _ => Command::new("xdg-open").arg(url).spawn() };
}

impl Updater {
    /// Looks for a newer version in the background. Without internet nothing is said. `dir` is a folder of the player's own for the download.
    pub fn look(dir: PathBuf) -> Updater {
        let _ = std::fs::remove_dir_all(&dir);
        let (tell, news) = channel();
        std::thread::spawn(move || {
            let mut answer = vec![];
            let ok = fetch(LATEST, |b| { answer.extend(b); if answer.len() < 1 << 20 { Ok(()) } else { Err(String::new()) } });
            if let (Ok(()), Some(r)) = (ok, newer(&answer, NOW, way().file())) { let _ = tell.send(News::Out(r)); }
        });
        Updater { news: Some(news), dir, ..Default::default() }
    }
    /// For pictures.
    pub fn example() -> Updater { Updater { release: Some(Release { version: "9.9.9".into(), url: String::new(), size: 100, sha: String::new() }), state: State::Out, ..Default::default() } }

    fn get(&mut self) {
        let (Some(r), dir, (tell, news)) = (self.release.clone(), self.dir.clone(), channel()) else { return };
        (self.news, self.state) = (Some(news), State::Getting(0));
        std::thread::spawn(move || {
            let end = download(&r, &dir, |n| { let _ = tell.send(News::Got(n)); });
            let _ = tell.send(end.map_or_else(News::Failed, News::Ready));
        });
    }

    /// In a corner of the main menu. Returns true when the new version is about to start and this one has to close.
    pub fn draw(&mut self, ui: &mut Ui, art: &mut Art) -> bool {
        while let Some(n) = self.news.as_ref().and_then(|n| n.try_recv().ok()) {
            match n {
                News::Out(r) => (self.release, self.state) = (Some(r), State::Out),
                News::Got(n) => self.state = State::Getting(n),
                News::Ready(f) => self.state = State::Ready(f),
                News::Failed(why) => self.state = State::Failed(why),
            }
        }
        let s = ui.s;
        art.text(&format!("Version {NOW}"), 16.0 * s, screen_height() - 14.0 * s, 15.0 * s, DIM, false);
        let Some(r) = self.release.clone() else { return false };
        let p = Rect::new(screen_width() - 376.0 * s, screen_height() - 142.0 * s, 360.0 * s, 126.0 * s);
        ui.panel(art, p);
        art.text(&format!("Version {} is out", r.version), p.x + 18.0 * s, p.y + 32.0 * s, 20.0 * s, GOLD_C, true);
        let way = way();
        let line = match &self.state {
            State::Getting(n) => format!("Downloading: {} of {} MB", n / 1_000_000, r.size / 1_000_000),
            State::Ready(_) => "Downloaded. The game closes and starts again.".into(),
            State::Failed(why) => why.clone(),
            _ if way == Way::Page => "Its page has the file for your system.".into(),
            _ => format!("{} MB. You can go on playing meanwhile.", r.size / 1_000_000),
        };
        let size = (15.0 * s).min(15.0 * s * 324.0 * s / art.width(&line, 15.0 * s, false).max(1.0));
        art.text(&line, p.x + 18.0 * s, p.y + 58.0 * s, size, if matches!(self.state, State::Failed(_)) { BAD } else { INK }, false);
        let (left, right) = (Rect::new(p.x + 18.0 * s, p.y + 74.0 * s, 156.0 * s, 36.0 * s), Rect::new(p.x + 186.0 * s, p.y + 74.0 * s, 156.0 * s, 36.0 * s));
        if ui.button(art, right, "What is new", true) { browse(&format!("{HOME}tag/v{}", r.version)) }
        match &self.state {
            State::Getting(n) => {
                art.rect(left.x, left.y + 14.0 * s, left.w, 8.0 * s, Color::new(0.0, 0.0, 0.0, 0.5));
                art.rect(left.x, left.y + 14.0 * s, left.w * (*n as f32 / r.size as f32).min(1.0), 8.0 * s, GOLD_C);
            }
            State::Ready(f) => if ui.button(art, left, "Install now", true) {
                match install(f, &way).and_then(|mut c| c.spawn().map_err(|e| e.to_string())) { Ok(_) => return true, Err(e) => self.state = State::Failed(format!("Not installed: {e}")) }
            },
            _ if way == Way::Page => if ui.button(art, left, "Open the page", true) { browse(&format!("{HOME}latest")) },
            _ => if ui.button(art, left, if matches!(self.state, State::Failed(_)) { "Try again" } else { "Update" }, true) { self.get() },
        }
        false
    }
}

#[test]
fn only_newer_releases_with_a_file_for_this_system_count() {
    let answer = |tag: &str, url: &str| format!(r#"{{"tag_name":"{tag}","assets":[{{"name":"AgeOfNations-1-linux.deb"}},{{"name":"AgeOfNations-1-macos.dmg","size":7,"digest":"sha256:ab","browser_download_url":"{url}"}}]}}"#).into_bytes();
    let ours = format!("{HOME}download/v0.10.0/AgeOfNations-1-macos.dmg");
    assert_eq!(newer(&answer("v0.10.0", &ours), "0.9.1", "-macos.dmg"), Some(Release { version: "0.10.0".into(), url: ours.clone(), size: 7, sha: "ab".into() }));
    for (tag, now, file, url) in [("v0.9.1", "0.9.1", "-macos.dmg", &ours[..]), ("v0.9.0", "0.10.0", "-macos.dmg", &ours), ("v1.0.0", "0.9.1", "-windows-setup.exe", &ours), ("v1.0.0", "0.9.1", "-linux.deb", &ours), ("nightly", "0.9.1", "-macos.dmg", &ours), ("v1.0.0", "0.9.1", "-macos.dmg", "https://example.org/x.dmg")] {
        assert_eq!(newer(&answer(tag, url), now, file), None, "{tag} {now} {file} {url}");
    }
    assert_eq!(newer(b"no json", "0.1.0", "-macos.dmg"), None);
}

/// The archive replaces what it brings and leaves the player's own files beside it.
#[cfg(unix)]
#[test]
fn an_unpacked_copy_is_replaced_in_place() {
    let t = std::env::temp_dir().join(format!("aon-update-{:x}", net::random()));
    let (dir, pack) = (t.join("game"), t.join("ageofnations"));
    for (d, v) in [(&dir, "old"), (&pack, "new")] {
        std::fs::create_dir_all(d.join("assets")).unwrap();
        std::fs::write(d.join("ageofnations"), v).unwrap();
        std::fs::write(d.join("assets").join(v), v).unwrap();
    }
    std::fs::write(dir.join("ratings.bin"), "mine").unwrap();
    run(Command::new("tar").arg("-czf").arg(t.join("a.tar.gz")).arg("-C").arg(&t).arg("ageofnations")).unwrap();
    let c = install(&t.join("a.tar.gz"), &Way::Folder(dir.clone())).unwrap();
    assert_eq!(c.get_program(), dir.join("ageofnations"));
    let mut all: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|f| f.file_name().into_string().unwrap()).collect();
    all.sort();
    assert_eq!(all, ["ageofnations", "assets", "ratings.bin"]);
    assert_eq!((std::fs::read_to_string(dir.join("ageofnations")).unwrap().as_str(), dir.join("assets/new").exists(), dir.join("assets/old").exists()), ("new", true, false));
    // A broken archive changes nothing.
    std::fs::write(t.join("b.tar.gz"), "nonsense").unwrap();
    assert!(install(&t.join("b.tar.gz"), &Way::Folder(dir.clone())).is_err() && dir.join("ageofnations").exists() && !dir.join(".update").exists());
    std::fs::remove_dir_all(t).unwrap();
}

/// The real thing: an app bundle given in `APP` becomes the newest release. `APP=... cargo test --release -p client the_newest -- --ignored --nocapture`
#[cfg(target_os = "macos")]
#[test]
#[ignore]
fn the_newest_release_installs() {
    let way = Way::of(&PathBuf::from(std::env::var("APP").unwrap()).join("Contents/MacOS/ageofnations"));
    let mut answer = vec![];
    fetch(LATEST, |b| { answer.extend(b); Ok(()) }).unwrap();
    let r = newer(&answer, "0.0.9", way.file()).unwrap();
    println!("{way:?} {r:?}");
    let dir = std::env::temp_dir().join(format!("aon-newest-{:x}", net::random()));
    let wrong = Release { sha: "00".into(), ..r.clone() };
    assert!(download(&wrong, &dir, |_| {}).unwrap_err().contains("damaged") && std::fs::read_dir(&dir).unwrap().count() == 0);
    println!("{:?}", install(&download(&r, &dir, |_| {}).unwrap(), &way).unwrap());
    std::fs::remove_dir_all(dir).unwrap();
}

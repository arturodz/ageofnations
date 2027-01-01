//! Translated texts. The code says everything in English; a text is translated where it is drawn, measured or wrapped.
//! Each line of `es.txt` is a text and its translation, `{}` standing for what changes. What has no line of its own is put together from its parts.
use std::{borrow::Cow, cell::{Cell, RefCell}, collections::HashMap, sync::LazyLock};

pub const LANGUAGES: [&str; 2] = ["English", "Español"];
/// In front of what must stay as it is: messages, and what has been translated already. A name within a text has an end as well.
const RAW: char = '\u{2060}';
const END: char = '\u{2061}';
const MARKS: [char; 2] = [RAW, END];

struct Book { exact: HashMap<&'static str, &'static str>, small: HashMap<String, &'static str>, forms: Vec<(Vec<&'static str>, &'static str)> }
static SPANISH: LazyLock<Book> = LazyLock::new(|| Book::of(include_str!("es.txt")));
thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static SEEN: RefCell<HashMap<String, String>> = RefCell::default();
}

pub fn choose(language: usize) { ON.set(language == 1) }
pub fn raw(s: &str) -> String { format!("{RAW}{s}") }
pub fn named(s: &str) -> String { format!("{RAW}{s}{END}") }
/// Translated once and for all, before it is cut into pieces.
pub fn fixed(s: &str) -> String { raw(&tr(s)) }

/// The text as it is shown.
pub fn tr(s: &str) -> Cow<'_, str> {
    if let Some(s) = s.strip_prefix(RAW).filter(|s| !s.contains(MARKS)) { return s.into() }
    if !ON.get() { return if s.contains(MARKS) { s.replace(MARKS, "").into() } else { s.into() } }
    SEEN.with_borrow_mut(|seen| {
        if let Some(t) = seen.get(s) { return t.clone().into() }
        // Clocks and counters make new texts all the time.
        if seen.len() > 4000 { seen.clear() }
        let t = SPANISH.say(s, 0).0.replace(MARKS, "");
        seen.insert(s.into(), t.clone());
        t.into()
    })
}

fn first(s: &str, f: fn(char) -> char) -> String { let mut c = s.chars(); c.next().map(f).into_iter().chain(c).collect() }
fn up(c: char) -> char { c.to_uppercase().next().unwrap_or(c) }
fn down(c: char) -> char { c.to_lowercase().next().unwrap_or(c) }

impl Book {
    fn of(text: &'static str) -> Book {
        let mut b = Book { exact: HashMap::new(), small: HashMap::new(), forms: vec![] };
        for (from, to) in text.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('|')) {
            if from.contains("{}") { b.forms.push((from.split("{}").collect(), to)) } else { b.exact.insert(from, to); b.small.insert(from.to_lowercase(), to); }
        }
        // The most particular first.
        b.forms.sort_by_key(|f| std::cmp::Reverse(f.0.iter().map(|p| p.len()).sum::<usize>()));
        b
    }

    /// The translation, and whether all of it is one. What is unknown stays as it is.
    fn say(&self, s: &str, deep: u8) -> (String, bool) {
        if s.starts_with(RAW) && s.find(END).is_none_or(|i| i + END.len_utf8() == s.len()) || !s.chars().any(char::is_alphabetic) { return (s.into(), true) }
        if let Some(t) = self.exact.get(s) { return ((*t).into(), true) }
        // In the middle of a sentence words begin small.
        if let Some(t) = self.small.get(&s.to_lowercase()) { return (if s.starts_with(char::is_lowercase) { first(t, down) } else { (*t).into() }, true) }
        // Descriptions of two sentences lose their last stop when something follows.
        if let Some(t) = self.exact.get(format!("{s}.").as_str()) { return (t.trim_end_matches('.').into(), true) }
        let mut partly = None;
        if deep > 7 { return (s.into(), false) }
        for (parts, to) in &self.forms {
            let Some(args) = fit(parts, s) else { continue };
            let args: Vec<(String, bool)> = args.into_iter().map(|a| self.say(a, deep + 1)).collect();
            let t = fill(to, &args);
            if args.iter().all(|a| a.1) { return (t, true) }
            partly.get_or_insert(t);
        }
        let big = first(s, up);
        if big != s { let (t, all) = self.say(&big, deep + 1); if t != big { let t = first(&t, down); if all { return (t, true) } partly.get_or_insert(t); } }
        // A number and what there is that many of; a sentence and its end; the parts of a list.
        let digits = s.len() - s.trim_start_matches(|c: char| !c.is_alphabetic() && c != RAW).len();
        let end = s.trim_end_matches(['.', '!', '?', ' ']).len();
        let mut cuts = vec![];
        if digits > 0 { cuts.push((digits, digits, "")) }
        if end < s.len() && end > 0 { cuts.push((end, end, "")) }
        for i in [s.rfind(". "), s.find(". ")].into_iter().flatten() { cuts.push((i + 1, i + 2, " ")) }
        for (sep, to) in [("; ", "; "), (": ", ": "), (", ", ", "), (" and ", " y ")] { if let Some(i) = s.find(sep) { cuts.push((i, i + sep.len(), to)) } }
        for (a, b, to) in cuts {
            let (l, r) = (self.say(&s[..a], deep + 1), self.say(&s[b..], deep + 1));
            let t = format!("{}{to}{}", l.0, r.0);
            if l.1 && r.1 { return (t, true) }
            if l.0 != s[..a] || r.0 != s[b..] { partly.get_or_insert(t); }
        }
        (partly.unwrap_or_else(|| s.into()), false)
    }
}

/// What stands in the gaps, if the text has this form.
fn fit<'a>(parts: &[&str], s: &'a str) -> Option<Vec<&'a str>> {
    let mut rest = s.strip_prefix(parts[0])?.strip_suffix(parts[parts.len() - 1])?;
    let mut args = vec![];
    // From the end, because what comes first may be a whole sentence.
    for p in parts[1..parts.len() - 1].iter().rev() { let i = rest.rfind(p)?; args.push(&rest[i + p.len()..]); rest = &rest[..i] }
    args.push(rest);
    args.reverse();
    Some(args)
}
fn fill(to: &str, args: &[(String, bool)]) -> String {
    if !to.contains("{}") { return args.iter().enumerate().fold(to.to_string(), |t, (i, a)| t.replace(&format!("{{{i}}}"), &a.0)) }
    let mut args = args.iter();
    let mut t = String::new();
    for (i, p) in to.split("{}").enumerate() { if i > 0 { t += args.next().map_or("", |a| &a.0) } t += p }
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::*;

    fn es(s: &str) -> String { SPANISH.say(s, 0).0.replace(MARKS, "") }

    #[test]
    fn texts_are_put_together() {
        for (en, want) in [
            ("Villager", "Aldeano"), ("town center", "centro urbano"), ("5 of 25 villagers", "5 de 25 aldeanos"), ("Wave 2 of 5: 14 archers", "Oleada 2 de 5: 14 arqueros"),
            ("50 food, 20 gold", "50 de comida, 20 de oro"), ("Knights +20 health, +2 attack", "Caballeros +20 de salud, +2 de ataque"), ("3:07", "3:07"),
            ("Health 45, attack 4, range 5, armour 0/1", "Salud 45, ataque 4, alcance 5, armadura 0/1"), ("Zorro", "Zorro"),
            (&format!("{} wants a rematch", named("Gold")), "Gold quiere la revancha"), (&raw("Food"), "Food"),
        ] { assert_eq!(es(en), want) }
        assert_eq!((tr("Food"), tr(&raw("Food"))), ("Food".into(), "Food".into()));
    }

    /// Every text between quotes, with what stands before it, outside tests and comments.
    fn quoted(s: &str) -> Vec<(String, String)> {
        let s = s.split("#[cfg(test)]\nmod ").next().unwrap();
        let mut code = String::new();
        for (i, p) in s.split("\n#[test]\n").enumerate() { code += if i == 0 { p } else { p.split_once("\n}\n").map_or("", |x| x.1) } }
        let (c, mut out, mut i) = (code.chars().collect::<Vec<_>>(), vec![], 0);
        while i < c.len() {
            match c[i] {
                '/' if c.get(i + 1) == Some(&'/') => while i < c.len() && c[i] != '\n' { i += 1 },
                '\'' if c.get(i + 1) == Some(&'\\') => i += 3,
                '\'' if c.get(i + 2) == Some(&'\'') => i += 2,
                '"' => {
                    let (from, mut t) = (i, String::new());
                    i += 1;
                    while c[i] != '"' { if c[i] == '\\' { i += 1 } t.push(c[i]); i += 1 }
                    out.push((c[from.saturating_sub(24)..from].iter().collect(), t));
                }
                _ => {}
            }
            i += 1;
        }
        out
    }
    /// A format string with a number in every gap.
    fn sample(t: &str) -> String {
        let (mut out, mut inside) = (String::new(), false);
        for c in t.chars() { match c { '{' => { inside = true; out.push('7') } '}' => inside = false, c if !inside => out.push(c), _ => {} } }
        out
    }

    /// Fails with the texts that have no translation: add a line for each to `es.txt`.
    #[test]
    fn everything_has_a_translation() {
        let src = |p: &str| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(p);
        let mut texts: Vec<String> = vec![];
        // Files without words for the player.
        let mute = ["llm.rs", "art.rs", "scenes.rs", "town.rs", "sound.rs", "relief.rs", "water.rs", "fields.rs", "fire.rs", "quiet.rs", "lang.rs", "music.rs", "main.rs", "pages.rs"];
        for f in std::fs::read_dir(src("src")).unwrap().map(|f| f.unwrap().path()) {
            let name = f.file_name().unwrap().to_string_lossy().into_owned();
            if !name.ends_with(".rs") || mute.contains(&name.as_str()) { continue }
            for (before, t) in quoted(&std::fs::read_to_string(&f).unwrap()) {
                let own = ["arg(", "flag(", "num(", "expect(", "println!(", "panic!(", "env(", "env!(", "assert!(", "var_os(", "var(", "fail(", "check(", "serde_json::json!(", "name(", "join("].iter().any(|p| before.trim_end().ends_with(p));
                let code = t.contains("gl_") || t.contains("vec2") || t.contains('\n') || ["cmd:", "go:", "XDG_", "CARGO_", "NS", "AppKit", "Ctrl+", "Shift+", "Pad", "Page"].iter().any(|p| t.starts_with(p)) || ["Tab", "Enter", "Bksp", "Insert", "Home", "End"].contains(&t.as_str());
                // Chat lines for a picture.
                let code = code || t.contains("good luck") || t.contains("On my way") || t.contains("I am going for knights") || t.contains("wider than the sheet");
                let words = sample(&t).chars().filter(|c| c.is_alphabetic()).count() > 1 && (t.contains(' ') || t.starts_with(char::is_uppercase));
                if words && !own && !code { texts.push(sample(&t)) }
            }
        }
        for f in ["../server/src/lib.rs", "../server/src/store.rs"] {
            for (before, t) in quoted(&std::fs::read_to_string(src(f)).unwrap()) {
                if ["Err(", "Reject(", "ok_or(", "error = ", "refuse(from, ", "Err(format!("].iter().any(|p| before.ends_with(p)) && !t.is_empty() { texts.push(sample(&t)) }
            }
        }
        texts.extend(ALL.iter().map(|k| k.name()).chain(TECHS.iter().flat_map(|t| [t.name, t.desc])).chain(MAP_KINDS.iter().flat_map(|m| [m.name(), m.about()])).map(String::from));
        for c in &CIVS { texts.extend([c.name, c.history, c.play, c.team].iter().chain(c.bonuses).map(|t| t.to_string())) }
        texts.extend(sim::VICTORIES.iter().flat_map(|v| [v.name(), v.about().into()]).chain(sim::STARTS.iter().flat_map(|v| [v.name(), v.about().into()])));
        // As the pages of a people put them together.
        for o in &sim::OWN { texts.extend([o.name, o.about].map(String::from)) }
        for c in 0..CIVS.len() { texts.extend([crate::civs::specials(c), crate::civs::lacks(c), crate::civs::good_at(c)]); for m in 0..CIVS.len() { texts.extend(crate::civs::counters(c, m).1) } }
        texts.sort();
        texts.dedup();
        let missing: Vec<&String> = texts.iter().filter(|t| !SPANISH.say(t, 0).1).collect();
        assert!(missing.is_empty(), "{} of {} texts have no translation in es.txt:\n{}", missing.len(), texts.len(), missing.iter().map(|t| format!("{t}\n")).collect::<String>());
    }

    #[test]
    fn lines_are_whole_and_their_letters_are_in_the_fonts() {
        let mut letters = std::collections::BTreeSet::new();
        for l in include_str!("es.txt").lines().filter(|l| !l.starts_with('#')) {
            let (from, to) = l.split_once('|').unwrap_or_else(|| panic!("no translation: {l}"));
            assert!(!to.is_empty() && !to.contains('|'), "{l}");
            if from.contains("{}") && to.contains("{}") { assert_eq!(from.matches("{}").count(), to.matches("{}").count(), "{l}") }
            letters.extend(to.chars());
        }
        letters.extend(LANGUAGES[1].chars());
        for f in ["AlegreyaSans-Medium.ttf", "AlegreyaSC-Bold.ttf"] {
            let b = std::fs::read(crate::art::asset_dir().join("fonts").join(f)).unwrap();
            let n = |i: usize| u16::from_be_bytes([b[i], b[i + 1]]) as usize;
            let long = |i: usize| n(i) << 16 | n(i + 2);
            let map = (0..n(4)).map(|i| 12 + i * 16).find(|&i| &b[i..i + 4] == b"cmap").map(|i| long(i + 8)).unwrap();
            // Runs of letters with a picture each: the table every font has for the usual alphabets.
            let t = (0..n(map + 2)).map(|i| map + long(map + 8 + i * 8)).find(|&t| n(t) == 4).unwrap();
            let k = n(t + 6);
            for c in letters.iter().map(|c| *c as usize) { assert!((0..k / 2).any(|i| n(t + 14 + i * 2) >= c && n(t + 16 + k + i * 2) <= c), "{f} has no {:?}", char::from_u32(c as u32)) }
        }
    }
}

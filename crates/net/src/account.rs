//! Accounts without ever sending a password, because the protocol is plain UDP: the password becomes a key on the player's own
//! machine, the server stores only the public half, and logging in means signing something the server has just made up.
use argon2::{Algorithm, Argon2, Params, Version};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};

pub const NAME: std::ops::RangeInclusive<usize> = 3..=16;
pub const PASSWORD: std::ops::RangeInclusive<usize> = 8..=64;
pub type Key = [u8; 32];
pub type Salt = [u8; 16];

pub fn secure() -> Key {
    let mut b = [0; 32];
    getrandom::fill(&mut b).expect("the system has no random numbers");
    b
}

/// What makes two names the same, or None for a name nobody may have. Only Latin letters, because others have the same shapes.
pub fn same(name: &str) -> Option<String> {
    let fine = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_' || (('\u{c0}'..='\u{ff}').contains(&c) && c.is_alphabetic());
    (NAME.contains(&name.chars().count()) && name.chars().all(fine)).then(|| name.to_lowercase())
}

/// Every name has a salt, taken or not, so asking for one tells nobody which accounts exist.
pub fn salt(server: &Key, name: &str) -> Salt {
    let h = Sha256::new().chain_update(server).chain_update(name.to_lowercase()).finalize();
    h[..16].try_into().unwrap()
}

/// Takes a good part of a second on purpose: that is what trying a list of passwords costs, for each one.
pub fn derive(password: &str, salt: &Salt, name: &str) -> Key {
    let (mut out, salt) = ([0; 32], [&salt[..], name.to_lowercase().as_bytes()].concat());
    let cost = Params::new(64 * 1024, 3, 1, Some(32)).expect("fixed numbers");
    Argon2::new(Algorithm::Argon2id, Version::V0x13, cost).hash_password_into(password.as_bytes(), &salt, &mut out).expect("fixed lengths");
    out
}

/// What is signed: for this one attempt, this session, this name, and the address the player meant to reach,
/// so that no server can pass it on to another. `new` is the public key of an account being made.
fn oath(nonce: &Key, session: u64, name: &str, address: &str, new: &Option<Key>) -> Vec<u8> {
    crate::encode(&("age of nations login", nonce, session, name, address, new))
}
pub fn public(key: &Key) -> Key { SigningKey::from_bytes(key).verifying_key().to_bytes() }
pub fn sign(key: &Key, nonce: &Key, session: u64, name: &str, address: &str, new: &Option<Key>) -> Vec<u8> {
    SigningKey::from_bytes(key).sign(&oath(nonce, session, name, address, new)).to_bytes().to_vec()
}
pub fn signed(public: &Key, sig: &[u8], nonce: &Key, session: u64, name: &str, address: &str, new: &Option<Key>) -> bool {
    let (Ok(k), Ok(s)) = (VerifyingKey::from_bytes(public), Signature::from_slice(sig)) else { return false };
    k.verify_strict(&oath(nonce, session, name, address, new), &s).is_ok()
}

/// `host`, `host:port`, `aon://host:port` and IPv6 with or without brackets, all written as `host:port`.
pub fn address(text: &str) -> Option<String> {
    let t = text.trim().to_lowercase();
    let t = t.strip_prefix("aon://").unwrap_or(&t).trim_end_matches('/');
    let (host, port) = if let Some(rest) = t.strip_prefix('[') {
        let (h, p) = rest.split_once(']')?;
        (h, if p.is_empty() { None } else { Some(p.strip_prefix(':')?) })
    } else if t.matches(':').count() > 1 { (t, None) } else { t.split_once(':').map_or((t, None), |(h, p)| (h, Some(p))) };
    let port: u16 = port.map_or(Some(crate::PORT), |p| p.parse().ok()).filter(|p| *p > 0)?;
    if host.contains(':') { return host.parse::<std::net::Ipv6Addr>().ok().map(|h| format!("[{h}]:{port}")) }
    let fine = !host.is_empty() && host.len() <= 253 && host.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '.' || c == '_');
    fine.then(|| format!("{host}:{port}"))
}

/// An invitation, `aon://host:port/CODE`, as the address and the code.
pub fn invitation(text: &str) -> Option<(String, String)> {
    let (host, code) = text.trim().trim_start_matches("aon://").split_once('/')?;
    (!code.is_empty() && code.len() <= 24 && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).then_some(())?;
    Some((address(host)?, code.to_uppercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_read_in_every_usual_form() {
        for (from, to) in [
            ("play.example.org", Some("play.example.org:4655")), (" aon://Play.example.org:99/ ", Some("play.example.org:99")), ("10.0.0.1:4700", Some("10.0.0.1:4700")),
            ("::1", Some("[::1]:4655")), ("[::1]", Some("[::1]:4655")), ("aon://[2001:db8::7]:12", Some("[2001:db8::7]:12")),
            ("", None), ("a b", None), ("host:", None), ("host:0", None), ("host:99999", None), ("[::1", None), ("[::1]x", None), ("https://x.org", None), ("1:2:3", None),
        ] { assert_eq!(address(from).as_deref(), to, "{from:?}"); }
    }

    #[test]
    fn an_invitation_is_an_address_and_a_code() {
        assert_eq!(invitation(" aon://play.example.org/ab12-cd34 "), Some(("play.example.org:4655".into(), "AB12-CD34".into())));
        for t in ["aon://play.example.org/", "play.example.org", "aon://a/b/c", "https://x.org/CODE", "aon:///CODE"] { assert_eq!(invitation(t), None, "{t}") }
    }

    #[test]
    fn names_that_look_alike_or_hide_something_are_refused() {
        assert_eq!((same("Ann_7").as_deref(), same("JOSÉ").as_deref()), (Some("ann_7"), Some("josé")));
        for n in ["ab", "seventeen_letters", "a b c", "ann\u{200b}", "\u{430}nn", "ann\u{301}", "ann\n", "×××"] { assert_eq!(same(n), None, "{n:?}") }
    }

    #[test]
    fn a_signature_counts_for_one_attempt_only() {
        let (k, n) = (secure(), secure());
        let s = sign(&k, &n, 1, "Ann", "a:1", &None);
        let p = public(&k);
        assert!(signed(&p, &s, &n, 1, "Ann", "a:1", &None));
        assert!(!signed(&p, &s, &secure(), 1, "Ann", "a:1", &None) && !signed(&p, &s, &n, 2, "Ann", "a:1", &None) && !signed(&p, &s, &n, 1, "Bob", "a:1", &None));
        assert!(!signed(&p, &s, &n, 1, "Ann", "b:1", &None) && !signed(&p, &s, &n, 1, "Ann", "a:1", &Some(p)) && !signed(&public(&secure()), &s, &n, 1, "Ann", "a:1", &None) && !signed(&p, &s[1..], &n, 1, "Ann", "a:1", &None));
    }
}

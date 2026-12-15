// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Jeremi16

//! Dryisle (plan/07): an update's setup installed only when signed with Dryisle's own minisign key. Its published
//! SHA-256 only shows the download came whole (whoever can change the setup on GitHub can change its checksum
//! too); the signature shows Dryisle's key made it. The signature's trusted comment names the setup's file and
//! version, so a setup signed for an older version can't be passed off as a newer one.

use std::io::Read;

use minisign_verify::{PublicKey, Signature};

/// The public keys, one a line, from packaging/windows/minisign.pub (comments and blank lines left out).
const KEYS_FILE: &str = include_str!("../../../packaging/windows/minisign.pub");

/// Version `version`'s setup, as Dryisle's release workflow names it.
pub fn setup_name(version: &str) -> String {
    format!("dryisle-{version}-windows-x64-setup.exe")
}

/// The trusted comment the release workflow signs with, for `file` at `version`.
pub fn trusted_comment(file: &str, version: &str) -> String {
    format!("file:{file} version:{version}")
}

/// Dryisle's update keys, as built in.
pub fn keys() -> Vec<&'static str> {
    keys_in(KEYS_FILE)
}

/// The keys in a minisign.pub-like `text`: each line that isn't a comment ("#", minisign's "untrusted comment:").
fn keys_in(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| {
            !line.is_empty() && !line.starts_with('#') && !line.starts_with("untrusted comment:")
        })
        .collect()
}

/// Why a setup was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// This Dryisle has no key built in: nothing can be installed.
    NoKey,
    /// The signature can't be read, or no key of ours made it, or it doesn't match the setup.
    BadSignature,
    /// Signed, but for another file or version (an older setup passed off as this one).
    WrongRelease,
    /// The setup couldn't be read.
    Unreadable,
}

/// Whether `setup` (read through) is version `version`'s setup named `file`, signed with one of `keys`
/// (`signature`: its .minisig as published). Only pre-hashed signatures, as minisign makes them.
pub fn check(
    setup: impl Read,
    signature: &str,
    file: &str,
    version: &str,
    keys: &[&str],
) -> Result<(), Refused> {
    let keys: Vec<PublicKey> = keys
        .iter()
        .filter_map(|key| PublicKey::from_base64(key).ok())
        .collect();
    if keys.is_empty() {
        return Err(Refused::NoKey);
    }
    let signature = Signature::decode(signature).map_err(|_| Refused::BadSignature)?;
    let key = keys
        .iter()
        .find(|key| key.verify_stream(&signature).is_ok())
        .ok_or(Refused::BadSignature)?;
    let mut verifier = key
        .verify_stream(&signature)
        .map_err(|_| Refused::BadSignature)?;
    let mut setup = setup;
    let mut piece = vec![0u8; 64 * 1024];
    loop {
        match setup.read(&mut piece) {
            Ok(0) => break,
            Ok(read) => verifier.update(&piece[..read]),
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return Err(Refused::Unreadable),
        }
    }
    // The setup and the trusted comment both, under the key.
    verifier.finalize().map_err(|_| Refused::BadSignature)?;
    let said: Vec<&str> = signature.trusted_comment().split_whitespace().collect();
    let wanted = trusted_comment(file, version);
    if said != wanted.split_whitespace().collect::<Vec<_>>() {
        return Err(Refused::WrongRelease);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test keys only (made for these tests from fixed seeds; they sign nothing real).
    const KEY_A: &str = "RWTKNYdY9tJ+bOpKbGPinFIKvvVQexMuxfmVR3auvr57kkIe6mkURtIs";
    const KEY_B: &str = "RWQrTDQvVDPr5f0XJDhaoMdbZPt4zWAvodmR/ev3axPFjtcC6sg16fYY";
    const SETUP: &[u8] = b"Dryisle test setup\n";
    const FILE: &str = "dryisle-0.2.0-windows-x64-setup.exe";

    const GOOD: &str = "untrusted comment: signature from a test key
RUTKNYdY9tJ+bH7cxCqSa9yloGZOj4CaARE0zZgnr4PtNTjBXEMaMHiY9ZUvIqrmswUJaU03Gm2p6AblxS6hBMIpU6npiUUoUQg=
trusted comment: file:dryisle-0.2.0-windows-x64-setup.exe version:0.2.0
As4gWWThyoAHp2PMM9QsOZ+2U9cuaA8PFbKZxCFZL4xBmitJ/0VTobxueRrfb9JExPsliTg5o5MXAGyZkBYZBQ==
";
    const OTHER_KEY: &str = "untrusted comment: signature from a test key
RUQrTDQvVDPr5YCjnurFTbdCmKfI77Qg82qHy+w0rIHcSHcrjiEE8A8M97y7Rwyf+mQbwvBK49/E5UXw3jmKomfOzIiYzlLXhg8=
trusted comment: file:dryisle-0.2.0-windows-x64-setup.exe version:0.2.0
nZiBCab8zEvi/6M+ZjvBu3z0rFUUSIcXJipoQqr2HGwklMlwDUesdYJyvbdD5riAIuqaJT3ihJm61LGtW7k2Bw==
";
    const OLD: &str = "untrusted comment: signature from a test key
RUTKNYdY9tJ+bH7cxCqSa9yloGZOj4CaARE0zZgnr4PtNTjBXEMaMHiY9ZUvIqrmswUJaU03Gm2p6AblxS6hBMIpU6npiUUoUQg=
trusted comment: file:dryisle-0.1.0-windows-x64-setup.exe version:0.1.0
ZYNRUy8wZbUx/We9PLrPY08W4IBYsZXTEiwaYF/SypkooMkORaED0w6nfy2Tmp1hI1n/D/EODtexC1ZMSZ52AA==
";

    fn checked(setup: &[u8], signature: &str, version: &str, keys: &[&str]) -> Result<(), Refused> {
        check(setup, signature, &setup_name(version), version, keys)
    }

    #[test]
    fn a_setup_signed_with_our_key_is_taken() {
        assert_eq!(setup_name("0.2.0"), FILE);
        assert_eq!(checked(SETUP, GOOD, "0.2.0", &[KEY_A]), Ok(()));
        // With a second key beside it (a key being rotated in), either order.
        assert_eq!(checked(SETUP, GOOD, "0.2.0", &[KEY_B, KEY_A]), Ok(()));
    }

    #[test]
    fn a_changed_byte_is_refused() {
        let mut changed = SETUP.to_vec();
        changed[3] ^= 1;
        assert_eq!(
            checked(&changed, GOOD, "0.2.0", &[KEY_A]),
            Err(Refused::BadSignature)
        );
        let mut longer = SETUP.to_vec();
        longer.push(0);
        assert_eq!(
            checked(&longer, GOOD, "0.2.0", &[KEY_A]),
            Err(Refused::BadSignature)
        );
    }

    #[test]
    fn another_key_is_refused() {
        assert_eq!(
            checked(SETUP, OTHER_KEY, "0.2.0", &[KEY_A]),
            Err(Refused::BadSignature)
        );
    }

    #[test]
    fn an_older_signed_setup_is_not_a_newer_one() {
        // Signed by our key, but for 0.1.0: offered as 0.2.0, refused.
        assert_eq!(
            checked(SETUP, OLD, "0.2.0", &[KEY_A]),
            Err(Refused::WrongRelease)
        );
        assert_eq!(checked(SETUP, OLD, "0.1.0", &[KEY_A]), Ok(()));
        // The trusted comment changed by hand: its own signature no longer holds.
        let edited = GOOD.replace("version:0.2.0", "version:0.3.0");
        assert_eq!(
            checked(SETUP, &edited, "0.3.0", &[KEY_A]),
            Err(Refused::BadSignature)
        );
    }

    #[test]
    fn no_key_or_no_signature_installs_nothing() {
        assert_eq!(checked(SETUP, GOOD, "0.2.0", &[]), Err(Refused::NoKey));
        assert_eq!(
            checked(SETUP, GOOD, "0.2.0", &["not a key"]),
            Err(Refused::NoKey)
        );
        assert_eq!(
            checked(SETUP, "", "0.2.0", &[KEY_A]),
            Err(Refused::BadSignature)
        );
        assert_eq!(
            checked(SETUP, "<html>Not Found</html>", "0.2.0", &[KEY_A]),
            Err(Refused::BadSignature)
        );
    }

    #[test]
    fn keys_are_read_one_a_line() {
        let text = format!(
            "# comment\n\nuntrusted comment: minisign public key ABC\n{KEY_A}\n  {KEY_B}  \n"
        );
        assert_eq!(keys_in(&text), [KEY_A, KEY_B]);
        // The file as shipped: every key in it is one minisign reads.
        assert!(keys().iter().all(|key| PublicKey::from_base64(key).is_ok()));
    }
}

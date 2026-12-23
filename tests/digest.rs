//! `SPEC.md` 11.1: digests and their text form. Builds without the `hash` feature.

use fountain_syntax::{Digest, HASH_SCHEME_CURRENT, HashScheme};

fn counting_bytes() -> [u8; 32] {
    std::array::from_fn(|i| i as u8)
}

const HEX: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";

#[test]
fn hash2_38_text_form() {
    let v2 = Digest {
        scheme: HashScheme::V2,
        bytes: counting_bytes(),
    };
    let v1 = Digest {
        scheme: HashScheme::V1,
        bytes: counting_bytes(),
    };
    assert_eq!(v2.to_string(), format!("fs2:{HEX}"));
    assert_eq!(v1.to_string(), HEX);
    assert_eq!(v2.to_string().parse::<Digest>(), Ok(v2));
    assert_eq!(v1.to_string().parse::<Digest>(), Ok(v1));
    assert_eq!(HEX.parse::<Digest>().unwrap().scheme, HashScheme::V1);

    let upper = HEX.to_uppercase();
    let bad = [
        upper.clone(),
        format!("fs2:{upper}"),
        HEX[..63].to_string(),
        format!("{HEX}0"),
        format!("fs2:{}", &HEX[..63]),
        format!("fs2:{HEX}0"),
        format!("fs1:{HEX}"),
        format!("fs3:{HEX}"),
        format!(" {HEX}"),
        format!("{HEX} "),
        format!("fs2:{HEX}\n"),
        format!("fs2: {HEX}"),
        format!("FS2:{HEX}"),
        "fs2:".to_string(),
        "g".repeat(64),
        // Non-ASCII text of 64 bytes must be an error, not a panic.
        "é".repeat(32),
        String::new(),
    ];
    for text in bad {
        let err = text.parse::<Digest>().expect_err(&text);
        assert!(!err.to_string().is_empty());
    }
}

#[test]
fn hash2_38_parse_error_messages() {
    let message = |text: &str| text.parse::<Digest>().unwrap_err().to_string();

    for prefix in ["fs1:", "fs3:", "FS2:"] {
        assert_eq!(
            message(&format!("{prefix}{HEX}")),
            format!("not a digest: unknown scheme prefix {prefix:?}"),
        );
    }

    let length = "not a digest: expected 64 hexadecimal digits";
    for text in [
        HEX[..63].to_string(),
        format!("{HEX}0"),
        format!("fs2:{}", &HEX[..63]),
    ] {
        assert_eq!(message(&text), length, "{text}");
    }

    let digit = "not a digest: expected lowercase hexadecimal digits";
    for text in [HEX.to_uppercase(), "g".repeat(64)] {
        assert_eq!(message(&text), digit, "{text}");
    }
}

#[test]
fn hash2_38_parse_error_names_only_a_short_prefix() {
    let message = |text: &str| text.parse::<Digest>().unwrap_err().to_string();
    let unknown = |prefix: &str| format!("not a digest: unknown scheme prefix {prefix}");
    let length = "not a digest: expected 64 hexadecimal digits".to_string();
    let digit = "not a digest: expected lowercase hexadecimal digits".to_string();

    // A prefix is named only when it is at most 16 bytes long, colon included.
    for (text, expected) in [
        (":abc".to_string(), unknown(r#"":""#)),
        ("é:abc".to_string(), unknown(r#""é:""#)),
        ("\u{1b}:abc".to_string(), unknown(r#""\u{1b}:""#)),
        (
            format!("{}:", "x".repeat(15)),
            unknown(r#""xxxxxxxxxxxxxxx:""#),
        ),
        (format!("{}:", "x".repeat(16)), length.clone()),
        (format!("{HEX}:"), length.clone()),
        (format!("{}:", "é".repeat(10_000)), length.clone()),
        (format!("fs2:fs2:{HEX}"), length),
        (format!("{}:", &HEX[..63]), digit),
    ] {
        assert_eq!(message(&text), expected, "{text}");
    }
}

#[test]
fn hash2_39_scheme_numbers() {
    assert_eq!(HASH_SCHEME_CURRENT, 2);
    assert_eq!(HashScheme::V2.number(), HASH_SCHEME_CURRENT);
    assert_eq!(HashScheme::V1.number(), 1);
    let v1 = Digest {
        scheme: HashScheme::V1,
        bytes: counting_bytes(),
    };
    let v2 = Digest {
        scheme: HashScheme::V2,
        bytes: counting_bytes(),
    };
    assert_ne!(v1, v2);
}

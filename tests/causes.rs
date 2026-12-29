//! Capture the whole source chain without exposing it by default.
use errxiom::{Diagnose, ResultExt};
use std::{error::Error, fmt};

#[derive(Debug, thiserror::Error)]
#[error("{text}")]
struct Layer {
    text: &'static str,
    source: Option<Box<Layer>>,
}

fn layers(texts: &[&'static str]) -> Option<Box<Layer>> {
    let (text, rest) = texts.split_first()?;
    Some(Box::new(Layer {
        text,
        source: layers(rest),
    }))
}

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("NET")]
enum Network {
    #[error("request failed")]
    #[code(1)]
    #[failure("Could not contact the server")]
    Request(#[source] Layer),
    #[error("offline")]
    #[code(2)]
    Offline,
}

fn message(result: errxiom::Result<()>) -> String {
    result
        .unwrap_err()
        .captured_source()
        .unwrap()
        .message
        .clone()
}

#[test]
fn every_conversion_keeps_the_causes() {
    let fail = || {
        Err::<(), _>(Network::Request(
            *layers(&["connect error", "dns error"]).unwrap(),
        ))
    };
    let expected = "request failed: connect error: dns error";
    assert_eq!(message(fail().diagnose()), expected);
    assert_eq!(message(fail().diagnose_as(Network::Offline)), expected);
    assert_eq!(message(fail().diagnose_by(|_| Network::Offline)), expected);
    assert_eq!(message(fail().context("Load")), expected);
    assert_eq!(
        message(fail().context_as(Network::Offline, "Load")),
        expected
    );
    assert_eq!(message(fail().diagnose().context("Load")), expected);

    let d = fail().unwrap_err().into_diagnosis();
    assert_eq!(d.captured_source().unwrap().message, expected);
    // Converting a diagnosis again keeps what it already captured.
    let d = d.into_diagnosis();
    assert!(!d.to_string().contains("dns error"));
    assert!(format!("{d:#}").contains(expected));
}

#[test]
fn causes_already_in_the_text_are_skipped() {
    for (texts, expected) in [
        (
            &["database: locked", "locked", "disk"][..],
            "database: locked: disk",
        ),
        (&["same", "same", "other"], "same: other"),
        // Similar text is not proof that the cause is already there.
        (
            &["cannot open denied.txt", "denied"],
            "cannot open denied.txt: denied",
        ),
        (&["access denied", "denied"], "access denied: denied"),
        (&["outer", "", "inner"], "outer: inner"),
        (&["único", "año"], "único: año"),
    ] {
        assert_eq!(message(Err(*layers(texts).unwrap()).context("x")), expected);
    }
}

#[test]
fn a_cyclic_chain_ends() {
    #[derive(Debug)]
    struct Cycle;
    impl fmt::Display for Cycle {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("cycle")
        }
    }
    impl Error for Cycle {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            Some(self)
        }
    }
    assert_eq!(message(Err(Cycle).context("x")), "cycle");
}

#[cfg(feature = "serde")]
#[test]
fn the_public_view_never_contains_causes() {
    let error = Network::Request(*layers(&["secret host"]).unwrap());
    let d = Err::<(), _>(error).diagnose().unwrap_err().show_all();
    let public = serde_json::to_string(&d.public_view()).unwrap();
    assert!(!public.contains("secret host"));
    let verbose = serde_json::to_string(&d.verbose_view()).unwrap();
    assert!(verbose.contains("request failed: secret host"));
}

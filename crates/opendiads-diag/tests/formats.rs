//! The P2-5 acceptance: the `.odiag` format round-trips, and CSV exports interoperably.
//!
//! D50's three layers, exercised at the layer that exists now (the format and the
//! converters; the Studio UI is a later batch):
//!
//!   1. the own format is the truth -- so it must round-trip EXACTLY, including record kinds
//!      this build does not know (forward compatibility is the reason to own a format);
//!   2. export is an interchange -- CSV must be readable by anything that reads CSV, which
//!      means a header row and RFC 4180 quoting;
//!   3. streaming -- a large dump must be walkable without holding it all in memory.
//!
//! Sabotage that reddens this: change the record length, drop the magic, or make the
//! unknown-kind byte collapse to a known one.

use opendiads_diag::{csv, odiag, Kind, Record};

fn sample() -> Vec<Record> {
    vec![
        Record { seq: 1, kind: Kind::PassBegin, a: 1, b: 0 },
        Record { seq: 2, kind: Kind::Fault, a: 42, b: 0xA1 },
        Record { seq: 3, kind: Kind::PassEnd, a: 1, b: 8 },
        // A kind this build does not know: a newer core may write one, and D50's format
        // exists so that data survives rather than being dropped.
        Record { seq: 4, kind: Kind::Unknown(0x7E), a: 9, b: 9 },
    ]
}

#[test]
fn the_own_format_round_trips_exactly() {
    let records = sample();
    let bytes = odiag::write(&records);
    assert_eq!(bytes.len(), odiag::HEADER_LEN + records.len() * odiag::RECORD_LEN);
    assert_eq!(&bytes[..4], &odiag::MAGIC, "magic is ODG1");

    let back = odiag::read(&bytes).expect("reads back");
    assert_eq!(back, records, "the round trip must be exact, including the unknown kind");
}

#[test]
fn an_unknown_kind_survives_writing_and_reading() {
    // This is the property that makes owning a format worthwhile: a newer core's dump is not
    // truncated by an older reader.
    let records = vec![Record { seq: 1, kind: Kind::Unknown(0xC3), a: 7, b: 7 }];
    let back = odiag::read(&odiag::write(&records)).expect("reads");
    assert_eq!(back[0].kind, Kind::Unknown(0xC3));
}

#[test]
fn the_header_guards_fire() {
    let bytes = odiag::write(&sample());

    let e = odiag::read(&bytes[..8]).expect_err("a short file is refused");
    assert!(matches!(e, odiag::DumpError::TooShort { .. }), "{e}");

    let mut bad = bytes.clone();
    bad[0] = b'X';
    let e = odiag::read(&bad).expect_err("bad magic is refused");
    assert!(matches!(e, odiag::DumpError::BadMagic { .. }), "{e}");

    let mut bad = bytes.clone();
    bad[10] = 1;
    let e = odiag::read(&bad).expect_err("a non-zero reserved word is refused");
    assert!(matches!(e, odiag::DumpError::ReservedNonZero { .. }), "{e}");

    // A truncated body: the count no longer matches.
    let cut = &bytes[..bytes.len() - odiag::RECORD_LEN];
    let e = odiag::read(cut).expect_err("a truncated body is refused");
    assert!(matches!(e, odiag::DumpError::CountMismatch { .. }), "{e}");
}

#[test]
fn streaming_yields_the_same_records_without_buffering() {
    let records = sample();
    let bytes = odiag::write(&records);
    let streamed: Vec<Record> = odiag::Records::open(&bytes).expect("opens").collect();
    assert_eq!(streamed, records, "the iterator agrees with the batch read");

    let it = odiag::Records::open(&bytes).expect("opens");
    assert_eq!(it.len(), 4);
    assert_eq!(it.size_hint(), (4, Some(4)));
}

#[test]
fn an_empty_dump_is_valid() {
    // A run that produced no records is a real case (a pass that faulted before writing).
    let bytes = odiag::write(&[]);
    assert_eq!(bytes.len(), odiag::HEADER_LEN);
    assert!(odiag::read(&bytes).expect("reads").is_empty());
    assert!(odiag::Records::open(&bytes).expect("opens").is_empty());
}

#[test]
fn csv_has_a_header_and_round_trips_known_kinds() {
    let records: Vec<Record> = sample()
        .into_iter()
        .filter(|r| !matches!(r.kind, Kind::Unknown(_)))
        .collect();
    let text = csv::write(&records);
    assert!(text.starts_with(csv::HEADER), "the header row is stable: {text:?}");

    let back = csv::read(&text).expect("reads");
    assert_eq!(back.len(), records.len());
    for (got, want) in back.iter().zip(records.iter()) {
        assert_eq!(got.seq, want.seq);
        assert_eq!(got.kind, want.kind);
        assert_eq!(got.a, want.a);
        assert_eq!(got.b, want.b);
    }
}

#[test]
fn csv_refuses_an_unknown_kind_name_because_the_file_carries_no_byte() {
    // The binary form preserves an unknown kind as a byte; the CSV name has no such slot, so
    // writing it and reading it back CANNOT be lossless. Rather than silently mapping it to
    // something wrong, the reader rejects the name. This asymmetry is deliberate and stated.
    let text = format!("{}\n1,unknown,5,6\n", csv::HEADER);
    let e = csv::read(&text).expect_err("an unknown kind name is refused");
    assert!(e.message.contains("unknown kind"), "{e}");
}

#[test]
fn csv_refuses_a_wrong_header_and_a_short_row() {
    let e = csv::read("a,b,c,d\n1,fault,2,3\n").expect_err("header must match");
    assert!(e.message.contains("header"), "{e}");

    let text = format!("{}\n1,fault,2\n", csv::HEADER);
    let e = csv::read(&text).expect_err("a short row is refused");
    assert!(e.message.contains("4 fields"), "{e}");
}

#[test]
fn the_formats_are_not_claimed_to_be_interchangeable() {
    // D50: the own format is the truth, MCAP/CSV are exits. A round trip odiag -> csv ->
    // odiag is NOT asserted to be identity, because CSV carries names rather than bytes.
    // This test states that boundary rather than leaving it to be discovered.
    let records = sample();
    let odiag_bytes = odiag::write(&records);
    let known: Vec<Record> = records
        .iter()
        .filter(|r| !matches!(r.kind, Kind::Unknown(_)))
        .cloned()
        .collect();
    let csv_text = csv::write(&known);
    let from_csv = csv::read(&csv_text).expect("reads");
    let re_odiag = odiag::read(&odiag_bytes).expect("reads");
    assert_eq!(re_odiag.len(), records.len());
    assert_eq!(from_csv.len(), known.len(), "the CSV path drops the unknown kind, as designed");
}
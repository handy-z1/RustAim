use rustaim_gamecodes::{Error, GameCrosshair, Source, decode, detect, parse};

#[test]
fn detects_each_format() {
    assert_eq!(
        detect("CSvbPubOq37zTGqtsPTP5QTrp5CB4xFXiKRLfzJsm49ZRe"),
        Ok(Source::Cs2)
    );
    assert_eq!(
        detect("CSGO-sP6xU-TSyN9-sZcO5-2D48M-UppkP"),
        Ok(Source::Cs2Legacy)
    );
    assert_eq!(
        detect("0;P;c;1;h;0;0l;4;0o;2;0a;1;0f;0;1b;0"),
        Ok(Source::Valorant)
    );
    assert_eq!(
        detect("\t0;s;1;P;o;1;d;1;m;1;0b;0;1b;0\r\n"),
        Ok(Source::Valorant)
    );
}

#[test]
fn rejects_everything_else() {
    assert_eq!(detect(""), Err(Error::Empty));
    assert_eq!(detect("   "), Err(Error::Empty));
    for junk in [
        "hello",
        "https://example.com/crosshair",
        "CS",
        "CSGO",
        "CSGO-sP6xU-TSyN9-sZcO5-2D48M",
        "CSvbPubOq37zTGqtsPTP5QTrp5CB4xFXiKRLfzJsm49ZR",
        "CSvbPubOq37zTGqtsPTP5QTrp5CB4xFXiKRLfzJsm49ZRe0",
        "cl_crosshairsize 2; cl_crosshairgap -1",
        "1;P;c;1",
        // Short text that someone may well paste into a name.
        "P",
        "A",
        "S",
        "0;0",
        "S;hello",
        "P;nothing;here",
    ] {
        assert_eq!(detect(junk), Err(Error::Unrecognized), "{junk:?}");
    }
}

#[test]
fn cs2_code_starting_with_csgo_is_not_legacy() {
    // A `CS` + 44 code may begin with `GO`: it must be read as the cs2 container.
    let code = "CSGO".to_string() + &"A".repeat(42);
    assert_eq!(detect(&code), Ok(Source::Cs2));
}

#[test]
fn parse_dispatches_on_format() {
    assert!(matches!(
        parse("CSGO-sP6xU-TSyN9-sZcO5-2D48M-UppkP"),
        Ok(GameCrosshair::Cs2(_))
    ));
    assert!(matches!(parse("0;P;c;1"), Ok(GameCrosshair::Valorant(_))));
}

#[test]
fn to_code_returns_the_original_code() {
    for code in [
        "CSvbPubOq37zTGqtsPTP5QTrp5CB4xFXiKRLfzJsm49ZRe",
        "CSGO-sP6xU-TSyN9-sZcO5-2D48M-UppkP",
        "0;P;c;5;h;0;0l;4;0o;2;0a;1;1b;0",
    ] {
        assert_eq!(parse(code).unwrap().to_code(), code);
    }
}

#[test]
fn decode_gives_a_spec_for_both_games() {
    let cs = decode("CSGO-sP6xU-TSyN9-sZcO5-2D48M-UppkP").unwrap();
    assert_eq!(cs.color, [255, 0, 0, 255]);
    let val = decode("0;P;c;7;h;0;0l;4;0o;2;0a;1;0f;0;1b;0").unwrap();
    assert_eq!(val.color, [255, 0, 0, 255]);
    assert_eq!((val.thickness, val.length, val.gap), (2.0, 4.0, 2.0));
}

#[test]
fn valorant_default_alone_is_a_code() {
    assert_eq!(detect("0"), Ok(Source::Valorant));
    assert_eq!(detect("P;c;5"), Ok(Source::Valorant));
}

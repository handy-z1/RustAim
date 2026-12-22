//! Writing a game-neutral crosshair as a code of each game, and reading it back.

use rustaim_gamecodes::{
    CrosshairSpec, Dot, Game, Lines, Outline, cs2, decode, encode, renew, valorant,
};

fn spec() -> CrosshairSpec {
    let inner = Lines::fixed(2.0, 6.0, 3.0, 1.0);
    CrosshairSpec {
        color: [0, 255, 128, 255],
        thickness: 2.0,
        length: 6.0,
        gap: 3.0,
        dot: Some(Dot {
            size: 2.0,
            alpha: 1.0,
        }),
        outline: Some(Outline {
            thickness: 1.0,
            color: [0, 0, 0, 255],
        }),
        t_style: false,
        inner: Some(inner),
        outer: None,
        reference_height: Some(1080),
    }
}

#[test]
fn valorant_codes_read_back_the_same() {
    let mut spec = spec();
    spec.outer = Some(Lines::fixed(2.0, 3.0, 12.0, 0.5));
    spec.reference_height = None;
    let code = encode(&spec, Game::Valorant, 1440);
    assert!(code.starts_with("0;P;"), "{code}");
    assert_eq!(decode(&code).unwrap(), spec);
}

#[test]
fn valorant_sizes_are_screen_pixels() {
    let mut spec = spec();
    spec.reference_height = Some(1080);
    let profile = valorant::parse(&encode(&spec, Game::Valorant, 2160)).unwrap();
    assert_eq!(profile.primary.inner.length, 12.0);
    assert_eq!(profile.primary.inner.offset, 6.0);
    assert_eq!(profile.primary.center_dot_thickness, 4.0);
    spec.dot.as_mut().unwrap().size = 0.2;
    let profile = valorant::parse(&encode(&spec, Game::Valorant, 1080)).unwrap();
    // Never below the slider.
    assert_eq!(profile.primary.center_dot_thickness, 1.0);
}

#[test]
fn valorant_clamps_to_its_sliders_and_keeps_vertical_lengths() {
    let mut spec = spec();
    let mut inner = Lines::fixed(30.0, 50.0, 99.0, 1.0);
    inner.vertical_length = 4.0;
    spec.inner = Some(inner);
    spec.color = [10, 20, 30, 128];
    let line = valorant::parse(&encode(&spec, Game::Valorant, 1080))
        .unwrap()
        .primary
        .inner;
    assert_eq!(
        (line.thickness, line.length, line.offset),
        (10.0, 20.0, 40.0)
    );
    assert!(line.separate_vertical_length);
    assert_eq!(line.vertical_length, 4.0);
    assert_eq!(line.opacity, 0.502);
    assert!(!line.firing_error && !line.movement_error);
}

#[test]
fn valorant_without_lines_hides_both_sets() {
    let mut spec = spec();
    spec.inner = None;
    let profile = valorant::parse(&encode(&spec, Game::Valorant, 1080)).unwrap();
    assert!(!profile.primary.inner.shown && !profile.primary.outer.shown);
    assert!(profile.primary.center_dot);
}

#[test]
fn cs2_codes_read_back_the_same() {
    let mut spec = spec();
    spec.t_style = true;
    spec.reference_height = Some(1440);
    let code = encode(&spec, Game::Cs2, 1440);
    assert!(cs2::container(&code) == Some(cs2::Container::Cs2), "{code}");
    assert_eq!(decode(&code).unwrap(), spec);
}

#[test]
fn cs2_sizes_are_for_the_screen() {
    let spec = spec();
    let back = decode(&encode(&spec, Game::Cs2, 2160)).unwrap();
    assert_eq!(back.reference_height, Some(2160));
    assert_eq!((back.length, back.thickness, back.gap), (12.0, 4.0, 6.0));
}

#[test]
fn cs2_dot_alone() {
    let mut spec = spec();
    spec.inner = None;
    spec.dot = Some(Dot {
        size: 4.0,
        alpha: 1.0,
    });
    spec.outline = None;
    let back = decode(&encode(&spec, Game::Cs2, 1080)).unwrap();
    assert_eq!(back.inner, None);
    assert_eq!(back.dot.map(|dot| dot.size), Some(4.0));
    assert_eq!(back.outline, None);
}

fn renewed(code: &str) -> cs2::Cs2V1 {
    let new = renew(code, 1080).unwrap();
    assert_eq!(cs2::container(&new), Some(cs2::Container::Cs2), "{new}");
    match cs2::decode(&new).unwrap() {
        cs2::Cs2Crosshair::V1(c) => c,
        other => panic!("{other:?}"),
    }
}

#[test]
fn old_csgo_codes_keep_their_look() {
    let code = "CSGO-WsnnD-eHaMw-QNDf9-oxuDh-ydOUD";
    let c = renewed(code);
    // Dynamic lines stay dynamic: length 10, thickness 0.6 and gap -2.2 at 1080 lines.
    assert_eq!((c.style, c.follow_recoil), (2, true));
    assert_eq!((c.length, c.thickness, c.gap), (23, 1, 2));
    assert_eq!(c.color, [50, 250, 50, 200]);
    assert_eq!((c.split_distance, c.outer_split_alpha), (3, 1.0));
    let (old, new) = (
        decode(code).unwrap(),
        decode(&renew(code, 1080).unwrap()).unwrap(),
    );
    assert_eq!((old.t_style, old.dot), (new.t_style, new.dot));
}

#[test]
fn codes_of_early_cs2_keep_their_pixels() {
    let c = renewed("CSGO-vcmKL-TWb8f-ddSDD-qM2Xx-T66VH");
    assert_eq!((c.style, c.length, c.thickness, c.gap), (4, 4, 5, 0));
    assert_eq!((c.color, c.screen_height), ([172, 14, 61, 255], 1080));
    assert!(c.follow_recoil && c.center_dot && !c.t_style);
    assert_eq!(c.outline_mode, cs2::OutlineMode::Full);
}

#[test]
fn new_codes_stay_as_they_are() {
    let code = encode(&spec(), Game::Cs2, 1440);
    assert_eq!(renew(&code, 1080).unwrap(), code);
    assert!(renew("0;P;c;5", 1080).is_err() && renew("", 1080).is_err());
}

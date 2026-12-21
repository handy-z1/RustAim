//! Valorant profile code tests with codes published for professional players
//! (prosettings.net "best Valorant crosshair codes", December 2026) and the
//! annotated "Classic Cross" preset of zap-hosting.com's crosshair generator.

use rustaim_gamecodes::valorant::{self, LineSet, PRESET_COLORS, ValorantCrosshair};
use rustaim_gamecodes::{Dot, Error, GameCrosshair, Lines, Outline, Source, detect, parse};

/// Real published codes: (owner, code).
const PUBLISHED: &[(&str, &str)] = &[
    ("TenZ", "0;P;c;5;h;0;0l;4;0o;2;0a;1;1b;0"),
    (
        "ZmjjKK",
        "0;s;1;P;c;7;u;000000FF;h;0;0l;3;0v;3;0g;1;0o;2;0a;1;0f;0;1b;0;S;c;0;s;1.2;o;1",
    ),
    (
        "runi",
        "0;s;1;P;h;0;f;0;0t;1;0l;4;0v;4;0o;0;0a;1;0f;0;1b;0;S;d;0",
    ),
    (
        "Something",
        "0;P;o;0.619;d;1;f;0;s;0;0t;1;0l;0;0o;2;0a;1;0f;0;1b;0",
    ),
    (
        "aspas",
        "0;s;1;P;c;5;o;1;0l;4;0v;3;0g;1;0o;0;0a;1;0f;0;1b;0;S;c;0;s;1.2;o;1",
    ),
    ("nAts", "0;P;c;1;o;1.000;0a;1.000;0l;2;0t;1;0o;2;0f;0;1b;0"),
    ("Leo", "0;P;h;0;0l;3;0o;0;0a;1;0f;0;1b;0"),
    (
        "f0rsakeN",
        "0;s;1;P;c;8;u;000000FF;o;1;b;1;0t;3;0l;1;0v;0;0g;1;0o;0;0a;1;0f;0;1t;1;1l;4;1g;1;1o;0;1a;1;1m;0;1f;0;S;s;0.664;o;1",
    ),
    ("Ethan", "0;P;c;1;o;0.503;f;0;0t;1;0o;2;0a;1;0f;0;1b;0"),
    (
        "Crazyface",
        "0;p;0;s;1;P;c;5;h;0;d;1;z;1;f;0;m;1;0t;1;0l;2;0o;1;0a;1;0e;0.847;1b;0;A;o;1;d;1;z;3;f;0;s;0;0b;0;1b;0;S;c;0;s;0.7;o;0.7",
    ),
    (
        "Shanks",
        "0;p;0;c;1;s;1;P;c;5;u;00DD00FF;h;0;f;0;m;1;0l;4;0v;3;0o;1;0a;0.317;0f;0;1l;3;1o;1;1a;0.616;1m;0;1f;0;A;c;4;o;0.515;m;1;0t;1;0l;3;0v;3;0o;1;0a;1;0f;0;1b;0;S;c;1;o;1",
    ),
    (
        "dgzin",
        "0;s;1;P;u;000000FF;o;0;d;1;z;1;f;0;0t;1;0l;3;0v;2;0g;1;0o;0;0a;1;0f;0;1b;0;S;c;5;t;000000FF;s;2.204;o;1",
    ),
    (
        "Khalil",
        "0;P;h;0;f;0;0l;4;0o;0;0a;1;0f;0;1t;0;1l;0;1o;0;1a;0;1m;0;1f;0",
    ),
    (
        "qck",
        "0;s;1;P;c;8;u;000000FF;h;0;b;1;f;0;0l;3;0o;0;0a;1;0f;0;1b;0;S;s;0",
    ),
    (
        "Derke",
        "0;P;c;8;b;1;t;1;o;1;z;2;a;1;0t;2;0l;6;0v;6;0o;3;0a;0.8;0s;1;0e;1;1t;2;1l;2;1v;2;1o;10;1a;0.35;1s;1;1e;1;u;FFFFFF;d;1;h;1;0g;0;1g;0;0f;0;1f;1;0m;0;1m;1;0b;0;1b;0;m;0",
    ),
    ("Demon1", "0;s;1;P;o;1;d;1;m;1;0b;0;1b;0"),
    (
        "tex",
        "0;s;1;P;h;0;d;1;z;1;m;1;0t;1;0l;3;0v;2;0g;1;0o;2;0a;1;0e;0.319;1t;0;1l;0;1o;0;1a;0;1m;0;1e;3;S;s;0.677;o;1",
    ),
    ("tarik", "0;s;1;P;o;1;d;1;f;0;0b;0;1b;0;S;d;0"),
    (
        "Kyedae",
        "0;s;1;P;c;8;u;FFFFCCFF;h;0;b;1;f;0;0l;4;0o;0;0a;1;0f;0;1b;0",
    ),
    (
        "ScreaM",
        "0;s;1;P;c;5;o;1;d;1;z;3;f;0;0t;6;0l;0;0a;1;0f;0;1b;0;S;c;6;s;0.949;o;1",
    ),
    (
        "Sniper",
        "0;P;c;1;h;0;d;1;z;3;f;0;0t;1;0l;17;0o;1;0a;1;0f;0;1b;0",
    ),
];

fn primary(code: &str) -> ValorantCrosshair {
    valorant::parse(code).expect(code).primary
}

#[test]
fn every_published_code_is_detected_and_parses() {
    for (who, code) in PUBLISHED {
        assert_eq!(detect(code), Ok(Source::Valorant), "{who}");
        assert!(
            matches!(parse(code), Ok(GameCrosshair::Valorant(_))),
            "{who}"
        );
    }
}

#[test]
fn every_published_code_round_trips_through_to_code() {
    for (who, code) in PUBLISHED {
        let profile = valorant::parse(code).unwrap();
        let written = profile.to_code();
        assert_eq!(valorant::parse(&written), Ok(profile), "{who}: {written}");
    }
}

#[test]
fn empty_code_is_all_defaults() {
    let profile = valorant::parse("0").unwrap();
    assert_eq!(profile.primary, ValorantCrosshair::default());
    assert!(profile.general.ads_uses_primary);
    assert_eq!(profile.to_code(), "0");
    let spec = profile.to_spec();
    assert_eq!(spec.color, [255, 255, 255, 255]);
    assert_eq!(
        spec.outline,
        Some(Outline {
            thickness: 1.0,
            color: [0, 0, 0, 128]
        })
    );
    assert_eq!(spec.dot, None);
    assert_eq!(
        spec.inner,
        Some(Lines {
            thickness: 2.0,
            length: 6.0,
            vertical_length: 6.0,
            offset: 3.0,
            alpha: 0.8,
            movement_error: None,
            firing_error: Some(1.0),
        })
    );
    assert_eq!(
        spec.outer,
        Some(Lines {
            thickness: 2.0,
            length: 2.0,
            vertical_length: 2.0,
            offset: 10.0,
            alpha: 0.35,
            movement_error: Some(1.0),
            firing_error: Some(1.0),
        })
    );
}

#[test]
fn zap_hosting_classic_cross_matches_its_description() {
    // Documented as: cyan, outlines on (opacity 0.5, thickness 1), centre dot off,
    // inner lines opacity 1 / length 4 / thickness 2 / offset 2, outer lines off.
    let spec = parse("0;P;c;5;o;0.5;t;1;0t;2;0l;4;0o;2;0a;1;0f;0;1b;0")
        .unwrap()
        .to_spec();
    assert_eq!(spec.color, [0, 255, 255, 255]);
    assert_eq!(
        spec.outline,
        Some(Outline {
            thickness: 1.0,
            color: [0, 0, 0, 128]
        })
    );
    assert_eq!(spec.dot, None);
    assert_eq!(
        spec.inner,
        Some(Lines::fixed(2.0, 4.0, 2.0, 1.0)),
        "inner lines with firing error off and movement error off by default"
    );
    assert_eq!(spec.outer, None);
    assert_eq!((spec.thickness, spec.length, spec.gap), (2.0, 4.0, 2.0));
}

#[test]
fn tenz_cyan_one_four_two_two() {
    let p = primary(PUBLISHED[0].1);
    assert_eq!(p.color(), PRESET_COLORS[5]);
    assert!(!p.outlines);
    assert_eq!(
        (
            p.inner.thickness,
            p.inner.length,
            p.inner.offset,
            p.inner.opacity
        ),
        (2.0, 4.0, 2.0, 1.0)
    );
    // TenZ keeps firing error on the inner lines (no `0f;0`).
    assert!(p.inner.firing_error);
    assert!(!p.outer.shown);
    let spec = p.to_spec();
    assert_eq!(spec.outline, None);
    assert_eq!(spec.outer, None);
    assert_eq!(spec.inner.unwrap().firing_error, Some(1.0));
}

#[test]
fn zmjjkk_red_preset_ignores_stray_hex() {
    // c;7 is red: the `u` value only applies with the custom colour index 8.
    let profile = valorant::parse(PUBLISHED[1].1).unwrap();
    assert_eq!(profile.primary.color(), [255, 0, 0, 255]);
    assert_eq!(profile.primary.custom_color, [0, 0, 0, 255]);
    let inner = profile.primary.inner;
    assert!(inner.separate_vertical_length);
    assert_eq!((inner.length, inner.vertical_length), (3.0, 3.0));
    assert!(profile.general.advanced_options);
    assert_eq!(profile.sniper.color_index, 0);
    assert_eq!(profile.sniper.thickness, 1.2);
    assert_eq!(profile.sniper.opacity, 1.0);
}

#[test]
fn something_square_dot() {
    // Inner length 0, thickness 1 with a centre dot: the "small square dot".
    let p = primary(PUBLISHED[3].1);
    assert!(p.center_dot);
    assert_eq!(p.outline_opacity, 0.619);
    assert!(!p.fade_with_firing_error);
    assert!(!p.show_spectated_crosshair);
    let spec = p.to_spec();
    assert_eq!(
        spec.dot,
        Some(Dot {
            size: 2.0,
            alpha: 1.0
        })
    );
    assert_eq!(spec.inner, None, "zero length lines are not drawn");
    assert_eq!(spec.outline.unwrap().color, [0, 0, 0, 158]);
}

#[test]
fn nats_green_with_full_outlines_and_padded_decimals() {
    let p = primary(PUBLISHED[5].1);
    assert_eq!(p.color(), [0, 255, 0, 255]);
    assert_eq!(p.outline_opacity, 1.0);
    assert_eq!(p.inner.opacity, 1.0);
    assert_eq!((p.inner.thickness, p.inner.length), (1.0, 2.0));
}

#[test]
fn forsaken_black_custom_colour_with_outer_lines() {
    let p = primary(PUBLISHED[7].1);
    assert_eq!(p.color_index, 8);
    assert!(p.use_custom_color);
    assert_eq!(p.color(), [0, 0, 0, 255]);
    let spec = p.to_spec();
    // Inner: thickness 3, length 1, vertical length 0.
    assert_eq!(
        spec.inner,
        Some(Lines {
            thickness: 3.0,
            length: 1.0,
            vertical_length: 0.0,
            offset: 0.0,
            alpha: 1.0,
            movement_error: None,
            firing_error: None,
        })
    );
    // Outer: thickness 1, length 4, separate vertical length using its default 2.
    assert_eq!(
        spec.outer,
        Some(Lines {
            thickness: 1.0,
            length: 4.0,
            vertical_length: 2.0,
            offset: 0.0,
            alpha: 1.0,
            movement_error: None,
            firing_error: None,
        })
    );
}

#[test]
fn ethan_semi_transparent_outlines() {
    let spec = parse(PUBLISHED[8].1).unwrap().to_spec();
    assert_eq!(spec.color, [0, 255, 0, 255]);
    assert_eq!(spec.outline.unwrap().color, [0, 0, 0, 128]);
    // No `0l`: the default inner length 6.
    assert_eq!((spec.thickness, spec.length, spec.gap), (1.0, 6.0, 2.0));
}

#[test]
fn crazyface_separate_ads_crosshair() {
    let profile = valorant::parse(PUBLISHED[9].1).unwrap();
    assert!(!profile.general.ads_uses_primary);
    assert!(profile.primary.override_firing_error_offset);
    assert_eq!(profile.primary.inner.firing_error_multiplier, 0.847);
    assert_eq!(profile.primary.center_dot_thickness, 1.0);
    let ads = profile.effective_ads();
    assert!(std::ptr::eq(ads, &profile.ads));
    assert!(ads.center_dot);
    assert_eq!(ads.center_dot_thickness, 3.0);
    assert_eq!(ads.outline_opacity, 1.0);
    assert!(!ads.inner.shown && !ads.outer.shown);
    // `f` and `s` are primary-only keys and are ignored in the ADS section.
    assert!(ads.fade_with_firing_error);
    assert!(ads.show_spectated_crosshair);
    let ads_spec = ads.to_spec();
    assert_eq!((ads_spec.inner, ads_spec.outer), (None, None));
    assert_eq!(ads_spec.thickness, 0.0);
}

#[test]
fn shanks_general_override_and_ads_colour() {
    let profile = valorant::parse(PUBLISHED[10].1).unwrap();
    assert!(profile.general.override_all_primary);
    // c;5 with a stray u: cyan, not the hex.
    assert_eq!(profile.primary.color(), [0, 255, 255, 255]);
    assert_eq!(profile.primary.custom_color, [0, 0xDD, 0, 255]);
    assert_eq!(profile.ads.color(), [255, 255, 0, 255]);
    assert_eq!(profile.primary.outer.opacity, 0.616);
    assert!(!profile.primary.outer.movement_error);
    assert_eq!(profile.sniper.color(), [0, 255, 0, 255]);
}

#[test]
fn khalil_outer_lines_zeroed_instead_of_hidden() {
    let p = primary(PUBLISHED[12].1);
    assert!(p.outer.shown);
    assert_eq!(p.to_spec().outer, None);
}

#[test]
fn derke_verbose_code_with_six_digit_hex() {
    let p = primary(PUBLISHED[14].1);
    assert_eq!(p.color_index, 8);
    assert_eq!(p.custom_color, [255, 255, 255, 255]);
    assert!(p.center_dot);
    assert!(!p.inner.shown && !p.outer.shown);
    let spec = p.to_spec();
    assert_eq!(
        spec.dot,
        Some(Dot {
            size: 2.0,
            alpha: 1.0
        })
    );
    assert_eq!(spec.inner, None);
}

#[test]
fn tex_separate_movement_error_multipliers() {
    let p = primary(PUBLISHED[16].1);
    assert_eq!(p.inner.firing_error_multiplier, 0.319);
    assert_eq!(p.outer.firing_error_multiplier, 3.0);
    assert_eq!(p.inner.effective_vertical_length(), 2.0);
}

#[test]
fn kyedae_custom_pale_yellow() {
    assert_eq!(primary(PUBLISHED[18].1).color(), [0xFF, 0xFF, 0xCC, 0xFF]);
}

#[test]
fn screamm_thick_dot() {
    let spec = parse(PUBLISHED[19].1).unwrap().to_spec();
    assert_eq!(
        spec.dot,
        Some(Dot {
            size: 3.0,
            alpha: 1.0
        })
    );
    // Thickness 6, length 0: the inner "lines" are invisible.
    assert_eq!(spec.inner, None);
}

#[test]
fn sniper_style_long_lines() {
    let p = primary(PUBLISHED[20].1);
    assert_eq!(p.inner.length, 17.0);
}

#[test]
fn custom_alpha_reaches_the_spec() {
    let spec = parse("0;P;c;8;u;FF000080;b;1").unwrap().to_spec();
    assert_eq!(spec.color, [255, 0, 0, 0x80]);
}

#[test]
fn tolerates_messy_input() {
    let clean = valorant::parse("0;P;c;1;h;0;0l;4").unwrap();
    for messy in [
        "  0;P;c;1;h;0;0l;4  ",
        "0;P;c;1;h;0;0l;4;",
        "\"0;P;c;1;h;0;0l;4\"",
        "0; P; c; 1; h; 0; 0l; 4",
        // Unknown keys are skipped.
        "0;P;c;1;zz;9;h;0;0l;4;9x;1",
        // Unparsable value keeps the default.
        "0;P;c;1;h;0;0l;4;0t;abc",
        // Dangling key at the end.
        "0;P;c;1;h;0;0l;4;0o",
    ] {
        assert_eq!(valorant::parse(messy).as_ref(), Ok(&clean), "{messy:?}");
    }
    // A section starting the code without the leading 0.
    assert_eq!(valorant::parse("P;c;1;h;0;0l;4"), Ok(clean));
}

#[test]
fn dangling_key_before_section_does_not_eat_the_marker() {
    let profile = valorant::parse("0;P;c;A;d;1").unwrap();
    assert_eq!(profile.primary.color_index, 0);
    assert!(profile.ads.center_dot);
}

#[test]
fn clamps_out_of_range_values() {
    let p = primary("0;P;c;42;t;99;o;-1;0t;50;0l;100;0o;999;0a;2;0e;10");
    assert_eq!(p.color_index, 8);
    assert_eq!(p.outline_thickness, 6.0);
    assert_eq!(p.outline_opacity, 0.0);
    assert_eq!(
        (
            p.inner.thickness,
            p.inner.length,
            p.inner.offset,
            p.inner.opacity
        ),
        (10.0, 20.0, 40.0, 1.0)
    );
    assert_eq!(p.inner.firing_error_multiplier, 3.0);
}

#[test]
fn rejects_non_codes() {
    assert_eq!(valorant::parse(""), Err(Error::Empty));
    assert_eq!(valorant::parse("hello;world"), Err(Error::Unrecognized));
    assert_eq!(valorant::parse("1;P;c;1"), Err(Error::Unrecognized));
    assert_eq!(
        valorant::parse("0;P;this has spaces;1"),
        Err(Error::Unrecognized)
    );
}

#[test]
fn to_code_writes_only_changes() {
    let mut profile = valorant::parse("0").unwrap();
    profile.primary.color_index = 5;
    profile.primary.outlines = false;
    profile.primary.inner = LineSet {
        length: 4.0,
        offset: 2.0,
        opacity: 1.0,
        ..LineSet::INNER
    };
    profile.primary.outer.shown = false;
    assert_eq!(profile.to_code(), "0;P;c;5;h;0;0l;4;0o;2;0a;1;1b;0");
    assert_eq!(profile, valorant::parse(PUBLISHED[0].1).unwrap());
}

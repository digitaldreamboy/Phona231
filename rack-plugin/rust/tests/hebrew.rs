//! Phona231: the 22 Hebrew letter tokens × 5 vowels plan as 110 single syllables, and each
//! letter on [a] sounds (finite, not silent) in a short render.
use chimera_rack::*;
use std::ffi::CString;

fn token(letter: usize, vowel: usize) -> String {
    format!("heb{}{}", (b'a' + letter as u8) as char, ['i', 'e', 'a', 'o', 'u'][vowel])
}

#[test]
fn hebrew_letters_plan_and_sound() {
    assert_eq!(HEBREW_CONSONANTS.len(), 22);
    let mut text = String::new();
    for letter in 0..22 {
        for vowel in 0..5 {
            text += &token(letter, vowel);
            text.push(' ');
        }
    }
    let c = CString::new(text).unwrap();
    let l = chim_lyrics_new(c.as_ptr(), 0.0, std::ptr::null());
    assert!(!l.is_null());
    assert_eq!(chim_lyrics_len(l), 110);

    let fs = 48000.0;
    for letter in 0..22 {
        let v = chim_new(fs, 0.0, 0.0);
        chim_set_lyrics(v, 1);
        chim_note_on(v, l, letter * 5 + 2);
        let mut out = vec![0f32; 16];
        let mut energy = 0.0f64;
        for _ in 0..(0.35 * fs) as usize / 16 {
            let p = ChimParams { f0: 130.8, pressure: 8.0, breathiness: 0.15, tension: 0.5, brightness: 0.25, roughness: 0.1, vib_depth: 0.0, vib_rate: 5.5, vowel: 2.0, gate: 1.0, glide: 0.03, fry: 0.0, velum: -0.25 + 1.65 * 0.06, larynx: 0.0, ventricular: 0.0 };
            chim_set(v, &p);
            chim_render(v, out.as_mut_ptr(), 16);
            for s in &out {
                assert!(s.is_finite(), "letter {letter}: non-finite sample");
                energy += (*s as f64) * (*s as f64);
            }
        }
        assert_eq!(chim_is_dead(v), 0, "letter {letter}: voice died");
        assert!(energy > 1.0, "letter {letter}: silent ({energy})");
        chim_set_lyrics(v, 0);
        chim_free(v);
    }
    chim_lyrics_free(l);
}

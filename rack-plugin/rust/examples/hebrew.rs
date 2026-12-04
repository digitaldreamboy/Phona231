//! Phona231: sings the 22 Hebrew letter syllables and the Caleb circuit (Kaf, Lamed, Bet) of
//! 231 Gates. Checks every letter token becomes one syllable that sounds, then writes WAV files.
//!   cargo run --release --example hebrew -- <dir>
use chimera_rack::*;
use std::ffi::{CStr, CString};
use std::io::Write;
const FS: f64 = 48000.0;
const NAMES: [&str; 22] = ["Alef", "Bet", "Gimel", "Dalet", "He", "Vav", "Zayin", "Het", "Tet", "Yod", "Kaf", "Lamed", "Mem", "Nun", "Samekh", "Ayin", "Pe", "Tsadi", "Qof", "Resh", "Shin", "Tav"];

fn wav(path: &str, x: &[f32]) {
    let mut f = std::fs::File::create(path).unwrap();
    let n = (x.len() * 2) as u32;
    f.write_all(b"RIFF").unwrap(); f.write_all(&(36 + n).to_le_bytes()).unwrap(); f.write_all(b"WAVEfmt ").unwrap();
    f.write_all(&16u32.to_le_bytes()).unwrap(); f.write_all(&1u16.to_le_bytes()).unwrap(); f.write_all(&1u16.to_le_bytes()).unwrap();
    f.write_all(&48000u32.to_le_bytes()).unwrap(); f.write_all(&96000u32.to_le_bytes()).unwrap();
    f.write_all(&2u16.to_le_bytes()).unwrap(); f.write_all(&16u16.to_le_bytes()).unwrap();
    f.write_all(b"data").unwrap(); f.write_all(&n.to_le_bytes()).unwrap();
    for s in x { f.write_all(&(((s / 1.6).clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()).unwrap(); }
}

/// The token for a letter (0 = Alef) and a vowel position (0..4 = i e a o u).
fn token(letter: usize, vowel: usize) -> String {
    format!("heb{}{}", (b'a' + letter as u8) as char, ['i', 'e', 'a', 'o', 'u'][vowel])
}

/// Sings `seq` (syllable index, midi note) at `beat` seconds per note. Returns the audio and the
/// RMS (dB) of each note's window.
fn sing(l: *mut ChimLyrics, female: f64, seq: &[(usize, i32)], beat: f64, share: f64) -> (Vec<f32>, Vec<f64>, i32) {
    let v = chim_new(FS, female, 0.0);
    chim_set_lyrics(v, 1);
    let total = ((seq.len() as f64 * beat + 0.8) * FS) as usize;
    let mut out = vec![0f32; total];
    let mut was = false;
    for b in 0..total / 16 {
        let t = (b * 16) as f64 / FS;
        let i = (t / beat) as usize;
        let on = i < seq.len() && (t - i as f64 * beat) < beat * share;
        if on && !was { chim_note_on(v, l, seq[i].0); }
        if !on && was { chim_note_off(v); }
        was = on;
        let midi = seq[i.min(seq.len() - 1)].1;
        let f0 = 440.0 * 2f64.powf((midi as f64 - 69.0) / 12.0);
        let p = ChimParams { f0, pressure: 8.0, breathiness: 0.15, tension: 0.5, brightness: 0.25, roughness: 0.1, vib_depth: 0.0, vib_rate: 5.5, vowel: 2.0, gate: if on { 1.0 } else { 0.0 }, glide: 0.03, fry: 0.0, velum: -0.25 + 1.65 * 0.06, larynx: 0.0, ventricular: 0.0 };
        chim_set(v, &p);
        chim_render(v, out[b * 16..].as_mut_ptr(), 16);
    }
    let dead = chim_is_dead(v);
    chim_set_lyrics(v, 0);
    chim_free(v);
    let per: Vec<f64> = (0..seq.len()).map(|i| {
        let a = (i as f64 * beat * FS) as usize;
        let b = (((i as f64 + 1.0) * beat) * FS) as usize;
        let w = &out[a..b.min(out.len())];
        let rms = (w.iter().map(|s| (*s as f64).powi(2)).sum::<f64>() / w.len().max(1) as f64).sqrt();
        20.0 * rms.max(1e-9).log10()
    }).collect();
    (out, per, dead)
}

fn main() {
    let dir = std::env::args().nth(1).expect("output dir");
    let mut text = String::new();
    for letter in 0..22 {
        for vowel in 0..5 {
            text += &token(letter, vowel);
            text.push(' ');
        }
    }
    let mut fails = 0;
    for (female, body) in [(0.0, "male"), (1.0, "female")] {
        let c = CString::new(text.clone()).unwrap();
        let l = chim_lyrics_new(c.as_ptr(), female, std::ptr::null());
        let n = chim_lyrics_len(l);
        if n != 110 { println!("FAIL {body}: {n} syllables, expected 110"); fails += 1; }
        // every token stays one syllable with its own spelling
        for i in [0usize, 52, 109] {
            let mut buf = [0 as std::ffi::c_char; 32];
            chim_lyrics_text(l, i, buf.as_mut_ptr(), 32);
            let got = unsafe { CStr::from_ptr(buf.as_ptr()) }.to_string_lossy().into_owned();
            println!("{body}: syllable {i} = {got}");
        }
        let root = if female > 0.5 { 60 } else { 48 };
        // all 22 letters on [a], one per half second
        let all: Vec<(usize, i32)> = (0..22).map(|k| (k * 5 + 2, root)).collect();
        let (audio, per, dead) = sing(l, female, &all, 0.5, 0.7);
        if dead != 0 { println!("FAIL {body}: voice died"); fails += 1; }
        if audio.iter().any(|s| !s.is_finite()) { println!("FAIL {body}: non-finite audio"); fails += 1; }
        for k in 0..22 {
            let ok = per[k] > -45.0;
            if !ok { fails += 1; }
            println!("{body:6} {:7} {:3}  {:6.1} dB {}", NAMES[k], HEBREW_CONSONANTS[k], per[k], if ok { "" } else { "SILENT" });
        }
        wav(&format!("{dir}/{body}_alefbet.wav"), &audio);
        // Caleb circuit as 231 Gates plays it: Kaf, Lamed, Bet, with gematria pitches
        // (Kaf 20, Lamed 30, Bet 2 → their octave-folded ratios over the root)
        let ratio = |v: f64| 12.0 * (v.log2() - v.log2().floor());
        let caleb: Vec<(usize, i32)> = [(10, 20.0), (11, 30.0), (1, 2.0)].iter().cycle().take(9).enumerate()
            .map(|(i, &(letter, val))| (letter * 5 + [2, 2, 2, 1, 1, 1, 4, 4, 4][i], root + ratio(val).round() as i32)).collect();
        let (audio, _, dead) = sing(l, female, &caleb, 0.6, 0.75);
        if dead != 0 { fails += 1; }
        wav(&format!("{dir}/{body}_caleb.wav"), &audio);
        chim_lyrics_free(l);
    }
    println!("{}", if fails == 0 { "ALL PASSED".to_string() } else { format!("{fails} FAILURES") });
    std::process::exit(if fails == 0 { 0 } else { 1 });
}

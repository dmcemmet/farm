//! usage: listen out.wav seconds track..   play the score to a file
use game::audio::Mixer;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut m = Mixer::new(44100);
    m.music = 0.8;
    let secs: usize = a[1].parse().unwrap();
    let mut all = vec![];
    for t in &a[2..] {
        m.track(t);
        let mut b = vec![0.0; 44100 * 2 * secs];
        m.fill(&mut b, 2);
        all.extend(b)
    }
    let mut w = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x02\0".to_vec();
    w.extend(44100u32.to_le_bytes());
    w.extend((44100u32 * 4).to_le_bytes());
    w.extend(b"\x04\0\x10\0data");
    w.extend((all.len() as u32 * 2).to_le_bytes());
    for s in all {
        w.extend(((s * 32000.0) as i16).to_le_bytes())
    }
    let n = (w.len() as u32 - 8).to_le_bytes();
    w[4..8].copy_from_slice(&n);
    std::fs::write(&a[0], w).unwrap();
}

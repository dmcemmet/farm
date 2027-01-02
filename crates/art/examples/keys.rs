//! Every button picture, large: cargo run --release -p art --example keys OUT.png
use art::canvas::*;
fn main() {
    let v = [
        "lmb",
        "rmb",
        "wheel",
        "tap",
        "tap2",
        "slide",
        "pinch",
        "tap22",
        "E",
        "Esc",
        "Space",
        "Shift",
        "xa",
        "xb",
        "xx",
        "xy",
        "da",
        "cross",
        "circle",
        "square",
        "triangle",
        "LB",
        "RT",
        "L1",
        "R2",
        "ls",
        "l3",
        "r3",
        "dpad",
        "menu",
        "view",
        "share",
        "plus",
        "minus",
        "nl",
        "nr",
        "ZL",
        "ZR",
        "dpad_up",
        "dpad_down",
        "dpad_left",
        "dpad_right",
    ];
    let mut im = Img::new(260, 90);
    im.px.fill(rgb(0x352f2b));
    let (mut x, mut y) = (6, 6);
    for k in v {
        let s = art::keys::icon(k);
        if x + s.w > 254 {
            x = 6;
            y += 20
        }
        im.blit(&s, x, y);
        x += s.w + 6
    }
    im.save_png(std::env::args().nth(1).unwrap().as_ref(), 6).unwrap();
}

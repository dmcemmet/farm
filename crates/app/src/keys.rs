//! Which key means what. Physical positions, so WASD stays a cross on every layout.
use game::input::Act::{self, *};
use winit::keyboard::KeyCode::{self, *};

/// `typing`: letters and digits belong to a text box.
pub fn acts(k: KeyCode, typing: bool) -> &'static [Act] {
    match k {
        ArrowUp => &[Up],
        ArrowDown => &[Down],
        ArrowLeft => &[Left],
        ArrowRight => &[Right],
        Enter | NumpadEnter => &[Interact],
        Escape => &[Back],
        Tab => &[Menu],
        F1 => &[Journal],
        _ if typing => &[],
        KeyW => &[Up],
        KeyS => &[Down],
        KeyA => &[Left],
        KeyD => &[Right],
        KeyE | KeyF => &[Interact],
        KeyC => &[Use],
        Space => &[Jump],
        KeyI => &[Menu],
        KeyM => &[Map],
        KeyJ => &[Journal],
        KeyQ => &[TabPrev],
        KeyR => &[Spell, TabNext],
        KeyZ => &[Sort],
        KeyX => &[Alt],
        ShiftLeft | ShiftRight => &[Walk],
        Equal | NumpadAdd => &[ZoomIn],
        Minus | NumpadSubtract => &[ZoomOut],
        BracketLeft => &[HotPrev],
        BracketRight => &[HotNext],
        Digit1 => &[Slot0],
        Digit2 => &[Slot1],
        Digit3 => &[Slot2],
        Digit4 => &[Slot3],
        Digit5 => &[Slot4],
        Digit6 => &[Slot5],
        Digit7 => &[Slot6],
        Digit8 => &[Slot7],
        Digit9 => &[Slot8],
        Digit0 => &[Slot9],
        _ => &[],
    }
}

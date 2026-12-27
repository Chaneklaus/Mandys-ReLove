//! The line across the hips (issue #17). Two of the skin layers of Lucia's outfits are painted in parts, one each for the
//! head, the torso with the arms and the legs, and the torso's part does not go with the others:
//! - The red of her sunburn. A layer is painted through the mask of its kind; the torso's names one of its own instead,
//!   the same picture but for its last strip, which is blank: the red ends where the torso does and goes on in the legs.
//!   The game has the same piece without a mask of its own, for the same place and as strong: that one is worn
//!   (`uncut`). Not done by taking the mask off the layer: a mask is only found among the textures loaded for the pieces
//!   worn, and in place of one that is not there the game paints through a white one, the whole torso red (2026-12-25).
//! - The colour that goes with it. The torso's is of a material as the others' but for its saturation, 1 and not 0.5, so
//!   the torso and the arms have another colour than the face and the legs. The game has the same layer in the others'
//!   material too, and wears that one with them in 193 outfits (this one in 22): it is handed on in its place.
//!   Its mask is the legs' all along the hips, and is loaded: both layers have the same.
//! With clothes on neither shows, and on a fair skin they do more.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

use crate::hook::{self, Regs};
use crate::{log, mem, settings};

/// Where the layers a person has on are looked up by name, to be painted.
const SITE: usize = 0x10d_53d7;
const LAYER_OF: usize = 0x279_fc40;
/// The record of all layers, by name.
const FOUND_BY: usize = 0xec_a500;

/// The torso's sunburn at strength 40, cut at the hips (all of 8f7da6cd), and the same not cut (of b3a5d3c0). The game
/// has no such one for the strengths 20, 30 and 70: those stay as they are.
const CUT: [u32; 5] = [0x675c_5144, 0xc762_8683, 0x12ae_1d19, 0x8b38_9e51, 0xf98a_faf4];
const UNCUT: u32 = 0xd35e_fd97;

/// What is put on Mandy, with the torso's sunburn down to the hips.
pub fn uncut(mut pieces: Vec<(u32, u32)>) -> Vec<(u32, u32)> {
    pieces.iter_mut().filter(|p| CUT.contains(&p.0)).for_each(|p| p.0 = UNCUT);
    pieces
}

/// The torso's colour that goes with it, and the same in the material of the head's and the legs'.
const COLOUR: u32 = 0x4dc3_2db8;
const TWIN: u32 = 0x3f4a_10c6;

/// A layer: which paint each of 29 places has (-1: none), the paints, its name.
const LAYER: usize = 0x58;
const PLACES: usize = 0x18;
const HOW_MANY: usize = 29;
const PAINTS: usize = 0x40;
const NAME: usize = 0x48;
const REGION: usize = 0x50;
/// A paint of it: a mask of its own and whether it has one, the kind (whose first word is that kind's mask) and its
/// name, whether it is in use.
const ONE: usize = 0x80;
const HAS_MASK: usize = 0x20;
const KIND: usize = 0x60;
const OPACITY: usize = 0x6c;
const IN_USE: usize = 0x75;

/// A layer with its first paint.
struct Whole {
    paint: [u8; ONE],
    layer: [u8; LAYER],
}

static BASE: AtomicUsize = AtomicUsize::new(0);
static SAID: AtomicBool = AtomicBool::new(false);

fn word(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap_or_default())
}

fn half(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap_or_default())
}

/// The layer at `layer` with its first paint, when it is the one called `name`, and the mask it is painted through.
fn painted(layer: usize, name: u32) -> Option<(Whole, u64)> {
    let mut w = Whole { paint: [0; ONE], layer: [0; LAYER] };
    let there = layer != 0 && mem::bytes(layer, &mut w.layer) && half(&w.layer, NAME) == name;
    let paint = word(&w.layer, PAINTS) as usize;
    if !there || paint == 0 || !mem::bytes(paint, &mut w.paint) || w.paint[IN_USE] != 1 || w.paint[HAS_MASK] != 0 {
        return None;
    }
    let mask = mem::u64(Some(word(&w.paint, KIND) as usize).filter(|k| *k != 0)?).filter(|m| *m != 0)?;
    Some((w, mask))
}

/// The twin at `twin` for the torso's colour at `layer`: the same picture, on the same part, as strong.
fn twin_of(layer: usize, twin: usize) -> Option<usize> {
    let ((a, mask), (b, other)) = (painted(layer, COLOUR)?, painted(twin, TWIN)?);
    let places = PLACES..PLACES + HOW_MANY;
    let same = mask == other && a.layer[places.clone()] == b.layer[places] && a.layer[REGION] == b.layer[REGION] && half(&a.paint, OPACITY) == half(&b.paint, OPACITY);
    same.then_some(twin)
}

unsafe extern "win64" fn layer_asked(regs: *mut Regs) {
    // SAFETY: the thunk hands the saved registers.
    let r = unsafe { &mut *regs };
    r.rax = 0;
    if r.rcx as u32 != COLOUR || settings::restore() || settings::character(0).key != crate::roster::MANDY {
        return;
    }
    // SAFETY: the game's own lookup, checked at the install; it only reads.
    let found: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(BASE.load(Relaxed) + FOUND_BY) };
    let Some(twin) = (unsafe { twin_of(found(COLOUR), found(TWIN)) }) else { return };
    r.rax = twin as u64;
    if !SAID.swap(true, Relaxed) {
        log("sunburn: the torso and the arms have the colour of the head and the legs");
    }
}

pub fn install(base: usize) {
    BASE.store(base, Relaxed);
    let mut jump = [0u8; 5];
    let own = mem::bytes(base + LAYER_OF, &mut jump) && jump == jump_to_found();
    let placed = if own { hook::redirect_call(base + SITE, base + LAYER_OF, layer_asked, true, "sunburn: a layer looked up").and_then(|p| hook::write_live(&[p])) } else { Err("the lookup is not as expected".into()) };
    match placed {
        Ok(()) => log("sunburn: hook placed"),
        Err(e) => log(&format!("sunburn: NOT placed: {e}")),
    }
}

/// The routine called is a jump to the lookup.
fn jump_to_found() -> [u8; 5] {
    let to = (FOUND_BY as i64 - (LAYER_OF + 5) as i64) as i32;
    let mut b = [0xE9; 5];
    b[1..].copy_from_slice(&to.to_le_bytes());
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A layer as the game has it, `kinds` the mask of its paint's kind.
    fn torso(name: u32, kinds: &[u64; 1]) -> Box<Whole> {
        let mut w = Box::new(Whole { paint: [0; ONE], layer: [0xff; LAYER] });
        w.paint[KIND..KIND + 8].copy_from_slice(&(kinds.as_ptr() as u64).to_le_bytes());
        w.paint[OPACITY..OPACITY + 4].copy_from_slice(&1f32.to_le_bytes());
        w.paint[IN_USE] = 1;
        let paint = w.paint.as_ptr() as u64;
        w.layer[PAINTS..PAINTS + 8].copy_from_slice(&paint.to_le_bytes());
        w.layer[NAME..NAME + 4].copy_from_slice(&name.to_le_bytes());
        w
    }

    #[test]
    fn the_torso_goes_on_to_the_hips() {
        let word = 0x44e2_1c90;
        let worn = vec![(0x6894_c0ce, word), (0xf98a_faf4, word), (0xc973_eb3b, word)];
        assert_eq!(uncut(worn), [(0x6894_c0ce, word), (0xd35e_fd97, word), (0xc973_eb3b, word)]);
        // Of another strength there is none.
        let other = vec![(0x999b_35c1, word), (0x03f5_8f21, word)];
        assert_eq!(uncut(other.clone()), other);
    }

    #[test]
    fn the_torso_has_the_colour_of_the_legs() {
        let kinds = [0x1234u64];
        let of = torso;
        let at = |w: &Whole| std::hint::black_box(w).layer.as_ptr() as usize;
        let (game, twin) = (of(COLOUR, &kinds), of(TWIN, &kinds));
        assert_eq!(twin_of(at(&game), at(&twin)), Some(at(&twin)));
        // Not another layer, picture, part or strength, nor one that is not there.
        let other = [0x9999u64];
        let (mut part, mut strength) = (of(TWIN, &kinds), of(TWIN, &kinds));
        part.layer[REGION] ^= 1;
        strength.paint[OPACITY..OPACITY + 4].copy_from_slice(&0.5f32.to_le_bytes());
        for wrong in [of(COLOUR, &kinds), of(TWIN, &other), part, strength] {
            assert_eq!(twin_of(at(&game), at(&wrong)), None);
        }
        assert_eq!((twin_of(at(&game), 0), twin_of(0, at(&twin))), (None, None));
    }

    /// The lookup, its call and the choice of the mask in the game's file: `GAME_EXE=... cargo test`.
    #[test]
    fn the_game_is_as_read() {
        let Ok(path) = std::env::var("GAME_EXE") else { return };
        let exe = std::fs::read(path).unwrap();
        let code = |at: usize, n: usize| &exe[at - 0x1000 + 0x400..][..n];
        assert!(hook::is_call_to(code(SITE, 5), SITE, LAYER_OF));
        assert_eq!(code(LAYER_OF, 5), jump_to_found());
        // imul rax, rax, 0x58: the size of a layer.
        assert_eq!(code(0xec_a53b, 4), [0x48, 0x6b, 0xc0, LAYER as u8]);
        // The place's paint: movsx r8, byte [rdx + r9 + 0x18]; mov rax, [rdx + 0x40]; shl r8, 7; cmp byte [rax + r8 + 0x75], 1.
        assert_eq!(code(0x51e_e7b4, 6), [0x4e, 0x0f, 0xbe, 0x44, 0x0a, PLACES as u8]);
        assert_eq!(code(0x51e_e7c3, 4), [0x48, 0x8b, 0x42, PAINTS as u8]);
        assert_eq!(code(0x51e_e7cb, 6), [0x42, 0x80, 0x7c, 0x00, IN_USE as u8, 1]);
        // Its strength: vmulss xmm0, xmm3, [rax + rdx + 0x6c]. The part is told by: mov cl, byte [rax + 0x50].
        assert_eq!(code(0x51e_e822, 6), [0xc5, 0xe2, 0x59, 0x44, 0x10, OPACITY as u8]);
        assert_eq!(code(0x10d_53e7, 3), [0x8a, 0x48, REGION as u8]);
    }
}

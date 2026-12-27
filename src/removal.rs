//! 1.5.0: "Uninstall: Give Lucia Back" and "Turn the Mod On Again", on the mod's page (GitHub issue #18).
//! Lucia's save has Mandy's body in it, and the mod deleted without the way back leaves Lucia invisible.
//! The first button turns the mod off from the next load on: Lucia's ped is built of Mandy's own model
//! until then, so nothing is changed in the middle of a game. After the load the player is told whether a
//! save made now is clean, by what the game has on record (`wears::tell_person`), never by a guess.
//! The first test of it (2026-12-26) ended without a save after she was back, and Lucia was invisible once the
//! mod was gone: so the game is asked for an autosave then, and "you can delete the mod" is only told once a
//! save made after it has been seen to end.
//! What is told is shown by `menu/mandys-relove-reset.luau` in the game's own hint box, or by PengVIn.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::mem;

/// What is told, by its number from 1.
#[cfg(any(not(windows), test))]
pub const NOTICES: [&str; 7] = [
    "Save your game, then load that save.",
    "Lucia is coming back. Please wait...",
    "Lucia is back. Save your game now.",
    "The mod is on again. Load your save.",
    "Could not write protagonist-swap.ini.",
    "Saved. You can delete the mod now.",
    "Lucia is back. Save, then delete the mod.",
];
pub const LOAD: u32 = 1;
pub const NOT_YET: u32 = 2;
pub const BY_HAND: u32 = 3;
pub const ON_AGAIN: u32 = 4;
pub const NOT_WRITTEN: u32 = 5;
pub const SAVED: u32 = 6;
pub const ALREADY: u32 = 7;

/// The number of the last one, and over it how many were told: the same one again is told again.
static NOW: AtomicU32 = AtomicU32::new(0);

pub fn tell(notice: u32) {
    let _ = NOW.fetch_update(Relaxed, Relaxed, |n| Some(next(n, notice)));
}

fn next(now: u32, notice: u32) -> u32 {
    (now >> 8).wrapping_add(1) << 8 | notice
}

pub fn now() -> u32 {
    NOW.load(Relaxed)
}

/// How long it is shown: the first two only say what comes next.
#[cfg(any(not(windows), test))]
pub fn seconds(now: u32) -> u32 {
    if matches!(now & 0xff, LOAD | NOT_YET) { 5 } else { 15 }
}

/// The words of what `now` gave.
#[cfg(any(not(windows), test))]
pub fn words(now: u32) -> Option<&'static str> {
    NOTICES.get(((now & 0xff) as usize).checked_sub(1)?).copied()
}

/// The game's own request of an autosave (`_REQUEST_SCRIPT_SAVE`): no arguments, answers whether it took it. And
/// what it calls. Not the one VISE names `_REQUEST_AUTO_SAVE` (0x4460fb0): that one saves `PlayerCrossSlot`, a
/// file of the profile, as seen in the game on 2026-12-26.
const AUTOSAVE: usize = 0x446_1180;
#[rustfmt::skip]
const AUTOSAVE_CODE: [(usize, &[u8]); 5] = [
    (AUTOSAVE, &[0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xce, 0x78, 0x2c, 0x48, 0x8d, 0x3d, 0x4a, 0x33, 0x67, 0x06, 0x48, 0x89, 0xf9, 0xe8, 0xa2, 0x39, 0xba, 0xfb, 0xe8, 0x4d, 0x06, 0x02, 0x00, 0x48, 0x8b, 0x4e, 0x08, 0x0f, 0xb6, 0xc0, 0x48, 0x89, 0x01, 0x48, 0x89, 0xf9, 0x48, 0x83, 0xc4, 0x28, 0x5f, 0x5e, 0xe9, 0xf5, 0xc8, 0x93, 0x00, 0x48, 0x8b, 0x06, 0x48, 0xb9, 0x64, 0xf7, 0x45, 0x28, 0x94, 0xfb, 0x58, 0xc5, 0x48, 0x89, 0x08, 0xeb, 0xc2]),
    (0x448_17f0, &[0x48, 0x83, 0xec, 0x28, 0xe8, 0x37, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x23, 0x48, 0x8b, 0x05, 0xdc, 0x24, 0x65, 0x06, 0x48, 0x8b, 0x48, 0x08, 0x48, 0x8b, 0x01, 0xff, 0x50, 0x48, 0x80, 0xb8, 0x10, 0x04, 0x00, 0x00, 0x01, 0x75, 0x09, 0x80, 0x3d, 0xa2, 0x5f, 0x97, 0x05, 0x00, 0x74, 0x07, 0x31, 0xc0, 0x48, 0x83, 0xc4, 0x28, 0xc3, 0x48, 0x83, 0xc4, 0x28, 0xe9, 0xd0, 0x9c, 0x43, 0xfe, 0xe9, 0x4b, 0xa3, 0x43, 0xfe]),
    (0x28b_bb80, &[0x8a, 0x05, 0x6b, 0x6c, 0xff, 0x04, 0xc3]),
    (0x28b_b4e0, &[0x80, 0x3d, 0x91, 0x72, 0xff, 0x04, 0x00, 0x74, 0x03, 0x31, 0xc0, 0xc3, 0x48, 0x8b, 0x0d, 0x8d, 0x71, 0xff, 0x04, 0xb0, 0x01, 0x83, 0x79, 0x08, 0x01, 0x74, 0xee, 0xc3, 0xcc, 0xcc, 0xcc, 0xcc, 0x48, 0x83, 0xec, 0x28, 0xe8, 0xd7, 0xff, 0xff, 0xff, 0x84, 0xc0, 0x75, 0x07, 0x31, 0xc0, 0x48, 0x83, 0xc4, 0x28, 0xc3, 0x48, 0x8b, 0x0d, 0x65, 0x71, 0xff, 0x04, 0xe8, 0x20, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x0d, 0x59, 0x71, 0xff, 0x04, 0xe8, 0xc4, 0x6b, 0x02, 0x03, 0x89, 0xc1, 0xb0, 0x01, 0x84, 0xc9, 0x75, 0xdb, 0xeb, 0xd7]),
    (0x28b_80b0, &[0x56, 0x48, 0x83, 0xec, 0x20, 0x8b, 0x41, 0x10, 0x48, 0x89, 0xce, 0x48, 0x83, 0xf8, 0x0c, 0x0f, 0x87, 0xbd, 0x01, 0x00, 0x00, 0x48, 0x8d, 0x0d, 0x90, 0x93, 0xe9, 0x03, 0x48, 0x63, 0x04, 0x81, 0x48, 0x01, 0xc8, 0xff, 0xe0]),
];
/// Where the game has that autosave, what it is told by, and how it goes, at +8: 1 under way, 0 saved, 2 not saved.
const THE_AUTOSAVE: usize = 0x78b_2680;
const ITS_KIND: usize = 0x62f_b500;
/// What the game's save manager is doing: 5 writes a save made by hand, 6 the autosave.
const DOING: usize = 0x9df_77c4;

static BASE: AtomicUsize = AtomicUsize::new(0);
/// The request is as this build has it.
static ABLE: AtomicBool = AtomicBool::new(false);
/// Her record is Lucia's own now, and whether it was Mandy's before in this session.
static CLEAN: AtomicBool = AtomicBool::new(false);
static WAS_NOT: AtomicBool = AtomicBool::new(false);
/// A save was seen by the mod's own thread: the game's scripts stand still in the pause menu.
static SAW: AtomicBool = AtomicBool::new(false);
static SAVER: Mutex<Saver> = Mutex::new(Saver { stage: Stage::Nothing, since: None, tried: None, seen: false });

pub fn install(base: usize) {
    let able = AUTOSAVE_CODE.iter().all(|(at, code)| {
        let mut b = vec![0u8; code.len()];
        mem::bytes(base + at, &mut b) && b == *code
    });
    ABLE.store(able, Relaxed);
    BASE.store(base, Relaxed);
    if !able {
        crate::log("removal: the game's autosave is not as this build has it: the player is asked to save by hand");
    }
}

/// A session starts, or the mod is on again: nothing waits for a save.
pub fn starts() {
    CLEAN.store(false, Relaxed);
    WAS_NOT.store(false, Relaxed);
    SAW.store(false, Relaxed);
    if let Ok(mut s) = SAVER.lock() {
        *s = Saver::default();
    }
}

/// Whose body the game has on record for Lucia, when that changed (`wears::tell_person`).
pub fn person(clean: bool) {
    CLEAN.store(clean, Relaxed);
    if !clean {
        WAS_NOT.store(true, Relaxed);
        tell(NOT_YET);
    } else if WAS_NOT.swap(false, Relaxed) {
        SAW.store(false, Relaxed);
        if let Ok(mut s) = SAVER.lock() {
            *s = Saver { stage: Stage::Asking, since: Some(Instant::now()), ..Saver::default() };
        }
    } else if SAVER.lock().is_ok_and(|s| s.stage == Stage::Nothing) {
        tell(ALREADY);
    }
}

fn saving() -> bool {
    let base = BASE.load(Relaxed);
    base != 0 && matches!(mem::u32(base + DOING), Some(5 | 6))
}

/// How the autosave that was asked for ended, once it has.
fn ended(base: usize) -> Option<bool> {
    let it = mem::u64(base + THE_AUTOSAVE).filter(|p| *p >= 0x1_0000)? as usize;
    (mem::u64(it)? == (base + ITS_KIND) as u64).then_some(())?;
    match mem::u32(it + 8)? {
        0 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

/// Ten times a second, on the mod's own thread.
pub fn watch() {
    if CLEAN.load(Relaxed) && saving() {
        SAW.store(true, Relaxed);
    }
}

/// Every frame, on the game's script thread.
pub fn frame() {
    let Ok(mut s) = SAVER.try_lock() else { return };
    if s.stage == Stage::Nothing || !crate::settings::restore() {
        return;
    }
    let base = BASE.load(Relaxed);
    let saving = SAW.swap(false, Relaxed) || saving();
    let ask = || {
        // SAFETY: the native and what it calls were checked (`install`); on the game's script thread, as the scripts call it.
        ABLE.load(Relaxed) && crate::wears::player() >= 0x1_0000 && unsafe { crate::states::native(base, AUTOSAVE, &[]) } & 0xff != 0
    };
    let before = s.stage;
    let ended = if s.stage == Stage::Asked { ended(base) } else { None };
    let told = s.step(Instant::now(), CLEAN.load(Relaxed), saving, ended, ask);
    if s.stage != before {
        crate::log(match s.stage {
            Stage::Asked => "removal: Lucia is back: the game took the request of an autosave",
            Stage::ByHand => "removal: Lucia is back, but no save was seen: the player is asked to save by hand",
            _ => "removal: a save made after Lucia was back has ended: the mod can be removed",
        });
    }
    if let Some(notice) = told {
        tell(notice);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum Stage {
    #[default]
    Nothing,
    Asking,
    Asked,
    ByHand,
}

/// From when Lucia is back until a save has it.
#[derive(Default)]
struct Saver {
    stage: Stage,
    since: Option<Instant>,
    tried: Option<Instant>,
    seen: bool,
}

impl Saver {
    /// Her clothes are put on again for a moment after she is back.
    const SETTLE: Duration = Duration::from_secs(3);
    const AGAIN: Duration = Duration::from_secs(2);
    const MOST: Duration = Duration::from_secs(40);
    const REMIND: Duration = Duration::from_secs(60);

    fn step(&mut self, now: Instant, clean: bool, saving: bool, ended: Option<bool>, ask: impl FnOnce() -> bool) -> Option<u32> {
        let since = *self.since.get_or_insert(now);
        let waited = now.duration_since(since);
        match self.stage {
            Stage::Nothing => None,
            Stage::Asking => {
                // One that began before she was back does not have her.
                let due = self.tried.is_none_or(|t| now.duration_since(t) >= Self::AGAIN);
                if clean && !saving && waited >= Self::SETTLE && due {
                    self.tried = Some(now);
                    if ask() {
                        (self.stage, self.since) = (Stage::Asked, Some(now));
                        return None;
                    }
                }
                self.late(now, waited, Self::MOST)
            }
            Stage::Asked if ended == Some(false) => self.late(now, waited, Duration::ZERO),
            Stage::Asked | Stage::ByHand => {
                self.seen |= clean && ended == Some(true);
                if saving {
                    self.seen |= clean;
                    return None;
                }
                if self.seen {
                    *self = Saver::default();
                    return Some(SAVED);
                }
                let most = if self.stage == Stage::Asked { Self::MOST } else { Self::REMIND };
                self.late(now, waited, most)
            }
        }
    }

    fn late(&mut self, now: Instant, waited: Duration, most: Duration) -> Option<u32> {
        (waited >= most).then(|| {
            (self.stage, self.since) = (Stage::ByHand, Some(now));
            BY_HAND
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn begun(at: Instant) -> Saver {
        Saver { stage: Stage::Asking, since: Some(at), ..Saver::default() }
    }

    /// The game saves by itself: only told once that save has ended.
    #[test]
    fn saved_by_the_game() {
        let t = Instant::now();
        let at = |s: u64| t + Duration::from_secs(s);
        let mut s = begun(t);
        assert_eq!(s.step(at(1), true, false, None, || panic!("too early")), None);
        // An autosave of before is under way: not that one.
        assert_eq!(s.step(at(4), true, true, None, || panic!("one is under way")), None);
        assert!(!s.seen);
        // Refused, and tried again two seconds later.
        assert_eq!(s.step(at(5), true, false, None, || false), None);
        assert_eq!(s.step(at(6), true, false, None, || panic!("not yet")), None);
        assert_eq!(s.step(at(7), true, false, None, || true), None);
        assert_eq!(s.stage, Stage::Asked);
        assert_eq!(s.step(at(8), true, false, None, || panic!("asked already")), None);
        assert_eq!(s.step(at(9), true, true, None, || false), None);
        assert_eq!(s.step(at(11), true, false, None, || false), Some(SAVED));
        assert_eq!(s.stage, Stage::Nothing);
    }

    /// It cannot: the player is told, and told again, until there is a save.
    #[test]
    fn saved_by_hand() {
        let t = Instant::now();
        let at = |s: u64| t + Duration::from_secs(s);
        let mut s = begun(t);
        assert_eq!(s.step(at(39), true, false, None, || false), None);
        assert_eq!(s.step(at(41), true, false, None, || false), Some(BY_HAND));
        assert_eq!(s.step(at(90), true, false, None, || false), None);
        assert_eq!(s.step(at(102), true, false, None, || false), Some(BY_HAND));
        assert_eq!(s.step(at(103), true, true, None, || false), None);
        assert_eq!(s.step(at(104), true, false, None, || false), Some(SAVED));
        // The game says itself how the one asked for ended.
        for (ended, told) in [(true, SAVED), (false, BY_HAND)] {
            let mut s = begun(t);
            s.step(at(4), true, false, None, || true);
            assert_eq!(s.step(at(5), true, false, None, || false), None);
            assert_eq!(s.step(at(6), true, false, Some(ended), || false), Some(told));
        }
        // Taken by the game and never done.
        let mut s = begun(t);
        s.step(at(4), true, false, None, || true);
        assert_eq!(s.step(at(43), true, false, None, || false), None);
        assert_eq!(s.step(at(45), true, false, None, || false), Some(BY_HAND));
        // A save with Mandy's body in it again is none.
        assert_eq!(s.step(at(46), false, true, None, || false), None);
        assert_eq!(s.step(at(47), false, false, None, || false), None);
        assert_eq!(s.stage, Stage::ByHand);
    }

    /// The bytes checked are those of the game's file.
    #[test]
    fn the_games_autosave() {
        let Ok(exe) = std::env::var("GAME_EXE").and_then(|p| std::fs::read(p).map_err(|_| std::env::VarError::NotPresent)) else { return };
        for (at, code) in AUTOSAVE_CODE {
            assert_eq!(&exe[at - 0xc00..at - 0xc00 + code.len()], code, "{at:#x}");
        }
    }

    #[test]
    fn the_same_is_told_again() {
        let first = next(0, NOT_YET);
        let again = next(first, NOT_YET);
        assert!(first != again && words(first) == words(again) && words(first) == Some(NOTICES[1]));
        assert_eq!(words(next(again, BY_HAND)), Some(NOTICES[2]));
        assert_eq!((words(0), words(8)), (None, None));
        // The count goes round without touching the notice.
        assert_eq!(next(0xffff_ff03, LOAD), LOAD);
    }

    /// The script shows the same words, short enough for the game's hint box.
    #[test]
    fn the_script_has_them() {
        let script = include_str!("../menu/mandys-relove-reset.luau");
        for (i, words) in NOTICES.iter().enumerate() {
            assert!(script.contains(&format!("[{}] = \"{words}\"", i + 1)), "{words}");
            assert!(words.len() < 250 && words.is_ascii());
        }
    }
}

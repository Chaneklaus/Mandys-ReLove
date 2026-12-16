//! The mod's settings: `protagonist-swap.ini` beside the DLL, read again every second while the game
//! runs. For each of the two leads: which
//! character's look they wear, and which of that character's looks.

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering::Relaxed};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wardrobe {
    Off,
    On,
    Auto,
}

/// A character a lead can wear the look of: the name in the file, the name in the menu, and the
/// game's 64-bit key of the character's model (0: the lead as the game has them). The keys are
/// those of Menyoo DX12 3.1.0's names.json (MIT), whose keys for cs_vicki and the two leads are
/// the ones this mod had already.
pub struct Character {
    pub id: &'static str,
    pub name: &'static str,
    pub key: u64,
}

/// The leads: 0 Lucia, 1 Jason.
pub const LEADS: usize = 2;

/// The leads' own models (player_story000_00 and _01).
pub const LEAD_KEYS: [u64; LEADS] = [0x6b13_b6b4_3f95_9856, 0xfbf1_dae4_1545_b75d];
static ROSTERS: [OnceLock<Vec<Character>>; LEADS] = [OnceLock::new(), OnceLock::new()];

/// Mandy-only build: Lucia's list is Lucia herself (index 0) and Mandy (index 1); Jason's is
/// Jason himself alone.
pub fn roster(lead: usize) -> &'static [Character] {
    ROSTERS[lead].get_or_init(|| {
        let mut list = vec![Character { id: ["lucia", "jason"][lead], name: ["Lucia (herself)", "Jason (himself)"][lead], key: 0 }];
        if lead == 0 {
            list.extend(crate::roster::ALL.iter().map(|c| Character { id: c.0, name: c.1, key: c.2 }));
        }
        list
    })
}

/// Whether a lead is built from the character's own model (body, face and their animation), where
/// otherwise the lead keeps their own model and wears the character's look. On for Lucia since
/// 2026-12-14. Seen by the mod's author on 2026-12-07 with other characters, and not yet looked at
/// with Mandy: no voice once rebuilt, no melee, and a red health bar until a save and load made
/// while playing as the lead. `lucia_body = own` goes back to the other way.
static BODY: [AtomicBool; LEADS] = [AtomicBool::new(true), AtomicBool::new(false)];

/// Whether the lead is to be built from the character's own model.
pub fn body_theirs(lead: usize) -> bool {
    BODY[lead].load(Relaxed)
}

fn body_text(lead: usize) -> &'static str {
    if BODY[lead].load(Relaxed) { "theirs" } else { "own" }
}
/// Mandy-only build: Lucia starts as Mandy (index 1), Jason as himself.
static CHARACTER: [AtomicUsize; LEADS] = [AtomicUsize::new(1), AtomicUsize::new(0)];
/// Who Lucia is to be from the next load on: changed in the middle of a
/// session, the ped she is would be of a model the mod no longer takes for hers.
static WANTED: AtomicUsize = AtomicUsize::new(1);
/// The file has been read once: from then on only a load changes who Lucia is.
static READ: AtomicBool = AtomicBool::new(false);
/// A session starts: Lucia is who the file says by now.
pub fn session_starts() {
    CHARACTER[0].store(WANTED.load(Relaxed), Relaxed);
}

fn wanted() -> &'static Character {
    &roster(0)[WANTED.load(Relaxed).min(roster(0).len() - 1)]
}

static LOOK: [AtomicUsize; LEADS] = [AtomicUsize::new(0), AtomicUsize::new(0)];
/// On unless the file says off: Lucia's 2 (the wardrobe's things go on, an outfit made for
/// Lucia herself does not), Jason's 1.
static WARDROBE: [AtomicU8; LEADS] = [AtomicU8::new(2), AtomicU8::new(1)];
static RESTORE: AtomicBool = AtomicBool::new(false);
/// "Swap places" (alpha 1.3): the character a lead plays as is shown as that lead wherever the
/// game has them, so that no scene shows the same character twice. On by default in the
/// Mandy-only build (Mandy's own story scenes show Lucia in her place).
static PLACES: AtomicBool = AtomicBool::new(true);
/// "Lucia's clothes" (Mandy Love): an outfit of Lucia's own is put on Mandy's body, clothes
/// only, while the wardrobe is on (`wears::Lead::clothes_merged`). On unless the file says off.
static LUCIA_CLOTHES: AtomicBool = AtomicBool::new(true);

/// Lucia's hairstyles, hair colours and make-up (the salon's, the mirror's, the story's) on the
/// character too (`style`). Off: the character's own. On unless the file says off.
static LUCIA_HAIR: AtomicBool = AtomicBool::new(true);

/// While Lucia is built from the character's own model, the game takes that model for a lead's
/// (`known`): what it needs to let her speak. On unless the file says off.
static LUCIA_KNOWN: AtomicBool = AtomicBool::new(true);

pub fn lucia_known() -> bool {
    LUCIA_KNOWN.load(Relaxed)
}

/// More words of Lucia's record that can be lent to the character's, for trials: none unless the
/// file names them. `+0x128` is the set of face gestures, `+0x11c` default or defaultplayer,
/// `+0x110`, `+0x114` and `+0x118` hold the name `lucia`, `+0x10c` is not known.
pub const MORE: [usize; 6] = [0x10c, 0x110, 0x114, 0x118, 0x11c, 0x128];
static LUCIA_MORE: AtomicUsize = AtomicUsize::new(0);

pub fn lucia_more() -> impl Iterator<Item = usize> {
    let chosen = LUCIA_MORE.load(Relaxed);
    MORE.into_iter().enumerate().filter(move |(i, _)| chosen & (1 << i) != 0).map(|(_, off)| off)
}

fn more_of(text: &str) -> usize {
    text.split([' ', ',']).filter_map(|w| usize::from_str_radix(w.trim_start_matches("0x"), 16).ok()).filter_map(|off| MORE.iter().position(|m| *m == off)).fold(0, |all, i| all | 1 << i)
}

fn more_text() -> String {
    let all: Vec<String> = lucia_more().map(|off| format!("{off:x}")).collect();
    if all.is_empty() { "none".into() } else { all.join(" ") }
}

pub fn lucia_hair() -> bool {
    LUCIA_HAIR.load(Relaxed)
}
pub fn lucia_clothes() -> bool {
    LUCIA_CLOTHES.load(Relaxed)
}
/// Whether Lucia has ever played as another character with this settings file. Only then does
/// the mod give her her own look back when she is herself again (`wears::Lead::worn`, "the way
/// back"). Before alpha 1.3.1 that ran for everyone, also with nothing chosen yet: a report of
/// 2026-12-06 (alpha 1.2 and 1.3, another build of the runtime, nobody chosen) crashed at every
/// load right after the mod had read an outfit of Lucia's own with only her head in it, which
/// that rule took for one made as another character.
static SWAPPED: [AtomicBool; LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
/// Held while the file is read or written, so that a read never puts back what the menu has
/// just changed.
static FILE: Mutex<()> = Mutex::new(());

pub fn character_index(lead: usize) -> usize {
    CHARACTER[lead].load(Relaxed).min(roster(lead).len() - 1)
}

pub fn character(lead: usize) -> &'static Character {
    &roster(lead)[character_index(lead)]
}

pub fn look(lead: usize) -> usize {
    LOOK[lead].load(Relaxed)
}

/// Whether the game's own composed outfits (its wardrobe, barber, shops, a save's) go on a
/// lead who wears a character. AUTO is Lucia's only; for Jason it counts as ON.
pub fn wardrobe(lead: usize) -> Wardrobe {
    match WARDROBE[lead].load(Relaxed) {
        1 => Wardrobe::On,
        2 => Wardrobe::Auto,
        _ => Wardrobe::Off,
    }
}

/// The mod off: nobody is dressed in another look, and Lucia gets her own look back.
pub fn restore() -> bool {
    RESTORE.load(Relaxed)
}

/// Whether a lead has ever played as another character (see [`SWAPPED`]).
pub fn swapped(lead: usize) -> bool {
    SWAPPED[lead].load(Relaxed)
}

/// Whether the character a lead plays as is shown as that lead (the two swap places).
pub fn swap_places() -> bool {
    PLACES.load(Relaxed)
}

const HEAD: &str = "\
; The Protagonist Swap mod, Mandy's ReLove. Read again every second while the game runs: edit, save, it applies.
; mod: on, or off (both leads as the game has them; set off, save and load once before removing the mod).
; lucia: mandy, or lucia (herself), applied at the next load.   lucia_look: Mandy's outfit, from 0 (she has 9).
; wardrobe: off (always the look above) or on (the game's wardrobe, barber and shops on Mandy).
; lucia_clothes: on, Lucia's own outfits (the save's, the story's) go on Mandy's body, clothes only (needs wardrobe = on); off, Mandy's own outfit in their place.
; lucia_hair: on, hairstyles, hair colours and make-up of the salon, the mirror and the story go on Mandy; off, her own hair and make-up come back at the next change of clothes or load.
; jason, jason_look, jason_wardrobe: Jason stays himself in this build.
; swap_places: on, Mandy and Lucia change places: Mandy is shown as Lucia in the story (no doubles in scenes), and their names and phone pictures are changed over; off, as the game has them.
; lucia_body: theirs, Lucia is built from Mandy's own model (her face and its animation), applied at the next load; own, Lucia's model in Mandy's look. jason_body: own.
; lucia_known: on, while she has Mandy's own model the game takes that model for Lucia's (her speech needs it); off, as before. Applied at the next load.
; lucia_more: none. Trials only: one more word of Lucia's record for Mandy's (128), applied at the next load.
; lucia_was_swapped, jason_was_swapped: kept by the mod (yes once that lead has played as someone else: only then is their own look given back).
";

pub fn file() -> Option<PathBuf> {
    crate::SELF_PATH.get().map(|p| p.with_file_name("protagonist-swap.ini"))
}

fn text_now() -> String {
    let head: String = HEAD.lines().map(|l| format!("{l}\r\n")).collect();
    format!(
        "{head}mod = {}\r\nlucia = {}\r\nlucia_look = {}\r\nwardrobe = {}\r\nlucia_clothes = {}\r\nlucia_hair = {}\r\njason = {}\r\njason_look = {}\r\njason_wardrobe = {}\r\nswap_places = {}\r\nlucia_was_swapped = {}\r\njason_was_swapped = {}\r\nlucia_body = {}\r\njason_body = {}\r\nlucia_known = {}\r\nlucia_more = {}\r\n",
        if restore() { "off" } else { "on" },
        wanted().id,
        look(0),
        if wardrobe(0) == Wardrobe::Off { "off" } else { "on" },
        if lucia_clothes() { "on" } else { "off" },
        if lucia_hair() { "on" } else { "off" },
        character(1).id,
        look(1),
        if wardrobe(1) == Wardrobe::Off { "off" } else { "on" },
        if swap_places() { "on" } else { "off" },
        if swapped(0) { "yes" } else { "no" },
        if swapped(1) { "yes" } else { "no" },
        body_text(0),
        body_text(1),
        if lucia_known() { "on" } else { "off" },
        more_text(),
    )
}

fn summary() -> String {
    format!(
        "settings: mod {}, Lucia as {} (from the next load: {}) look {}, wardrobe {:?}, Lucia's clothes {}, hair and make-up {}, known as Lucia {}, more words {}, Jason as {} look {}, wardrobe {:?}, swap places {}",
        if restore() { "OFF" } else { "ON" },
        character(0).name,
        wanted().name,
        look(0),
        wardrobe(0),
        if lucia_clothes() { "ON" } else { "OFF" },
        if lucia_hair() { "ON" } else { "OFF" },
        if lucia_known() { "ON" } else { "OFF" },
        more_text(),
        character(1).name,
        look(1),
        wardrobe(1),
        if swap_places() { "ON" } else { "OFF" }
    )
}

/// Reads the file (writing one if there is none). Returns a line for the log when something
/// changed.
pub fn reload() -> Option<String> {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let path = file()?;
    if !path.exists() {
        let _ = std::fs::write(&path, text_now());
    }
    let text = std::fs::read_to_string(&path).ok()?;
    let before = summary();
    for line in text.lines() {
        let line = line.split(';').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim().to_ascii_lowercase());
        let number = v.parse::<usize>().ok().filter(|n| *n < 64);
        let named = |lead: usize| roster(lead).iter().position(|c| c.id == v);
        match k.as_str() {
            "mod" => RESTORE.store(matches!(v.as_str(), "off" | "0"), Relaxed),
            "wardrobe" | "lucia_wardrobe" => WARDROBE[0].store(
                match v.as_str() {
                    // "on" is what "auto" was (and "auto" is still read): the menu has
                    // only OFF and ON for Lucia since 0.6.0.
                    "on" | "1" | "auto" => 2,
                    _ => 0,
                },
                Relaxed,
            ),
            "jason_wardrobe" => WARDROBE[1].store(if matches!(v.as_str(), "off" | "0") { 0 } else { 1 }, Relaxed),
            "swap_places" => PLACES.store(matches!(v.as_str(), "on" | "1"), Relaxed),
            "lucia_clothes" => LUCIA_CLOTHES.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "lucia_hair" => LUCIA_HAIR.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "lucia_known" => LUCIA_KNOWN.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "lucia_more" => LUCIA_MORE.store(more_of(&v), Relaxed),
            "lucia_body" => BODY[0].store(v == "theirs", Relaxed),
            "jason_body" => BODY[1].store(v == "theirs", Relaxed),
            "lucia_was_swapped" => {
                // Never taken back by the file: once yes, yes.
                if matches!(v.as_str(), "yes" | "on" | "1") {
                    SWAPPED[0].store(true, Relaxed);
                }
            }
            "jason_was_swapped" => {
                if matches!(v.as_str(), "yes" | "on" | "1") {
                    SWAPPED[1].store(true, Relaxed);
                }
            }
            // `look` is alpha 4.0's name for Lucia's.
            "look" | "lucia_look" => {
                if let Some(n) = number {
                    LOOK[0].store(n, Relaxed);
                }
            }
            "jason_look" => {
                if let Some(n) = number {
                    LOOK[1].store(n, Relaxed);
                }
            }
            "lucia" => {
                if let Some(i) = named(0) {
                    WANTED.store(i, Relaxed);
                }
            }
            "jason" => {
                if let Some(i) = named(1) {
                    CHARACTER[1].store(i, Relaxed);
                }
            }
            _ => {}
        }
    }
    if !READ.swap(true, Relaxed) {
        session_starts();
    }
    // A file of an earlier version, or one written by hand, with a character for Lucia: she has
    // played as someone else. Kept in the file from here on.
    for lead in 0..LEADS {
        if character(lead).key != 0 && !SWAPPED[lead].swap(true, Relaxed) {
            save();
        }
    }
    let after = summary();
    (after != before).then_some(after)
}

/// Writes the file with the current values (to a new file, then put in place, so that a read
/// never sees half of it). Called with [`FILE`] held.
fn save() {
    let Some(path) = file() else { return };
    let tmp = path.with_extension("ini.new");
    if std::fs::write(&tmp, text_now()).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

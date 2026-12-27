//! The mod's settings: `protagonist-swap.ini` beside the DLL, read again every second while the game
//! runs. For each of the two leads: which
//! character's look they wear, and which of that character's looks.

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, AtomicUsize, Ordering::Relaxed};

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

/// Each lead's list: themselves (index 0), then those of `crate::roster`.
pub fn roster(lead: usize) -> &'static [Character] {
    ROSTERS[lead].get_or_init(|| {
        let mut list = vec![Character { id: ["lucia", "jason"][lead], name: ["Lucia (herself)", "Jason (himself)"][lead], key: 0 }];
        // Mandy's ReLove: Mandy alone for Lucia, Jason himself.
        let others = if lead == 0 { &crate::roster::ALL[..1] } else { &crate::roster::MEN[..0] };
        list.extend(others.iter().map(|c| Character { id: c.0, name: c.1, key: c.2 }));
        list
    })
}

/// Whether a lead is built from the character's own model (body, face and their animation), where
/// otherwise the lead keeps their own model and wears the character's look. On for Lucia since
/// 2026-12-14. Seen by the mod's author on 2026-12-07 with other characters, and not yet looked at
/// with Mandy: no voice once rebuilt, no melee, and a red health bar until a save and load made
/// while playing as the lead. `lucia_body = own` goes back to the other way.
static BODY: [AtomicBool; LEADS] = [AtomicBool::new(true), AtomicBool::new(true)];

/// Whether the lead is to be built from the character's own model.
pub fn body_theirs(lead: usize) -> bool {
    BODY[lead].load(Relaxed)
}

fn body_text(lead: usize) -> &'static str {
    if BODY[lead].load(Relaxed) { "theirs" } else { "own" }
}
/// Mandy-only build: Lucia starts as Mandy (index 1), Jason as himself.
static CHARACTER: [AtomicUsize; LEADS] = [AtomicUsize::new(1), AtomicUsize::new(0)];
/// Who Lucia is to be from the next load on (the file and the menu): changed in the middle of a
/// session, the ped she is would be of a model the mod no longer takes for hers.
static WANTED: [AtomicUsize; LEADS] = [AtomicUsize::new(1), AtomicUsize::new(0)];
/// The file has been read once: from then on only a load changes who Lucia is.
static READ: AtomicBool = AtomicBool::new(false);
/// The menu's last partner taken, its last "put her clothes on again" seen, and whether one waits.
static MENU_SEQ: AtomicU64 = AtomicU64::new(0);
static REDRESS_SEEN: AtomicU64 = AtomicU64::new(u64::MAX);
static REDRESS: [AtomicBool; LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];

/// Whether the clothes were asked for again in the menu since last asked here for this lead.
pub fn take_redress(lead: usize) -> bool {
    REDRESS[lead].swap(false, Relaxed)
}

/// 1.3.3 (test b): "Reset Hair" and "Reset Outfit" pressed in VISE's menu (`orders`), each done once
/// by the game's next frame (`wears::Lead::reset`).
static ORDERS: Mutex<crate::orders::Orders> = Mutex::new(crate::orders::Orders::new());
static RESET_HAIR: AtomicBool = AtomicBool::new(false);
static RESET_OUTFIT: AtomicBool = AtomicBool::new(false);

/// The resets pressed since last asked here: (hair, outfit).
pub fn take_reset() -> (bool, bool) {
    (RESET_HAIR.swap(false, Relaxed), RESET_OUTFIT.swap(false, Relaxed))
}
/// Whether one is waiting to be done.
pub fn reset_waits() -> bool {
    RESET_HAIR.load(Relaxed) || RESET_OUTFIT.load(Relaxed)
}

/// A session starts: the two are who the file and the menu say by now.
pub fn session_starts() {
    let turned = {
        let _held = TURNING.lock().unwrap_or_else(|e| e.into_inner());
        let next = NEXT.swap(0, Relaxed);
        if next != 0 {
            RESTORE.store(next == 1, Relaxed);
        }
        next
    };
    if turned != 0 {
        crate::log(&format!("menu: a session starts: the mod is {} from here on", if turned == 1 { "OFF" } else { "ON" }));
    }
    for lead in 0..LEADS {
        CHARACTER[lead].store(WANTED[lead].load(Relaxed), Relaxed);
    }
}

fn wanted(lead: usize) -> &'static Character {
    &roster(lead)[WANTED[lead].load(Relaxed).min(roster(lead).len() - 1)]
}

static LOOK: [AtomicUsize; LEADS] = [AtomicUsize::new(0), AtomicUsize::new(0)];
/// On unless the file says off: Lucia's 2 (the wardrobe's things go on, an outfit made for
/// Lucia herself does not), Jason's 1.
static WARDROBE: [AtomicU8; LEADS] = [AtomicU8::new(2), AtomicU8::new(1)];
static RESTORE: AtomicBool = AtomicBool::new(false);
/// Pressed on the mod's page (`removal`): off (1) or on (2) from the next load, and so in the file already.
static NEXT: AtomicU8 = AtomicU8::new(0);
/// Held while the two change together: the file is read on the mod's thread, a session starts on the game's.
static TURNING: Mutex<()> = Mutex::new(());

/// What the file says of the mod: whether it is off now, and what still waits for a load.
fn mod_read(off: bool, restore: bool, next: u8) -> (bool, u8) {
    match (next, off) {
        (1, true) | (2, false) => (restore, next),
        // Changed by hand since: as the file says, at once.
        _ => (off, 0),
    }
}

/// Whether the file is to say that the mod is off.
fn off_in_file() -> bool {
    match NEXT.load(Relaxed) {
        1 => true,
        2 => false,
        _ => restore(),
    }
}

/// The mod off, or on again, from the next load.
fn turn_mod(on: bool) {
    use crate::removal::*;
    // As it is already, with nothing waiting: only told again.
    let same = NEXT.load(Relaxed) == 0 && restore() != on;
    let saved = same || change("the mod", if on { "ON (from the next load)" } else { "OFF (from the next load)" }, || NEXT.store(if restore() != on { 0 } else { 1 + u8::from(on) }, Relaxed));
    tell(match (saved, on) {
        (false, _) => NOT_WRITTEN,
        (_, true) => ON_AGAIN,
        (_, false) => LOAD,
    });
    if saved && !on {
        crate::wears::tell_person_again();
    }
}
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

/// 1.5.0: the hairstyle and its colour stay as they are, whatever comes with an outfit (a hat's, the one she
/// sleeps in, the story's) or is chosen later. Off unless the file says on.
static HAIR_LOCK: AtomicBool = AtomicBool::new(false);
/// Which ones: piece and variant of the hairstyle and of its colour (0: none yet), and whether the file is still to say so.
static HAIR_KEPT: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static HAIR_UNSAVED: AtomicBool = AtomicBool::new(false);

pub fn hair_lock() -> bool {
    HAIR_LOCK.load(Relaxed)
}
/// The hairstyle and the colour that stay; (0, 0): nothing kept, or the switch is off.
pub fn hair_kept() -> [(u32, u32); 2] {
    if !hair_lock() {
        return [(0, 0); 2];
    }
    [0, 1].map(|i| HAIR_KEPT[i].load(Relaxed)).map(|k| ((k >> 32) as u32, k as u32))
}
/// Whether the switch is on and what she wears is still to be noted.
pub fn hair_wanted() -> bool {
    hair_lock() && HAIR_KEPT[0].load(Relaxed) == 0
}
/// These from now on. The file has them at the next `resets`, on the mod's own thread.
pub fn keep_hair(kept: [(u32, u32); 2]) {
    for (to, k) in HAIR_KEPT.iter().zip(kept) {
        to.store(u64::from(k.0) << 32 | u64::from(k.1), Relaxed);
    }
    HAIR_UNSAVED.store(true, Relaxed);
}
fn forget_hair() {
    HAIR_KEPT.iter().for_each(|k| k.store(0, Relaxed));
    HAIR_UNSAVED.store(false, Relaxed);
}
fn kept_text(kept: [u64; 2]) -> String {
    if kept[0] == 0 { "none".to_string() } else { kept.map(|k| format!("{k:016x}")).join(" ") }
}
fn kept_of(text: &str) -> [u64; 2] {
    let mut each = text.split_whitespace().map(|k| u64::from_str_radix(k, 16).ok());
    match (each.next().flatten(), each.next().flatten()) {
        (Some(hair), Some(color)) if hair >> 32 != 0 => [hair, color],
        _ => [0; 2],
    }
}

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

/// 1.3.5: with the two changed over (`swap_places`), whether the map shows the character's letter for
/// Lucia's, and whether the names change places. Asked for on the mod's page: some want only the looks.
static MAP_LETTER: AtomicBool = AtomicBool::new(true);
static NAMES: AtomicBool = AtomicBool::new(true);

/// 1.3.5: on, Lucia's ankle monitor goes by the story; off, it is left out of every outfit.
static ANKLE_MONITOR: AtomicBool = AtomicBool::new(true);

pub fn ankle_monitor() -> bool {
    ANKLE_MONITOR.load(Relaxed)
}

/// On, the game's exercise shows on Mandy's body (`fitness`).
static FITNESS: AtomicBool = AtomicBool::new(true);

pub fn fitness() -> bool {
    FITNESS.load(Relaxed)
}

/// Mandy's own animations (`anim`): the switch of the page and, in the file only, each part of it.
static ANIM_OWN: AtomicBool = AtomicBool::new(true);
static ANIM_WALK: AtomicBool = AtomicBool::new(true);
static ANIM_MOODS: AtomicBool = AtomicBool::new(true);
static ANIM_WATER: AtomicBool = AtomicBool::new(true);
static ANIM_EXTRA: AtomicBool = AtomicBool::new(true);
static ANIM_SPECIAL: AtomicBool = AtomicBool::new(true);
/// Which of the 14 walks: 0 the one the game draws for her, else 1 to 14.
static ANIM_WALK_STYLE: AtomicU8 = AtomicU8::new(0);

pub fn anim_own() -> bool {
    ANIM_OWN.load(Relaxed)
}
pub fn anim_walk() -> bool {
    ANIM_WALK.load(Relaxed)
}
pub fn anim_moods() -> bool {
    ANIM_MOODS.load(Relaxed)
}
pub fn anim_water() -> bool {
    ANIM_WATER.load(Relaxed)
}
pub fn anim_extra() -> bool {
    ANIM_EXTRA.load(Relaxed)
}
/// Always off and not a setting: an `anim_gestures` line in an older file is ignored.
pub fn anim_gestures() -> bool {
    false
}
pub fn anim_special() -> bool {
    ANIM_SPECIAL.load(Relaxed)
}
pub fn anim_walk_style() -> usize {
    ANIM_WALK_STYLE.load(Relaxed) as usize
}

fn style_text(style: usize) -> String {
    if style == 0 { "auto".into() } else { format!("{style:02}") }
}

/// `auto`, or 1 to 14 (`03` as well).
fn style_of(text: &str) -> Option<u8> {
    match text {
        "auto" | "0" => Some(0),
        n => n.parse::<u8>().ok().filter(|n| (1..=14).contains(n)),
    }
}

pub fn map_letter() -> bool {
    MAP_LETTER.load(Relaxed)
}
pub fn names() -> bool {
    NAMES.load(Relaxed)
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
; mod: on, or off (both leads as the game has them; before removing the mod, see Removing the mod in the README).
; lucia: mandy, or lucia (herself), applied at the next load.   lucia_look: Mandy's outfit, from 0 (she has 9).
; wardrobe: off (always the look above) or on (the game's wardrobe, barber and shops on Mandy).
; lucia_clothes: on, Lucia's own outfits (the save's, the story's) go on Mandy's body, clothes only (needs wardrobe = on); off, Mandy's own outfit in their place.
; lucia_hair: on, hairstyles, hair colours and make-up of the salon, the mirror and the story go on Mandy; off, her own hair and make-up come back at the next change of clothes or load.
; hair_lock: off. On, Mandy keeps the hairstyle and hair colour she has when it is turned on: hats, sleep, the story, the salon and the mirror do not change them (needs lucia_clothes and lucia_hair = on). hair_kept: which ones, kept by the mod; none, those she wears next.
; jason, jason_look, jason_wardrobe: Jason stays himself in Mandy's ReLove.
; swap_places: on, the characters played and the two leads change places: in the story (no doubles in scenes), in their names and in the phone; off, as the game has them.
; map_letter: on, Mandy's M on the map; off, Lucia's L stays (needs swap_places = on to matter).
; names: on, Mandy and Lucia change names; off, the game's own names stay (needs swap_places = on to matter).
; lucia_body: theirs, Lucia is built from Mandy's own model (her face and its animation), applied at the next load; own, Lucia's model in Mandy's look. jason_model: the same for Jason.
; lucia_known: on, while she has Mandy's own model the game takes that model for Lucia's (her speech needs it); off, as before. Applied at the next load.
; lucia_more: none. Trials only: one more word of Lucia's record for Mandy's (128), applied at the next load.
; menu_seq: kept by the mod; leave it as it is.
; ankle_monitor: on, Lucia's ankle monitor shows while the story has her in it (the first chapter); off, never. Applied at the next change of clothes or load; turned on again, it comes back with the next outfit the story gives her.
; anim_own: on, Mandy moves with her own animations through a copy of Lucia's movement group, only for bodies with Mandy's model (not the story's Mandy shown as Lucia); off, she moves as Lucia. Each part, while anim_own is on:
; anim_walk: walking, running and standing (Normal), heels and stairs. anim_walk_style: auto (the walk the game draws for her) or 01 to 14.
; anim_moods: the moods casual, excited, brave and on_edge. anim_water: the nine of wading. anim_extra: stealth, cautious, injured and the end of a vault.
; fitness: on, Mandy's body shows the game's exercise as Lucia's does (relief, muscle and weight); off, as before.
; anim_special: on, her walk (or her heels, or the indoor walk) in the 14 slots where Lucia has walks of her own: talking, relaxed, beside a partner, sexy, indoors. Needs anim_walk = on.
; lucia_was_swapped, jason_was_swapped: kept by the mod (yes once that lead has played as someone else: only then is their own look given back).
";

pub fn file() -> Option<PathBuf> {
    crate::SELF_PATH.get().map(|p| p.with_file_name("protagonist-swap.ini"))
}

fn text_now() -> String {
    let head: String = HEAD.lines().map(|l| format!("{l}\r\n")).collect();
    format!(
        "{head}mod = {}\r\nlucia = {}\r\nlucia_look = {}\r\nwardrobe = {}\r\nlucia_clothes = {}\r\nlucia_hair = {}\r\nhair_lock = {}\r\nhair_kept = {}\r\njason = {}\r\njason_look = {}\r\njason_wardrobe = {}\r\nswap_places = {}\r\nmap_letter = {}\r\nnames = {}\r\nankle_monitor = {}\r\nlucia_was_swapped = {}\r\njason_was_swapped = {}\r\nlucia_body = {}\r\njason_model = {}\r\nlucia_known = {}\r\nlucia_more = {}\r\nmenu_seq = {}\r\nanim_own = {}\r\nanim_walk = {}\r\nanim_walk_style = {}\r\nanim_moods = {}\r\nanim_water = {}\r\nanim_extra = {}\r\nanim_special = {}\r\nfitness = {}\r\n",
        if off_in_file() { "off" } else { "on" },
        wanted(0).id,
        look(0),
        if wardrobe(0) == Wardrobe::Off { "off" } else { "on" },
        if lucia_clothes() { "on" } else { "off" },
        if lucia_hair() { "on" } else { "off" },
        if hair_lock() { "on" } else { "off" },
        kept_text([0, 1].map(|i| HAIR_KEPT[i].load(Relaxed))),
        wanted(1).id,
        look(1),
        if wardrobe(1) == Wardrobe::Off { "off" } else { "on" },
        if swap_places() { "on" } else { "off" },
        if map_letter() { "on" } else { "off" },
        if names() { "on" } else { "off" },
        if ankle_monitor() { "on" } else { "off" },
        if swapped(0) { "yes" } else { "no" },
        if swapped(1) { "yes" } else { "no" },
        body_text(0),
        body_text(1),
        if lucia_known() { "on" } else { "off" },
        more_text(),
        MENU_SEQ.load(Relaxed),
        if anim_own() { "on" } else { "off" },
        if anim_walk() { "on" } else { "off" },
        style_text(anim_walk_style()),
        if anim_moods() { "on" } else { "off" },
        if anim_water() { "on" } else { "off" },
        if anim_extra() { "on" } else { "off" },
        if anim_special() { "on" } else { "off" },
        if fitness() { "on" } else { "off" },
    )
}

fn summary() -> String {
    format!(
        "settings: mod {}, Lucia as {} (from the next load: {}) look {}, wardrobe {:?}, Lucia's clothes {}, hair and make-up {}, hairstyle locked {}, known as Lucia {}, more words {}, Jason as {} (from the next load: {}) look {}, wardrobe {:?}, swap places {}, map letter {}, names {}, ankle monitor {}, own animations {} (walk {} style {}, moods {}, water {}, extra {}, special walks {}), her training shows {}",
        if restore() { "OFF" } else { "ON" },
        character(0).name,
        wanted(0).name,
        look(0),
        wardrobe(0),
        if lucia_clothes() { "ON" } else { "OFF" },
        if lucia_hair() { "ON" } else { "OFF" },
        if hair_lock() { "ON" } else { "OFF" },
        if lucia_known() { "ON" } else { "OFF" },
        more_text(),
        character(1).name,
        wanted(1).name,
        look(1),
        wardrobe(1),
        if swap_places() { "ON" } else { "OFF" },
        if map_letter() { "ON" } else { "OFF" },
        if names() { "ON" } else { "OFF" },
        if ankle_monitor() { "ON" } else { "OFF" },
        if anim_own() { "ON" } else { "OFF" },
        if anim_walk() { "ON" } else { "OFF" },
        style_text(anim_walk_style()),
        if anim_moods() { "ON" } else { "OFF" },
        if anim_water() { "ON" } else { "OFF" },
        if anim_extra() { "ON" } else { "OFF" },
        if anim_special() { "ON" } else { "OFF" },
        if fitness() { "ON" } else { "OFF" }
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
            "mod" => {
                let _held = TURNING.lock().unwrap_or_else(|e| e.into_inner());
                let (off, next) = mod_read(matches!(v.as_str(), "off" | "0"), restore(), NEXT.load(Relaxed));
                RESTORE.store(off, Relaxed);
                NEXT.store(next, Relaxed);
            }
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
            "map_letter" => MAP_LETTER.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "ankle_monitor" => ANKLE_MONITOR.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "names" => NAMES.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "lucia_clothes" => LUCIA_CLOTHES.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "menu_seq" => MENU_SEQ.store(v.parse().unwrap_or(0), Relaxed),
            "lucia_hair" => LUCIA_HAIR.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "hair_lock" => HAIR_LOCK.store(matches!(v.as_str(), "on" | "1"), Relaxed),
            // Not while the file is still to be told of newer ones.
            "hair_kept" if !HAIR_UNSAVED.load(Relaxed) => HAIR_KEPT.iter().zip(kept_of(&v)).for_each(|(k, v)| k.store(v, Relaxed)),
            "lucia_known" => LUCIA_KNOWN.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_own" => ANIM_OWN.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_walk" => ANIM_WALK.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_moods" => ANIM_MOODS.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_water" => ANIM_WATER.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_extra" => ANIM_EXTRA.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_special" => ANIM_SPECIAL.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "fitness" => FITNESS.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_walk_style" => {
                if let Some(n) = style_of(&v) {
                    ANIM_WALK_STYLE.store(n, Relaxed);
                }
            }
            "lucia_more" => LUCIA_MORE.store(more_of(&v), Relaxed),
            "lucia_body" => BODY[0].store(v == "theirs", Relaxed),
            "jason_model" => BODY[1].store(v == "theirs", Relaxed),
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
                    WANTED[0].store(i, Relaxed);
                }
            }
            "jason" => {
                if let Some(i) = named(1) {
                    WANTED[1].store(i, Relaxed);
                }
            }
            _ => {}
        }
    }
    if !hair_lock() {
        forget_hair();
    }
    // What was chosen in the menu since: taken over the file's, and written in it.
    // (Not read, as while VISE puts it in place: the next second has it.)
    if let Some(chosen) = crate::menu::read() {
        let seen = REDRESS_SEEN.swap(chosen.redress, Relaxed);
        if seen != u64::MAX && chosen.redress != seen {
            REDRESS.iter().for_each(|r| r.store(true, Relaxed));
        }
        if chosen.seq != 0 && chosen.seq != MENU_SEQ.load(Relaxed) {
            MENU_SEQ.store(chosen.seq, Relaxed);
            if let Some(i) = chosen.partner.and_then(|who| roster(0).iter().position(|c| c.id == who)) {
                WANTED[0].store(i, Relaxed);
            }
            if let Some(i) = chosen.jason.and_then(|who| roster(1).iter().position(|c| c.id == who)) {
                WANTED[1].store(i, Relaxed);
            }
            save();
        }
    } else if !READ.load(Relaxed) {
        REDRESS_SEEN.store(0, Relaxed);
    }
    if !READ.swap(true, Relaxed) {
        session_starts();
        // 1.3.5: a file of an earlier version gets the settings that are new.
        if lacks_new(&text) || lacks_anim(&text) {
            save();
        }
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

/// Whether a settings file was written before the settings new in 1.3.5.
fn lacks_new(text: &str) -> bool {
    ["map_letter", "names", "ankle_monitor"].iter().any(|k| !text.lines().any(|l| l.split(';').next().and_then(|l| l.split_once('=')).is_some_and(|(n, _)| n.trim().eq_ignore_ascii_case(k))))
}

/// Whether a settings file lacks any of the newer settings in `ANIM_KEYS`.
fn lacks_anim(text: &str) -> bool {
    ANIM_KEYS.iter().any(|k| !text.lines().any(|l| l.split(';').next().and_then(|l| l.split_once('=')).is_some_and(|(n, _)| n.trim().eq_ignore_ascii_case(k))))
}
const ANIM_KEYS: [&str; 9] = ["anim_own", "anim_walk", "anim_walk_style", "anim_moods", "anim_water", "anim_extra", "anim_special", "fitness", "hair_lock"];

/// Ten times a second, from the mod's own thread.
pub fn resets() {
    // The resets pressed in VISE's menu since the last read: done only while the mod is on and
    // Lucia is Mandy, and never later.
    let asked = {
        let mut orders = ORDERS.lock().unwrap_or_else(|e| e.into_inner());
        let now = crate::orders::read(orders.taken());
        orders.take(now)
    };
    #[cfg(any(not(windows), test))]
    let asked = if crate::pengvin::host().is_some() { crate::pengvin::taken() } else { asked };
    if let Some((which, on)) = asked.switch {
        turn(which, on);
    }
    if let Some(on) = asked.turn_mod {
        turn_mod(on);
    }
    if HAIR_UNSAVED.load(Relaxed) {
        save_hair();
    }
    crate::tile::switches(names(), map_letter(), fitness(), hair_lock(), off_in_file());
    crate::removal::watch();
    crate::tile::notice(crate::removal::now());
    #[cfg(any(not(windows), test))]
    crate::pengvin::show(switches());
    if asked.any() {
        let done = asked.able(!restore(), character(0).key == crate::roster::MANDY);
        let what = match (asked.hair, asked.outfit) {
            (true, true) => "Reset Hair and Reset Outfit",
            (true, false) => "Reset Hair",
            _ => "Reset Outfit",
        };
        crate::log(&format!("menu: {what} pressed in the menu: {}", if done.any() { "done in the game's next frame" } else { "nothing done, the mod is off or Lucia is not Mandy" }));
        if done.hair {
            RESET_HAIR.store(true, Relaxed);
        }
        if done.outfit {
            RESET_OUTFIT.store(true, Relaxed);
        }
    }
}

/// The page's switches as they are, in the order of `pengvin::SWITCHES`.
#[cfg(any(not(windows), test))]
pub fn switches() -> [bool; 5] {
    [names(), map_letter(), fitness(), hair_lock(), ANIM_OWN.load(Relaxed)]
}

/// 1.3.5: a switch turned on the page in VISE's menu: from the next frame, and kept in the file.
/// Also while the mod is off: it is only a setting.
fn turn(which: crate::orders::Switch, on: bool) {
    let (setting, what) = match which {
        crate::orders::Switch::Names => (&NAMES, "names"),
        crate::orders::Switch::MapLetter => (&MAP_LETTER, "map_letter"),
        crate::orders::Switch::AnimOwn => (&ANIM_OWN, "anim_own"),
        crate::orders::Switch::Fitness => (&FITNESS, "fitness"),
        crate::orders::Switch::HairLock => (&HAIR_LOCK, "hair_lock"),
    };
    change(what, if on { "ON" } else { "OFF" }, || {
        setting.store(on, Relaxed);
        // Turned either way, what was kept before is not kept any more.
        if which == crate::orders::Switch::HairLock {
            forget_hair();
        }
    });
}

/// The hairstyle noted by `keep_hair` goes in the file.
fn save_hair() {
    // First what was written in the file since the last second (`change`): the switch may be off there.
    if let Some(line) = reload() {
        crate::log(&line);
    }
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    if HAIR_UNSAVED.load(Relaxed) && file().is_some_and(|f| !f.exists() || std::fs::read_to_string(f).is_ok()) && save() {
        HAIR_UNSAVED.store(false, Relaxed);
    }
}

/// A setting changed in VISE's menu: from the next frame, and kept in the file.
fn change(what: &str, state: &str, set: impl FnOnce()) -> bool {
    // First what was written in the file since the last second, so that it is not lost.
    if let Some(line) = reload() {
        crate::log(&line);
    }
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    set();
    // Never over a file that cannot be read: what it says would be lost.
    let readable = file().is_some_and(|f| !f.exists() || std::fs::read_to_string(f).is_ok());
    // Another program may have it open for a moment.
    let saved = readable && (0..3).any(|i| {
        if i != 0 {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        save()
    });
    if saved {
        crate::log(&format!("menu: {what} turned {state} in the menu"));
    } else {
        crate::log(&format!("menu: {what} turned {state} in the menu, but protagonist-swap.ini could not be written: it goes back to what the file says"));
    }
    saved
}

/// Writes the file with the current values (to a new file, then put in place, so that a read
/// never sees half of it). Called with [`FILE`] held. Whether it was written.
fn save() -> bool {
    let Some(path) = file() else { return false };
    let tmp = path.with_extension("ini.new");
    let done = std::fs::write(&tmp, text_now()).is_ok() && std::fs::rename(&tmp, &path).is_ok();
    if !done {
        let _ = std::fs::remove_file(&tmp);
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1.5.0: pressed on the page, the mod stays as it is until a load; changed by hand, at once.
    #[test]
    fn off_from_the_next_load() {
        // Off pressed, and the file has it: still on, still waiting.
        assert_eq!(mod_read(true, false, 1), (false, 1));
        // On pressed while off.
        assert_eq!(mod_read(false, true, 2), (true, 2));
        // The file could not be written, or was changed back by hand: nothing waits.
        assert_eq!(mod_read(false, false, 1), (false, 0));
        assert_eq!(mod_read(true, true, 2), (true, 0));
        // Nothing pressed: as the file says.
        assert_eq!(mod_read(true, false, 0), (true, 0));
        assert_eq!(mod_read(false, true, 0), (false, 0));
    }

    /// 1.3.5: only a file without the new settings is written again; a comment that names them is none.
    #[test]
    fn an_older_file_gets_the_new_settings() {
        assert!(lacks_new("; names: on\r\nmod = on\r\nswap_places = on\r\n"));
        assert!(lacks_new("map_letter = off\r\n"));
        assert!(!lacks_new("map_letter = off\r\n Names = on ; as it was\r\nankle_monitor = on\r\n"));
        assert!(!lacks_new(&text_now()));
    }

    /// 1.5.0: the lock is off unless asked for, and what it keeps is written and read back the same.
    #[test]
    fn the_hairstyle_kept() {
        assert!(!hair_lock() && !hair_wanted() && hair_kept() == [(0, 0); 2]);
        let text = text_now();
        assert!(text.contains("hair_lock = off\r\nhair_kept = none\r\n"));
        assert!(lacks_anim(&text.replace("hair_lock = off", "")));
        let kept = [0xa187_dec1_44e2_1c90, 0x5d78_8b10_44e2_1c90];
        assert_eq!(kept_text(kept), "a187dec144e21c90 5d788b1044e21c90");
        for k in [kept, [kept[0], 0], [0; 2]] {
            assert_eq!(kept_of(&kept_text(k)), k);
        }
        for broken in ["", "on", "a187dec144e21c90", "0 5d788b1044e21c90", "x y"] {
            assert_eq!(kept_of(broken), [0; 2], "{broken}");
        }
    }

    /// 1.4.0: a file without the animations' settings gets them; the walk is read and written back
    /// the same.
    #[test]
    fn the_animations_settings() {
        assert!(lacks_anim("mod = on\r\nmap_letter = off\r\nnames = on\r\nankle_monitor = on\r\n"));
        assert!(lacks_anim("; anim_own: on\r\nanim_own = on\r\n"));
        assert!(!lacks_anim(&text_now()));
        for key in ANIM_KEYS {
            assert!(HEAD.contains(&format!("; {key}")) || HEAD.contains(&format!(" {key}:")), "{key}");
        }
        assert_eq!(style_of("auto"), Some(0));
        assert_eq!(style_of("03"), Some(3));
        assert_eq!(style_of("14"), Some(14));
        assert_eq!(style_of("15"), None);
        assert_eq!(style_of("0x"), None);
        for n in 0..=14 {
            assert_eq!(style_of(&style_text(n)), Some(n as u8));
        }
        // The defaults: all on. No gestures (1.4.0).
        assert!(anim_own() && anim_walk() && anim_moods() && anim_water() && anim_extra() && anim_special() && !anim_gestures() && anim_walk_style() == 0);
        let text = text_now();
        for line in ["anim_own = on", "anim_walk = on", "anim_walk_style = auto", "anim_moods = on", "anim_water = on", "anim_extra = on", "anim_special = on"] {
            assert!(text.contains(line), "{line}");
        }
        assert!(!text.contains("anim_gestures"));
        // An older file with the gestures on: they stay off, and the file needs nothing new.
        let old = text.clone() + "anim_gestures = on\r\n";
        assert!(!lacks_anim(&old));
        assert!(!anim_gestures());
    }
}

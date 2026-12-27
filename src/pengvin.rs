//! The way in under PengVIn (GitHub issue #16), a runner for Linux. It loads native Linux libraries
//! only, no `.asi`: this is the same mod built for Linux, `libmandys_relove.so`. PengVIn calls
//! `pengvin_mod_entry` before the game's first instruction and lends the services used here:
//! - the hooks: the bytes the mod writes are handed in ("staged") while nothing of the game runs, and
//!   PengVIn puts them in place; the few written later go through its own live writes;
//! - the memory of the game, read and written without faulting;
//! - the switches and the two resets of the mod's page, in PengVIn's own settings
//!   (Pause, Settings, PengVIn, Mods), in place of VISE's menu.
//!
//! The layouts are those of PengVIn's `pengvin_mod.h`, ABI 1; only the fields used are named.

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering::Relaxed};
use std::sync::OnceLock;

use crate::hook::Patch;
use crate::orders::{Asked, Switch};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8 {
    data: *const u8,
    len: usize,
}

impl Utf8 {
    fn of(s: &str) -> Utf8 {
        Utf8 { data: s.as_ptr(), len: s.len() }
    }

    /// SAFETY: a view lent by PengVIn, readable for its length.
    unsafe fn text(self) -> String {
        if self.data.is_null() || self.len == 0 {
            return String::new();
        }
        String::from_utf8_lossy(std::slice::from_raw_parts(self.data, self.len)).into_owned()
    }
}

type OnBool = unsafe extern "C" fn(usize, u32, bool);
type OnButton = unsafe extern "C" fn(usize, u32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Config {
    ctx: usize,
    register_bool: unsafe extern "C" fn(usize, Utf8, Utf8, Utf8, bool, Option<OnBool>, usize) -> u32,
    register_int: usize,
    register_float: usize,
    register_choice: usize,
    register_button: unsafe extern "C" fn(usize, Utf8, Utf8, Utf8, Option<OnButton>, usize) -> u32,
    get_bool: unsafe extern "C" fn(usize, u32) -> bool,
    set_bool: unsafe extern "C" fn(usize, u32, bool) -> bool,
    others: [usize; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory {
    read: unsafe extern "C" fn(usize, *mut u8, usize) -> bool,
    write: unsafe extern "C" fn(usize, *const u8, usize) -> bool,
    is_readable: usize,
    find_pattern: usize,
    call_win64: usize,
    title_tls_block: usize,
    win32_tid: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hooks {
    ctx: usize,
    stage_patch: unsafe extern "C" fn(usize, usize, *const u8, *const u8, usize) -> bool,
    stage_entry: usize,
    stage_call: usize,
    install_detour: unsafe extern "C" fn(usize, usize, *const u8, usize, usize, *mut usize) -> bool,
    remove_detour: usize,
    trampoline_for: usize,
    alloc_near_stub: unsafe extern "C" fn(*const u8, usize) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryExt {
    ctx: usize,
    run_guarded: usize,
    current_script_thread: usize,
    register_script_observer: usize,
    unregister_script_observer: usize,
    patch_live: unsafe extern "C" fn(usize, usize, *const u8, *const u8, usize) -> bool,
    output_size: usize,
}

/// `pengvin_host_api_t` up to `memory_ext`, the last part used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Host {
    abi_version: u32,
    size: u32,
    title_base: usize,
    title_image_size: u32,
    title_timestamp: u32,
    mod_id: Utf8,
    data_dir: Utf8,
    ctx: usize,
    log: unsafe extern "C" fn(usize, u8, Utf8),
    toast: unsafe extern "C" fn(usize, Utf8, u32),
    actions: [usize; 2],
    config: Config,
    natives: [usize; 5],
    memory: Memory,
    hooks: Hooks,
    input: [usize; 9],
    audio: [usize; 22],
    events: [usize; 4],
    world: [usize; 7],
    mod_dir: Utf8,
    actions_ext: [usize; 4],
    memory_ext: MemoryExt,
}

#[repr(C)]
pub struct Callbacks {
    size: u32,
    user: usize,
    tick: Option<unsafe extern "C" fn(usize, u32, f64, bool)>,
    overlay: usize,
    on_key: usize,
    on_mouse: usize,
    on_gamepad: usize,
    shutdown: Option<unsafe extern "C" fn(usize)>,
}

// Offsets counted from the header; a slip here would call the wrong service.
const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<Utf8>() == 16 && size_of::<Config>() == 14 * 8 && size_of::<Memory>() == 56 && size_of::<Hooks>() == 64);
    assert!(size_of::<MemoryExt>() == 56 && size_of::<Callbacks>() == 64);
    assert!(offset_of!(Host, title_base) == 8 && offset_of!(Host, mod_id) == 24 && offset_of!(Host, log) == 64);
    assert!(offset_of!(Host, config) == 96 && offset_of!(Host, natives) == 208 && offset_of!(Host, memory) == 248);
    assert!(offset_of!(Host, hooks) == 304 && offset_of!(Host, input) == 368);
};

// SAFETY: a table of PengVIn's, pinned until after `shutdown`; its services take any thread's call.
unsafe impl Send for Host {}
unsafe impl Sync for Host {}

static HOST: OnceLock<Host> = OnceLock::new();
/// While `pengvin_mod_entry` runs: nothing of the game does, and patches are staged.
static STAGING: AtomicBool = AtomicBool::new(false);
/// The game is closing: the mod's own thread ends.
pub static STOPPED: AtomicBool = AtomicBool::new(false);

pub fn host() -> Option<&'static Host> {
    HOST.get()
}

impl Host {
    pub fn read(&self, at: usize, out: &mut [u8]) -> bool {
        // SAFETY: a buffer of ours of that size; what cannot be read makes the call answer false.
        unsafe { (self.memory.read)(at, out.as_mut_ptr(), out.len()) }
    }

    pub fn write(&self, at: usize, bytes: &[u8]) -> bool {
        // SAFETY: as above, the other way round.
        unsafe { (self.memory.write)(at, bytes.as_ptr(), bytes.len()) }
    }

    /// Our code within reach of the game's image, executable.
    pub fn place(&self, code: &[u8]) -> Result<usize, String> {
        // SAFETY: PengVIn copies the bytes.
        match unsafe { (self.hooks.alloc_near_stub)(code.as_ptr(), code.len()) } {
            0 => Err(format!("PengVIn gave no place for {} bytes of code near the game", code.len())),
            at => Ok(at),
        }
    }

    pub fn write_patches(&self, patches: &[Patch]) -> Result<(), String> {
        for p in patches {
            // A new entry may be shorter than what was looked at.
            let n = p.new.len();
            let mut now = vec![0u8; p.expected.len()];
            if !self.read(p.at, &mut now) || now != p.expected || n == 0 || n > now.len() {
                return Err(format!("{}: the bytes at {:#x} are {now:02x?}, expected {:02x?}", p.what, p.at, p.expected));
            }
        }
        for p in patches {
            let (at, old, new) = (p.at, p.expected.as_ptr(), p.new.as_ptr());
            // SAFETY: bytes of ours; the places were just checked, and PengVIn checks them again.
            let done = unsafe {
                if STAGING.load(Relaxed) {
                    (self.hooks.stage_patch)(self.hooks.ctx, at, old, new, p.new.len())
                } else {
                    self.jump(p) || self.write_at_once(p)
                }
            };
            if !done {
                return Err(format!("{}: PengVIn did not take the change at {at:#x} (another mod may have it, such as one that changes the protagonist)", p.what));
            }
        }
        Ok(())
    }

    /// PengVIn does not stop the game's threads for a live write. One shorter than eight bytes goes with
    /// the bytes around it, eight within one line of the cache, so that none of them sees half of it.
    unsafe fn write_at_once(&self, p: &Patch) -> bool {
        let (mut at, mut old, mut new) = (p.at, p.expected[..p.new.len()].to_vec(), p.new.clone());
        let n = new.len();
        if n < 8 {
            let from = at.min((at & !63) + 56);
            let mut around = [0u8; 8];
            if at + n <= from + 8 && self.read(from, &mut around) && around[at - from..][..n] == old[..] {
                old = around.to_vec();
                around[at - from..][..n].copy_from_slice(&new);
                (at, new) = (from, around.to_vec());
            }
        }
        (self.memory_ext.patch_live)(self.memory_ext.ctx, at, old.as_ptr(), new.as_ptr(), new.len())
    }

    /// While the game runs a jump over an entry is PengVIn's own detour, written in one piece.
    unsafe fn jump(&self, p: &Patch) -> bool {
        if p.new.len() < 5 || p.new[0] != 0xE9 {
            return false;
        }
        let far = i32::from_le_bytes([p.new[1], p.new[2], p.new[3], p.new[4]]);
        let to = (p.at as i64 + 5 + i64::from(far)) as usize;
        let mut back = 0usize;
        (self.hooks.install_detour)(self.hooks.ctx, p.at, std::ptr::null(), 0, to, &mut back)
    }

    /// A line in PengVIn's own log of the mod.
    fn say(&self, line: &str) {
        // SAFETY: PengVIn copies the text.
        unsafe { (self.log)(self.ctx, 2, Utf8::of(line)) }
    }
}

/// The calling thread's number, from the system itself: any thread of the game's or ours has one.
#[cfg(not(windows))]
pub fn thread() -> u32 {
    let id: u64;
    // SAFETY: `gettid`, which only answers; the kernel changes rcx and r11.
    unsafe { std::arch::asm!("syscall", inlateout("rax") 186u64 => id, out("rcx") _, out("r11") _, options(nostack)) };
    id as u32
}

/// The page's switches: key, label, what it says, as in `menu/mandys-relove-reset.luau`.
const SWITCHES: [(Switch, &str, &str, &str); 5] = [
    (Switch::Names, "names", "Swap Names", "On: Mandy and Lucia change names in the game's texts and prompts. Off: the game's own names; only the looks change."),
    (Switch::MapLetter, "map_letter", "Mandy's M on the Map", "On: Mandy's M in place of Lucia's L. Off: Lucia's L stays."),
    (Switch::Fitness, "fitness", "Training Shows", "On: the game's exercise shows on Mandy's body as it does on Lucia's. Off: Mandy's body stays as it is."),
    (Switch::HairLock, "hair_lock", "Lock Hairstyle", "On: Mandy keeps the hairstyle and hair colour she has now. Hats, sleep, the story, the salon and the mirror do not change them. Off: the hairstyle of each outfit, as the game has it."),
    (Switch::AnimOwn, "anim_own", "Mandy's Animations", "On: Mandy stands, walks, runs and sneaks with her own animations. Off: she moves as Lucia."),
];
static IDS: [AtomicU32; 5] = [const { AtomicU32::new(0) }; 5];
/// Turned by the player and not taken yet: 0 no, 2 to off, 3 to on.
static TURNED: [AtomicU8; 5] = [const { AtomicU8::new(0) }; 5];
static HAIR: AtomicBool = AtomicBool::new(false);
static OUTFIT: AtomicBool = AtomicBool::new(false);
/// 0 nothing, 2 off, 3 on again.
static MOD: AtomicU8 = AtomicU8::new(0);

/// PengVIn calls these on the game's thread: only noted, and done by the mod's own (`taken`).
unsafe extern "C" fn turned(which: usize, _id: u32, on: bool) {
    if let Some(t) = TURNED.get(which) {
        t.store(2 | u8::from(on), Relaxed);
    }
}

unsafe extern "C" fn pressed(which: usize, _id: u32) {
    match which {
        0 => HAIR.store(true, Relaxed),
        1 => OUTFIT.store(true, Relaxed),
        _ => MOD.store(which as u8, Relaxed),
    }
}

/// What was pressed or turned since the last time, one switch at a time.
pub fn taken() -> Asked {
    let switch = SWITCHES.iter().zip(&TURNED).find_map(|(s, t)| match t.swap(0, Relaxed) {
        0 => None,
        v => Some((s.0, v & 1 != 0)),
    });
    Asked { hair: HAIR.swap(false, Relaxed), outfit: OUTFIT.swap(false, Relaxed), turn_mod: Some(MOD.swap(0, Relaxed)).filter(|m| *m != 0).map(|m| m == 3), switch }
}

/// The page follows the settings file when that is changed by hand.
pub fn show(on: [bool; 5]) {
    let Some(h) = host() else { return };
    for (i, on) in on.into_iter().enumerate() {
        let id = IDS[i].load(Relaxed);
        // Not one the player has just turned.
        if id != 0 && TURNED[i].load(Relaxed) == 0 {
            // SAFETY: a setting of ours. PengVIn does nothing when it is so already.
            unsafe {
                if (h.config.get_bool)(h.config.ctx, id) != on && LAST[i].swap(2 | u8::from(on), Relaxed) != 2 | u8::from(on) {
                    (h.config.set_bool)(h.config.ctx, id, on);
                }
            }
        }
    }
}
/// What the file said last, so that only a change of it moves the page.
static LAST: [AtomicU8; 5] = [const { AtomicU8::new(0) }; 5];

/// The settings on PengVIn's page, as the file has them; what PengVIn kept from before is taken.
unsafe fn page(h: &Host, now: [bool; 5]) {
    for (i, (_, key, label, says)) in SWITCHES.iter().enumerate() {
        let id = (h.config.register_bool)(h.config.ctx, Utf8::of(key), Utf8::of(label), Utf8::of(says), now[i], Some(turned), i);
        IDS[i].store(id, Relaxed);
        LAST[i].store(2 | u8::from(now[i]), Relaxed);
        if id == 0 {
            crate::log(&format!("menu: PengVIn did not take the switch {key}: it is in protagonist-swap.ini"));
        } else if (h.config.get_bool)(h.config.ctx, id) != now[i] {
            turned(i, id, !now[i]);
        }
    }
    for (i, (key, label, says)) in [
        ("reset_hair", "Reset Hair", "Mandy's own hair, brows and make-up again, in place of the salon's and the mirror's."),
        ("reset_outfit", "Reset Outfit", "Mandy's own outfit again, in place of the clothes she wears now."),
        ("mod_off", "Uninstall: Give Lucia Back", "Press this before you delete the mod. Then save, and load that save."),
        ("mod_on", "Turn the Mod On Again", "Mandy takes Lucia's place again from the next load."),
    ].into_iter().enumerate() {
        if (h.config.register_button)(h.config.ctx, Utf8::of(key), Utf8::of(label), Utf8::of(says), Some(pressed), i) == 0 {
            crate::log(&format!("menu: PengVIn did not take the button {key}"));
        }
    }
}

unsafe extern "C" fn tick(_user: usize, _frame: u32, _dt: f64, _player_ready: bool) {
    crate::every_frame();
    static TOLD: AtomicU32 = AtomicU32::new(0);
    let now = crate::removal::now();
    if TOLD.swap(now, Relaxed) != now {
        if let (Some(h), Some(words)) = (host(), crate::removal::words(now)) {
            (h.toast)(h.ctx, Utf8::of(words), crate::removal::seconds(now) * 1000);
        }
    }
}

unsafe extern "C" fn shutdown(_user: usize) {
    STOPPED.store(true, Relaxed);
}

/// `false` leaves the game as it is: PengVIn takes back whatever was staged.
///
/// # Safety
/// Called by PengVIn, with its table and an empty one of callbacks.
#[no_mangle]
pub unsafe extern "C" fn pengvin_mod_entry(host: *const c_void, callbacks: *mut Callbacks) -> bool {
    if host.is_null() || callbacks.is_null() || ((*callbacks).size as usize) < std::mem::size_of::<Callbacks>() {
        return false;
    }
    let (abi, size) = (*host.cast::<u32>(), *host.cast::<u32>().add(1) as usize);
    if abi != 1 || size < std::mem::size_of::<Host>() {
        return false;
    }
    let host = *host.cast::<Host>();
    // The settings, the log and what the mod learns: in the folder PengVIn keeps for the mod, which
    // an update of the mod leaves alone.
    let folder = PathBuf::from(host.data_dir.text());
    let _ = std::fs::create_dir_all(&folder);
    let _ = crate::SELF_PATH.set(folder.join("libmandys_relove.so"));
    if HOST.set(host).is_err() {
        return false;
    }
    let Some(h) = HOST.get() else { return false };
    crate::log_starts(&format!("by PengVIn, from {}", h.mod_dir.text()));
    if h.title_timestamp != crate::GAME_TIMESTAMP || h.title_image_size != crate::GAME_SIZE_OF_IMAGE {
        crate::log(&format!(
            "game version not supported: timestamp {:08X}, size {:X}; this build is for 1.0.2.1 (timestamp {:08X}, size {:X}): the mod stays off",
            h.title_timestamp, h.title_image_size, crate::GAME_TIMESTAMP, crate::GAME_SIZE_OF_IMAGE
        ));
        return false;
    }
    if let Some(line) = crate::settings::reload() {
        crate::log(&line);
    }
    let game = h.title_base;
    if !crate::wears::code_ready(game) {
        crate::log("the game's code is not as this build has it (another mod may have changed it): the mod stays off");
        return false;
    }
    STAGING.store(true, Relaxed);
    let placed = crate::place_hooks(game);
    STAGING.store(false, Relaxed);
    if !placed {
        return false;
    }
    page(h, crate::settings::switches());
    h.say(&format!("Mandy's ReLove: hooks placed; settings and protagonist-swap.log are in {}", folder.display()));
    (*callbacks).tick = Some(tick);
    (*callbacks).shutdown = Some(shutdown);
    std::thread::Builder::new().name("mandys-relove".into()).spawn(|| crate::keep_on()).is_ok()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::Mutex;

    #[cfg(not(windows))]
    mod own {
        extern "C" {
            pub fn mmap(at: usize, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> usize;
        }
        use std::os::unix::fs::FileExt;
        /// Our own memory by the system's file of it: what cannot be read fails.
        fn file() -> &'static std::fs::File {
            static F: std::sync::OnceLock<std::fs::File> = std::sync::OnceLock::new();
            F.get_or_init(|| std::fs::OpenOptions::new().read(true).write(true).open("/proc/self/mem").unwrap())
        }
        pub fn own_read(at: usize, out: &mut [u8]) -> bool {
            at >= 0x1_0000 && at < 1 << 47 && file().read_exact_at(out, at as u64).is_ok()
        }
        pub fn own_write(at: usize, bytes: &[u8]) -> bool {
            at >= 0x1_0000 && at < 1 << 47 && file().write_all_at(bytes, at as u64).is_ok()
        }
        pub fn rwx(near: usize, len: usize) -> usize {
            // SAFETY: fresh memory; the place is only a wish.
            let at = unsafe { mmap(near, len, 7, 0x22, -1, 0) };
            assert!(at != usize::MAX);
            at
        }
    }
    #[cfg(windows)]
    mod own {
        use windows_sys::Win32::System::Memory::*;
        pub fn own_read(at: usize, out: &mut [u8]) -> bool {
            crate::mem::bytes(at, out)
        }
        pub fn own_write(at: usize, bytes: &[u8]) -> bool {
            use windows_sys::Win32::System::{Diagnostics::Debug::WriteProcessMemory, Threading::GetCurrentProcess};
            let mut n = 0;
            unsafe { WriteProcessMemory(GetCurrentProcess(), at as _, bytes.as_ptr().cast(), bytes.len(), &mut n) != 0 && n == bytes.len() }
        }
        pub fn rwx(_near: usize, len: usize) -> usize {
            let at = unsafe { VirtualAlloc(std::ptr::null(), len, MEM_RESERVE | MEM_COMMIT, PAGE_EXECUTE_READWRITE) } as usize;
            assert!(at != 0);
            at
        }
    }
    pub use own::*;

    #[cfg(not(windows))]
    pub fn own_place(near: usize, code: &[u8]) -> usize {
        // Looked for downward and upward in steps until the system gives one within reach.
        for step in 1..0x700usize {
            for wish in [near.wrapping_sub(step << 20), near.wrapping_add(step << 20)] {
                let at = rwx(wish & !0xfff, code.len().next_multiple_of(0x1000));
                if (at as i64 - near as i64).abs() < 0x7000_0000 {
                    assert!(own_write(at, code));
                    return at;
                }
            }
        }
        panic!("no place near {near:#x}");
    }

    // A runner that is not there: it keeps what it is asked for, by PengVIn's rules.
    static IMAGE: AtomicU32 = AtomicU32::new(0);
    static BASE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static STUBS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    type Change = (usize, Vec<u8>, Vec<u8>);
    static STAGED: Mutex<Vec<Change>> = Mutex::new(Vec::new());
    static LIVE: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());
    static DETOURS: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());
    static SETTINGS: Mutex<Vec<(String, bool)>> = Mutex::new(Vec::new());

    unsafe fn slice<'a>(p: *const u8, n: usize) -> &'a [u8] {
        std::slice::from_raw_parts(p, n)
    }
    unsafe extern "C" fn log(_: usize, _: u8, t: Utf8) {
        println!("pengvin log: {}", t.text());
    }
    unsafe extern "C" fn toast(_: usize, _: Utf8, _: u32) {}
    unsafe extern "C" fn read(at: usize, out: *mut u8, n: usize) -> bool {
        own_read(at, std::slice::from_raw_parts_mut(out, n))
    }
    unsafe extern "C" fn write(at: usize, p: *const u8, n: usize) -> bool {
        own_write(at, slice(p, n))
    }
    unsafe extern "C" fn stage(_: usize, at: usize, old: *const u8, new: *const u8, n: usize) -> bool {
        let mut all = STAGED.lock().unwrap();
        let mut now = vec![0; n];
        let inside = at >= BASE.load(Relaxed) && at + n <= BASE.load(Relaxed) + IMAGE.load(Relaxed) as usize;
        let free = all.iter().all(|s| at + n <= s.0 || s.0 + s.1.len() <= at);
        if !inside || !free || n > 4096 || !own_read(at, &mut now) || now != slice(old, n) {
            return false;
        }
        all.push((at, slice(old, n).to_vec(), slice(new, n).to_vec()));
        true
    }
    unsafe extern "C" fn stub(p: *const u8, n: usize) -> usize {
        if n > 4096 {
            return 0;
        }
        let at = STUBS.fetch_add(n.next_multiple_of(16), Relaxed);
        assert!(own_write(at, slice(p, n)));
        at
    }
    unsafe extern "C" fn detour(_: usize, at: usize, _: *const u8, _: usize, to: usize, back: *mut usize) -> bool {
        let mut jump = vec![0xE9];
        jump.extend((to as i64 - at as i64 - 5).to_le_bytes()[..4].iter());
        *back = 1;
        DETOURS.lock().unwrap().push((at, to));
        own_write(at, &jump)
    }
    unsafe extern "C" fn live(_: usize, at: usize, old: *const u8, new: *const u8, n: usize) -> bool {
        let mut now = vec![0; n];
        LIVE.lock().unwrap().push((at, n));
        own_read(at, &mut now) && now == slice(old, n) && own_write(at, slice(new, n))
    }
    unsafe extern "C" fn reg_bool(_: usize, key: Utf8, _: Utf8, _: Utf8, on: bool, f: Option<OnBool>, _: usize) -> u32 {
        assert!(f.is_some());
        let mut all = SETTINGS.lock().unwrap();
        // One that PengVIn kept from an earlier run, other than the file has it.
        let key = key.text();
        let on = if key == "map_letter" { !on } else { on };
        all.push((key, on));
        all.len() as u32
    }
    unsafe extern "C" fn reg_button(_: usize, key: Utf8, _: Utf8, _: Utf8, f: Option<OnButton>, _: usize) -> u32 {
        assert!(f.is_some());
        let mut all = SETTINGS.lock().unwrap();
        all.push((key.text(), false));
        all.len() as u32
    }
    unsafe extern "C" fn get(_: usize, id: u32) -> bool {
        SETTINGS.lock().unwrap()[id as usize - 1].1
    }
    unsafe extern "C" fn set(_: usize, id: u32, on: bool) -> bool {
        SETTINGS.lock().unwrap()[id as usize - 1].1 = on;
        true
    }

    /// The game's file laid out in memory as its header says.
    fn mapped(exe: &[u8]) -> usize {
        let u16_at = |o: usize| u16::from_le_bytes([exe[o], exe[o + 1]]) as usize;
        let u32_at = |o: usize| u32::from_le_bytes(exe[o..o + 4].try_into().unwrap()) as usize;
        let pe = u32_at(0x3c);
        let size = u32_at(pe + 24 + 56);
        // The stubs right behind it.
        let base = rwx(0x1_4000_0000, size + 0x20_0000);
        STUBS.store(base + size + 0x1000, Relaxed);
        assert!(own_write(base, &exe[..u32_at(pe + 24 + 60)]));
        for i in 0..u16_at(pe + 6) {
            let s = pe + 24 + u16_at(pe + 20) + i * 40;
            let n = u32_at(s + 16).min(u32_at(s + 8));
            assert!(n == 0 || own_write(base + u32_at(s + 12), &exe[u32_at(s + 20)..u32_at(s + 20) + n]));
        }
        base
    }

    /// The whole start against the game's file, by a stand-in of PengVIn. By itself, for it leaves a
    /// runner behind: `GAME_EXE=... cargo test -- --ignored --exact pengvin::tests::the_start --nocapture`.
    #[test]
    #[ignore]
    fn the_start() {
        let exe = std::fs::read(std::env::var("GAME_EXE").expect("GAME_EXE")).unwrap();
        let base = mapped(&exe);
        BASE.store(base, Relaxed);
        IMAGE.store(crate::GAME_SIZE_OF_IMAGE, Relaxed);
        let folder = std::env::temp_dir().join(format!("relove-pengvin-{}", std::process::id()));
        let folder_text = folder.to_string_lossy().into_owned();
        let mut host: Host = unsafe { std::mem::MaybeUninit::<Host>::zeroed().assume_init_read_as(log, toast) };
        host.abi_version = 1;
        host.size = 1216;
        host.title_base = base;
        host.title_image_size = crate::GAME_SIZE_OF_IMAGE;
        host.title_timestamp = crate::GAME_TIMESTAMP;
        host.data_dir = Utf8::of(&folder_text);
        host.mod_dir = Utf8::of("the mod's folder");
        let mut back = Callbacks { size: 64, user: 0, tick: None, overlay: 0, on_key: 0, on_mouse: 0, on_gamepad: 0, shutdown: None };
        let host_at = (&host as *const Host).cast::<c_void>();
        // Another ABI, or a table too short: refused, nothing touched.
        for (abi, size) in [(2u32, 1216u32), (1, 700)] {
            let short = [abi, size];
            assert!(!unsafe { pengvin_mod_entry(short.as_ptr().cast(), &mut back) });
        }
        assert!(unsafe { pengvin_mod_entry(host_at, &mut back) }, "{}", std::fs::read_to_string(folder.join("protagonist-swap.log")).unwrap_or_default());
        assert!(back.tick.is_some() && back.shutdown.is_some());
        let staged = STAGED.lock().unwrap().clone();
        println!("{} changes staged", staged.len());
        // Nothing written before PengVIn does it.
        for (at, old, _) in &staged {
            let mut now = vec![0; old.len()];
            assert!(own_read(*at, &mut now) && now == *old);
        }
        for (at, _, new) in &staged {
            assert!(own_write(*at, new));
        }
        // The page: what PengVIn kept from before is taken over the file.
        std::thread::sleep(std::time::Duration::from_millis(700));
        assert_eq!(SETTINGS.lock().unwrap().iter().map(|s| s.0.as_str()).collect::<Vec<_>>(), ["names", "map_letter", "fitness", "hair_lock", "anim_own", "reset_hair", "reset_outfit", "mod_off", "mod_on"]);
        let page = SETTINGS.lock().unwrap()[1].1;
        assert_eq!(crate::settings::map_letter(), page);
        assert!(std::fs::read_to_string(folder.join("protagonist-swap.ini")).unwrap().contains(&format!("map_letter = {}", if page { "on" } else { "off" })));
        // While the game runs: Mandy is known as the lead (keys written, routines by detours), and back.
        LIVE.lock().unwrap().clear();
        let n = crate::known::lend(base, 0, crate::roster::MANDY).unwrap();
        println!("lent: {n} places, {} live, {} detours", LIVE.lock().unwrap().len(), DETOURS.lock().unwrap().len());
        assert_eq!(n, LIVE.lock().unwrap().len() + DETOURS.lock().unwrap().len());
        assert!(crate::known::give_back(base, 0).unwrap() > 0);
        // A short one, at every place of a line: in eight bytes at once where the line has them, and
        // nothing around it changes.
        let page = rwx(0, 0x1000);
        for off in 0..64 {
            let mut before = [0u8; 128];
            before.iter_mut().enumerate().for_each(|(i, b)| *b = i as u8);
            assert!(own_write(page, &before));
            LIVE.lock().unwrap().clear();
            let p = Patch { at: page + off, expected: before[off..off + 5].to_vec(), new: vec![0xE8, 0xF1, 0xF2, 0xF3, 0xF4], what: "a short one" };
            HOST.get().unwrap().write_patches(&[p]).unwrap();
            before[off..off + 5].copy_from_slice(&[0xE8, 0xF1, 0xF2, 0xF3, 0xF4]);
            let mut after = [0u8; 128];
            assert!(own_read(page, &mut after) && after == before, "{off}");
            let (at, n) = LIVE.lock().unwrap()[0];
            assert!(if off <= 59 { n == 8 && at / 64 == (at + 7) / 64 } else { n == 5 }, "{off}");
        }
        unsafe { (back.shutdown.unwrap())(0) };
        std::thread::sleep(std::time::Duration::from_millis(300));
        let log = std::fs::read_to_string(folder.join("protagonist-swap.log")).unwrap();
        println!("{log}");
        assert!(!log.contains("NOT"), "a hook was not placed");
        let _ = std::fs::remove_dir_all(&folder);
    }

    trait Filled {
        unsafe fn assume_init_read_as(self, log: unsafe extern "C" fn(usize, u8, Utf8), toast: unsafe extern "C" fn(usize, Utf8, u32)) -> Host;
    }
    impl Filled for std::mem::MaybeUninit<Host> {
        /// Every service filled in before it is a `Host`: none of its pointers may be null.
        unsafe fn assume_init_read_as(mut self, log: unsafe extern "C" fn(usize, u8, Utf8), toast: unsafe extern "C" fn(usize, Utf8, u32)) -> Host {
            let h = self.as_mut_ptr();
            std::ptr::addr_of_mut!((*h).log).write(log);
            std::ptr::addr_of_mut!((*h).toast).write(toast);
            std::ptr::addr_of_mut!((*h).config).write(Config { ctx: 1, register_bool: reg_bool, register_int: 0, register_float: 0, register_choice: 0, register_button: reg_button, get_bool: get, set_bool: set, others: [0; 6] });
            std::ptr::addr_of_mut!((*h).memory).write(Memory { read, write, is_readable: 0, find_pattern: 0, call_win64: 0, title_tls_block: 0, win32_tid: 0 });
            std::ptr::addr_of_mut!((*h).hooks).write(Hooks { ctx: 1, stage_patch: stage, stage_entry: 0, stage_call: 0, install_detour: detour, remove_detour: 0, trampoline_for: 0, alloc_near_stub: stub });
            std::ptr::addr_of_mut!((*h).memory_ext).write(MemoryExt { ctx: 1, run_guarded: 0, current_script_thread: 0, register_script_observer: 0, unregister_script_observer: 0, patch_live: live, output_size: 0 });
            self.assume_init()
        }
    }
}

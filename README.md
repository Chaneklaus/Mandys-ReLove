# Mandy's ReLove

A story-friendly GTA VI mod: Mandy takes Lucia's place, dressed for each scene.

> [!IMPORTANT]
> **READ THIS**
>
> **Mandy's ReLove is discontinued.** Having both mods seems to be causing some confusion, so from now on i will only continue with [ReCast](https://github.com/Chaneklaus/ReCast). Mandy is one of its characters, so you can keep playing as her there. Version 1.5.1 stays here, but it will not get any more updates or fixes.
>
> PS: Fairplayer, your comment was right after all lmao.

- Mandy's own face, body and facial animation, and her own way to stand, walk and run.
- The game's exercise shows on her body: muscle and weight.
- She talks to people, fights and dodges as Lucia does. The voice is still Lucia's: the mod does not change any audio.
- Hairstyles, hair colours, make-up, nails and tattoos from the salon, the mirror, the studio and the story show on Mandy.
- Mandy and Lucia change places: in the story, in their names, in the phone and on the map.
- The outfit each moment of the story calls for: work, formal, sleep, disguises and everyday clothes.
- Scene outfits change without showing the one before, in most cases.

It is based on [Mandy Love](https://github.com/Cosatal/Mandy-love) by Cosatal.

## DISCLAIMER

- This is a free, unofficial fan project. It is not affiliated with, endorsed by or sponsored by Rockstar Games or Take-Two Interactive. Grand Theft Auto and its characters belong to their owners.
- It contains no models, pictures or audio of the game. It has its own code, the numbers that identify pieces and places the game already has, and a few bytes used only to recognise the supported game version.
- It does not include, link to or help to obtain the game. You need your own copy.
- It is for the story mode only. It does not touch online play and gives no advantage over other players.
- The PowerShell scripts in `tools` are optional helpers from the original authors that generated parts of the source. They are not part of the compiled mod, and you do not need to run them.
- It is provided as it is, without warranty. Back up your saves and use it at your own risk.

If you own any of the material and have a concern, please open an issue.

## New in 1.5.1

- Fixed: with Training Shows off (`fitness = off`), Mandy could still look muscular if Lucia was trained. Now she keeps her own body. Thanks to alstarskyz for the report.

## New in 1.5.0

- Added: support for the Leonida Outfitters mod. The hairstyles, make-up, eyebrows, nails and tattoos you pick there now show on Mandy. Options you only look at in its menu no longer mix with what she wears.
- Added: weight changes now show on Mandy's body too. Thanks to SireRoxas for the idea.
- Added: a switch to keep Mandy's hairstyle, Lock Hairstyle, on the page Mandy's RL of VISE's menu. It is off by default. While it is on, she keeps the hairstyle and hair colour she had when you turned it on: hats, sleep, the story, the salon and the mirror do not change them. Loose hair can show through some hats.
- Added: a button to uninstall the mod, Uninstall: Give Lucia Back, on the same page. It gives Lucia her own body back when you load your save, saves the game by itself, and tells you when you can delete the mod. It also repairs saves where Lucia is invisible. See "Removing the mod". Thanks to youcia190 for asking.
- Fixed: Mandy's own tattoos could not be removed at the tattoo studio, they came back at once. They can now be removed like any other tattoo of the game.
- Fixed: some things picked at the salon or the mirror, such as nails and certain hairstyles and colours, did not show on Mandy. What you pick there now takes the place of her own; if you pick nothing, she looks as before.
- Fixed: with a sunburn, Mandy's torso and arms could have another skin tone than her face and legs, with a visible line at the hips. Thanks to ajookj2929-ctrl for the report.
- Fixed: the button for what Lucia and Jason do together, such as a hug or a kiss, could be missing while Lucia is Mandy. Thanks to momen for the report.
- Added: experimental support for Linux, with PengVIn. It is made from the same source. See "Install on Linux". Thanks to sjsvip25-oss for the request and to LouislordtoA9 for testing it.

## New in 1.4.1

- Fixed: a compatibility problem with other mods while Lucia is Mandy. Thanks to frankjsl1998 for the report.
- Fixed: dirt from a story scene could stay on Mandy after a shower or a change of clothes, even with the 1.4.0 repair. The save was cleaned, but not what she was wearing. Load your save once, then take a shower. Thanks to iRiddler for the report.

## New in 1.4.0

- Added: Mandy's own animations: standing, walking, running, stairs, heels, moods, wading and sneaking. The switch is Mandy's Animations, on the page Mandy's RL of VISE's menu. Each part, and one of 14 walks, can be set in `protagonist-swap.ini`. Her gestures are still Lucia's.
- Added: the game's exercise shows on Mandy's body as Lucia trains: abs, muscle and a firmer shape. Without training her body does not change. The switch is Training Shows, or `fitness = off` in the settings.
- Added: four more of Mandy's hairstyles in the salon and the mirror, with the game's names: "Curly Bun & Framing", "Straight Side Ponytail", "Wavy High Ponytail" and "Messy Ponytail & Bangs". They are free while Lucia is Mandy, count as long hair and can be chosen whatever hairstyle she wears.
- Added: Mandy's own make-up, "Mandy Default", in the salon and the mirror. The game's "No Makeup" has the same name while Lucia is Mandy.
- Fixed: Mandy's lipstick was missing with Lucia's clothes on. It gives way to make-up that has its own.
- Fixed: in some saves, a hairstyle could not be bought if the menu already marked it as applied. Thanks to nickolasdeluca for the fix.
- Fixed: clothes chosen at the wardrobe could go back to the ones before.
- Fixed: Mandy's skin could show through the waistband of trousers and shorts when she crouched or knelt.
- Fixed: dirt could stay on Mandy after a shower. Saves that already had the problem are repaired when they are loaded.
- Fixed: races and golf showed Lucia's picture. They use Mandy's photo from the phone.

## New in 1.3.5

- Added: two switches on the page Mandy's RL of VISE's menu, Swap Names and Mandy's M on the Map, to keep the game's own names and Lucia's L. They work without restarting the game. The pictures in the phone stay changed, as part of the looks. If you change the file by hand while the game is open, the switches show it after the next start.
- Added: three settings in `protagonist-swap.ini`, the same two and one more. `map_letter = off` keeps Lucia's L on the map. `names = off` keeps the game's own names. `ankle_monitor = off` hides the ankle monitor for the whole game.
- Fixed: Lucia's ankle monitor stayed on after the story had taken it off. It now follows the story, also in saves that already had the problem. Reset Outfit keeps it in the first chapter.
- Fixed: "Mandy Default" could show the picture of another hairstyle in the salon and the mirror. It now uses a picture the game already has, so it no longer needs VISE or the folder `mandys-relove`, which can be deleted.
- Fixed: in the salon, passing over "Mandy Default" could take away a hairstyle you had already chosen.
- Fixed: after removing the mod, Lucia could be invisible except for her eyes, teeth and clothes. See "Removing the mod".

## New in 1.3.3

- Added: Reset Hair and Reset Outfit, on the page Mandy's RL of VISE's menu. They give Mandy her own look back. Needs `mandys-relove-reset.luau` in VISE's `scripts` folder.
- Added: Mandy's own hairstyle, "Mandy Default", first in the lists of the salon and the mirror.
- Fixed: make-up picked at the salon or the mirror could stay hidden until another option was chosen.
- Fixed: after looking at about 48 outfits in a shop or the wardrobe, new clothes and make-up stopped working and Mandy went back to her first outfit until the next load. Thanks to tmntanno and Guanzhw for the fixes.

## New in 1.3.0

- Added: Mandy's M on the map. Lucia's markers now show the M instead of the L.
- Fixed: Lucia's portrait showing up instead of Mandy's when you hold right on the D-pad.

## New in 1.2.0

- Added: Mandy and Lucia change names in the game's texts, such as messages and objectives, in the language you play in.
- Added: Mandy and Lucia change contacts in the phone, with their names and pictures.
- Fixed: there are no longer two Mandys in the story. Where Mandy appears as herself, she is now shown as Lucia.
- Fixed: dodging when playing as Mandy.

## New in 1.1.0

- Added: support for hairstyles. The ones from the salon, the mirror and the story now show on Mandy, with their hair colours and make-up.
- Fixed: interactions when playing as Mandy. She can talk to people and fight again.

## What changed from Mandy Love

- Lucia is built from Mandy's model (`lucia_body = theirs`, on by default). `own` goes back to Lucia's model in Mandy's look. It applies at the next load.
- Outfits put on by cutscenes are looked up under Lucia's model. With Mandy's model the game did not find them and dropped the change.
- An outfit the game has already prepared correctly is left as it is. Where one has to be changed, it is made ahead of the scene when possible, so the one before does not show.
- Copies made for scenes wear what Lucia wears at that moment.
- Lucia's skin and hair are never left on Mandy. Mandy's own clothes are not mixed into Lucia's outfits.
- Builds with MinGW as well as MSVC.
- Mandy and Lucia change places (`swap_places = on`, on by default). `off` leaves the story, the names and the phone as the game has them.
- A change of `lucia` in the settings applies at the next load.
- Removed: the key that took her clothes off, and code for other characters and for patching outfit data in memory, which this build did not use. The mod no longer reads the keyboard.

## Tested with

Only one computer: the Xbox version 1.0.2.1, vodka 0.9.0 and VISE 0.9.10, with an NVIDIA card. On any other game version the mod finds that the code differs and stays off.

The Linux version was tried in the game by one user, LouislordtoA9, with PengVIn and an earlier build. The author cannot test it. Reports are welcome.

## Known limits

- A few small icons of the map can still show Lucia's L, such as the one on her car. The game has no small M for them.
- Spoken lines and their subtitles still say Lucia. Photos the game already has, such as those sent in messages, still show her.
- The small face on the mission card still shows Lucia. The game has no picture of Mandy in that style.
- In races and golf Mandy's picture is round, unlike the others.
- Her skin can still show at some point with a few very tight, low shorts.
- If something goes wrong with Mandy's model, `lucia_body = own` goes back to Lucia's model in Mandy's look, from the next load.

## Install

Back up your saves first. Then copy into the folder of VODKA:

- `mod/mandy-love.asi` into `plugins`.
- `menu/mandys-relove-reset.luau` into `scripts`. It is for the page Mandy's RL; the rest of the mod works without it.

In the download they are already in `plugins` and `scripts`: in the zip for Windows, or in the folder `Windows` of the zip with both systems. The settings are in `protagonist-swap.ini`, written beside it on the first run.

## Install on Linux

Experimental. It needs a PengVIn version with mod support (its Mods tab), and the Xbox version 1.0.2.1.

1. Back up your saves and close the game.
2. In the PengVIn Launcher, open the Mods tab and choose a mods folder, if you have none yet.
3. Copy the folder `mandys-relove` into that mods folder. It is in the zip for Linux, or in the folder `Linux` of the zip with both systems.
4. In the Mods tab, switch on Mandy's ReLove and start the game.

Do not use the files for Windows: PengVIn does not load `.asi` files. The switches and the two resets are in the game under Pause, Settings, PengVIn, Mods. The settings file and the log are in `.pengvin/data/mandys-relove/` inside the mods folder.

Do not use it together with another mod that changes Lucia into someone else.

## Removing the mod

Do not just delete the files: your saves have Mandy's body in them, and without the mod Lucia would be invisible. If that already happened, nothing is lost: put the mod back and follow these steps.

1. Back up your saves.
2. In the game, open VISE's menu, go to Extensions & Custom Menus > Mandy's RL and press **Uninstall: Give Lucia Back**. On Linux the button is on the mod's page in PengVIn's settings.
3. Save your game and load that save. If Lucia is already invisible, just load it.
4. Play as Lucia and wait, about half a minute. When she has her own body back the game saves by itself, in the autosave, and tells you "Saved. You can delete the mod now." If it cannot save, for example in a mission, it asks you to save by hand. If nothing happens in a minute, change her clothes at the wardrobe.
5. Do you have other saves you want to keep? **They still have Mandy's body, and without the mod Lucia is invisible in them.** Load each one, wait until Lucia is back and save it by hand too. Do the one you play last, because each of them replaces the autosave.
6. Close the game and delete the mod: `mandy-love.asi`, `protagonist-swap.ini`, `protagonist-swap.log` and `protagonist-swap-lucia-hair.txt` from the folder you put the mod in, and `mandys-relove-reset.luau` from `scripts`.

Changed your mind, or the mod does nothing after installing it again? Press **Turn the Mod On Again** and load your save. It takes the place of the uninstall button while the mod is off. On Linux both buttons are always there.

Without VISE's menu: close the game, set `mod = off` in `protagonist-swap.ini`, beside the mod, and go on from step 3. To check it, look in `protagonist-swap.log` for the last line with `removal:`. It must say that a save made after Lucia was back has ended.

Do not go by how she looks: with the mod there she looks right also when a save made then would not be clean. Her hairstyle and make-up can go back to Lucia's own. The mod changes no other file of the game, of VODKA or of VISE.

## Build

`cargo build --release --locked` (Rust; with the GNU toolchain, MinGW-w64 in the PATH). Rename `target/release/protagonist_swap.dll` to `mandy-love.asi`.

On Linux the same command makes `target/release/libprotagonist_swap.so`. Rename it to `libmandys_relove.so`, beside `mod/pengvin/mandys-relove/mod.toml`.

## Licence and credits

GPL-3.0-or-later, see `LICENSE`. You may use, change and share it, with the source and these credits kept.

- [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod) by Sweet-Victory: the mod this is based on.
- [Mandy Love](https://github.com/Cosatal/Mandy-love) by Cosatal: the Mandy-only version.
- **KLVS and Z-ROX**: the item tables in `src/zrox.rs`, see `NOTICE-Z-ROX.md`.
- [Modmee Character Editor](https://github.com/Modmee/modmee-character-editor): the way clothes are put on another character.
- Darner (TrustNo1 and contributors): the hooks in `src/hook.rs`.
- Menyoo DX12 (joeplenty): the character keys.
- PengVIn: the interface its mods use, which `src/pengvin.rs` follows.

Thanks for the reports, help and suggestions: Ashcrow0, StechnerX, LouislordtoA9, sandersonie-bit, SireRoxas, llamamanguysays, NavishCL, StaticalstarYT, hammadhtareen-arch, EndoStaticYT, minus10intelligence, tmntanno, Guanzhw, nickolasdeluca, mcmax92, manderson1356, Wesker, meisterinno, ghoeress, momen, gqsak, DrDrinks, Zansteria, frankjsl1998, iRiddler, ajookj2929-ctrl, youcia190 and sjsvip25-oss.

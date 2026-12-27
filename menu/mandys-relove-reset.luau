--!strict
-- Mandy's ReLove: "Reset Hair" and "Reset Outfit" (GitHub issue #5) on the mod's own page,
-- "Mandy's RL", of VISE's menu (F4 or Insert, Extensions & Custom Menus). Goes in VODKA's
-- `scripts` folder, beside VISE's `lib`. It only puts the page there: the mod
-- (plugins/mandy-love.asi) reads what is pressed from the file VISE's menu writes, and does it once,
-- only while the mod is on and Lucia is Mandy. Nothing is drawn: the page is VISE's own.
--
-- 1.3.5: two switches, for the settings `names` and `map_letter`. They work the same way. VISE's menu
-- takes a switch's state only the first time it sees it, and keeps its own from then on: so they are put
-- in once the mod says how the settings are, and never written again.
--
-- 1.4.0: two more switches, the same way: "Training Shows" (`fitness`) and "Mandy's Animations" (`anim_own`).
-- 1.5.0: one more, "Lock Hairstyle" (`hair_lock`), off unless it is turned on.
-- 1.5.0: a button at the end, to take the mod off a save or, once that was pressed, to turn it on again. What the player is told
-- after them comes from the mod and is shown in the game's own hint box.
-- The parts of the animations can be set in protagonist-swap.ini.

local MenuBridge = require("menu_bridge")

local bridge = MenuBridge.new()
local page = bridge:add_menu("mandys_relove", "Mandy's RL", "Mandy's ReLove: give Mandy her own look back, and choose what shows as hers.")
page:add_action(
    "reset_hair",
    "Reset Hair",
    "Mandy's own hair, brows and make-up again, in place of the salon's and the mirror's. A new visit to the salon or the mirror goes on her again."
)
page:add_action(
    "reset_outfit",
    "Reset Outfit",
    "Mandy's own outfit again, in place of the clothes she wears now. New clothes from the wardrobe or a shop, and the story's, go on her again."
)
bridge:sync(true)

-- Where the mod says how its settings are: "MNDY", at +16 the switches, at +20 the animations'.
local BOARD = 0x4D524C000000
local MARK = 0x59444E4D

-- The switches, as the mod has them (4: it says so, 1: names, 2: the letter, 8: her training shows, 16: her
-- hairstyle stays, 32: the mod is off, or will be from the next load). A
-- mod without them says 0.
local switches = false
-- The animations' (64: the mod says so, 1: on).
local anim_switches = false

-- Only one of the two is on the page: what can be done now.
type Button = { id: string, label: string, says: string }
local TAKE_OFF: Button = {
    id = "mod_off",
    label = "Uninstall: Give Lucia Back",
    says = "Press this before you delete the mod. Then save, and load that save.",
}
local TURN_ON: Button = {
    id = "mod_on",
    label = "Turn the Mod On Again",
    says = "Mandy takes Lucia's place again from the next load.",
}
local mod_button: string? = nil

-- VISE's library has nothing to take an item off a page: it is taken out of the page's own list.
local function show_button(button: Button)
    if mod_button == button.id then
        return
    end
    local own = page :: any
    if mod_button ~= nil then
        for i, item in ipairs(own._items) do
            if item.id == mod_button then
                table.remove(own._items, i)
                break
            end
        end
        own._items_by_id[mod_button] = nil
    end
    mod_button = button.id
    page:add_action(button.id, button.label, button.says)
end

-- What the mod tells (at +32: the number of the notice, and over it how many were told).
local NOTICES: { [number]: string } = {
    [1] = "Save your game, then load that save.",
    [2] = "Lucia is coming back. Please wait...",
    [3] = "Lucia is back. Save your game now.",
    [4] = "The mod is on again. Load your save.",
    [5] = "Could not write protagonist-swap.ini.",
    [6] = "Saved. You can delete the mod now.",
    [7] = "Lucia is back. Save, then delete the mod.",
}
-- Seconds on the screen: the first two only say what comes next.
local SHORT: { [number]: number } = { [1] = 5, [2] = 5 }
local told = 0
local wait = 0
local hint = 0

local function text(words: string): buffer
    local b = buffer.create(#words + 1)
    buffer.writestring(b, 0, words)
    return b
end

-- Tried once a second until the game takes it.
local function tell(now: number, dt: number)
    if now == told then
        return
    end
    wait -= dt
    if wait > 0 then
        return
    end
    wait = 1
    local words = NOTICES[bit32.band(now, 0xFF)]
    if words == nil then
        told = now
        return
    end
    local native = (vise :: any).native
    if not native.available() then
        return
    end
    if hint ~= 0 then
        pcall(native.call, "HUD::_CLEAR_MESSAGE_REQUEST", "i32,i32->", 7, hint)
        hint = 0
    end
    local ok, id = pcall(native.call, "VISE::_SHOW_HINT", "buf,buf,f32,u32,u32,u32,u32->i32", text("Mandy's ReLove"), text(words), SHORT[bit32.band(now, 0xFF)] or 15, 0, 0, 0, 0)
    if ok and type(id) == "number" and id ~= 0 then
        hint = id
        told = now
    end
end

local function read_board(dt: number)
    local ok, said = pcall((vise :: any).memory.read, BOARD, 36)
    if not ok or said == nil or buffer.readu32(said, 0) ~= MARK then
        return
    end
    local on = buffer.readu32(said, 16)
    if not switches and bit32.btest(on, 4) then
        switches = true
        page:add_toggle(
            "names",
            "Swap Names",
            "On: Mandy and Lucia change names in the game's texts and prompts. Off: the game's own names; only the looks change. Needs swap_places = on in the settings.",
            bit32.btest(on, 1)
        )
        page:add_toggle(
            "map_letter",
            "Mandy's M on the Map",
            "On: Mandy's M in place of Lucia's L. Off: Lucia's L stays. Needs swap_places = on in the settings.",
            bit32.btest(on, 2)
        )
        page:add_toggle(
            "fitness",
            "Training Shows",
            "On: the game's exercise shows on Mandy's body as it does on Lucia's: abs, muscle and a firmer shape as Lucia trains. Off: Mandy's body stays as it is.",
            bit32.btest(on, 8)
        )
        page:add_toggle(
            "hair_lock",
            "Lock Hairstyle",
            "On: Mandy keeps the hairstyle and hair colour she has now. Hats, sleep, the story, the salon and the mirror do not change them. Off: the hairstyle of each outfit, as the game has it.",
            bit32.btest(on, 16)
        )
    end
    local anim = buffer.readu32(said, 20)
    if not anim_switches and bit32.btest(anim, 64) then
        anim_switches = true
        page:add_toggle(
            "anim_own",
            "Mandy's Animations",
            "On: Mandy stands, walks, runs and sneaks with her own animations. Off: she moves as Lucia.",
            bit32.btest(anim, 1)
        )
    end
    if switches and anim_switches then
        show_button(if bit32.btest(on, 32) then TURN_ON else TAKE_OFF)
    end
    tell(buffer.readu32(said, 32), dt)
end

vise.on_tick(function(dt: number)
    -- Put in again until VISE's menu has it (it may not be there yet at the start).
    read_board(dt)
    bridge:sync()
end)

//! The one story character this build offers: Mandy (cs_mandy), in place of Lucia. Cut down from
//! the full list written by tools\gen-roster.ps1 from the `peds` list of Menyoo DX12 3.1.0's
//! names.json (joeplenty/menyoo-dx12, MIT licence).

pub const MANDY: u64 = 0x9546_0bfd_b390_7738;

#[rustfmt::skip]
pub const ALL: &[(&str, &str, u64)] = &[
    ("mandy", "Mandy", MANDY),
];

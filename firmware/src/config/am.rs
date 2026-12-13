
use crate::times::{EMPTY, Phrase, TimeMode};

use super::default::DefaultMode;

/*
ITxISxHA LFxTENxx
AxQUARTE Rxxxxxxx
TWENTYxF IVExxxxx
HAPPYxxx BIRTHDAY
xxxxxANN IVERSARY
xTOxPAST MORGANxx
xxxxxxAN DxADRIAN
THREExxx TWOxxONE

xxSEVENx xxEIGHTx
FOURxxTW ELVEFIVE
xxSIXxxx NINExxxx
ELEVENxx xxxTENxx
xxxxxxxx xxOCLOCK
INxTHExM ORNINGxx
AFTERNOO NEVENING
xxATxMID NIGHTxxx
*/

pub struct AdrianMorgan {}

impl AdrianMorgan {
    const _HAPPY: Phrase = [[0, 0, 0, 0b11111000, 0, 0, 0, 0], EMPTY, EMPTY, EMPTY];
    const _BIRTHDAY: Phrase = [EMPTY, [0, 0, 0, 0b11111111, 0, 0, 0, 0], EMPTY, EMPTY];
    const _ANNIVERSARY: Phrase = [
        [0, 0, 0, 0, 0b00000111, 0, 0, 0],
        [0, 0, 0, 0, 0b11111111, 0, 0, 0],
        EMPTY,
        EMPTY,
    ];
    const _MORGAN: Phrase = [EMPTY, [0, 0, 0, 0, 0, 0b11111100, 0, 0], EMPTY, EMPTY];
    const _AND: Phrase = [
        [0, 0, 0, 0, 0, 0, 0b00000011, 0],
        [0, 0, 0, 0, 0, 0, 0b10000000, 0],
        EMPTY,
        EMPTY,
    ];
    const _ADRIAN: Phrase = [EMPTY, [0, 0, 0, 0, 0, 0, 0b00111111, 0], EMPTY, EMPTY];
}

impl TimeMode for AdrianMorgan {
    /// Same face and time logic as `DefaultMode` for now. Moving this mode to its own
    /// layout file (with HAPPY, BIRTHDAY, …) is tracked in PROGRESS.md.
    fn get_time_arrays(&self, hour: u32, minutes: u32) -> Phrase {
        DefaultMode {}.get_time_arrays(hour, minutes)
    }
}

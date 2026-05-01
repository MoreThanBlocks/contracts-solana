mod admin;
mod boxes_instant;
mod competitions;

pub use admin::*;
pub use boxes_instant::*;
pub use competitions::*;

pub const BUY_BOX_INSTANT_OPCODE: u32 = 0xa6730ef1;
pub const BUY_COMPETITION_TICKET_OPCODE: u32 = 0xa6730ef2;

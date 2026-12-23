use soroban_sdk::{contracttype, Address, Vec};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    NextId,
    Case(u64),
}

/// Provider share of the escrow, in percent.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Share {
    Zero = 0,
    TwentyFive = 25,
    Fifty = 50,
    SeventyFive = 75,
    Hundred = 100,
}

impl Share {
    pub fn as_u32(self) -> u32 {
        match self {
            Share::Zero => 0,
            Share::TwentyFive => 25,
            Share::Fifty => 50,
            Share::SeventyFive => 75,
            Share::Hundred => 100,
        }
    }
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Status {
    /// Config stored; waiting for both parties to approve.
    Draft = 1,
    /// Both parties approved. Judges may accept and vote.
    Ready = 2,
    /// At least one vote in; not yet two matching.
    Voting = 3,
    /// Outcome locked (two matching votes, settlement, or fallback).
    Final = 4,
    /// TW resolve_dispute succeeded.
    Executed = 5,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Case {
    pub id: u64,
    pub escrow: Address,
    pub payer: Address,
    pub provider: Address,
    pub judges: Vec<Address>,
    pub allowed: Vec<Share>,
    pub deadline: u32,
    pub fallback: Share,
    pub payer_ok: bool,
    pub provider_ok: bool,
    pub accepted: Vec<Address>,
    pub votes: Vec<Vote>,
    pub status: Status,
    pub outcome: Option<Share>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vote {
    pub judge: Address,
    pub share: Share,
}

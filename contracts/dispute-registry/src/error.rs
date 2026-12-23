use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    NotInitialized = 1,
    Unauthorized = 2,
    DisputeNotFound = 3,
    InvalidState = 4,
    PayerEqualsProvider = 5,
    InvalidPanel = 6,
    DuplicateJudge = 7,
    JudgeIsParty = 8,
    ShareNotAllowed = 9,
    NotParty = 10,
    AlreadyApproved = 11,
    NotJudge = 12,
    SeatNotAccepted = 13,
    AlreadyVoted = 14,
    VotingClosed = 15,
    DeadlinePassed = 16,
    DeadlineNotReached = 17,
    AlreadyFinal = 18,
    /// Cross-contract `resolve_dispute` on TW V1 is the Week 1 gate.
    EscrowInvokeNotWired = 19,
    FallbackNotInAllowed = 20,
}

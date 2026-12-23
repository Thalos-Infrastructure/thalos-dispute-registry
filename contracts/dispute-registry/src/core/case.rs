use soroban_sdk::{Address, Env, Vec};

use crate::error::Error;
use crate::storage::types::{Case, DataKey, Share, Status, Vote};

pub fn next_id(env: &Env) -> u64 {
    let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(1);
    env.storage().instance().set(&DataKey::NextId, &(id + 1));
    id
}

pub fn load(env: &Env, id: u64) -> Result<Case, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Case(id))
        .ok_or(Error::DisputeNotFound)
}

pub fn save(env: &Env, case: &Case) {
    env.storage()
        .persistent()
        .set(&DataKey::Case(case.id), case);
}

pub fn share_allowed(allowed: &Vec<Share>, share: Share) -> bool {
    for s in allowed.iter() {
        if s == share {
            return true;
        }
    }
    false
}

pub fn is_judge(judges: &Vec<Address>, who: &Address) -> bool {
    for j in judges.iter() {
        if j == *who {
            return true;
        }
    }
    false
}

pub fn accepted(case: &Case, who: &Address) -> bool {
    for a in case.accepted.iter() {
        if a == *who {
            return true;
        }
    }
    false
}

pub fn has_voted(case: &Case, who: &Address) -> bool {
    for v in case.votes.iter() {
        if v.judge == *who {
            return true;
        }
    }
    false
}

pub fn two_match(case: &Case) -> Option<Share> {
    let n = case.votes.len();
    if n < 2 {
        return None;
    }
    for i in 0..n {
        let a = case.votes.get(i).unwrap();
        let mut count = 0u32;
        for j in 0..n {
            let b = case.votes.get(j).unwrap();
            if a.share == b.share {
                count += 1;
            }
        }
        if count >= 2 {
            return Some(a.share);
        }
    }
    None
}

pub fn configure(
    env: &Env,
    escrow: Address,
    payer: Address,
    provider: Address,
    judges: Vec<Address>,
    allowed: Vec<Share>,
    deadline: u32,
    fallback: Share,
) -> Result<u64, Error> {
    if payer == provider {
        return Err(Error::PayerEqualsProvider);
    }
    if judges.len() != 3 || allowed.len() == 0 {
        return Err(Error::InvalidPanel);
    }
    for i in 0..judges.len() {
        let a = judges.get(i).unwrap();
        if a == payer || a == provider {
            return Err(Error::JudgeIsParty);
        }
        for j in 0..i {
            if a == judges.get(j).unwrap() {
                return Err(Error::DuplicateJudge);
            }
        }
    }
    if !share_allowed(&allowed, fallback) {
        return Err(Error::FallbackNotInAllowed);
    }
    if deadline <= env.ledger().sequence() {
        return Err(Error::DeadlinePassed);
    }

    let id = next_id(env);
    let case = Case {
        id,
        escrow,
        payer,
        provider,
        judges,
        allowed,
        deadline,
        fallback,
        payer_ok: false,
        provider_ok: false,
        accepted: Vec::new(env),
        votes: Vec::new(env),
        status: Status::Draft,
        outcome: None,
    };
    save(env, &case);
    Ok(id)
}

pub fn approve(env: &Env, id: u64, who: Address) -> Result<Case, Error> {
    who.require_auth();
    let mut case = load(env, id)?;
    if case.status != Status::Draft {
        return Err(Error::InvalidState);
    }
    if who == case.payer {
        if case.payer_ok {
            return Err(Error::AlreadyApproved);
        }
        case.payer_ok = true;
    } else if who == case.provider {
        if case.provider_ok {
            return Err(Error::AlreadyApproved);
        }
        case.provider_ok = true;
    } else {
        return Err(Error::NotParty);
    }
    if case.payer_ok && case.provider_ok {
        case.status = Status::Ready;
    }
    save(env, &case);
    Ok(case)
}

pub fn accept_seat(env: &Env, id: u64, judge: Address) -> Result<Case, Error> {
    judge.require_auth();
    let mut case = load(env, id)?;
    if case.status != Status::Ready && case.status != Status::Voting {
        return Err(Error::InvalidState);
    }
    if !is_judge(&case.judges, &judge) {
        return Err(Error::NotJudge);
    }
    if accepted(&case, &judge) {
        return Ok(case);
    }
    case.accepted.push_back(judge);
    save(env, &case);
    Ok(case)
}

pub fn vote(env: &Env, id: u64, judge: Address, share: Share) -> Result<Case, Error> {
    judge.require_auth();
    let mut case = load(env, id)?;
    if case.status == Status::Final || case.status == Status::Executed {
        return Err(Error::VotingClosed);
    }
    if case.status != Status::Ready && case.status != Status::Voting {
        return Err(Error::InvalidState);
    }
    if env.ledger().sequence() >= case.deadline {
        return Err(Error::DeadlinePassed);
    }
    if !is_judge(&case.judges, &judge) {
        return Err(Error::NotJudge);
    }
    if !accepted(&case, &judge) {
        return Err(Error::SeatNotAccepted);
    }
    if has_voted(&case, &judge) {
        return Err(Error::AlreadyVoted);
    }
    if !share_allowed(&case.allowed, share) {
        return Err(Error::ShareNotAllowed);
    }
    case.votes.push_back(Vote { judge, share });
    case.status = Status::Voting;
    if let Some(outcome) = two_match(&case) {
        case.outcome = Some(outcome);
        case.status = Status::Final;
    }
    save(env, &case);
    Ok(case)
}

pub fn settle(env: &Env, id: u64, share: Share) -> Result<Case, Error> {
    let mut case = load(env, id)?;
    case.payer.require_auth();
    case.provider.require_auth();
    if case.status == Status::Final || case.status == Status::Executed {
        return Err(Error::AlreadyFinal);
    }
    if env.ledger().sequence() >= case.deadline {
        return Err(Error::DeadlinePassed);
    }
    if !share_allowed(&case.allowed, share) {
        return Err(Error::ShareNotAllowed);
    }
    case.outcome = Some(share);
    case.status = Status::Final;
    save(env, &case);
    Ok(case)
}

pub fn apply_fallback(env: &Env, id: u64) -> Result<Case, Error> {
    let mut case = load(env, id)?;
    if case.status == Status::Final || case.status == Status::Executed {
        return Err(Error::AlreadyFinal);
    }
    if env.ledger().sequence() < case.deadline {
        return Err(Error::DeadlineNotReached);
    }
    if case.status != Status::Ready && case.status != Status::Voting && case.status != Status::Draft
    {
        return Err(Error::InvalidState);
    }
    case.outcome = Some(case.fallback);
    case.status = Status::Final;
    save(env, &case);
    Ok(case)
}

/// Locks the outcome. Cross-contract TW `resolve_dispute` is the Week 1 gate.
pub fn execute(env: &Env, id: u64) -> Result<Case, Error> {
    let case = load(env, id)?;
    if case.status != Status::Final || case.outcome.is_none() {
        return Err(Error::InvalidState);
    }
    let _ = env;
    Err(Error::EscrowInvokeNotWired)
}

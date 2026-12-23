use soroban_sdk::{contract, contractimpl, Address, Env, Vec};

use crate::core::case as logic;
use crate::error::Error;
use crate::storage::types::{Case, Share};

#[contract]
pub struct DisputeRegistryContract;

#[contractimpl]
impl DisputeRegistryContract {
    /// No admin. This `C…` is meant to be the TW V1 `disputeResolver`.
    pub fn __constructor(_env: Env) {}

    pub fn configure(
        env: Env,
        escrow: Address,
        payer: Address,
        provider: Address,
        judges: Vec<Address>,
        allowed: Vec<Share>,
        deadline: u32,
        fallback: Share,
    ) -> Result<u64, Error> {
        logic::configure(
            &env, escrow, payer, provider, judges, allowed, deadline, fallback,
        )
    }

    pub fn approve(env: Env, id: u64, who: Address) -> Result<Case, Error> {
        logic::approve(&env, id, who)
    }

    pub fn accept_seat(env: Env, id: u64, judge: Address) -> Result<Case, Error> {
        logic::accept_seat(&env, id, judge)
    }

    pub fn vote(env: Env, id: u64, judge: Address, share: Share) -> Result<Case, Error> {
        logic::vote(&env, id, judge, share)
    }

    pub fn settle(env: Env, id: u64, share: Share) -> Result<Case, Error> {
        logic::settle(&env, id, share)
    }

    pub fn apply_fallback(env: Env, id: u64) -> Result<Case, Error> {
        logic::apply_fallback(&env, id)
    }

    pub fn execute(env: Env, id: u64) -> Result<Case, Error> {
        logic::execute(&env, id)
    }

    pub fn get_case(env: Env, id: u64) -> Result<Case, Error> {
        logic::load(&env, id)
    }
}

#![cfg(test)]

use crate::{
    storage::types::Status, DisputeRegistryContract, DisputeRegistryContractClient, Error, Share,
};
use soroban_sdk::{testutils::Address as _, vec, Address, Env};

fn client(env: &Env) -> DisputeRegistryContractClient<'_> {
    env.mock_all_auths();
    let id = env.register(DisputeRegistryContract, ());
    DisputeRegistryContractClient::new(env, &id)
}

fn panel(env: &Env) -> (Address, Address, Address, Address, Address) {
    (
        Address::generate(env),
        Address::generate(env),
        Address::generate(env),
        Address::generate(env),
        Address::generate(env),
    )
}

fn open_ready(env: &Env, c: &DisputeRegistryContractClient<'_>) -> (u64, Address, Address, Address) {
    let (escrow, payer, provider, j1, j2) = panel(env);
    let j3 = Address::generate(env);
    let judges = vec![env, j1.clone(), j2.clone(), j3.clone()];
    let allowed = vec![
        env,
        Share::Zero,
        Share::Fifty,
        Share::Hundred,
    ];
    let deadline = env.ledger().sequence() + 100;
    let id = c.configure(
        &escrow,
        &payer,
        &provider,
        &judges,
        &allowed,
        &deadline,
        &Share::Fifty,
    );
    c.approve(&id, &payer);
    c.approve(&id, &provider);
    (id, j1, j2, j3)
}

#[test]
fn two_matching_votes_finalize() {
    let env = Env::default();
    let c = client(&env);
    let (id, j1, j2, j3) = open_ready(&env, &c);
    c.accept_seat(&id, &j1);
    c.accept_seat(&id, &j2);
    c.accept_seat(&id, &j3);
    c.vote(&id, &j1, &Share::Hundred);
    let case = c.vote(&id, &j2, &Share::Hundred);
    assert_eq!(case.status, Status::Final);
    assert_eq!(case.outcome, Some(Share::Hundred));
}

#[test]
fn stranger_cannot_vote() {
    let env = Env::default();
    let c = client(&env);
    let (id, j1, _, _) = open_ready(&env, &c);
    c.accept_seat(&id, &j1);
    let stranger = Address::generate(&env);
    let err = c.try_vote(&id, &stranger, &Share::Fifty).unwrap_err().unwrap();
    assert_eq!(err, Error::NotJudge);
}

#[test]
fn duplicate_vote_rejected() {
    let env = Env::default();
    let c = client(&env);
    let (id, j1, j2, _) = open_ready(&env, &c);
    c.accept_seat(&id, &j1);
    c.accept_seat(&id, &j2);
    c.vote(&id, &j1, &Share::Fifty);
    let err = c.try_vote(&id, &j1, &Share::Hundred).unwrap_err().unwrap();
    assert_eq!(err, Error::AlreadyVoted);
}

#[test]
fn execute_waits_for_tw_gate() {
    let env = Env::default();
    let c = client(&env);
    let (id, j1, j2, _) = open_ready(&env, &c);
    c.accept_seat(&id, &j1);
    c.accept_seat(&id, &j2);
    c.vote(&id, &j1, &Share::Fifty);
    c.vote(&id, &j2, &Share::Fifty);
    let err = c.try_execute(&id).unwrap_err().unwrap();
    assert_eq!(err, Error::EscrowInvokeNotWired);
}

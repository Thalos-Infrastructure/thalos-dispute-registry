use soroban_sdk::{symbol_short, Env, Symbol};

pub fn topic_configured() -> Symbol {
    symbol_short!("config")
}

pub fn topic_final() -> Symbol {
    symbol_short!("final")
}

pub fn ping(env: &Env, topic: Symbol) {
    env.events().publish((topic,), ());
}

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, symbol_short};

#[contracttype]
#[derive(Clone)]
pub enum EscrowStatus {
    Open,
    Released,
    Refunded,
    Disputed,
}

#[contracttype]
#[derive(Clone)]
pub struct EscrowDeal {
    pub payer: Address,
    pub payee: Address,
    pub arbiter: Address,
    pub amount: i128,
    pub status: EscrowStatus,
}

#[contracttype]
#[derive(Clone)]
pub enum EscrowKey {
    Deal(u64),
    NextId,
}

#[contract]
pub struct Escrow;

#[contractimpl]
impl Escrow {
    pub fn open(env: Env, payer: Address, payee: Address, arbiter: Address, amount: i128) -> u64 {
        payer.require_auth();
        let id: u64 = env.storage().instance().get(&EscrowKey::NextId).unwrap_or(1);
        let deal = EscrowDeal {
            payer: payer.clone(),
            payee,
            arbiter,
            amount,
            status: EscrowStatus::Open,
        };
        env.storage().persistent().set(&EscrowKey::Deal(id), &deal);
        env.storage().instance().set(&EscrowKey::NextId, &(id + 1));
        env.events().publish((symbol_short!("escrow"), symbol_short!("open")), (id, payer, amount));
        id
    }

    pub fn release(env: Env, id: u64) {
        let mut deal: EscrowDeal = env.storage().persistent().get(&EscrowKey::Deal(id)).unwrap();
        deal.payer.require_auth();
        deal.status = EscrowStatus::Released;
        env.storage().persistent().set(&EscrowKey::Deal(id), &deal);
        env.events().publish((symbol_short!("escrow"), symbol_short!("release")), id);
    }

    pub fn refund(env: Env, id: u64) {
        let mut deal: EscrowDeal = env.storage().persistent().get(&EscrowKey::Deal(id)).unwrap();
        deal.arbiter.require_auth();
        deal.status = EscrowStatus::Refunded;
        env.storage().persistent().set(&EscrowKey::Deal(id), &deal);
        env.events().publish((symbol_short!("escrow"), symbol_short!("refund")), id);
    }

    pub fn dispute(env: Env, id: u64, who: Address) {
        who.require_auth();
        let mut deal: EscrowDeal = env.storage().persistent().get(&EscrowKey::Deal(id)).unwrap();
        assert!(who == deal.payer || who == deal.payee, "not a party");
        deal.status = EscrowStatus::Disputed;
        env.storage().persistent().set(&EscrowKey::Deal(id), &deal);
        env.events().publish((symbol_short!("escrow"), symbol_short!("dispute")), id);
    }

    pub fn get(env: Env, id: u64) -> EscrowDeal {
        env.storage().persistent().get(&EscrowKey::Deal(id)).unwrap()
    }
}

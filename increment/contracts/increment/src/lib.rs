#![no_std]
use soroban_sdk::{contract, contractimpl,Symbol,symbol_short,Env, log};

#[contract]
pub struct IncrementContract;

const COUNTER_KEY:Symbol = symbol_short!("COUNTER");

#[contractimpl]
impl IncrementContract {
   
    pub fn increment(env: Env)-> u32{
       let count = env.storage().instance().get(&COUNTER_KEY).unwrap_or(0);
       let count   = count + 1;
       log!(&env, "Counter: {} ",count);
       
       env.storage().instance().set(&COUNTER_KEY, &count);
       env.storage().instance().extend_ttl(50, 60);
       
       count
    }

    pub fn get_count(env: Env)-> u32{
         let count = env.storage().instance().get(&COUNTER_KEY).unwrap_or(0);
     count
  }
}

mod test;

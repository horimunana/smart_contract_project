#![cfg(test)]

// use super::*;
use crate::{IncrementContract, IncrementContractClient};
use soroban_sdk::{ Env,log };

#[test]
fn test() {
    let env = Env::default();
    let contract_id = env.register(IncrementContract, ());
    let client = IncrementContractClient::new(&env, &contract_id);
    let counter = client.increment(); 
    let counter1 = client.increment(); 
    log!(&env,"log value", client.get_count(), counter);
    assert_eq!(counter, 1);           
    assert_eq!(counter1, 2);                  
}

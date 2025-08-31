use std::collections::HashMap;

pub fn check_token_addr(addr: &str, is_sol: bool) -> bool {
    if is_sol {
        addr.len() > 31 && addr.len() < 45
    } else {
        addr.len() == 42
            && &addr[..2] == "0x"
            && addr[2..].chars().all(|char| char.is_ascii_hexdigit())
    }
}

pub fn check_coingecko_id(id: &str) -> bool {
    !id.is_empty()
}

pub fn check_twitter_username(username: &str) -> (bool, String) {
    let stripped_username = username.replace("@", "").replace(" ", "");
    if !username.is_empty() && stripped_username.len() > 3 && stripped_username.len() < 16 {
        (true, stripped_username)
    } else {
        (false, stripped_username)
    }
}

pub fn convert_string_to_chain_id(blockchain: &str) -> u32 {
    let mut map: HashMap<&str, u32> = HashMap::new();
    map.insert("base", 8453);
    map.insert("ethereum", 1);
    map.insert("bsc", 56);
    map.insert("avalanche", 43114);
    map.insert("optimism", 10);
    map.insert("arbitrum", 42161);
    map.insert("solana", 0);

    *map.get(blockchain).unwrap()
}

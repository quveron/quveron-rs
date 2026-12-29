use quveron_rs::{address, emission};

fn main() {
    // Demo with a public test phrase. Never type a real phrase into source code.
    let phrase = format!("{}art", "abandon ".repeat(23));
    let key = address::public_key_from_phrase(&phrase, "").expect("test phrase");
    println!("Test address : {}", address::address_from_public_key(&key));
    println!("First reward : {:.8} QVO", emission::block_reward(1) as f64 / emission::COIN as f64);
}

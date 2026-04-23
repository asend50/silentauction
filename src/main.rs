/*
By: <Asen Doiron>
Date: 2026-04-23
Program Details: <The purpose of this program is to allow the user to enter 3 names and 3 bids, then print which person is the winner based on the highest bid>
*/
use std::io;

fn main() {
    let mut name1 = String::new();
    println!("Place Your First Name:");
    io::stdin().read_line(&mut name1).expect("");

    let mut bid1 = String::new();
    println!("Place Your First Bid:");
    io::stdin().read_line(&mut bid1).expect("");

    let mut name2 = String::new();
    println!("Place Your Second Name:");
    io::stdin().read_line(&mut name2).expect("");

    let mut bid2 = String::new();
    println!("Place Your Second Bid:");
    io::stdin().read_line(&mut bid2).expect("");

    let mut name3 = String::new();
    println!("Place Your Third Name:");
    io::stdin().read_line(&mut name3).expect("");

    let mut bid3 = String::new();
    println!("Place Your Third Bid:");
    io::stdin().read_line(&mut bid3).expect("");

    if bid1 > bid2 && bid1 > bid3 {
        println!("{}", name1);
    } else if bid2 > bid1 && bid2 > bid3 {
        println!("{}", name2);
    } else if bid3 > bid1 && bid3 > bid2 {
        println!("{}", name3);
    } else if bid1 == bid2 || bid1 == bid3 {
        println!("{}", name1);
    } else if bid2 == bid1 || bid2 == bid3 {
        println!("{}", name2);
    } else if bid3 == bid1 || bid3 == bid2 {
        println!("{}", name3);
    }
}

use std::{hash::Hash, io}; 
use rand::Rng;
use std::collections::HashMap; 

fn min(x:i32, y:i32) -> i32 {
    if x>y {
        y 
    } else {
        x
    }
}

fn main() {
    println!("Select the length (3~9)"); 
    let mut line : String = String::new(); 
    io::stdin().read_line(&mut line).expect("read line error"); 
    let mut n:usize = line.trim().parse().expect("not a integer"); 
    println!("{}",n); 
    if n<3 || n>9 {
        panic!("number should be between 3~9"); 
    }
    let mut rng = rand::thread_rng(); 
    let mut src : Vec<i32> = Vec::<i32>::new(); 
    for i in 0..n {
        src.push(rng.gen_range(0..10)); 
    }
    println!("{:?}",src); 

    let mut attempt = 1; 

    loop {
        println!("\n\n+---------------------------------+"); 
        println!("{}th try",attempt); 
        println!("Try to guess. Press q to quit"); 
        let mut line : String = String::new(); 
        io::stdin().read_line(&mut line).expect("read line error"); 
        let gg = line.trim().split_whitespace().collect::<Vec<_>>(); 
        if gg.len() as i32 != 1 {
            println!("only press q or number"); continue; 
        } 
        if gg[0]=="q" {
            break; 
        } 
        let guess = gg[0]; 
        if guess.chars().count() == n && guess.chars().all(|c| c.to_digit(10).is_some()) {
            let guess_vec : Vec<i32> = guess.chars().map(|c| c.to_digit(10).unwrap() as i32).collect::<Vec<i32>>(); 
            let mut src_map = HashMap::new(); 
            let mut guess_map = HashMap::new(); 
            let mut strike = 0; 
            for i in 0..n {
                if guess_vec[i] == src[i] {
                    strike += 1; 
                } else {
                    let sc = src_map.entry(src[i]).or_insert(0); 
                    *sc += 1; 
                    let gc = guess_map.entry(guess_vec[i]).or_insert(0); 
                    *gc += 1; 
                }
            }
            let mut ball = 0; 
            for (k,v) in &src_map {
                ball += min(src_map[k],*guess_map.get(k).unwrap_or_else(|| &0));  
            }
            println!("{} strike {} ball !", strike, ball); 
            if strike == n {
                println!("game finished!"); break; 
            }
            attempt += 1; 
        } else {
            println!("INVALID INPUT"); 
        }

    }
}
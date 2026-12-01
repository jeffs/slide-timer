#![doc = include_str!("../README.md")]

use std::{
    io::{self, Write},
    mem, time,
};

fn units(d: &str) -> String {
    d.chars()
        .skip(d.chars().count() - 2)
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join("")
}

fn strip_fractional_part(d: &str) -> String {
    match d.split_once('.') {
        None => format!("{d:>11}"),
        Some((n, _)) => format!("{n:>9}{}", units(d)),
    }
}

fn format(d: time::Duration) -> String {
    strip_fractional_part(&format!("{d:?}"))
}

fn main() {
    let mut i = 0;
    let mut print = |s| {
        print!("{i:9} {s} ");
        io::stdout().flush().unwrap();
        i += 1;
    };

    let mut t0 = time::Instant::now();
    let mut tt = time::Duration::new(0, 0); // total time
    let mut prompt = || {
        let t = time::Instant::now();
        let d = t - mem::replace(&mut t0, t);
        tt += d;
        print(format(d));
    };

    prompt();
    io::stdin().lines().for_each(|_| prompt());
    println!();
    prompt();
    println!("\n{:>9}:{}", "total", format(tt));
}

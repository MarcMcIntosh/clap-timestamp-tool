use std::{fmt::Debug, time::{Duration, SystemTime}};
use chrono::{TimeDelta, prelude::*};
use clap::{Parser};


#[derive(Parser, Debug)]
#[command(version, about = "This tool adds a number of seconds to add to the current time")]
struct Args {
    #[arg(short, long, default_value_t=0)]
    seconds: i64,
}

fn main() {
    let cli = Args::parse();

    let seconds = TimeDelta::new(cli.seconds, 0);
    let now = Utc::now();

    let result = seconds.map(|s| now.checked_add_signed(s));

    match result {
        None | Some(None) => eprint!("Error with time: {:?} + {:?}", now, seconds),
        Some(Some(time)) => println!("{}", time.naive_local())
        
    }
}

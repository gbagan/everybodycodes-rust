use std::path::Path;
use std::env::args;
use std::fs::{create_dir, read_to_string};
use std::sync::Arc;
use std::time::{Duration, Instant};
use ansi_term::Color::{Red, Yellow, Green};
use reqwest::blocking::Client;
use reqwest::cookie::Jar;
use aoc::*;

struct Solution {
    year: String,
    quest: String,
    func1: fn(&String) -> (String, Duration),
    func2: fn(&String) -> (String, Duration),
    func3: fn(&String) -> (String, Duration),
}

macro_rules! solution {
    ($year:tt, $quest:tt) => {{
        let year = stringify!($year).strip_prefix("year").unwrap().to_string(); 
        let quest = stringify!($quest).strip_prefix("quest").unwrap().to_string();
        let func1 = |input: &String| {
            let instant = Instant::now();
            let p1 = $year::$quest::part1(input);
            let elapsed = instant.elapsed();
            (p1.to_string(), elapsed)
        };

        let func2 = |input: &String| {
            let instant = Instant::now();
            let p2 = $year::$quest::part2(input);
            let elapsed = instant.elapsed();
            (p2.to_string(), elapsed)
        };
        let func3 = |input: &String| {
            let instant = Instant::now();
            let p3 = $year::$quest::part3(input);
            let elapsed = instant.elapsed();
            (p3.to_string(), elapsed)
        };

        Solution { year, quest, func1, func2, func3 }
    }};
}


fn main() {
    let (command, arg_year, arg_day) = (args().nth(1), args().nth(2), args().nth(3));
    match command.as_deref() {
        Some("solve") => solve(arg_year, arg_day, Cmd::Solve),
        Some("time") => solve(arg_year, arg_day, Cmd::Time),
        Some("slowest") => solve(arg_year, arg_day, Cmd::Slowest),
        //Some("markdown") => markdown(arg_year.unwrap()),
        Some("download") => download(&arg_year, &arg_day),
        _ => println!("Invalid command."),
    }
}

#[derive(PartialEq, Eq)]
enum Cmd { Time, Solve, Slowest }


fn solve(arg_year: Option<String>, arg_quest: Option<String>, cmd: Cmd) {
    let solutions = solutions();

    //let mut durations = Vec::new();

    //let mut solved = 0;
    //let mut duration = Duration::ZERO;

    for Solution { year, quest, func1, func2, func3 } in &solutions {
        if arg_year.as_ref().map(|x| x != year).unwrap_or(false)
            || arg_quest.as_ref().map(|x| x != quest).unwrap_or(false) {
            continue
        }
        
        let path1 = Path::new("inputs").join(year).join(format!("{quest}_1"));
        let path2 = Path::new("inputs").join(year).join(format!("{quest}_2"));
        let path3 = Path::new("inputs").join(year).join(format!("{quest}_3"));

        let paths = [path1, path2, path3];
        let funcs = [func1, func2, func3];

        if cmd == Cmd::Solve {
            println!("{year} Quest {quest}.");
        }
        for (part, (path, func)) in paths.iter().zip(funcs).enumerate() {
            if let Ok(data) = read_to_string(&path) {
                let (result, mut elapsed) = func(&data);
                //let microseconds1 = elapsed1.as_micros();
                //let microseconds2 = elapsed1.as_micros();
                if cmd == Cmd::Solve {
                    println!("    Part {}: {result}", part+1);
                } else {
                    let microseconds = elapsed.as_micros();
                    let mut elapsed_vec = Vec::new();
                    let iterations = if microseconds < 5000 {100} else {20};
                    for _ in 0..iterations {
                        let data = data.clone();
                        elapsed_vec.push(func(&data).1);
                    }
                    elapsed = *elapsed_vec.select_nth_unstable(iterations/2-1).1;
                    let microseconds = elapsed.as_micros();
                    let nanoseconds = elapsed.as_nanos();
                    let text = if microseconds <= 5 {
                        format!("{nanoseconds} ns")
                    } else {
                        format!("{microseconds} μs")
                    };
                    let text =
                        if microseconds < 1000 {
                            Green.paint(text)
                        } else if microseconds < 100_000 {
                            Yellow.bold().paint(text)
                        } else {
                            Red.bold().paint(text)
                        };
                    println!("{year} Quest {quest} part {} in {text}, median over {iterations} iterations.", part + 1);
                }
            }
        }
    }

    //println!("Solved: {solved}");
    match cmd {
        Cmd::Solve => {},
        Cmd::Time => panic!("not implemented"), //println!("Duration: {} μs", duration.as_micros()),
        Cmd::Slowest => panic!("not implemented"),
        /*
            durations.sort_unstable_by_key(|p| p.0);
            for (i, &(elapsed, year, day)) in durations.iter().rev().take(10).enumerate() {
                println!("{}: {}ms year {} day {} {}%", i+1, elapsed.as_millis(), year, day,
                    elapsed.as_micros() * 100 / duration.as_micros()
                );
            }
        }
        */
    }
}

fn download(arg_year: &Option<String>, arg_day: &Option<String>) {
    let home = std::env::var("HOME").unwrap();
    let cookie_file = format!("{}/.adventofcode.session", home);
    let jar = Arc::new(Jar::default());
    let session = std::fs::read_to_string(cookie_file).expect("failed to read ~/.adventofcode.session");
    let url = reqwest::Url::parse("https://adventofcode.com").expect("parse failed");
    jar.add_cookie_str(&format!("session={}", session.trim()), &url);
    let client = Client::builder()
        .cookie_provider(jar.clone())
        .build().expect("http client creation failed");

    let years_and_days = match (arg_year, arg_day) {
        (Some(year), Some(day)) => vec!((year.to_string(), day.to_string())),
        _ => solutions().iter().map(|sol| (sol.year.clone(), sol.quest.clone())).collect()
    };
    for (year, day) in years_and_days {
        let day2 = day.trim_start_matches("0");
        println!("Downloading year {year} day {day2}");
        let dir_path = Path::new("inputs").join(&year);
        let _ = create_dir(dir_path);
        let url = format!("https://adventofcode.com/{year}/day/{day2}/input");
        let response = client.get(url).send().expect("Request to adventofcode failed");
        let status = response.status().as_u16();
        let body = response.text().unwrap();
        if status != 200 {
            println!("Request failed: {body}");
            return; 
        }
        let input_path = format!("inputs/{year}/{day}");
        std::fs::write(&input_path, body).expect("Failed to write input file");
        println!("Input saved to {}", input_path);
    }
}

fn solutions() -> Vec<Solution> {
    vec![
        solution!(year2026, quest01),
        solution!(year2026, quest02),
        solution!(year2026, quest03),
    ]
}
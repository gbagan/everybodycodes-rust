use std::path::Path;
use std::env::args;
use std::fs::{File, read_to_string};
use std::io::Read;
use std::time::{Duration, Instant};
use ansi_term::Color::{Red, Yellow, Green};
use serde_json::Value;
use aes::Aes256;
use cbc::Decryptor;
use cbc::cipher::block_padding::Pkcs7;
use cbc::cipher::{BlockModeDecrypt, KeyIvInit};
use aoc::*;
use zip::ZipArchive;

type SolutionFunc = fn(&String) -> (String, Duration);

struct Solution {
    year: String,
    quest: String,
    func1: SolutionFunc,
    func2: SolutionFunc,
    func3: SolutionFunc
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
        Some("markdown") => markdown(arg_year.unwrap()),
        Some("download") => download(&arg_year, &arg_day),
        Some("test100") => test100(&arg_year, &arg_day),
        _ => println!("Invalid command."),
    
    }
}

#[derive(PartialEq, Eq)]
enum Cmd { Time, Solve, Slowest }


fn solve(arg_year: Option<String>, arg_quest: Option<String>, cmd: Cmd) {
    let solutions = solutions();

    //let mut durations = Vec::new();

    //let mut solved = 0;
    let mut duration = Duration::ZERO;

    for Solution { year, quest, func1, func2, func3 } in &solutions {
        if arg_year.as_ref().map(|x| x != year).unwrap_or(false)
            || arg_quest.as_ref().map(|x| x != quest).unwrap_or(false) {
            continue
        }
        
        let path1 = Path::new("input").join(year).join(quest).join("1");
        let path2 = Path::new("input").join(year).join(quest).join("2");
        let path3 = Path::new("input").join(year).join(quest).join("3");

        let paths = [path1, path2, path3];
        let funcs = [func1, func2, func3];

        if cmd == Cmd::Solve {
            println!("{year} Quest {quest}.");
        }
        for (part, (path, func)) in paths.iter().zip(funcs).enumerate() {
            if let Ok(data) = read_to_string(path) {
                let (result, mut elapsed) = func(&data);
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
                    duration += elapsed;
                }
            }
        }
    }

    //println!("Solved: {solved}");
    match cmd {
        Cmd::Solve => {},
        Cmd::Time => println!("Duration: {} μs", duration.as_micros()),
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

fn request(cookie: &str, url: &str, field: &str) -> Result<String, String> {
    let mut response = ureq::get(url)
        .header("Cookie", format!("everybody-codes={cookie}"))
        // .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| format!("HTTP request failed for URL \"{url}\": {e}"))?;
    let body = response.body_mut().read_to_string().map_err(|e| format!("Unable to read response from \"{url}\": {e}"))?;
    let json: Value = serde_json::from_str(&body).map_err(|e| format!("Invalid JSON from \"{url}\": {e}"))?;
    match json.get(field) {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(Value::Null) | None => Err(format!("Field \"{field}\" missing from JSON response")),
        Some(other) => Ok(other.to_string()),
    }
}

fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    let hex = hex.trim();
    if hex.len() % 2 != 0 || !hex.is_ascii() {
        return Err("Invalid hex encoded data".to_string());
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|e| format!("Invalid hex encoded data: {e}")))
        .collect()
}

pub fn download_notes(cookie: &str, event: &str, quest: &str, part: &str) -> Result<String, String> {
    let url = "https://api.everybody.codes/user/me";
    let seed = request(cookie, url, "seed")
        .map_err(|e| format!("{e}. The session cookie is probably expired or invalid, log in again and update ~/everybodycodes.session"))?;
    if seed == "0" {
        return Err("Invalid seed parameter. Check that session cookie is valid".to_string());
    }

    let url = format!("https://everybody.codes/assets/{event}/{quest}/input/{seed}.json");
    let encrypted = request(cookie, &url, part)
        .map_err(|e| format!("Unable to read encrypted data ({e}). Check that event, quest and part are correct"))?;
    let key = request(cookie, &format!("https://api.everybody.codes/event/{event}/quest/{quest}"), &format!("key{part}"))
        .map_err(|e| format!("Unable to read decryption key ({e}). Check that previous parts are solved"))?;

    let key = key.as_bytes();
    if key.len() != 32 {
        return Err(format!("Unexpected decryption key length {}", key.len()));
    }
    let data = decode_hex(&encrypted)?;
    let decrypted = Decryptor::<Aes256>::new_from_slices(key, &key[..16])
        .map_err(|e| format!("Invalid key: {e}"))?
        .decrypt_padded_vec::<Pkcs7>(&data)
        .map_err(|e| format!("Unable to decrypt notes: {e}"))?;
    String::from_utf8(decrypted).map_err(|e| format!("Decrypted notes are not valid UTF-8: {e}"))
}

pub fn download_to(cookie: &str, year: &str, quest: &str, part: &str, path: &Path) -> Result<String, String> {
    let notes = download_notes(cookie, year, quest, part)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Unable to create \"{}\": {e}", parent.display()))?;
    }
    std::fs::write(path, &notes).map_err(|e| format!("Unable to write \"{}\": {e}", path.display()))?;
    Ok(notes)
}


fn download(arg_year: &Option<String>, arg_quest: &Option<String>) {
    let home = std::env::var("HOME").unwrap();
    let cookie_file = format!("{}/.everybodycodes.session", home);

    let session = std::fs::read_to_string(cookie_file)
        .expect("failed to read ~/.everybodycodes.session");
    let session = session.trim();

    let years_and_quests = match (arg_year, arg_quest) {
        (Some(year), Some(day)) => vec![(year.to_string(), day.to_string())],
        _ => solutions()
            .iter()
            .map(|sol| (sol.year.clone(), sol.quest.clone()))
            .collect(),
    };

    for (year, quest) in years_and_quests {
        let quest2 = quest.trim_start_matches("0");

        println!("Downloading year {year} quest {quest2}");

        for part in ["1", "2", "3"] {
            let path = Path::new("input").join(&year).join(&quest).join(part);
            if let Err(e) = download_to(session, &year, quest2, part, &path) {
                println!("{e}");
                return;
            }
            println!("Input saved to {}", path.display());
        }
       
    }
}

fn markdown(arg_year: String) {
    let solutions = solutions();

    let mut duration = Duration::ZERO;

    println!("| Quest  | Source | Part 1 | Part 2 | Part 3 |");
    println!("|:--------:|:--------:|:------:|:--------:|:-----:|");

    for Solution { year, quest, func1, func2, func3 } in &solutions {
        if arg_year.as_str() != year {
            continue
        }
        
        let times: Vec<_> = ["1", "2", "3"].into_iter().zip([func1, func2, func3]).map(|(part, func)| {
            let path = Path::new("input").join(year).join(quest).join(part);
            let Ok(data) = read_to_string(&path) else { return "0".to_string() };
            let (_, elapsed) = func(&data);
            let microseconds = elapsed.as_micros();
            let mut elapsed_vec = Vec::new();
            let iterations = if microseconds < 10000 {1000} else {20};
            for _ in 0..iterations {
                let data = data.clone();
                elapsed_vec.push(func(&data).1);
            }
            let elapsed = *elapsed_vec.select_nth_unstable(iterations/2-1).1;

            duration += elapsed;
            let microseconds = elapsed.as_micros();
            let nanoseconds = elapsed.as_nanos();
            let milliseconds = elapsed.as_millis();

            if microseconds <= 5 {
                format!("{nanoseconds} ns")
            } else if milliseconds >= 3 {
                format!("🔴**{milliseconds} ms**")
            } else if milliseconds >= 1 {
                format!("🟠 {microseconds} μs")
            } else {
                format!("{microseconds} μs")
            }
        }).collect();

        let time1 = &times[0];
        let time2 = &times[1];
        let time3 = &times[2];

        let quest2 = quest.trim_start_matches("0");
        println!("| [{quest2}](https://everybody.codes/event/{year}/quests/{quest2}) | [source](https://github.com/gbagan/everybodycodes-rust/blob/main/src/year{year}/quest{quest}.rs) | {time1} | {time2} | {time3} |");
        
    }
    // println!(" | Total |     | {} μs | | | |", duration.as_micros());
}

fn test100(arg_year: &Option<String>, arg_quest: &Option<String>) {
    let solutions = solutions();
    for Solution { year, quest, func1, func2, func3 } in &solutions {
        if arg_year.as_ref().map(|x| x != year).unwrap_or(false)
            || arg_quest.as_ref().map(|x| x != quest).unwrap_or(false) {
            continue
        }
        if let Err(s) = test_file(year, quest, [func1, func2, func3]) {
            println!("{year} quest {quest}: {s}");
        } else {
            println!("{year} quest {quest}: {}", Green.paint("Success"));
        }
    }
}

fn test_file(year: &String, quest: &String, funcs: [&SolutionFunc; 3]) -> Result<(), String> {
    let path = &Path::new("input").join(year).join(format!("{quest}.zip"));
    let file = File::open(path).map_err(|_| format!("Cannot open {}", path.display()))?;
    let mut archive = ZipArchive::new(file).map_err(|_| format!("Cannot unzip {}", path.display()))?;
    let results = {
        let mut json_data = Vec::new();
        let mut entry = archive.by_name("answers.json").map_err(|_| "Cannot read answer.json from zip file")?;
        entry.read_to_end(&mut json_data).unwrap();
        let json: Value = serde_json::from_slice(&json_data).map_err(|_| "Invalid JSON")?;
        let mut results = [Vec::new(), Vec::new(), Vec::new()];
        for (i, part) in ["p1", "p2", "p3"].into_iter().enumerate() {
            let Some(Value::Object(obj)) = json.get(part) else {
                return Err(format!("Invalid JSON file: missing object {part}"));
            };
            for j in 1..=100 {
                let Some(Value::String(result)) =  obj.get(&j.to_string()) else {
                    return Err(format!("Invalid JSON file: missing object {part}.{j}"));
                };
                results[i].push(result.clone());
            }
        }
        results
    };

    for (i, part) in ["1", "2", "3"].into_iter().enumerate() {
        let mut errors = Vec::new();
        for j in 1..=100 {
            let mut input = Vec::new();
            let name = format!("input/{part}/{j}");
            let mut entry = archive.by_name(&name)
                .map_err(|_| format!("Cannot read {name} from zip file"))?;
            entry.read_to_end(&mut input).unwrap();
            let input = String::from_utf8(input)
                .map_err(|_| format!("{name} is not a valid UTF8 file"))?;
            let expected = &results[i][j-1];
            let actual = &funcs[i](&input).0;
            if actual != expected {
                //println!("Input {j} actual {actual} expected {expected}");
                errors.push((j, actual.clone(), expected));
            }
        }
        if let Some((i, actual, expected)) = errors.first() {
            return Err(format!("Part {part}: {}/100 tests passed. Input {i}: expected {expected} actual {actual}", 100 - errors.len()));
        }

    }

    Ok(())
}



fn solutions() -> Vec<Solution> {
    vec![
        solution!(year2024, quest01),
        solution!(year2024, quest02),
        solution!(year2024, quest03),
        solution!(year2024, quest04),
        solution!(year2024, quest05),
        solution!(year2024, quest06),
        solution!(year2024, quest07),
        solution!(year2024, quest08),
        solution!(year2024, quest09),

        solution!(year2026, quest01),
        solution!(year2026, quest02),
        solution!(year2026, quest03),
        solution!(year2026, quest04),
        solution!(year2026, quest05),
        solution!(year2026, quest06),
        solution!(year2026, quest07),
        solution!(year2026, quest08),
        solution!(year2026, quest09),
        solution!(year2026, quest10),
        solution!(year2026, quest11),
        solution!(year2026, quest12),
        solution!(year2026, quest13),
        solution!(year2026, quest14),
        solution!(year2026, quest15),
        solution!(year2026, quest16),
        solution!(year2026, quest17),
        solution!(year2026, quest18),
        solution!(year2026, quest19),
        solution!(year2026, quest20),
    ]
}
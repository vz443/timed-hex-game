use std::io::{self, Write};
use std::time::{Duration, Instant};
use std::sync::mpsc;
use std::thread;
use rand::Rng;

#[derive(Debug)]
struct GameSettings {
    game_mode: GameMode,
    time_limit: u32,
    num_questions: u32,
}

#[derive(Debug, Clone, Copy)]
enum GameMode {
    HexToBinaryHex,
    HexToBinaryDec,
    BinaryHexToHex,
    BinaryDecToHex,
    HexToDecimal,
}

#[derive(Debug)]
struct GameResult {
    correct: u32,
    total: u32,
    time_elapsed: u32,
}

fn main() {
    loop {
        print_main_menu();
        
        match get_game_mode() {
            Some(mode) => {
                let time_limit = get_time_limit();
                let num_questions = get_num_questions();
                
                let settings = GameSettings {
                    game_mode: mode,
                    time_limit,
                    num_questions,
                };
                
                run_game(settings);
            }
            None => {
                println!("\nGoodbye!");
                break;
            }
        }
        
        println!("\nPress Enter to continue...");
        let _ = io::stdin().read_line(&mut String::new());
    }
}

fn print_main_menu() {
    println!("\n=====================================");
    println!("         TIMED HEX GAME");
    println!("=====================================");
    println!();
    println!("  Select a game mode:");
    println!("  1. Hex -> Binary (Hex output)");
    println!("  2. Hex -> Binary (Decimal output)");
    println!("  3. Binary -> Hex");
    println!("  4. Decimal -> Hex");
    println!("  5. Hex -> Decimal");
    println!();
    println!("  (x to exit)");
    print!("\n  Choice: ");
    io::stdout().flush().unwrap();
}

fn get_game_mode() -> Option<GameMode> {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    
    match input.trim() {
        "1" => Some(GameMode::HexToBinaryHex),
        "2" => Some(GameMode::HexToBinaryDec),
        "3" => Some(GameMode::BinaryHexToHex),
        "4" => Some(GameMode::BinaryDecToHex),
        "5" => Some(GameMode::HexToDecimal),
        "x" | "X" => None,
        _ => {
            println!("  [INVALID] Invalid choice. Please enter 1-5 or x to exit.");
            get_game_mode()
        }
    }
}

fn get_time_limit() -> u32 {
    loop {
        print!("\n  Time limit (seconds): ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        
        match input.trim().parse::<u32>() {
            Ok(time) if time > 0 => return time,
            Ok(_) => println!("  [INVALID] Time limit must be greater than 0"),
            Err(_) => println!("  [INVALID] Please enter a valid number"),
        }
    }
}

fn get_num_questions() -> u32 {
    loop {
        print!("  Number of questions: ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        
        match input.trim().parse::<u32>() {
            Ok(num) if num > 0 => return num,
            Ok(_) => println!("  [INVALID] Number of questions must be greater than 0"),
            Err(_) => println!("  [INVALID] Please enter a valid number"),
        }
    }
}

fn run_game(settings: GameSettings) {
    println!("\n=====================================");
    println!("       GAME STARTING...");
    println!("=====================================");
    println!();
    
    let mode_name = match settings.game_mode {
        GameMode::HexToBinaryHex => "Hex -> Binary (Hex output)",
        GameMode::HexToBinaryDec => "Hex -> Binary (Decimal output)",
        GameMode::BinaryHexToHex => "Binary -> Hex",
        GameMode::BinaryDecToHex => "Decimal -> Hex",
        GameMode::HexToDecimal => "Hex -> Decimal",
    };
    
    println!("  Mode: {}", mode_name);
    println!("  Questions: {}", settings.num_questions);
    println!("  Time limit: {} seconds", settings.time_limit);
    println!();
    
    let result = match settings.game_mode {
        GameMode::HexToBinaryHex => play_hex_to_binary_hex(settings),
        GameMode::HexToBinaryDec => play_hex_to_binary_dec(settings),
        GameMode::BinaryHexToHex => play_binary_to_hex(settings),
        GameMode::BinaryDecToHex => play_decimal_to_hex(settings),
        GameMode::HexToDecimal => play_hex_to_decimal(settings),
    };
    
    print_game_results(result);
}

fn print_game_results(result: GameResult) {
    println!("\n=====================================");
    println!("         GAME OVER");
    println!("=====================================");
    println!();
    println!("  Score: {}/{}", result.correct, result.total);
    println!("  Time: {} seconds", result.time_elapsed);
    println!("  Percentage: {:.1}%", (result.correct as f32 / result.total as f32) * 100.0);
    println!();
}

fn get_remaining_time(start_time: Instant, time_limit: u32) -> u32 {
    time_limit.saturating_sub(start_time.elapsed().as_secs() as u32)
}

fn read_input_with_countdown(prompt: &str, remaining_time: u32) -> Option<String> {
    println!("  [Time: {}s]              ", remaining_time);
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        io::stdin().read_line(&mut line).ok();
        let _ = tx.send(line);
    });

    for seconds_passed in 0..remaining_time {
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(input) => return Some(input),
            Err(mpsc::RecvTimeoutError::Disconnected) => return None,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let seconds_left = remaining_time - seconds_passed - 1;
                print!("\x1b[s\x1b[A\r\x1b[2K  [Time: {}s]\x1b[u", seconds_left);
                io::stdout().flush().unwrap();
            }
        }
    }

    None
}

fn play_hex_to_binary_hex(settings: GameSettings) -> GameResult {
    let start_time = Instant::now();
    let mut correct = 0;
    let mut rng = rand::thread_rng();
    
    for question_num in 1..=settings.num_questions {
        let remaining = get_remaining_time(start_time, settings.time_limit);
        if remaining == 0 {
            println!("\n  [TIME UP]");
            break;
        }
        
        let hex_value = rng.gen_range(0u32..=255);
        let hex_str = format!("{:02X}", hex_value);
        let binary_hex = format!("{:08b}", hex_value);
        let prompt = format!("  Q{}: Convert 0x{} to binary (hex format): ", question_num, hex_str);

        match read_input_with_countdown(&prompt, remaining) {
            Some(answer) => {
                let answer = answer.trim().to_lowercase();
                if answer == binary_hex {
                    println!("  [CORRECT]");
                    correct += 1;
                } else {
                    println!("  [WRONG] Correct answer: {}", binary_hex);
                }
            }
            None => {
                println!("\n  [TIME UP]");
                break;
            }
        }
    }
    
    let elapsed = start_time.elapsed().as_secs() as u32;
    GameResult {
        correct,
        total: settings.num_questions,
        time_elapsed: elapsed,
    }
}

fn play_hex_to_binary_dec(settings: GameSettings) -> GameResult {
    let start_time = Instant::now();
    let mut correct = 0;
    let mut rng = rand::thread_rng();
    
    for question_num in 1..=settings.num_questions {
        let remaining = get_remaining_time(start_time, settings.time_limit);
        if remaining == 0 {
            println!("\n  [TIME UP]");
            break;
        }
        
        let hex_value = rng.gen_range(0u32..=255);
        let hex_str = format!("{:02X}", hex_value);
        let binary_dec = format!("{}", hex_value);
        let prompt = format!("  Q{}: Convert 0x{} to binary (decimal format): ", question_num, hex_str);

        match read_input_with_countdown(&prompt, remaining) {
            Some(answer) => {
                let answer = answer.trim();
                if answer == binary_dec {
                    println!("  [CORRECT]");
                    correct += 1;
                } else {
                    println!("  [WRONG] Correct answer: {}", binary_dec);
                }
            }
            None => {
                println!("\n  [TIME UP]");
                break;
            }
        }
    }
    
    let elapsed = start_time.elapsed().as_secs() as u32;
    GameResult {
        correct,
        total: settings.num_questions,
        time_elapsed: elapsed,
    }
}

fn play_binary_to_hex(settings: GameSettings) -> GameResult {
    let start_time = Instant::now();
    let mut correct = 0;
    let mut rng = rand::thread_rng();
    
    for question_num in 1..=settings.num_questions {
        let remaining = get_remaining_time(start_time, settings.time_limit);
        if remaining == 0 {
            println!("\n  [TIME UP]");
            break;
        }
        
        let dec_value = rng.gen_range(0u32..=255);
        let binary_str = format!("{:08b}", dec_value);
        let hex_answer = format!("{:X}", dec_value);
        let prompt = format!("  Q{}: Convert {} (binary) to hex: ", question_num, binary_str);

        match read_input_with_countdown(&prompt, remaining) {
            Some(answer) => {
                let answer = answer.trim().to_uppercase();
                if answer == hex_answer || answer == format!("0x{}", hex_answer) {
                    println!("  [CORRECT]");
                    correct += 1;
                } else {
                    println!("  [WRONG] Correct answer: 0x{}", hex_answer);
                }
            }
            None => {
                println!("\n  [TIME UP]");
                break;
            }
        }
    }
    
    let elapsed = start_time.elapsed().as_secs() as u32;
    GameResult {
        correct,
        total: settings.num_questions,
        time_elapsed: elapsed,
    }
}

fn play_decimal_to_hex(settings: GameSettings) -> GameResult {
    let start_time = Instant::now();
    let mut correct = 0;
    let mut rng = rand::thread_rng();
    
    for question_num in 1..=settings.num_questions {
        let remaining = get_remaining_time(start_time, settings.time_limit);
        if remaining == 0 {
            println!("\n  [TIME UP]");
            break;
        }
        
        let dec_value = rng.gen_range(0u32..=255);
        let hex_answer = format!("{:X}", dec_value);
        let prompt = format!("  Q{}: Convert {} (decimal) to hex: ", question_num, dec_value);

        match read_input_with_countdown(&prompt, remaining) {
            Some(answer) => {
                let answer = answer.trim().to_uppercase();
                if answer == hex_answer || answer == format!("0x{}", hex_answer) {
                    println!("  [CORRECT]");
                    correct += 1;
                } else {
                    println!("  [WRONG] Correct answer: 0x{}", hex_answer);
                }
            }
            None => {
                println!("\n  [TIME UP]");
                break;
            }
        }
    }
    
    let elapsed = start_time.elapsed().as_secs() as u32;
    GameResult {
        correct,
        total: settings.num_questions,
        time_elapsed: elapsed,
    }
}

fn play_hex_to_decimal(settings: GameSettings) -> GameResult {
    let start_time = Instant::now();
    let mut correct = 0;
    let mut rng = rand::thread_rng();
    
    for question_num in 1..=settings.num_questions {
        let remaining = get_remaining_time(start_time, settings.time_limit);
        if remaining == 0 {
            println!("\n  [TIME UP]");
            break;
        }
        
        let dec_value = rng.gen_range(0u32..=255);
        let hex_str = format!("{:X}", dec_value);
        let answer = format!("{}", dec_value);
        let prompt = format!("  Q{}: Convert 0x{} to decimal: ", question_num, hex_str);

        match read_input_with_countdown(&prompt, remaining) {
            Some(response) => {
                let response = response.trim();
                if response == answer {
                    println!("  [CORRECT]");
                    correct += 1;
                } else {
                    println!("  [WRONG] Correct answer: {}", answer);
                }
            }
            None => {
                println!("\n  [TIME UP]");
                break;
            }
        }
    }
    
    let elapsed = start_time.elapsed().as_secs() as u32;
    GameResult {
        correct,
        total: settings.num_questions,
        time_elapsed: elapsed,
    }
}
